use crate::index::{loaded_checksum, IndexChecksum, IndexContent};
use napi::Env;
use std::any::Any;
use std::cell::{Cell, RefCell, UnsafeCell};
use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut, Range};
use std::rc::{Rc, Weak};

/// What one open repository is reported to V8 to weigh, since V8 sees neither its descriptors nor its mappings
/// and would let unreachable repositories pile up.
const REPOSITORY_EXTERNAL_MEMORY: i64 = 1024 * 1024;

/// A git2 value owned by a JavaScript object, and freed with it or when its repository is closed.
///
/// Values derived from one repository share its state. The value can only be reached through `get()`,
/// `get_mut()` and `hold()`, which fail once the repository is closed and put off its release while in use.
/// They also fail while a use that excludes them is in progress, which a JavaScript callback can bring about.
///
/// Belongs to the JavaScript thread; send a [`Hold`] to other threads.
pub(crate) struct Shared<S: 'static>(Rc<Slot<S>>);

struct Slot<S: 'static> {
  id: u64,
  value: UnsafeCell<Option<S>>,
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
  closed: Cell<bool>,
  uses: Cell<usize>,
  next_id: Cell<u64>,
  slots: RefCell<BTreeMap<u64, Weak<dyn Release>>>,
  /// The borrow of the repository's index. libgit2 keeps one per repository, whoever asks for it. Calls that may only
  /// re-read the index from disk, such as `statuses()`, do not take it, so nothing may rely on entries staying in place.
  index: Rc<Borrow>,
  /// The checksum that the index had when it was last changed through JavaScript. The changes are not saved as long as
  /// it still has this checksum, because reading and writing the file replace it.
  unsaved_index: Cell<Option<IndexChecksum>>,
  reported_to: Cell<Option<Env>>,
}

trait Release {
  fn release(&self);
}

impl<S> Release for Slot<S> {
  fn release(&self) {
    // SAFETY: called with no use in progress, so nothing borrows the value.
    drop(unsafe { (*self.value.get()).take() });
  }
}

impl<S> Drop for Slot<S> {
  fn drop(&mut self) {
    drop(self.value.get_mut().take());
    self.state.slots.borrow_mut().remove(&self.id);
  }
}

impl State {
  fn enter(&self) -> crate::Result<()> {
    if self.closed.get() {
      return Err(crate::Error::RepositoryClosed);
    }
    self.uses.set(self.uses.get() + 1);
    Ok(())
  }

  fn leave(&self) {
    self.uses.set(self.uses.get() - 1);
    self.release_if_closed();
  }

  fn release_if_closed(&self) {
    if !self.closed.get() || self.uses.get() > 0 {
      return;
    }
    let slots = self.slots.take();
    // Newest first: a value may point into an older one, and all of them into the repository.
    for slot in slots.into_values().rev().filter_map(|x| x.upgrade()) {
      slot.release();
    }
    self.report_released();
  }

  fn report_released(&self) {
    if let Some(env) = self.reported_to.take() {
      report_external_memory(env, -REPOSITORY_EXTERNAL_MEMORY);
    }
  }
}

impl Drop for State {
  fn drop(&mut self) {
    self.report_released();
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

  /// Fails every later use, and frees the repository with everything derived from it as soon as no use is in
  /// progress.
  pub(crate) fn close(&self) {
    self.0.state.closed.set(true);
    self.0.state.release_if_closed();
  }

  pub(crate) fn index(&self) -> crate::Result<Shared<git2::Index>> {
    let index = self.get()?.index()?;
    let parent: Rc<dyn Any> = self.0.clone();
    let state = self.0.state.clone();
    let borrow = state.index.clone();
    Ok(Shared::insert(state, Some(parent), borrow, None, index))
  }

  /// Whether the index may have changes that were made through JavaScript and never written to its file.
  pub(crate) fn has_unsaved_index(&self) -> crate::Result<bool> {
    let index = self.get()?.index()?;
    Ok(self.0.state.unsaved_index.get() == Some(loaded_checksum(&index)))
  }
}

impl Shared<git2::Index> {
  pub(crate) fn is_index_of(&self, repository: &Shared<git2::Repository>) -> bool {
    Rc::ptr_eq(&self.0.borrow, &repository.0.state.index)
  }

  /// Runs `change`, which changes one entry or fails without a change, and remembers that it is not saved.
  pub(crate) fn change_entry<T>(&self, change: impl FnOnce() -> crate::Result<T>) -> crate::Result<T> {
    let changed = change()?;
    self.mark_unsaved();
    Ok(changed)
  }

  /// Runs `change`, which may change many entries, even if it fails, and remembers it if they are not saved.
  pub(crate) fn change_entries<T>(&self, change: impl FnOnce() -> crate::Result<T>) -> crate::Result<T> {
    self.change_compared(IndexContent::of, IndexContent::is_still_in, change)
  }

  /// Like `change_entries()`, for a `remove` that only removes entries, which their number shows.
  pub(crate) fn remove_entries<T>(&self, remove: impl FnOnce() -> crate::Result<T>) -> crate::Result<T> {
    self.change_compared(git2::Index::len, |before, index| *before == index.len(), remove)
  }

  fn change_compared<S, T>(
    &self,
    snapshot: impl FnOnce(&git2::Index) -> S,
    is_unchanged: impl FnOnce(&S, &git2::Index) -> bool,
    change: impl FnOnce() -> crate::Result<T>,
  ) -> crate::Result<T> {
    let (checksum, before) = {
      let index = self.get()?;
      (
        loaded_checksum(&index),
        (!self.is_unsaved(&index)).then(|| snapshot(&index)),
      )
    };
    let changed = change();
    // A callback of `change` may have closed the repository, or saved the index before the last change.
    let needs_mark = self.get().is_ok_and(|index| {
      loaded_checksum(&index) != checksum || before.is_some_and(|before| !is_unchanged(&before, &index))
    });
    if needs_mark {
      self.mark_unsaved();
    }
    changed
  }

  fn is_unsaved(&self, index: &git2::Index) -> bool {
    self.0.state.unsaved_index.get() == Some(loaded_checksum(index))
  }

  /// Runs `save`, which changes the entries and writes them. They are not saved if it fails after the change.
  pub(crate) fn save_entries<T>(&self, save: impl FnOnce() -> crate::Result<T>) -> crate::Result<T> {
    let before = IndexContent::of(&*self.get()?);
    let saved = save();
    if saved.is_err() && !before.is_still_in(&*self.get()?) {
      self.mark_unsaved();
    }
    saved
  }

  fn mark_unsaved(&self) {
    if let Ok(index) = self.get() {
      self.0.state.unsaved_index.set(Some(loaded_checksum(&index)));
    }
  }

  /// Another git2 handle to the same index, for a call that leaves this one free for its JavaScript callback.
  /// `None` if this is not the index of a repository.
  pub(crate) fn second_handle(&self) -> crate::Result<Option<git2::Index>> {
    match self.owner() {
      Some(repository) => Ok(Some(repository.get()?.index()?)),
      None => Ok(None),
    }
  }

  /// The repository whose index this is.
  pub(crate) fn owner(&self) -> Option<Shared<git2::Repository>> {
    if !Rc::ptr_eq(&self.0.borrow, &self.0.state.index) {
      return None;
    }
    let parent = self.0.parent.clone()?;
    parent.downcast::<Slot<git2::Repository>>().ok().map(Shared)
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
    // SAFETY: the new slot keeps this one alive, and is released before it.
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
    let id = state.next_id.get();
    state.next_id.set(id + 1);
    let slot = Rc::new(Slot {
      id,
      value: UnsafeCell::new(Some(value)),
      state,
      parent,
      borrow,
      source,
    });
    let released: Weak<Slot<S>> = Rc::downgrade(&slot);
    slot.state.slots.borrow_mut().insert(id, released);
    Self(slot)
  }

  /// Bind the result to a variable when anything obtained from the value, or a JavaScript callback, outlives the
  /// statement: the callback may close the repository.
  pub(crate) fn get(&self) -> crate::Result<Use<'_, S>> {
    let entered = Entered::new(&self.0.state)?;
    let reading = Reading::new(&self.0.borrow)?;
    let source = self.0.source.as_ref().map(Reading::new).transpose()?;
    // SAFETY: the value is only taken out with no use in progress and only changed with no reader, and this use
    // has just begun as both.
    match unsafe { &*self.0.value.get() } {
      Some(value) => Ok(Use {
        value,
        _reading: reading,
        _source: source,
        _entered: entered,
      }),
      None => unreachable!("a value is released only after its repository was closed"),
    }
  }

  pub(crate) fn get_mut(&self) -> crate::Result<UseMut<'_, S>> {
    let entered = Entered::new(&self.0.state)?;
    let changing = Changing::new(&self.0.borrow)?;
    let source = self.0.source.as_ref().map(Reading::new).transpose()?;
    // SAFETY: as in `get()`, and `changing` excludes every other use.
    match unsafe { &mut *self.0.value.get() } {
      Some(value) => Ok(UseMut {
        value,
        _changing: changing,
        _source: source,
        _entered: entered,
      }),
      None => unreachable!("a value is released only after its repository was closed"),
    }
  }

  /// Reads the value until the returned [`Hold`] is dropped.
  pub(crate) fn hold(&self) -> crate::Result<Hold<S>> {
    let reading = Reading::new(&self.0.borrow)?;
    self.0.state.enter()?;
    Ok(Hold {
      slot: self.0.clone(),
      _reading: reading,
    })
  }

  /// Keeps the repository from being released until the returned [`Parked`] is dropped.
  pub(crate) fn park(&self) -> crate::Result<Parked<S>> {
    self.0.state.enter()?;
    Ok(Parked(self.clone()))
  }

  /// Take this around every call that changes the repository's index through anything but `index()`.
  pub(crate) fn change_index(&self) -> crate::Result<Changing> {
    Changing::new(&self.0.state.index)
  }
}

struct Entered<'a>(&'a State);

impl<'a> Entered<'a> {
  fn new(state: &'a State) -> crate::Result<Self> {
    state.enter()?;
    Ok(Self(state))
  }
}

impl Drop for Entered<'_> {
  fn drop(&mut self) {
    self.0.leave();
  }
}

pub(crate) struct Use<'a, S> {
  value: &'a S,
  _reading: Reading,
  _source: Option<Reading>,
  _entered: Entered<'a>,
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
  _entered: Entered<'a>,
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

// SAFETY: the reference counts, the state and the borrow are only touched on the JavaScript thread, when the hold
// is created and dropped. Dereferencing touches none of them. Nothing enforces where it is dropped: do not move it
// out of its task.
unsafe impl<S: Sync> Send for Hold<S> {}

impl<S> Deref for Hold<S> {
  type Target = S;

  fn deref(&self) -> &S {
    // SAFETY: the value is only taken out with no use in progress and only changed with no reader, and this hold
    // is both.
    match unsafe { &*self.slot.value.get() } {
      Some(value) => value,
      None => unreachable!("a held value is not released"),
    }
  }
}

impl<S> Drop for Hold<S> {
  fn drop(&mut self) {
    self.slot.state.leave();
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

  /// Unlike [`Shared::get_mut`], works on a closed repository too: this keeps it from being released.
  pub(crate) fn with_mut<T>(&self, _env: Env, f: impl FnOnce(&mut S) -> T) -> crate::Result<T> {
    let _changing = Changing::new(&self.0 .0.borrow)?;
    // SAFETY: the value is only taken out with no use in progress, and this is one that excludes all others.
    match unsafe { &mut *self.0 .0.value.get() } {
      Some(value) => Ok(f(value)),
      None => unreachable!("a parked value is not released"),
    }
  }
}

impl<S> Drop for Parked<S> {
  fn drop(&mut self) {
    self.0 .0.state.leave();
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

/// The result of a lookup with `None` in place of the error if libgit2 reports that there is no such thing. Any other
/// failure stays an error.
pub(crate) fn find<T, E: Into<crate::Error>>(result: Result<T, E>) -> crate::Result<Option<T>> {
  match result.map_err(Into::into) {
    Ok(value) => Ok(Some(value)),
    Err(crate::Error::Git2(e)) if e.code() == git2::ErrorCode::NotFound => Ok(None),
    Err(e) => Err(e),
  }
}

/// [`find`] for a lookup that is not by object ID. An object missing from the database is a failure there, although
/// libgit2 reports `NotFound` for it too.
pub(crate) fn find_through_objects<T>(result: crate::Result<T>) -> crate::Result<Option<T>> {
  match result {
    Err(crate::Error::Git2(e)) if e.class() == git2::ErrorClass::Odb => Err(e.into()),
    result => find(result),
  }
}
