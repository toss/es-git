use crate::annotated_commit::AnnotatedCommit;
use crate::checkout::CheckoutOptions;
use crate::handle::{Borrow, Changing, Shared, UseMut};
use crate::index::Index;
use crate::iterable::next_or_throw;
use crate::merge::MergeOptions;
use crate::repository::Repository;
use crate::signature::{to_git_signature, SignaturePayload};
use crate::sparse_checkout::ensure_not_sparse;
use crate::util::{reject_nul, RenamedInmemory};
use napi::bindgen_prelude::*;
use napi::iterator::ScopedGenerator;
use napi_derive::napi;
use std::rc::Rc;

#[napi(object)]
pub struct RebaseCommitOptions {
  /// Signature for author.
  /// To keep the author from the original commit leave this as empty.
  pub author: Option<SignaturePayload>,
  /// Signature for commiter.
  pub committer: SignaturePayload,
  /// To keep the message from the original commit leave this as empty.
  pub message: Option<String>,
}

#[napi]
/// Representation of a rebase
/// Begin the rebase by iterating the returned `Rebase`
/// (e.g., `for (const op of rebase) { ... }` or calling `next()`).
pub struct Rebase {
  pub(crate) inner: Shared<git2::Rebase<'static>>,
  /// libgit2 keeps pointers to the paths and labels of the checkout options until the rebase is freed.
  _options: Option<Rc<git2::RebaseOptions<'static>>>,
  inmemory_index: Rc<Borrow>,
}

/// A step of a rebase changes the index of the repository, or the in-memory one.
struct RebaseStep<'a> {
  rebase: UseMut<'a, git2::Rebase<'static>>,
  _index: Changing,
  _inmemory_index: Changing,
}

impl Rebase {
  fn new(inner: Shared<git2::Rebase<'static>>, options: Option<git2::RebaseOptions<'static>>) -> Self {
    Self {
      inner,
      _options: options.map(Rc::new),
      inmemory_index: Rc::default(),
    }
  }

  fn step(&self) -> crate::Result<RebaseStep<'_>> {
    Ok(RebaseStep {
      rebase: self.inner.get_mut()?,
      _index: self.inner.change_index()?,
      _inmemory_index: Changing::new(&self.inmemory_index)?,
    })
  }
}

#[napi]
impl Rebase {
  #[napi(catch_unwind)]
  /// Gets the count of rebase operations that are to be applied.
  ///
  /// @category Rebase/Methods
  /// @signature
  /// ```ts
  /// class Rebase {
  ///   len(): number;
  /// }
  /// ```
  ///
  /// @returns The count of rebase operations.
  pub fn len(&self) -> crate::Result<f64> {
    Ok(self.inner.get()?.len() as f64)
  }

  #[napi(catch_unwind)]
  /// Gets the original `HEAD` ref name for merge rebases.
  ///
  /// @category Rebase/Methods
  /// @signature
  /// ```ts
  /// class Rebase {
  ///   originHeadName(): string | null;
  /// }
  /// ```
  ///
  /// @returns The original `HEAD` ref name for merge rebases.
  pub fn origin_head_name(&self) -> crate::Result<Option<String>> {
    Ok(self.inner.get()?.orig_head_name().map(|x| x.to_string()))
  }

  #[napi(catch_unwind)]
  /// Gets the original `HEAD` id for merge rebases.
  ///
  /// @category Rebase/Methods
  /// @signature
  /// ```ts
  /// class Rebase {
  ///   originHeadId(): string | null;
  /// }
  /// ```
  ///
  /// @returns The original `HEAD` id for merge rebases.
  pub fn origin_head_id(&self) -> crate::Result<Option<String>> {
    Ok(self.inner.get()?.orig_head_id().map(|x| x.to_string()))
  }

  #[napi(catch_unwind)]
  /// Gets the index produced by the last operation, which is the result of
  /// `next()` and which will be committed by the next invocation of
  /// `commit()`. This is useful for resolving conflicts in an in-memory
  /// rebase before committing them.
  ///
  /// This is only applicable for in-memory rebases; for rebases within a
  /// working directory, the changes were applied to the repository's index.
  ///
  /// @category Rebase/Methods
  /// @signature
  /// ```ts
  /// class Rebase {
  ///   inMemoryIndex(): Index;
  /// }
  /// ```
  ///
  /// @returns The index produced by the last operation.
  pub fn in_memory_index(&self) -> crate::Result<Index> {
    let index = self.inner.get_mut()?.inmemory_index().map(|inner| Index {
      inner: Shared::standalone_with(self.inmemory_index.clone(), inner),
    })?;
    Ok(index)
  }

  #[napi(catch_unwind)]
  /// Commits the current patch.  You must have resolved any conflicts that
  /// were introduced during the patch application from the rebase next
  /// invocation.
  ///
  /// @category Rebase/Methods
  /// @signature
  /// ```ts
  /// class Rebase {
  ///   commit(options: RebaseCommitOptions): string;
  /// }
  /// ```
  ///
  /// @param {RebaseCommitOptions} options - Options for committing the patch.
  /// @returns The commit ID of the commit that was created.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('.');
  /// const rebase = repo.rebase(...);
  /// const sig = { name: 'Seokju Na', email: 'seokju.me@toss.im' };
  /// for (const op of rebase) {
  ///   rebase.commit({ committer: sig });
  /// }
  /// ```
  pub fn commit(&self, options: RebaseCommitOptions) -> crate::Result<String> {
    let author = to_git_signature(options.author)?;
    let committer = git2::Signature::try_from(options.committer)?;
    let oid = self
      .step()?
      .rebase
      .commit(author.as_ref(), &committer, options.message.as_deref())?;
    Ok(oid.to_string())
  }

  #[napi(catch_unwind)]
  /// Aborts a rebase that is currently in progress, resetting the repository
  /// and working directory to their state before rebase began.
  ///
  /// @category Rebase/Methods
  /// @signature
  /// ```ts
  /// class Rebase {
  ///   abort(): void;
  /// }
  /// ```
  pub fn abort(&self) -> crate::Result<()> {
    self.step()?.rebase.abort()?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Finishes a rebase that is currently in progress once all patches have
  /// been applied.
  ///
  /// @category Rebase/Methods
  /// @signature
  /// ```ts
  /// class Rebase {
  ///   finish(signature?: SignaturePayload | undefined | null): void;
  /// }
  /// ```
  ///
  /// @params {SignaturePayload | undefined | null} [signature] - The identity that is finishing the rebase
  pub fn finish(&self, signature: Option<SignaturePayload>) -> crate::Result<()> {
    let signature = to_git_signature(signature)?;
    self.step()?.rebase.finish(signature.as_ref())?;
    Ok(())
  }

  #[napi(js_name = "next", catch_unwind)]
  pub fn get_next(&self) -> crate::Result<Option<RebaseOperation>> {
    match self.step()?.rebase.next() {
      Some(x) => {
        let op = RebaseOperation::from(x?);
        Ok(Some(op))
      }
      None => Ok(None),
    }
  }

  #[napi(catch_unwind)]
  /// Returns an iterator that performs the remaining rebase operations.
  ///
  /// Each step applies the next operation, exactly like `next()`: the
  /// iterator and `next()` share the same position. A `Rebase` is itself
  /// iterable, so `for (const op of rebase)` is equivalent to
  /// `for (const op of rebase.iter())`.
  ///
  /// @category Rebase/Methods
  /// @signature
  /// ```ts
  /// class Rebase {
  ///   iter(): RebaseIter;
  /// }
  /// ```
  ///
  /// @returns Iterator over rebase operations. It throws if an operation fails.
  pub fn iter(&self) -> crate::Result<RebaseIter> {
    self.inner.get()?;
    Ok(RebaseIter {
      rebase: Rebase {
        inner: self.inner.clone(),
        _options: self._options.clone(),
        inmemory_index: self.inmemory_index.clone(),
      },
    })
  }
}

#[napi(iterator)]
pub struct RebaseIter {
  rebase: Rebase,
}

#[napi]
impl<'env> ScopedGenerator<'env> for RebaseIter {
  type Yield = RebaseOperation;
  type Next = ();
  type Return = ();

  fn next(&mut self, env: &'env Env, _value: Option<Self::Next>) -> Option<Self::Yield> {
    next_or_throw(env, || self.rebase.get_next())
  }
}

#[napi(object)]
/// A rebase operation
///
/// Describes a single instruction/operation to be performed during the
/// rebase.
pub struct RebaseOperation {
  #[napi(js_name = "type")]
  /// The type of rebase operation
  pub kind: Option<RebaseOperationType>,
  /// The commit ID being cherry-picked. This will be populated for all
  /// operations except those of type `GIT_REBASE_OPERATION_EXEC`.
  pub id: String,
  ///The executable the user has requested be run.  This will only
  /// be populated for operations of type `Exec`.
  pub exec: Option<String>,
}

impl From<git2::RebaseOperation<'_>> for RebaseOperation {
  fn from(value: git2::RebaseOperation<'_>) -> Self {
    let kind = value.kind().map(RebaseOperationType::from);
    let id = value.id().to_string();
    let exec = if let Some(git2::RebaseOperationType::Exec) = value.kind() {
      value.exec().map(|x| x.to_string())
    } else {
      None
    };
    Self { kind, id, exec }
  }
}

#[napi(string_enum)]
/// A rebase operation.
/// Describes a single instruction/operation to be performed during the
/// rebase.
///
/// - `Pick` : The given commit is to be cherry-picked. The client should commit the
/// changes and continue if there are no conflicts.
/// - `Reword` : The given commit is to be cherry-picked, but the client should prompt
/// the user to provide an updated commit message.
/// - `Edit` : The given commit is to be cherry-picked, but the client should stop to
/// allow the user to edit the changes before committing them.
/// - `Squash` : The given commit is to be squashed into the previous commit. The commit
/// message will be merged with the previous message.
/// - `Fixup` : The given commit is to be squashed into the previous commit. The commit
/// message from this commit will be discarded.
/// - `Exec` : No commit will be cherry-picked. The client should run the given command
/// and (if successful) continue.
pub enum RebaseOperationType {
  Pick,
  Reword,
  Edit,
  Squash,
  Fixup,
  Exec,
}

impl From<RebaseOperationType> for git2::RebaseOperationType {
  fn from(value: RebaseOperationType) -> Self {
    match value {
      RebaseOperationType::Pick => git2::RebaseOperationType::Pick,
      RebaseOperationType::Reword => git2::RebaseOperationType::Reword,
      RebaseOperationType::Edit => git2::RebaseOperationType::Edit,
      RebaseOperationType::Squash => git2::RebaseOperationType::Squash,
      RebaseOperationType::Fixup => git2::RebaseOperationType::Fixup,
      RebaseOperationType::Exec => git2::RebaseOperationType::Exec,
    }
  }
}

impl From<git2::RebaseOperationType> for RebaseOperationType {
  fn from(value: git2::RebaseOperationType) -> Self {
    match value {
      git2::RebaseOperationType::Pick => RebaseOperationType::Pick,
      git2::RebaseOperationType::Reword => RebaseOperationType::Reword,
      git2::RebaseOperationType::Edit => RebaseOperationType::Edit,
      git2::RebaseOperationType::Squash => RebaseOperationType::Squash,
      git2::RebaseOperationType::Fixup => RebaseOperationType::Fixup,
      git2::RebaseOperationType::Exec => RebaseOperationType::Exec,
    }
  }
}

#[napi(object)]
pub struct RebaseOptions {
  /// This will instruct other clients working on this
  /// rebase that you want a quiet rebase experience, which they may choose to
  /// provide in an application-specific manner. This has no effect upon
  /// libgit2 directly, but is provided for interoperability between Git
  /// tools.
  pub quiet: Option<bool>,
  /// This will begin an in-memory rebase,
  /// which will allow callers to step through the rebase operations and
  /// commit the rebased changes, but will not rewind HEAD or update the
  /// repository to be in a rebasing state.  This will not interfere with
  /// the working directory (if there is one). It has no effect in `openRebase()`,
  /// because it only applies when a rebase is started.
  pub in_memory: Option<bool>,
  #[napi(skip_typescript)]
  pub inmemory: Option<RenamedInmemory>,
  /// Used by `finish()`, this is the name of the notes reference
  /// used to rewrite notes for rebased commits when finishing the rebase;
  /// if NULL, the contents of the configuration option `notes.rewriteRef`
  /// is examined, unless the configuration option `notes.rewrite.rebase`
  /// is set to false.
  /// If `notes.rewriteRef` is also NULL, notes will not be rewritten.
  pub rewrite_notes_ref: Option<String>,
  /// Options to control how trees are merged during `next()`.
  pub merge_options: Option<MergeOptions>,
  /// Options to control how files are written during `Repository::rebase`,
  /// `next()` and `abort()`. Note that a minimum strategy of
  /// `GIT_CHECKOUT_SAFE` is defaulted in `init` and `next`, and a minimum
  /// strategy of `GIT_CHECKOUT_FORCE` is defaulted in `abort` to match git
  /// semantics.
  pub checkout_options: Option<CheckoutOptions>,
}

impl RebaseOptions {
  fn is_in_memory(&self) -> bool {
    self.in_memory.unwrap_or(false)
  }
}

impl TryFrom<RebaseOptions> for git2::RebaseOptions<'_> {
  type Error = crate::Error;

  fn try_from(value: RebaseOptions) -> crate::Result<Self> {
    let mut builder = git2::RebaseOptions::new();
    if let Some(quiet) = value.quiet {
      builder.quiet(quiet);
    }
    builder.inmemory(value.is_in_memory());
    if let Some(rewrite_notes_ref) = value.rewrite_notes_ref {
      builder.rewrite_notes_ref(&reject_nul("rewriteNotesRef", rewrite_notes_ref)?);
    }
    if let Some(merge_options) = value.merge_options {
      builder.merge_options(git2::MergeOptions::from(merge_options));
    }
    if let Some(checkout_options) = value.checkout_options {
      builder.checkout_options(git2::build::CheckoutBuilder::try_from(checkout_options)?);
    }
    Ok(builder)
  }
}

fn ensure_rebase_allowed(repo: &git2::Repository, options: Option<&RebaseOptions>) -> crate::Result<()> {
  if options.is_some_and(RebaseOptions::is_in_memory) {
    return Ok(());
  }
  ensure_not_sparse(repo, "rebase")
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Initializes a rebase operation to rebase the changes in `branch`
  /// relative to `upstream` onto another branch. To begin the rebase process,
  /// call iterator.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   rebase(
  ///     branch?: AnnotatedCommit | undefined | null,
  ///     upstream?: AnnotatedCommit | undefined | null,
  ///     onto?: AnnotatedCommit | undefined | null,
  ///     options?: RebaseOptions | undefined | null,
  ///   ): Rebase;
  /// }
  /// ```
  ///
  /// @param {AnnotatedCommit | undefined | null} [branch] - Annotated commit representing the
  /// branch to rebase. Typically, the branch's head commit. If omitted, the currently checked-out
  /// branch is used.
  /// @param {AnnotatedCommit | undefined | null} [upstream] - Annotated commit that defines the
  /// "original base" of the commits to be rebased. If omitted, the repository will typically try
  /// to use the branch's configured upstream.
  /// @param {AnnotatedCommit | undefined | null} [onto] - Specified the "new base" onto which the
  /// selected commits will be reapplied.
  /// @param {RebaseOptions | undefined | null} [options] - Fine-grained control of the rebase
  /// behavior, such as checkout options, merge options, and in-memory rebase.
  /// @returns The initialized rebase handle to iterate and apply steps.
  /// @throws Throws if sparse checkout is enabled and `options.inMemory` is not `true`, because
  /// rebasing in the working directory does not respect it. Call `sparseCheckoutDisable()` first.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('.');
  /// const branchRef = repo.getReference('refs/heads/other');
  /// const upstreamRef = repo.getReference('refs/heads/main');
  /// const branch = repo.getAnnotatedCommitFromReference(branchRef);
  /// const upstream = repo.getAnnotatedCommitFromReference(upstreamRef);
  ///
  /// const sig = { name: 'Seokju Na', email: 'seokju.me@toss.im' };
  ///
  /// const rebase = repo.rebase(branch, upstream);
  /// for (const op of rebase) {
  ///   rebase.commit({ committer: sig });
  /// }
  /// rebase.finish(sig);
  /// ```
  pub fn rebase(
    &self,
    branch: Option<&AnnotatedCommit>,
    upstream: Option<&AnnotatedCommit>,
    onto: Option<&AnnotatedCommit>,
    options: Option<RebaseOptions>,
  ) -> crate::Result<Rebase> {
    ensure_rebase_allowed(&*self.inner.get()?, options.as_ref())?;
    let mut options = options.map(git2::RebaseOptions::try_from).transpose()?;
    let branch = branch.map(|x| x.inner.get()).transpose()?;
    let upstream = upstream.map(|x| x.inner.get()).transpose()?;
    let onto = onto.map(|x| x.inner.get()).transpose()?;
    let _index = self.inner.change_index()?;
    let inner = self.inner.derive(|repo| {
      repo.rebase(
        branch.as_deref(),
        upstream.as_deref(),
        onto.as_deref(),
        options.as_mut(),
      )
    })?;
    Ok(Rebase::new(inner, options))
  }

  #[napi(catch_unwind)]
  /// Opens an existing rebase that was previously started by either an
  /// invocation of `rebase()` or by another client.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   openRebase(options?: RebaseOptions | undefined | null): Rebase;
  /// }
  /// ```
  ///
  /// @param {RebaseOptions | undefined | null} [options] - Fine-grained control of the rebase
  /// behavior, such as checkout and merge options.
  /// @returns The initialized rebase handle to iterate and apply steps.
  /// @throws Throws if the existing rebase was not found.
  /// @throws Throws if sparse checkout is enabled, because continuing or aborting a rebase does not respect it.
  /// Call `sparseCheckoutDisable()` first.
  pub fn open_rebase(&self, options: Option<RebaseOptions>) -> crate::Result<Rebase> {
    // libgit2 opens the rebase on disk even if `inMemory` is set.
    ensure_not_sparse(&*self.inner.get()?, "openRebase")?;
    let mut options = options.map(git2::RebaseOptions::try_from).transpose()?;
    let inner = self.inner.derive(|repo| repo.open_rebase(options.as_mut()))?;
    Ok(Rebase::new(inner, options))
  }
}
