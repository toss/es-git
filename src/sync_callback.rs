use napi::bindgen_prelude::{FromNapiValue, Function, JsValuesTupleIntoVec, NAPI_AUTO_LENGTH};
use napi::{check_status, sys, Env, Error, JsValue, Status, ValueType};
use std::ffi::CString;
use std::ptr;

/// Return value that makes libgit2 stop a traversal.
const ABORT: i32 = -1;

enum Failure {
  Thrown(sys::napi_value),
  Napi(Error),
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
    }
  }

  /// Calls the function and returns its integer result, or a negative number,
  /// which aborts the traversal, when it threw or did not return a number.
  pub(crate) fn call_for_number(&mut self, args: impl JsValuesTupleIntoVec) -> i32 {
    let result = self.try_call(args).and_then(|value| self.to_number(value));
    self.record(result).unwrap_or(ABORT)
  }

  /// Calls the function and returns whether to continue: `false` when it threw
  /// or returned anything but `true`.
  pub(crate) fn call_for_continue(&mut self, args: impl JsValuesTupleIntoVec) -> bool {
    let result = self.try_call(args);
    self
      .record(result)
      .is_some_and(|value| unsafe { bool::from_napi_value(self.env, value) }.unwrap_or(false))
  }

  /// Throws what went wrong in the function, if anything, ahead of the libgit2
  /// call's own result.
  pub(crate) fn check<T>(self, result: Result<T, git2::Error>) -> crate::Result<T> {
    match self.failure {
      Some(Failure::Thrown(value)) => {
        check_status!(unsafe { sys::napi_throw(self.env, value) })?;
        Err(Error::from_status(Status::PendingException).into())
      }
      Some(Failure::Napi(err)) => Err(err.into()),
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

  fn to_number(&self, value: sys::napi_value) -> Result<i32, Failure> {
    let mut value_type = sys::ValueType::napi_undefined;
    check_status!(unsafe { sys::napi_typeof(self.env, value, &mut value_type) })?;
    if value_type == sys::ValueType::napi_number {
      return Ok(unsafe { i32::from_napi_value(self.env, value) }?);
    }
    let returned = ValueType::from(value_type).to_string().to_lowercase();
    Err(self.type_error(&format!("callback must return a number, but returned {returned}"))?)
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
