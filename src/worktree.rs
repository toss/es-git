use crate::repository::Repository;
use crate::util::path_to_string;
use napi_derive::napi;
use std::ops::Deref;
use std::path::{Path, PathBuf};

#[napi(object)]
/// Lock Status of a worktree
pub struct WorktreeLockStatus {
  /// Whether the worktree is locked.
  pub status: WorktreeLockStatusType,
  /// Reason given when the worktree was locked, if any. Bytes that are not valid utf8 are replaced with U+FFFD.
  pub reason: Option<String>,
}
#[napi(string_enum)]
/// Lock Status of a worktree
pub enum WorktreeLockStatusType {
  /// Worktree is Unlocked
  Unlocked,
  /// Worktree is locked with the optional message
  Locked,
}

#[napi(object)]
/// Options for adding a worktree.
pub struct WorktreeAddOptions {
  /// If enabled, this will cause the newly added worktree to be locked.
  ///
  /// Defaults to `false`.
  pub lock: Option<bool>,

  /// If enabled, this will checkout the existing branch matching the worktree name.
  ///
  /// Defaults to `false`.
  pub checkout_existing: Option<bool>,

  /// reference name to use for the new worktree HEAD
  ///
  /// Defaults to `null`.
  pub ref_name: Option<String>,
}

#[napi(object)]
/// Options to configure how worktree pruning is performed.
pub struct WorktreePruneOptions {
  /// Controls whether valid (still existing on the filesystem) worktrees will be pruned.
  ///
  /// Defaults to `false`.
  pub valid: Option<bool>,

  /// Controls whether locked worktrees will be pruned.
  ///
  /// Defaults to `false`.
  pub locked: Option<bool>,

  /// Controls whether the actual working tree on the filesystem is recursively removed.
  ///
  /// Defaults to `false`.
  pub working_tree: Option<bool>,
}

impl From<WorktreePruneOptions> for git2::WorktreePruneOptions {
  fn from(value: WorktreePruneOptions) -> Self {
    let mut git2_worktree_prune_options = git2::WorktreePruneOptions::new();
    if let Some(valid) = value.valid {
      git2_worktree_prune_options.valid(valid);
    }
    if let Some(locked) = value.locked {
      git2_worktree_prune_options.locked(locked);
    }
    if let Some(working_tree) = value.working_tree {
      git2_worktree_prune_options.working_tree(working_tree);
    }
    git2_worktree_prune_options
  }
}

fn worktree_gitdir(repo: &git2::Repository, name: &str) -> PathBuf {
  repo.commondir().join("worktrees").join(name)
}

/// Reads the lock status from the administrative directory of a worktree.
///
/// `git2::Worktree::is_locked` panics on a reason that is not valid utf8 and has no way to get its bytes.
fn read_lock_status(gitdir: &Path) -> crate::Result<WorktreeLockStatus> {
  match std::fs::read(gitdir.join("locked")) {
    Ok(reason) => Ok(WorktreeLockStatus {
      status: WorktreeLockStatusType::Locked,
      reason: (!reason.is_empty()).then(|| String::from_utf8_lossy(&reason).into_owned()),
    }),
    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(WorktreeLockStatus {
      status: WorktreeLockStatusType::Unlocked,
      reason: None,
    }),
    Err(e) => Err(
      git2::Error::new(
        git2::ErrorCode::GenericError,
        git2::ErrorClass::Os,
        format!("failed to read the lock of the worktree: {e}"),
      )
      .into(),
    ),
  }
}

pub(crate) enum WorktreeInner {
  Owned(git2::Worktree),
}

impl Deref for WorktreeInner {
  type Target = git2::Worktree;

  fn deref(&self) -> &Self::Target {
    match self {
      Self::Owned(inner) => inner,
    }
  }
}

#[napi]
/// A class to represent a git worktree.
pub struct Worktree {
  pub(crate) inner: WorktreeInner,
  gitdir: PathBuf,
}

#[napi]
impl Worktree {
  #[napi(catch_unwind)]
  /// Get the name of this worktree.
  ///
  /// @category Worktree/Methods
  ///
  /// @signature
  /// ```ts
  /// class Worktree {
  ///   name(): string | null;
  /// }
  /// ```
  ///
  /// @returns Name of this worktree. Returns `null` if the worktree has no name.
  pub fn name(&self) -> Option<String> {
    self.inner.name().map(String::from)
  }

  #[napi(catch_unwind)]
  /// Get the path of this worktree.
  ///
  /// @category Worktree/Methods
  ///
  /// @signature
  /// ```ts
  /// class Worktree {
  ///   path(): string;
  /// }
  /// ```
  ///
  /// @returns Path of this worktree.
  pub fn path(&self) -> String {
    path_to_string(self.inner.path())
  }

  #[napi(catch_unwind)]
  /// Validate that the worktree is in a valid state.
  ///
  /// @category Worktree/Methods
  ///
  /// @signature
  /// ```ts
  /// class Worktree {
  ///   validate(): void;
  /// }
  /// ```
  ///
  /// @throws Throws error if the worktree is in an invalid state.
  pub fn validate(&self) -> crate::Result<()> {
    self.inner.validate().map_err(crate::Error::from)
  }

  #[napi(catch_unwind)]
  /// Lock the worktree.
  ///
  /// @category Worktree/Methods
  ///
  /// @signature
  /// ```ts
  /// class Worktree {
  ///   lock(reason?: string | null | undefined): void;
  /// }
  /// ```
  ///
  /// @param {string} [reason] - Optional reason for locking the worktree.
  /// @throws Throws error if locking fails.
  pub fn lock(&self, reason: Option<String>) -> crate::Result<()> {
    self.inner.lock(reason.as_deref()).map_err(crate::Error::from)
  }

  #[napi(catch_unwind)]
  /// Unlock the worktree.
  ///
  /// @category Worktree/Methods
  ///
  /// @signature
  /// ```ts
  /// class Worktree {
  ///   unlock(): void;
  /// }
  /// ```
  ///
  /// @throws Throws error if unlocking fails.
  pub fn unlock(&self) -> crate::Result<()> {
    self.inner.unlock().map_err(crate::Error::from)
  }

  #[napi(catch_unwind)]
  /// Check if the worktree is locked.
  ///
  /// @category Worktree/Methods
  ///
  /// @signature
  /// ```ts
  /// class Worktree {
  ///   isLocked(): boolean;
  /// }
  /// ```
  ///
  /// @returns `true` if the worktree is locked, `false` otherwise.
  /// @throws Throws error if checking the lock status fails.
  pub fn is_locked(&self) -> crate::Result<bool> {
    let lock_status = read_lock_status(&self.gitdir)?;
    Ok(matches!(lock_status.status, WorktreeLockStatusType::Locked))
  }

  #[napi(catch_unwind)]
  /// Get whether the worktree is locked, together with the reason it was locked for.
  ///
  /// @category Worktree/Methods
  ///
  /// @signature
  /// ```ts
  /// class Worktree {
  ///   lockStatus(): WorktreeLockStatus;
  /// }
  /// ```
  ///
  /// @returns Lock status of the worktree.
  /// @throws Throws error if checking the lock status fails.
  pub fn lock_status(&self) -> crate::Result<WorktreeLockStatus> {
    read_lock_status(&self.gitdir)
  }

  #[napi(catch_unwind)]
  /// Prune the worktree.
  ///
  /// @category Worktree/Methods
  ///
  /// @signature
  /// ```ts
  /// class Worktree {
  ///   prune(options?: WorktreePruneOptions | null | undefined): void;
  /// }
  /// ```
  ///
  /// @param {WorktreePruneOptions} [options] - Options for pruning the worktree.
  /// @throws Throws error if pruning fails.
  pub fn prune(&self, worktree_prune_options: Option<WorktreePruneOptions>) -> crate::Result<()> {
    let mut git2_worktree_prune_options = worktree_prune_options.map(git2::WorktreePruneOptions::from);
    self
      .inner
      .prune(git2_worktree_prune_options.as_mut())
      .map_err(crate::Error::from)
  }

  #[napi(catch_unwind)]
  /// Check if the worktree is prunable.
  ///
  /// @category Worktree/Methods
  ///
  /// @signature
  /// ```ts
  /// class Worktree {
  ///   isPrunable(options?: WorktreePruneOptions | null | undefined): boolean;
  /// }
  /// ```
  ///
  /// @param {WorktreePruneOptions} [options] - Options for checking if the worktree is prunable.
  /// @returns `true` if the worktree is prunable, `false` otherwise.
  /// @throws Throws error if checking fails.
  pub fn is_prunable(&self, worktree_prune_options: Option<WorktreePruneOptions>) -> crate::Result<bool> {
    let mut git2_worktree_prune_options = worktree_prune_options.map(git2::WorktreePruneOptions::from);
    self
      .inner
      .is_prunable(git2_worktree_prune_options.as_mut())
      .map_err(crate::Error::from)
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Add a new worktree to the repository.
  ///
  /// @category Repository/Methods
  ///
  /// @signature
  /// ```ts
  /// class Repository {
  ///   worktree(name: string, path: string, options?: WorktreeAddOptions | null | undefined): Worktree;
  /// }
  /// ```
  ///
  /// @param {string} name - Name of the worktree to add.
  /// @param {string} path - Path where the worktree should be created.
  /// @param {WorktreeAddOptions} [options] - Options for adding the worktree.
  /// @returns New worktree instance.
  /// @throws Throws error if adding the worktree fails (e.g., path already exists, invalid reference name, or filesystem errors).
  pub fn worktree(&self, name: String, path: String, options: Option<WorktreeAddOptions>) -> crate::Result<Worktree> {
    let repo = self.inner.get()?;
    let mut git2_opts = git2::WorktreeAddOptions::new();
    // add non reference options
    if let Some(ref _options) = options {
      if let Some(lock) = _options.lock {
        git2_opts.lock(lock);
      }
      if let Some(checkout_existing) = _options.checkout_existing {
        git2_opts.checkout_existing(checkout_existing);
      }
    }

    // add reference option
    let git2_reference = options
      .as_ref()
      .and_then(|opts| opts.ref_name.as_ref())
      .map(|ref_name| repo.find_reference(ref_name))
      .transpose()?;
    git2_opts.reference(git2_reference.as_ref());

    // add worktree
    let git2_worktree = repo.worktree(&name, Path::new(&path), Some(&git2_opts))?;
    Ok(Worktree {
      inner: WorktreeInner::Owned(git2_worktree),
      gitdir: worktree_gitdir(&repo, &name),
    })
  }

  #[napi(catch_unwind)]
  /// List the names of all worktrees in the repository.
  ///
  /// @category Repository/Methods
  ///
  /// @signature
  /// ```ts
  /// class Repository {
  ///   worktreeNames(): string[];
  /// }
  /// ```
  ///
  /// @returns Array of worktree names.
  /// @throws Throws error if listing worktrees fails (e.g., filesystem errors or repository corruption).
  pub fn worktree_names(&self) -> crate::Result<Vec<String>> {
    let git2_worktrees = self.inner.get()?.worktrees()?;
    let worktree_names: Vec<String> = git2_worktrees
      .iter()
      .filter_map(|name| name.map(ToString::to_string))
      .collect::<Vec<String>>();
    Ok(worktree_names)
  }

  #[napi(catch_unwind)]
  /// Tests whether this repository is a worktree.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   isWorktree(): boolean;
  /// }
  /// ```
  ///
  /// @returns Returns `true` if repository is a worktree.
  pub fn is_worktree(&self) -> crate::Result<bool> {
    Ok(self.inner.get()?.is_worktree())
  }

  #[napi(catch_unwind)]
  /// Find a worktree by name.
  ///
  /// @category Repository/Methods
  ///
  /// @signature
  /// ```ts
  /// class Repository {
  ///   findWorktree(name: string): Worktree | null;
  /// }
  /// ```
  ///
  /// @param {string} name - Name of the worktree to find.
  /// @returns Worktree instance. Returns `null` if there is no worktree with this name.
  /// @throws Throws error if the worktree exists but cannot be opened.
  pub fn find_worktree(&self, name: String) -> crate::Result<Option<Worktree>> {
    // The lookup does not set a message when the administrative files of a worktree are incomplete,
    // and libgit2 would report the last one it set. Reading that one clears it.
    git2::Error::last_error(0);
    let repo = self.inner.get()?;
    match repo.find_worktree(&name) {
      Ok(git2_worktree) => Ok(Some(Worktree {
        inner: WorktreeInner::Owned(git2_worktree),
        gitdir: worktree_gitdir(&repo, &name),
      })),
      Err(e) if e.code() == git2::ErrorCode::NotFound => Ok(None),
      Err(e) if e.class() == git2::ErrorClass::None && !name.contains('\0') => Err(
        git2::Error::new(
          e.code(),
          git2::ErrorClass::Worktree,
          format!("worktree '{name}' has no commondir, gitdir or HEAD file"),
        )
        .into(),
      ),
      Err(e) => Err(e.into()),
    }
  }
}

#[napi(catch_unwind)]
/// Open a worktree from a repository.
///
/// This will open the worktree associated with the given repository if the
/// repository is a worktree.
///
/// @category Worktree
///
/// @signature
/// ```ts
/// function openWorktreeFromRepository(repo: Repository): Worktree;
/// ```
///
/// @param {Repository} repo - Repository to open worktree from.
/// @returns {Worktree} Worktree instance.
/// @throws Throws error if the repository is not a worktree or if opening fails.
///
/// @example
///
/// Open a worktree from a repository.
///
/// ```ts
/// import { openRepository, openWorktreeFromRepository } from 'es-git';
///
/// const repo = await openRepository('.');
/// const worktree = openWorktreeFromRepository(repo);
/// ```
pub fn open_worktree_from_repository(repo: &Repository) -> crate::Result<Worktree> {
  let repo = repo.inner.get()?;
  let worktree = git2::Worktree::open_from_repository(&repo)?;
  Ok(Worktree {
    inner: WorktreeInner::Owned(worktree),
    gitdir: repo.path().to_path_buf(),
  })
}
