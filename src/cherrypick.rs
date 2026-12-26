use crate::checkout::CheckoutOptions;
use crate::commit::Commit;
use crate::handle::Shared;
use crate::index::Index;
use crate::merge::MergeOptions;
use crate::repository::Repository;
use crate::sparse_checkout::ensure_not_sparse;
use crate::util::options_with_mainline;
use napi::bindgen_prelude::{Env, Unknown};
use napi_derive::napi;

/// Options for cherrypick behavior.
#[napi(object)]
pub struct CherrypickOptions {
  /// Parent number for merge commits (1-based).
  ///
  /// The changes to apply are the ones the merge made relative to this parent. For a
  /// branch merged into main, `1` is main, so `1` applies the changes of the branch.
  pub mainline: Option<u32>,
  /// Options for merge resolution when cherrypicking a merge commit.
  pub merge_options: Option<MergeOptions>,
  /// Options for checkout behavior when updating working directory.
  pub checkout_options: Option<CheckoutOptions>,
}

//Convert napi object to git2::CherrypickOptions
impl TryFrom<CherrypickOptions> for git2::CherrypickOptions<'static> {
  type Error = crate::Error;

  fn try_from(value: CherrypickOptions) -> crate::Result<Self> {
    let mut git2_cherrypick_options = git2::CherrypickOptions::new();
    if let Some(mainline) = value.mainline {
      git2_cherrypick_options.mainline(mainline);
    }
    if let Some(merge_opts) = value.merge_options {
      git2_cherrypick_options.merge_opts(merge_opts.into());
    }
    if let Some(checkout_opts) = value.checkout_options {
      git2_cherrypick_options.checkout_builder(checkout_opts.try_into()?);
    }
    Ok(git2_cherrypick_options)
  }
}

#[napi(object)]
#[derive(Default)]
/// Options for `Repository.cherrypickCommit()`.
pub struct CherrypickCommitOptions {
  /// Parent number for merge commits (1-based).
  ///
  /// The changes to apply are the ones the merge made relative to this parent. For a
  /// branch merged into main, `1` is main, so `1` applies the changes of the branch.
  pub mainline: Option<u32>,
  /// Options for merge conflict resolution.
  pub merge_options: Option<MergeOptions>,
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Cherrypicks the given commit onto HEAD and updates the working tree and index.
  /// This method prepares the index and tree as if the commit were applied, but does not actually make a new commit.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   cherrypick(
  ///     commit: Commit,
  ///     options?: CherrypickOptions | undefined | null,
  ///   ): void;
  /// }
  /// ```
  ///
  /// @param {Commit} commit - The commit to cherrypick.
  /// @param {CherrypickOptions} [options] - Options for the cherrypick operation.
  /// @throws {Error} If the commit is a merge commit and no mainline is specified.
  /// @throws {Error} If there are conflicts during the cherrypick operation.
  /// @throws {Error} If sparse checkout is enabled, because cherrypicking does not respect it.
  /// Call `sparseCheckoutDisable()` first.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('./path/to/repo');
  /// const cherrypickCommit = repo.getCommit('cherrypick-commit');
  ///
  /// // Cherrypick the commit onto HEAD and working tree
  /// repo.cherrypick(cherrypickCommit);
  /// repo.cleanupState();
  ///
  /// // Cherrypick the commit against our commit selecting the first parent as mainline (This is necessary because, for merge commits, there is ambiguity about which side of the merge should be treated as the baseline.)
  /// repo.cherrypick(cherrypickCommit, { mainline: 1 });
  /// repo.cleanupState();
  ///
  /// // Prevent working tree changes (dry run) but compute conflicts
  /// repo.cherrypick(cherrypickCommit, { checkoutOptions: { dryRun: true } });
  /// repo.cleanupState();
  ///
  /// // Cherrypick the commit against our commit selecting the first parent as mainline and prevent working tree changes (dry run) but compute conflicts
  /// repo.cherrypick(cherrypickCommit, { mainline: 1, checkoutOptions: { dryRun: true } });
  /// repo.cleanupState();
  /// ```
  pub fn cherrypick(&self, commit: &Commit, options: Option<CherrypickOptions>) -> crate::Result<()> {
    let repo = self.inner.get()?;
    ensure_not_sparse(&repo, "cherrypick")?;
    let mut git2_cherrypick_options = options.map(git2::CherrypickOptions::try_from).transpose()?;
    let _index = self.inner.change_index()?;
    repo
      .cherrypick(&*commit.inner.get()?, git2_cherrypick_options.as_mut())
      .map_err(crate::Error::from)?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Applies a cherrypick of `cherrypickCommit` against `ourCommit` and returns the resulting Index,
  /// without modifying the working directory or repository state.  
  /// This method does not write any changes to disk or update HEAD.
  /// it is useful for computing what the cherrypick result would look like without actually applying it.  
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   cherrypickCommit(
  ///     cherrypickCommit: Commit,
  ///     ourCommit: Commit,
  ///     options?: CherrypickCommitOptions | undefined | null,
  ///   ): Index;
  /// }
  /// ```
  ///
  /// @param {Commit} cherrypickCommit - The commit to cherrypick.
  /// @param {Commit} ourCommit - The commit to cherrypick against (usually HEAD).
  /// @param {CherrypickCommitOptions} [options] - Options for the cherrypick.
  /// @returns The index result.
  /// @throws {Error} If the cherrypick commit is a merge and `mainline` is not set.
  /// @throws {Error} If there are conflicts and `mergeOptions.failOnConflict` is `true`. Otherwise the returned index has the conflicts.
  ///
  /// @example
  /// ```ts
  /// // This is an example for cherrypick_commit
  /// import { openRepository } from "es-git";
  ///
  /// const repo = await openRepository("./path/to/repo");
  /// const cherry = repo.getCommit("cherrypick-commit");
  /// const target = repo.getCommit("onto-commit");
  ///
  /// // Returns the Index resulting from the cherrypick in memory,
  /// // without affecting HEAD or the working tree.
  /// const idx = repo.cherrypickCommit(cherry, target);
  ///
  /// // For a merge commit, `mainline` says which parent to use as the baseline (1 or 2).
  /// const merge = repo.getCommit("merge-commit");
  /// const mergeIdx = repo.cherrypickCommit(merge, target, { mainline: 1 });
  ///
  /// // You can check for conflicts with idx.hasConflicts()
  /// ```
  pub fn cherrypick_commit(
    &self,
    env: Env,
    cherrypick_commit: &Commit,
    our_commit: &Commit,
    #[napi(ts_arg_type = "CherrypickCommitOptions | undefined | null")] options: Option<Unknown>,
  ) -> crate::Result<Index> {
    let options = options_with_mainline::<CherrypickCommitOptions>(env, "cherrypickCommit", options)?;
    let git2_merge_options = options.merge_options.map(Into::into);
    let git2_index = self
      .inner
      .get()?
      .cherrypick_commit(
        &*cherrypick_commit.inner.get()?,
        &*our_commit.inner.get()?,
        options.mainline.unwrap_or(0),
        git2_merge_options.as_ref(),
      )
      .map_err(crate::Error::from)?;
    Ok(Index {
      inner: Shared::standalone(git2_index),
    })
  }
}
