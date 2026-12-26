use napi::Env;
use std::any::Any;
use std::cell::{Cell, UnsafeCell};
use std::ops::{Deref, DerefMut, Range};
use std::rc::Rc;

/// What one open repository is reported to V8 to weigh, since V8 sees neither its descriptors nor its mappings
/// and would let unreachable repositories pile up.
const REPOSITORY_EXTERNAL_MEMORY: i64 = 1024 * 1024;

/// A git2 value owned by a JavaScript object, and freed with it.
///
/// Keeps the values it was derived from alive. The value can only be reached through `get()`, `get_mut()` and
/// `hold()`, which fail while a use that excludes them is in progress, which a JavaScript callback can bring about.
///
/// Belongs to the JavaScript thread; send a [`Hold`] to other threads.
pub(crate) struct Shared<S: 'static>(Rc<Slot<S>>);

struct Slot<S: 'static> {
  /// Before `parent`, so that it is freed first.
  value: UnsafeCell<S>,
  state: Rc<State>,
  /// The slot `value` points into.
  parent: Option<Rc<dyn Any>>,
  /// Common to all values that refer to the same native object.
  borrow: Rc<Borrow>,
  /// The borrow of the value this one was derived from, and may read.
  source: Option<Rc<Borrow>>,
}

/// Who uses a native object: any number of readers, or one call that changes it.
#[derive(Default)]
pub(crate) struct Borrow {
  readers: Cell<usize>,
  changing: Cell<bool>,
}

struct Reading(Rc<Borrow>);

impl Reading {
  fn new(borrow: &Rc<Borrow>) -> crate::Result<Self> {
    if borrow.changing.get() {
      return Err(crate::Error::InUse);
    }
    borrow.readers.set(borrow.readers.get() + 1);
    Ok(Self(borrow.clone()))
  }
}

impl Drop for Reading {
  fn drop(&mut self) {
    self.0.readers.set(self.0.readers.get() - 1);
  }
}

pub(crate) struct Changing(Rc<Borrow>);

impl Changing {
  pub(crate) fn new(borrow: &Rc<Borrow>) -> crate::Result<Self> {
    if borrow.changing.get() || borrow.readers.get() > 0 {
      return Err(crate::Error::InUse);
    }
    borrow.changing.set(true);
    Ok(Self(borrow.clone()))
  }
}

impl Drop for Changing {
  fn drop(&mut self) {
    self.0.changing.set(false);
  }
}

#[derive(Default)]
struct State {
  /// The borrow of the repository's index. libgit2 keeps one per repository, whoever asks for it. Calls that may only
  /// re-read the index from disk, such as `statuses()`, do not take it, so nothing may rely on entries staying in place.
  index: Rc<Borrow>,
  reported_to: Cell<Option<Env>>,
}

impl Drop for State {
  fn drop(&mut self) {
    if let Some(env) = self.reported_to.take() {
      report_external_memory(env, -REPOSITORY_EXTERNAL_MEMORY);
    }
  }
}

fn report_external_memory(env: Env, change: i64) {
  #[expect(
    clippy::let_underscore_must_use,
    reason = "it only advises the garbage collector, and fails only while the environment is torn down"
  )]
  let _ = env.adjust_external_memory(change);
}

impl<S> Clone for Shared<S> {
  fn clone(&self) -> Self {
    Self(self.0.clone())
  }
}

impl Shared<git2::Repository> {
  pub(crate) fn repository(env: Env, repository: git2::Repository) -> Self {
    let shared = Self::standalone(repository);
    report_external_memory(env, REPOSITORY_EXTERNAL_MEMORY);
    shared.0.state.reported_to.set(Some(env));
    shared
  }

  pub(crate) fn index(&self) -> crate::Result<Shared<git2::Index>> {
    let index = self.get()?.index()?;
    let parent: Rc<dyn Any> = self.0.clone();
    let state = self.0.state.clone();
    let borrow = state.index.clone();
    Ok(Shared::insert(state, Some(parent), borrow, None, index))
  }
}

impl Shared<git2::Index> {
  pub(crate) fn is_index_of(&self, repository: &Shared<git2::Repository>) -> bool {
    Rc::ptr_eq(&self.0.borrow, &repository.0.state.index)
  }

  /// Another git2 handle to the same index, for a call that leaves this one free for its JavaScript callback.
  /// `None` if this is not the index of a repository.
  pub(crate) fn second_handle(&self) -> crate::Result<Option<git2::Index>> {
    if !Rc::ptr_eq(&self.0.borrow, &self.0.state.index) {
      return Ok(None);
    }
    let parent = self.0.parent.clone();
    match parent.and_then(|x| x.downcast::<Slot<git2::Repository>>().ok()) {
      Some(slot) => Ok(Some(Shared(slot).get()?.index()?)),
      None => Ok(None),
    }
  }
}

impl<S> Shared<S> {
  /// Owns a value that depends on no repository.
  pub(crate) fn standalone(value: S) -> Self {
    Self::standalone_with(Rc::default(), value)
  }

  /// Like `standalone()`, for a value that refers to the same native object as all others with this `borrow`.
  pub(crate) fn standalone_with(borrow: Rc<Borrow>, value: S) -> Self {
    Self::insert(Rc::default(), None, borrow, None, value)
  }

  /// Owns what `f` returns, which may depend on this value.
  ///
  /// `f` must not return a value that stores a Rust reference to this one, as git2's own iterators over a reflog or a
  /// diff do: `get_mut()` would invalidate it. Use [`Positions`] for those. Nor may `f` keep the reference elsewhere.
  pub(crate) fn derive<U, E: Into<crate::Error>>(
    &self,
    f: impl FnOnce(&'static S) -> Result<U, E>,
  ) -> crate::Result<Shared<U>> {
    let value = self.get()?;
    // SAFETY: the new slot keeps this one alive, and frees its value before it.
    let derived = f(unsafe { &*std::ptr::from_ref::<S>(&value) }).map_err(Into::into)?;
    let parent: Rc<dyn Any> = self.0.clone();
    let source = Some(self.0.borrow.clone());
    Ok(Shared::insert(
      self.0.state.clone(),
      Some(parent),
      Rc::default(),
      source,
      derived,
    ))
  }

  /// Owns `value`, which was obtained from this value but borrows only from what this value itself borrows from.
  pub(crate) fn sibling<U>(&self, value: U) -> Shared<U> {
    Shared::insert(
      self.0.state.clone(),
      self.0.parent.clone(),
      Rc::default(),
      self.0.source.clone(),
      value,
    )
  }

  fn insert(
    state: Rc<State>,
    parent: Option<Rc<dyn Any>>,
    borrow: Rc<Borrow>,
    source: Option<Rc<Borrow>>,
    value: S,
  ) -> Self {
    Self(Rc::new(Slot {
      value: UnsafeCell::new(value),
      state,
      parent,
      borrow,
      source,
    }))
  }

  /// Bind the result to a variable when anything obtained from the value, or a JavaScript callback, outlives the
  /// statement: the callback may change the value.
  pub(crate) fn get(&self) -> crate::Result<Use<'_, S>> {
    let reading = Reading::new(&self.0.borrow)?;
    let source = self.0.source.as_ref().map(Reading::new).transpose()?;
    Ok(Use {
      // SAFETY: the value is only changed with no reader, and this use has just begun as one.
      value: unsafe { &*self.0.value.get() },
      _reading: reading,
      _source: source,
    })
  }

  pub(crate) fn get_mut(&self) -> crate::Result<UseMut<'_, S>> {
    let changing = Changing::new(&self.0.borrow)?;
    let source = self.0.source.as_ref().map(Reading::new).transpose()?;
    Ok(UseMut {
      // SAFETY: `changing` excludes every other use.
      value: unsafe { &mut *self.0.value.get() },
      _changing: changing,
      _source: source,
    })
  }

  /// Reads the value until the returned [`Hold`] is dropped.
  pub(crate) fn hold(&self) -> crate::Result<Hold<S>> {
    let reading = Reading::new(&self.0.borrow)?;
    Ok(Hold {
      slot: self.0.clone(),
      _reading: reading,
    })
  }

  /// Keeps the value, without using it, until the returned [`Parked`] is dropped.
  pub(crate) fn park(&self) -> crate::Result<Parked<S>> {
    Ok(Parked(self.clone()))
  }

  /// Take this around every call that changes the repository's index through anything but `index()`.
  pub(crate) fn change_index(&self) -> crate::Result<Changing> {
    Changing::new(&self.0.state.index)
  }
}

pub(crate) struct Use<'a, S> {
  value: &'a S,
  _reading: Reading,
  _source: Option<Reading>,
}

impl<S> Deref for Use<'_, S> {
  type Target = S;

  fn deref(&self) -> &S {
    self.value
  }
}

pub(crate) struct UseMut<'a, S> {
  value: &'a mut S,
  _changing: Changing,
  _source: Option<Reading>,
}

impl<S> Deref for UseMut<'_, S> {
  type Target = S;

  fn deref(&self) -> &S {
    self.value
  }
}

impl<S> DerefMut for UseMut<'_, S> {
  fn deref_mut(&mut self) -> &mut S {
    self.value
  }
}

/// A use of a value by an async task.
///
/// Create and drop it on the JavaScript thread, as napi-rs does with the fields of a `Task`. Between that, the
/// thread that computes the task may dereference it, so `S` must allow use from two threads.
pub(crate) struct Hold<S: 'static> {
  slot: Rc<Slot<S>>,
  _reading: Reading,
}

// SAFETY: the reference counts and the borrow are only touched on the JavaScript thread, when the hold
// is created and dropped. Dereferencing touches none of them. Nothing enforces where it is dropped: do not move it
// out of its task.
unsafe impl<S: Sync> Send for Hold<S> {}

impl<S> Deref for Hold<S> {
  type Target = S;

  fn deref(&self) -> &S {
    // SAFETY: the value is only changed with no reader, and this hold is one.
    unsafe { &*self.slot.value.get() }
  }
}

/// Carries a value through an async task that works on its own native objects, for use once it settles.
pub(crate) struct Parked<S: 'static>(Shared<S>);

// SAFETY: created and dropped on the JavaScript thread, as the fields of a `Task` are, and only reachable with an
// `Env`, which exists only there. Nothing enforces where it is dropped: do not move it out of its task.
unsafe impl<S> Send for Parked<S> {}

impl<S> Parked<S> {
  pub(crate) fn change_index(&self, _env: Env) -> crate::Result<Changing> {
    self.0.change_index()
  }

  pub(crate) fn with_mut<T>(&self, _env: Env, f: impl FnOnce(&mut S) -> T) -> crate::Result<T> {
    let _changing = Changing::new(&self.0 .0.borrow)?;
    // SAFETY: `_changing` excludes every other use.
    Ok(f(unsafe { &mut *self.0 .0.value.get() }))
  }
}

/// Goes through the items of a value by position, so that the value may change in between.
pub(crate) struct Positions<S: 'static> {
  parent: Shared<S>,
  range: Range<usize>,
}

impl<S> Positions<S> {
  pub(crate) fn new(parent: &Shared<S>, len: impl FnOnce(&S) -> usize) -> crate::Result<Self> {
    Ok(Self {
      range: 0..len(&*parent.get()?),
      parent: parent.clone(),
    })
  }

  /// Returns what `get` finds at the next position. The first position without an item ends the iteration.
  pub(crate) fn next<T>(&mut self, get: impl FnOnce(&S, usize) -> Option<T>) -> crate::Result<Option<T>> {
    let parent = self.parent.get()?;
    let item = self.range.next().and_then(|x| get(&parent, x));
    if item.is_none() {
      self.range = 0..0;
    }
    Ok(item)
  }
}

/// Turns the result of a `get*` method into that of its `find*` twin: `None` for any failure except an
/// object in use.
pub(crate) fn find<T>(result: crate::Result<T>) -> crate::Result<Option<T>> {
  match result {
    Ok(value) => Ok(Some(value)),
    Err(e @ crate::Error::InUse) => Err(e),
    Err(_) => Ok(None),
  }
}
