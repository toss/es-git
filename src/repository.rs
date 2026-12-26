use crate::abort::{check_aborted, stop_checkout_when_aborted, stoppable, AbortSignal, AsyncTask};
use crate::annotated_commit::AnnotatedCommit;
use crate::commit::Commit;
use crate::handle::{find, Shared};
use crate::options::OptionsArg;
use crate::remote::{CallbackError, FetchOptions};
use crate::sparse_checkout::{ensure_valid_directories, setup_cloned_repository};
use crate::submodule::{register_if_excluded, update_submodule};
use crate::util;
use crate::util::reject_nul;
use crate::worktree::Worktree;
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::path::{Path, PathBuf};

#[napi(string_enum)]
/// Available states are `Clean`, `Merge`, `Revert`, `RevertSequence`, `CherryPick`,
/// `CherryPickSequence`, `Bisect`, `Rebase`, `RebaseInteractive`, `RebaseMerge`,
/// `ApplyMailbox`, `ApplyMailboxOrRebase`.
pub enum RepositoryState {
  Clean,
  Merge,
  Revert,
  RevertSequence,
  CherryPick,
  CherryPickSequence,
  Bisect,
  Rebase,
  RebaseInteractive,
  RebaseMerge,
  ApplyMailbox,
  ApplyMailboxOrRebase,
}

impl From<git2::RepositoryState> for RepositoryState {
  fn from(value: git2::RepositoryState) -> Self {
    match value {
      git2::RepositoryState::ApplyMailbox => Self::ApplyMailbox,
      git2::RepositoryState::ApplyMailboxOrRebase => Self::ApplyMailboxOrRebase,
      git2::RepositoryState::Bisect => Self::Bisect,
      git2::RepositoryState::Rebase => Self::Rebase,
      git2::RepositoryState::RebaseInteractive => Self::RebaseInteractive,
      git2::RepositoryState::RebaseMerge => Self::RebaseMerge,
      git2::RepositoryState::CherryPick => Self::CherryPick,
      git2::RepositoryState::CherryPickSequence => Self::CherryPickSequence,
      git2::RepositoryState::Merge => Self::Merge,
      git2::RepositoryState::Revert => Self::Revert,
      git2::RepositoryState::RevertSequence => Self::RevertSequence,
      git2::RepositoryState::Clean => Self::Clean,
    }
  }
}

#[napi]
#[repr(u32)]
/// Mode options for `RepositoryInitOptions`.
pub enum RepositoryInitMode {
  /// Use permissions configured by umask (default)
  SharedUnmask = 0,
  /// Use `--shared=group` behavior, chmod'ing the new repo to be
  /// group writable and "g+sx" for sticky group assignment.
  SharedGroup = 0o002775,
  /// Use `--shared=all` behavior, adding world readability.
  SharedAll = 0o002777,
}

#[napi(object)]
pub struct RepositoryInitOptions {
  /// Create a bare repository with no working directory.
  ///
  /// Defaults to `false`.
  pub bare: Option<bool>,
  /// Return an error if the repository path appears to already be a git
  /// repository.
  ///
  /// Defaults to `false`.
  pub no_reinit: Option<bool>,
  /// Normally a '/.git/' will be appended to the repo path for non-bare repos
  /// (if it is not already there), but passing this flag prevents that
  /// behavior.
  ///
  /// Defaults to `false`.
  pub no_dotgit_dir: Option<bool>,
  /// Make the repo path (and workdir path) as needed. The ".git" directory
  /// will always be created regardless of this flag.
  ///
  /// Defaults to `true`.
  pub mkdir: Option<bool>,
  /// Make the repo path (and workdir path) as needed. The ".git" directory
  /// will always be created regardless of this flag.
  ///
  /// Defaults to `true`.
  pub mkpath: Option<bool>,
  /// Set to one of the `RepositoryInit` constants, or a custom value.
  pub mode: Option<u32>,
  /// Enable or disable using external templates.
  ///
  /// If enabled, then the `templatePath` option will be queried first, then
  /// `init.templatedir` from the global config, and finally
  /// `/usr/share/git-core/templates` (on Windows, the templates of an installed
  /// Git) will be used (if it exists).
  ///
  /// If disabled, `templatePath` is still used when it is set.
  ///
  /// Defaults to `true`.
  pub external_template: Option<bool>,
  /// The first location to check for the template directory, also when
  /// `externalTemplate` is `false`.
  ///
  /// If this is not set, the default locations are searched, unless
  /// `externalTemplate` is `false`.
  pub template_path: Option<String>,
  /// The path to the working directory.
  ///
  /// If this is a relative path it will be evaluated relative to the repo
  /// path. If this is not the "natural" working directory, a .git gitlink
  /// file will be created here linking to the repo path.
  pub workdir_path: Option<String>,
  /// If set, this will be used to initialize the "description" file in the
  /// repository instead of using the template content.
  pub description: Option<String>,
  /// The name of the head to point HEAD at.
  ///
  /// If not configured, this will be taken from your git configuration.
  /// If this begins with `refs/` it will be used verbatim;
  /// otherwise `refs/heads/` will be prefixed.
  pub initial_head: Option<String>,
  /// If set, then after the rest of the repository initialization is
  /// completed an `origin` remote will be added pointing to this URL.
  pub origin_url: Option<String>,
}

impl TryFrom<&RepositoryInitOptions> for git2::RepositoryInitOptions {
  type Error = crate::Error;

  fn try_from(value: &RepositoryInitOptions) -> crate::Result<Self> {
    let mut opts = git2::RepositoryInitOptions::new();
    if let Some(bare) = value.bare {
      opts.bare(bare);
    }
    if let Some(no_reinit) = value.no_reinit {
      opts.no_reinit(no_reinit);
    }
    if let Some(no_dotgit_dir) = value.no_dotgit_dir {
      opts.no_dotgit_dir(no_dotgit_dir);
    }
    if let Some(mkdir) = value.mkdir {
      opts.mkdir(mkdir);
    }
    if let Some(mkpath) = value.mkpath {
      opts.mkpath(mkpath);
    }
    if let Some(mode) = value.mode {
      opts.mode(git2::RepositoryInitMode::from_bits_truncate(mode));
    }
    if let Some(external_template) = value.external_template {
      opts.external_template(external_template);
    }
    if let Some(template_path) = &value.template_path {
      opts.template_path(Path::new(reject_nul("templatePath", template_path)?));
    }
    if let Some(workdir_path) = &value.workdir_path {
      opts.workdir_path(Path::new(reject_nul("workdirPath", workdir_path)?));
    }
    if let Some(description) = &value.description {
      opts.description(reject_nul("description", description)?);
    }
    if let Some(initial_head) = &value.initial_head {
      opts.initial_head(reject_nul("initialHead", initial_head)?);
    }
    if let Some(origin_url) = &value.origin_url {
      opts.origin_url(reject_nul("originUrl", origin_url)?);
    }
    Ok(opts)
  }
}

#[napi(object)]
#[derive(Clone, Default)]
pub struct RepositoryOpenOptions {
  /// If this option is `true`, the path must point directly to a repository; otherwise,
  /// this may point to a subdirectory of a repository, and `open` will search up through parent
  /// directories.
  pub no_search: Option<bool>,
  /// If this option is `true`, the search through parent directories continues across
  /// filesystem boundaries (detected when the stat st_dev field changes). Default: `false`.
  pub cross_fs: Option<bool>,
  /// If this option is `true`, force opening the repository as bare event if it isn't, ignoring
  /// any working directory, and defer loading the repository configuration for performance.
  pub bare: Option<bool>,
  /// If this options is `true`, don't try appending `/.git` to `path`.
  pub no_dotgit: Option<bool>,
  /// If this option is `true`, `open` will ignore other options and `ceilingDirs`, and respect
  /// the same environment variables git does.
  /// Note, however, that `path` overrides `$GIT_DIR`.
  pub from_env: Option<bool>,
  /// Absolute paths that the search through parent directories will stop before entering. Relative paths are ignored.
  pub ceiling_dirs: Option<Vec<String>>,
}

impl RepositoryOpenOptions {
  pub fn flags(&self) -> git2::RepositoryOpenFlags {
    let mut flags = git2::RepositoryOpenFlags::empty();
    if let Some(true) = self.no_search {
      flags.insert(git2::RepositoryOpenFlags::NO_SEARCH);
    }
    if let Some(true) = self.cross_fs {
      flags.insert(git2::RepositoryOpenFlags::CROSS_FS);
    }
    if let Some(true) = self.bare {
      flags.insert(git2::RepositoryOpenFlags::BARE);
    }
    if let Some(true) = self.no_dotgit {
      flags.insert(git2::RepositoryOpenFlags::NO_DOTGIT);
    }
    if let Some(true) = self.from_env {
      flags.insert(git2::RepositoryOpenFlags::FROM_ENV);
    }
    flags
  }
}

#[napi(object)]
#[derive(Default)]
/// Options for `discoverRepository()`.
pub struct DiscoverRepositoryOptions {
  /// Absolute paths that the search through parent directories will stop before entering. Relative paths are ignored.
  pub ceiling_dirs: Option<Vec<String>>,
  /// Whether the search through parent directories continues across filesystem boundaries (detected when the stat st_dev
  /// field changes). Unlike for `openRepository()`, the default is `true`.
  pub cross_fs: Option<bool>,
}

#[napi(object, object_to_js = false)]
pub struct RepositoryCloneOptions {
  /// Indicate whether the repository will be cloned as a bare repository or
  /// not.
  pub bare: Option<bool>,
  /// Specify the name of the branch to check out after the clone.
  ///
  /// If not specified, the remote's default branch will be used.
  pub branch: Option<String>,
  /// Clone a remote repository, initialize and update its submodules
  /// recursively.
  ///
  /// This is similar to `git clone --recursive`. Like git, it does not clone
  /// a submodule whose `submodule.<name>.update` is `none`: the submodule is
  /// initialized and its directory stays empty. `Submodule.update()` clones it.
  pub recursive: Option<bool>,
  /// Options which can be specified to various fetch operations.
  pub fetch: Option<FetchOptions>,
  /// Set up a cone-mode sparse checkout of these directories instead of
  /// checking out every file, like `git clone --sparse` followed by
  /// `git sparse-checkout set`. Pass an empty array to check out only the
  /// files at the root.
  ///
  /// The whole history is still fetched. Cannot be combined with `bare` or
  /// `recursive`. See `Repository.sparseCheckoutSet()` for how directories
  /// are interpreted.
  ///
  /// @experimental
  pub sparse_checkout: Option<Vec<String>>,
}

#[napi(object)]
pub struct ExtractedSignature {
  /// Signature in the `gpgsig` header of the commit.
  pub signature: String,
  /// Signed data of the commit.
  pub signed_data: String,
}

#[napi]
/// An owned git repository, representing all state associated with the
/// underlying filesystem.
///
/// This class corresponds to a git repository in libgit2.
pub struct Repository {
  pub(crate) inner: Shared<git2::Repository>,
  /// Opened with `fromEnv`, so another handle to the same path may use other files and config.
  pub(crate) from_env: bool,
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Tests whether this repository is a bare repository or not.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   isBare(): boolean;
  /// }
  /// ```
  ///
  /// @returns Returns `true` if repository is a bare.
  pub fn is_bare(&self) -> crate::Result<bool> {
    Ok(self.inner.get()?.is_bare())
  }

  #[napi(catch_unwind)]
  /// Tests whether this repository is a shallow clone.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   isShallow(): boolean;
  /// }
  /// ```
  ///
  /// @returns Returns `true` if repository is a shallow clone.
  pub fn is_shallow(&self) -> crate::Result<bool> {
    Ok(self.inner.get()?.is_shallow())
  }

  #[napi(catch_unwind)]
  /// Tests whether this repository is empty.
  ///
  /// An empty repository has no references, and HEAD points to the default
  /// branch: `init.defaultBranch` in the git config, or `master`. A new
  /// repository with another `initialHead` is therefore not empty.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   isEmpty(): boolean;
  /// }
  /// ```
  ///
  /// @returns Returns `true` if repository is empty.
  pub fn is_empty(&self) -> crate::Result<bool> {
    Ok(self.inner.get()?.is_empty()?)
  }

  #[napi(catch_unwind)]
  /// Returns the path to the `.git` folder for normal repositories or the
  /// repository itself for bare repositories.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   path(): string;
  /// }
  /// ```
  ///
  /// @returns The path to the `.git` folder for normal repositories or the repository itself
  /// for bare repositories.
  pub fn path(&self) -> crate::Result<String> {
    Ok(util::path_to_string(self.inner.get()?.path()))
  }

  #[napi(catch_unwind)]
  /// Returns the current state of this repository.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   state(): RepositoryState;
  /// }
  /// ```
  ///
  /// @returns The current state of this repository.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('./repo');
  /// console.log(repo.state()); // e.g., 'Clean'
  /// // After a revert/merge/cherry-pick, state can be 'Revert'/'Merge' etc.
  /// // Use repo.cleanupState() to return to 'Clean' when done handling.
  /// ```
  pub fn state(&self) -> crate::Result<RepositoryState> {
    Ok(self.inner.get()?.state().into())
  }

  #[napi(catch_unwind)]
  /// Get the path of the working directory for this repository.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   workdir(): string | null;
  /// }
  /// ```
  ///
  /// @returns The path of the working directory for this repository.
  /// If this repository is bare, then `null` is returned.
  /// ```
  pub fn workdir(&self) -> crate::Result<Option<String>> {
    Ok(self.inner.get()?.workdir().map(util::path_to_string))
  }

  #[napi(catch_unwind)]
  /// Retrieve and resolve the reference pointed at by `HEAD`.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   head(): Reference;
  /// }
  /// ```
  ///
  /// @returns Reference pointed at by `HEAD`.
  pub fn head(&self) -> crate::Result<crate::reference::Reference> {
    Ok(crate::reference::Reference {
      inner: self.inner.derive(|repo| repo.head())?,
    })
  }

  #[napi(catch_unwind)]
  /// Make the repository `HEAD` point to the specified reference.
  ///
  /// If the provided reference points to a tree or a blob, the `HEAD` is
  /// unaltered and an error is returned.
  ///
  /// If the provided reference points to a branch, the `HEAD` will point to
  /// that branch, staying attached, or become attached if it isn't yet. If
  /// the branch doesn't exist yet, no error will be returned. The `HEAD` will
  /// then be attached to an unborn branch.
  ///
  /// Otherwise, the `HEAD` will be detached and will directly point to the
  /// commit.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   setHead(refname: string): void;
  /// }
  /// ```
  ///
  /// @param {string} refname - Specified reference to point into `HEAD`.
  pub fn set_head(&self, refname: String) -> crate::Result<()> {
    self.inner.get()?.set_head(&refname)?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Determines whether the repository `HEAD` is detached.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   isHeadDetached(): boolean;
  /// }
  /// ```
  ///
  /// @returns Returns `true` if the repository `HEAD` is detached.
  pub fn is_head_detached(&self) -> crate::Result<bool> {
    Ok(self.inner.get()?.head_detached()?)
  }

  #[napi(catch_unwind)]
  /// Make the repository HEAD directly point to the commit.
  ///
  /// If the provided commitish cannot be found in the repository, the HEAD
  /// is unaltered and an error is returned.
  ///
  /// If the provided commitish cannot be peeled into a commit, the HEAD is
  /// unaltered and an error is returned.
  ///
  /// Otherwise, the HEAD will eventually be detached and will directly point
  /// to the peeled commit.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   setHeadDetached(commitish: Commit): void;
  /// }
  /// ```
  ///
  /// @param {Commit} commit - A Commit which the HEAD should point to.
  pub fn set_head_detached(&self, commit: &Commit) -> crate::Result<()> {
    let oid = commit.inner.get()?.id();
    self.inner.get()?.set_head_detached(oid)?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Make the repository HEAD directly point to the commit.
  ///
  /// If the provided commitish cannot be found in the repository, the HEAD
  /// is unaltered and an error is returned.
  /// If the provided commitish cannot be peeled into a commit, the HEAD is
  /// unaltered and an error is returned.
  /// Otherwise, the HEAD will eventually be detached and will directly point
  /// to the peeled commit.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   setHeadDetachedFromAnnotated(commitish: AnnotatedCommit): void;
  /// }
  /// ```
  ///
  /// @param {AnnotatedCommit} commitish - An Annotated Commit which the HEAD should point to.
  pub fn set_head_detached_from_annotated(&self, commitish: &AnnotatedCommit) -> crate::Result<()> {
    let oid = commitish.inner.get()?.id();
    let repo = self.inner.get()?;
    let annotated = repo.find_annotated_commit(oid)?;
    repo.set_head_detached_from_annotated(annotated)?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Extract the signature of a commit identified by its ID.
  ///
  /// This reads the `gpgsig` header, which holds a GPG or an SSH signature.
  ///
  /// @category Repository/Methods
  ///
  /// @signature
  /// ```ts
  /// class Repository {
  ///   extractSignature(oid: string): ExtractedSignature | null;
  /// }
  /// ```
  ///
  /// @param {string} oid - ID (SHA1) of the commit.
  /// @returns The signature and the signed data, or `null` if the commit has no such header. It is `null`
  /// too if there is no commit with this ID.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('.');
  /// const commit = repo.getCommit('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
  ///
  /// // Extract the signature from a commit
  /// const signatureInfo = repo.extractSignature(commit.id());
  ///
  /// if (signatureInfo) {
  ///   console.log('Commit is signed!');
  ///   console.log('Signature:', signatureInfo.signature);
  ///   console.log('Signed data:', signatureInfo.signedData);
  /// } else {
  ///   console.log('No signature in the gpgsig header');
  /// }
  /// ```
  pub fn extract_signature(&self, oid: String) -> crate::Result<Option<ExtractedSignature>> {
    let oid_obj = git2::Oid::from_str(&oid)?;
    let repo = self.inner.get()?;
    let Some((sig, data)) = find(repo.extract_signature(&oid_obj, None))? else {
      return Ok(None);
    };
    let signature = std::str::from_utf8(&sig)?.to_string();
    let signed_data = std::str::from_utf8(&data)?.to_string();
    Ok(Some(ExtractedSignature { signature, signed_data }))
  }

  #[napi(catch_unwind)]
  /// Remove all the metadata associated with an ongoing command like merge,
  /// revert, cherry-pick, etc. For example: `MERGE_HEAD`, `MERGE_MSG`, etc.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   cleanupState(): void;
  /// }
  /// ```
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('./repo');
  /// // After revert or merge operations:
  /// if (repo.state() !== 'Clean') {
  ///   repo.cleanupState();
  /// }
  /// ```
  pub fn cleanup_state(&self) -> crate::Result<()> {
    self.inner.get()?.cleanup_state()?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Close the repository and free what it holds: open files, memory maps and caches.
  ///
  /// Without this call they are freed when the garbage collector finds that neither the repository nor any
  /// object obtained from it is reachable, at a time you cannot choose. Close it when you open many
  /// repositories in one process, or want to remove or move the directory on Windows.
  ///
  /// - Every later use of the repository, or of a commit, remote, iterator or any other object obtained from
  ///   it, throws `the repository is closed`. Async methods reject with it.
  /// - Work already running, such as a fetch or the method whose callback calls `close()`, goes on to its end.
  ///   The repository is freed after that.
  /// - Copies stay readable: strings, plain objects, `TreeEntry`, `StatusEntry`, `ReflogEntry`, `StashEntry`,
  ///   `DiffDelta`, `DiffFile`, `DiffStats`, `Mailmap` and `Worktree`. So does an index that exists only in memory, such
  ///   as the result of `mergeTrees()`.
  /// - Repositories opened separately are not affected, even for the same path. They share open pack files, which
  ///   are closed with the last of them.
  /// - Closing twice does nothing.
  ///
  /// `[Symbol.dispose]()` does the same, for `using` declarations.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   close(): void;
  /// }
  /// ```
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('./repo');
  /// try {
  ///   console.log(repo.head().target());
  /// } finally {
  ///   repo.close();
  /// }
  /// ```
  ///
  /// With a `using` declaration:
  ///
  /// ```ts
  /// using repo = await openRepository('./repo');
  /// console.log(repo.head().target());
  /// ```
  pub fn close(&self) {
    self.inner.close();
  }
}

impl Repository {
  pub(crate) fn new(env: Env, inner: git2::Repository) -> Self {
    Self {
      inner: Shared::repository(env, inner),
      from_env: false,
    }
  }
}

/// Where a repository is, for work on another thread: libgit2 lets only one thread at a time use a repository's
/// index and submodules, so that thread opens its own handle.
pub(crate) struct RepositoryLocation {
  gitdir: PathBuf,
  workdir: Option<PathBuf>,
  from_env: bool,
}

impl RepositoryLocation {
  pub(crate) fn of(repo: &Shared<git2::Repository>, from_env: bool) -> crate::Result<Self> {
    let repo = repo.get()?;
    Ok(Self {
      gitdir: repo.path().to_path_buf(),
      workdir: repo.workdir().map(Path::to_path_buf),
      from_env,
    })
  }

  pub(crate) fn open(&self) -> std::result::Result<git2::Repository, git2::Error> {
    let repo = if self.from_env {
      let flags = git2::RepositoryOpenFlags::FROM_ENV | git2::RepositoryOpenFlags::NO_SEARCH;
      git2::Repository::open_ext(&self.gitdir, flags, std::iter::empty::<&Path>())?
    } else {
      git2::Repository::open(&self.gitdir)?
    };
    if let Some(workdir) = &self.workdir {
      repo.set_workdir(workdir, false)?;
    }
    Ok(repo)
  }
}

fn update_submodules(repo: &git2::Repository) -> crate::Result<()> {
  fn add_subrepos(repo: &git2::Repository, list: &mut Vec<git2::Repository>) -> crate::Result<()> {
    for mut subm in crate::submodule_list::submodules(repo)? {
      check_aborted()?;
      if register_if_excluded(repo, &mut subm)? {
        continue;
      }
      update_submodule(repo, &mut subm, true, None)?;
      list.push(subm.open()?);
    }
    Ok(())
  }
  let mut repos = Vec::new();
  add_subrepos(repo, &mut repos)?;
  while let Some(repo) = repos.pop() {
    add_subrepos(&repo, &mut repos)?;
  }
  Ok(())
}

/// Replaces a symbolic link too, instead of the file it points to.
fn replace_file(path: &Path, content: &str) -> std::io::Result<()> {
  match std::fs::remove_file(path) {
    Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
    _ => {}
  }
  std::fs::write(path, content)
}

pub struct InitRepositoryTask {
  path: String,
  options: Option<RepositoryInitOptions>,
}

#[napi]
impl Task for InitRepositoryTask {
  type Output = git2::Repository;
  type JsValue = Repository;

  fn compute(&mut self) -> Result<Self::Output> {
    let Some(options) = &self.options else {
      return Ok(git2::Repository::init(&self.path).map_err(crate::Error::from)?);
    };
    let git_options = options.try_into()?;
    let no_search = git2::RepositoryOpenFlags::NO_SEARCH;
    let is_missing = || {
      let existing = git2::Repository::open_ext(&self.path, no_search, std::iter::empty::<&Path>());
      existing.is_err_and(|e| e.code() == git2::ErrorCode::NotFound)
    };
    // libgit2 creates `missing` in `missing/../repo`, and only then does the path lead to a repository that is there.
    let is_reachable = || {
      let mut parents = Path::new(&self.path).ancestors().filter(|x| x.ends_with(".."));
      parents.all(Path::exists)
    };
    let description = options.description.as_ref().filter(|_| is_reachable() && is_missing());
    let has_description = |x: &PathBuf| std::fs::symlink_metadata(x.join("description")).is_ok();
    let existing: Vec<_> = [PathBuf::from(&self.path), Path::new(&self.path).join(".git")]
      .into_iter()
      .filter(has_description)
      .filter_map(|x| std::fs::canonicalize(x).ok())
      .collect();
    // A description that was there before does not come from the template.
    let had_description = |x: &Path| std::fs::canonicalize(x).is_ok_and(|x| existing.contains(&x));
    let repo = git2::Repository::init_opts(&self.path, &git_options).map_err(crate::Error::from)?;
    // A template can have a `.git` file that leads to another repository.
    let is_in_place = || {
      let git_dir = std::fs::canonicalize(repo.path());
      let target = std::fs::canonicalize(&self.path);
      git_dir.is_ok_and(|x| target.is_ok_and(|target| x == target || x == target.join(".git")))
    };
    if let Some(description) = description.filter(|_| is_in_place() && !had_description(repo.path())) {
      replace_file(&repo.path().join("description"), description)?;
    }
    Ok(repo)
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    Err(crate::error::reject(env, err))
  }

  fn resolve(&mut self, env: Env, output: Self::Output) -> Result<Self::JsValue> {
    Ok(Repository::new(env, output))
  }
}

#[napi(catch_unwind)]
/// Creates a new repository in the specified folder.
///
/// @category Repository
/// @signature
/// ```ts
/// function initRepository(
///   path: string,
///   options?: RepositoryInitOptions | null | undefined,
///   signal?: AbortSignal | null | undefined,
/// ): Promise<Repository>;
/// ```
///
/// @param {string} path - Directory path to create new repository.
/// @param {RepositoryInitOptions} [options] - Options which can be used to configure
/// how a repository is initialized.
/// @param {AbortSignal} [signal] - Abort signal.
///
/// @returns A new repository.
///
/// @example
///
/// Basic example.
///
/// ```ts
/// import { initRepository } from 'es-git';
///
/// const repo = await initRepository('/path/to/repo');
/// ```
///
/// Create bare repository.
///
/// ```ts
/// import { initRepository } from 'es-git';
///
/// const repo = await initRepository('/path/to/repo.git', {
///   bare: true,
/// });
/// ```
pub fn init_repository(
  path: String,
  options: Option<OptionsArg<RepositoryInitOptions>>,
  signal: Option<AbortSignal>,
) -> AsyncTask<InitRepositoryTask> {
  let options = options.map(|x| x.0);
  AsyncTask::with_optional_signal(InitRepositoryTask { path, options }, signal)
}

pub struct OpenRepositoryTask {
  path: String,
  options: Option<RepositoryOpenOptions>,
}

#[napi]
impl Task for OpenRepositoryTask {
  type Output = git2::Repository;
  type JsValue = Repository;

  fn compute(&mut self) -> Result<Self::Output> {
    let options = self.options.to_owned().unwrap_or_default();
    let flags = options.flags();
    let ceiling_dirs = options.ceiling_dirs.unwrap_or_default();
    let inner = git2::Repository::open_ext(&self.path, flags, ceiling_dirs).map_err(crate::Error::from)?;
    Ok(inner)
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    Err(crate::error::reject(env, err))
  }

  fn resolve(&mut self, env: Env, output: Self::Output) -> Result<Self::JsValue> {
    let from_env = self.options.as_ref().and_then(|x| x.from_env) == Some(true);
    Ok(Repository {
      from_env,
      ..Repository::new(env, output)
    })
  }
}

#[napi(catch_unwind)]
/// Attempt to open an already-existing repository at `path`.
///
/// @category Repository
/// @signature
/// ```ts
/// function openRepository(
///   path: string,
///   options?: RepositoryOpenOptions | null | undefined,
///   signal?: AbortSignal | null | undefined,
/// ): Promise<Repository>;
/// ```
///
/// @param {string} path - Directory path to repository already-existing.
/// @param {RepositoryOpenOptions} [options] - Options which can be used to configure
/// how a repository is initialized.
/// @param {AbortSignal} [signal] - Abort signal.
///
/// @returns Opened repository.
///
/// @example
///
/// Basic example.
///
/// ```ts
/// import { openRepository } from 'es-git';
///
/// const repo = await openRepository('/path/to/repo');
/// ```
///
/// Open bare repository.
///
/// ```ts
/// import { openRepository } from 'es-git';
///
/// const repo = await openRepository('/path/to/repo.git', {
///   bare: true,
/// });
/// ```
pub fn open_repository(
  path: String,
  options: Option<OptionsArg<RepositoryOpenOptions>>,
  signal: Option<AbortSignal>,
) -> AsyncTask<OpenRepositoryTask> {
  let options = options.map(|x| x.0);
  AsyncTask::with_optional_signal(OpenRepositoryTask { path, options }, signal)
}

pub struct DiscoverRepositoryTask {
  path: String,
  options: DiscoverRepositoryOptions,
}

#[napi]
impl Task for DiscoverRepositoryTask {
  type Output = git2::Repository;
  type JsValue = Repository;

  fn compute(&mut self) -> Result<Self::Output> {
    let mut flags = git2::RepositoryOpenFlags::empty();
    flags.set(
      git2::RepositoryOpenFlags::CROSS_FS,
      self.options.cross_fs.unwrap_or(true),
    );
    let ceiling_dirs = self.options.ceiling_dirs.iter().flatten();
    let inner = git2::Repository::open_ext(&self.path, flags, ceiling_dirs).map_err(crate::Error::from)?;
    Ok(inner)
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    Err(crate::error::reject(env, err))
  }

  fn resolve(&mut self, env: Env, output: Self::Output) -> Result<Self::JsValue> {
    Ok(Repository::new(env, output))
  }
}

#[napi(catch_unwind)]
/// Attempt to open an already-existing repository at or above `path`.
///
/// This starts at `path` and looks up the filesystem hierarchy
/// until it finds a repository.
///
/// @category Repository
/// @signature
/// ```ts
/// function discoverRepository(
///   path: string,
///   options?: DiscoverRepositoryOptions | null | undefined,
///   signal?: AbortSignal | null | undefined,
/// ): Promise<Repository>;
/// ```
///
/// @param {string} path - Directory path to discover repository.
/// @param {DiscoverRepositoryOptions} [options] - Options that limit the search.
/// @param {AbortSignal} [signal] - Abort signal.
///
/// @returns Git repository.
pub fn discover_repository(
  path: String,
  options: Option<OptionsArg<DiscoverRepositoryOptions>>,
  signal: Option<AbortSignal>,
) -> AsyncTask<DiscoverRepositoryTask> {
  let options = options.map(|x| x.0).unwrap_or_default();
  AsyncTask::with_optional_signal(DiscoverRepositoryTask { path, options }, signal)
}

pub struct CloneRepositoryTask {
  url: String,
  path: std::io::Result<PathBuf>,
  options: Option<RepositoryCloneOptions>,
}

#[napi]
impl Task for CloneRepositoryTask {
  type Output = git2::Repository;
  type JsValue = Repository;

  fn compute(&mut self) -> Result<Self::Output> {
    let path = self.path.as_ref().map_err(|e| Error::from_reason(e.to_string()))?;
    let default_options = FetchOptions::default();
    let callback_error = CallbackError::default();
    let mut builder = git2::build::RepoBuilder::new();
    let mut recursive = false;
    let sparse_directories = self.options.as_ref().and_then(|opts| opts.sparse_checkout.as_deref());
    if let Some(directories) = sparse_directories {
      ensure_valid_directories(directories)?;
    }
    if let Some(opts) = &self.options {
      if sparse_directories.is_some() && (opts.bare == Some(true) || opts.recursive == Some(true)) {
        return Err(
          crate::Error::SparseCheckout("sparseCheckout cannot be combined with bare or recursive".to_string()).into(),
        );
      }
      if let Some(bare) = opts.bare {
        builder.bare(bare);
      }
      if let Some(branch) = &opts.branch {
        builder.branch(reject_nul("branch", branch)?);
      }
      if let Some(true) = &opts.recursive {
        recursive = true;
      }
    }
    let fetch = self.options.as_ref().and_then(|x| x.fetch.as_ref());
    let fetch = fetch.unwrap_or(&default_options);
    builder.fetch_options(fetch.to_git2_fetch_options(None, &callback_error)?);
    let mut checkout = git2::build::CheckoutBuilder::new();
    if sparse_directories.is_some() {
      checkout.dry_run();
    }
    stop_checkout_when_aborted(&mut checkout);
    builder.with_checkout(checkout);
    let result = stoppable(|| builder.clone(&self.url, path)).map_err(|e| fetch.restore_callback_failure(e));
    let inner = callback_error.check(result)?;
    if let Some(directories) = sparse_directories {
      setup_cloned_repository(&inner, directories)?;
    }
    if recursive {
      update_submodules(&inner)?;
    }
    Ok(inner)
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    Err(crate::error::reject(env, err))
  }

  fn resolve(&mut self, env: Env, output: Self::Output) -> Result<Self::JsValue> {
    Ok(Repository::new(env, output))
  }
}

#[napi(catch_unwind)]
/// Clone a remote repository.
///
/// This will use the options configured so far to clone the specified URL
/// into the specified local path.
///
/// @category Repository
///
/// @signature
/// ```ts
/// function cloneRepository(
///   url: string,
///   path: string,
///   options?: RepositoryCloneOptions | null | undefined,
///   signal?: AbortSignal | null | undefined
/// ): Promise<Repository>;
/// ```
///
/// @param {string} url - Remote URL for repository.
/// @param {string} path - Local path to clone repository.
/// @param {RepositoryCloneOptions|undefined|null} [options] - Clone options for repository.
/// @param {AbortSignal|undefined|null} [signal] - Abort signal.
/// @returns Repository instance
///
/// @throws Throws an `InvalidArg` error if `options.fetch.credential` is missing a field required by its `type`
/// (`privateKeyPath` for `SSHKeyFromPath`, `privateKey` for `SSHKey`, `password` for `Plain`,
/// `username` for `Username`),
/// even if the remote does not require authentication. Throws an error if the clone fails.
///
/// @example
///
/// Clone repository using `https://` protocol.
///
/// ```ts
/// import { cloneRepository } from 'es-git';
///
/// const repo = await cloneRepository(
///   'https://github.com/toss/es-git',
///   '/path/to/clone',
/// );
/// ```
///
/// Clone repository using `git://` protocol.
///
/// ```ts
/// import { cloneRepository } from 'es-git';
///
/// const repo = await cloneRepository(
///   'git@github.com:toss/es-git',
///   '/path/to/clone',
/// );
/// ```
///
/// Clone repository with authentication.
///
/// ```ts
/// import { cloneRepository } from 'es-git';
///
/// // Authenticate using ssh-agent
/// const repo = await cloneRepository('git@github.com:toss/es-git', '.', {
///   fetch: {
///     credential: {
///       type: 'SSHKeyFromAgent',
///     },
///   },
/// });
/// ```
///
/// Clone repository with a token that is read only when the server asks for authentication.
///
/// ```ts
/// import { cloneRepository } from 'es-git';
///
/// const repo = await cloneRepository('https://github.com/toss/es-git', '.', {
///   fetch: {
///     credential: async () => ({ type: 'Plain', password: await readTokenFromKeychain() }),
///   },
/// });
/// ```
///
/// Shallow clone repository with only the latest commit.
///
/// ```ts
/// import { cloneRepository } from 'es-git';
///
/// const repo = await cloneRepository('https://github.com/toss/es-git', '/path/to/clone', {
///   fetch: { depth: 1 },
/// });
/// console.log(repo.isShallow()); // true
///
/// // Fetch the rest of the history later.
/// await repo.getRemote('origin').fetch([], { fetch: { unshallow: true } });
/// console.log(repo.isShallow()); // false
/// ```
pub fn clone_repository(
  url: String,
  path: String,
  options: Option<OptionsArg<RepositoryCloneOptions>>,
  signal: Option<AbortSignal>,
) -> AsyncTask<CloneRepositoryTask> {
  // libgit2 deletes this path again when the clone fails, and the working directory can change before that.
  let path = std::path::absolute(path);
  let options = options.map(|x| x.0);
  AsyncTask::with_optional_signal(CloneRepositoryTask { url, path, options }, signal)
}

#[napi(catch_unwind)]
/// Open a repository from a worktree.
///
/// This will open the repository associated with the given worktree.
///
/// @category Repository
///
/// @signature
/// ```ts
/// function openRepositoryFromWorktree(worktree: Worktree): Repository;
/// ```
///
/// @param {Worktree} worktree - Worktree to open repository from.
/// @returns {Repository} Repository instance.
/// @throws Throws error if opening the repository fails.
///
/// @example
///
/// Open a repository from a worktree.
///
/// ```ts
/// import { openWorktreeFromRepository, openRepositoryFromWorktree } from 'es-git';
///
/// const worktree = await openWorktreeFromRepository(repo);
/// const repo = openRepositoryFromWorktree(worktree);
/// ```
pub fn open_repository_from_worktree(env: Env, worktree: &Worktree) -> crate::Result<Repository> {
  let git2_repository: git2::Repository = git2::Repository::open_from_worktree(&worktree.inner)?;
  Ok(Repository::new(env, git2_repository))
}
