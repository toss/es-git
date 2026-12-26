use crate::abort::{check_aborted, stop_checkout_when_aborted, stoppable, AbortSignal, AsyncTask};
use crate::checkout::{CheckoutOptions, DryRunDirectory};
use crate::handle::{find, Parked, Shared};
use crate::options::{FormerBooleanArg, FormerSignalArg, NoOptions, OptionsArg};
use crate::remote::{configured_redirect, default_fetch_options, CallbackError, FetchOptions};
use crate::repository::{Repository, RepositoryLocation};
use crate::sparse_checkout::{
  ensure_checkout_stays_sparse, ensure_submodule_not_sparse, guard_index, parent_paths, IndexUse,
};
use crate::util;
use git2::build::CheckoutBuilder;
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::collections::HashSet;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

#[napi(string_enum)]
/// Submodule ignore values
///
/// These values represent settings for the `submodule.$name.ignore`
/// configuration value which says how deeply to look at the working
/// directory when getting the submodule status.
pub enum SubmoduleIgnore {
  /// Use the submodule's configuration
  Unspecified,
  /// Any change or untracked file is considered dirty
  None,
  /// Only dirty if tracked files have changed
  Untracked,
  /// Only dirty if HEAD has moved
  Dirty,
  /// Never dirty
  All,
}

impl From<SubmoduleIgnore> for git2::SubmoduleIgnore {
  fn from(value: SubmoduleIgnore) -> Self {
    match value {
      SubmoduleIgnore::Unspecified => git2::SubmoduleIgnore::Unspecified,
      SubmoduleIgnore::None => git2::SubmoduleIgnore::None,
      SubmoduleIgnore::Untracked => git2::SubmoduleIgnore::Untracked,
      SubmoduleIgnore::Dirty => git2::SubmoduleIgnore::Dirty,
      SubmoduleIgnore::All => git2::SubmoduleIgnore::All,
    }
  }
}

impl From<git2::SubmoduleIgnore> for SubmoduleIgnore {
  fn from(value: git2::SubmoduleIgnore) -> Self {
    match value {
      git2::SubmoduleIgnore::Unspecified => SubmoduleIgnore::Unspecified,
      git2::SubmoduleIgnore::None => SubmoduleIgnore::None,
      git2::SubmoduleIgnore::Untracked => SubmoduleIgnore::Untracked,
      git2::SubmoduleIgnore::Dirty => SubmoduleIgnore::Dirty,
      git2::SubmoduleIgnore::All => SubmoduleIgnore::All,
    }
  }
}

/// Submodule update values
///
/// These values represent settings for the `submodule.$name.update`
/// configuration value which says how to handle `git submodule update`
/// for this submodule. The value is usually set in the ".gitmodules"
/// file and copied to ".git/config" when the submodule is initialized.
#[napi(string_enum)]
pub enum SubmoduleUpdate {
  /// The default; when a submodule is updated, checkout the new detached
  /// HEAD to the submodule directory.
  Checkout,
  /// Update by rebasing the current checked out branch onto the commit from
  /// the superproject.
  Rebase,
  /// Update by merging the commit in the superproject into the current
  /// checkout out branch of the submodule.
  Merge,
  /// Do not update this submodule even when the commit in the superproject
  /// is updated.
  None,
  /// Not used except as static initializer when we don't want any particular
  /// update rule to be specified.
  Default,
}

impl From<SubmoduleUpdate> for git2::SubmoduleUpdate {
  fn from(value: SubmoduleUpdate) -> Self {
    match value {
      SubmoduleUpdate::Checkout => git2::SubmoduleUpdate::Checkout,
      SubmoduleUpdate::Rebase => git2::SubmoduleUpdate::Rebase,
      SubmoduleUpdate::Merge => git2::SubmoduleUpdate::Merge,
      SubmoduleUpdate::None => git2::SubmoduleUpdate::None,
      SubmoduleUpdate::Default => git2::SubmoduleUpdate::Default,
    }
  }
}

impl From<git2::SubmoduleUpdate> for SubmoduleUpdate {
  fn from(value: git2::SubmoduleUpdate) -> Self {
    match value {
      git2::SubmoduleUpdate::Checkout => SubmoduleUpdate::Checkout,
      git2::SubmoduleUpdate::Rebase => SubmoduleUpdate::Rebase,
      git2::SubmoduleUpdate::Merge => SubmoduleUpdate::Merge,
      git2::SubmoduleUpdate::None => SubmoduleUpdate::None,
      git2::SubmoduleUpdate::Default => SubmoduleUpdate::Default,
    }
  }
}

#[napi]
#[repr(u32)]
/// Return codes for submodule status.
///
/// A combination of these flags will be returned to describe the status of a
/// submodule.  Depending on the "ignore" property of the submodule, some of
/// the flags may never be returned because they indicate changes that are
/// supposed to be ignored.
///
/// Submodule info is contained in 4 places: the HEAD tree, the index, config
/// files (both .git/config and .gitmodules), and the working directory.  Any
/// or all of those places might be missing information about the submodule
/// depending on what state the repo is in.  We consider all four places to
/// build the combination of status flags.
///
/// There are four values that are not really status, but give basic info
/// about what sources of submodule data are available.  These will be
/// returned even if ignore is set to "ALL".
///
/// * IN_HEAD   - superproject head contains submodule
/// * IN_INDEX  - superproject index contains submodule
/// * IN_CONFIG - superproject gitmodules has submodule
/// * IN_WD     - superproject workdir has submodule
///
/// The following values will be returned so long as ignore is not "ALL".
///
/// * INDEX_ADDED       - in index, not in head
/// * INDEX_DELETED     - in head, not in index
/// * INDEX_MODIFIED    - index and head don't match
/// * WD_UNINITIALIZED  - workdir contains empty directory
/// * WD_ADDED          - in workdir, not index
/// * WD_DELETED        - in index, not workdir
/// * WD_MODIFIED       - index and workdir head don't match
///
/// The following can only be returned if ignore is "NONE" or "UNTRACKED".
///
/// * WD_INDEX_MODIFIED - submodule workdir index is dirty
/// * WD_WD_MODIFIED    - submodule workdir has modified files
///
/// Lastly, the following will only be returned for ignore "NONE".
///
/// * WD_UNTRACKED      - workdir contains untracked files
pub enum SubmoduleStatus {
  InHead = 1,
  InIndex = 2,
  InConfig = 4,
  InWD = 8,
  IndexAdded = 16,
  IndexDeleted = 32,
  IndexModified = 64,
  WDUninitialized = 128,
  WDAdded = 256,
  WDDeleted = 512,
  WDModified = 1024,
  WDIndexModified = 2048,
  WDWDModified = 4096,
  WDUntracked = 8192,
}

#[napi(catch_unwind)]
/// Check submodule status contains given value.
///
/// @category Submodule
/// @signature
/// ```ts
/// function submoduleStatusContains(source: number, target: number): boolean;
/// ```
///
/// @param {number} source - Source status.
/// @param {number} target - Target status.
/// @returns Returns `true` is source status contains target status.
pub fn submodule_status_contains(source: u32, target: u32) -> bool {
  git2::SubmoduleStatus::from_bits_retain(source).contains(git2::SubmoduleStatus::from_bits_retain(target))
}

#[napi]
pub struct Submodule {
  pub(crate) inner: Shared<git2::Submodule<'static>>,
  parent: Shared<git2::Repository>,
  /// Whether `parent` was opened with `fromEnv`.
  from_env: bool,
}

fn find_index_entry(index: &git2::Index, path: &Path) -> Option<git2::IndexEntry> {
  // git2 panics on a path that no index entry can have, such as `./child`.
  util::starts_with_name(path).then(|| index.get_path(path, 0)).flatten()
}

/// The submodule an async task works on, through its own handle to the parent repository.
struct SubmoduleTarget {
  submodule: Parked<git2::Submodule<'static>>,
  parent: RepositoryLocation,
  name: String,
  path: PathBuf,
  /// Mode and id of the submodule's entry in the index of the parent repository, if it has one.
  index_entry: Option<(u32, git2::Oid)>,
}

impl SubmoduleTarget {
  fn run<T>(&self, f: impl FnOnce(&git2::Repository, &mut git2::Submodule<'_>) -> Result<T>) -> Result<T> {
    let repo = self.parent.open().map_err(crate::Error::from)?;
    self.copy_index_entry(&repo).map_err(crate::Error::from)?;
    let mut submodule = repo.find_submodule(&self.name).map_err(crate::Error::from)?;
    f(&repo, &mut submodule)
  }

  /// The index of the parent repository may have changes that were never written to disk.
  fn copy_index_entry(&self, repo: &git2::Repository) -> std::result::Result<(), git2::Error> {
    let mut index = repo.index()?;
    let Some((mode, id)) = self.index_entry else {
      return match find_index_entry(&index, &self.path) {
        Some(_) => index.remove(&self.path, 0),
        None => Ok(()),
      };
    };
    index.add(&git2::IndexEntry {
      ctime: git2::IndexTime::new(0, 0),
      mtime: git2::IndexTime::new(0, 0),
      dev: 0,
      ino: 0,
      mode,
      uid: 0,
      gid: 0,
      file_size: 0,
      id,
      flags: 0,
      flags_extended: 0,
      path: self.path.as_os_str().as_encoded_bytes().to_vec(),
    })
  }

  fn reload(&self, env: Env) -> Result<()> {
    self
      .submodule
      .with_mut(env, |x| x.reload(true))?
      .map_err(crate::Error::from)?;
    Ok(())
  }

  /// A failed task may have changed something too.
  fn reject<T>(&self, env: Env, mut err: Error) -> Result<T> {
    if let Err(reload) = self.reload(env) {
      err.reason = format!("{}; the submodule could not be re-read: {}", err.reason, reload.reason);
    }
    Err(crate::error::reject(env, err))
  }
}

pub struct SubmoduleInitTask {
  target: SubmoduleTarget,
  overwrite: bool,
}

#[napi]
impl Task for SubmoduleInitTask {
  type Output = ();
  type JsValue = ();

  fn compute(&mut self) -> Result<Self::Output> {
    self
      .target
      .run(|repo, submodule| Ok(register(repo, submodule, self.overwrite)?))
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    self.target.reject(env, err)
  }

  fn resolve(&mut self, env: Env, _output: Self::Output) -> Result<Self::JsValue> {
    self.target.reload(env)
  }
}

pub struct SubmoduleRepoInitTask {
  target: SubmoduleTarget,
  use_gitlink: bool,
}

#[napi]
impl Task for SubmoduleRepoInitTask {
  type Output = git2::Repository;
  type JsValue = Repository;

  fn compute(&mut self) -> Result<Self::Output> {
    self
      .target
      .run(|_, submodule| Ok(submodule.repo_init(self.use_gitlink).map_err(crate::Error::from)?))
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    self.target.reject(env, err)
  }

  fn resolve(&mut self, env: Env, output: Self::Output) -> Result<Self::JsValue> {
    self.target.reload(env)?;
    Ok(Repository::new(env, output))
  }
}

pub struct SubmoduleOpenTask {
  target: SubmoduleTarget,
}

#[napi]
impl Task for SubmoduleOpenTask {
  type Output = git2::Repository;
  type JsValue = Repository;

  fn compute(&mut self) -> Result<Self::Output> {
    self
      .target
      .run(|_, submodule| Ok(submodule.open().map_err(crate::Error::from)?))
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    self.target.reject(env, err)
  }

  fn resolve(&mut self, env: Env, output: Self::Output) -> Result<Self::JsValue> {
    self.target.reload(env)?;
    Ok(Repository::new(env, output))
  }
}

pub struct SubmoduleSyncTask {
  target: SubmoduleTarget,
}

#[napi]
impl Task for SubmoduleSyncTask {
  type Output = ();
  type JsValue = ();

  fn compute(&mut self) -> Result<Self::Output> {
    self
      .target
      .run(|_, submodule| Ok(submodule.sync().map_err(crate::Error::from)?))
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    self.target.reject(env, err)
  }

  fn resolve(&mut self, env: Env, _output: Self::Output) -> Result<Self::JsValue> {
    self.target.reload(env)
  }
}

pub struct SubmoduleReloadTask {
  target: SubmoduleTarget,
  force: bool,
}

#[napi]
impl Task for SubmoduleReloadTask {
  type Output = ();
  type JsValue = ();

  fn compute(&mut self) -> Result<Self::Output> {
    self
      .target
      .run(|_, submodule| Ok(submodule.reload(self.force).map_err(crate::Error::from)?))
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    self.target.reject(env, err)
  }

  fn resolve(&mut self, env: Env, _output: Self::Output) -> Result<Self::JsValue> {
    self.target.reload(env)
  }
}

#[napi(object, object_to_js = false)]
/// Options to update a submodule.
pub struct SubmoduleUpdateOptions {
  /// These options are passed to the checkout step.
  pub checkout: Option<CheckoutOptions>,
  /// Options which control the fetch, including callbacks.
  pub fetch: Option<FetchOptions>,
  /// Allow fetching from the submodule's default remote if the target commit isn't found.
  /// Default: `true`.
  pub allow_fetch: Option<bool>,
  /// Initialize the submodule first if it has not been initialized yet, as `init()` does. `clone()` ignores it.
  /// Default: `false`.
  pub init: Option<bool>,
}

#[napi(object)]
/// Options for `Submodule.init()`.
pub struct SubmoduleInitOptions {
  /// Overwrite entries that `.git/config` already has, and remove an update rule that `.gitmodules` does not have.
  /// Default: `false`.
  pub overwrite: Option<bool>,
}

#[napi(object)]
/// Options for `Submodule.repoInit()`.
pub struct SubmoduleRepoInitOptions {
  /// Whether the working directory contains a gitlink to a repository in `.git/modules`, instead of the repository
  /// itself.
  /// Default: `false`.
  pub use_gitlink: Option<bool>,
}

#[napi(object)]
/// Options for `Submodule.reload()`.
pub struct SubmoduleReloadOptions {
  /// Reload the data even if it doesn't seem out of date.
  /// Default: `false`.
  pub force: Option<bool>,
}

/// git2 sends fetch options for a submodule even if there are none, so the configured redirect policy is always set.
/// libgit2 connects from the repository of the submodule, so its config decides once it exists.
fn fetch_options<'a>(
  submodule: &git2::Submodule<'_>,
  fetch: Option<&'a FetchOptions>,
  errors: &CallbackError,
) -> Result<git2::FetchOptions<'a>> {
  let follow_redirects = match fetch.and_then(|x| x.follow_redirects) {
    Some(x) => x,
    None => {
      let config = match submodule.open() {
        Ok(repo) => repo.config(),
        Err(_) => git2::Config::open_default(),
      }
      .map_err(crate::Error::from)?;
      configured_redirect(config)?
    }
  };
  match fetch {
    Some(fetch) => fetch.to_git2_fetch_options_with_redirect(None, follow_redirects, errors),
    None => {
      let mut options = default_fetch_options();
      options.follow_redirects(follow_redirects.into());
      Ok(options)
    }
  }
}

fn restore_callback_failure(fetch: Option<&FetchOptions>, error: git2::Error) -> git2::Error {
  match fetch {
    Some(fetch) => fetch.restore_callback_failure(error),
    None => error,
  }
}

const FIRST_CHECKOUT: &str = "the first checkout of a submodule";

type GitResult<T> = std::result::Result<T, git2::Error>;

fn io_error(error: std::io::Error) -> git2::Error {
  git2::Error::new(git2::ErrorCode::GenericError, git2::ErrorClass::Os, error.to_string())
}

/// Marks a repository that `update()` created itself, so that the next call finishes a first update that failed.
/// A repository of the caller can have an unborn HEAD too, but its remote and its fetches are up to the caller.
const UNFINISHED_MARKER: &str = "es-git-unfinished";

/// HEAD is written last, so it is unborn until the first clone or update of a submodule has finished.
fn is_unborn(repo: &git2::Repository) -> GitResult<bool> {
  match repo.head() {
    Ok(_) => Ok(false),
    Err(e) if e.code() == git2::ErrorCode::UnbornBranch => Ok(true),
    Err(e) => Err(e),
  }
}

struct RemoteHead {
  id: git2::Oid,
  /// `None` if the remote's HEAD is detached or its commit was not fetched.
  branch: Option<String>,
}

fn track_origin(repo: &git2::Repository, branch: &str) -> GitResult<()> {
  let mut config = repo.config()?;
  config.set_str(&format!("branch.{branch}.remote"), "origin")?;
  config.set_str(&format!("branch.{branch}.merge"), &format!("refs/heads/{branch}"))
}

/// Fetches like a clone does. Returns `None` if the remote's HEAD is unborn.
///
/// `git2::Submodule::clone` and `update` are not used because they empty a directory when they fail, and `update` even
/// looks for that directory in the process's working directory.
fn fetch_new_submodule(repo: &git2::Repository, fetch: &mut git2::FetchOptions<'_>) -> GitResult<Option<RemoteHead>> {
  let mut origin = repo.find_remote("origin")?;
  let message = format!("clone: from {}", String::from_utf8_lossy(origin.url_bytes()));
  origin.fetch::<&str>(&[], Some(fetch), Some(&message))?;

  let default_branch = match origin.default_branch() {
    Ok(name) => name
      .as_str()
      .and_then(|x| x.strip_prefix("refs/heads/"))
      .map(String::from),
    Err(e) if e.code() == git2::ErrorCode::NotFound => None,
    Err(e) => return Err(e),
  };
  let head = if default_branch.is_some() {
    origin.list()?.first().map(|x| x.oid())
  } else {
    fetch_detached_head(repo, &mut origin, fetch)?
  };
  let Some(id) = head else {
    let head = repo.find_reference("HEAD")?;
    if let Some(branch) = head.symbolic_target().and_then(|x| x.strip_prefix("refs/heads/")) {
      track_origin(repo, branch)?;
    }
    return Ok(None);
  };
  // A custom refspec may leave out the default branch or map it to another name.
  let branch = if repo.odb()?.exists(id) { default_branch } else { None };
  if let Some(branch) = &branch {
    let tracking = format!("refs/remotes/origin/{branch}");
    if repo.refname_to_id(&tracking).is_ok() {
      repo.reference_symbolic("refs/remotes/origin/HEAD", &tracking, true, &message)?;
    }
    track_origin(repo, branch)?;
  }
  Ok(Some(RemoteHead { id, branch }))
}

/// The remote's HEAD if it advertises one.
///
/// The remote may be empty, and git2 must not list the references of an empty remote: it makes a slice from a null
/// pointer.
fn fetch_detached_head(
  repo: &git2::Repository,
  origin: &mut git2::Remote<'_>,
  fetch: &mut git2::FetchOptions<'_>,
) -> GitResult<Option<git2::Oid>> {
  let path = repo.path().join("FETCH_HEAD");
  let remove_fetch_head = || match std::fs::remove_file(&path) {
    Err(e) if e.kind() != ErrorKind::NotFound => Err(io_error(e)),
    _ => Ok(()),
  };
  remove_fetch_head()?;
  fetch
    .update_fetchhead(true)
    .download_tags(git2::AutotagOption::None)
    .prune(git2::FetchPrune::Off);
  origin.fetch(&["HEAD"], Some(fetch), None)?;
  // `fetchhead_foreach` of git2 panics for a fetch of HEAD, because the entry has no name.
  let content = match std::fs::read_to_string(&path) {
    Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
    content => content.map_err(io_error)?,
  };
  let head = content
    .split_ascii_whitespace()
    .next()
    .map(git2::Oid::from_str)
    .transpose()?;
  remove_fetch_head()?;
  Ok(head)
}

/// Locks HEAD and the default branch before the checkout, so that a lock left by another process stops the call before
/// it writes a file.
///
/// `detached_at` is the commit for HEAD. Without it, HEAD follows the remote's HEAD.
fn prepare_head<'a>(
  repo: &'a git2::Repository,
  head: Option<&RemoteHead>,
  detached_at: Option<git2::Oid>,
) -> GitResult<git2::Transaction<'a>> {
  let mut transaction = repo.transaction()?;
  transaction.lock_ref("HEAD")?;
  let message = "clone: from origin";
  let mut target = detached_at;
  if let Some(head) = head {
    if let Some(branch) = &head.branch {
      let name = format!("refs/heads/{branch}");
      transaction.lock_ref(&name)?;
      let is_foreign = match repo.refname_to_id(&name) {
        Ok(id) => id != head.id && !repo.graph_descendant_of(head.id, id)?,
        Err(e) if e.code() == git2::ErrorCode::NotFound => false,
        Err(e) => return Err(e),
      };
      if is_foreign {
        return Err(git2::Error::new(
          git2::ErrorCode::Exists,
          git2::ErrorClass::Reference,
          format!("branch '{branch}' already exists and has commits that the remote's branch does not have"),
        ));
      }
      transaction.set_target(&name, head.id, None, message)?;
      if detached_at.is_none() {
        transaction.set_symbolic_target("HEAD", &name, None, message)?;
      }
    } else {
      target = target.or(Some(head.id));
    }
  }
  if let Some(target) = target {
    transaction.set_target("HEAD", target, None, message)?;
  }
  Ok(transaction)
}

fn fetch_like_clone(fetch_options: &mut git2::FetchOptions<'_>, options: Option<&SubmoduleUpdateOptions>) {
  fetch_options.update_fetchhead(false);
  let fetch = options.and_then(|x| x.fetch.as_ref());
  let is_unshallow = fetch.and_then(|x| x.unshallow) == Some(true);
  if !is_unshallow && fetch.and_then(|x| x.depth).unwrap_or_default() <= 0 {
    fetch_options.download_tags(git2::AutotagOption::All);
  }
}

fn checkout_builder(options: Option<&SubmoduleUpdateOptions>) -> crate::Result<CheckoutBuilder<'static>> {
  match options.and_then(|x| x.checkout.clone()) {
    Some(checkout) => checkout.try_into(),
    None => Ok(CheckoutBuilder::default()),
  }
}

/// The files in the checkout directory that already have the content and mode they have in `index`.
fn find_equal_files(
  repo: &git2::Repository,
  index: &git2::Index,
  target_dir: Option<&str>,
) -> GitResult<HashSet<PathBuf>> {
  let other;
  let repo = match target_dir.map(Path::new) {
    Some(dir) if !dir.is_dir() => return Ok(HashSet::new()),
    Some(dir) => {
      other = git2::Repository::open(repo.path())?;
      other.set_workdir(dir, false)?;
      &other
    }
    None => repo,
  };
  let mut options = git2::DiffOptions::new();
  options.include_unmodified(true);
  let diff = repo.diff_index_to_workdir(Some(index), Some(&mut options))?;
  let equal = diff.deltas().filter(|x| x.status() == git2::Delta::Unmodified);
  Ok(equal.filter_map(|x| x.new_file().path().map(PathBuf::from)).collect())
}

/// Whether nothing in the way of `path` would be lost if `new_file` is written there.
///
/// libgit2 folds only the case of ASCII letters, so it does not see that `Ä` and `ä` are one file on some disks.
fn is_free(repo: &git2::Repository, root: &Path, path: &Path, new_file: &git2::DiffFile<'_>) -> bool {
  let is_directory = |x: &Path| match root.join(x).symlink_metadata() {
    Ok(metadata) => metadata.is_dir(),
    Err(e) => e.kind() == ErrorKind::NotFound,
  };
  if !parent_paths(path).all(is_directory) {
    return false;
  }
  let existing = root.join(path);
  match existing.symlink_metadata() {
    Err(e) => e.kind() == ErrorKind::NotFound,
    Ok(metadata) if new_file.mode() == git2::FileMode::Commit => metadata.is_dir(),
    Ok(metadata) => {
      metadata.is_symlink() == (new_file.mode() == git2::FileMode::Link)
        && repo.blob_path(&existing).is_ok_and(|x| x == new_file.id())
    }
  }
}

/// Checks out `commit`. The signal of the current task stops it only before it writes files.
fn checkout_tree(
  repo: &git2::Repository,
  commit: &git2::Commit<'_>,
  mut builder: CheckoutBuilder<'static>,
  options: Option<&CheckoutOptions>,
) -> GitResult<()> {
  // libgit2 does not notify about files it only removes.
  check_aborted()?;
  stop_checkout_when_aborted(&mut builder);
  let _dry_run = DryRunDirectory::redirect(repo, options, &mut builder).map_err(io_error)?;
  stoppable(|| repo.checkout_tree(commit.as_object(), Some(&mut builder)))
}

/// Checks out into a directory that may have files of the user or of an attempt that failed halfway.
///
/// Fails before it writes anything if a file is in the way, unless the file and what is staged for it are already what
/// the checkout would write, or the caller allows to overwrite it.
fn checkout_first(
  repo: &git2::Repository,
  commit: &git2::Commit<'_>,
  builder: CheckoutBuilder<'static>,
  options: Option<&SubmoduleUpdateOptions>,
) -> GitResult<()> {
  let checkout = options.and_then(|x| x.checkout.as_ref());
  let is_set = |x: Option<bool>| x == Some(true);
  if checkout.is_some_and(|x| is_set(x.force)) {
    return checkout_tree(repo, commit, builder, checkout);
  }
  let allow_conflicts = checkout.is_some_and(|x| is_set(x.allow_conflicts));
  let target_dir = checkout.and_then(|x| x.target_dir.as_deref());
  let root = target_dir.map(Path::new).or(repo.workdir()).unwrap_or(repo.path());

  let mut target = git2::Index::new()?;
  target.read_tree(&commit.tree()?)?;
  let mut equal_files = find_equal_files(repo, &target, target_dir)?;
  let staged = repo.index()?;
  equal_files.retain(|x| {
    let id_and_mode = |index: &git2::Index| index.get_path(x, 0).map(|entry| (entry.id, entry.mode));
    let staged = id_and_mode(&staged);
    staged.is_none() || staged == id_and_mode(&target)
  });
  let mut kept = Vec::new();
  let mut blocker = None;
  let mut is_stopped = false;
  let mut builder: CheckoutBuilder<'_> = builder;
  builder
    .allow_conflicts(true)
    .overwrite_ignored(checkout.is_some_and(|x| is_set(x.overwrite_ignored)))
    .notify_on(git2::CheckoutNotificationType::CONFLICT | git2::CheckoutNotificationType::UPDATED)
    .notify(|kind, path, _, new_file, existing_file| {
      if check_aborted().is_err() {
        is_stopped = true;
        return false;
      }
      let path = path.unwrap_or(Path::new("")).to_path_buf();
      let is_accepted = if kind.contains(git2::CheckoutNotificationType::CONFLICT) {
        let is_equal = equal_files.contains(&path);
        if is_equal {
          kept.push(path.clone());
        }
        is_equal || allow_conflicts
      } else {
        existing_file.is_some() || new_file.is_none_or(|x| is_free(repo, root, &path, &x))
      };
      if !is_accepted {
        blocker = Some(path);
      }
      is_accepted
    });
  check_aborted()?;
  let _dry_run = DryRunDirectory::redirect(repo, checkout, &mut builder).map_err(io_error)?;
  let result = stoppable(|| repo.checkout_tree(commit.as_object(), Some(&mut builder)));
  drop(builder);
  if is_stopped {
    return check_aborted();
  }
  if let Some(path) = blocker {
    return Err(git2::Error::new(
      git2::ErrorCode::Conflict,
      git2::ErrorClass::Checkout,
      format!(
        "'{}' already exists and differs from the file to check out",
        path.display()
      ),
    ));
  }
  result?;

  let updates_index = checkout.and_then(|x| x.update_index) != Some(false);
  if updates_index && !kept.is_empty() {
    let mut index = repo.index()?;
    for entry in kept.iter().filter_map(|x| target.get_path(x, 0)) {
      index.add(&entry)?;
    }
    index.write()?;
  }
  Ok(())
}

/// The remote of the branch that HEAD tracks, or `origin`.
fn default_remote(repo: &git2::Repository) -> GitResult<git2::Remote<'_>> {
  let tracked = || -> GitResult<Option<String>> {
    let head = repo.head()?;
    if !head.is_branch() {
      return Ok(None);
    }
    let upstream = repo.branch_upstream_name(head.name().unwrap_or_default())?;
    let remote = repo.branch_remote_name(upstream.as_str().unwrap_or_default())?;
    Ok(remote.as_str().map(String::from))
  };
  let name = match tracked() {
    Ok(name) => name,
    Err(e) if matches!(e.code(), git2::ErrorCode::NotFound | git2::ErrorCode::UnbornBranch) => None,
    Err(e) => return Err(e),
  };
  repo.find_remote(name.as_deref().unwrap_or("origin"))
}

/// Converts an absolute Windows path to the form that libgit2 needs to resolve a relative URL against it.
fn with_forward_slashes(path: &str) -> String {
  let path = match path.strip_prefix(r"\\?\UNC\") {
    Some(share) => format!(r"\\{share}"),
    None => path.strip_prefix(r"\\?\").unwrap_or(path).to_string(),
  };
  path.replace('\\', "/")
}

fn missing_url(name: &str) -> git2::Error {
  let message = format!("no URL configured for submodule '{name}'");
  git2::Error::new(git2::ErrorCode::GenericError, git2::ErrorClass::Submodule, message)
}

fn has_config_entry(config: &git2::Config, key: &str) -> GitResult<bool> {
  match config.get_entry(key) {
    Ok(_) => Ok(true),
    Err(e) if e.code() == git2::ErrorCode::NotFound => Ok(false),
    Err(e) => Err(e),
  }
}

/// Copies the URL and the update rule in `.gitmodules` to the config of `repo`. Replaces what is there only with
/// `overwrite`.
///
/// `git_submodule_init` writes the update rule under a wrong key.
fn register(repo: &git2::Repository, submodule: &git2::Submodule<'_>, overwrite: bool) -> crate::Result<()> {
  let name = std::str::from_utf8(submodule.name_bytes())?;
  let url = std::str::from_utf8(submodule.opt_url_bytes().unwrap_or_default())?;
  let mut config = repo.config()?;
  let url_key = format!("submodule.{name}.url");
  let has_url = has_config_entry(&config, &url_key)?;
  if url.is_empty() && !has_url {
    return Err(missing_url(name).into());
  }
  if !url.is_empty() && (overwrite || !has_url) {
    config.set_str(&url_key, &resolve_url(repo, url)?)?;
  }
  let update_key = format!("submodule.{name}.update");
  let rule = match submodule.update_strategy() {
    git2::SubmoduleUpdate::Rebase => Some("rebase"),
    git2::SubmoduleUpdate::Merge => Some("merge"),
    git2::SubmoduleUpdate::None => Some("none"),
    git2::SubmoduleUpdate::Checkout | git2::SubmoduleUpdate::Default => None,
  };
  let has_rule = has_config_entry(&config, &update_key)?;
  let changed = match rule {
    Some(rule) if overwrite || !has_rule => config.set_str(&update_key, rule),
    None if overwrite && has_rule => match config.remove(&update_key) {
      // The entry is in another config file, such as the global one.
      Err(e) if e.code() == git2::ErrorCode::NotFound => Ok(()),
      result => result,
    },
    _ => Ok(()),
  };
  Ok(changed?)
}

/// Resolves a URL in `.gitmodules` that is relative to the URL of a remote, or to the working directory if that has none.
fn resolve_url(repo: &git2::Repository, url: &str) -> crate::Result<String> {
  let submodule_error =
    |message: &str| git2::Error::new(git2::ErrorCode::GenericError, git2::ErrorClass::Submodule, message);
  // On every platform, because `.gitmodules` can come from Windows.
  let url = url.replace('\\', "/");
  if !matches!(url.split('/').next(), Some("." | "..")) {
    return match url.starts_with('/') || url.contains(':') {
      true => Ok(url),
      false => Err(submodule_error("invalid format for submodule URL").into()),
    };
  }
  let base = match repo.config()?.get_string(&format!("remote.{}.url", base_remote(repo)?)) {
    Err(e) if e.code() == git2::ErrorCode::NotFound => {
      let directory = repo.workdir().unwrap_or(repo.path());
      directory.to_string_lossy().into_owned()
    }
    remote_url => remote_url?,
  };
  Ok(join_url(&base, &url).ok_or_else(|| submodule_error("cannot strip root component off url"))?)
}

/// The remote that git resolves the URL of a submodule against. Unlike [`default_remote`], it does not need an upstream.
fn base_remote(repo: &git2::Repository) -> crate::Result<String> {
  let head = repo.find_reference("HEAD")?;
  if let Some(branch) = head.symbolic_target().and_then(|x| x.strip_prefix("refs/heads/")) {
    match repo.config()?.get_string(&format!("branch.{branch}.remote")) {
      Err(e) if e.code() == git2::ErrorCode::NotFound => {}
      remote => return Ok(remote?),
    }
  }
  let remotes = repo.remotes()?;
  let only = remotes.get(0).filter(|_| remotes.len() == 1);
  Ok(only.unwrap_or("origin").to_string())
}

/// Returns `None` if `relative` leaves the root of `base`.
fn join_url(base: &str, relative: &str) -> Option<String> {
  let base = util::to_repo_path(base);
  let first_name = base.split('/').next().unwrap_or_default();
  let authority = first_name.find(':').map_or(0, |x| x + 1);
  let (_, rest) = base.split_at(authority);
  let slashes = rest.len() - rest.trim_start_matches('/').len();
  let (root, path) = base.split_at(authority + slashes);
  let names = |path| str::split(path, '/').filter(|x| !matches!(*x, "" | "."));
  let mut joined: Vec<_> = names(path).collect();
  for name in names(relative) {
    if name != ".." {
      joined.push(name);
    } else if joined.pop().is_none_or(|x| x == "..") {
      return None;
    }
  }
  Some(format!("{root}{}", joined.join("/")))
}

/// Returns the submodule's URL in the config of `repo`.
fn configured_url(repo: &git2::Repository, name: &str) -> crate::Result<String> {
  let submodule_error =
    |message: String| git2::Error::new(git2::ErrorCode::GenericError, git2::ErrorClass::Submodule, message);
  let url = match repo.config()?.get_string(&format!("submodule.{name}.url")) {
    Err(e) if e.code() == git2::ErrorCode::NotFound => {
      return Err(submodule_error("submodule is not initialized".to_string()).into());
    }
    url => url?,
  };
  if url.is_empty() {
    return Err(missing_url(name).into());
  }
  // The URL is stored in the submodule's config, and the working directory can change after that.
  if !Path::new(&url).exists() {
    return Ok(url);
  }
  // `canonicalize` returns `\\?\` paths on Windows, where `absolute` already resolves `..`.
  if cfg!(windows) {
    let absolute = std::path::absolute(&url).map_err(io_error)?;
    return Ok(with_forward_slashes(&absolute.to_string_lossy()));
  }
  if Path::new(&url).is_absolute() {
    return Ok(url);
  }
  let absolute = std::fs::canonicalize(&url).map_err(io_error)?;
  let error = || submodule_error(format!("the path of '{url}' is not valid UTF-8"));
  Ok(absolute.to_str().map(str::to_string).ok_or_else(error)?)
}

/// Registers a submodule whose `submodule.<name>.update` is `none` in the config of `repo`, which is all that a
/// recursive clone does with it. Returns `false`, and changes nothing, for any other submodule.
pub(crate) fn register_if_excluded(
  repo: &git2::Repository,
  submodule: &mut git2::Submodule<'_>,
) -> crate::Result<bool> {
  if submodule.index_id().is_none() {
    return Ok(false);
  }
  let name = std::str::from_utf8(submodule.name_bytes())?;
  let config = repo.config()?;
  let update_key = format!("submodule.{name}.update");
  // `update_strategy` only knows the value in `.gitmodules`, and the one in the config wins.
  let is_excluded = if has_config_entry(&config, &update_key)? {
    config.get_string(&update_key)? == "none"
  } else {
    matches!(submodule.update_strategy(), git2::SubmoduleUpdate::None)
  };
  if is_excluded {
    register(repo, submodule, false)?;
  }
  Ok(is_excluded)
}

pub(crate) fn update_submodule(
  repo: &git2::Repository,
  submodule: &mut git2::Submodule<'_>,
  init: bool,
  options: Option<&SubmoduleUpdateOptions>,
) -> Result<()> {
  let callback_error = CallbackError::default();
  let fetch = options.and_then(|x| x.fetch.as_ref());
  let mut fetch_options = fetch_options(submodule, fetch, &callback_error)?;
  let checkout = checkout_builder(options)?;

  let name = std::str::from_utf8(submodule.name_bytes())
    .map_err(crate::Error::from)?
    .to_string();
  let Some(target) = submodule.index_id() else {
    let status = repo
      .submodule_status(&name, git2::SubmoduleIgnore::Unspecified)
      .map_err(crate::Error::from)?;
    if status == git2::SubmoduleStatus::IN_CONFIG {
      return Ok(());
    }
    let error = git2::Error::new(
      git2::ErrorCode::GenericError,
      git2::ErrorClass::Submodule,
      "could not get ID of submodule in index",
    );
    return Err(crate::Error::from(error).into());
  };

  let path = repo.workdir().unwrap_or(repo.path()).join(submodule.path());
  let existing = match submodule.open() {
    Ok(submodule_repo) => Some(submodule_repo),
    Err(_) if path.join(".git").symlink_metadata().is_err() || is_half_created(repo, submodule, &path) => None,
    Err(e) => return Err(crate::Error::from(e).into()),
  };
  if init {
    register(repo, submodule, false)?;
  }
  let allow_fetch = options.and_then(|x| x.allow_fetch).unwrap_or(true);
  let is_first = match &existing {
    Some(submodule_repo) => {
      allow_fetch
        && submodule_repo.path().join(UNFINISHED_MARKER).exists()
        && is_unborn(submodule_repo).map_err(crate::Error::from)?
    }
    None => true,
  };

  let result = match existing {
    Some(submodule_repo) if !is_first => {
      let commit = find_or_fetch_commit(&submodule_repo, target, &mut fetch_options, allow_fetch);
      let commit = callback_error.check(commit.map_err(|e| restore_callback_failure(fetch, e)))?;
      if is_unborn(&submodule_repo).map_err(crate::Error::from)? {
        ensure_submodule_not_sparse(&submodule_repo, FIRST_CHECKOUT)?;
      } else {
        let checkout = options.and_then(|x| x.checkout.as_ref());
        let rewrites_all = checkout.is_some_and(|x| x.force == Some(true) || x.recreate_missing == Some(true));
        if rewrites_all {
          ensure_submodule_not_sparse(&submodule_repo, "updating a submodule with force or recreateMissing")?;
        }
        ensure_checkout_stays_sparse(
          &submodule_repo,
          &submodule_repo.index().map_err(crate::Error::from)?,
          commit.as_object(),
          checkout,
          "updating a submodule to a commit",
        )?;
      }
      update_existing(&submodule_repo, &commit, checkout, options)
    }
    existing => {
      if let Some(submodule_repo) = &existing {
        ensure_submodule_not_sparse(submodule_repo, FIRST_CHECKOUT)?;
      }
      let url = configured_url(repo, &name)?;
      fetch_like_clone(&mut fetch_options, options);
      existing
        .map_or_else(|| create_repository(repo, submodule, &path), Ok)
        .and_then(|submodule_repo| update_first(&submodule_repo, &url, target, &mut fetch_options, checkout, options))
    }
  };
  callback_error.check(result.map_err(|e| restore_callback_failure(fetch, e)))?;
  // Opening is what makes libgit2 read the submodule's HEAD again for `workdirId()`.
  submodule.open().map_err(crate::Error::from)?;
  Ok(())
}

/// Whether the submodule's directory links to a repository that has no HEAD yet. libgit2 writes the link first.
fn is_half_created(repo: &git2::Repository, submodule: &git2::Submodule<'_>, path: &Path) -> bool {
  let expected = repo.path().join("modules").join(submodule.path());
  let Ok(link) = std::fs::read_to_string(path.join(".git")) else {
    return false;
  };
  let linked = path.join(link.trim_start_matches("gitdir:").trim());
  let is_ours = matches!((linked.canonicalize(), expected.canonicalize()), (Ok(x), Ok(y)) if x == y);
  is_ours && matches!(expected.join("HEAD").try_exists(), Ok(false))
}

fn create_repository(
  repo: &git2::Repository,
  submodule: &mut git2::Submodule<'_>,
  path: &Path,
) -> GitResult<git2::Repository> {
  // libgit2 cannot link the repository to a directory that does not exist.
  std::fs::create_dir_all(path).map_err(io_error)?;
  // On Windows the link is a hidden file, which libgit2 cannot write again.
  if is_half_created(repo, submodule, path) {
    std::fs::remove_file(path.join(".git")).map_err(io_error)?;
  }
  let repo = submodule.repo_init(true)?;
  std::fs::write(repo.path().join(UNFINISHED_MARKER), "").map_err(io_error)?;
  Ok(repo)
}

/// Copies a commit that no branch or tag of the repository at `source` reaches, so that a fetch does not bring it.
fn copy_commit(source: &str, repo: &git2::Repository, id: git2::Oid) -> GitResult<()> {
  let source = git2::Repository::open(source)?;
  let mut walk = source.revwalk()?;
  walk.push(id)?;
  let mut builder = source.packbuilder()?;
  builder.insert_walk(&mut walk)?;
  let mut pack = git2::Buf::new();
  builder.write_buf(&mut pack)?;
  let odb = repo.odb()?;
  let mut writer = odb.packwriter()?;
  writer.write_all(&pack).map_err(io_error)?;
  writer.commit()?;
  Ok(())
}

fn update_first(
  repo: &git2::Repository,
  url: &str,
  target: git2::Oid,
  fetch: &mut git2::FetchOptions<'_>,
  checkout: CheckoutBuilder<'static>,
  options: Option<&SubmoduleUpdateOptions>,
) -> GitResult<()> {
  match repo.find_remote("origin") {
    Ok(_) => repo.remote_set_url("origin", url)?,
    Err(e) if e.code() == git2::ErrorCode::NotFound => {
      repo.remote("origin", url)?;
    }
    Err(e) => return Err(e),
  }
  let head = fetch_new_submodule(repo, fetch)?;
  check_aborted()?;
  if Path::new(url).is_dir() && !repo.odb()?.exists(target) {
    copy_commit(url, repo, target)?;
  }
  let commit = repo.find_commit(target)?;
  let transaction = prepare_head(repo, head.as_ref(), Some(target))?;
  checkout_first(repo, &commit, checkout, options)?;
  transaction.commit()?;
  std::fs::remove_file(repo.path().join(UNFINISHED_MARKER)).map_err(io_error)
}

fn find_or_fetch_commit<'a>(
  repo: &'a git2::Repository,
  id: git2::Oid,
  fetch: &mut git2::FetchOptions<'_>,
  allow_fetch: bool,
) -> GitResult<git2::Commit<'a>> {
  match repo.find_commit(id) {
    Err(e) if e.code() == git2::ErrorCode::NotFound && allow_fetch => {
      default_remote(repo)?.fetch::<&str>(&[], Some(fetch), None)?;
      repo.find_commit(id)
    }
    commit => commit,
  }
}

fn update_existing(
  repo: &git2::Repository,
  commit: &git2::Commit<'_>,
  checkout: CheckoutBuilder<'static>,
  options: Option<&SubmoduleUpdateOptions>,
) -> GitResult<()> {
  // A lock left by another process must stop the call before the checkout: a retry conflicts with the files it added.
  let mut transaction = repo.transaction()?;
  transaction.lock_ref("HEAD")?;
  if is_unborn(repo)? {
    checkout_first(repo, commit, checkout, options)?;
  } else {
    checkout_tree(repo, commit, checkout, options.and_then(|x| x.checkout.as_ref()))?;
  }
  drop(transaction);
  repo.set_head_detached(commit.id())
}

fn clone_submodule(
  submodule: &git2::Submodule<'_>,
  options: Option<&SubmoduleUpdateOptions>,
) -> Result<git2::Repository> {
  let callback_error = CallbackError::default();
  let fetch = options.and_then(|x| x.fetch.as_ref());
  let mut fetch_options = fetch_options(submodule, fetch, &callback_error)?;
  let checkout = checkout_builder(options)?;
  fetch_like_clone(&mut fetch_options, options);
  if let Ok(repo) = submodule.open() {
    ensure_submodule_not_sparse(&repo, FIRST_CHECKOUT)?;
  }
  let clone = || {
    let repo = submodule.open()?;
    if !is_unborn(&repo)? {
      return Err(git2::Error::new(
        git2::ErrorCode::GenericError,
        git2::ErrorClass::Invalid,
        "the repository is not empty",
      ));
    }
    if let Some(head) = fetch_new_submodule(&repo, &mut fetch_options)? {
      let transaction = prepare_head(&repo, Some(&head), None)?;
      checkout_first(&repo, &repo.find_commit(head.id)?, checkout, options)?;
      transaction.commit()?;
    }
    Ok(repo)
  };
  let result = clone().map_err(|e| restore_callback_failure(fetch, e));
  Ok(callback_error.check(result)?)
}

pub struct SubmoduleUpdateTask {
  target: SubmoduleTarget,
  init: bool,
  options: Option<SubmoduleUpdateOptions>,
}

#[napi]
impl Task for SubmoduleUpdateTask {
  type Output = ();
  type JsValue = ();

  fn compute(&mut self) -> Result<Self::Output> {
    self
      .target
      .run(|repo, submodule| update_submodule(repo, submodule, self.init, self.options.as_ref()))
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    self.target.reject(env, err)
  }

  fn resolve(&mut self, env: Env, _output: Self::Output) -> Result<Self::JsValue> {
    self.target.reload(env)
  }
}

pub struct SubmoduleCloneTask {
  target: SubmoduleTarget,
  options: Option<SubmoduleUpdateOptions>,
}

#[napi]
impl Task for SubmoduleCloneTask {
  type Output = git2::Repository;
  type JsValue = Repository;

  fn compute(&mut self) -> Result<Self::Output> {
    self
      .target
      .run(|_, submodule| clone_submodule(submodule, self.options.as_ref()))
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    self.target.reject(env, err)
  }

  fn resolve(&mut self, env: Env, output: Self::Output) -> Result<Self::JsValue> {
    self.target.reload(env)?;
    Ok(Repository::new(env, output))
  }
}

impl Submodule {
  fn target(&self) -> crate::Result<SubmoduleTarget> {
    let submodule = self.inner.get()?;
    let path = submodule.path().to_path_buf();
    let index = self.parent.index()?;
    let index_entry = find_index_entry(&*index.get()?, &path).map(|x| (x.mode, x.id));
    Ok(SubmoduleTarget {
      submodule: self.inner.park()?,
      parent: RepositoryLocation::of(&self.parent, self.from_env)?,
      name: std::str::from_utf8(submodule.name_bytes())?.to_string(),
      path,
      index_entry,
    })
  }
}

#[napi]
impl Submodule {
  #[napi(catch_unwind)]
  /// Get the name for the submodule.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   name(): string;
  /// }
  /// ```
  ///
  pub fn name(&self) -> crate::Result<String> {
    let name = std::str::from_utf8(self.inner.get()?.name_bytes())?.to_string();
    Ok(name)
  }

  #[napi(catch_unwind)]
  /// Get the submodule's branch.
  ///ule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   branch(): string | null;
  /// }
  /// ```
  /// @returns The branch name of the submodule. Returns `null` if the branch if the branch is
  /// not yet available.
  pub fn branch(&self) -> crate::Result<Option<String>> {
    util::utf8_string(self.inner.get()?.branch_bytes())
  }

  #[napi(catch_unwind)]
  /// Get the submodule's URL.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   url(): string | null;
  /// }
  /// ```
  ///
  /// @returns The URL of the submodule. Returns `null` if the URL isn't present.
  pub fn url(&self) -> crate::Result<Option<String>> {
    util::utf8_string(self.inner.get()?.opt_url_bytes())
  }

  #[napi(catch_unwind)]
  /// Get the path for the submodule.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   path(): string;
  /// }
  /// ```
  ///
  /// @returns The path for the submodule.
  pub fn path(&self) -> crate::Result<String> {
    Ok(util::path_to_string(self.inner.get()?.path()))
  }

  #[napi(catch_unwind)]
  /// Get the OID for the submodule in the current `HEAD` tree.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   headId(): string | null;
  /// }
  /// ```
  ///
  /// @returns The OID for the submodule in the current `HEAD` tree.
  pub fn head_id(&self) -> crate::Result<Option<String>> {
    Ok(self.inner.get()?.head_id().map(|x| x.to_string()))
  }

  #[napi(catch_unwind)]
  /// Get the OID for the submodule in the index.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   indexId(): string | null;
  /// }
  /// ```
  ///
  /// @returns The OID for the submodule in the index.
  pub fn index_id(&self) -> crate::Result<Option<String>> {
    Ok(self.inner.get()?.index_id().map(|x| x.to_string()))
  }

  #[napi(catch_unwind)]
  /// Get the OID for the submodule in the current working directory.
  ///
  /// This returns the OID that corresponds to looking up `HEAD` in the
  /// checked out submodule. If there are pending changes in the index or
  /// anything else, this won't notice that.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   workdirId(): string | null;
  /// }
  /// ```
  ///
  /// @returns The OID for the submodule in the current working directory.
  pub fn workdir_id(&self) -> crate::Result<Option<String>> {
    Ok(self.inner.get()?.workdir_id().map(|x| x.to_string()))
  }

  #[napi(catch_unwind)]
  /// Get the ignore rule that will be used for the submodule.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   ignoreRule(): SubmoduleIgnore;
  /// }
  /// ```
  ///
  /// @returns The ignore rule that will be used for the submodule.
  pub fn ignore_rule(&self) -> crate::Result<SubmoduleIgnore> {
    Ok(self.inner.get()?.ignore_rule().into())
  }

  #[napi(catch_unwind)]
  /// Get the update rule that will be used for the submodule.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   updateStrategy(): SubmoduleUpdate;
  /// }
  /// ```
  ///
  /// @returns The update rule that will be used for the submodule.
  pub fn update_strategy(&self) -> crate::Result<SubmoduleUpdate> {
    Ok(self.inner.get()?.update_strategy().into())
  }

  #[napi(catch_unwind)]
  /// Copy submodule info into ".git/config" file.
  ///
  /// Just like "git submodule init", this copies information about the
  /// submodule into ".git/config". You can use the accessor functions above
  /// to alter the in-memory git_submodule object and control what is written
  /// to the config, overriding what is in .gitmodules.
  ///
  /// By default, existing entries will not be overwritten, but the `overwrite`
  /// option forces them to be updated.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   init(
  ///     options?: SubmoduleInitOptions | null | undefined,
  ///     signal?: AbortSignal | null | undefined,
  ///   ): Promise<void>;
  /// }
  /// ```
  ///
  /// @param {SubmoduleInitOptions} [options] - Options for the initialization.
  /// @param {AbortSignal} [signal] - Optional AbortSignal to cancel the operation.
  pub fn init(
    &self,
    options: Option<FormerBooleanArg<SubmoduleInitOptions>>,
    signal: Option<AbortSignal>,
  ) -> AsyncTask<SubmoduleInitTask> {
    let task = self.target().map(|target| SubmoduleInitTask {
      target,
      overwrite: options.and_then(|x| x.0.overwrite).unwrap_or_default(),
    });
    AsyncTask::try_with_optional_signal(task, signal)
  }

  #[napi(catch_unwind)]
  /// Set up the subrepository for a submodule in preparation for clone.
  ///
  /// This function can be called to init and set up a submodule repository
  /// from a submodule in preparation to clone it from its remote.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   repoInit(
  ///     options?: SubmoduleRepoInitOptions | null | undefined,
  ///     signal?: AbortSignal | null | undefined,
  ///   ): Promise<Repository>;
  /// }
  /// ```
  ///
  /// @param {SubmoduleRepoInitOptions} [options] - Options for the repository.
  /// @param {AbortSignal} [signal] - Optional AbortSignal to cancel the operation.
  ///
  /// @returns The repository.
  pub fn repo_init(
    &self,
    options: Option<FormerBooleanArg<SubmoduleRepoInitOptions>>,
    signal: Option<AbortSignal>,
  ) -> AsyncTask<SubmoduleRepoInitTask> {
    let task = self.target().map(|target| SubmoduleRepoInitTask {
      target,
      use_gitlink: options.and_then(|x| x.0.use_gitlink).unwrap_or_default(),
    });
    AsyncTask::try_with_optional_signal(task, signal)
  }

  #[napi(
    ts_args_type = "options?: undefined | null, signal?: AbortSignal | undefined | null",
    catch_unwind
  )]
  /// Open the repository for a submodule.
  ///
  /// This will only work if the submodule is checked out into the working
  /// directory.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   open(options?: null | undefined, signal?: AbortSignal | null | undefined): Promise<Repository>;
  /// }
  /// ```
  ///
  /// @param {null} [options] - Reserved for options. There are none yet, so pass `null` before a signal.
  /// @param {AbortSignal} [signal] - Optional AbortSignal to cancel the operation.
  /// @returns The repository.
  pub fn open(&self, _options: Option<NoOptions>, signal: Option<AbortSignal>) -> AsyncTask<SubmoduleOpenTask> {
    let task = self.target().map(|target| SubmoduleOpenTask { target });
    AsyncTask::try_with_optional_signal(task, signal)
  }

  #[napi(catch_unwind)]
  /// Reread submodule info from config, index, and `HEAD`.
  ///
  /// Call this to reread cached submodule information for this submodule if
  /// you have reason to believe that it has changed.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   reload(
  ///     options?: SubmoduleReloadOptions | null | undefined,
  ///     signal?: AbortSignal | null | undefined,
  ///   ): Promise<void>;
  /// }
  /// ```
  ///
  /// @param {SubmoduleReloadOptions} [options] - Options for the reload.
  /// @param {AbortSignal} [signal] - Optional AbortSignal to cancel the operation.
  pub fn reload(
    &self,
    options: Option<FormerBooleanArg<SubmoduleReloadOptions>>,
    signal: Option<AbortSignal>,
  ) -> AsyncTask<SubmoduleReloadTask> {
    let task = self.target().map(|target| SubmoduleReloadTask {
      target,
      force: options.and_then(|x| x.0.force).unwrap_or_default(),
    });
    AsyncTask::try_with_optional_signal(task, signal)
  }

  #[napi(
    ts_args_type = "options?: undefined | null, signal?: AbortSignal | undefined | null",
    catch_unwind
  )]
  /// Copy submodule remote info into submodule repo.
  ///
  /// This copies the information about the submodules URL into the checked
  /// out submodule config, acting like "git submodule sync". This is useful
  /// if you have altered the URL for the submodule (or it has been altered
  /// by a fetch of upstream changes) and you need to update your local repo.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   sync(options?: null | undefined, signal?: AbortSignal | null | undefined): Promise<void>;
  /// }
  /// ```
  ///
  /// @param {null} [options] - Reserved for options. There are none yet, so pass `null` before a signal.
  /// @param {AbortSignal} [signal] - Optional AbortSignal to cancel the operation.
  pub fn sync(&self, _options: Option<NoOptions>, signal: Option<AbortSignal>) -> AsyncTask<SubmoduleSyncTask> {
    let task = self.target().map(|target| SubmoduleSyncTask { target });
    AsyncTask::try_with_optional_signal(task, signal)
  }

  #[napi(catch_unwind)]
  /// Add current submodule HEAD commit to index of superproject.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   addToIndex(writeIndex?: boolean | null | undefined): void;
  /// }
  /// ```
  ///
  /// @param {boolean} [writeIndex] - If is true, then the index file will be immediately written.
  /// Otherwise, you must explicitly call `write()` on an `Index` later on.
  pub fn add_to_index(&self, write_index: Option<bool>) -> crate::Result<()> {
    let mut submodule = self.inner.get_mut()?;
    let index = self.parent.index()?;
    if write_index != Some(true) {
      return index.change_entry(|| {
        let _index = self.inner.change_index()?;
        Ok(submodule.add_to_index(false)?)
      });
    }
    index.save_entries(|| {
      let _index = self.inner.change_index()?;
      guard_index(&self.parent, IndexUse::InMemory)?;
      Ok(submodule.add_to_index(true)?)
    })
  }

  #[napi(catch_unwind)]
  /// Resolve the setup of a new git submodule.
  ///
  /// This should be called on a submodule once you have called add setup and
  /// done the clone of the submodule. This adds the `.gitmodules` file and the
  /// newly cloned submodule to the index to be ready to be committed (but
  /// doesn't actually do the commit).
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   addFinalize(): void;
  /// }
  /// ```
  pub fn add_finalize(&self) -> crate::Result<()> {
    let mut submodule = self.inner.get_mut()?;
    self.parent.index()?.save_entries(|| {
      let _index = self.inner.change_index()?;
      guard_index(&self.parent, IndexUse::InMemory)?;
      Ok(submodule.add_finalize()?)
    })
  }

  #[napi(catch_unwind)]
  /// Update submodule.
  ///
  /// This will clone a missing submodule and check out the subrepository to
  /// the commit specified in the index of the containing repository. If
  /// the submodule repository doesn't contain the target commit, then the
  /// submodule is fetched using the fetch options supplied in options.
  ///
  /// Like `git submodule update --checkout`, this always checks out the commit,
  /// whatever `updateStrategy()` returns. It also updates a submodule whose
  /// strategy is `None`.
  ///
  /// With `options.checkout.dryRun`, it still creates the repository of a submodule that has none, and moves the HEAD of
  /// the submodule. Only the submodule's files stay as they are.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   update(
  ///     options?: SubmoduleUpdateOptions | null | undefined,
  ///     signal?: AbortSignal | null | undefined,
  ///   ): Promise<void>;
  /// }
  /// ```
  ///
  /// @param {SubmoduleUpdateOptions} [options] - Configuration options for the update.
  /// @param {AbortSignal} [signal] - Optional AbortSignal to cancel the operation.
  ///
  /// @throws Throws an `InvalidArg` error if `options.fetch.credential` is missing a field required by its `type`
  /// (`privateKeyPath` for `SSHKeyFromPath`, `privateKey` for `SSHKey`, `password` for `Plain`,
  /// `username` for `Username`),
  /// even if the remote does not require authentication. Throws an error if the update fails.
  /// Throws an error with the code `SparseCheckout`, and changes no file, if the submodule has a sparse checkout and the
  /// update would write files outside it, as `options.checkout.force` and `options.checkout.recreateMissing` always do.
  /// The first checkout of a submodule also throws an error, and changes no file, if its directory has a file that
  /// differs from the one to check out. `options.checkout.force` overwrites such files.
  pub fn update(
    &self,
    options: Option<FormerBooleanArg<SubmoduleUpdateOptions>>,
    signal: Option<AbortSignal>,
    _former_signal: Option<FormerSignalArg>,
  ) -> AsyncTask<SubmoduleUpdateTask> {
    let options = options.map(|x| x.0);
    let task = self.target().map(|target| SubmoduleUpdateTask {
      target,
      init: options.as_ref().and_then(|x| x.init).unwrap_or_default(),
      options,
    });
    AsyncTask::try_with_optional_signal(task, signal)
  }

  #[napi(catch_unwind)]
  /// Perform the clone step for a newly created submodule.
  ///
  /// This performs the necessary `git clone` to setup a newly-created submodule.
  ///
  /// @category Submodule/Methods
  /// @signature
  /// ```ts
  /// class Submodule {
  ///   clone(
  ///     options?: SubmoduleUpdateOptions | null | undefined,
  ///     signal?: AbortSignal | null | undefined,
  ///   ): Promise<Repository>;
  /// }
  /// ```
  ///
  /// @param {SubmoduleUpdateOptions} [options] - The options to use.
  /// @param {AbortSignal} [signal] - Optional AbortSignal to cancel the operation.
  /// @returns The newly created repository object.
  ///
  /// @throws Throws an `InvalidArg` error if `options.fetch.credential` is missing a field required by its `type`
  /// (`privateKeyPath` for `SSHKeyFromPath`, `privateKey` for `SSHKey`, `password` for `Plain`,
  /// `username` for `Username`),
  /// even if the remote does not require authentication. Throws an error if the clone fails.
  /// The first checkout of a submodule also throws an error, and changes no file, if its directory has a file that
  /// differs from the one to check out. `options.checkout.force` overwrites such files.
  pub fn clone(
    &self,
    options: Option<OptionsArg<SubmoduleUpdateOptions>>,
    signal: Option<AbortSignal>,
  ) -> AsyncTask<SubmoduleCloneTask> {
    let task = self.target().map(|target| SubmoduleCloneTask {
      target,
      options: options.map(|x| x.0),
    });
    AsyncTask::try_with_optional_signal(task, signal)
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Set up a new git submodule for checkout.
  ///
  /// This does "git submodule add" up to the fetch and checkout of the
  /// submodule contents. It preps a new submodule, creates an entry in
  /// `.gitmodules` and creates an empty initialized repository either at the
  /// given path in the working directory or in `.git/modules` with a gitlink
  /// from the working directory to the new repo.
  ///
  /// To fully emulate "git submodule add" call this function, then `open()`
  /// the submodule repo and perform the clone step as needed. Lastly, call
  /// `addFinalize()` to wrap up adding the new submodule and `.gitmodules`
  /// to the index to be ready to commit.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   submodule(
  ///     url: string,
  ///     path: string,
  ///     useGitlink?: boolean | null | undefined,
  ///   ): Submodule;
  /// }
  /// ```
  ///
  /// @param {string} url - URL for the submodule's remote.
  /// @param {string} path - Path at which the submodule should be created.
  /// @param {boolean} [useGitlink] - Should workdir contain a gitlink to the repo in
  /// `.git/modules` vs. repo directly in workdir.
  ///
  /// @returns The submodule.
  pub fn submodule(&self, url: String, path: String, use_gitlink: Option<bool>) -> crate::Result<Submodule> {
    let inner = self
      .inner
      .derive(|repo| repo.submodule(&url, Path::new(&path), use_gitlink.unwrap_or_default()))?;
    Ok(Submodule {
      inner,
      parent: self.inner.clone(),
      from_env: self.from_env,
    })
  }

  #[napi(catch_unwind)]
  /// Load all submodules for this repository and return them.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   submodules(): Submodule[];
  /// }
  /// ```
  ///
  /// @returns for this repository.
  pub fn submodules(&self) -> crate::Result<Vec<Submodule>> {
    let mut submodules = vec![];
    for sub in crate::submodule_list::submodules(&*self.inner.get()?)? {
      if let Ok(name) = std::str::from_utf8(sub.name_bytes()) {
        if let Some(submodule) = self.find_submodule(name.to_string())? {
          submodules.push(submodule);
        }
      }
    }
    Ok(submodules)
  }

  #[napi(catch_unwind)]
  /// Lookup submodule information by name or path.
  ///
  /// Given either the submodule name or path (they are usually the same),
  /// this returns a structure describing the submodule.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   getSubmodule(name: string): Submodule;
  /// }
  /// ```
  ///
  /// @param {string} name - The name of or path to the submodule; trailing slashes okay.
  /// @returns The submodule.
  /// @throws If the submodule not found.
  pub fn get_submodule(&self, name: String) -> crate::Result<Submodule> {
    let inner = self.inner.derive(|repo| repo.find_submodule(&name))?;
    Ok(Submodule {
      inner,
      parent: self.inner.clone(),
      from_env: self.from_env,
    })
  }

  #[napi(catch_unwind)]
  /// Lookup submodule information by name or path.
  ///
  /// Given either the submodule name or path (they are usually the same),
  /// this returns a structure describing the submodule.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   findSubmodule(name: string): Submodule | null;
  /// }
  /// ```
  ///
  /// @param {string} name - The name of or path to the submodule; trailing slashes okay.
  /// @returns The submodule. Returns `null` if the submodule is not found, also when there is
  /// a repository at the path that is not a submodule.
  /// @throws Throws the same error as `getSubmodule` for any other failure, such as a `.gitmodules` that cannot be parsed.
  pub fn find_submodule(&self, name: String) -> crate::Result<Option<Submodule>> {
    match self.get_submodule(name) {
      // libgit2 found a repository at the path, but no submodule.
      Err(crate::Error::Git2(e)) if e.code() == git2::ErrorCode::Exists => Ok(None),
      result => find(result),
    }
  }

  #[napi(catch_unwind)]
  /// Get the status for a submodule.
  ///
  /// This looks at a submodule and tries to determine the status.  It
  /// will return a combination of the `SubmoduleStatus` values.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   submoduleStatus(name: string, ignore: SubmoduleIgnore): number;
  /// }
  /// ```
  ///
  /// @param {string} name - The name of the submodule.
  /// @param {SubmoduleIgnore} ignore - The ignore rules to follow.
  /// @returns The combination of the `SubmoduleStatus` values.
  ///
  /// @example
  /// ```ts
  /// import { openRepository, submoduleStatusContains, SubmoduleStatus } from 'es-git';
  ///
  /// const repo = await openRepository('...');
  /// const status = repo.submoduleStatus('mysubmodule', 'None');
  ///
  /// console.log(
  ///   submoduleStatusContains(status, SubmoduleStatus.InHead | SubmoduleStatus.InIndex)
  /// ); // true
  /// ```
  pub fn submodule_status(&self, name: String, ignore: SubmoduleIgnore) -> crate::Result<u32> {
    let status = self.inner.get()?.submodule_status(&name, ignore.into())?.bits();
    Ok(status)
  }

  #[napi(catch_unwind)]
  /// Set the ignore rule for the submodule in the configuration
  ///
  /// This does not affect any currently-loaded instances.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   submoduleSetIgnore(name: string, ignore: SubmoduleIgnore): void;
  /// }
  /// ```
  ///
  /// @param {string} name - The name of the submodule.
  /// @param {SubmoduleIgnore} ignore - The new value for the ignore rule.
  pub fn submodule_set_ignore(&self, name: String, ignore: SubmoduleIgnore) -> crate::Result<()> {
    self.inner.get_mut()?.submodule_set_ignore(&name, ignore.into())?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Set the update rule for the submodule in the configuration
  ///
  /// This setting won't affect any existing instances.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   submoduleSetUpdate(name: string, update: SubmoduleUpdate): void;
  /// }
  /// ```
  ///
  /// @param {string} name - The name of the submodule.
  /// @param {SubmoduleUpdate} update - The new value to use.
  pub fn submodule_set_update(&self, name: String, update: SubmoduleUpdate) -> crate::Result<()> {
    self.inner.get_mut()?.submodule_set_update(&name, update.into())?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Set the URL for the submodule in the configuration
  ///
  /// After calling this, you may wish to call `Submodule#sync()` to write
  /// the changes to the checked out submodule repository.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   submoduleSetUrl(name: string, url: string): void;
  /// }
  /// ```
  ///
  /// @param {string} name - The name of the submodule to configure.
  /// @param {string} url - URL that should be used for the submodule.
  pub fn submodule_set_url(&self, name: String, url: String) -> crate::Result<()> {
    self.inner.get_mut()?.submodule_set_url(&name, &url)?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Set the branch for the submodule in the configuration
  ///
  /// After calling this, you may wish to call `Submodule#sync()` to write
  /// the changes to the checked out submodule repository.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   submoduleSetBranch(name: string, branchName: string): void;
  /// }
  /// ```
  ///
  /// @param {string} name - The name of the submodule to configure.
  /// @param {string} branchName - Branch that should be used for the submodule
  pub fn submodule_set_branch(&self, name: String, branch_name: String) -> crate::Result<()> {
    self.inner.get_mut()?.submodule_set_branch(&name, &branch_name)?;
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::{join_url, with_forward_slashes};

  #[test]
  fn converts_windows_paths() {
    let cases = [
      (r"C:\repos\child", "C:/repos/child"),
      (r"\\?\C:\repos\child", "C:/repos/child"),
      (r"\\server\share\child", "//server/share/child"),
      (r"\\?\UNC\server\share\child", "//server/share/child"),
    ];
    for (path, expected) in cases {
      assert_eq!(with_forward_slashes(path), expected);
    }
  }

  #[test]
  fn joins_relative_urls() {
    let cases = [
      ("https://host/a/repo", "../lib", Some("https://host/a/lib")),
      ("https://host/a/repo/", "./lib/", Some("https://host/a/repo/lib")),
      ("https://host/repo", "../../../lib", None),
      ("git@host:a/repo.git", "../../b/lib", Some("git@host:b/lib")),
      ("git@host:repo", "../lib", Some("git@host:lib")),
      ("host:/a/repo", "../lib", Some("host:/a/lib")),
      ("/a/repo", "../lib", Some("/a/lib")),
      ("/repo", "../../lib", None),
      ("C:/a/repo", "../lib", Some("C:/a/lib")),
      #[cfg(windows)]
      (r"C:\a\repo", "../lib", Some("C:/a/lib")),
      #[cfg(not(windows))]
      (r"/a\b/repo", "../lib", Some(r"/a\b/lib")),
      ("//server/share/repo", "../lib", Some("//server/share/lib")),
      ("../repo", "../lib", Some("../lib")),
      ("repo", "../../lib", None),
      ("../repo", "../../lib", None),
    ];
    for (base, relative, expected) in cases {
      assert_eq!(join_url(base, relative).as_deref(), expected, "{base} {relative}");
    }
  }
}
