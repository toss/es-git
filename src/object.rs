use crate::blob::Blob;
use crate::commit::Commit;
use crate::handle::{find, Shared};
use crate::repository::Repository;
use napi_derive::napi;

#[napi(string_enum)]
/// - `Any` : Any kind of git object
/// - `Commit` : An object which corresponds to a git commit
/// - `Tree` : An object which corresponds to a git tree
/// - `Blob` : An object which corresponds to a git blob
/// - `Tag` : An object which corresponds to a git tag
pub enum ObjectType {
  Any,
  Commit,
  Tree,
  Blob,
  Tag,
}

impl From<git2::ObjectType> for ObjectType {
  fn from(value: git2::ObjectType) -> Self {
    match value {
      git2::ObjectType::Any => ObjectType::Any,
      git2::ObjectType::Commit => ObjectType::Commit,
      git2::ObjectType::Tree => ObjectType::Tree,
      git2::ObjectType::Blob => ObjectType::Blob,
      git2::ObjectType::Tag => ObjectType::Tag,
    }
  }
}

impl From<ObjectType> for git2::ObjectType {
  fn from(value: ObjectType) -> Self {
    match value {
      ObjectType::Any => git2::ObjectType::Any,
      ObjectType::Commit => git2::ObjectType::Commit,
      ObjectType::Tree => git2::ObjectType::Tree,
      ObjectType::Blob => git2::ObjectType::Blob,
      ObjectType::Tag => git2::ObjectType::Tag,
    }
  }
}

#[napi]
/// A class to represent a git [object][1].
///
/// [1]: https://git-scm.com/book/en/Git-Internals-Git-Objects
pub struct GitObject {
  pub(crate) inner: Shared<git2::Object<'static>>,
}

#[napi]
impl GitObject {
  #[napi(catch_unwind)]
  /// Get the id (SHA1) of a repository object.
  ///
  /// @category GitObject/Methods
  /// @signature
  /// ```ts
  /// class GitObject {
  ///   id(): string;
  /// }
  /// ```
  ///
  /// @returns ID(SHA1) of a repository object.
  pub fn id(&self) -> crate::Result<String> {
    Ok(self.inner.get()?.id().to_string())
  }

  #[napi(js_name = "type", catch_unwind)]
  /// Get the object type of object.
  ///
  /// @category GitObject/Methods
  /// @signature
  /// ```ts
  /// class GitObject {
  ///   type(): ObjectType | null;
  /// }
  /// ```
  ///
  /// @returns If the type is unknown, then `null` is returned.
  pub fn kind(&self) -> crate::Result<Option<ObjectType>> {
    Ok(self.inner.get()?.kind().map(|x| x.into()))
  }

  #[napi(catch_unwind)]
  /// Recursively peel an object until an object of the specified type is met.
  ///
  /// @category GitObject/Methods
  /// @signature
  /// ```ts
  /// class GitObject {
  ///   peel(objType: ObjectType): GitObject;
  /// }
  /// ```
  ///
  /// @param {ObjectType} objType - If you pass `Any` as the target type, then the object will be
  /// peeled until the type changes (e.g. a tag will be chased until the
  /// referenced object is no longer a tag).
  ///
  /// @returns Git object which recursively peeled.
  pub fn peel(&self, obj_type: ObjectType) -> crate::Result<Self> {
    Ok(Self {
      inner: self.inner.sibling(self.inner.get()?.peel(obj_type.into())?),
    })
  }

  #[napi(catch_unwind)]
  /// Recursively peel an object until a commit is found.
  ///
  /// @category GitObject/Methods
  /// @signature
  /// ```ts
  /// class GitObject {
  ///   peelToCommit(): Commit;
  /// }
  /// ```
  ///
  /// @returns Git commit.
  pub fn peel_to_commit(&self) -> crate::Result<Commit> {
    Ok(Commit {
      inner: self.inner.sibling(self.inner.get()?.peel_to_commit()?),
    })
  }

  #[napi(catch_unwind)]
  /// Recursively peel an object until a blob is found.
  ///
  /// @category GitObject/Methods
  /// @signature
  /// ```ts
  /// class GitObject {
  ///   peelToBlob(): Blob;
  /// }
  /// ```
  ///
  /// @returns Git blob.
  pub fn peel_to_blob(&self) -> crate::Result<Blob> {
    Ok(Blob {
      inner: self.inner.sibling(self.inner.get()?.peel_to_blob()?),
    })
  }

  #[napi(catch_unwind)]
  /// Attempt to view this object as a commit.
  ///
  /// @category GitObject/Methods
  /// @signature
  /// ```ts
  /// class GitObject {
  ///   asCommit(): Commit | null;
  /// }
  /// ```
  ///
  /// @returns Returns `null` if the object is not actually a commit.
  pub fn as_commit(&self) -> crate::Result<Option<Commit>> {
    let Some(git_commit) = self.inner.get()?.as_commit().cloned() else {
      return Ok(None);
    };
    Ok(Some(Commit {
      inner: self.inner.sibling(git_commit),
    }))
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
  ///   findObject(oid: string): GitObject | null;
  /// }
  /// ```
  ///
  /// @param {string} oid - Git object ID(SHA1) to lookup.
  /// @returns Git object. Returns `null` if the object does not exist.
  /// @throws Throws the same error as `getObject` for any other failure, such as an invalid ID or a corrupt object.
  pub fn find_object(&self, oid: String) -> crate::Result<Option<GitObject>> {
    find(self.get_object(oid))
  }

  #[napi(catch_unwind)]
  /// Lookup a reference to one of the objects in a repository.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   getObject(oid: string): GitObject;
  /// }
  /// ```
  ///
  /// @param {string} oid - Git object ID(SHA1) to lookup.
  /// @returns Git object.
  /// @throws Throws error if the object does not exist.
  pub fn get_object(&self, oid: String) -> crate::Result<GitObject> {
    let object = self.inner.derive(|repo| repo.find_object_by_prefix(&oid, None))?;
    Ok(GitObject { inner: object })
  }
}
