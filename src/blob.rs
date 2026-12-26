use crate::handle::Shared;
use napi::bindgen_prelude::*;
use napi_derive::napi;

/// A class to represent a git [blob][1].
/// [1]: https://git-scm.com/book/en/Git-Internals-Git-Objects
#[napi]
pub struct Blob {
  pub(crate) inner: Shared<git2::Blob<'static>>,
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
  pub fn id(&self) -> crate::Result<String> {
    Ok(self.inner.get()?.id().to_string())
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
  pub fn is_binary(&self) -> crate::Result<bool> {
    Ok(self.inner.get()?.is_binary())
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
  pub fn content(&self) -> crate::Result<Uint8Array> {
    Ok(self.inner.get()?.content().to_vec().into())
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
  pub fn size(&self) -> crate::Result<f64> {
    Ok(self.inner.get()?.size() as f64)
  }
}
