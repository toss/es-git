use crate::util::catch_panic;
use napi::bindgen_prelude::*;
use napi_derive::napi;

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

#[napi(module_exports)]
pub fn define_iterable_classes(exports: Object, env: Env) -> Result<()> {
  let symbol: Function<Unknown, Unknown> = env.get_global()?.get_named_property("Symbol")?;
  let symbol_iterator: Unknown = symbol.get_named_property("iterator")?;
  for (class_name, method_name) in ITERABLE_CLASSES {
    let class: Function<Unknown, Unknown> = exports.get_named_property(class_name)?;
    let mut prototype: Object = class.get_named_property("prototype")?;
    let method: Function<Unknown, Unknown> = prototype.get_named_property(method_name)?;
    prototype.set_property(symbol_iterator, method)?;
  }
  Ok(())
}

/// Throws `err` into JavaScript from inside a `Generator::next`, which cannot
/// return an error itself, and ends the iteration.
pub(crate) fn throw_from_generator<T>(env: &Env, err: crate::Error) -> Option<T> {
  unsafe { JsError::from(err).throw_into(env.raw()) };
  None
}

/// Runs the body of a `Generator::next` and throws if it panics, because `#[napi(catch_unwind)]` does not
/// cover that method.
pub(crate) fn catch_next<T>(env: &Env, next: impl FnOnce() -> Option<T>) -> Option<T> {
  catch_panic(|| Ok(next())).unwrap_or_else(|err| throw_from_generator(env, err.into()))
}
