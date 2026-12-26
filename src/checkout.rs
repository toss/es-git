use crate::index::Index;
use crate::object::GitObject;
use crate::pathspec;
use crate::repository::Repository;
use crate::sparse_checkout::{
  ensure_checkout_stays_sparse, ensure_index_checkout_stays_sparse, ensure_not_sparse, guard_index, IndexUse,
};
use crate::util::reject_nul;
use napi_derive::napi;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

#[napi(object)]
#[derive(Clone)]
pub struct CheckoutOptions {
  /// Do not change any file in the working directory.
  ///
  /// `merge()`, `cherrypick()` and `revert()` still change the repository with
  /// this option: conflicts in the paths of the checkout go into the index unless `updateIndex` is `false`
  /// or `skipUnmerged` is `true`, and `state()` changes until
  /// `cleanupState()`. Use `mergeCommits()`, `cherrypickCommit()` or
  /// `revertCommit()` to compute the result without a change to the working
  /// directory, the index or the state. They can still write objects.
  pub dry_run: Option<bool>,
  /// Take any action necessary to get the working directory to match the
  /// target including potentially discarding modified files.
  pub force: Option<bool>,
  /// Indicate that the checkout should be performed safely, allowing new
  /// files to be created but not overwriting existing files or changes.
  ///
  /// This is the default.
  pub safe: Option<bool>,
  /// In safe mode, create files that don't exist.
  ///
  /// Defaults to false.
  pub recreate_missing: Option<bool>,
  /// In safe mode, apply safe file updates even when there are conflicts
  /// instead of canceling the checkout.
  ///
  /// Defaults to false.
  pub allow_conflicts: Option<bool>,
  /// Remove untracked files from the working dir.
  ///
  /// Defaults to false.
  pub remove_untracked: Option<bool>,
  /// Remove ignored files from the working dir.
  ///
  /// Defaults to false.
  pub remove_ignored: Option<bool>,
  /// Only update the contents of files that already exist.
  ///
  /// If set, files will not be created or deleted.
  ///
  /// Defaults to false.
  pub update_only: Option<bool>,
  /// Prevents checkout from writing the updated files' information to the
  /// index.
  ///
  /// Defaults to true.
  pub update_index: Option<bool>,
  /// Indicate whether the index and git attributes should be refreshed from
  /// disk before any operations.
  ///
  /// Defaults to true,
  pub refresh: Option<bool>,
  /// Skip files with unmerged index entries.
  ///
  /// Defaults to false.
  pub skip_unmerged: Option<bool>,
  /// Indicate whether the checkout should proceed on conflicts by using the
  /// stage 2 version of the file ("ours").
  ///
  /// Defaults to false.
  pub use_ours: Option<bool>,
  /// Indicate whether the checkout should proceed on conflicts by using the
  /// stage 3 version of the file ("theirs").
  ///
  /// Defaults to false.
  pub use_theirs: Option<bool>,
  /// Indicate whether ignored files should be overwritten during the checkout.
  ///
  /// Defaults to true.
  pub overwrite_ignored: Option<bool>,
  /// Indicate whether a normal merge file should be written for conflicts.
  ///
  /// Defaults to false.
  pub conflict_style_merge: Option<bool>,
  /// Indicates whether to include common ancestor data in diff3 format files
  /// for conflicts.
  ///
  /// Defaults to false.
  pub conflict_style_diff3: Option<bool>,
  /// Treat paths specified in `path` as exact file paths
  /// instead of as pathspecs.
  pub disable_pathspec_match: Option<bool>,
  /// Indicate whether to apply filters like CRLF conversion.
  pub disable_filters: Option<bool>,
  /// Set the mode with which new directories are created.
  ///
  /// Default is 0755
  pub dir_perm: Option<i32>,
  /// Set the mode with which new files are created.
  ///
  /// The default is 0644 or 0755 as dictated by the blob.
  pub file_perm: Option<i32>,
  /// Add a path to be checked out.
  ///
  /// The path is a [pathspec](https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec) pattern, unless
  /// `disablePathspecMatch` is set.
  ///
  /// If no paths are specified, then all files are checked out. Otherwise
  /// only these specified paths are checked out.
  pub path: Option<String>,
  /// Set the directory to check out to
  pub target_dir: Option<String>,
  /// The name of the common ancestor side of conflicts
  pub ancestor_label: Option<String>,
  /// The name of the common our side of conflicts
  pub our_label: Option<String>,
  /// The name of the common their side of conflicts
  pub their_label: Option<String>,
}

impl TryFrom<CheckoutOptions> for git2::build::CheckoutBuilder<'static> {
  type Error = crate::Error;

  fn try_from(value: CheckoutOptions) -> crate::Result<Self> {
    let mut builder = git2::build::CheckoutBuilder::new();
    if let Some(true) = value.dry_run {
      builder.dry_run();
    }
    if let Some(true) = value.force {
      builder.force();
    }
    if let Some(true) = value.safe {
      builder.safe();
    }
    if let Some(allow) = value.recreate_missing {
      builder.recreate_missing(allow);
    }
    if let Some(allow) = value.allow_conflicts {
      builder.allow_conflicts(allow);
    }
    if let Some(remove) = value.remove_untracked {
      builder.remove_untracked(remove);
    }
    if let Some(remove) = value.remove_ignored {
      builder.remove_ignored(remove);
    }
    if let Some(update) = value.update_only {
      builder.update_only(update);
    }
    if let Some(update) = value.update_index {
      builder.update_index(update);
    }
    if let Some(refresh) = value.refresh {
      builder.refresh(refresh);
    }
    if let Some(skip) = value.skip_unmerged {
      builder.skip_unmerged(skip);
    }
    if let Some(ours) = value.use_ours {
      builder.use_ours(ours);
    }
    if let Some(theirs) = value.use_theirs {
      builder.use_theirs(theirs);
    }
    if let Some(overwrite) = value.overwrite_ignored {
      builder.overwrite_ignored(overwrite);
    }
    if let Some(on) = value.conflict_style_merge {
      builder.conflict_style_merge(on);
    }
    if let Some(on) = value.conflict_style_diff3 {
      builder.conflict_style_diff3(on);
    }
    if let Some(disable) = value.disable_filters {
      builder.disable_filters(disable);
    }
    if let Some(perm) = value.dir_perm {
      builder.dir_perm(perm);
    }
    if let Some(perm) = value.file_perm {
      builder.file_perm(perm);
    }
    if let Some(path) = value.path {
      let path = [reject_nul("path", path)?];
      let (patterns, is_literal) = pathspec::for_options(&path, value.disable_pathspec_match);
      builder.disable_pathspec_match(is_literal);
      for pattern in patterns {
        builder.path(pattern);
      }
    }
    if let Some(dst) = value.target_dir {
      builder.target_dir(Path::new(&reject_nul("targetDir", dst)?));
    }
    if let Some(label) = value.ancestor_label {
      builder.ancestor_label(&reject_nul("ancestorLabel", label)?);
    }
    if let Some(label) = value.our_label {
      builder.our_label(&reject_nul("ourLabel", label)?);
    }
    if let Some(label) = value.their_label {
      builder.their_label(&reject_nul("theirLabel", label)?);
    }
    Ok(builder)
  }
}

/// The directory that a dry run changes instead of the working directory. It is removed when this is dropped.
///
/// In a dry run libgit2 still writes files with conflicts, and still removes files with `force`,
/// `removeUntracked` and `removeIgnored`.
pub(crate) struct DryRunDirectory(PathBuf);

impl DryRunDirectory {
  /// Makes `builder` use a new directory if `options` ask for a dry run. Keep the result until the checkout is done.
  pub(crate) fn redirect(
    repo: &git2::Repository,
    options: Option<&CheckoutOptions>,
    builder: &mut git2::build::CheckoutBuilder<'_>,
  ) -> std::io::Result<Option<Self>> {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let Some(options) = options.filter(|x| x.dry_run == Some(true)) else {
      return Ok(None);
    };
    let can_check_out = match &options.target_dir {
      Some(target) => is_or_can_be_directory(Path::new(target)),
      None => !repo.is_bare(),
    };
    if !can_check_out {
      // libgit2 rejects the target before it changes anything, but only if it is not replaced here.
      return Ok(None);
    }
    let directory = loop {
      let count = COUNT.fetch_add(1, Ordering::Relaxed);
      let name = format!("es-git-dry-run-{}-{count}", std::process::id());
      let directory = repo.path().join(name);
      match std::fs::create_dir(&directory) {
        Ok(()) => break directory,
        // Left by a process that crashed.
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e),
      }
    };
    builder.target_dir(&directory);
    Ok(Some(Self(directory)))
  }
}

/// Whether libgit2 can use `path` as the target directory. It creates the last part if that is missing.
fn is_or_can_be_directory(path: &Path) -> bool {
  if path.is_dir() {
    return true;
  }
  // Without a slash at the end, which would follow a symbolic link.
  let path = path.components().as_path();
  let is_missing = path
    .symlink_metadata()
    .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
  is_missing && path.parent().is_some_and(|x| x.as_os_str().is_empty() || x.is_dir())
}

impl Drop for DryRunDirectory {
  #[expect(
    clippy::let_underscore_must_use,
    reason = "the checkout is done, and a directory that is left behind in the git directory does no harm"
  )]
  fn drop(&mut self) {
    let _ = std::fs::remove_dir_all(&self.0);
  }
}

/// Keep the returned directory until the checkout is done.
pub(crate) fn checkout_builder(
  repo: &git2::Repository,
  options: Option<CheckoutOptions>,
) -> crate::Result<(Option<git2::build::CheckoutBuilder<'static>>, Option<DryRunDirectory>)> {
  let Some(options) = options else {
    return Ok((None, None));
  };
  let mut builder = git2::build::CheckoutBuilder::try_from(options.clone())?;
  let directory = DryRunDirectory::redirect(repo, Some(&options), &mut builder)?;
  Ok((Some(builder), directory))
}

fn ensure_checkout_allowed(
  repo: &git2::Repository,
  operation: &str,
  options: Option<&CheckoutOptions>,
) -> crate::Result<()> {
  let rewrites_excluded_files = options.is_some_and(|x| x.force == Some(true) || x.recreate_missing == Some(true));
  if rewrites_excluded_files {
    return ensure_not_sparse(repo, operation);
  }
  Ok(())
}

/// How a checkout of anything but the index itself uses the index.
fn index_use(options: Option<&CheckoutOptions>) -> IndexUse {
  match options.and_then(|x| x.refresh) {
    Some(false) => IndexUse::InMemory,
    _ => IndexUse::Reloaded,
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Updates files in the index and the working tree to match the content of
  /// the commit pointed at by HEAD.
  ///
  /// If the repository already has an index, files are compared with HEAD. Right after `setHead()` this then does not
  /// write the files that differ between the two commits, unless `force` is set; `recreateMissing` writes only the
  /// missing ones. To switch branches, call `checkoutTree()` with the new commit before `setHead()`.
  ///
  /// With `force`, a staged change stays in the index if the file in the working directory already equals the one in HEAD.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   checkoutHead(options?: CheckoutOptions | undefined | null): void;
  /// }
  /// ```
  ///
  /// @param {CheckoutOptions} [options] - Options for checkout.
  /// @throws Throws if sparse checkout is enabled and `force` or `recreateMissing` is set,
  /// because those write every file regardless of it. Call `sparseCheckoutDisable()` first.
  pub fn checkout_head(&self, options: Option<CheckoutOptions>) -> crate::Result<()> {
    let repo = self.inner.get()?;
    ensure_checkout_allowed(&repo, "checkoutHead with force or recreateMissing", options.as_ref())?;
    let _index = self.inner.change_index()?;
    guard_index(&self.inner, index_use(options.as_ref()))?;
    let (mut builder, _dry_run) = checkout_builder(&repo, options)?;
    repo.checkout_head(builder.as_mut())?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Updates files in the working tree to match the content of the index.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   checkoutIndex(
  ///     index?: Index | undefined | null,
  ///     options?: CheckoutOptions | undefined | null,
  ///   ): void;
  /// }
  /// ```
  ///
  /// @param {Index} [index] - Index to checkout. If not given, the repository's index will be used.
  /// @param {CheckoutOptions} [options] - Options for checkout.
  /// @throws Throws if sparse checkout is enabled and `force` or `recreateMissing` is set,
  /// because those write every file regardless of it, or if the index has added or changed files outside the sparse
  /// checkout, or a file in place of a directory with such files. Call `sparseCheckoutDisable()` first.
  pub fn checkout_index(&self, index: Option<&Index>, options: Option<CheckoutOptions>) -> crate::Result<()> {
    let repo = self.inner.get()?;
    ensure_checkout_allowed(&repo, "checkoutIndex with force or recreateMissing", options.as_ref())?;
    let is_own_index = index.is_none_or(|x| x.inner.is_index_of(&self.inner));
    let changing = self.inner.change_index()?;
    let staged = guard_index(
      &self.inner,
      match is_own_index {
        true => IndexUse::InMemory,
        false => index_use(options.as_ref()),
      },
    )?;
    drop(changing);
    // Not held during the checkout, which changes the index.
    let given = index.map(|x| x.inner.get()).transpose()?;
    ensure_index_checkout_stays_sparse(
      &repo,
      &staged,
      given.as_deref().unwrap_or(&staged),
      options.as_ref(),
      "checkoutIndex of an index",
    )?;
    drop(given);
    let (mut builder, _dry_run) = checkout_builder(&repo, options)?;
    let _index = match index {
      Some(index) if index.inner.is_index_of(&self.inner) => None,
      _ => Some(self.inner.change_index()?),
    };
    let mut index = index.map(|x| x.inner.get_mut()).transpose()?;
    repo.checkout_index(index.as_deref_mut(), builder.as_mut())?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Updates files in the index and working tree to match the content of the
  /// tree pointed at by the treeish.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   checkoutTree(treeish: GitObject, options?: CheckoutOptions | undefined | null): void;
  /// }
  /// ```
  ///
  /// @param {GitObject} treeish - Git object which tree pointed.
  /// @param {CheckoutOptions} [options] - Options for checkout.
  /// @throws Throws if sparse checkout is enabled and `force` or `recreateMissing` is set,
  /// because those write every file regardless of it, or if the tree adds or changes files outside the sparse checkout,
  /// deletes one that has staged changes, or has a file in place of a directory with such files. Call
  /// `sparseCheckoutDisable()` first.
  pub fn checkout_tree(&self, treeish: &GitObject, options: Option<CheckoutOptions>) -> crate::Result<()> {
    let repo = self.inner.get()?;
    ensure_checkout_allowed(&repo, "checkoutTree with force or recreateMissing", options.as_ref())?;
    let _index = self.inner.change_index()?;
    let staged = guard_index(&self.inner, index_use(options.as_ref()))?;
    ensure_checkout_stays_sparse(
      &repo,
      &staged,
      &*treeish.inner.get()?,
      options.as_ref(),
      "checkoutTree of a tree",
    )?;
    let (mut builder, _dry_run) = checkout_builder(&repo, options)?;
    repo.checkout_tree(&*treeish.inner.get()?, builder.as_mut())?;
    Ok(())
  }
}
