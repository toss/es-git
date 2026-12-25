use napi::bindgen_prelude::{FromNapiValue, Function, JsValuesTupleIntoVec, NAPI_AUTO_LENGTH};
use napi::{check_status, sys, Env, Error, JsValue, Status, ValueType};
use std::ffi::CString;
use std::ptr;

/// Return values that libgit2 traversals act on.
pub(crate) const PROCEED: i32 = 0;
pub(crate) const SKIP: i32 = 1;
const ABORT: i32 = -1;

enum Failure {
  Thrown(sys::napi_value),
  Napi(Error),
}

enum Returned {
  Nothing,
  Boolean(bool),
  Number(f64),
  String(String),
  Other(ValueType),
}

/// Keeps the sign of a fraction, which a plain cast would turn into zero.
#[expect(clippy::cast_possible_truncation, reason = "a cast from f64 saturates")]
fn to_code(number: f64) -> i32 {
  if number < 0.0 {
    number.floor() as i32
  } else {
    number.ceil() as i32
  }
}

impl From<Error> for Failure {
  fn from(value: Error) -> Self {
    Self::Napi(value)
  }
}

/// A JavaScript function that libgit2 calls on the JavaScript thread during one
/// native method call.
///
/// Nothing may unwind or stay pending while libgit2 is on the stack, so what
/// goes wrong in the function is kept here. Pass the result of the libgit2 call
/// through `check()` to throw it.
///
/// Both the function and the thrown value are plain handles: use this only
/// within the native method that received the function.
pub(crate) struct SyncCallback {
  env: sys::napi_env,
  callback: sys::napi_value,
  failure: Option<Failure>,
  stopped: bool,
}

impl SyncCallback {
  pub(crate) fn new<Args: JsValuesTupleIntoVec, Return>(env: Env, callback: &Function<'_, Args, Return>) -> Self
  where
    Return: FromNapiValue,
  {
    Self {
      env: env.raw(),
      callback: callback.raw(),
      failure: None,
      stopped: false,
    }
  }

  /// Calls the function and returns what libgit2 expects from a traversal that
  /// can skip items: zero to proceed, positive to skip, negative to abort.
  ///
  /// The function may return nothing, a number, `'skip'` or `'stop'`. Anything
  /// else, like a throw, aborts and is reported by `check()`.
  pub(crate) fn call_for_number(&mut self, args: impl JsValuesTupleIntoVec) -> i32 {
    let result = self.try_call(args).and_then(|value| match self.classify(value)? {
      Returned::Nothing => Ok(PROCEED),
      Returned::Number(number) if !number.is_nan() => Ok(to_code(number)),
      Returned::String(text) if text == "skip" => Ok(SKIP),
      Returned::String(text) if text == "stop" => {
        self.stopped = true;
        Ok(ABORT)
      }
      other => Err(self.unexpected("nothing, a number, 'skip' or 'stop'", other)?),
    });
    self.record(result).unwrap_or(ABORT)
  }

  /// Calls the function and returns whether to continue, for traversals that
  /// have nothing to skip.
  ///
  /// The function may return nothing, a boolean or `'stop'`. Anything else, like
  /// a throw, stops and is reported by `check()`.
  pub(crate) fn call_for_continue(&mut self, args: impl JsValuesTupleIntoVec) -> bool {
    let result = self.try_call(args).and_then(|value| match self.classify(value)? {
      Returned::Nothing => Ok(true),
      Returned::Boolean(proceed) => Ok(proceed),
      Returned::String(text) if text == "stop" => Ok(false),
      other => Err(self.unexpected("nothing, a boolean or 'stop'", other)?),
    });
    self.record(result).unwrap_or(false)
  }

  /// Throws what went wrong in the function, if anything, ahead of the libgit2
  /// call's own result. The error libgit2 reports for `'stop'` is dropped.
  pub(crate) fn check(self, result: Result<(), git2::Error>) -> crate::Result<()> {
    match self.failure {
      Some(Failure::Thrown(value)) => {
        check_status!(unsafe { sys::napi_throw(self.env, value) })?;
        Err(Error::from_status(Status::PendingException).into())
      }
      Some(Failure::Napi(err)) => Err(err.into()),
      None if self.stopped => Ok(()),
      None => Ok(result?),
    }
  }

  fn record<T>(&mut self, result: Result<T, Failure>) -> Option<T> {
    result.map_err(|failure| self.failure = Some(failure)).ok()
  }

  fn try_call(&self, args: impl JsValuesTupleIntoVec) -> Result<sys::napi_value, Failure> {
    let args = args.into_vec(self.env)?;
    let mut receiver = ptr::null_mut();
    check_status!(unsafe { sys::napi_get_undefined(self.env, &mut receiver) })?;
    let mut returned = ptr::null_mut();
    let status = unsafe {
      sys::napi_call_function(
        self.env,
        receiver,
        self.callback,
        args.len(),
        args.as_ptr(),
        &mut returned,
      )
    };
    if status == sys::Status::napi_pending_exception {
      let mut thrown = ptr::null_mut();
      check_status!(unsafe { sys::napi_get_and_clear_last_exception(self.env, &mut thrown) })?;
      return Err(Failure::Thrown(thrown));
    }
    check_status!(status)?;
    Ok(returned)
  }

  fn classify(&self, value: sys::napi_value) -> Result<Returned, Failure> {
    let mut value_type = sys::ValueType::napi_undefined;
    check_status!(unsafe { sys::napi_typeof(self.env, value, &mut value_type) })?;
    Ok(match ValueType::from(value_type) {
      ValueType::Undefined | ValueType::Null => Returned::Nothing,
      ValueType::Boolean => Returned::Boolean(unsafe { bool::from_napi_value(self.env, value) }?),
      ValueType::Number => Returned::Number(unsafe { f64::from_napi_value(self.env, value) }?),
      ValueType::String => Returned::String(unsafe { String::from_napi_value(self.env, value) }?),
      other => Returned::Other(other),
    })
  }

  fn unexpected(&self, expected: &str, returned: Returned) -> Result<Failure, Error> {
    let returned = match returned {
      Returned::Nothing => "nothing".to_string(),
      Returned::Boolean(value) => value.to_string(),
      Returned::Number(value) => value.to_string(),
      Returned::String(value) => format!("{value:?}"),
      Returned::Other(value_type) => value_type.to_string().to_lowercase(),
    };
    self.type_error(&format!("callback must return {expected}, but returned {returned}"))
  }

  fn type_error(&self, message: &str) -> Result<Failure, Error> {
    let message = CString::new(message)?;
    let mut text = ptr::null_mut();
    let mut error = ptr::null_mut();
    check_status!(unsafe { sys::napi_create_string_utf8(self.env, message.as_ptr(), NAPI_AUTO_LENGTH, &mut text) })?;
    check_status!(unsafe { sys::napi_create_type_error(self.env, ptr::null_mut(), text, &mut error) })?;
    Ok(Failure::Thrown(error))
  }
}
