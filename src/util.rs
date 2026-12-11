use bitflags::Flags;
use napi::bindgen_prelude::SharedReference;
use napi::Env;
use std::path::Path;

/// Wraps `value` so that it keeps the JavaScript object owning `shared` alive for as long as it is held.
///
/// Use it for a git2 value derived from `shared` that still points into the owner, such as an object that
/// reads its repository.
pub(crate) fn share_owner<T: 'static, S: 'static, U: 'static>(
  shared: &SharedReference<T, S>,
  env: Env,
  value: U,
) -> napi::Result<SharedReference<T, U>> {
  shared.clone_owner(env)?.share_with(env, move |_| Ok(value))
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

pub(crate) fn bitflags_contain<T: Flags>(source: T, target: T) -> bool {
  source.contains(target)
}
