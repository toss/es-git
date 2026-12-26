#![deny(clippy::all)]
#![allow(clippy::len_without_is_empty)]
pub(crate) mod abort;
pub mod annotated_commit;
pub mod apply;
pub mod attr;
pub mod blame;
pub mod blob;
pub mod branch;
pub mod checkout;
pub mod cherrypick;
pub mod commit;
pub mod config;
pub mod describe;
pub mod diff;
mod error;
mod handle;
pub mod ignore;
pub mod index;
mod iterable;
pub(crate) mod js;
pub mod mailmap;
pub mod merge;
pub mod note;
pub mod object;
pub mod oid;
mod options;
pub mod pull;
pub mod rebase;
pub mod reference;
pub mod reflog;
pub mod remote;
pub mod repository;
pub mod revert;
pub mod revparse;
pub mod revwalk;
pub mod signature;
pub mod sparse_checkout;
pub mod stash;
pub mod status;
pub mod submodule;
mod submodule_list;
mod sync_callback;
pub mod tag;
pub mod tracing;
pub mod tree;
pub(crate) mod util;
pub mod worktree;

use napi::bindgen_prelude::{Env, Object};
use napi_derive::napi;

pub use error::Error;
pub type Result<T> = std::result::Result<T, Error>;

// napi-rs runs only one `module_exports` hook per addon, so this one calls every module that needs it.
#[napi(module_exports)]
pub fn init_exports(mut exports: Object, env: Env) -> napi::Result<()> {
  error::register_error_classes(&mut exports, env)?;
  iterable::define_symbol_methods(&exports, env)
}
