use crate::handle::Shared;
use crate::iterable::next_or_throw;
use crate::repository::Repository;
use napi::bindgen_prelude::*;
use napi::iterator::ScopedGenerator;
use napi_derive::napi;

#[napi]
#[repr(u32)]
pub enum RevwalkSort {
  None = 0,
  Topological = 1,
  Time = 2,
  Reverse = 4,
}

#[napi]
/// A revwalk allows traversal of the commit graph defined by including one or
/// more leaves and excluding one or more roots.
pub struct Revwalk {
  pub(crate) inner: Shared<git2::Revwalk<'static>>,
}

#[napi]
impl Revwalk {
  #[napi(js_name = "next", catch_unwind)]
  pub fn get_next(&self) -> crate::Result<Option<String>> {
    match self.inner.get_mut()?.next() {
      Some(x) => {
        let item = x?;
        Ok(Some(item.to_string()))
      }
      None => Ok(None),
    }
  }

  #[napi(catch_unwind)]
  /// Returns an iterator over the commit IDs of this revwalk.
  ///
  /// The iterator advances this revwalk: `next()` and the iterator share the
  /// same position. A `Revwalk` is itself iterable, so `for (const oid of revwalk)`
  /// is equivalent to `for (const oid of revwalk.iter())`.
  ///
  /// @category Revwalk/Methods
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   iter(): RevwalkIter;
  /// }
  /// ```
  ///
  /// @returns Iterator over commit IDs. It throws if the walk fails.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('.');
  /// for (const oid of repo.revwalk().pushHead()) {
  ///   console.log(oid);
  /// }
  /// ```
  pub fn iter(&self) -> crate::Result<RevwalkIter> {
    self.inner.get()?;
    Ok(RevwalkIter {
      revwalk: Revwalk {
        inner: self.inner.clone(),
      },
    })
  }

  #[napi(catch_unwind)]
  /// Reset a revwalk to allow re-configuring it.
  ///
  /// The revwalk is automatically reset when iteration of its commits
  /// completes.
  ///
  /// @category Revwalk/Methods
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   reset(): this;
  /// }
  /// ```
  pub fn reset(&self) -> Result<&Self> {
    self
      .inner
      .get_mut()?
      .reset()
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    Ok(self)
  }

  #[napi(catch_unwind)]
  /// Set the order in which commits are visited.
  ///
  /// @category Revwalk/Methods
  ///
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   setSorting(sort: number): this;
  /// }
  /// ```
  ///
  /// @param {number} sort - Orderings that may be specified for Revwalk iteration.
  /// - `RevwalkSort.None` : Sort the repository contents in no particular ordering.
  /// This sorting is arbitrary, implementation-specific, and subject to
  /// change at any time. This is the default sorting for new walkers.
  /// - `RevwalkSort.Topological` : Sort the repository contents in topological order
  /// (children before parents).
  /// This sorting mode can be combined with time sorting.
  /// - `RevwalkSort.Time` : Sort the repository contents by commit time.
  /// This sorting mode can be combined with topological sorting.
  /// - `RevwalkSort.Reverse` : Iterate through the repository contents in reverse order.
  /// This sorting mode can be combined with any others.
  ///
  /// @example
  /// ```ts
  /// import { openRepository, RevwalkSort } from 'es-git';
  ///
  /// const repo = await openRepository('.');
  /// const revwalk = repo.revwalk();
  /// revwalk.setSorting(RevwalkSort.Time | RevwalkSort.Reverse);
  /// ```
  pub fn set_sorting(&self, sort: u32) -> Result<&Self> {
    self
      .inner
      .get_mut()?
      .set_sorting(git2::Sort::from_bits_truncate(sort))
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    Ok(self)
  }

  #[napi(catch_unwind)]
  /// Simplify the history by first-parent.
  ///
  /// No parents other than the first for each commit will be enqueued.
  ///
  /// @category Revwalk/Methods
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   simplifyFirstParent(): this;
  /// }
  /// ```
  pub fn simplify_first_parent(&self) -> Result<&Self> {
    self
      .inner
      .get_mut()?
      .simplify_first_parent()
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    Ok(self)
  }

  #[napi(catch_unwind)]
  /// Mark a commit to start traversal from.
  ///
  /// The given OID must belong to a commitish on the walked repository.
  ///
  /// The given commit will be used as one of the roots when starting the
  /// revision walk. At least one commit must be pushed onto the walker before
  /// a walk can be started.
  ///
  /// @category Revwalk/Methods
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   push(oid: string): this;
  /// }
  /// ```
  ///
  /// @param {string} oid - OID which belong to a commitish on the walked repository.
  pub fn push(&self, oid: String) -> Result<&Self> {
    let oid = git2::Oid::from_str(&oid)
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    self
      .inner
      .get_mut()?
      .push(oid)
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    Ok(self)
  }

  #[napi(catch_unwind)]
  /// Push the repository's HEAD.
  ///
  /// @category Revwalk/Methods
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   pushHead(): this;
  /// }
  /// ```
  pub fn push_head(&self) -> Result<&Self> {
    self
      .inner
      .get_mut()?
      .push_head()
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    Ok(self)
  }

  #[napi(catch_unwind)]
  /// Push matching references.
  ///
  /// The OIDs pointed to by the references that match the given glob pattern
  /// will be pushed to the revision walker.
  ///
  /// @category Revwalk/Methods
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   pushGlob(glob: string): this;
  /// }
  /// ```
  ///
  /// @param {string} glob - A leading 'refs/' is implied if not present as well as a trailing `/ \
  /// *` if the glob lacks '?', ' \ *' or '['.
  /// Any references matching this glob which do not point to a commitish
  /// will be ignored.
  pub fn push_glob(&self, glob: String) -> Result<&Self> {
    self
      .inner
      .get_mut()?
      .push_glob(&glob)
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    Ok(self)
  }

  #[napi(catch_unwind)]
  /// Push and hide the respective endpoints of the given range.
  ///
  /// @category Revwalk/Methods
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   pushRange(range: string): this;
  /// }
  /// ```
  ///
  /// @param {string} range - The range should be of the form `<commit>..<commit>` where each
  /// `<commit>` is in the form accepted by `revparseSingle`. The left-hand
  /// commit will be hidden and the right-hand commit pushed.
  pub fn push_range(&self, range: String) -> Result<&Self> {
    self
      .inner
      .get_mut()?
      .push_range(&range)
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    Ok(self)
  }

  #[napi(catch_unwind)]
  /// Push the OID pointed to by a reference.
  ///
  /// @category Revwalk/Methods
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   pushRef(reference: string): this;
  /// }
  /// ```
  ///
  /// @param {string} reference - The reference must point to a commitish.
  pub fn push_ref(&self, reference: String) -> Result<&Self> {
    self
      .inner
      .get_mut()?
      .push_ref(&reference)
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    Ok(self)
  }

  #[napi(catch_unwind)]
  /// Mark a commit as not of interest to this revwalk.
  ///
  /// @category Revwalk/Methods
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   hide(oid: string): this;
  /// }
  /// ```
  ///
  /// @param {string} oid - Marked commit OID as not of interest of this revwalk.
  pub fn hide(&self, oid: String) -> Result<&Self> {
    let oid = git2::Oid::from_str(&oid)
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    self
      .inner
      .get_mut()?
      .hide(oid)
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    Ok(self)
  }

  #[napi(catch_unwind)]
  /// Hide the repository's HEAD.
  ///
  /// @category Revwalk/Methods
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   hideHead(): this;
  /// }
  /// ```
  pub fn hide_head(&self) -> Result<&Self> {
    self
      .inner
      .get_mut()?
      .hide_head()
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    Ok(self)
  }

  #[napi(catch_unwind)]
  /// Hide matching references.
  ///
  /// The OIDs pointed to by the references that match the given glob pattern
  /// and their ancestors will be hidden from the output on the revision walk.
  ///
  /// @category Revwalk/Methods
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   hideGlob(glob: string): this;
  /// }
  /// ```
  ///
  /// @param {string} glob - A leading 'refs/' is implied if not present as well as a trailing `/ \
  /// *` if the glob lacks '?', ' \ *' or '['.
  /// Any references matching this glob which do not point to a commitish
  /// will be ignored.
  pub fn hide_glob(&self, glob: String) -> Result<&Self> {
    self
      .inner
      .get_mut()?
      .hide_glob(&glob)
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    Ok(self)
  }

  #[napi(catch_unwind)]
  /// Hide the OID pointed to by a reference.
  ///
  /// @category Revwalk/Methods
  /// @signature
  /// ```ts
  /// class Revwalk {
  ///   hideRef(reference: string): this;
  /// }
  /// ```
  ///
  /// @param {string} reference - The reference must point to a commitish.
  pub fn hide_ref(&self, reference: String) -> Result<&Self> {
    self
      .inner
      .get_mut()?
      .hide_ref(&reference)
      .map_err(crate::Error::from)
      .map_err(Error::from)?;
    Ok(self)
  }
}

#[napi(iterator)]
pub struct RevwalkIter {
  revwalk: Revwalk,
}

#[napi]
impl<'env> ScopedGenerator<'env> for RevwalkIter {
  type Yield = String;
  type Next = ();
  type Return = ();

  fn next(&mut self, env: &'env Env, _value: Option<Self::Next>) -> Option<Self::Yield> {
    next_or_throw(env, || self.revwalk.get_next())
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Create a revwalk that can be used to traverse the commit graph.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   revwalk(): Revwalk;
  /// }
  /// ```
  ///
  /// @returns Revwalk to traverse the commit graph in this repository.
  pub fn revwalk(&self) -> crate::Result<Revwalk> {
    let inner = self.inner.derive(|repo| repo.revwalk())?;
    Ok(Revwalk { inner })
  }
}
