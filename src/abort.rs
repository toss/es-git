use crate::util::catch_panic;
use napi::bindgen_prelude::{
  AbortSignal as NapiAbortSignal, AsyncTask as NapiAsyncTask, FnArgs, FromNapiValue, Function, JsObjectValue, Object,
  ObjectRef, PromiseRaw, ToNapiValue, Unknown,
};
use napi::{sys, Env, Error, JsValue, Result, Task};

const ABORT_EVENT: &str = "abort";
/// Property of the relay object that holds the user's signal.
const SIGNAL_PROPERTY: &str = "signal";

/// An `AbortSignal` argument. Use it with [`AsyncTask`] in place of the napi-rs types of the same names,
/// which ignore a signal that is already aborted or was used before, and overwrite its `onabort`.
///
/// Valid only until the native call it was passed to returns.
pub struct AbortSignal(sys::napi_value);

impl FromNapiValue for AbortSignal {
  unsafe fn from_napi_value(env: sys::napi_env, value: sys::napi_value) -> Result<Self> {
    unsafe { Object::from_napi_value(env, value) }?;
    Ok(Self(value))
  }
}

/// Return value of an async function that takes an optional [`AbortSignal`].
///
/// If the signal is already aborted, the promise rejects with its `reason` and the task never starts. An error that
/// shows before the task starts, such as a closed repository, comes first.
pub struct AsyncTask<T: Task> {
  task: Result<T>,
  signal: Option<AbortSignal>,
}

impl<T: Task> AsyncTask<T> {
  pub fn with_optional_signal(task: T, signal: Option<AbortSignal>) -> Self {
    Self { task: Ok(task), signal }
  }

  /// Rejects the promise when there is no task to run.
  pub fn try_with_optional_signal(task: crate::Result<T>, signal: Option<AbortSignal>) -> Self {
    Self {
      task: task.map_err(Error::from),
      signal,
    }
  }
}

impl<T: Task + 'static> ToNapiValue for AsyncTask<T> {
  unsafe fn to_napi_value(raw_env: sys::napi_env, value: Self) -> Result<sys::napi_value> {
    let Self { task, signal } = value;
    let env = Env::from_raw(raw_env);
    let task = match task {
      Ok(task) => task,
      Err(err) => return Ok(PromiseRaw::<()>::reject(&env, err)?.raw()),
    };
    let signal = signal
      .map(|AbortSignal(signal)| unsafe { Object::from_napi_value(raw_env, signal) })
      .transpose()?;
    if let Some(signal) = signal {
      if signal.get_named_property::<bool>("aborted")? {
        let reason: Unknown = signal.get_named_property("reason")?;
        return Ok(PromiseRaw::<()>::reject(&env, reason)?.raw());
      }
    }
    let Some(signal) = signal else {
      let task = AbortableTask { task, relay: None };
      return unsafe { ToNapiValue::to_napi_value(raw_env, NapiAsyncTask::new(task)) };
    };
    let (relay, napi_signal) = relay_abort(&env, signal)?;
    let task = AbortableTask {
      task,
      relay: Some(relay),
    };
    unsafe { ToNapiValue::to_napi_value(raw_env, NapiAsyncTask::with_signal(task, napi_signal)) }
  }
}

/// Listen to `signal` with an object of our own, which napi-rs takes for the signal and sets `onabort` on.
fn relay_abort(env: &Env, signal: Object) -> Result<(ObjectRef, NapiAbortSignal)> {
  let mut relay = Object::new(env)?;
  let napi_signal = unsafe { NapiAbortSignal::from_napi_value(env.raw(), relay.raw()) }?;
  let on_abort: Unknown = relay.get_named_property("onabort")?;
  // An event listener may be an object; its `handleEvent` is then called with the object as `this`,
  // which is where the napi-rs handler looks up the task.
  relay.set_named_property("handleEvent", on_abort)?;
  relay.set_named_property(SIGNAL_PROPERTY, signal)?;
  call_listener_method(signal, "addEventListener", relay)?;
  Ok((relay.create_ref()?, napi_signal))
}

fn call_listener_method(signal: Object, method: &str, relay: Object) -> Result<()> {
  signal
    .get_named_property::<Function<FnArgs<(&str, Object)>, Unknown>>(method)?
    .apply(signal, (ABORT_EVENT, relay).into())?;
  Ok(())
}

/// Runs `task`, and stops listening to the signal once it has settled.
pub struct AbortableTask<T> {
  task: T,
  relay: Option<ObjectRef>,
}

impl<T: Task> Task for AbortableTask<T> {
  type Output = T::Output;
  type JsValue = T::JsValue;

  fn compute(&mut self) -> Result<Self::Output> {
    catch_panic(|| self.task.compute())
  }

  fn resolve(&mut self, env: Env, output: Self::Output) -> Result<Self::JsValue> {
    self.task.resolve(env, output)
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    self.task.reject(env, err)
  }

  fn finally(self, env: Env) -> Result<()> {
    if let Some(relay_ref) = self.relay {
      let relay = relay_ref.get_value(&env)?;
      relay_ref.unref(&env)?;
      call_listener_method(relay.get_named_property(SIGNAL_PROPERTY)?, "removeEventListener", relay)?;
    }
    self.task.finally(env)
  }
}
