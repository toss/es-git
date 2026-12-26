use crate::handle::Shared;
use crate::util::catch_panic;
use napi::bindgen_prelude::*;

/// Classes whose instances are iterable with `for...of`, paired with the
/// method `[Symbol.iterator]` aliases. Keep in sync with
/// `ITERABLE_CLASSES` in `transforms/dts.mjs`.
const ITERABLE_CLASSES: &[(&str, &str)] = &[
  ("Blame", "iter"),
  ("Config", "entries"),
  ("Index", "entries"),
  ("Rebase", "iter"),
  ("Reflog", "iter"),
  ("Revwalk", "iter"),
  ("StashList", "iter"),
  ("Statuses", "iter"),
  ("Tree", "iter"),
];

/// Classes that a `using` declaration can own, paired with the method `[Symbol.dispose]` aliases. Keep in sync
/// with `DISPOSABLE_CLASSES` in `transforms/dts.mjs`.
const DISPOSABLE_CLASSES: &[(&str, &str)] = &[("Repository", "close")];

pub(crate) fn define_symbol_methods(exports: &Object, env: Env) -> Result<()> {
  let symbol: Function<Unknown, Unknown> = env.get_global()?.get_named_property("Symbol")?;
  let iterator: Unknown = symbol.get_named_property("iterator")?;
  alias_methods(exports, iterator, ITERABLE_CLASSES)?;
  // Node.js before 20.4 has no `Symbol.dispose`.
  if let Some(dispose) = symbol.get_named_property::<Option<Unknown>>("dispose")? {
    alias_methods(exports, dispose, DISPOSABLE_CLASSES)?;
  }
  Ok(())
}

fn alias_methods(exports: &Object, symbol: Unknown, classes: &[(&str, &str)]) -> Result<()> {
  for (class_name, method_name) in classes {
    let class: Function<Unknown, Unknown> = exports.get_named_property(class_name)?;
    let mut prototype: Object = class.get_named_property("prototype")?;
    let method: Function<Unknown, Unknown> = prototype.get_named_property(method_name)?;
    prototype.set_property(symbol, method)?;
  }
  Ok(())
}

/// An iterator of libgit2 that JavaScript can go on with after an item that es-git could not convert.
pub(crate) struct Fallible<S: 'static> {
  inner: Shared<S>,
  has_failed: bool,
}

impl<S> Fallible<S> {
  pub(crate) fn new(inner: Shared<S>) -> Self {
    Self {
      inner,
      has_failed: false,
    }
  }

  /// `advance` returns the error of libgit2 outside and the one of the conversion inside.
  ///
  /// An error of libgit2 ends the iteration, because libgit2 may stay at the same item and fail forever.
  pub(crate) fn next<T>(
    &mut self,
    advance: impl FnOnce(&mut S) -> Option<std::result::Result<crate::Result<T>, git2::Error>>,
  ) -> crate::Result<Option<T>> {
    if self.has_failed {
      return Ok(None);
    }
    match advance(&mut *self.inner.get_mut()?) {
      Some(Ok(item)) => item.map(Some),
      Some(Err(e)) => {
        self.has_failed = true;
        Err(e.into())
      }
      None => Ok(None),
    }
  }
}

/// Runs the body of a `Generator::next`, which cannot return an error itself: throws the error into JavaScript. That
/// ends a `for...of`, but a further call to `next()` runs the body again. A panic becomes an error too, because
/// `#[napi(catch_unwind)]` does not cover that method.
pub(crate) fn next_or_throw<T>(env: &Env, next: impl FnOnce() -> crate::Result<Option<T>>) -> Option<T> {
  catch_panic(|| Ok(next()?)).unwrap_or_else(|err| {
    unsafe { JsError::from(err).throw_into(env.raw()) };
    None
  })
}
