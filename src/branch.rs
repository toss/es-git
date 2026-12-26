use crate::commit::Commit;
use crate::handle::{find, Shared};
use crate::iterable::{next_or_throw, Fallible};
use crate::repository::Repository;
use crate::util::has_nul;
use napi::bindgen_prelude::*;
use napi::iterator::ScopedGenerator;
use napi_derive::napi;

#[napi(catch_unwind)]
/// Ensure the branch name is well-formed.
///
/// @category Branch
/// @signature
/// ```ts
/// function isValidBranchName(name: string): boolean;
/// ```
///
/// @param {string} name - Branch name to check is valid.
/// @returns Returns `true` if the given branch name is well-formed.
pub fn is_valid_branch_name(name: String) -> crate::Result<bool> {
  if has_nul(&name) {
    return Ok(false);
  }
  Ok(git2::Branch::name_is_valid(&name)?)
}

#[napi]
/// A structure to represent a git [branch][1]
///
/// A branch is currently just a wrapper to an underlying `Reference`. The
/// reference can be accessed through the `get` and `into_reference` methods.
///
/// [1]: http://git-scm.com/book/en/Git-Branching-What-a-Branch-Is
pub struct Branch {
  pub(crate) inner: Shared<git2::Branch<'static>>,
}

#[napi(iterator)]
/// An iterator over the branches inside of a repository.
pub struct Branches {
  pub(crate) inner: Fallible<git2::Branches<'static>>,
}

#[napi(object)]
pub struct BranchesItem {
  #[napi(js_name = "type")]
  pub kind: BranchType,
  pub name: String,
}

#[napi]
impl<'env> ScopedGenerator<'env> for Branches {
  type Yield = BranchesItem;
  type Next = ();
  type Return = ();

  fn next(&mut self, env: &'env Env, _value: Option<Self::Next>) -> Option<Self::Yield> {
    next_or_throw(env, || {
      self.inner.next(|x| {
        let item = x.next()?.map(|(branch, branch_type)| {
          Ok(BranchesItem {
            kind: branch_type.into(),
            name: std::str::from_utf8(branch.name_bytes()?)?.to_string(),
          })
        });
        Some(item)
      })
    })
  }
}

#[napi(string_enum)]
/// - `Local` : A local branch not on a remote.
/// - `Remote` : A branch for a remote.
pub enum BranchType {
  Local,
  Remote,
}

impl From<BranchType> for git2::BranchType {
  fn from(value: BranchType) -> Self {
    match value {
      BranchType::Local => git2::BranchType::Local,
      BranchType::Remote => git2::BranchType::Remote,
    }
  }
}

impl From<git2::BranchType> for BranchType {
  fn from(value: git2::BranchType) -> Self {
    match value {
      git2::BranchType::Local => BranchType::Local,
      git2::BranchType::Remote => BranchType::Remote,
    }
  }
}

#[napi(object)]
pub struct BranchRenameOptions {
  /// If the force flag is not enabled, and there's already a branch with
  /// the given name, the renaming will fail.
  pub force: Option<bool>,
}

#[napi]
impl Branch {
  #[napi(catch_unwind)]
  /// Get the OID pointed to by a reference which is this branch.
  ///
  /// @category Branch/Methods
  /// @signature
  /// ```ts
  /// class Branch {
  ///   referenceTarget(): string | null;
  /// }
  /// ```
  ///
  /// @returns The OID pointed to by a reference which is this branch.
  pub fn reference_target(&self) -> crate::Result<Option<String>> {
    Ok(self.inner.get()?.get().target().map(|x| x.to_string()))
  }

  #[napi(catch_unwind)]
  /// Delete an existing branch reference.
  ///
  /// @category Branch/Methods
  /// @signature
  /// ```ts
  /// class Branch {
  ///   delete(): void;
  /// }
  /// ```
  pub fn delete(&self) -> crate::Result<()> {
    self.inner.get_mut()?.delete()?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Determine if the current local branch is pointed at by `HEAD`.
  ///
  /// @category Branch/Methods
  /// @signature
  /// ```ts
  /// class Branch {
  ///   isHead(): boolean;
  /// }
  /// ```
  ///
  /// @returns Returns `true` if the current local branch is pointed at by `HEAD`.
  pub fn is_head(&self) -> crate::Result<bool> {
    Ok(self.inner.get()?.is_head())
  }

  #[napi(catch_unwind)]
  /// Move/rename an existing local branch reference.
  ///
  /// @category Branch/Methods
  /// @signature
  /// ```ts
  /// class Branch {
  ///   rename(newBranchName: string, options?: BranchRenameOptions | null | undefined): Branch;
  /// }
  /// ```
  ///
  /// @param {string} newBranchName - Branch name to move/rename.
  /// @param {BranchRenameOptions} [options] - Options for move/rename branch.
  /// @returns Move/renamed branch.
  pub fn rename(&self, new_branch_name: String, options: Option<BranchRenameOptions>) -> crate::Result<Branch> {
    let renamed = self
      .inner
      .get_mut()?
      .rename(&new_branch_name, options.and_then(|x| x.force).unwrap_or_default())?;
    Ok(Branch {
      inner: self.inner.sibling(renamed),
    })
  }

  #[napi(catch_unwind)]
  /// Return the name of the given local or remote branch.
  ///
  /// @category Branch/Methods
  /// @signature
  /// ```ts
  /// class Branch {
  ///   name(): string;
  /// }
  /// ```
  ///
  /// @returns The name of the given local or remote branch.
  /// @throws If the name is not valid utf-8.
  pub fn name(&self) -> crate::Result<String> {
    let name = std::str::from_utf8(self.inner.get()?.name_bytes()?)?.to_string();
    Ok(name)
  }

  #[napi(catch_unwind)]
  /// Return the reference supporting the remote tracking branch, given a
  /// local branch reference.
  ///
  /// @category Branch/Methods
  /// @signature
  /// ```ts
  /// class Branch {
  ///   findUpstream(): Branch | null;
  /// }
  /// ```
  ///
  /// @returns The reference supporting the remote tracking branch. Returns `null` if there is none:
  /// no upstream is configured, the upstream does not exist in this repository, the remote is
  /// configured as a URL, or this branch is itself a remote tracking branch.
  /// @throws Throws the same error as `getUpstream` for any other failure, such as an invalid upstream name.
  pub fn find_upstream(&self) -> crate::Result<Option<Branch>> {
    if !self.inner.get()?.get().is_branch() {
      return Ok(None);
    }
    match self.get_upstream() {
      // `branch.<name>.remote` is a URL or a path, which has no remote tracking branches.
      Err(crate::Error::Git2(e))
        if e.code() == git2::ErrorCode::InvalidSpec && e.class() == git2::ErrorClass::Config =>
      {
        Ok(None)
      }
      result => find(result),
    }
  }

  #[napi(catch_unwind)]
  /// Return the reference supporting the remote tracking branch, given a
  /// local branch reference.
  ///
  /// @category Branch/Methods
  /// @signature
  /// ```ts
  /// class Branch {
  ///   getUpstream(): Branch;
  /// }
  /// ```
  ///
  /// @returns The reference supporting the remote tacking branch.
  /// @throws Throws error if upstream does not exist.
  pub fn get_upstream(&self) -> crate::Result<Branch> {
    Ok(Branch {
      inner: self.inner.sibling(self.inner.get()?.upstream()?),
    })
  }

  #[napi(catch_unwind)]
  /// Set the upstream configuration for a given local branch.
  ///
  /// @category Branch/Methods
  /// @signature
  /// ```ts
  /// class Branch {
  ///   setUpstream(upstreamName: string): void;
  /// }
  /// ```
  ///
  /// @param {string} upstreamName - Branch name to set as upstream.
  pub fn set_upstream(&self, upstream_name: String) -> crate::Result<()> {
    self.inner.get_mut()?.set_upstream(Some(&upstream_name))?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Unset the upstream configuration for a given local branch.
  ///
  /// @category Branch/Methods
  /// @signature
  /// ```ts
  /// class Branch {
  ///   unsetUpstream(): void;
  /// }
  /// ```
  pub fn unset_upstream(&self) -> crate::Result<()> {
    self.inner.get_mut()?.set_upstream(None)?;
    Ok(())
  }
}

#[napi(object)]
pub struct CreateBranchOptions {
  /// If `force` is true and a reference already exists with the given name,
  /// it'll be replaced.
  pub force: Option<bool>,
}

#[napi(object)]
pub struct BranchesFilter {
  #[napi(js_name = "type")]
  /// Branch type to filter.
  pub kind: Option<BranchType>,
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Create a new branch pointing at a target commit
  ///
  /// A new direct reference will be created pointing to this target commit.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   createBranch(
  ///     branchName: string,
  ///     target: Commit,
  ///     options?: CreateBranchOptions | null | undefined,
  ///   ): Branch;
  /// }
  /// ```
  ///
  /// @param {string} branchName - Name for the new branch.
  /// @param {Commit} target - Target commit which will be pointed by this branch.
  /// @param {CreateBranchOptions} [options] - Options for create branch.
  /// @returns {Branch} Newly created branch.
  pub fn create_branch(
    &self,
    branch_name: String,
    target: &Commit,
    options: Option<CreateBranchOptions>,
  ) -> crate::Result<Branch> {
    let force = options.and_then(|x| x.force).unwrap_or_default();
    let target = target.inner.get()?;
    let inner = self.inner.derive(|repo| repo.branch(&branch_name, &target, force))?;
    Ok(Branch { inner })
  }

  #[napi(catch_unwind)]
  /// Lookup a branch by its name in a repository.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   findBranch(name: string, branchType: BranchType): Branch | null;
  /// }
  /// ```
  ///
  /// @param {string} name - A branch name.
  /// @param {BranchType} branchType - Branch type to lookup.
  /// @returns A found branch. Returns `null` if the branch does not exist.
  /// @throws Throws the same error as `getBranch` for any other failure, such as an invalid name.
  pub fn find_branch(&self, name: String, branch_type: BranchType) -> crate::Result<Option<Branch>> {
    find(self.get_branch(name, branch_type))
  }

  #[napi(catch_unwind)]
  /// Lookup a branch by its name in a repository.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   getBranch(name: string, branchType: BranchType): Branch;
  /// }
  /// ```
  ///
  /// @param {string} name - A branch name.
  /// @param {BranchType} branchType - Branch type to lookup.
  /// @returns A found branch.
  /// @throws Throws error if branch does not exist.
  pub fn get_branch(&self, name: String, branch_type: BranchType) -> crate::Result<Branch> {
    let inner = self.inner.derive(|repo| repo.find_branch(&name, branch_type.into()))?;
    Ok(Branch { inner })
  }

  #[napi(catch_unwind)]
  /// Create an iterator which loops over the requested branches.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   branches(filter?: BranchesFilter | null | undefined): Branches;
  /// }
  /// ```
  ///
  /// @param {BranchesFilter} [filter] - Filter for the branches iterator.
  /// @returns An iterator which loops over the requested branches.
  /// @throws The iterator throws an `InvalidUtf8` error at a branch whose name is not valid UTF-8. To go on with the
  /// branches after it, loop over the same iterator again.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('/path/to/repo');
  ///
  /// for (const branch of repo.branches()) {
  ///   console.log(branch.type); // "Local"
  ///   console.log(branch.name); // "main"
  /// }
  /// ```
  pub fn branches(&self, filter: Option<BranchesFilter>) -> crate::Result<Branches> {
    let inner = self
      .inner
      .derive(|repo| repo.branches(filter.and_then(|x| x.kind.map(|x| x.into()))))?;
    Ok(Branches {
      inner: Fallible::new(inner),
    })
  }
}
