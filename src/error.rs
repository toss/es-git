use napi::bindgen_prelude::{Env, Function, FunctionRef, JsObjectValue, Object, Unknown};
use napi::{sys, JsError, JsValue, Status};
use napi_derive::napi;
use std::cell::RefCell;

/// How git2 reports a string argument with a NUL byte. The error has no code or class of its own.
const NUL_ERROR_MESSAGE: &str = "data contained a nul byte that could not be represented as a string";

#[derive(thiserror::Error, Debug)]
pub enum Error {
  #[error(transparent)]
  Git2(#[from] git2::Error),
  #[error(transparent)]
  Napi(#[from] napi::Error),
  #[error(transparent)]
  Utf8Error(#[from] std::str::Utf8Error),
  #[error("invalid time")]
  InvalidTime,
  #[error("signature not found")]
  SignatureNotFound,
  #[error("invalid signature: {0}")]
  InvalidSignature(String),
}

/// What went wrong in libgit2, mirroring libgit2's `git_error_code`.
///
/// Switch on this value instead of parsing `message`.
#[napi(string_enum)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitErrorCode {
  /// Generic error.
  GenericError,
  /// Requested object could not be found.
  NotFound,
  /// Object exists preventing operation.
  Exists,
  /// More than one object matches.
  Ambiguous,
  /// Output buffer too short to hold data.
  BufSize,
  /// User-generated error.
  User,
  /// Operation not allowed on bare repository.
  BareRepo,
  /// HEAD refers to branch with no commits.
  UnbornBranch,
  /// Merge in progress prevented operation.
  Unmerged,
  /// Reference was not fast-forwardable.
  NotFastForward,
  /// Name/ref spec was not in a valid format.
  InvalidSpec,
  /// Checkout conflicts prevented operation.
  Conflict,
  /// Lock file prevented operation.
  Locked,
  /// Reference value does not match expected.
  Modified,
  /// Authentication error.
  Auth,
  /// Server certificate is invalid.
  Certificate,
  /// Patch/merge has already been applied.
  Applied,
  /// The requested peel operation is not possible.
  Peel,
  /// Unexpected EOF.
  Eof,
  /// Invalid operation or input.
  Invalid,
  /// Uncommitted changes in index prevented operation.
  Uncommitted,
  /// Operation was not valid for a directory.
  Directory,
  /// A merge conflict exists and cannot continue.
  MergeConflict,
  /// Hashsum mismatch in object.
  HashsumMismatch,
  /// Unsaved changes in the index would be overwritten.
  IndexDirty,
  /// Patch application failed.
  ApplyFail,
  /// The object is not owned by the current user.
  Owner,
  /// Timeout.
  Timeout,
  /// There were no changes.
  Unchanged,
  /// An option is not supported.
  NotSupported,
  /// The subject is read-only.
  ReadOnly,
}

impl GitErrorCode {
  fn as_str(self) -> &'static str {
    match self {
      Self::GenericError => "GenericError",
      Self::NotFound => "NotFound",
      Self::Exists => "Exists",
      Self::Ambiguous => "Ambiguous",
      Self::BufSize => "BufSize",
      Self::User => "User",
      Self::BareRepo => "BareRepo",
      Self::UnbornBranch => "UnbornBranch",
      Self::Unmerged => "Unmerged",
      Self::NotFastForward => "NotFastForward",
      Self::InvalidSpec => "InvalidSpec",
      Self::Conflict => "Conflict",
      Self::Locked => "Locked",
      Self::Modified => "Modified",
      Self::Auth => "Auth",
      Self::Certificate => "Certificate",
      Self::Applied => "Applied",
      Self::Peel => "Peel",
      Self::Eof => "Eof",
      Self::Invalid => "Invalid",
      Self::Uncommitted => "Uncommitted",
      Self::Directory => "Directory",
      Self::MergeConflict => "MergeConflict",
      Self::HashsumMismatch => "HashsumMismatch",
      Self::IndexDirty => "IndexDirty",
      Self::ApplyFail => "ApplyFail",
      Self::Owner => "Owner",
      Self::Timeout => "Timeout",
      Self::Unchanged => "Unchanged",
      Self::NotSupported => "NotSupported",
      Self::ReadOnly => "ReadOnly",
    }
  }
}

/// The libgit2 subsystem an error came from, mirroring libgit2's `git_error_t`.
#[napi(string_enum)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitErrorClass {
  /// Uncategorized.
  None,
  /// Out of memory or insufficient allocated space.
  NoMemory,
  /// Syscall or standard system library error.
  Os,
  /// Invalid input.
  Invalid,
  /// Error resolving or manipulating a reference.
  Reference,
  /// ZLib failure.
  Zlib,
  /// Bad repository state.
  Repository,
  /// Bad configuration.
  Config,
  /// Regex failure.
  Regex,
  /// Bad object.
  Odb,
  /// Invalid index data.
  Index,
  /// Error creating or obtaining an object.
  Object,
  /// Network error.
  Net,
  /// Error manipulating a tag.
  Tag,
  /// Invalid value in tree.
  Tree,
  /// Hashing or packing error.
  Indexer,
  /// Error from SSL.
  Ssl,
  /// Error involving submodules.
  Submodule,
  /// Threading error.
  Thread,
  /// Error manipulating a stash.
  Stash,
  /// Checkout failure.
  Checkout,
  /// Invalid FETCH_HEAD.
  FetchHead,
  /// Merge failure.
  Merge,
  /// SSH failure.
  Ssh,
  /// Error manipulating filters.
  Filter,
  /// Error reverting commit.
  Revert,
  /// Error from a user callback.
  Callback,
  /// Error cherry-picking commit.
  CherryPick,
  /// Can't describe object.
  Describe,
  /// Error during rebase.
  Rebase,
  /// Filesystem-related error.
  Filesystem,
  /// Invalid patch data.
  Patch,
  /// Error involving worktrees.
  Worktree,
  /// Hash library error or SHA-1 collision.
  Sha1,
  /// HTTP error.
  Http,
}

impl GitErrorClass {
  fn as_str(self) -> &'static str {
    match self {
      Self::None => "None",
      Self::NoMemory => "NoMemory",
      Self::Os => "Os",
      Self::Invalid => "Invalid",
      Self::Reference => "Reference",
      Self::Zlib => "Zlib",
      Self::Repository => "Repository",
      Self::Config => "Config",
      Self::Regex => "Regex",
      Self::Odb => "Odb",
      Self::Index => "Index",
      Self::Object => "Object",
      Self::Net => "Net",
      Self::Tag => "Tag",
      Self::Tree => "Tree",
      Self::Indexer => "Indexer",
      Self::Ssl => "Ssl",
      Self::Submodule => "Submodule",
      Self::Thread => "Thread",
      Self::Stash => "Stash",
      Self::Checkout => "Checkout",
      Self::FetchHead => "FetchHead",
      Self::Merge => "Merge",
      Self::Ssh => "Ssh",
      Self::Filter => "Filter",
      Self::Revert => "Revert",
      Self::Callback => "Callback",
      Self::CherryPick => "CherryPick",
      Self::Describe => "Describe",
      Self::Rebase => "Rebase",
      Self::Filesystem => "Filesystem",
      Self::Patch => "Patch",
      Self::Worktree => "Worktree",
      Self::Sha1 => "Sha1",
      Self::Http => "Http",
    }
  }
}

impl From<&git2::Error> for GitErrorCode {
  fn from(value: &git2::Error) -> Self {
    // libgit2 codes that git2 has no variant for.
    match value.raw_code() {
      -38 => return Self::Unchanged,
      -39 => return Self::NotSupported,
      -40 => return Self::ReadOnly,
      _ => {}
    }
    match value.code() {
      git2::ErrorCode::GenericError => Self::GenericError,
      git2::ErrorCode::NotFound => Self::NotFound,
      git2::ErrorCode::Exists => Self::Exists,
      git2::ErrorCode::Ambiguous => Self::Ambiguous,
      git2::ErrorCode::BufSize => Self::BufSize,
      git2::ErrorCode::User => Self::User,
      git2::ErrorCode::BareRepo => Self::BareRepo,
      git2::ErrorCode::UnbornBranch => Self::UnbornBranch,
      git2::ErrorCode::Unmerged => Self::Unmerged,
      git2::ErrorCode::NotFastForward => Self::NotFastForward,
      git2::ErrorCode::InvalidSpec => Self::InvalidSpec,
      git2::ErrorCode::Conflict => Self::Conflict,
      git2::ErrorCode::Locked => Self::Locked,
      git2::ErrorCode::Modified => Self::Modified,
      git2::ErrorCode::Auth => Self::Auth,
      git2::ErrorCode::Certificate => Self::Certificate,
      git2::ErrorCode::Applied => Self::Applied,
      git2::ErrorCode::Peel => Self::Peel,
      git2::ErrorCode::Eof => Self::Eof,
      git2::ErrorCode::Invalid => Self::Invalid,
      git2::ErrorCode::Uncommitted => Self::Uncommitted,
      git2::ErrorCode::Directory => Self::Directory,
      git2::ErrorCode::MergeConflict => Self::MergeConflict,
      git2::ErrorCode::HashsumMismatch => Self::HashsumMismatch,
      git2::ErrorCode::IndexDirty => Self::IndexDirty,
      git2::ErrorCode::ApplyFail => Self::ApplyFail,
      git2::ErrorCode::Owner => Self::Owner,
      git2::ErrorCode::Timeout => Self::Timeout,
    }
  }
}

impl From<git2::ErrorClass> for GitErrorClass {
  fn from(value: git2::ErrorClass) -> Self {
    match value {
      git2::ErrorClass::None => Self::None,
      git2::ErrorClass::NoMemory => Self::NoMemory,
      git2::ErrorClass::Os => Self::Os,
      git2::ErrorClass::Invalid => Self::Invalid,
      git2::ErrorClass::Reference => Self::Reference,
      git2::ErrorClass::Zlib => Self::Zlib,
      git2::ErrorClass::Repository => Self::Repository,
      git2::ErrorClass::Config => Self::Config,
      git2::ErrorClass::Regex => Self::Regex,
      git2::ErrorClass::Odb => Self::Odb,
      git2::ErrorClass::Index => Self::Index,
      git2::ErrorClass::Object => Self::Object,
      git2::ErrorClass::Net => Self::Net,
      git2::ErrorClass::Tag => Self::Tag,
      git2::ErrorClass::Tree => Self::Tree,
      git2::ErrorClass::Indexer => Self::Indexer,
      git2::ErrorClass::Ssl => Self::Ssl,
      git2::ErrorClass::Submodule => Self::Submodule,
      git2::ErrorClass::Thread => Self::Thread,
      git2::ErrorClass::Stash => Self::Stash,
      git2::ErrorClass::Checkout => Self::Checkout,
      git2::ErrorClass::FetchHead => Self::FetchHead,
      git2::ErrorClass::Merge => Self::Merge,
      git2::ErrorClass::Ssh => Self::Ssh,
      git2::ErrorClass::Filter => Self::Filter,
      git2::ErrorClass::Revert => Self::Revert,
      git2::ErrorClass::Callback => Self::Callback,
      git2::ErrorClass::CherryPick => Self::CherryPick,
      git2::ErrorClass::Describe => Self::Describe,
      git2::ErrorClass::Rebase => Self::Rebase,
      git2::ErrorClass::Filesystem => Self::Filesystem,
      git2::ErrorClass::Patch => Self::Patch,
      git2::ErrorClass::Worktree => Self::Worktree,
      git2::ErrorClass::Sha1 => Self::Sha1,
      git2::ErrorClass::Http => Self::Http,
    }
  }
}

// Only declares the shape for index.d.ts: `register_error_classes` replaces the exported value
// with a JavaScript `class GitError extends Error`, which a `#[napi]` class cannot be.
#[napi]
/// An error raised by libgit2.
///
/// Every libgit2 failure is thrown, or rejected from a promise, as a `GitError`.
/// `message` is libgit2's own message. `code` and `errorClass` tell what went wrong
/// and where, so callers never need to parse `message`.
///
/// Errors raised by es-git itself (invalid arguments, invalid UTF-8, ...) are plain
/// `Error`s with a string `code` instead.
///
/// @example
/// ```ts
/// import { openRepository, isGitError } from 'es-git';
///
/// const repo = await openRepository('.');
/// try {
///   repo.getBranch('missing', 'Local');
/// } catch (e) {
///   if (isGitError(e) && e.code === 'NotFound') {
///     // handle a missing branch
///   }
///   throw e;
/// }
/// ```
pub struct GitError {
  /// Always `'GitError'`.
  #[napi(ts_type = "'GitError'")]
  pub name: String,
  /// What went wrong.
  pub code: GitErrorCode,
  /// The libgit2 subsystem the error came from.
  pub error_class: GitErrorClass,
  /// libgit2's numeric error code (`git_error_code`), e.g. `-3` for `NotFound`.
  pub raw_code: i32,
  /// libgit2's numeric error class (`git_error_t`), e.g. `9` for `Odb`.
  pub raw_class: u32,
}

#[napi(ts_return_type = "value is GitError", catch_unwind)]
/// Tests whether a value is a `GitError` thrown by es-git.
///
/// @category Error
/// @signature
/// ```ts
/// function isGitError(value: unknown): value is GitError;
/// ```
///
/// @param {unknown} value - Value to test, usually the error caught by `catch`.
/// @returns `true` when `value` is a `GitError`.
///
/// @example
/// ```ts
/// import { isGitError } from 'es-git';
///
/// try {
///   repo.head();
/// } catch (e) {
///   if (isGitError(e) && e.code === 'UnbornBranch') {
///     console.log('No commits yet');
///   }
/// }
/// ```
pub fn is_git_error(env: Env, value: Unknown) -> napi::Result<bool> {
  match git_error_class(&env) {
    Some(class) => value.instanceof(class?),
    None => Ok(false),
  }
}

const GIT_ERROR_CLASS_SOURCE: &str = r#"(() => {
  class GitError extends Error {}
  Object.defineProperty(GitError.prototype, 'name', { value: 'GitError', writable: true, configurable: true });
  return GitError;
})()"#;

/// Marks a `napi::Error` built on a thread without a JS environment, so `reject` can rebuild it.
const DEFERRED_ERROR_PREFIX: &str = "\u{0}es-git-error:";

struct ErrorClasses {
  env: sys::napi_env,
  git_error: FunctionRef<String, ()>,
}

thread_local! {
  // JS errors can only be created on the thread that owns the env, and `From<Error> for napi::Error`
  // has no env argument, so the env registered on this thread stands in for it.
  static ERROR_CLASSES: RefCell<Option<ErrorClasses>> = const { RefCell::new(None) };
}

fn git_error_class(env: &Env) -> Option<napi::Result<Function<'_, String, ()>>> {
  ERROR_CLASSES.with_borrow(|classes| classes.as_ref().map(|classes| classes.git_error.borrow_back(env)))
}

fn current_env() -> Option<Env> {
  ERROR_CLASSES.with_borrow(|classes| classes.as_ref().map(|classes| Env::from_raw(classes.env)))
}

pub(crate) fn register_error_classes(exports: &mut Object, env: Env) -> napi::Result<()> {
  let class: Function<String, ()> = env.run_script(GIT_ERROR_CLASS_SOURCE)?;
  let classes = ErrorClasses {
    env: env.raw(),
    git_error: class.create_ref()?,
  };
  exports.set_named_property("GitError", class)?;
  ERROR_CLASSES.with_borrow_mut(|slot| *slot = Some(classes));
  env.add_env_cleanup_hook((), |_| {
    ERROR_CLASSES.with_borrow_mut(|slot| slot.take());
  })?;
  Ok(())
}

struct GitFields {
  error_class: String,
  raw_code: i32,
  raw_class: i64,
}

struct ErrorData {
  message: String,
  code: String,
  git: Option<GitFields>,
}

impl ErrorData {
  fn git(e: &git2::Error) -> Self {
    ErrorData {
      message: e.message().to_string(),
      code: GitErrorCode::from(e).as_str().to_string(),
      git: Some(GitFields {
        error_class: GitErrorClass::from(e.class()).as_str().to_string(),
        raw_code: e.raw_code(),
        // `git_error_t` is `i32` on MSVC and `u32` elsewhere.
        raw_class: i64::from(e.raw_class()),
      }),
    }
  }

  fn plain(code: &str, message: String) -> Self {
    ErrorData {
      message,
      code: code.to_string(),
      git: None,
    }
  }

  fn to_js<'env>(&self, env: &'env Env) -> napi::Result<Unknown<'env>> {
    let Some(git) = &self.git else {
      return Ok(JsError::from(napi::Error::new(self.code.as_str(), &self.message)).into_unknown(*env));
    };
    let class =
      git_error_class(env).unwrap_or_else(|| Err(napi::Error::from_reason("GitError class is not registered")))?;
    let error = class.new_instance(self.message.clone())?;
    let mut object = Object::from_raw(env.raw(), error.raw());
    object.set_named_property("code", self.code.as_str())?;
    object.set_named_property("errorClass", git.error_class.as_str())?;
    object.set_named_property("rawCode", git.raw_code)?;
    object.set_named_property("rawClass", git.raw_class)?;
    Ok(error)
  }

  fn into_napi_error(self, env: &Env) -> napi::Error {
    match self.to_js(env) {
      Ok(error) => napi::Error::from(error),
      Err(_) => napi::Error::new(Status::GenericFailure, self.message),
    }
  }

  fn defer(self) -> napi::Error {
    let marker = match &self.git {
      Some(git) => format!(
        "{DEFERRED_ERROR_PREFIX}{}:{}:{}:{}",
        self.code, git.error_class, git.raw_code, git.raw_class
      ),
      None => format!("{DEFERRED_ERROR_PREFIX}{}", self.code),
    };
    let mut error = napi::Error::new(Status::GenericFailure, self.message);
    error.set_cause(napi::Error::new(Status::GenericFailure, marker));
    error
  }

  fn from_deferred(error: &napi::Error) -> Option<Self> {
    let marker = error.cause.as_ref()?.reason.strip_prefix(DEFERRED_ERROR_PREFIX)?;
    let message = error.reason.clone();
    match marker.split(':').collect::<Vec<_>>().as_slice() {
      [code] => Some(ErrorData::plain(code, message)),
      [code, error_class, raw_code, raw_class] => Some(ErrorData {
        message,
        code: code.to_string(),
        git: Some(GitFields {
          error_class: error_class.to_string(),
          raw_code: raw_code.parse().ok()?,
          raw_class: raw_class.parse().ok()?,
        }),
      }),
      _ => None,
    }
  }
}

/// Rebuilds an error produced in `Task::compute` as the JS error it stands for.
///
/// `compute` runs on a worker thread where no JS value can be created, so its errors
/// carry their fields until `reject` runs on the JS thread. Every `Task` must return
/// `Err(crate::error::reject(env, err))` from `reject`.
pub(crate) fn reject(env: Env, err: napi::Error) -> napi::Error {
  match ErrorData::from_deferred(&err) {
    Some(data) => data.into_napi_error(&env),
    None => err,
  }
}

impl From<Error> for napi::Error {
  fn from(value: Error) -> Self {
    let data = match value {
      Error::Napi(e) => return e,
      Error::Git2(e) if e.message() == NUL_ERROR_MESSAGE => {
        ErrorData::plain("InvalidArg", "an argument must not contain a NUL character".to_string())
      }
      Error::Git2(e) => ErrorData::git(&e),
      Error::Utf8Error(e) => ErrorData::plain("InvalidUtf8", format!("utf8 error: {e}")),
      Error::InvalidTime => ErrorData::plain("InvalidTime", value.to_string()),
      Error::SignatureNotFound => ErrorData::plain("SignatureNotFound", value.to_string()),
      Error::InvalidSignature(_) => ErrorData::plain("InvalidArg", value.to_string()),
    };
    match current_env() {
      Some(env) => data.into_napi_error(&env),
      None => data.defer(),
    }
  }
}

impl From<Error> for napi::JsError {
  fn from(value: Error) -> Self {
    napi::JsError::from(napi::Error::from(value))
  }
}
