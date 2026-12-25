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

impl From<Error> for napi::Error {
  fn from(value: Error) -> Self {
    match value {
      Error::Git2(e) if e.message() == NUL_ERROR_MESSAGE => {
        napi::Error::new(napi::Status::InvalidArg, "an argument must not contain a NUL character")
      }
      Error::Git2(e) => napi::Error::new(napi::Status::GenericFailure, format!("libgit2 error: {e}")),
      Error::Napi(e) => e,
      Error::Utf8Error(e) => napi::Error::new(napi::Status::GenericFailure, format!("utf8 error: {e}")),
      Error::InvalidTime => napi::Error::new(napi::Status::GenericFailure, format!("{value}")),
      Error::SignatureNotFound => napi::Error::new(napi::Status::GenericFailure, format!("{value}")),
      Error::InvalidSignature(_) => napi::Error::new(napi::Status::InvalidArg, format!("{value}")),
    }
  }
}

impl From<Error> for napi::JsError {
  fn from(value: Error) -> Self {
    napi::JsError::from(napi::Error::from(value))
  }
}
