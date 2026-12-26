use crate::remote::PushReferenceResult;
use napi::bindgen_prelude::{Env, FromNapiValue, Function, FunctionRef, JsObjectValue, Object, Unknown};
use napi::{sys, JsError, JsValue, Status, ValueType};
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
  #[error("the repository is closed")]
  RepositoryClosed,
  #[error("the object is in use by a call that has not returned")]
  InUse,
  #[error(transparent)]
  Io(#[from] std::io::Error),
  #[error("{0}")]
  SparseCheckout(String),
  #[error("{message}")]
  PushRejected {
    message: String,
    references: Vec<PushReferenceResult>,
  },
  #[error("{message}")]
  PullConflict {
    code: PullConflictCode,
    message: String,
    conflicts: Vec<String>,
  },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PullConflictCode {
  LocalChanges,
  Index,
}

impl PullConflictCode {
  const ALL: [Self; 2] = [Self::LocalChanges, Self::Index];

  fn as_str(self) -> &'static str {
    match self {
      Self::LocalChanges => "LocalChangesConflict",
      Self::Index => "IndexConflict",
    }
  }
}

const PUSH_REJECTED_CODE: &str = "PushRejected";

/// What went wrong in libgit2, mirroring libgit2's `git_error_code`.
///
/// Compare this value instead of parsing `message`. A minor version can add values, and can replace `GenericError` with
/// a more precise one, so keep a default branch.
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
  let Some(class) = git_error_class(&env) else {
    return Ok(false);
  };
  if !value.instanceof(class?)? {
    return Ok(false);
  }
  let error = Object::from_raw(env.raw(), value.raw());
  for (field, field_type) in [
    ("code", ValueType::String),
    ("errorClass", ValueType::String),
    ("rawCode", ValueType::Number),
    ("rawClass", ValueType::Number),
  ] {
    if error.get_named_property::<Unknown>(field)?.get_type()? != field_type {
      return Ok(false);
    }
  }
  Ok(true)
}

#[napi(object, object_from_js = false)]
/// Error of `Remote.push()` when the remote rejects a reference and `allowRejected` is not `true`.
#[expect(dead_code, reason = "it only declares the shape for index.d.ts, like `GitError`")]
pub struct PushRejectedError {
  #[napi(ts_type = "'PushRejected'")]
  pub code: String,
  /// The references the remote rejected, with the reason it gave in `status`.
  /// The other references of the push may still have been updated.
  pub references: Vec<PushReferenceResult>,
}

#[napi(ts_return_type = "value is PushRejectedError", catch_unwind)]
/// Tests whether a value is the error `Remote.push()` rejects with when the remote rejects a reference.
///
/// @category Error
/// @signature
/// ```ts
/// function isPushRejectedError(value: unknown): value is PushRejectedError;
/// ```
///
/// @param {unknown} value - Value to test, usually the error caught by `catch`.
/// @returns `true` when `value` is a `PushRejectedError`.
///
/// @example
/// ```ts
/// import { isPushRejectedError } from 'es-git';
///
/// try {
///   await remote.push(['refs/heads/main']);
/// } catch (e) {
///   if (isPushRejectedError(e)) {
///     for (const { refname, status } of e.references) {
///       console.log(refname, status);
///     }
///   }
/// }
/// ```
pub fn is_push_rejected_error(env: Env, value: Unknown) -> napi::Result<bool> {
  is_error_with_list(&env, &value, &[PUSH_REJECTED_CODE], "references")
}

#[napi(object, object_from_js = false)]
/// Error of `Repository.pull()` when local changes or conflicts already in the index are in the way.
#[expect(dead_code, reason = "it only declares the shape for index.d.ts, like `GitError`")]
pub struct PullConflictError {
  /// - `LocalChangesConflict` : Uncommitted changes are in the way: the pull would overwrite or delete them, or a merge
  ///   has staged changes, or a rebase has any. Commit or stash them first.
  /// - `IndexConflict` : The index still has conflicts from an earlier operation.
  #[napi(ts_type = "'LocalChangesConflict' | 'IndexConflict'")]
  pub code: String,
  /// Paths relative to the root of the working tree. For `LocalChangesConflict`, these are the files that block the
  /// pull and the other locally changed files it touches, so a few may not block it on their own.
  ///
  /// A rebase refuses uncommitted changes to tracked files before it fetches, and then lists only those. Untracked
  /// files in the way are reported by the next pull.
  pub conflicts: Vec<String>,
}

#[napi(ts_return_type = "value is PullConflictError", catch_unwind)]
/// Tests whether a value is the error `Repository.pull()` rejects with when local changes or conflicts already in the
/// index are in the way.
///
/// A merge or rebase that stops on conflicts is not an error: `pull()` resolves with the status `Conflict`.
///
/// @category Error
/// @signature
/// ```ts
/// function isPullConflictError(value: unknown): value is PullConflictError;
/// ```
///
/// @param {unknown} value - Value to test, usually the error caught by `catch`.
/// @returns `true` when `value` is a `PullConflictError`.
///
/// @example
/// ```ts
/// import { isPullConflictError } from 'es-git';
///
/// try {
///   await repo.pull();
/// } catch (e) {
///   if (isPullConflictError(e) && e.code === 'LocalChangesConflict') {
///     console.log('Commit or stash these files first:', e.conflicts);
///   }
/// }
/// ```
pub fn is_pull_conflict_error(env: Env, value: Unknown) -> napi::Result<bool> {
  let codes = PullConflictCode::ALL.map(PullConflictCode::as_str);
  is_error_with_list(&env, &value, &codes, "conflicts")
}

/// Whether `value` is an `Error` with one of `codes` and an array in the property `list`.
fn is_error_with_list(env: &Env, value: &Unknown, codes: &[&str], list: &str) -> napi::Result<bool> {
  if !value.is_error()? {
    return Ok(false);
  }
  let error = Object::from_raw(env.raw(), value.raw());
  let code = error.get_named_property::<Unknown>("code")?;
  if code.get_type()? != ValueType::String {
    return Ok(false);
  }
  let code = String::from_unknown(code)?;
  Ok(codes.contains(&code.as_str()) && error.get_named_property::<Unknown>(list)?.is_array()?)
}

const GIT_ERROR_CLASS_SOURCE: &str = r#"(() => {
  class GitError extends Error {}
  Object.defineProperty(GitError.prototype, 'name', { value: 'GitError', writable: true, configurable: true });
  return GitError;
})()"#;

/// Marks a `napi::Error` built on a thread without a JS environment, so `reject` can rebuild it.
const DEFERRED_ERROR_PREFIX: &str = "\u{0}es-git-error:";

/// Reference names, paths and the reasons a remote gives come from C strings, so none contains a NUL.
const DEFERRED_ERROR_SEPARATOR: &str = "\u{0}";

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

enum ErrorFields {
  None,
  Git(GitFields),
  References(Vec<PushReferenceResult>),
  Conflicts(Vec<String>),
}

struct ErrorData {
  message: String,
  code: String,
  fields: ErrorFields,
}

impl ErrorData {
  fn git(e: &git2::Error) -> Self {
    ErrorData {
      message: e.message().to_string(),
      code: GitErrorCode::from(e).as_str().to_string(),
      fields: ErrorFields::Git(GitFields {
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
      fields: ErrorFields::None,
    }
  }

  fn to_js<'env>(&self, env: &'env Env) -> napi::Result<Unknown<'env>> {
    let error = match &self.fields {
      ErrorFields::Git(_) => git_error_class(env)
        .unwrap_or_else(|| Err(napi::Error::from_reason("GitError class is not registered")))?
        .new_instance(self.message.clone())?,
      _ => JsError::from(napi::Error::new(self.code.as_str(), &self.message)).into_unknown(*env),
    };
    let mut object = Object::from_raw(env.raw(), error.raw());
    match &self.fields {
      ErrorFields::None => {}
      ErrorFields::Git(git) => {
        object.set_named_property("code", self.code.as_str())?;
        object.set_named_property("errorClass", git.error_class.as_str())?;
        object.set_named_property("rawCode", git.raw_code)?;
        object.set_named_property("rawClass", git.raw_class)?;
      }
      ErrorFields::References(references) => object.set_named_property("references", references.clone())?,
      ErrorFields::Conflicts(conflicts) => object.set_named_property("conflicts", conflicts.clone())?,
    }
    Ok(error)
  }

  fn into_napi_error(self, env: &Env) -> napi::Error {
    match self.to_js(env) {
      Ok(error) => napi::Error::from(error),
      Err(_) => napi::Error::new(Status::GenericFailure, self.message),
    }
  }

  fn defer(self) -> napi::Error {
    let mut parts = vec![self.code];
    match self.fields {
      ErrorFields::None => {}
      ErrorFields::Git(git) => parts.extend([
        "git".to_string(),
        git.error_class,
        git.raw_code.to_string(),
        git.raw_class.to_string(),
      ]),
      ErrorFields::References(references) => {
        parts.push("references".to_string());
        parts.extend(
          references
            .into_iter()
            .flat_map(|x| [x.refname, x.status.unwrap_or_default()]),
        );
      }
      ErrorFields::Conflicts(conflicts) => {
        parts.push("conflicts".to_string());
        parts.extend(conflicts);
      }
    }
    let marker = format!("{DEFERRED_ERROR_PREFIX}{}", parts.join(DEFERRED_ERROR_SEPARATOR));
    let mut error = napi::Error::new(Status::GenericFailure, self.message);
    error.set_cause(napi::Error::new(Status::GenericFailure, marker));
    error
  }

  fn from_deferred(error: &napi::Error) -> Option<Self> {
    let marker = error.cause.as_ref()?.reason.strip_prefix(DEFERRED_ERROR_PREFIX)?;
    let parts = marker.split(DEFERRED_ERROR_SEPARATOR).collect::<Vec<_>>();
    let (code, fields) = match parts.as_slice() {
      [code] => (code, ErrorFields::None),
      [code, "git", error_class, raw_code, raw_class] => (
        code,
        ErrorFields::Git(GitFields {
          error_class: error_class.to_string(),
          raw_code: raw_code.parse().ok()?,
          raw_class: raw_class.parse().ok()?,
        }),
      ),
      [code, "references", references @ ..] => (
        code,
        ErrorFields::References(
          references
            .chunks_exact(2)
            .map(|x| PushReferenceResult {
              refname: x[0].to_string(),
              status: Some(x[1].to_string()),
            })
            .collect(),
        ),
      ),
      [code, "conflicts", conflicts @ ..] => (
        code,
        ErrorFields::Conflicts(conflicts.iter().map(|x| x.to_string()).collect()),
      ),
      _ => return None,
    };
    Some(ErrorData {
      message: error.reason.clone(),
      code: code.to_string(),
      fields,
    })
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
      Error::RepositoryClosed => ErrorData::plain("RepositoryClosed", value.to_string()),
      Error::InUse => ErrorData::plain("GenericFailure", value.to_string()),
      Error::InvalidSignature(_) => ErrorData::plain("InvalidArg", value.to_string()),
      Error::Io(e) => ErrorData::plain("Io", format!("io error: {e}")),
      Error::SparseCheckout(message) => ErrorData::plain("SparseCheckout", message),
      Error::PushRejected { message, references } => ErrorData {
        message,
        code: PUSH_REJECTED_CODE.to_string(),
        fields: ErrorFields::References(references),
      },
      Error::PullConflict {
        code,
        message,
        conflicts,
      } => ErrorData {
        message,
        code: code.as_str().to_string(),
        fields: ErrorFields::Conflicts(conflicts),
      },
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
