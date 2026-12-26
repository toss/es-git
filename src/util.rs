use bitflags::Flags;
use napi::bindgen_prelude::{Env, FromNapiValue, ToNapiValue, Unknown};
use napi::{sys, JsValue, ValueType};
use std::any::Any;
use std::borrow::Cow;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

/// Converts a count or a position for JavaScript. Saturates.
pub(crate) fn to_u32(value: usize) -> u32 {
  u32::try_from(value).unwrap_or(u32::MAX)
}

pub(crate) fn path_to_string(p: &Path) -> String {
  #[cfg(unix)]
  {
    p.to_string_lossy().to_string()
  }
  #[cfg(windows)]
  {
    use std::os::windows::ffi::OsStrExt;
    let path_buf = p.as_os_str().encode_wide().collect::<Vec<u16>>();
    let str = String::from_utf16_lossy(path_buf.as_slice()).to_string();
    str
  }
}

/// The name in the index of a path given by the caller, which libgit2 looks up with forward slashes on Windows too.
pub(crate) fn to_repo_path(path: &str) -> Cow<'_, str> {
  if cfg!(windows) {
    Cow::Owned(path.replace('\\', "/"))
  } else {
    Cow::Borrowed(path)
  }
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

/// Applies `reject_nul` to each of `values`.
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

pub(crate) fn bitflags_contain<T: Flags>(source: T, target: T) -> bool {
  source.contains(target)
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

/// Reads the options of `method`, or returns an `InvalidArg` error if a number is in their place: `mainline` used to be a
/// positional argument.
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
