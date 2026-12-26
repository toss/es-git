use crate::options::{invalid_arg, is_abort_signal};
use crate::util::catch_panic;
use napi::bindgen_prelude::{
  AbortSignal as NapiAbortSignal, AsyncTask as NapiAsyncTask, FnArgs, FromNapiValue, Function, FunctionCallContext,
  JsObjectValue, Object, ObjectRef, PromiseRaw, ToNapiValue, Unknown,
};
use napi::{sys, Env, Error, JsValue, Result, Status, Task};
use std::cell::{Cell, RefCell};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const ABORT_EVENT: &str = "abort";
/// Property of the relay object that holds the user's signal.
const SIGNAL_PROPERTY: &str = "signal";

thread_local! {
  /// Whether a checkout on this thread was stopped by its notify callback.
  static CHECKOUT_STOPPED: Cell<bool> = const { Cell::new(false) };
  /// The flag of the task this thread is computing.
  static CURRENT: RefCell<Option<AbortFlag>> = const { RefCell::new(None) };
}

/// Whether the signal of a task is aborted, readable from any thread without waiting for JavaScript.
#[derive(Clone, Default)]
pub(crate) struct AbortFlag(Arc<AbortState>);

#[derive(Default)]
struct AbortState {
  aborted: AtomicBool,
  started: AtomicBool,
  stopped: AtomicBool,
}

impl AbortFlag {
  /// The flag of the task this thread is computing, or `None` if the task has no signal.
  pub(crate) fn current() -> Option<Self> {
    CURRENT.with_borrow(Clone::clone)
  }

  pub(crate) fn is_set(&self) -> bool {
    self.0.aborted.load(Ordering::Acquire)
  }

  /// Whether the work has to stop here. A caller that gets `true` must fail the call.
  pub(crate) fn stops(&self) -> bool {
    let stops = self.is_set();
    if stops {
      self.0.stopped.store(true, Ordering::Release);
    }
    stops
  }

  /// Whether [`Self::stops`] has stopped the work.
  pub(crate) fn has_stopped(&self) -> bool {
    self.0.stopped.load(Ordering::Acquire)
  }

  /// Takes back what [`Self::stops`] recorded, for a task that fails with an error of its own after all.
  pub(crate) fn clear_stopped(&self) {
    self.0.stopped.store(false, Ordering::Release);
  }

  /// Whether the abort, and not another error, is why the task failed. One that never started was cancelled in the queue.
  fn is_cause_of_failure(&self) -> bool {
    self.has_stopped() || !self.0.started.load(Ordering::Acquire)
  }

  pub(crate) fn set(&self) {
    self.0.aborted.store(true, Ordering::Release);
  }

  /// Runs `f` with this flag as the current one.
  pub(crate) fn scope<T>(&self, f: impl FnOnce() -> T) -> T {
    struct Reset;
    impl Drop for Reset {
      fn drop(&mut self) {
        CURRENT.set(None);
      }
    }
    self.0.started.store(true, Ordering::Release);
    CURRENT.set(Some(self.clone()));
    let _reset = Reset;
    f()
  }
}

/// Fails if the signal of the task this thread is computing is aborted. JavaScript sees the signal's `reason`
/// in place of this error, so a caller that gets it must fail the call.
pub(crate) fn check_aborted() -> std::result::Result<(), git2::Error> {
  match AbortFlag::current() {
    Some(flag) if flag.stops() => Err(aborted()),
    _ => Ok(()),
  }
}

fn aborted() -> git2::Error {
  git2::Error::new(
    git2::ErrorCode::User,
    git2::ErrorClass::Callback,
    "the operation was aborted",
  )
}

/// Lets the signal of the current task stop the checkout until it starts to write files. libgit2 offers no way to
/// stop it later. The call that checks out must run in [`stoppable`].
///
/// This takes the only notify callback of the checkout. One that needs its own returns [`may_continue_checkout`].
pub(crate) fn stop_checkout_when_aborted(checkout: &mut git2::build::CheckoutBuilder<'_>) {
  if AbortFlag::current().is_none() {
    return;
  }
  checkout
    .notify_on(git2::CheckoutNotificationType::UPDATED)
    .notify(|_, _, _, _, _| may_continue_checkout());
}

/// What a notify callback returns to stop its checkout once the signal of the current task is aborted.
pub(crate) fn may_continue_checkout() -> bool {
  let stops = check_aborted().is_err();
  if stops {
    CHECKOUT_STOPPED.set(true);
  }
  !stops
}

/// Raises a panic of a checkout callback, which git2 keeps while it reports success, with a null repository after a
/// clone. On Windows it panics itself for a path that is not valid UTF-8.
fn raise_kept_panic() {
  // git2 raises the panic it keeps when any call fails, and an empty string is never an object id.
  drop(git2::Oid::from_str(""));
}

struct Stop;

/// Makes libgit2 stop from a callback that git2 gives no way to fail. The libgit2 call must run in [`stoppable`].
///
/// git2 catches the panic, fails the libgit2 call with it, and raises it again once that call has returned.
pub(crate) fn stop_from_callback() -> ! {
  resume_unwind(Box::new(Stop))
}

/// Runs a libgit2 call whose callbacks may use [`stop_from_callback`], or that has a checkout stopped by
/// [`may_continue_checkout`].
pub(crate) fn stoppable<T>(
  call: impl FnOnce() -> std::result::Result<T, git2::Error>,
) -> std::result::Result<T, git2::Error> {
  CHECKOUT_STOPPED.set(false);
  let call = || {
    let result = call();
    raise_kept_panic();
    result
  };
  match catch_unwind(AssertUnwindSafe(call)) {
    // git2 takes the positive number a stopped checkout returns for success, with a null repository after a clone.
    // Dropping that is fine, using it is not.
    Ok(_) if CHECKOUT_STOPPED.take() => Err(aborted()),
    Ok(result) => result,
    Err(payload) if payload.is::<Stop>() => Err(aborted()),
    Err(payload) => resume_unwind(payload),
  }
}

/// An `AbortSignal` argument. Use it with [`AsyncTask`] in place of the napi-rs types of the same names,
/// which ignore a signal that is already aborted or was used before, and overwrite its `onabort`.
///
/// Valid only until the native call it was passed to returns.
pub struct AbortSignal(sys::napi_value);

impl FromNapiValue for AbortSignal {
  unsafe fn from_napi_value(env: sys::napi_env, value: sys::napi_value) -> Result<Self> {
    if !is_abort_signal(&unsafe { Unknown::from_napi_value(env, value) }?)? {
      return Err(invalid_arg(
        "expected an AbortSignal as the last argument; any options go in the argument before it",
      ));
    }
    Ok(Self(value))
  }
}

/// Return value of an async function that takes an optional [`AbortSignal`].
///
/// An error that shows before the task starts, such as a closed repository, rejects first. Once the signal is aborted, a
/// task that has not started never does, and a running one stops at the next point that calls [`check_aborted`] or
/// asks [`AbortFlag::stops`]. If that is why the task failed, the promise rejects with the signal's `reason`. Any other
/// error stays as it is, and a task that finishes all the same resolves as usual.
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
      let task = AbortableTask { task, abort: None };
      return unsafe { ToNapiValue::to_napi_value(raw_env, NapiAsyncTask::new(task)) };
    };
    let flag = AbortFlag::default();
    let (relay, napi_signal) = relay_abort(&env, signal, flag.clone())?;
    let task = AbortableTask {
      task,
      abort: Some((flag.clone(), relay.create_ref()?)),
    };
    let promise = unsafe { ToNapiValue::to_napi_value(raw_env, NapiAsyncTask::with_signal(task, napi_signal)) }?;
    reject_with_reason(&env, promise, relay, flag)
  }
}

/// Listen to `signal` with an object of our own, which napi-rs takes for the signal and sets `onabort` on.
fn relay_abort<'env>(env: &'env Env, signal: Object, flag: AbortFlag) -> Result<(Object<'env>, NapiAbortSignal)> {
  let mut relay = Object::new(env)?;
  let napi_signal = unsafe { NapiAbortSignal::from_napi_value(env.raw(), relay.raw()) }?;
  // An event listener may be an object; its `handleEvent` is then called with the object as `this`.
  let handle_event = env.create_function_from_closure::<(), (), _>("handleEvent", move |ctx| {
    flag.set();
    let relay: Object = ctx.this()?;
    // The napi-rs handler cancels the task if it is still queued.
    relay
      .get_named_property::<Function<(), Unknown>>("onabort")?
      .apply(relay, ())?;
    Ok(())
  })?;
  relay.set_named_property("handleEvent", handle_event)?;
  relay.set_named_property(SIGNAL_PROPERTY, signal)?;
  call_listener_method(signal, "addEventListener", relay)?;
  Ok((relay, napi_signal))
}

/// The promise to hand out for `promise`, which rejects with the `reason` of the signal when that made the task fail.
///
/// The reason goes from JavaScript to JavaScript because a napi-rs error cannot carry a primitive.
fn reject_with_reason(env: &Env, promise: sys::napi_value, relay: Object, flag: AbortFlag) -> Result<sys::napi_value> {
  let on_rejected =
    env.create_function_from_closure::<Unknown, PromiseRaw<()>, _>("onRejected", move |ctx: FunctionCallContext| {
      let relay: Object = ctx.this()?;
      let signal: Object = relay.get_named_property(SIGNAL_PROPERTY)?;
      let reason: Unknown = match flag.is_set() && flag.is_cause_of_failure() {
        true => signal.get_named_property("reason")?,
        false => ctx.first_arg()?,
      };
      PromiseRaw::reject(ctx.env, reason)
    })?;
  let on_rejected = on_rejected.bind(relay)?;
  let promise = unsafe { Object::from_napi_value(env.raw(), promise) }?;
  let handled = promise
    .get_named_property::<Function<Function<Unknown, PromiseRaw<()>>, Unknown>>("catch")?
    .apply(promise, on_rejected)?;
  Ok(handled.raw())
}

fn call_listener_method(signal: Object, method: &str, relay: Object) -> Result<()> {
  signal
    .get_named_property::<Function<FnArgs<(&str, Object)>, Unknown>>(method)?
    .apply(signal, (ABORT_EVENT, relay).into())?;
  Ok(())
}

/// Runs `task` with its flag as the current one, and stops listening to the signal once it has settled.
pub struct AbortableTask<T> {
  task: T,
  abort: Option<(AbortFlag, ObjectRef)>,
}

impl<T: Task> Task for AbortableTask<T> {
  type Output = T::Output;
  type JsValue = T::JsValue;

  fn compute(&mut self) -> Result<Self::Output> {
    let Self { task, abort } = self;
    catch_panic(|| match abort {
      Some((flag, _)) => flag.scope(|| {
        check_aborted().map_err(|e| Error::new(Status::Cancelled, e.message()))?;
        task.compute()
      }),
      None => task.compute(),
    })
  }

  fn resolve(&mut self, env: Env, output: Self::Output) -> Result<Self::JsValue> {
    self.task.resolve(env, output)
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    self.task.reject(env, err)
  }

  fn finally(self, env: Env) -> Result<()> {
    if let Some((_, relay_ref)) = self.abort {
      let relay = relay_ref.get_value(&env)?;
      relay_ref.unref(&env)?;
      call_listener_method(relay.get_named_property(SIGNAL_PROPERTY)?, "removeEventListener", relay)?;
    }
    self.task.finally(env)
  }
}

#[cfg(test)]
mod tests {
  use super::stoppable;
  use std::panic::{catch_unwind, AssertUnwindSafe};

  #[test]
  fn a_panic_in_a_checkout_callback_is_not_a_success() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("es-git-checkout-panic-{}", std::process::id()));
    let repo = git2::Repository::init(&dir)?;
    let mut tree = repo.treebuilder(None)?;
    tree.insert("file", repo.blob(b"content")?, git2::FileMode::Blob.into())?;
    let tree = repo.find_object(tree.write()?, None)?;
    let mut checkout = git2::build::CheckoutBuilder::new();
    checkout
      .notify_on(git2::CheckoutNotificationType::UPDATED)
      .notify(|_, _, _, _, _| std::panic::resume_unwind(Box::new("broken")));

    let outcome = catch_unwind(AssertUnwindSafe(|| {
      stoppable(|| repo.checkout_tree(&tree, Some(&mut checkout)))
    }));

    let payload = outcome.err().and_then(|x| x.downcast::<&str>().ok());
    assert_eq!(payload.as_deref(), Some(&"broken"));
    std::fs::remove_dir_all(&dir)?;
    Ok(())
  }
}
