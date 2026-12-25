use crate::iterable::catch_next;
use git2::Oid;
use napi::bindgen_prelude::*;
use napi::iterator::ScopedGenerator;
use napi::Env;
use napi_derive::napi;

use crate::{
  repository::Repository,
  signature::{Signature, SignaturePayload},
};

#[napi]
/// A class to represent a git reflog entry.
pub struct ReflogEntry {
  committer: git2::Signature<'static>,
  id_new: Oid,
  id_old: Oid,
  message: Option<Vec<u8>>,
}

// libgit2 frees an entry with its reflog and on `remove`, so an entry handed to JavaScript holds a copy.
impl From<&git2::ReflogEntry<'_>> for ReflogEntry {
  fn from(entry: &git2::ReflogEntry<'_>) -> Self {
    Self {
      committer: entry.committer().to_owned(),
      id_new: entry.id_new(),
      id_old: entry.id_old(),
      message: entry.message_bytes().map(<[u8]>::to_vec),
    }
  }
}

#[napi]
impl ReflogEntry {
  #[napi(catch_unwind)]
  /// Get the committer of this reflog entry.
  ///
  /// @category ReflogEntry/Methods
  ///
  /// @signature
  /// ```ts
  /// class ReflogEntry {
  ///   committer(): Signature;
  /// }
  /// ```
  ///
  /// @returns Committer signature of this reflog entry.
  pub fn committer(&self) -> crate::Result<Signature> {
    Signature::try_from(self.committer.clone())
  }

  #[napi(catch_unwind)]
  /// Get the new object ID (SHA1) of this reflog entry.
  ///
  /// `idNew()` is the deprecated name of this method.
  ///
  /// @category ReflogEntry/Methods
  ///
  /// @signature
  /// ```ts
  /// class ReflogEntry {
  ///   newId(): string;
  /// }
  /// ```
  ///
  /// @returns New object ID (SHA1) of this reflog entry.
  pub fn new_id(&self) -> String {
    self.id_new.to_string()
  }

  #[napi(catch_unwind)]
  /// Deprecated name of `newId()`.
  ///
  /// @deprecated Use `newId()` instead.
  pub fn id_new(&self) -> String {
    self.new_id()
  }

  #[napi(catch_unwind)]
  /// Get the old object ID (SHA1) of this reflog entry.
  ///
  /// `idOld()` is the deprecated name of this method.
  ///
  /// @category ReflogEntry/Methods
  ///
  /// @signature
  /// ```ts
  /// class ReflogEntry {
  ///   oldId(): string;
  /// }
  /// ```
  ///
  /// @returns Old object ID (SHA1) of this reflog entry.
  pub fn old_id(&self) -> String {
    self.id_old.to_string()
  }

  #[napi(catch_unwind)]
  /// Deprecated name of `oldId()`.
  ///
  /// @deprecated Use `oldId()` instead.
  pub fn id_old(&self) -> String {
    self.old_id()
  }

  #[napi(catch_unwind)]
  /// Get the message of this reflog entry.
  ///
  /// @category ReflogEntry/Methods
  ///
  /// @signature
  /// ```ts
  /// class ReflogEntry {
  ///   message(): string;
  /// }
  /// ```
  ///
  /// @returns Message of this reflog entry. Returns `null` if no message is present.
  /// @throws Throws error if the message is not valid utf-8.
  pub fn message(&self) -> crate::Result<Option<String>> {
    match self.message.as_deref() {
      None => Ok(None),
      Some(bytes) => {
        let message = std::str::from_utf8(bytes)?;
        Ok(Some(message.to_string()))
      }
    }
  }
}

#[napi(iterator)]
/// An iterator over the entries in a reflog.
pub struct ReflogIter {
  pub(crate) inner: SharedReference<Reflog, git2::ReflogIter<'static>>,
}

#[napi]
impl<'env> ScopedGenerator<'env> for ReflogIter {
  type Yield = ReflogEntry;
  type Next = ();
  type Return = ();

  fn next(&mut self, env: &'env Env, _value: Option<Self::Next>) -> Option<Self::Yield> {
    catch_next(env, || self.inner.next().map(|entry| ReflogEntry::from(&entry)))
  }
}

#[napi]
/// A class to represent a git reflog.
pub struct Reflog {
  pub(crate) inner: SharedReference<Repository, git2::Reflog>,
}

#[napi]
impl Reflog {
  #[napi(catch_unwind)]
  /// Append a new entry to the reflog.
  ///
  /// @category Reflog/Methods
  ///
  /// @signature
  /// ```ts
  /// class Reflog {
  ///   append(newOid: string, committer: SignaturePayload, msg?: string | null | undefined): void;
  /// }
  /// ```
  ///
  /// @param {string} newOid - New object ID (SHA1) for this reflog entry.
  /// @param {SignaturePayload} committer - Committer signature for this reflog entry.
  /// @param {string} [msg] - Optional message for this reflog entry.
  /// @throws Throws error if the OID is invalid, the committer signature is invalid, or if appending fails.
  pub fn append(&mut self, new_oid: String, committer: SignaturePayload, msg: Option<String>) -> crate::Result<()> {
    let git2_new_oid = Oid::from_str(&new_oid)?;
    let git2_committer: git2::Signature<'_> = git2::Signature::try_from(committer)?;
    self.inner.append(git2_new_oid, &git2_committer, msg.as_deref())?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Remove an entry from the reflog.
  ///
  /// @category Reflog/Methods
  ///
  /// @signature
  /// ```ts
  /// class Reflog {
  ///   remove(i: number, rewritePreviousEntry?: boolean): void;
  /// }
  /// ```
  ///
  /// @param {number} i - Index of the entry to remove.
  /// @param {boolean} [rewritePreviousEntry] - Whether to rewrite the previous entry. Defaults to `false`.
  /// @throws Throws error if the index is invalid or if removal fails.
  pub fn remove(&mut self, i: u32, rewrite_previous_entry: Option<bool>) -> crate::Result<()> {
    self.inner.remove(i as usize, rewrite_previous_entry.unwrap_or(false))?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Get a reflog entry by index.
  ///
  /// @category Reflog/Methods
  ///
  /// @signature
  /// ```ts
  /// class Reflog {
  ///   get(i: number): ReflogEntry | null;
  /// }
  /// ```
  ///
  /// @param {number} i - Index of the entry to get.
  /// @returns Reflog entry at the given index. Returns `null` if the index is out of bounds.
  pub fn get(&self, i: u32) -> Option<ReflogEntry> {
    self.inner.get(i as usize).map(|entry| ReflogEntry::from(&entry))
  }

  #[napi(catch_unwind)]
  /// Get the number of entries in the reflog.
  ///
  /// @category Reflog/Methods
  ///
  /// @signature
  /// ```ts
  /// class Reflog {
  ///   len(): number;
  /// }
  /// ```
  ///
  /// @returns Number of entries in the reflog.
  pub fn len(&self) -> u32 {
    self.inner.len() as u32
  }

  #[napi(catch_unwind)]
  /// Check if the reflog is empty.
  ///
  /// @category Reflog/Methods
  ///
  /// @signature
  /// ```ts
  /// class Reflog {
  ///   isEmpty(): boolean;
  /// }
  /// ```
  ///
  /// @returns `true` if the reflog is empty, `false` otherwise.
  pub fn is_empty(&self) -> bool {
    self.inner.is_empty()
  }

  #[napi(catch_unwind)]
  /// Create an iterator over the entries in the reflog.
  ///
  /// @category Reflog/Methods
  ///
  /// @signature
  /// ```ts
  /// class Reflog {
  ///   iter(): ReflogIter;
  /// }
  /// ```
  ///
  /// @returns Iterator over the reflog entries.
  /// @throws Throws error if the reflog cannot be accessed.
  pub fn iter(&self, this: Reference<Reflog>, env: Env) -> crate::Result<ReflogIter> {
    let inner = this.share_with(env, |reflog| Ok(reflog.inner.iter()))?;
    Ok(ReflogIter { inner })
  }

  #[napi(catch_unwind)]
  /// Write the reflog to disk.
  ///
  /// @category Reflog/Methods
  ///
  /// @signature
  /// ```ts
  /// class Reflog {
  ///   write(): void;
  /// }
  /// ```
  ///
  /// @throws Throws error if writing fails.
  pub fn write(&mut self) -> crate::Result<()> {
    self.inner.write().map_err(crate::Error::from)
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Lookup a reflog by its name.
  ///
  /// @category Repository/Methods
  ///
  /// @signature
  /// ```ts
  /// class Repository {
  ///   reflog(name: string): Reflog;
  /// }
  /// ```
  ///
  /// @param {string} name - Name of the reference whose reflog to lookup (e.g., "HEAD", "refs/heads/main").
  /// @returns Reflog instance for the given reference name.
  /// @throws Throws error if the reflog does not exist or cannot be opened.
  pub fn reflog(&self, this: Reference<Repository>, env: Env, name: String) -> crate::Result<Reflog> {
    let inner = this.share_with(env, move |repo| {
      repo
        .inner
        .reflog(&name)
        .map_err(crate::Error::from)
        .map_err(|e| e.into())
    })?;
    Ok(Reflog { inner })
  }

  #[napi(catch_unwind)]
  /// Rename a reflog.
  ///
  /// @category Repository/Methods
  ///
  /// @signature
  /// ```ts
  /// class Repository {
  ///   reflogRename(oldName: string, newName: string): void;
  /// }
  /// ```
  ///
  /// @param {string} oldName - Old name of the reference.
  /// @param {string} newName - New name of the reference.
  /// @throws Throws error if renaming fails.
  pub fn reflog_rename(&self, old_name: String, new_name: String) -> crate::Result<()> {
    self
      .inner
      .reflog_rename(&old_name, &new_name)
      .map_err(crate::Error::from)
  }

  #[napi(catch_unwind)]
  /// Delete a reflog.
  ///
  /// @category Repository/Methods
  ///
  /// @signature
  /// ```ts
  /// class Repository {
  ///   reflogDelete(name: string): void;
  /// }
  /// ```
  ///
  /// @param {string} name - Name of the reference whose reflog to delete.
  /// @throws Throws error if deletion fails.
  pub fn reflog_delete(&self, name: String) -> crate::Result<()> {
    self.inner.reflog_delete(&name).map_err(crate::Error::from)
  }
}
