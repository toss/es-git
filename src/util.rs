use napi::bindgen_prelude::{Env, FromNapiValue, ToNapiValue, Unknown};
use napi::{sys, JsValue, ValueType};
use std::any::Any;
use std::borrow::Cow;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Component, Path};

/// Converts a count or a position for JavaScript. Saturates.
pub(crate) fn to_u32(value: usize) -> u32 {
  u32::try_from(value).unwrap_or(u32::MAX)
}

pub(crate) fn path_to_string(p: &Path) -> String {
  p.to_string_lossy().into_owned()
}

/// Fails if `bytes` is not valid UTF-8.
pub(crate) fn utf8_string(bytes: Option<&[u8]>) -> crate::Result<Option<String>> {
  let text = bytes.map(std::str::from_utf8).transpose()?;
  Ok(text.map(str::to_string))
}

/// The name in the index of a path given by the caller, which libgit2 looks up with forward slashes on Windows too.
pub(crate) fn to_repo_path(path: &str) -> Cow<'_, str> {
  if cfg!(windows) {
    Cow::Owned(path.replace('\\', "/"))
  } else {
    Cow::Borrowed(path)
  }
}

/// Whether `path` starts with a name, as the path of every entry of a tree or an index does. git2 rejects or panics on
/// any other path, such as `/file` or `./file`.
pub(crate) fn starts_with_name(path: &Path) -> bool {
  matches!(path.components().next(), Some(Component::Normal(_)))
}

pub(crate) fn has_nul(value: &str) -> bool {
  value.contains('\0')
}

/// Returns `value`, or an `InvalidArg` error naming it `name` if it has a NUL byte.
///
/// Use it for a string given to a git2 function that has no error to return, which panics on such a value.
pub(crate) fn reject_nul<T: AsRef<str>>(name: &str, value: T) -> napi::Result<T> {
  if has_nul(value.as_ref()) {
    return Err(napi::Error::new(
      napi::Status::InvalidArg,
      format!("`{name}` must not contain a NUL character"),
    ));
  }
  Ok(value)
}

pub(crate) fn reject_nul_in<'a>(name: &str, values: &'a [String]) -> napi::Result<Vec<&'a str>> {
  values.iter().map(|value| reject_nul(name, value.as_str())).collect()
}

/// Returns the result of `compute`, or an error with the panic message if it panics.
///
/// Use it on a worker thread, where `#[napi(catch_unwind)]` has no effect and a panic aborts the process.
pub(crate) fn catch_panic<T>(compute: impl FnOnce() -> napi::Result<T>) -> napi::Result<T> {
  catch_unwind(AssertUnwindSafe(compute))
    .unwrap_or_else(|panic| Err(napi::Error::from_reason(panic_message(panic.as_ref()))))
}

pub(crate) fn panic_message(panic: &(dyn Any + Send)) -> String {
  panic
    .downcast_ref::<String>()
    .cloned()
    .or_else(|| panic.downcast_ref::<&str>().map(|message| message.to_string()))
    .unwrap_or_else(|| "panic from Rust code".to_string())
}

/// Defines the type of an option that was renamed. It has no values: passing the old name throws, because ignoring it
/// would change what the call does.
macro_rules! renamed_option {
  ($type:ident, $old:literal, $new:literal) => {
    #[derive(Clone)]
    pub enum $type {}

    impl FromNapiValue for $type {
      unsafe fn from_napi_value(_env: sys::napi_env, _value: sys::napi_value) -> napi::Result<Self> {
        Err(napi::Error::new(
          napi::Status::InvalidArg,
          concat!("`", $old, "` is not supported, use `", $new, "`"),
        ))
      }
    }

    impl ToNapiValue for $type {
      unsafe fn to_napi_value(_env: sys::napi_env, value: Self) -> napi::Result<sys::napi_value> {
        match value {}
      }
    }
  };
}

renamed_option!(RenamedInmemory, "inmemory", "inMemory");
renamed_option!(RenamedFilFavor, "filFavor", "fileFavor");
renamed_option!(RenamedPullSignature, "signature", "committer");

/// Reads the options of `method`, or returns an `InvalidArg` error for a number in their place, so that a positional
/// `mainline` is not accepted.
pub(crate) fn options_with_mainline<T: Default + FromNapiValue>(
  env: Env,
  method: &str,
  options: Option<Unknown>,
) -> napi::Result<T> {
  let Some(options) = options else {
    return Ok(T::default());
  };
  if options.get_type()? == ValueType::Number {
    return Err(napi::Error::new(
      napi::Status::InvalidArg,
      format!("{method}() takes options, not a number; use `{{ mainline: 1 }}` for a merge commit"),
    ));
  }
  unsafe { T::from_napi_value(env.raw(), options.raw()) }
}
