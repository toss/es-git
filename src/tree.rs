use crate::handle::{find, Positions, Shared};
use crate::iterable::next_or_throw;
use crate::object::{GitObject, ObjectType};
use crate::repository::Repository;
use crate::sync_callback::SyncCallback;
use crate::util::{has_nul, starts_with_name};
use napi::bindgen_prelude::*;
use napi::iterator::ScopedGenerator;
use napi_derive::napi;
use std::path::Path;

#[napi(string_enum)]
/// - `PreOrder` : Runs the traversal in pre-order.
/// - `PostOrder` : Runs the traversal in post-order.
pub enum TreeWalkMode {
  PreOrder,
  PostOrder,
}

impl From<TreeWalkMode> for git2::TreeWalkMode {
  fn from(value: TreeWalkMode) -> Self {
    match value {
      TreeWalkMode::PreOrder => git2::TreeWalkMode::PreOrder,
      TreeWalkMode::PostOrder => git2::TreeWalkMode::PostOrder,
    }
  }
}

#[napi]
/// A class to represent a git [tree][1].
///
/// [1]: https://git-scm.com/book/en/Git-Internals-Git-Objects
pub struct Tree {
  pub(crate) inner: Shared<git2::Tree<'static>>,
}

#[napi]
impl Tree {
  #[napi(catch_unwind)]
  /// Get the id (SHA1) of a repository object.
  ///
  /// @category Tree/Methods
  /// @signature
  /// ```ts
  /// class Tree {
  ///   id(): string;
  /// }
  /// ```
  ///
  /// @returns ID(SHA1) of a repository object.
  pub fn id(&self) -> crate::Result<String> {
    Ok(self.inner.get()?.id().to_string())
  }

  #[napi(catch_unwind)]
  /// Get the number of entries listed in this tree.
  ///
  /// @category Tree/Methods
  /// @signature
  /// ```ts
  /// class Tree {
  ///   len(): number;
  /// }
  /// ```
  ///
  /// @returns The number of entries listed in this tree.
  pub fn len(&self) -> crate::Result<f64> {
    Ok(self.inner.get()?.len() as f64)
  }

  #[napi(catch_unwind)]
  /// @category Tree/Methods
  /// @signature
  /// ```ts
  /// class Tree {
  ///   isEmpty(): boolean;
  /// }
  /// ```
  ///
  /// @returns Return `true` if there is no entry.
  pub fn is_empty(&self) -> crate::Result<bool> {
    Ok(self.inner.get()?.is_empty())
  }

  #[napi(catch_unwind)]
  /// Returns an iterator over the entries in this tree.
  ///
  /// @category Tree/Methods
  /// @signature
  /// ```ts
  /// class Tree {
  ///   iter(): TreeIter;
  /// }
  /// ```
  ///
  /// @returns An iterator over the entries in this tree.
  pub fn iter(&self) -> crate::Result<TreeIter> {
    let entries = Positions::new(&self.inner, git2::Tree::len)?;
    Ok(TreeIter { entries })
  }

  #[napi(
    ts_args_type = "mode: TreeWalkMode, callback: (entry: TreeEntry) => number | 'skip' | 'stop' | null | void",
    catch_unwind
  )]
  /// Traverse the entries in a tree and its subtrees in post or pre-order.
  ///
  /// @category Tree/Methods
  /// @signature
  /// ```ts
  /// class Tree {
  ///   walk(mode: TreeWalkMode, callback: (entry: TreeEntry) => number | 'skip' | 'stop' | null | void): void;
  /// }
  /// ```
  ///
  /// @param {TreeWalkMode} mode - A indicator of whether a tree walk should be performed
  /// in pre-order or post-order.
  ///
  /// @param {(entry: TreeEntry) => number | 'skip' | 'stop' | null | void} callback - The callback function will be run on
  /// each node of the tree that's walked. Return nothing, `null` or `0` to continue, `'skip'` or a positive
  /// number to not descend into the entry, and `'stop'` to end the walk. A negative number ends the
  /// walk by throwing an error. Skipping has no effect in post-order, where the entries below a tree
  /// are visited before the tree itself. Any other value throws a `TypeError`.
  pub fn walk(
    &self,
    env: Env,
    mode: TreeWalkMode,
    callback: Function<'static, TreeEntry, Unknown>,
  ) -> crate::Result<()> {
    let mut callback = SyncCallback::new(env, &callback);
    let result = self
      .inner
      .get()?
      .walk(mode.into(), |_: &str, git2_entry: &git2::TreeEntry<'_>| {
        callback.call_for_number(TreeEntry {
          inner: git2_entry.to_owned(),
        })
      });
    callback.check(result)
  }

  #[napi(catch_unwind)]
  /// Lookup a tree entry by SHA value.
  ///
  /// @category Tree/Methods
  /// @signature
  /// ```ts
  /// class Tree {
  ///   getId(id: string): TreeEntry | null;
  /// }
  /// ```
  ///
  /// @param {string} id - SHA value.
  ///
  /// @returns Tree entry with the given ID(SHA1).
  pub fn get_id(&self, id: String) -> crate::Result<Option<TreeEntry>> {
    let tree = self.inner.get()?;
    Ok(
      tree
        .get_id(git2::Oid::from_str(&id)?)
        .map(|x| TreeEntry { inner: x.to_owned() }),
    )
  }

  #[napi(catch_unwind)]
  /// Lookup a tree entry by its position in the tree.
  ///
  /// @category Tree/Methods
  /// @signature
  /// ```ts
  /// class Tree {
  ///   get(index: number): TreeEntry | null;
  /// }
  /// ```
  ///
  /// @param {number} index - Index of tree entry.
  ///
  /// @returns Tree entry.
  pub fn get(&self, index: u32) -> crate::Result<Option<TreeEntry>> {
    let tree = self.inner.get()?;
    Ok(tree.get(index as usize).map(|x| TreeEntry { inner: x.to_owned() }))
  }

  #[napi(catch_unwind)]
  /// Lookup a tree entry by its filename.
  ///
  /// @category Tree/Methods
  /// @signature
  /// ```ts
  /// class Tree {
  ///   getName(filename: string): TreeEntry | null;
  /// }
  /// ```
  ///
  /// @param {string} filename - Filename of tree entry.
  ///
  /// @returns Tree entry.
  pub fn get_name(&self, filename: String) -> crate::Result<Option<TreeEntry>> {
    let tree = self.inner.get()?;
    if has_nul(&filename) {
      return Ok(None);
    }
    Ok(tree.get_name(&filename).map(|x| TreeEntry { inner: x.to_owned() }))
  }

  #[napi(catch_unwind)]
  /// Retrieve a tree entry contained in a tree or in any of its subtrees,
  /// given its relative path.
  ///
  /// @category Tree/Methods
  /// @signature
  /// ```ts
  /// class Tree {
  ///   getPath(path: string): TreeEntry | null;
  /// }
  /// ```
  ///
  /// @param {string} path - Relative path to tree entry.
  ///
  /// @returns Tree entry, or `null` if the path does not exist in the tree.
  /// @throws Throws if a subtree on the way to the entry cannot be read.
  pub fn get_path(&self, path: String) -> crate::Result<Option<TreeEntry>> {
    let tree = self.inner.get()?;
    if !starts_with_name(Path::new(&path)) || has_nul(&path) {
      return Ok(None);
    }
    let entry = find(tree.get_path(Path::new(&path)))?;
    Ok(entry.map(|inner| TreeEntry { inner }))
  }

  #[napi(catch_unwind)]
  /// Casts this Tree to be usable as an `GitObject`.
  ///
  /// @category Tree/Methods
  /// @signature
  /// ```ts
  /// class Tree {
  ///   asObject(): GitObject;
  /// }
  /// ```
  ///
  /// @returns Git object.
  pub fn as_object(&self) -> crate::Result<GitObject> {
    Ok(GitObject {
      inner: self.inner.sibling(self.inner.get()?.as_object().clone()),
    })
  }
}

#[napi(iterator)]
/// An iterator over the entries in a tree.
pub struct TreeIter {
  entries: Positions<git2::Tree<'static>>,
}

#[napi]
impl<'env> ScopedGenerator<'env> for TreeIter {
  type Yield = TreeEntry;
  type Return = ();
  type Next = ();

  fn next(&mut self, env: &'env Env, _value: Option<Self::Next>) -> Option<Self::Yield> {
    next_or_throw(env, || {
      self
        .entries
        .next(|tree, x| tree.get(x).map(|e| TreeEntry { inner: e.to_owned() }))
    })
  }
}

#[napi]
/// A class representing an entry inside of a tree. An entry is borrowed
/// from a tree.
pub struct TreeEntry {
  pub(crate) inner: git2::TreeEntry<'static>,
}

#[napi]
impl TreeEntry {
  #[napi(catch_unwind)]
  /// Get the id of the object pointed by the entry.
  ///
  /// @category Tree/TreeEntry
  /// @signature
  /// ```ts
  /// class TreeEntry {
  ///   id(): string;
  /// }
  /// ```
  ///
  /// @returns ID of the object pointed by the entry.
  pub fn id(&self) -> String {
    self.inner.id().to_string()
  }

  #[napi(catch_unwind)]
  /// Get the filename of a tree entry.
  ///
  /// @category Tree/TreeEntry
  /// @signature
  /// ```ts
  /// class TreeEntry {
  ///   name(): string;
  /// }
  /// ```
  ///
  /// @returns The filename of a tree entry.
  /// @throws Throws error if the name is not valid utf-8.
  pub fn name(&self) -> crate::Result<String> {
    let name = std::str::from_utf8(self.inner.name_bytes())?;
    Ok(name.to_string())
  }

  #[napi(js_name = "type", catch_unwind)]
  /// Get the type of the object pointed by the entry.
  ///
  /// @category Tree/TreeEntry
  /// @signature
  /// ```ts
  /// class TreeEntry {
  ///   type(): ObjectType | null;
  /// }
  /// ```
  ///
  /// @returns The type of the object pointed by the entry.
  pub fn kind(&self) -> Option<ObjectType> {
    self.inner.kind().map(|x| x.into())
  }

  #[napi(catch_unwind)]
  /// Get the UNIX file attributes of a tree entry.
  ///
  /// @category Tree/TreeEntry
  /// @signature
  /// ```ts
  /// class TreeEntry {
  ///   filemode(): number;
  /// }
  /// ```
  ///
  /// @returns UNIX file attributes of a tree entry.
  pub fn filemode(&self) -> i32 {
    self.inner.filemode()
  }

  #[napi(catch_unwind)]
  /// Convert a tree entry to the object it points to.
  ///
  /// @category Tree/TreeEntry
  /// @signature
  /// ```ts
  /// class TreeEntry {
  ///   toObject(repo: Repository): GitObject;
  /// }
  /// ```
  ///
  /// @param {Repository} repo - Repository which this tree entry belongs to.
  /// @returns Git object that pointed by the entry.
  pub fn to_object(&self, repo: &Repository) -> crate::Result<GitObject> {
    let object = repo.inner.derive(|repo| self.inner.to_object(repo))?;
    Ok(GitObject { inner: object })
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Lookup a reference to one of the objects in a repository.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   getTree(oid: string): Tree;
  /// }
  /// ```
  ///
  /// @param {string} oid - ID(SHA1) to lookup.
  /// @returns Git tree.
  /// @throws Throws error if tree does not exist.
  pub fn get_tree(&self, oid: String) -> crate::Result<Tree> {
    let inner = self.inner.derive(|repo| {
      repo
        .find_object_by_prefix(&oid, Some(git2::ObjectType::Tree))
        .and_then(|x| x.peel_to_tree())
    })?;
    Ok(Tree { inner })
  }

  #[napi(catch_unwind)]
  /// Lookup a reference to one of the objects in a repository.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   findTree(oid: string): Tree | null;
  /// }
  /// ```
  ///
  /// @param {string} oid - ID(SHA1) to lookup.
  /// @returns If it does not exist, returns `null`.
  /// @throws Throws the same error as `getTree` for any other failure, such as an invalid ID or a corrupt object.
  pub fn find_tree(&self, oid: String) -> crate::Result<Option<Tree>> {
    find(self.get_tree(oid))
  }
}
