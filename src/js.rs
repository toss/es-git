use crate::abort::{check_aborted, AbortFlag};
use napi::bindgen_prelude::{
  CallbackContext, Env, FnArgs, FromNapiValue, Function, FunctionRef, JsObjectValue, JsValuesTupleIntoVec, Object,
  PromiseRaw, ToNapiValue, TypeName, Unknown, NAPI_AUTO_LENGTH,
};
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi::{check_status, sys, Error, JsValue, Status, ValueType};
use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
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

/// How often a thread waiting on a callback checks whether its task was aborted, and whether the
/// JavaScript environment has gone away, since a call queued during teardown never runs.
const CALLBACK_ABORT_POLL: Duration = Duration::from_millis(100);

thread_local! {
  static EXITING: RefCell<Option<Arc<AtomicBool>>> = const { RefCell::new(None) };
}

/// Flag that turns `true` when the current JavaScript environment emits `exit`.
///
/// `process.exit()` joins the libuv threads without running any native cleanup, so a thread waiting
/// on a callback has no other way to learn that no answer will come.
/// The listener goes first because one that calls `process.exit()` again skips those after it.
fn exiting_flag(env: &Env) -> napi::Result<Arc<AtomicBool>> {
  if let Some(flag) = EXITING.with_borrow(Option::clone) {
    return Ok(flag);
  }
  let flag = Arc::new(AtomicBool::new(false));
  let on_exit = {
    let flag = flag.clone();
    env.create_function_from_closure::<(), (), _>("onExit", move |_| {
      flag.store(true, Ordering::Release);
      Ok(())
    })?
  };
  let process: Object = env.get_global()?.get_named_property("process")?;
  process
    .get_named_property::<Function<FnArgs<(&str, Function<(), ()>)>, Unknown>>("prependOnceListener")?
    .apply(process, ("exit", on_exit).into())?;
  EXITING.set(Some(flag.clone()));
  Ok(flag)
}

/// Whether JavaScript can still run. It cannot while a terminated Worker waits for its pending work.
fn can_run_js(env: &Env) -> bool {
  Object::new(env)
    .and_then(|mut object| object.set_named_property("alive", true))
    .is_ok()
}

/// The answer of an [`AwaitedCallback`], read from what the JavaScript function returned or its
/// promise resolved to.
pub trait AwaitedAnswer: Sized + Send + 'static {
  /// Name of the callback in error messages, such as `credential callback`.
  const CALLBACK_NAME: &'static str;

  /// Read the answer on the JavaScript thread. The error is the message the git operation fails with,
  /// so it must not quote values that may hold secrets.
  fn from_js(value: Unknown) -> std::result::Result<Self, String>;
}

type Answer<T> = std::result::Result<T, String>;

/// A request sent from a libgit2 worker thread to the JavaScript thread.
pub enum AwaitedRequest<Args, T> {
  Call {
    args: Args,
    sender: mpsc::Sender<Answer<T>>,
    abort: Option<AbortFlag>,
  },
  /// Sets the flag if JavaScript can no longer run.
  Probe { stopped: Arc<AtomicBool> },
}

/// A JavaScript function that a libgit2 worker thread calls and waits on, for callbacks whose answer
/// decides how the git operation goes on. The function may answer with a value or a promise.
///
/// The threadsafe function wraps a no-op; the user's function is called by our own callback instead,
/// so that whatever it throws (including non-`Error` values) is caught and turned into an answer.
pub struct AwaitedCallback<Args: 'static, T: 'static> {
  tsfn: Arc<ThreadsafeFunction<AwaitedRequest<Args, T>, (), (), Status, false, true>>,
  exiting: Arc<AtomicBool>,
}

impl<Args, T> Clone for AwaitedCallback<Args, T> {
  fn clone(&self) -> Self {
    Self {
      tsfn: self.tsfn.clone(),
      exiting: self.exiting.clone(),
    }
  }
}

impl<Args, T> TypeName for AwaitedCallback<Args, T> {
  fn type_name() -> &'static str {
    "Function"
  }

  fn value_type() -> ValueType {
    ValueType::Function
  }
}

impl<Args, T> FromNapiValue for AwaitedCallback<Args, T>
where
  Args: ToNapiValue + JsValuesTupleIntoVec + Send + 'static,
  T: AwaitedAnswer,
{
  unsafe fn from_napi_value(env: napi::sys::napi_env, napi_val: napi::sys::napi_value) -> napi::Result<Self> {
    let user_fn = unsafe { FunctionRef::<Args, Unknown>::from_napi_value(env, napi_val) }?;
    let env = Env::from_raw(env);
    let exiting = exiting_flag(&env)?;
    let noop = env.create_function_from_closure::<(), (), _>(T::CALLBACK_NAME, |_| Ok(()))?;
    let tsfn = noop
      .build_threadsafe_function::<AwaitedRequest<Args, T>>()
      .callee_handled::<false>()
      .weak::<true>()
      .build_callback(move |ctx| {
        match ctx.value {
          // Nobody waits for the answer of an aborted task.
          AwaitedRequest::Call { abort: Some(flag), .. } if flag.is_set() => {}
          AwaitedRequest::Call { args, sender, .. } => call_and_reply(&ctx.env, &user_fn, args, sender),
          AwaitedRequest::Probe { stopped } => stopped.store(!can_run_js(&ctx.env), Ordering::Release),
        }
        Ok(())
      })?;
    Ok(Self {
      tsfn: Arc::new(tsfn),
      exiting,
    })
  }
}

impl<Args: Send + 'static, T: AwaitedAnswer> AwaitedCallback<Args, T> {
  /// Call the JavaScript function and block until it answers or the signal of the running task is aborted.
  ///
  /// Must run on a libuv worker thread executing the git operation, never on the JavaScript thread,
  /// so that blocking here leaves the JavaScript thread free to run the function and settle its promise.
  pub fn call_blocking(&self, args: Args) -> Answer<T> {
    let name = T::CALLBACK_NAME;
    let aborted = || check_aborted().map_err(|e| e.message().to_string());
    aborted()?;
    let (sender, receiver) = mpsc::channel::<Answer<T>>();
    let request = AwaitedRequest::Call {
      args,
      sender,
      abort: AbortFlag::current(),
    };
    let status = self.tsfn.call(request, ThreadsafeFunctionCallMode::NonBlocking);
    if status != Status::Ok {
      return Err(format!("failed to call the {name}: {status}"));
    }
    let stopped = Arc::new(AtomicBool::new(false));
    loop {
      match receiver.recv_timeout(CALLBACK_ABORT_POLL) {
        Ok(Err(thrown)) => return Err(thrown),
        Ok(answer) => {
          aborted()?;
          return answer;
        }
        Err(RecvTimeoutError::Disconnected) => {
          aborted()?;
          return Err(format!("{name} did not answer"));
        }
        Err(RecvTimeoutError::Timeout) => {}
      }
      aborted()?;
      let probe = AwaitedRequest::Probe {
        stopped: stopped.clone(),
      };
      if self.tsfn.aborted()
        || self.exiting.load(Ordering::Acquire)
        || stopped.load(Ordering::Acquire)
        || self.tsfn.call(probe, ThreadsafeFunctionCallMode::NonBlocking) != Status::Ok
      {
        return Err(format!("{name} was released before it answered"));
      }
    }
  }
}

/// A JavaScript callback a worker thread can call and wait for, learning what
/// it threw.
///
/// napi-rs keeps a thrown value by reference, which Node-API before version 10
/// only allows for objects and functions, and later turns any non-`Error` into
/// a new `Error`. So the function is wrapped to rethrow anything that is not an
/// `Error` as an `Error` whose message is the value as a string and whose
/// `cause` is the value; an `Error` passes through unchanged. A value whose chain
/// of `cause` never ends or changes between reads becomes an `Error` with the
/// same message and no `cause`.
///
/// If the function returns a promise, the worker thread waits for it too, and a
/// rejection counts as a throw. Any other returned value is ignored.
pub struct WaitableCallback<Args: 'static + JsValuesTupleIntoVec> {
  callback: Arc<ThreadsafeFunction<Args, Unknown<'static>, Args, Status, false, true>>,
  /// Sets the flag it is called with if JavaScript can no longer run.
  probe: Arc<ThreadsafeFunction<Arc<AtomicBool>, (), (), Status, false, true>>,
  exiting: Arc<AtomicBool>,
}

enum CallState {
  Running,
  AwaitingPromise,
  Settled(Option<Error>),
  /// The worker thread stopped waiting.
  Abandoned,
}

/// Where the JavaScript thread leaves the outcome of one call for the worker thread.
///
/// An `Error` may only be released on the JavaScript thread, so one that arrives after the worker thread stopped
/// waiting is dropped by `settle()`, which a channel would leave to the worker thread.
struct PendingCall {
  state: Mutex<CallState>,
  settled: Condvar,
}

impl PendingCall {
  fn new() -> Self {
    Self {
      state: Mutex::new(CallState::Running),
      settled: Condvar::new(),
    }
  }

  fn lock(&self) -> MutexGuard<'_, CallState> {
    self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
  }

  /// Must run on the JavaScript thread.
  fn settle(&self, thrown: Option<Error>) {
    let mut state = self.lock();
    if !matches!(*state, CallState::Abandoned) {
      *state = CallState::Settled(thrown);
      self.settled.notify_one();
    }
  }

  /// Settles the call with what the function returned or threw, or without an error if its promise rejects while
  /// `abort` is set. Must run on the JavaScript thread.
  fn settle_with(self: Arc<Self>, env: &Env, result: napi::Result<Unknown>, abort: Option<AbortFlag>) {
    let returned = match result {
      Ok(returned) => returned,
      Err(thrown) => return self.settle(Some(thrown)),
    };
    if !matches!(returned.is_promise(), Ok(true)) {
      return self.settle(None);
    }
    *self.lock() = CallState::AwaitingPromise;
    let call = self.clone();
    let chained = when_settled(returned, move |outcome| {
      let is_aborted = abort.as_ref().is_some_and(AbortFlag::is_set);
      let rejection = outcome.err().filter(|_| !is_aborted);
      call.settle(rejection.map(rejection_as_error));
    });
    if let Err(e) = chained {
      self.settle(Some(e));
    }
    clear_pending_exception(env.raw());
  }
}

/// The error of a function that threw `reason`, for a promise that rejected with it.
fn rejection_as_error(reason: Unknown) -> Error {
  let env = reason.value().env;
  let error = unsafe { Unknown::from_napi_value(env, as_error(env, reason.raw())) };
  let error = error.map_or_else(|e| e, Error::from);
  clear_pending_exception(env);
  error
}

impl<Args> WaitableCallback<Args>
where
  Args: 'static + Send + JsValuesTupleIntoVec,
{
  /// Calls the function and blocks until it has run and the promise it may
  /// return has settled. Returns the error it threw or rejected with, if any, or
  /// an error if the JavaScript environment is gone, so that the operation stops.
  ///
  /// Once `abort` is set, a promise is no longer waited for, a rejection of it is
  /// dropped, and the result is `None`: the caller has to check the flag itself.
  ///
  /// Must not be called on the JavaScript thread: it would wait on itself.
  pub(crate) fn invoke_and_wait(&self, args: Args, abort: Option<&AbortFlag>) -> Option<Error> {
    let call = Arc::new(PendingCall::new());
    let status = self
      .callback
      .call_with_return_value(args, ThreadsafeFunctionCallMode::NonBlocking, {
        let call = call.clone();
        let abort = abort.cloned();
        move |result, env| {
          call.settle_with(&env, result, abort);
          Ok(())
        }
      });
    if status != Status::Ok {
      return Some(Error::from_status(status));
    }
    let stopped = Arc::new(AtomicBool::new(false));
    let mut state = call.lock();
    loop {
      if let CallState::Settled(thrown) = &mut *state {
        return thrown.take();
      }
      let (woken, timeout) = call
        .settled
        .wait_timeout(state, CALLBACK_ABORT_POLL)
        .unwrap_or_else(|poisoned| poisoned.into_inner());
      state = woken;
      if !timeout.timed_out() || matches!(*state, CallState::Settled(_)) {
        continue;
      }
      let awaits_promise = matches!(*state, CallState::AwaitingPromise);
      if awaits_promise && abort.is_some_and(AbortFlag::is_set) {
        *state = CallState::Abandoned;
        return None;
      }
      // Nobody else holds the call once the function could not run or its promise was garbage collected.
      let is_forgotten = Arc::strong_count(&call) == 1;
      if is_forgotten || self.is_env_gone() || (awaits_promise && !self.probe(&stopped)) {
        *state = CallState::Abandoned;
        return Some(Error::from_reason(match awaits_promise {
          true => "the promise returned by the callback can no longer settle",
          false => "the JavaScript environment exited before the callback ran",
        }));
      }
    }
  }

  fn is_env_gone(&self) -> bool {
    self.callback.aborted() || self.exiting.load(Ordering::Acquire)
  }

  /// Asks the JavaScript thread to set `stopped` if it can no longer run JavaScript. Returns `false` if it already did.
  fn probe(&self, stopped: &Arc<AtomicBool>) -> bool {
    !stopped.load(Ordering::Acquire)
      && self
        .probe
        .call(stopped.clone(), ThreadsafeFunctionCallMode::NonBlocking)
        == Status::Ok
  }
}

/// Call the user's function and send its answer back, waiting for it first if it is a promise.
///
/// Runs on the JavaScript thread. Never fails: every outcome, including a thrown value, is sent as an answer.
fn call_and_reply<Args, T>(env: &Env, user_fn: &FunctionRef<Args, Unknown>, args: Args, sender: mpsc::Sender<Answer<T>>)
where
  Args: ToNapiValue + JsValuesTupleIntoVec,
  T: AwaitedAnswer,
{
  match call_catching::<Args, T>(env, user_fn, args) {
    Ok(value) => reply(value, sender),
    Err(answer) => send_answer(&sender, Err(answer)),
  }
  // Reading the returned value runs user code (getters) that may throw; the answer already carries
  // the failure.
  clear_pending_exception(env.raw());
}

fn call_catching<'env, Args, T>(
  env: &'env Env,
  user_fn: &FunctionRef<Args, Unknown>,
  args: Args,
) -> std::result::Result<Unknown<'env>, String>
where
  Args: ToNapiValue + JsValuesTupleIntoVec,
  T: AwaitedAnswer,
{
  let name = T::CALLBACK_NAME;
  let failed = |e: Error| format!("failed to call the {name}: {}", e.reason);
  let func = user_fn.borrow_back(env).map_err(failed)?;
  let raw_env = env.raw();
  let raw_args = unsafe { Args::to_napi_value(raw_env, args) }.map_err(failed)?;
  let mut this = std::ptr::null_mut();
  let mut ret = std::ptr::null_mut();
  let status = unsafe {
    napi::sys::napi_get_undefined(raw_env, &mut this);
    napi::sys::napi_call_function(raw_env, this, func.raw(), 1, [raw_args].as_ptr(), &mut ret)
  };
  if status == napi::sys::Status::napi_pending_exception {
    let mut exception = std::ptr::null_mut();
    unsafe { napi::sys::napi_get_and_clear_last_exception(raw_env, &mut exception) };
    let thrown = unsafe { Unknown::from_napi_value(raw_env, exception) }.map_err(failed)?;
    return Err(format!("{name} threw: {}", describe_js_value(thrown)));
  }
  if status != napi::sys::Status::napi_ok {
    return Err(failed(Error::from_status(Status::from(status))));
  }
  unsafe { Unknown::from_napi_value(raw_env, ret) }.map_err(failed)
}

/// Turn the function's return value into an answer, waiting for it first if it is a promise.
///
/// Runs on the JavaScript thread.
fn reply<T: AwaitedAnswer>(value: Unknown, sender: mpsc::Sender<Answer<T>>) {
  let name = T::CALLBACK_NAME;
  if !matches!(value.is_promise(), Ok(true)) {
    send_answer(&sender, T::from_js(value));
    return;
  }
  let on_settled = sender.clone();
  let chained = when_settled(value, move |outcome| {
    let answer = match outcome {
      Ok(value) => T::from_js(value),
      Err(reason) => Err(format!("{name} rejected: {}", describe_js_value(reason))),
    };
    send_answer(&on_settled, answer);
  });
  if let Err(e) = chained {
    send_answer(&sender, Err(format!("failed to wait for the {name}: {}", e.reason)));
  }
}

/// Calls `on_settled` on the JavaScript thread with what `promise` resolves to, or with the reason it rejects with.
/// Its rejection counts as handled.
fn when_settled(
  promise: Unknown,
  on_settled: impl Fn(std::result::Result<Unknown, Unknown>) + Clone + 'static,
) -> napi::Result<()> {
  let on_rejected = on_settled.clone();
  PromiseRaw::<Unknown>::new(promise.value().env, promise.raw())
    .then(move |ctx| {
      on_settled(Ok(ctx.value));
      Ok(())
    })?
    .catch(move |ctx: CallbackContext<Unknown>| {
      on_rejected(Err(ctx.value));
      Ok(())
    })?;
  Ok(())
}

fn send_answer<T>(sender: &mpsc::Sender<Answer<T>>, answer: Answer<T>) {
  #[expect(
    clippy::let_underscore_must_use,
    reason = "sending fails only when the worker thread stopped waiting, and then nobody needs the answer"
  )]
  let _ = sender.send(answer);
}

fn describe_js_value(value: Unknown) -> String {
  let raw_env = value.value().env;
  // Coercion runs user code (`toString()`) and throws for values such as symbols.
  value
    .coerce_to_string()
    .and_then(|x| x.into_utf8())
    .and_then(|x| x.into_owned())
    .unwrap_or_else(|_| {
      clear_pending_exception(raw_env);
      "unknown error".to_string()
    })
}

/// Drop an exception left by a failed conversion, so it does not escape to the threadsafe function
/// dispatcher, which treats it as fatal.
fn clear_pending_exception(raw_env: napi::sys::napi_env) {
  let mut pending = false;
  unsafe { napi::sys::napi_is_exception_pending(raw_env, &mut pending) };
  if pending {
    let mut exception = std::ptr::null_mut();
    unsafe { napi::sys::napi_get_and_clear_last_exception(raw_env, &mut exception) };
  }
}

impl<Args: 'static + JsValuesTupleIntoVec> Clone for WaitableCallback<Args> {
  fn clone(&self) -> Self {
    Self {
      callback: self.callback.clone(),
      probe: self.probe.clone(),
      exiting: self.exiting.clone(),
    }
  }
}

impl<Args> FromNapiValue for WaitableCallback<Args>
where
  Args: 'static + JsValuesTupleIntoVec,
{
  unsafe fn from_napi_value(env: sys::napi_env, napi_val: sys::napi_value) -> napi::Result<Self> {
    let wrapped = unsafe { wrap_rethrowing_as_error(env, napi_val)? };
    let callback = unsafe { FromNapiValue::from_napi_value(env, wrapped)? };
    let env = Env::from_raw(env);
    let probe = env
      .create_function_from_closure::<(), (), _>("probe", |_| Ok(()))?
      .build_threadsafe_function::<Arc<AtomicBool>>()
      .callee_handled::<false>()
      .weak::<true>()
      .build_callback(|ctx| {
        ctx.value.store(!can_run_js(&ctx.env), Ordering::Release);
        Ok(())
      })?;
    Ok(Self {
      callback,
      probe: Arc::new(probe),
      exiting: exiting_flag(&env)?,
    })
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
  let keeps_cause = unsafe { has_finite_causes(env, thrown) };
  if is_error && keeps_cause {
    return thrown;
  }
  let mut text = thrown;
  let mut message = ptr::null_mut();
  let mut error = ptr::null_mut();
  unsafe {
    if is_error && sys::napi_get_named_property(env, thrown, c"message".as_ptr(), &mut text) != sys::Status::napi_ok {
      clear_pending_exception(env);
      text = thrown;
    }
    if sys::napi_coerce_to_string(env, text, &mut message) != sys::Status::napi_ok {
      sys::napi_get_and_clear_last_exception(env, &mut message);
      sys::napi_create_string_utf8(
        env,
        c"callback threw a value that cannot be converted to a string".as_ptr(),
        NAPI_AUTO_LENGTH,
        &mut message,
      );
    }
    sys::napi_create_error(env, ptr::null_mut(), message, &mut error);
    if keeps_cause {
      sys::napi_set_named_property(env, error, c"cause".as_ptr(), thrown);
    }
  }
  error
}

/// Longest chain of `cause` that is handed to napi-rs, which recurses once for each.
const MAX_CAUSES: usize = 100;

/// Whether the chain of `cause` from `thrown` can be read and ends within `MAX_CAUSES`. One with a cycle does not end.
unsafe fn has_finite_causes(env: sys::napi_env, thrown: sys::napi_value) -> bool {
  let mut value = thrown;
  for _ in 0..=MAX_CAUSES {
    match unsafe { read_cause(env, value) } {
      Ok(Some(cause)) => value = cause,
      Ok(None) => return true,
      Err(_) => {
        clear_pending_exception(env);
        return false;
      }
    }
  }
  false
}

/// Returns the `cause` of `value`, if it is an object. Fails when a getter answers differently the second time, because
/// napi-rs reads it again.
unsafe fn read_cause(env: sys::napi_env, value: sys::napi_value) -> napi::Result<Option<sys::napi_value>> {
  if !unsafe { is_object(env, value) }? {
    return Ok(None);
  }
  let key = c"cause".as_ptr();
  let mut cause = ptr::null_mut();
  let mut cause_again = ptr::null_mut();
  check_status!(unsafe { sys::napi_get_named_property(env, value, key, &mut cause) })?;
  check_status!(unsafe { sys::napi_get_named_property(env, value, key, &mut cause_again) })?;
  if !unsafe { is_object(env, cause)? || is_object(env, cause_again)? } {
    return Ok(None);
  }
  let mut is_stable = false;
  check_status!(unsafe { sys::napi_strict_equals(env, cause, cause_again, &mut is_stable) })?;
  if !is_stable {
    return Err(Error::from_reason("`cause` changes between reads"));
  }
  Ok(Some(cause))
}

unsafe fn is_object(env: sys::napi_env, value: sys::napi_value) -> napi::Result<bool> {
  let mut value_type = sys::ValueType::napi_undefined;
  check_status!(unsafe { sys::napi_typeof(env, value, &mut value_type) })?;
  Ok(value_type == sys::ValueType::napi_object)
}
