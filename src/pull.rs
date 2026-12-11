use crate::merge::MergeOptions;
use crate::remote::{CallbackError, FetchOptions};
use crate::repository::Repository;
use crate::signature::SignaturePayload;
use git2::{ErrorCode, Oid};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::path::{Path, PathBuf};

#[napi(string_enum = "camelCase")]
/// How `pull()` reconciles the local branch with the fetched branch.
///
/// - `ffOnly`: Only fast-forward. Throws when the branches have diverged.
/// - `merge`: Fast-forward when possible, otherwise create a merge commit. With `pull.ff=false` in git config, a merge commit is created even when a fast-forward is possible.
/// - `rebase`: Fast-forward when possible, otherwise replay the local commits on top of the fetched branch.
pub enum PullStrategy {
  FfOnly,
  Merge,
  Rebase,
}

#[napi(string_enum = "camelCase")]
/// Outcome of `pull()`.
///
/// - `upToDate`: The local branch already contains the fetched commit. Nothing changed.
/// - `fastForward`: The local branch was moved forward to the fetched commit, or created when it was unborn.
/// - `merge`: A merge commit was created.
/// - `rebase`: The local commits were replayed on top of the fetched commit.
/// - `conflict`: The merge or rebase stopped on conflicts. For a merge, `MERGE_HEAD` and the conflicts in the index are left in place. For a rebase, the rebase is left in progress so it can be continued with `openRebase()` or aborted.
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
  /// Signature used for the merge commit or as the committer of rebased commits.
  ///
  /// Defaults to the repository's default signature (`user.name` / `user.email`).
  pub signature: Option<SignaturePayload>,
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
  repo: Reference<Repository>,
  gitdir: PathBuf,
  workdir: Option<PathBuf>,
  options: Option<PullOptions>,
  aborted: bool,
}

// `compute` never touches the JS-side `repo` handle; it is
// touched only in `resolve` / `reject`, which run on the JS thread.
unsafe impl Send for PullTask {}

impl PullTask {
  fn reload_index(&self) -> Result<()> {
    let mut index = self.repo.inner.index().map_err(git)?;
    index.read(false).map_err(git)?;
    Ok(())
  }
}

#[napi]
impl Task for PullTask {
  type Output = PullResult;
  type JsValue = PullResult;

  fn compute(&mut self) -> Result<Self::Output> {
    if self.aborted {
      return Err(Error::new(Status::Cancelled, "AbortError".to_string()));
    }
    let repo = git2::Repository::open(&self.gitdir).map_err(git)?;
    if let Some(workdir) = &self.workdir {
      repo.set_workdir(workdir, false).map_err(git)?;
    }
    pull(&repo, self.options.take())
  }

  fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
    self.reload_index()?;
    Ok(output)
  }

  fn reject(&mut self, _env: Env, err: Error) -> Result<Self::JsValue> {
    match self.reload_index() {
      Ok(()) => Err(err),
      Err(reload) => Err(Error::new(
        err.status,
        format!("{}; the index could not be re-read: {}", err.reason, reload.reason),
      )),
    }
  }
}

#[napi]
impl Repository {
  #[napi(ts_args_type = "options?: PullOptions | undefined | null, signal?: AbortSignal | undefined | null")]
  /// Fetch a branch from a remote and integrate it into the current branch, like `git pull`.
  ///
  /// The remote and branch default to the upstream of the current branch
  /// (`branch.<name>.remote` and `branch.<name>.merge`). The strategy defaults to git config
  /// (`pull.ff`, `branch.<name>.rebase`, `pull.rebase`); with none of them set, only a
  /// fast-forward is allowed.
  ///
  /// A fast-forward never overwrites local changes: when the checkout would, it throws
  /// before the branch is moved. On a merge conflict, `MERGE_HEAD` and the conflicts in the
  /// index are left in place. On a rebase conflict, the rebase is left in progress so it can be
  /// continued with `openRebase()` or aborted. A rebase requires a clean working tree and
  /// index, and only replays local commits: the fork point is computed from the reflog of the
  /// remote-tracking branch, so commits the upstream rewrote or dropped are not replayed.
  ///
  /// The work runs on a worker thread with its own handle to the repository; do not use
  /// this repository from JavaScript until the returned promise settles. The index of this
  /// `Repository` is re-read when it settles.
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
  /// @param {AbortSignal} [signal] - Abort signal. It only cancels a pull that has not started
  /// yet; once the work has started, it runs to completion.
  ///
  /// @returns A `PullResult`: `status` says what the pull did, `head` and `previousHead` are the
  /// commit ids of HEAD after and before it (`previousHead` is not set for an unborn branch),
  /// `fetchHead` is the fetched commit id, and `strategy` is the strategy used after applying git config.
  ///
  /// @throws Throws without changing the local branch when the repository is bare, another
  /// operation (merge, rebase, ...) is in progress, the index has conflicts, HEAD is detached and
  /// `remote` or `branch` is missing, the current branch has no upstream, `branch` is not a valid
  /// branch name, `mergeOptions.failOnConflict` is `true`, `pull.rebase` is `merges` or
  /// `interactive`, the fetch fails, the branches have diverged with the `ffOnly` strategy, a
  /// rebase is requested with uncommitted changes, a fast-forward would overwrite local changes,
  /// or a signature is needed and none is configured.
  /// @throws Throws after something changed when a later step fails; nothing is rolled back and
  /// the message says what is left: a rebase that stops with an error is still in progress, and a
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
  /// console.log(result.status); // "fastForward"
  ///
  /// // Pull "main" from "origin" with a rebase.
  /// const rebased = await repo.pull({ remote: 'origin', branch: 'main', strategy: 'rebase' });
  /// if (rebased.status === 'conflict') {
  ///   // Resolve the conflicts, then continue or abort the rebase.
  ///   const rebase = repo.openRebase();
  ///   rebase.abort();
  /// }
  /// ```
  pub fn pull(
    &self,
    env: Env,
    this: Reference<Repository>,
    options: Option<PullOptions>,
    signal: Option<Object>,
  ) -> Result<AsyncTask<PullTask>> {
    // napi only cancels on a later `abort` event, so a signal that is already aborted is checked here.
    let aborted = match &signal {
      Some(signal) => signal.get_named_property::<Option<bool>>("aborted")?.unwrap_or(false),
      None => false,
    };
    // SAFETY: `x` is a live argument of this call, converted on the JS thread with its own env.
    let signal = signal
      .map(|x| unsafe { AbortSignal::from_napi_value(env.raw(), x.raw()) })
      .transpose()?;
    Ok(AsyncTask::with_optional_signal(
      PullTask {
        gitdir: self.inner.path().to_path_buf(),
        workdir: self.inner.workdir().map(Path::to_path_buf),
        repo: this,
        options,
        aborted,
      },
      signal,
    ))
  }
}

fn git(e: git2::Error) -> Error {
  crate::Error::from(e).into()
}

fn pull_error(message: String) -> Error {
  Error::new(Status::GenericFailure, format!("pull: {message}"))
}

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
    signature,
    merge_options,
  } = options.unwrap_or(PullOptions {
    remote: None,
    branch: None,
    strategy: None,
    fetch: None,
    signature: None,
    merge_options: None,
  });
  if merge_options.as_ref().and_then(|x| x.fail_on_conflict) == Some(true) {
    return Err(pull_error("`mergeOptions.failOnConflict` is not supported".to_string()));
  }
  ensure_can_pull(repo)?;

  let head = Head::read(repo)?;
  let config = repo.config().and_then(|mut x| x.snapshot()).map_err(git)?;
  let upstream = resolve_upstream(&config, &head, remote, branch)?;
  let plan = resolve_plan(&config, strategy, head.branch_name())?;

  let fork_point = match (plan, head.oid()) {
    (Plan::Rebase, Some(head_oid)) => {
      ensure_clean_for_rebase(repo)?;
      match tracking_ref(repo, &upstream)? {
        Some(tracking) => find_fork_point(repo, &tracking, head_oid)?,
        None => None,
      }
    }
    _ => None,
  };

  let (fetch_head, url) = fetch_upstream(repo, &upstream, fetch.as_ref())?;
  let previous_head = head.oid();
  let result = |status: PullStatus, new_head: Oid| PullResult {
    status,
    head: new_head.to_string(),
    previous_head: previous_head.map(|x| x.to_string()),
    fetch_head: fetch_head.to_string(),
    strategy: plan.strategy(),
  };

  let Some(head_oid) = previous_head else {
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
    return Ok(result(PullStatus::UpToDate, head_oid));
  }

  let can_fast_forward = repo.graph_descendant_of(fetch_head, head_oid).map_err(git)?;
  match plan {
    Plan::Merge { no_ff: false } | Plan::Rebase | Plan::FfOnly if can_fast_forward => {
      fast_forward(repo, &head, fetch_head)?;
      Ok(result(PullStatus::FastForward, fetch_head))
    }
    Plan::FfOnly => Err(pull_error(format!(
      "not possible to fast-forward: '{}' and '{}' from '{}' have diverged; \
       pass `strategy: 'merge'` or `strategy: 'rebase'` to reconcile them",
      head.refname(),
      upstream.merge_ref,
      upstream.remote,
    ))),
    Plan::Merge { .. } => {
      let signature = resolve_signature(repo, signature)?;
      let their = repo
        .annotated_commit_from_fetchhead(&upstream.merge_ref, &url, &fetch_head)
        .map_err(git)?;
      let mut merge_options = merge_options.map(git2::MergeOptions::from);
      repo
        .merge(&[&their], merge_options.as_mut(), None)
        .map_err(|e| pull_error(format!("merge failed: {e}")))?;
      let status = commit_merge(repo, head_oid, fetch_head, &signature)?;
      let new_head = match status {
        PullStatus::Conflict => head_oid,
        _ => repo.refname_to_id("HEAD").map_err(git)?,
      };
      Ok(result(status, new_head))
    }
    Plan::Rebase => {
      let signature = resolve_signature(repo, signature)?;
      let replay_base = replay_base(repo, head_oid, fetch_head, fork_point)?;
      let status = rebase(repo, fetch_head, replay_base, &signature, merge_options)?;
      let new_head = repo.refname_to_id("HEAD").map_err(git)?;
      Ok(result(status, new_head))
    }
  }
}

fn ensure_can_pull(repo: &git2::Repository) -> Result<()> {
  if repo.is_bare() {
    return Err(pull_error("cannot pull into a bare repository".to_string()));
  }
  let state = repo.state();
  if state != git2::RepositoryState::Clean {
    return Err(pull_error(format!(
      "another operation is in progress ({state:?}); finish or abort it first"
    )));
  }
  if repo.index().map_err(git)?.has_conflicts() {
    return Err(pull_error(
      "the index has unresolved conflicts; resolve them first".to_string(),
    ));
  }
  Ok(())
}

fn ensure_clean_for_rebase(repo: &git2::Repository) -> Result<()> {
  let mut options = git2::StatusOptions::new();
  options
    .include_untracked(false)
    .include_ignored(false)
    .exclude_submodules(true);
  let statuses = repo.statuses(Some(&mut options)).map_err(git)?;
  if statuses.iter().any(|x| x.status() != git2::Status::CURRENT) {
    return Err(pull_error(
      "cannot pull with rebase: the working tree or index has uncommitted changes; commit or stash them first"
        .to_string(),
    ));
  }
  Ok(())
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

impl Upstream {
  fn new(remote: String, branch: &str) -> Result<Self> {
    if remote.contains('\0') || !git2::Remote::is_valid_name(&remote) {
      return Err(pull_error(format!("'{remote}' is not a valid remote name")));
    }
    let merge_ref = if branch.starts_with("refs/") {
      branch.to_string()
    } else {
      format!("refs/heads/{branch}")
    };
    if merge_ref.contains('\0') || !git2::Reference::is_valid_name(&merge_ref) {
      return Err(pull_error(format!("'{branch}' is not a valid branch name")));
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

fn fetch_upstream(
  repo: &git2::Repository,
  upstream: &Upstream,
  options: Option<&FetchOptions>,
) -> Result<(Oid, String)> {
  let mut remote = repo.find_remote(&upstream.remote).map_err(git)?;
  let url = remote
    .url()
    .ok_or_else(|| pull_error(format!("the URL of '{}' is not valid utf-8", upstream.remote)))?
    .to_string();
  let callback_error = CallbackError::default();
  let mut fetch_options = options.map(|x| x.to_git2_fetch_options(&callback_error));
  let result = remote.fetch(&[upstream.merge_ref.as_str()], fetch_options.as_mut(), None);
  callback_error.check(result)?;
  let mut fetched = None;
  let found = repo.fetchhead_foreach(|refname, _url, oid, _is_merge| {
    if fetched.is_none() && refname == upstream.merge_ref {
      fetched = Some(*oid);
    }
    true
  });
  match found {
    Ok(()) => {}
    Err(e) if e.code() == ErrorCode::NotFound => {}
    Err(e) => return Err(git(e)),
  }
  let fetched = fetched.ok_or_else(|| {
    pull_error(format!(
      "couldn't find remote ref '{}' on '{}'",
      upstream.merge_ref, upstream.remote
    ))
  })?;
  Ok((fetched, url))
}

fn resolve_signature(repo: &git2::Repository, payload: Option<SignaturePayload>) -> Result<git2::Signature<'static>> {
  match payload {
    Some(payload) => Ok(git2::Signature::try_from(payload)?),
    None => repo.signature().map_err(|e| {
      pull_error(format!(
        "no `signature` given and no default signature (user.name / user.email) is configured: {e}"
      ))
    }),
  }
}

fn fast_forward(repo: &git2::Repository, head: &Head, target: Oid) -> Result<()> {
  let commit = repo.find_commit(target).map_err(git)?;
  let mut checkout = git2::build::CheckoutBuilder::new();
  checkout.safe();
  repo
    .checkout_tree(commit.as_object(), Some(&mut checkout))
    .map_err(|e| match e.code() {
      ErrorCode::Conflict => pull_error(format!(
        "cannot fast-forward to {target}: local changes would be overwritten; nothing was changed: {e}"
      )),
      _ => pull_error(format!(
        "checkout of {target} failed; the working tree may be partly updated and '{}' was not moved: {e}",
        head.refname()
      )),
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

fn rebase(
  repo: &git2::Repository,
  fetched: Oid,
  replay_base: Oid,
  signature: &git2::Signature<'_>,
  merge_options: Option<MergeOptions>,
) -> Result<PullStatus> {
  let upstream = repo.find_annotated_commit(replay_base).map_err(git)?;
  let onto = repo.find_annotated_commit(fetched).map_err(git)?;
  let mut options = git2::RebaseOptions::new();
  if let Some(merge_options) = merge_options {
    options.merge_options(merge_options.into());
  }
  let mut rebase = repo
    .rebase(None, Some(&upstream), Some(&onto), Some(&mut options))
    .map_err(|e| {
      pull_error(format!(
        "rebase could not start; HEAD was not moved, but the working tree and index may already be checked out to {fetched}: {e}"
      ))
    })?;
  let in_progress = |e: git2::Error| {
    pull_error(format!(
      "the rebase stopped with an error and is still in progress; continue it with `openRebase()` or abort it: {e}"
    ))
  };
  while let Some(operation) = rebase.next() {
    operation.map_err(in_progress)?;
    if repo.index().map_err(in_progress)?.has_conflicts() {
      return Ok(PullStatus::Conflict);
    }
    match rebase.commit(None, signature, None) {
      Ok(_) => {}
      Err(e) if e.code() == ErrorCode::Applied => {}
      Err(e) => return Err(in_progress(e)),
    }
  }
  rebase.finish(Some(signature)).map_err(in_progress)?;
  Ok(PullStatus::Rebase)
}
