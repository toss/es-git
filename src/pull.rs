use crate::abort::{check_aborted, may_continue_checkout, stoppable, AbortSignal, AsyncTask};
use crate::error::PullConflictCode;
use crate::handle::Parked;
use crate::merge::MergeOptions;
use crate::options::OptionsArg;
use crate::remote::{CallbackError, FetchOptions};
use crate::repository::{Repository, RepositoryLocation};
use crate::signature::{configured_signature, SignaturePayload};
use crate::util::RenamedPullSignature;
use git2::{ErrorCode, Oid};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

#[napi(string_enum)]
/// How `pull()` reconciles the local branch with the fetched branch.
///
/// - `FfOnly`: Only fast-forward. Throws when the branches have diverged.
/// - `Merge`: Fast-forward when possible, otherwise create a merge commit. With `pull.ff=false` in git config, a merge commit is created even when a fast-forward is possible.
/// - `Rebase`: Fast-forward when possible, otherwise replay the local commits on top of the fetched branch.
pub enum PullStrategy {
  FfOnly,
  Merge,
  Rebase,
}

#[napi(string_enum)]
/// Outcome of `pull()`.
///
/// - `UpToDate`: The local branch already contains the fetched commit. Nothing changed.
/// - `FastForward`: The local branch was moved forward to the fetched commit, or created when it was unborn.
/// - `Merge`: A merge commit was created.
/// - `Rebase`: The local commits were replayed on top of the fetched commit.
/// - `Conflict`: The merge or rebase stopped on conflicts. For a merge, `MERGE_HEAD` and the conflicts in the index are left in place. For a rebase, the rebase is left in progress so it can be continued with `openRebase()` or aborted.
pub enum PullStatus {
  UpToDate,
  FastForward,
  Merge,
  Rebase,
  Conflict,
}

#[napi(object, object_to_js = false)]
/// Options for `pull()`.
pub struct PullOptions {
  /// Name of the remote to fetch from.
  ///
  /// Defaults to `branch.<name>.remote` of the current branch.
  pub remote: Option<String>,
  /// Remote branch to fetch and integrate, such as `main` or `refs/heads/main`.
  ///
  /// Defaults to `branch.<name>.merge` of the current branch when `remote` is not given
  /// or is the configured remote of the current branch.
  pub branch: Option<String>,
  /// How to reconcile the local branch with the fetched branch.
  ///
  /// When omitted, git config decides with git's precedence: `pull.ff=only` first, then
  /// `branch.<name>.rebase`, then `pull.rebase`, then `pull.ff`. With none of them set,
  /// only fast-forwards are allowed and diverged branches throw.
  pub strategy: Option<PullStrategy>,
  /// Options for the fetch (credentials, proxy, depth, callbacks, ...).
  pub fetch: Option<FetchOptions>,
  /// Author and committer of the merge commit, or committer of the rebased commits.
  ///
  /// Defaults to the repository's default signature (`user.name` / `user.email`).
  pub committer: Option<SignaturePayload>,
  #[napi(skip_typescript)]
  pub signature: Option<RenamedPullSignature>,
  /// Options for the merge, or for each step of the rebase.
  ///
  /// `failOnConflict: true` is not supported and throws.
  pub merge_options: Option<MergeOptions>,
}

#[napi(object)]
/// Result of `pull()`.
pub struct PullResult {
  /// What `pull()` did.
  pub status: PullStatus,
  /// Commit id HEAD points to after the pull.
  pub head: String,
  /// Commit id HEAD pointed to before the pull. Not set when the branch was unborn.
  pub previous_head: Option<String>,
  /// Commit id fetched from the remote branch.
  pub fetch_head: String,
  /// Strategy that was used, after applying git config.
  pub strategy: PullStrategy,
}

pub struct PullTask {
  repo: Parked<git2::Repository>,
  location: RepositoryLocation,
  options: Option<PullOptions>,
  /// Problems that only the handle `pull()` was called on can show. `compute` opens its own.
  precheck: Result<()>,
  started: bool,
}

impl PullTask {
  fn reload_index(&self, env: Env) -> Result<()> {
    let _index = self.repo.change_index(env)?;
    let reload = |repo: &mut git2::Repository| repo.index()?.read(false);
    self.repo.with_mut(env, reload)?.map_err(git)
  }
}

#[napi]
impl Task for PullTask {
  type Output = PullResult;
  type JsValue = PullResult;

  fn compute(&mut self) -> Result<Self::Output> {
    std::mem::replace(&mut self.precheck, Ok(()))?;
    self.started = true;
    let repo = self.location.open().map_err(git)?;
    pull(&repo, self.options.take())
  }

  fn resolve(&mut self, env: Env, output: Self::Output) -> Result<Self::JsValue> {
    self.reload_index(env)?;
    Ok(output)
  }

  fn reject(&mut self, env: Env, mut err: Error) -> Result<Self::JsValue> {
    if !self.started {
      return Err(crate::error::reject(env, err));
    }
    if let Err(reload) = self.reload_index(env) {
      err.reason = format!("{}; the index could not be re-read: {}", err.reason, reload.reason);
    }
    Err(crate::error::reject(env, err))
  }
}

impl Repository {
  /// Checks what only this handle can show. `compute` opens its own.
  fn check_handle(&self) -> crate::Result<Result<()>> {
    let repo = self.inner.get()?;
    if repo.is_bare() {
      return Ok(Err(pull_error("cannot pull into a bare repository".to_string())));
    }
    if self.from_env {
      return Ok(Err(pull_error(
        "a repository opened with `fromEnv` is not supported; open it without `fromEnv` to pull".to_string(),
      )));
    }
    let _index = self.inner.change_index()?;
    Ok(ensure_index_saved(&repo))
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Fetch a branch from a remote and integrate it into the current branch, like `git pull`.
  ///
  /// The remote and branch default to the upstream of the current branch
  /// (`branch.<name>.remote` and `branch.<name>.merge`). The strategy defaults to git config
  /// (`pull.ff`, `branch.<name>.rebase`, `pull.rebase`); with none of them set, only a
  /// fast-forward is allowed.
  ///
  /// A pull never overwrites local changes: when it would, it throws before the branch is moved.
  /// Like in git, a merge requires that nothing is staged, and ignored files are not protected: if
  /// the pull writes a file at the same path, it replaces the ignored one, also when a rebase
  /// replays a commit that stopped tracking the file. A pull that would have to delete a directory with untracked or ignored files in it, or a submodule that is
  /// checked out, throws instead.
  ///
  /// On a merge conflict, `MERGE_HEAD` and the conflicts in the
  /// index are left in place. On a rebase conflict, the rebase is left in progress so it can be
  /// continued with `openRebase()` or aborted. A rebase requires a clean working tree and
  /// index, and only replays local commits: the fork point is computed from the reflog of the
  /// remote-tracking branch, so commits the upstream rewrote or dropped are not replayed.
  ///
  /// The work runs on a worker thread with its own handle to the repository; do not use
  /// this repository from JavaScript until the returned promise settles. The index of this
  /// `Repository` is re-read when it settles, so save changes to it with `Index.write()` first:
  /// `pull()` throws if it finds unsaved ones. It cannot find them if another process has written
  /// the index file in the meantime, and they are lost. With `index.skipHash` set, `pull()` also
  /// throws if another process has written the index file since this `Repository` read it; call
  /// `Index.read(true)` first.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   pull(options?: PullOptions | undefined | null, signal?: AbortSignal | undefined | null): Promise<PullResult>;
  /// }
  /// ```
  ///
  /// @param {PullOptions} [options] - Options for the pull.
  /// @param {AbortSignal} [signal] - Abort signal. A merge or rebase that has begun is finished.
  ///
  /// @returns A `PullResult`: `status` says what the pull did, `head` and `previousHead` are the
  /// commit ids of HEAD after and before it (`previousHead` is not set for an unborn branch),
  /// `fetchHead` is the fetched commit id, and `strategy` is the strategy used after applying git config.
  ///
  /// @throws Throws without changing the local branch when the repository is bare, another
  /// operation (merge, rebase, ...) is in progress, the index has conflicts, HEAD is detached and
  /// `remote` or `branch` is missing, the current branch has no upstream, `branch` is not a valid
  /// branch name, `mergeOptions.failOnConflict` is `true`, `pull.rebase` is `merges` or
  /// `interactive`, the fetch fails, the branches have diverged with the `FfOnly` strategy, a
  /// rebase is requested with uncommitted changes, a merge is needed and something is staged or
  /// the histories have no common ancestor, local changes would be overwritten, a file that needs an
  /// update is read-only, a conflict cannot be written because `<path>.lock` exists (such as
  /// `Gemfile.lock` for `Gemfile`), the index is locked or has unsaved changes, HEAD or its branch changes during the fetch, the repository was opened with
  /// `fromEnv`, or a signature is needed and none is configured. When the index has conflicts, or uncommitted changes
  /// are in the way, the error is a `PullConflictError` and its `conflicts` lists the files.
  /// @throws Throws after something changed when a later step fails; nothing is rolled back and
  /// the message says what is left: a rebase that stops with an error is still in progress and
  /// should be aborted, a checkout that fails halfway leaves some files changed, and a
  /// merge whose commit cannot be created leaves `MERGE_HEAD` and the merged index in place.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('/path/to/repo');
  ///
  /// // Pull the upstream of the current branch, following git config.
  /// const result = await repo.pull();
  /// console.log(result.status); // "FastForward"
  ///
  /// // Pull "main" from "origin" with a rebase.
  /// const rebased = await repo.pull({ remote: 'origin', branch: 'main', strategy: 'Rebase' });
  /// if (rebased.status === 'Conflict') {
  ///   // Resolve the conflicts, then continue or abort the rebase.
  ///   const rebase = repo.openRebase();
  ///   rebase.abort();
  /// }
  /// ```
  pub fn pull(&self, options: Option<OptionsArg<PullOptions>>, signal: Option<AbortSignal>) -> AsyncTask<PullTask> {
    let options = options.map(|x| x.0);
    let task = RepositoryLocation::of(&self.inner, self.from_env).and_then(|location| {
      Ok(PullTask {
        precheck: self.check_handle()?,
        started: false,
        repo: self.inner.park()?,
        location,
        options,
      })
    });
    AsyncTask::try_with_optional_signal(task, signal)
  }
}

fn git(e: git2::Error) -> Error {
  crate::Error::from(e).into()
}

fn pull_error(message: String) -> Error {
  Error::new(Status::GenericFailure, format!("pull: {message}"))
}

fn invalid_option(message: String) -> Error {
  Error::new(Status::InvalidArg, format!("pull: {message}"))
}

fn conflict_error(code: PullConflictCode, message: String, conflicts: &BTreeSet<Vec<u8>>) -> Error {
  crate::Error::PullConflict {
    code,
    message: format!("pull: {message}"),
    conflicts: conflicts
      .iter()
      .map(|x| String::from_utf8_lossy(x).into_owned())
      .collect(),
  }
  .into()
}

/// The error for local changes that `blocking` names. Its `conflicts` also has the other ones at `touched` paths, so
/// that the caller learns about all of them at once.
fn local_changes_error(
  repo: &git2::Repository,
  message: String,
  mut blocking: BTreeSet<Vec<u8>>,
  touched: &Touched,
) -> Error {
  // `blocking` is enough for a correct error, so a failure here does not replace it.
  blocking.extend(edited_files(repo, touched).unwrap_or_default());
  blocking.extend(files_in_the_way(repo, touched).unwrap_or_default());
  blocking.extend(staged_files(repo, touched).unwrap_or_default());
  conflict_error(PullConflictCode::LocalChanges, message, &blocking)
}

/// Files at `touched` paths whose index entry differs from HEAD.
fn staged_files(repo: &git2::Repository, touched: &Touched) -> std::result::Result<BTreeSet<Vec<u8>>, git2::Error> {
  let head_tree = match repo.head() {
    Ok(head) => Some(head.peel_to_tree()?),
    Err(e) if e.code() == ErrorCode::UnbornBranch => None,
    Err(e) => return Err(e),
  };
  let mut staged = unlike_tree(&repo.index()?, head_tree.as_ref())?;
  staged.retain(|x| touched.paths.contains(x));
  Ok(staged)
}

/// Tracked files at `touched` paths whose working file differs from the index.
fn edited_files(repo: &git2::Repository, touched: &Touched) -> std::result::Result<BTreeSet<Vec<u8>>, git2::Error> {
  if touched.paths.is_empty() {
    return Ok(BTreeSet::new());
  }
  let mut options = exact_paths(&touched.paths);
  options.include_untracked(false).include_ignored(false);
  Ok(changed_paths(&repo.diff_index_to_workdir(None, Some(&mut options))?))
}

/// The pull works on the index file, so changes that exist only in this handle's index would be lost.
///
/// libgit2 tracks unsaved changes but does not expose them, so this compares the entries with the file. A difference
/// can also mean that another process wrote the file: `read(false)` then replaces the entries, and keeps them
/// otherwise. Without a checksum in the file it always replaces them, so the two cases cannot be told apart.
fn ensure_index_saved(repo: &git2::Repository) -> Result<()> {
  let mut index = repo.index().map_err(git)?;
  let Some(path) = index.path().map(Path::to_path_buf) else {
    return Ok(());
  };
  let saved = git2::Index::open(&path).map_err(git)?;
  if same_entries(&index, &saved) {
    return Ok(());
  }
  if has_checksum(&path)? {
    index.read(false).map_err(git)?;
    if same_entries(&index, &saved) {
      return Ok(());
    }
  }
  Err(pull_error(
    "the index has unsaved changes; call `write()` on it, or `read(true)` to discard them, first".to_string(),
  ))
}

/// git writes zeros in place of the checksum at the end of the file when `index.skipHash` is set.
fn has_checksum(index: &Path) -> Result<bool> {
  const CHECKSUM_START: SeekFrom = SeekFrom::End(-20);
  let mut checksum = [0; 20];
  File::open(index)
    .and_then(|mut x| {
      x.seek(CHECKSUM_START)?;
      x.read_exact(&mut checksum)
    })
    .map_err(|e| pull_error(format!("could not read the index file: {e}")))?;
  Ok(checksum != [0; 20])
}

/// Whether two indexes hold the same content, ignoring cached file stats.
///
/// The index of a repository with `core.ignorecase` is ordered differently from one opened by its path. Version 2 turns
/// into 3 in the file, but not in memory, when an entry needs extended flags.
fn same_entries(a: &git2::Index, b: &git2::Index) -> bool {
  const ASSUME_UNCHANGED: u16 = 0x8000;
  const INTENT_TO_ADD_AND_SKIP_WORKTREE: u16 = 0x6000;
  let content = |x: git2::IndexEntry| {
    (
      x.path,
      x.id,
      x.mode,
      x.flags & (STAGE_MASK | ASSUME_UNCHANGED),
      x.flags_extended & INTENT_TO_ADD_AND_SKIP_WORKTREE,
    )
  };
  let sorted = |index: &git2::Index| {
    let mut entries = index.iter().map(content).collect::<Vec<_>>();
    entries.sort_unstable();
    entries
  };
  a.version().max(3) == b.version().max(3) && a.len() == b.len() && sorted(a) == sorted(b)
}

#[derive(PartialEq, Eq)]
enum Head {
  Branch { refname: String, oid: Option<Oid> },
  Detached(Oid),
}

impl Head {
  fn read(repo: &git2::Repository) -> Result<Self> {
    let head = repo.find_reference("HEAD").map_err(git)?;
    let Some(refname) = head.symbolic_target() else {
      let oid = head
        .target()
        .ok_or_else(|| pull_error("HEAD does not point to a commit".to_string()))?;
      return Ok(Self::Detached(oid));
    };
    if !refname.starts_with("refs/heads/") {
      return Err(pull_error(format!("HEAD points to '{refname}', which is not a branch")));
    }
    let oid = match repo.refname_to_id(refname) {
      Ok(oid) => Some(oid),
      Err(e) if e.code() == ErrorCode::NotFound => None,
      Err(e) => return Err(git(e)),
    };
    Ok(Self::Branch {
      refname: refname.to_string(),
      oid,
    })
  }

  fn oid(&self) -> Option<Oid> {
    match self {
      Self::Branch { oid, .. } => *oid,
      Self::Detached(oid) => Some(*oid),
    }
  }

  fn branch_name(&self) -> Option<&str> {
    match self {
      Self::Branch { refname, .. } => refname.strip_prefix("refs/heads/"),
      Self::Detached(_) => None,
    }
  }

  fn refname(&self) -> &str {
    match self {
      Self::Branch { refname, .. } => refname,
      Self::Detached(_) => "HEAD",
    }
  }
}

struct Upstream {
  remote: String,
  merge_ref: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Plan {
  FfOnly,
  Merge { no_ff: bool },
  Rebase,
}

impl Plan {
  fn strategy(self) -> PullStrategy {
    match self {
      Self::FfOnly => PullStrategy::FfOnly,
      Self::Merge { .. } => PullStrategy::Merge,
      Self::Rebase => PullStrategy::Rebase,
    }
  }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PullFf {
  True,
  False,
  Only,
}

fn pull(repo: &git2::Repository, options: Option<PullOptions>) -> Result<PullResult> {
  let PullOptions {
    remote,
    branch,
    strategy,
    fetch,
    committer,
    merge_options,
    signature: _,
  } = options.unwrap_or(PullOptions {
    remote: None,
    branch: None,
    strategy: None,
    fetch: None,
    committer: None,
    merge_options: None,
    signature: None,
  });
  if merge_options.as_ref().and_then(|x| x.fail_on_conflict) == Some(true) {
    return Err(invalid_option(
      "`mergeOptions.failOnConflict` is not supported".to_string(),
    ));
  }
  if let Some(payload) = &committer {
    git2::Signature::try_from(payload.clone())?;
  }
  ensure_can_pull(repo)?;

  let head = Head::read(repo)?;
  let config = repo.config().and_then(|mut x| x.snapshot()).map_err(git)?;
  let upstream = resolve_upstream(&config, &head, remote, branch)?;
  let plan = resolve_plan(&config, strategy, head.branch_name())?;

  let fork_point = match (plan, head.oid()) {
    (Plan::Rebase, Some(head_oid)) => {
      ensure_clean_for_rebase(repo, head_oid)?;
      match tracking_ref(repo, &upstream)? {
        Some(tracking) => find_fork_point(repo, &tracking, head_oid)?,
        None => None,
      }
    }
    _ => None,
  };

  let (fetch_head, url) = fetch_upstream(repo, &upstream, fetch.as_ref())?;
  check_aborted().map_err(git)?;
  let previous_head = head.oid();
  let result = |status: PullStatus, new_head: Oid| PullResult {
    status,
    head: new_head.to_string(),
    previous_head: previous_head.map(|x| x.to_string()),
    fetch_head: fetch_head.to_string(),
    strategy: plan.strategy(),
  };

  let Some(head_oid) = previous_head else {
    ensure_unchanged(repo, &head)?;
    fast_forward(repo, &head, fetch_head)?;
    return Ok(result(PullStatus::FastForward, fetch_head));
  };

  let drops_upstream_commits = match (plan, fork_point) {
    (Plan::Rebase, Some(fork_point)) => {
      fork_point != fetch_head && !repo.graph_descendant_of(fetch_head, fork_point).map_err(git)?
    }
    _ => false,
  };
  let contains_fetched = head_oid == fetch_head || repo.graph_descendant_of(head_oid, fetch_head).map_err(git)?;
  if contains_fetched && !drops_upstream_commits {
    ensure_unchanged(repo, &head)?;
    return Ok(result(PullStatus::UpToDate, head_oid));
  }

  let can_fast_forward = repo.graph_descendant_of(fetch_head, head_oid).map_err(git)?;
  match plan {
    Plan::Merge { no_ff: false } | Plan::Rebase | Plan::FfOnly if can_fast_forward => {
      ensure_unchanged(repo, &head)?;
      fast_forward(repo, &head, fetch_head)?;
      Ok(result(PullStatus::FastForward, fetch_head))
    }
    Plan::FfOnly => Err(pull_error(format!(
      "not possible to fast-forward: '{}' and '{}' from '{}' have diverged; \
       pass `strategy: 'Merge'` or `strategy: 'Rebase'` to reconcile them",
      head.refname(),
      upstream.merge_ref,
      upstream.remote,
    ))),
    Plan::Merge { .. } => {
      ensure_related(repo, head_oid, fetch_head)?;
      let signature = resolve_signature(repo, committer)?;
      let their = repo
        .annotated_commit_from_fetchhead(&upstream.merge_ref, &url, &fetch_head)
        .map_err(git)?;
      let mut merge_options = merge_options.map(git2::MergeOptions::from);
      ensure_unchanged(repo, &head)?;
      let merged = merged_index(repo, head_oid, fetch_head, merge_options.as_ref()).map_err(git)?;
      let touched = merge_paths(repo, head_oid, &merged).map_err(git)?;
      ensure_nothing_staged(repo, head_oid, &touched)?;
      ensure_can_check_out(repo, &touched)?;
      ensure_can_write_conflicts(repo, &merged)?;
      // Stopping any later would leave the merge half done.
      check_aborted().map_err(git)?;
      repo
        .merge(&[&their], merge_options.as_mut(), None)
        .map_err(|e| checkout_error("merge failed", repo, Some(head_oid), &touched, BTreeSet::new(), &e))?;
      let status = commit_merge(repo, head_oid, fetch_head, &signature)?;
      let new_head = match status {
        PullStatus::Conflict => head_oid,
        _ => repo.refname_to_id("HEAD").map_err(git)?,
      };
      Ok(result(status, new_head))
    }
    Plan::Rebase => {
      let signature = resolve_signature(repo, committer)?;
      let replay_base = replay_base(repo, head_oid, fetch_head, fork_point)?;
      ensure_unchanged(repo, &head)?;
      ensure_clean_for_rebase(repo, head_oid)?;
      let touched = rebase_paths(repo, head_oid, fetch_head, replay_base).map_err(git)?;
      ensure_can_check_out(repo, &touched)?;
      let replay = Replay {
        head: head_oid,
        base: replay_base,
        onto: fetch_head,
        signature,
        merge_options,
      };
      ensure_can_replay(repo, &replay, &touched)?;
      // Stopping any later would leave the rebase half done.
      check_aborted().map_err(git)?;
      let status = rebase(repo, &replay, &touched)?;
      let new_head = repo.refname_to_id("HEAD").map_err(git)?;
      Ok(result(status, new_head))
    }
  }
}

fn ensure_can_pull(repo: &git2::Repository) -> Result<()> {
  let mut index = repo.index().map_err(git)?;
  index.read(false).map_err(git)?;
  if index.has_conflicts() {
    return Err(conflict_error(
      PullConflictCode::Index,
      "the index has unresolved conflicts; resolve them first".to_string(),
      &conflicted_paths(&index).map_err(git)?,
    ));
  }
  let state = repo.state();
  if state != git2::RepositoryState::Clean {
    return Err(pull_error(format!(
      "another operation is in progress ({state:?}); finish or abort it first"
    )));
  }
  Ok(())
}

fn conflicted_paths(index: &git2::Index) -> std::result::Result<BTreeSet<Vec<u8>>, git2::Error> {
  let mut paths = BTreeSet::new();
  for conflict in index.conflicts()? {
    let conflict = conflict?;
    let sides = [conflict.ancestor, conflict.our, conflict.their];
    paths.extend(sides.into_iter().flatten().map(|x| x.path));
  }
  Ok(paths)
}

fn ensure_related(repo: &git2::Repository, head: Oid, fetched: Oid) -> Result<()> {
  match repo.merge_base(head, fetched) {
    Ok(_) => Ok(()),
    Err(e) if e.code() == ErrorCode::NotFound => Err(pull_error(if repo.is_shallow() {
      format!(
        "no common ancestor of {head} and {fetched} was found; the repository is shallow, \
         so it may be missing from the local history. Fetch more history first"
      )
    } else {
      format!("refusing to merge unrelated histories: {head} and {fetched} have no common ancestor")
    })),
    Err(e) => Err(git(e)),
  }
}

/// The fetch can take long enough for another process to switch branches, commit or start a merge.
fn ensure_unchanged(repo: &git2::Repository, head: &Head) -> Result<()> {
  ensure_can_pull(repo)?;
  if Head::read(repo)? != *head {
    return Err(pull_error(format!(
      "HEAD or '{}' was changed while fetching; nothing was integrated",
      head.refname()
    )));
  }
  Ok(())
}

fn ensure_clean_for_rebase(repo: &git2::Repository, head: Oid) -> Result<()> {
  let mut options = git2::StatusOptions::new();
  options
    .include_untracked(false)
    .include_ignored(false)
    .exclude_submodules(true);
  let statuses = repo.statuses(Some(&mut options)).map_err(git)?;
  let mut uncommitted = staged_since(repo, head).map_err(git)?;
  uncommitted.extend(
    statuses
      .iter()
      .filter(|x| x.status() != git2::Status::CURRENT)
      .map(|x| x.path_bytes().to_vec()),
  );
  if uncommitted.is_empty() {
    return Ok(());
  }
  Err(conflict_error(
    PullConflictCode::LocalChanges,
    "cannot pull with rebase: the working tree or index has uncommitted changes; commit or stash them first"
      .to_string(),
    &uncommitted,
  ))
}

fn read_config(config: &git2::Config, key: &str) -> Result<Option<String>> {
  match config.get_string(key) {
    Ok(value) => Ok(Some(value)),
    Err(e) if e.code() == ErrorCode::NotFound => Ok(None),
    Err(e) => Err(git(e)),
  }
}

fn resolve_upstream(
  config: &git2::Config,
  head: &Head,
  remote: Option<String>,
  branch: Option<String>,
) -> Result<Upstream> {
  if let Some(remote) = &remote {
    ensure_remote_name(remote)?;
  }
  let Some(branch_name) = head.branch_name() else {
    let (Some(remote), Some(branch)) = (remote, branch) else {
      return Err(pull_error(
        "HEAD is detached; pass both `remote` and `branch` to pull into it".to_string(),
      ));
    };
    return Upstream::new(remote, &branch);
  };
  let configured_remote = read_config(config, &format!("branch.{branch_name}.remote"))?;
  let no_tracking = || {
    pull_error(format!(
      "There is no tracking information for the current branch '{branch_name}'. \
       Please specify which branch you want to merge with by passing `remote` and `branch`, \
       or set `branch.{branch_name}.remote` and `branch.{branch_name}.merge`"
    ))
  };
  let remote = match remote.or_else(|| configured_remote.clone()) {
    Some(remote) => remote,
    None => return Err(no_tracking()),
  };
  let branch = match branch {
    Some(branch) => branch,
    None if configured_remote.as_deref() == Some(remote.as_str()) => {
      read_config(config, &format!("branch.{branch_name}.merge"))?.ok_or_else(no_tracking)?
    }
    None => {
      return Err(pull_error(format!(
        "'{remote}' is not the configured remote of '{branch_name}'; pass `branch`"
      )))
    }
  };
  Upstream::new(remote, &branch)
}

fn ensure_remote_name(remote: &str) -> Result<()> {
  if remote.contains('\0') || !git2::Remote::is_valid_name(remote) {
    return Err(invalid_option(format!("'{remote}' is not a valid remote name")));
  }
  Ok(())
}

impl Upstream {
  fn new(remote: String, branch: &str) -> Result<Self> {
    ensure_remote_name(&remote)?;
    let merge_ref = if branch.starts_with("refs/") {
      branch.to_string()
    } else {
      format!("refs/heads/{branch}")
    };
    if merge_ref.contains('\0') || !git2::Reference::is_valid_name(&merge_ref) {
      return Err(invalid_option(format!("'{branch}' is not a valid branch name")));
    }
    Ok(Self { remote, merge_ref })
  }
}

fn resolve_plan(config: &git2::Config, strategy: Option<PullStrategy>, branch: Option<&str>) -> Result<Plan> {
  let pull_ff = read_pull_ff(config)?;
  let no_ff = pull_ff == Some(PullFf::False);
  if let Some(strategy) = strategy {
    return Ok(match strategy {
      PullStrategy::FfOnly => Plan::FfOnly,
      PullStrategy::Merge => Plan::Merge { no_ff },
      PullStrategy::Rebase => Plan::Rebase,
    });
  }
  if pull_ff == Some(PullFf::Only) {
    return Ok(Plan::FfOnly);
  }
  let branch_rebase = match branch {
    Some(branch) => read_pull_rebase(config, &format!("branch.{branch}.rebase"))?,
    None => None,
  };
  let rebase = match branch_rebase {
    Some(rebase) => Some(rebase),
    None => read_pull_rebase(config, "pull.rebase")?,
  };
  Ok(match (rebase, pull_ff) {
    (Some(true), _) => Plan::Rebase,
    (Some(false), _) | (None, Some(_)) => Plan::Merge { no_ff },
    (None, None) => Plan::FfOnly,
  })
}

fn read_pull_ff(config: &git2::Config) -> Result<Option<PullFf>> {
  let Some(value) = read_config(config, "pull.ff")? else {
    return Ok(None);
  };
  if value.eq_ignore_ascii_case("only") {
    return Ok(Some(PullFf::Only));
  }
  match git2::Config::parse_bool(value.as_str()) {
    Ok(true) => Ok(Some(PullFf::True)),
    Ok(false) => Ok(Some(PullFf::False)),
    Err(_) => Err(pull_error(format!("invalid value for `pull.ff`: '{value}'"))),
  }
}

fn read_pull_rebase(config: &git2::Config, key: &str) -> Result<Option<bool>> {
  let Some(value) = read_config(config, key)? else {
    return Ok(None);
  };
  if let Ok(rebase) = git2::Config::parse_bool(value.as_str()) {
    return Ok(Some(rebase));
  }
  match value.to_ascii_lowercase().as_str() {
    "merges" | "m" | "interactive" | "i" => Err(pull_error(format!(
      "`{key}={value}` is not supported; set it to true or false, or pass `strategy`"
    ))),
    _ => Err(pull_error(format!("invalid value for `{key}`: '{value}'"))),
  }
}

fn tracking_ref(repo: &git2::Repository, upstream: &Upstream) -> Result<Option<String>> {
  let remote = repo.find_remote(&upstream.remote).map_err(git)?;
  for spec in remote.refspecs() {
    if spec.direction() != git2::Direction::Fetch || spec.dst().is_none() || !spec.src_matches(&upstream.merge_ref) {
      continue;
    }
    let tracking = spec.transform(&upstream.merge_ref).map_err(git)?;
    return Ok(tracking.as_str().map(str::to_string));
  }
  Ok(None)
}

/// git's `merge-base --fork-point`: the single merge base of HEAD and every commit the
/// remote-tracking branch has pointed to, accepted only if it is one of those commits.
fn find_fork_point(repo: &git2::Repository, tracking: &str, head: Oid) -> Result<Option<Oid>> {
  let reflog = match repo.reflog(tracking) {
    Ok(reflog) => reflog,
    Err(e) if e.code() == ErrorCode::NotFound => return Ok(None),
    Err(e) => return Err(git(e)),
  };
  let mut candidates = Vec::new();
  let current = match repo.refname_to_id(tracking) {
    Ok(oid) => Some(oid),
    Err(e) if e.code() == ErrorCode::NotFound => None,
    Err(e) => return Err(git(e)),
  };
  let reflog_ids = reflog.iter().flat_map(|x| [x.id_new(), x.id_old()]);
  for oid in current.into_iter().chain(reflog_ids) {
    if oid.is_zero() || candidates.contains(&oid) || repo.find_commit(oid).is_err() {
      continue;
    }
    candidates.push(oid);
  }
  if candidates.is_empty() {
    return Ok(None);
  }
  let input = std::iter::once(head)
    .chain(candidates.iter().copied())
    .collect::<Vec<_>>();
  let bases = match repo.merge_bases_many(&input) {
    Ok(bases) => bases,
    Err(e) if e.code() == ErrorCode::NotFound => return Ok(None),
    Err(e) => return Err(git(e)),
  };
  match bases.as_ref() {
    [base] if candidates.contains(base) => Ok(Some(*base)),
    _ => Ok(None),
  }
}

/// The fetched commit and the URL that `FETCH_HEAD` records for it, which leaves out the credentials of an
/// `https://` URL.
fn fetch_upstream(
  repo: &git2::Repository,
  upstream: &Upstream,
  options: Option<&FetchOptions>,
) -> Result<(Oid, String)> {
  let mut remote = repo.find_remote(&upstream.remote).map_err(git)?;
  let callback_error = CallbackError::default();
  let default_options = FetchOptions::default();
  let options = options.unwrap_or(&default_options);
  let mut fetch_options = options.to_git2_fetch_options(Some(repo.path()), &callback_error)?;
  let result = remote
    .fetch(&[upstream.merge_ref.as_str()], Some(&mut fetch_options), None)
    .map_err(|e| options.restore_callback_failure(e));
  callback_error.check(result)?;
  let mut fetched = None;
  let found = repo.fetchhead_foreach(|refname, url, oid, _is_merge| {
    if fetched.is_none() && refname == upstream.merge_ref {
      fetched = Some((*oid, url.to_vec()));
    }
    true
  });
  match found {
    Ok(()) => {}
    Err(e) if e.code() == ErrorCode::NotFound => {}
    Err(e) => return Err(git(e)),
  }
  let (fetched, url) = fetched.ok_or_else(|| {
    pull_error(format!(
      "couldn't find remote ref '{}' on '{}'",
      upstream.merge_ref, upstream.remote
    ))
  })?;
  let url =
    String::from_utf8(url).map_err(|_| pull_error(format!("the URL of '{}' is not valid utf-8", upstream.remote)))?;
  Ok((fetched, url))
}

fn resolve_signature(repo: &git2::Repository, payload: Option<SignaturePayload>) -> Result<git2::Signature<'static>> {
  match payload {
    Some(payload) => Ok(git2::Signature::try_from(payload)?),
    None => configured_signature(repo).map_err(|e| {
      pull_error(format!(
        "no `committer` given and no default signature (user.name / user.email) is configured: {e}"
      ))
    }),
  }
}

/// git refuses a real merge with anything staged. libgit2 only refuses staged changes that differ from the merge
/// result, and then deletes a file that was removed from the index but kept on disk.
fn ensure_nothing_staged(repo: &git2::Repository, head: Oid, touched: &Touched) -> Result<()> {
  let staged = staged_since(repo, head).map_err(git)?;
  if staged.is_empty() {
    return Ok(());
  }
  let message = format!(
    "cannot merge with staged changes; commit or stash them first: {}",
    display_paths(&staged)
  );
  Err(local_changes_error(repo, message, staged, touched))
}

fn display_paths(paths: &BTreeSet<Vec<u8>>) -> String {
  paths
    .iter()
    .map(|x| String::from_utf8_lossy(x))
    .collect::<Vec<_>>()
    .join(", ")
}

fn changed_paths(diff: &git2::Diff<'_>) -> BTreeSet<Vec<u8>> {
  diff
    .deltas()
    .filter_map(|x| x.new_file().path_bytes().map(<[u8]>::to_vec))
    .collect()
}

fn staged_since(repo: &git2::Repository, head: Oid) -> std::result::Result<BTreeSet<Vec<u8>>, git2::Error> {
  unlike_tree(&repo.index()?, Some(&repo.find_commit(head)?.tree()?))
}

/// The paths whose index entry differs from `tree`.
///
/// `diff_tree_to_index` leaves out added and deleted entries that are marked as assume-unchanged.
fn unlike_tree(
  index: &git2::Index,
  tree: Option<&git2::Tree<'_>>,
) -> std::result::Result<BTreeSet<Vec<u8>>, git2::Error> {
  let entries = |x: &git2::Index| {
    x.iter()
      .map(|x| (x.path, x.id, canonical_mode(x.mode)))
      .collect::<HashSet<_>>()
  };
  let mut committed = git2::Index::new()?;
  if let Some(tree) = tree {
    committed.read_tree(tree)?;
  }
  let (indexed, committed) = (entries(index), entries(&committed));
  Ok(
    indexed
      .symmetric_difference(&committed)
      .map(|(path, ..)| path.clone())
      .collect(),
  )
}

/// Old trees can hold file modes such as `100664`, which an index stores as `100644`.
fn canonical_mode(mode: u32) -> u32 {
  const TYPE_MASK: u32 = 0o170_000;
  const FILE: u32 = 0o100_000;
  match mode {
    x if x & TYPE_MASK != FILE => x,
    x if x & 0o100 != 0 => FILE | 0o755,
    _ => FILE | 0o644,
  }
}

const SUBMODULE_MODE: u32 = 0o160_000;
const STAGE_MASK: u16 = 0x3000;

/// What a checkout leaves at a path it changes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
  File,
  Submodule,
  Deleted,
}

impl Outcome {
  fn of_mode(mode: u32) -> Self {
    if mode == SUBMODULE_MODE {
      Self::Submodule
    } else {
      Self::File
    }
  }
}

/// The paths a checkout changes.
#[derive(Default)]
struct Touched {
  paths: BTreeSet<Vec<u8>>,
  files: BTreeSet<Vec<u8>>,
  /// The files whose executable bit stays the same. libgit2 replaces the others instead of writing in place.
  same_mode: BTreeSet<Vec<u8>>,
  /// The paths that do not hold a submodule afterwards: files and deletions.
  not_submodules: BTreeSet<Vec<u8>>,
}

impl Touched {
  fn add_diff(&mut self, diff: &git2::Diff<'_>) {
    for delta in diff.deltas() {
      let outcome = match delta.status() {
        git2::Delta::Deleted => Outcome::Deleted,
        _ => Outcome::of_mode(delta.new_file().mode().into()),
      };
      let mode = |file: git2::DiffFile<'_>| canonical_mode(file.mode().into());
      let is_new_mode = delta.status() == git2::Delta::Modified && mode(delta.old_file()) != mode(delta.new_file());
      if let Some(path) = delta.new_file().path_bytes() {
        self.add(path, outcome, is_new_mode);
      }
    }
  }

  fn add(&mut self, path: &[u8], outcome: Outcome, is_new_mode: bool) {
    if outcome == Outcome::File {
      self.files.insert(path.to_vec());
      if !is_new_mode {
        self.same_mode.insert(path.to_vec());
      }
    }
    if outcome != Outcome::Submodule {
      self.not_submodules.insert(path.to_vec());
    }
    self.paths.insert(path.to_vec());
  }
}

fn merged_index(
  repo: &git2::Repository,
  head: Oid,
  fetched: Oid,
  options: Option<&git2::MergeOptions>,
) -> std::result::Result<git2::Index, git2::Error> {
  repo.merge_commits(&repo.find_commit(head)?, &repo.find_commit(fetched)?, options)
}

/// The paths a merge into `head` with the result `merged` writes or removes.
fn merge_paths(repo: &git2::Repository, head: Oid, merged: &git2::Index) -> std::result::Result<Touched, git2::Error> {
  let head_tree = repo.find_commit(head)?.tree()?;
  let mut touched = Touched::default();
  touched.add_diff(&repo.diff_tree_to_index(Some(&head_tree), Some(merged), None)?);
  for conflict in merged.conflicts()? {
    let conflict = conflict?;
    let sides = [conflict.ancestor, conflict.our, conflict.their];
    for side in sides.into_iter().flatten() {
      touched.add(&side.path, Outcome::of_mode(side.mode), false);
    }
  }
  Ok(touched)
}

/// The paths a rebase of `head` onto `fetched` writes or removes, including those that only a replayed commit has.
fn rebase_paths(
  repo: &git2::Repository,
  head: Oid,
  fetched: Oid,
  replay_base: Oid,
) -> std::result::Result<Touched, git2::Error> {
  let mut touched = Touched::default();
  let mut add_changes = |from: Option<&git2::Commit<'_>>, to: &git2::Commit<'_>| {
    let from = from.map(git2::Commit::tree).transpose()?;
    let diff = repo.diff_tree_to_tree(from.as_ref(), Some(&to.tree()?), None)?;
    touched.add_diff(&diff);
    Ok::<_, git2::Error>(())
  };
  add_changes(Some(&repo.find_commit(head)?), &repo.find_commit(fetched)?)?;
  let mut replayed = repo.revwalk()?;
  replayed.push(head)?;
  replayed.hide(replay_base)?;
  for oid in replayed {
    let commit = repo.find_commit(oid?)?;
    add_changes(commit.parents().next().as_ref(), &commit)?;
  }
  Ok(touched)
}

/// Compares paths the way the repository's index does.
#[derive(Clone, Copy)]
struct PathCase {
  ignore: bool,
}

impl PathCase {
  fn read(repo: &git2::Repository) -> std::result::Result<Self, git2::Error> {
    match repo.config()?.get_bool("core.ignorecase") {
      Ok(ignore) => Ok(Self { ignore }),
      Err(e) if e.code() == ErrorCode::NotFound => Ok(Self { ignore: false }),
      Err(e) => Err(e),
    }
  }

  fn fold_all(self, paths: &BTreeSet<Vec<u8>>) -> BTreeSet<Vec<u8>> {
    paths.iter().map(|x| self.fold(x)).collect()
  }

  fn fold(self, path: &[u8]) -> Vec<u8> {
    if self.ignore {
      path.to_ascii_lowercase()
    } else {
      path.to_vec()
    }
  }
}

fn to_native_path(path: &[u8]) -> Cow<'_, Path> {
  #[cfg(unix)]
  {
    use std::os::unix::ffi::OsStrExt;
    Cow::Borrowed(Path::new(std::ffi::OsStr::from_bytes(path)))
  }
  #[cfg(not(unix))]
  {
    Cow::Owned(PathBuf::from(String::from_utf8_lossy(path).into_owned()))
  }
}

fn parent_directories(path: &[u8]) -> impl Iterator<Item = &[u8]> {
  path
    .iter()
    .enumerate()
    .filter(|(_, x)| **x == b'/')
    .map(|(i, _)| &path[..i])
}

/// Local files that a checkout of `touched` would overwrite, or delete to turn a directory into a file or a file into a
/// directory.
///
/// A safe checkout protects an untracked file at a path it writes, but a merge conflict replaces one in an untracked
/// directory, because libgit2's merge check does not look into those. Neither protects the files inside a directory it
/// replaces, nor a file that replaced a tracked directory. Both also delete a submodule that is removed or replaced,
/// with any branches that were never pushed. An empty directory inside a directory that turns into a file can make them
/// fail halfway.
fn files_in_the_way(repo: &git2::Repository, touched: &Touched) -> std::result::Result<BTreeSet<Vec<u8>>, git2::Error> {
  let Some(workdir) = repo.workdir() else {
    return Ok(BTreeSet::new());
  };
  let metadata = |path: &[u8]| std::fs::symlink_metadata(workdir.join(to_native_path(path))).ok();
  let index = repo.index()?;
  let is_tracked = |path: &[u8]| index.get_path(&to_native_path(path), 0).is_some();

  let parents = touched
    .paths
    .iter()
    .flat_map(|x| parent_directories(x))
    .collect::<HashSet<_>>();
  let mut found = parents
    .into_iter()
    .filter(|x| metadata(x).is_some_and(|x| !x.is_dir()) && !is_tracked(x))
    .map(<[u8]>::to_vec)
    .collect::<BTreeSet<_>>();

  for path in &touched.files {
    let Some(existing) = metadata(path).filter(|x| !x.is_dir() && !is_tracked(path)) else {
      continue;
    };
    // A checkout can write through an ignored symbolic link into the file it points to.
    if existing.is_symlink() || !repo.is_path_ignored(to_native_path(path))? {
      found.insert(path.clone());
    }
  }

  let case = PathCase::read(repo)?;
  let not_submodules = case.fold_all(&touched.not_submodules);
  let has_files = |path: &[u8]| {
    std::fs::read_dir(workdir.join(to_native_path(path))).is_ok_and(|mut entries| entries.next().is_some())
  };
  found.extend(
    index
      .iter()
      .filter(|x| x.mode == SUBMODULE_MODE)
      .filter(|x| overlaps(&case.fold(&x.path), &not_submodules) && has_files(&x.path))
      .map(|x| x.path),
  );

  let directories = touched
    .paths
    .iter()
    .filter(|x| metadata(x).is_some_and(|x| x.is_dir()))
    .collect::<Vec<_>>();
  if directories.is_empty() {
    return Ok(found);
  }
  let tracked = index
    .iter()
    .map(|x| (case.fold(&x.path), x.mode))
    .collect::<HashMap<_, _>>();
  for directory in directories {
    let leftovers = leftovers_below(workdir, directory, |x| tracked.get(&case.fold(x)).copied())
      .map_err(|e| git2::Error::from_str(&format!("could not read '{}': {e}", String::from_utf8_lossy(directory))))?;
    found.extend(leftovers.untracked);
    if touched.files.contains(directory) {
      found.extend(leftovers.empty_directories);
    }
  }
  Ok(found)
}

/// What removing the tracked files of a directory leaves in it.
#[derive(Default)]
struct Leftovers {
  untracked: Vec<Vec<u8>>,
  empty_directories: Vec<Vec<u8>>,
}

/// Everything in `directory` that is not a tracked file, except in submodules.
///
/// This reads the directory itself because libgit2 leaves the `.git` of a nested repository out of a diff.
fn leftovers_below(
  workdir: &Path,
  root: &[u8],
  tracked_mode: impl Fn(&[u8]) -> Option<u32>,
) -> std::io::Result<Leftovers> {
  let mut leftovers = Leftovers::default();
  let mut pending = vec![root.to_vec()];
  while let Some(directory) = pending.pop() {
    if tracked_mode(&directory) == Some(SUBMODULE_MODE) {
      continue;
    }
    let entries = std::fs::read_dir(workdir.join(to_native_path(&directory)))?.collect::<std::io::Result<Vec<_>>>()?;
    if entries.is_empty() && directory != root {
      leftovers.empty_directories.push(directory);
      continue;
    }
    for entry in entries {
      let name = entry.file_name();
      let path = [&directory, b"/".as_slice(), name.as_encoded_bytes()].concat();
      if entry.file_type()?.is_dir() && !name.eq_ignore_ascii_case(".git") {
        pending.push(path);
      } else if tracked_mode(&path).is_none_or(|x| x == SUBMODULE_MODE) {
        leftovers.untracked.push(path);
      }
    }
  }
  Ok(leftovers)
}

/// Files at `touched` paths that this process cannot read.
///
/// libgit2 takes a file it cannot read for an unmodified one.
fn unreadable_files(repo: &git2::Repository, touched: &Touched) -> BTreeSet<Vec<u8>> {
  let Some(workdir) = repo.workdir() else {
    return BTreeSet::new();
  };
  let is_unreadable = |path: &Path| {
    std::fs::symlink_metadata(path).is_ok_and(|x| x.is_file())
      && File::open(path).is_err_and(|e| e.kind() != std::io::ErrorKind::NotFound)
  };
  touched
    .paths
    .iter()
    .filter(|x| is_unreadable(&workdir.join(to_native_path(x))))
    .cloned()
    .collect()
}

/// Files that a checkout of `touched` updates in place but cannot open for writing.
///
/// With `core.ignorecase`, libgit2 replaces the file instead, which does not need write access to it.
fn unwritable_files(repo: &git2::Repository, touched: &Touched) -> std::result::Result<BTreeSet<Vec<u8>>, git2::Error> {
  let Some(workdir) = repo.workdir() else {
    return Ok(BTreeSet::new());
  };
  if PathCase::read(repo)?.ignore {
    return Ok(BTreeSet::new());
  }
  let is_unwritable = |path: &Path| {
    std::fs::symlink_metadata(path).is_ok_and(|x| x.is_file()) && OpenOptions::new().write(true).open(path).is_err()
  };
  let files = touched.same_mode.iter();
  Ok(
    files
      .filter(|x| is_unwritable(&workdir.join(to_native_path(x))))
      .cloned()
      .collect(),
  )
}

fn lock_path(path: &[u8]) -> Vec<u8> {
  [path, b".lock"].concat()
}

/// Refuses a merge result with a conflict that libgit2 cannot write.
///
/// libgit2 writes conflict markers to `<path>.lock` first, and fails halfway if that file exists, such as
/// `Gemfile.lock` for `Gemfile`. It removes files that the merge deletes or that have a conflict before that.
fn ensure_can_write_conflicts(repo: &git2::Repository, merged: &git2::Index) -> Result<()> {
  let blocked = blocked_conflicts(repo, merged).map_err(git)?;
  if blocked.is_empty() {
    return Ok(());
  }
  let locks = blocked.iter().map(|x| lock_path(x)).collect::<BTreeSet<_>>();
  Err(pull_error(format!(
    "cannot write the conflicts in these files: {}; libgit2 needs a temporary file at a path that already exists: {}; \
     nothing was integrated",
    display_paths(&blocked),
    display_paths(&locks)
  )))
}

fn blocked_conflicts(
  repo: &git2::Repository,
  merged: &git2::Index,
) -> std::result::Result<BTreeSet<Vec<u8>>, git2::Error> {
  let mut blocked = BTreeSet::new();
  let (true, Some(workdir)) = (merged.has_conflicts(), repo.workdir()) else {
    return Ok(blocked);
  };
  let case = PathCase::read(repo)?;
  let paths_where = |index: &git2::Index, is_included: fn(&git2::IndexEntry) -> bool| {
    let entries = index.iter().filter(is_included);
    entries.map(|x| case.fold(&x.path)).collect::<HashSet<_>>()
  };
  let is_resolved = |x: &git2::IndexEntry| x.flags & STAGE_MASK == 0;
  let resolved = paths_where(merged, is_resolved);
  let tracked = paths_where(&repo.index()?, |_| true);
  for conflict in merged.conflicts()? {
    let git2::IndexConflict { ancestor, our, their } = conflict?;
    // A side alone is the new name of a renamed file. libgit2 writes the conflict with the old name there.
    let written = match (ancestor, our, their) {
      (_, Some(our), Some(_)) => our.path,
      (None, Some(renamed), None) | (None, None, Some(renamed)) => renamed.path,
      _ => continue,
    };
    let lock = lock_path(&written);
    let folded = case.fold(&lock);
    let is_untracked =
      std::fs::symlink_metadata(workdir.join(to_native_path(&lock))).is_ok() && !tracked.contains(&folded);
    if resolved.contains(&folded) || is_untracked {
      blocked.insert(written);
    }
  }
  Ok(blocked)
}

/// Describes a checkout that failed, with the files it may have changed.
fn checkout_error(
  action: &str,
  repo: &git2::Repository,
  head: Option<Oid>,
  touched: &Touched,
  blocking: BTreeSet<Vec<u8>>,
  error: &git2::Error,
) -> Error {
  if error.code() == ErrorCode::Conflict {
    let message = format!("{action}: local changes would be overwritten; nothing was changed: {error}");
    return local_changes_error(repo, message, blocking, touched);
  }
  let left = match unlike_head(repo, head, touched) {
    Ok(files) if files.is_empty() => "no file was changed".to_string(),
    Ok(files) => format!(
      "HEAD was not moved, but the index and these files may have been changed: {}",
      display_paths(&files)
    ),
    Err(_) => "HEAD was not moved, but the index and the working tree may be partly updated".to_string(),
  };
  pull_error(format!("{action}: {error}; {left}"))
}

/// The `touched` paths whose working file differs from `head`.
fn unlike_head(
  repo: &git2::Repository,
  head: Option<Oid>,
  touched: &Touched,
) -> std::result::Result<BTreeSet<Vec<u8>>, git2::Error> {
  if touched.paths.is_empty() {
    return Ok(BTreeSet::new());
  }
  let head_tree = head.map(|x| repo.find_commit(x)?.tree()).transpose()?;
  let mut options = exact_paths(&touched.paths);
  Ok(changed_paths(
    &repo.diff_tree_to_workdir(head_tree.as_ref(), Some(&mut options))?,
  ))
}

/// Limits a diff with the working tree to `paths`, with untracked and ignored files.
fn exact_paths(paths: &BTreeSet<Vec<u8>>) -> git2::DiffOptions {
  let mut options = git2::DiffOptions::new();
  options
    .include_untracked(true)
    .recurse_untracked_dirs(true)
    .include_ignored(true)
    .recurse_ignored_dirs(true)
    .disable_pathspec_match(true)
    .ignore_submodules(true);
  for path in paths {
    options.pathspec(path.as_slice());
  }
  options
}

/// Refuses what would make a checkout of `touched` lose local files or stop halfway.
///
/// A checkout writes the index last, so it only fails on a locked index after it has changed the working tree.
fn ensure_can_check_out(repo: &git2::Repository, touched: &Touched) -> Result<()> {
  if let Some(index) = repo.index().map_err(git)?.path() {
    let mut lock = index.as_os_str().to_owned();
    lock.push(".lock");
    let lock = PathBuf::from(lock);
    if std::fs::symlink_metadata(&lock).is_ok() {
      return Err(pull_error(format!(
        "the index is locked; nothing was integrated. Another process may be using the repository; \
         if none is, remove '{}'",
        lock.display()
      )));
    }
  }
  let unreadable = unreadable_files(repo, touched);
  if !unreadable.is_empty() {
    return Err(pull_error(format!(
      "local files that would be overwritten or deleted cannot be read, so they may have changes; \
       nothing was integrated: {}",
      display_paths(&unreadable)
    )));
  }
  let unwritable = unwritable_files(repo, touched).map_err(git)?;
  if !unwritable.is_empty() {
    return Err(pull_error(format!(
      "local files that need an update are read-only; nothing was integrated: {}",
      display_paths(&unwritable)
    )));
  }
  let files = files_in_the_way(repo, touched).map_err(git)?;
  if files.is_empty() {
    return Ok(());
  }
  let message = format!(
    "local files would be overwritten or deleted; nothing was integrated: {}",
    display_paths(&files)
  );
  Err(local_changes_error(repo, message, files, touched))
}

/// Staged changes that a fast-forward which changes `incoming` to reach `target` would drop.
///
/// A safe checkout only compares the working tree with HEAD, and replaces the index entry of every file it updates.
/// Like git, this lets a staged change pass if it is already what `target` has. The working file must match it too,
/// because the checkout would replace that file.
fn staged_overwrites(
  repo: &git2::Repository,
  head_tree: Option<&git2::Tree<'_>>,
  target: &git2::Tree<'_>,
  incoming: &BTreeSet<Vec<u8>>,
) -> std::result::Result<BTreeSet<Vec<u8>>, git2::Error> {
  let index = repo.index()?;
  let staged = unlike_tree(&index, head_tree)?;
  if staged.is_empty() {
    return Ok(staged);
  }
  let case = PathCase::read(repo)?;
  let folded = case.fold_all(incoming);
  let unlike_target = unlike_tree(&index, Some(target))?;

  let (applied, mut overwritten) = staged
    .into_iter()
    .filter(|x| overlaps(&case.fold(x), &folded))
    .partition::<BTreeSet<_>, _>(|x| incoming.contains(x) && !unlike_target.contains(x));
  if !applied.is_empty() {
    let mut options = exact_paths(&applied);
    let unlike_index = changed_paths(&repo.diff_index_to_workdir(Some(&index), Some(&mut options))?);
    let unlike_index = case.fold_all(&unlike_index);
    // The diff does not look into a directory that holds a nested repository and no index entry.
    let is_kept_on_disk = |path: &[u8]| {
      let path = to_native_path(path);
      let on_disk = repo.workdir().map(|x| x.join(&path));
      index.get_path(&path, 0).is_none()
        && on_disk.is_some_and(|x| std::fs::symlink_metadata(x).is_ok_and(|x| !x.is_dir()))
    };
    overwritten.extend(
      applied
        .into_iter()
        .filter(|x| unlike_index.contains(&case.fold(x)) || is_kept_on_disk(x)),
    );
  }
  Ok(overwritten)
}

/// Whether `path` is one of `files`, a directory of one, or below one.
fn overlaps(path: &[u8], files: &BTreeSet<Vec<u8>>) -> bool {
  let directory = [path, b"/"].concat();
  let contains_file = files
    .range(directory.clone()..)
    .next()
    .is_some_and(|x| x.starts_with(&directory));
  files.contains(path) || contains_file || parent_directories(path).any(|x| files.contains(x))
}

/// Checks out `commit` without overwriting local changes. Also returns the files that are in its way.
///
/// The signal of the current task stops it only before it writes files.
fn check_out(
  repo: &git2::Repository,
  commit: &git2::Commit<'_>,
) -> (std::result::Result<(), git2::Error>, BTreeSet<Vec<u8>>) {
  let mut blocking = BTreeSet::new();
  let mut checkout = git2::build::CheckoutBuilder::new();
  checkout
    .safe()
    .notify_on(git2::CheckoutNotificationType::CONFLICT | git2::CheckoutNotificationType::UPDATED)
    .notify(|kind, path, _, _, _| {
      if kind.contains(git2::CheckoutNotificationType::CONFLICT) {
        blocking.extend(path.map(|x| x.as_os_str().as_encoded_bytes().to_vec()));
      }
      may_continue_checkout()
    });
  let result = stoppable(|| repo.checkout_tree(commit.as_object(), Some(&mut checkout)));
  drop(checkout);
  (result, blocking)
}

fn fast_forward(repo: &git2::Repository, head: &Head, target: Oid) -> Result<()> {
  check_aborted().map_err(git)?;
  let commit = repo.find_commit(target).map_err(git)?;
  let target_tree = commit.tree().map_err(git)?;
  let head_tree = head
    .oid()
    .map(|x| repo.find_commit(x)?.tree())
    .transpose()
    .map_err(git)?;
  let incoming = repo
    .diff_tree_to_tree(head_tree.as_ref(), Some(&target_tree), None)
    .map_err(git)?;
  let mut touched = Touched::default();
  touched.add_diff(&incoming);
  let staged = staged_overwrites(repo, head_tree.as_ref(), &target_tree, &touched.paths).map_err(git)?;
  if !staged.is_empty() {
    let message = format!(
      "cannot fast-forward to {target}: staged local changes would be overwritten; nothing was changed: {}",
      display_paths(&staged)
    );
    return Err(local_changes_error(repo, message, staged, &touched));
  }
  ensure_can_check_out(repo, &touched)?;
  check_aborted().map_err(git)?;
  let (checked_out, blocking) = check_out(repo, &commit);
  checked_out.map_err(|e| {
    let action = format!("cannot fast-forward to {target}");
    checkout_error(&action, repo, head.oid(), &touched, blocking, &e)
  })?;
  let updated = match head {
    Head::Branch {
      refname,
      oid: Some(current),
    } => repo.reference_matching(refname, target, true, *current, "pull: Fast-forward"),
    Head::Branch { refname, oid: None } => repo.reference(refname, target, false, "initial pull"),
    Head::Detached(current) => repo.reference_matching("HEAD", target, true, *current, "pull: Fast-forward"),
  };
  updated.map_err(|e| {
    pull_error(format!(
      "the working tree and index were updated to {target}, but '{}' could not be moved: {e}",
      head.refname()
    ))
  })?;
  Ok(())
}

fn commit_merge(
  repo: &git2::Repository,
  head: Oid,
  fetched: Oid,
  signature: &git2::Signature<'_>,
) -> Result<PullStatus> {
  let left_in_place = |e: git2::Error| {
    pull_error(format!(
      "the merge result is in the index and MERGE_HEAD is set, but the merge commit could not be created: {e}"
    ))
  };
  let mut index = repo.index().map_err(left_in_place)?;
  if index.has_conflicts() {
    return Ok(PullStatus::Conflict);
  }
  let tree = index
    .write_tree()
    .and_then(|x| repo.find_tree(x))
    .map_err(left_in_place)?;
  let message = repo.message().map_err(left_in_place)?;
  let ours = repo.find_commit(head).map_err(left_in_place)?;
  let theirs = repo.find_commit(fetched).map_err(left_in_place)?;
  repo
    .commit(Some("HEAD"), signature, signature, &message, &tree, &[&ours, &theirs])
    .map_err(left_in_place)?;
  repo.cleanup_state().map_err(|e| {
    pull_error(format!(
      "the merge commit was created, but MERGE_HEAD could not be removed: {e}"
    ))
  })?;
  Ok(PullStatus::Merge)
}

/// The commit whose ancestors are not replayed. git replays `HEAD ^fetched ^fork-point`, and
/// libgit2 hides a single commit, so this picks whichever of the merge base and the fork point
/// is closer to HEAD.
fn replay_base(repo: &git2::Repository, head: Oid, fetched: Oid, fork_point: Option<Oid>) -> Result<Oid> {
  let Some(fork_point) = fork_point else {
    return Ok(fetched);
  };
  let merge_base = match repo.merge_base(head, fetched) {
    Ok(oid) => oid,
    Err(e) if e.code() == ErrorCode::NotFound => return Ok(fork_point),
    Err(e) => return Err(git(e)),
  };
  if merge_base != fork_point && repo.graph_descendant_of(merge_base, fork_point).map_err(git)? {
    return Ok(merge_base);
  }
  Ok(fork_point)
}

/// A rebase of the commits after `base` up to `head`, onto `onto`.
struct Replay {
  head: Oid,
  base: Oid,
  onto: Oid,
  signature: git2::Signature<'static>,
  merge_options: Option<MergeOptions>,
}

impl Replay {
  fn start<'repo>(
    &self,
    repo: &'repo git2::Repository,
    in_memory: bool,
  ) -> std::result::Result<git2::Rebase<'repo>, git2::Error> {
    let upstream = repo.find_annotated_commit(self.base)?;
    let onto = repo.find_annotated_commit(self.onto)?;
    let mut options = git2::RebaseOptions::new();
    options.inmemory(in_memory);
    if let Some(merge_options) = self.merge_options.clone() {
      options.merge_options(merge_options.into());
    }
    repo.rebase(None, Some(&upstream), Some(&onto), Some(&mut options))
  }
}

/// Finds the commit that a rebase would stop at, and refuses the rebase if its conflicts cannot be written.
fn ensure_can_replay(repo: &git2::Repository, replay: &Replay, touched: &Touched) -> Result<()> {
  let Some(workdir) = repo.workdir() else {
    return Ok(());
  };
  let has_lock = touched
    .files
    .iter()
    .map(|x| lock_path(x))
    .any(|x| touched.paths.contains(&x) || std::fs::symlink_metadata(workdir.join(to_native_path(&x))).is_ok());
  if !has_lock {
    return Ok(());
  }
  let mut rebase = replay.start(repo, true).map_err(git)?;
  while let Some(operation) = rebase.next() {
    operation.map_err(git)?;
    check_aborted().map_err(git)?;
    let merged = rebase.inmemory_index().map_err(git)?;
    if merged.has_conflicts() {
      return ensure_can_write_conflicts(repo, &merged);
    }
    match rebase.commit(None, &replay.signature, None) {
      Ok(_) => {}
      Err(e) if e.code() == ErrorCode::Applied => {}
      Err(e) => return Err(git(e)),
    }
  }
  Ok(())
}

fn rebase(repo: &git2::Repository, replay: &Replay, touched: &Touched) -> Result<PullStatus> {
  let mut rebase = replay.start(repo, false).map_err(|e| {
    checkout_error(
      "rebase could not start",
      repo,
      Some(replay.head),
      touched,
      BTreeSet::new(),
      &e,
    )
  })?;
  let in_progress = |e: git2::Error| {
    pull_error(format!(
      "the rebase stopped with an error and is still in progress; go back with `openRebase().abort()`, because \
       continuing can leave out a commit: {e}"
    ))
  };
  while let Some(operation) = rebase.next() {
    operation.map_err(in_progress)?;
    if repo.index().map_err(in_progress)?.has_conflicts() {
      return Ok(PullStatus::Conflict);
    }
    match rebase.commit(None, &replay.signature, None) {
      Ok(_) => {}
      Err(e) if e.code() == ErrorCode::Applied => {}
      Err(e) => return Err(in_progress(e)),
    }
  }
  rebase.finish(Some(&replay.signature)).map_err(in_progress)?;
  Ok(PullStatus::Rebase)
}

#[cfg(test)]
mod tests {
  use super::check_out;
  use crate::abort::AbortFlag;
  use std::collections::BTreeSet;
  use std::path::Path;

  type TestResult = Result<(), Box<dyn std::error::Error>>;

  /// Runs `test` with a new repository, a commit that has only the file `file`, and the path of that file.
  fn with_commit(
    name: &str,
    test: impl FnOnce(&git2::Repository, &git2::Commit<'_>, &Path) -> TestResult,
  ) -> TestResult {
    let dir = std::env::temp_dir().join(format!("es-git-{name}-{}", std::process::id()));
    let repo = git2::Repository::init(&dir)?;
    let mut tree = repo.treebuilder(None)?;
    tree.insert("file", repo.blob(b"content")?, git2::FileMode::Blob.into())?;
    let tree = repo.find_tree(tree.write()?)?;
    let signature = git2::Signature::now("es-git", "es-git@example.com")?;
    let commit = repo.find_commit(repo.commit(None, &signature, &signature, "message", &tree, &[])?)?;
    test(&repo, &commit, &dir.join("file"))?;
    std::fs::remove_dir_all(&dir)?;
    Ok(())
  }

  #[test]
  fn an_aborted_checkout_writes_no_file() -> TestResult {
    with_commit("aborted-checkout", |repo, commit, file| {
      let flag = AbortFlag::default();
      flag.set();

      let (result, _) = flag.scope(|| check_out(repo, commit));
      assert_eq!(result.map_err(|e| e.code()), Err(git2::ErrorCode::User));
      assert!(!file.exists());

      let (result, _) = AbortFlag::default().scope(|| check_out(repo, commit));
      assert_eq!(result, Ok(()));
      assert!(file.exists());
      Ok(())
    })
  }

  #[test]
  fn a_checkout_names_the_file_in_its_way() -> TestResult {
    with_commit("blocked-checkout", |repo, commit, file| {
      std::fs::write(file, "local")?;

      let (result, blocking) = check_out(repo, commit);

      assert_eq!(result.map_err(|e| e.code()), Err(git2::ErrorCode::Conflict));
      assert_eq!(blocking, BTreeSet::from([b"file".to_vec()]));
      assert_eq!(std::fs::read_to_string(file)?, "local");
      Ok(())
    })
  }
}
