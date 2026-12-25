use crate::object::GitObject;
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::ops::Deref;

pub(crate) enum BlobInner {
  GitObject(SharedReference<GitObject, git2::Blob<'static>>),
}

impl Deref for BlobInner {
  type Target = git2::Blob<'static>;

  fn deref(&self) -> &git2::Blob<'static> {
    match self {
      BlobInner::GitObject(inner) => inner.deref(),
    }
  }
}

/// A class to represent a git [blob][1].
/// [1]: https://git-scm.com/book/en/Git-Internals-Git-Objects
#[napi]
pub struct Blob {
  pub(crate) inner: BlobInner,
}

#[napi]
impl Blob {
  #[napi(catch_unwind)]
  /// Get the id (SHA1) of a repository blob.
  ///
  /// @category Blob/Methods
  ///
  /// @signature
  /// ```ts
  /// class Blob {
  ///   id(): string;
  /// }
  /// ```
  ///
  /// @returns ID(SHA1) of a repository blob.
  pub fn id(&self) -> String {
    self.inner.id().to_string()
  }

  #[napi(catch_unwind)]
  /// Determine if the blob content is most certainly binary or not.
  ///
  /// @category Blob/Methods
  ///
  /// @signature
  /// ```ts
  /// class Blob {
  ///   isBinary(): boolean;
  /// }
  /// ```
  ///
  /// @returns `true` if blob content is binary.
  pub fn is_binary(&self) -> bool {
    self.inner.is_binary()
  }

  #[napi(catch_unwind)]
  /// Get the content of this blob.
  ///
  /// @category Blob/Methods
  ///
  /// @signature
  /// ```ts
  /// class Blob {
  ///   content(): Uint8Array;
  /// }
  /// ```
  ///
  /// @returns Content of this blob.
  pub fn content(&self) -> Uint8Array {
    self.inner.content().to_vec().into()
  }

  #[napi(catch_unwind)]
  /// Get the size in bytes of the contents of this blob.
  ///
  /// @category Blob/Methods
  ///
  /// @signature
  /// ```ts
  /// class Blob {
  ///   size(): number;
  /// }
  /// ```
  ///
  /// @returns Size in bytes of the contents of this blob.
  pub fn size(&self) -> f64 {
    self.inner.size() as f64
  }
}
