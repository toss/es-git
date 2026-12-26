use crate::checkout::{checkout_builder, CheckoutOptions};
use crate::commit::Commit;
use crate::handle::Shared;
use crate::index::Index;
use crate::merge::MergeOptions;
use crate::repository::Repository;
use crate::sparse_checkout::ensure_not_sparse;
use crate::util::options_with_mainline;
use napi::bindgen_prelude::{Env, Unknown};
use napi_derive::napi;

#[napi(object)]
#[derive(Default)]
/// Options for revert behavior.
///
/// Controls how a revert is performed when applying the inverse of a commit.
///
/// @example
/// ```ts
/// import { openRepository } from 'es-git';
///
/// const repo = await openRepository('./path/to/repo');
/// const head = repo.head().target()!;
/// const commit = repo.getCommit(head);
///
/// // Simple revert
/// repo.revert(commit);
/// repo.cleanupState();
///
/// // Revert a merge commit selecting the first parent as mainline
/// repo.revert(commit, { mainline: 1 });
/// repo.cleanupState();
///
/// // Prevent working tree changes (dry run) but compute conflicts
/// repo.revert(commit, { checkoutOptions: { dryRun: true } });
/// repo.cleanupState();
/// ```
pub struct RevertOptions {
  /// Parent number for merge commits (1-based).
  ///
  /// The changes to undo are the ones the merge made relative to this parent. For a
  /// branch merged into main, `1` is main, so `1` undoes the changes of the branch.
  pub mainline: Option<u32>,
  /// Options for merge conflict resolution.
  pub merge_options: Option<MergeOptions>,
  /// Options for checkout behavior when updating working directory.
  pub checkout_options: Option<CheckoutOptions>,
}

impl From<RevertOptions> for git2::RevertOptions<'static> {
  /// Leaves out `checkout_options`, which need the repository.
  fn from(value: RevertOptions) -> Self {
    let mut options = git2::RevertOptions::new();
    if let Some(mainline) = value.mainline {
      options.mainline(mainline);
    }
    if let Some(merge_options) = value.merge_options {
      options.merge_opts(merge_options.into());
    }
    options
  }
}

#[napi(object)]
#[derive(Default)]
/// Options for `Repository.revertCommit()`.
pub struct RevertCommitOptions {
  /// Parent number for merge commits (1-based).
  ///
  /// The changes to undo are the ones the merge made relative to this parent. For a
  /// branch merged into main, `1` is main, so `1` undoes the changes of the branch.
  pub mainline: Option<u32>,
  /// Options for merge conflict resolution.
  pub merge_options: Option<MergeOptions>,
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Reverts the given commit, applying the inverse of its changes to the
  /// HEAD commit and the working directory.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   revert(
  ///     commit: Commit,
  ///     options?: RevertOptions | undefined | null,
  ///   ): void;
  /// }
  /// ```
  ///
  /// @param {Commit} commit - The commit to revert.
  /// @param {RevertOptions} [options] - Options for the revert operation.
  /// @throws {Error} If the commit is a merge commit and no mainline is specified.
  /// @throws {Error} If there are conflicts during the revert operation.
  /// @throws {Error} If sparse checkout is enabled, because reverting does not respect it. Call
  /// `sparseCheckoutDisable()` first.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('./path/to/repo');
  /// const last = repo.head().target()!;
  /// const commit = repo.getCommit(last);
  ///
  /// // Revert and update working tree
  /// repo.revert(commit);
  /// repo.cleanupState();
  ///
  /// // Revert a merge commit: specify the mainline parent
  /// // repo.revert(mergeCommit, { mainline: 1 });
  /// // repo.cleanupState();
  /// ```
  pub fn revert(&self, commit: &Commit, options: Option<RevertOptions>) -> crate::Result<()> {
    let repo = self.inner.get()?;
    ensure_not_sparse(&repo, "revert")?;
    let mut options = options.unwrap_or_default();
    let (checkout, _dry_run) = checkout_builder(&repo, options.checkout_options.take())?;
    let mut git_options = git2::RevertOptions::from(options);
    if let Some(checkout) = checkout {
      git_options.checkout_builder(checkout);
    }
    let _index = self.inner.change_index()?;
    repo.revert(&*commit.inner.get()?, Some(&mut git_options))?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Reverts the given commit against the given "our" commit, producing an
  /// index that reflects the result of the revert.
  ///
  /// The returned index must be written to disk for the changes to take effect.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   revertCommit(
  ///     revertCommit: Commit,
  ///     ourCommit: Commit,
  ///     options?: RevertCommitOptions | undefined | null,
  ///   ): Index;
  /// }
  /// ```
  ///
  /// @param {Commit} revertCommit - The commit to revert.
  /// @param {Commit} ourCommit - The commit to revert against (usually HEAD).
  /// @param {RevertCommitOptions} [options] - Options for the revert.
  /// @returns The index result.
  /// @throws {Error} If the revert commit is a merge and `mainline` is not set.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('./path/to/repo');
  /// const head = repo.head().target()!;
  /// const our = repo.getCommit(head);
  /// const target = repo.getCommit(head);
  ///
  /// // Compute a revert index and apply to working tree
  /// const idx = repo.revertCommit(target, our);
  /// repo.checkoutIndex(idx);
  /// ```
  pub fn revert_commit(
    &self,
    env: Env,
    revert_commit: &Commit,
    our_commit: &Commit,
    #[napi(ts_arg_type = "RevertCommitOptions | undefined | null")] options: Option<Unknown>,
  ) -> crate::Result<Index> {
    let options = options_with_mainline::<RevertCommitOptions>(env, "revertCommit", options)?;
    let opts = options.merge_options.map(git2::MergeOptions::from);
    let inner = self.inner.get()?.revert_commit(
      &*revert_commit.inner.get()?,
      &*our_commit.inner.get()?,
      options.mainline.unwrap_or(0),
      opts.as_ref(),
    )?;
    Ok(Index {
      inner: Shared::standalone(inner),
    })
  }
}
