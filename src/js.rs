use napi::bindgen_prelude::{FromNapiValue, JsValuesTupleIntoVec, NAPI_AUTO_LENGTH};
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi::{check_status, sys, Error, Status};
use std::ffi::c_void;
use std::ptr;
use std::sync::mpsc::{sync_channel, RecvTimeoutError};
use std::sync::Arc;
use std::time::Duration;

pub type JsCallback<Args = ()> = Arc<ThreadsafeFunction<Args, (), Args, Status, false, true>>;

pub trait JsCallbackExt<Args> {
  fn invoke(&self, args: Args) -> Result<(), Error>;
}

impl<Args> JsCallbackExt<Args> for JsCallback<Args>
where
  Args: 'static + Send + JsValuesTupleIntoVec,
{
  fn invoke(&self, args: Args) -> Result<(), Error> {
    let status = self.call(args, ThreadsafeFunctionCallMode::NonBlocking);
    if status != Status::Ok {
      return Err(Error::from_status(status));
    }
    Ok(())
  }
}

/// How often a thread waiting on a callback checks whether the JavaScript
/// environment has gone away, since a call queued during teardown never runs.
const CALLBACK_ABORT_POLL: Duration = Duration::from_millis(100);

/// A JavaScript callback a worker thread can call and wait for, learning what
/// it threw.
///
/// napi-rs keeps a thrown value by reference, which Node-API before version 10
/// only allows for objects and functions, and later turns any non-`Error` into
/// a new `Error`. So the function is wrapped to rethrow anything that is not an
/// `Error` as an `Error` whose message is the value as a string and whose
/// `cause` is the value; an `Error` passes through unchanged.
pub struct WaitableCallback<Args: 'static + JsValuesTupleIntoVec>(JsCallback<Args>);

impl<Args> WaitableCallback<Args>
where
  Args: 'static + Send + JsValuesTupleIntoVec,
{
  /// Calls the function and blocks until it has run. Returns the error it
  /// threw, if any.
  ///
  /// Must not be called on the JavaScript thread: it would wait on itself.
  pub fn invoke_and_wait(&self, args: Args) -> Option<Error> {
    let (sender, receiver) = sync_channel(1);
    let status = self
      .0
      .call_with_return_value(args, ThreadsafeFunctionCallMode::NonBlocking, move |result, _env| {
        #[expect(
          clippy::let_underscore_must_use,
          reason = "the receiver is gone only when the caller stopped waiting"
        )]
        let _ = sender.send(result.err());
        Ok(())
      });
    if status != Status::Ok {
      return None;
    }
    loop {
      match receiver.recv_timeout(CALLBACK_ABORT_POLL) {
        Ok(thrown) => return thrown,
        Err(RecvTimeoutError::Timeout) if !self.0.aborted() => continue,
        Err(_) => return None,
      }
    }
  }
}

impl<Args: 'static + JsValuesTupleIntoVec> Clone for WaitableCallback<Args> {
  fn clone(&self) -> Self {
    Self(self.0.clone())
  }
}

impl<Args> FromNapiValue for WaitableCallback<Args>
where
  Args: 'static + JsValuesTupleIntoVec,
{
  unsafe fn from_napi_value(env: sys::napi_env, napi_val: sys::napi_value) -> napi::Result<Self> {
    let wrapped = unsafe { wrap_rethrowing_as_error(env, napi_val)? };
    Ok(Self(unsafe { JsCallback::<Args>::from_napi_value(env, wrapped)? }))
  }
}

/// Largest argument count of a callback passed to `wrap_rethrowing_as_error`.
const MAX_CALLBACK_ARGS: usize = 4;

unsafe fn wrap_rethrowing_as_error(env: sys::napi_env, callback: sys::napi_value) -> napi::Result<sys::napi_value> {
  let mut value_type = sys::ValueType::napi_undefined;
  check_status!(unsafe { sys::napi_typeof(env, callback, &mut value_type) })?;
  if value_type != sys::ValueType::napi_function {
    return Err(Error::new(Status::FunctionExpected, "callback must be a function"));
  }
  let mut reference = ptr::null_mut();
  check_status!(unsafe { sys::napi_create_reference(env, callback, 1, &mut reference) })?;
  let mut wrapper = ptr::null_mut();
  check_status!(unsafe {
    sys::napi_create_function(
      env,
      ptr::null(),
      0,
      Some(call_rethrowing_as_error),
      reference.cast(),
      &mut wrapper,
    )
  })?;
  check_status!(unsafe {
    sys::napi_add_finalizer(
      env,
      wrapper,
      reference.cast(),
      Some(delete_reference),
      ptr::null_mut(),
      ptr::null_mut(),
    )
  })?;
  Ok(wrapper)
}

unsafe extern "C" fn delete_reference(env: sys::napi_env, data: *mut c_void, _hint: *mut c_void) {
  unsafe { sys::napi_delete_reference(env, data.cast()) };
}

unsafe extern "C" fn call_rethrowing_as_error(env: sys::napi_env, info: sys::napi_callback_info) -> sys::napi_value {
  let mut argc = MAX_CALLBACK_ARGS;
  let mut argv = [ptr::null_mut(); MAX_CALLBACK_ARGS];
  let mut reference: *mut c_void = ptr::null_mut();
  let mut callback = ptr::null_mut();
  let mut receiver = ptr::null_mut();
  let mut result = ptr::null_mut();
  unsafe {
    sys::napi_get_cb_info(env, info, &mut argc, argv.as_mut_ptr(), ptr::null_mut(), &mut reference);
    sys::napi_get_reference_value(env, reference.cast(), &mut callback);
    sys::napi_get_undefined(env, &mut receiver);
    let status = sys::napi_call_function(env, receiver, callback, argc, argv.as_ptr(), &mut result);
    if status == sys::Status::napi_pending_exception {
      let mut thrown = ptr::null_mut();
      sys::napi_get_and_clear_last_exception(env, &mut thrown);
      sys::napi_throw(env, as_error(env, thrown));
      return ptr::null_mut();
    }
  }
  result
}

unsafe fn as_error(env: sys::napi_env, thrown: sys::napi_value) -> sys::napi_value {
  let mut is_error = false;
  unsafe { sys::napi_is_error(env, thrown, &mut is_error) };
  if is_error {
    return thrown;
  }
  let mut message = ptr::null_mut();
  let mut error = ptr::null_mut();
  unsafe {
    if sys::napi_coerce_to_string(env, thrown, &mut message) != sys::Status::napi_ok {
      sys::napi_get_and_clear_last_exception(env, &mut message);
      sys::napi_create_string_utf8(
        env,
        c"callback threw a value that cannot be converted to a string".as_ptr(),
        NAPI_AUTO_LENGTH,
        &mut message,
      );
    }
    sys::napi_create_error(env, ptr::null_mut(), message, &mut error);
    sys::napi_set_named_property(env, error, c"cause".as_ptr(), thrown);
  }
  error
}
