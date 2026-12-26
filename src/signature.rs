use crate::util::reject_nul;
use napi::bindgen_prelude::{FromNapiValue, ToNapiValue};
use napi::sys;
use napi_derive::napi;
use std::ops::RangeInclusive;

/// libgit2 reads a stored offset back as `0` unless its hours are at most 14 and its minutes at most 59.
const MAX_OFFSET_MINUTES: f64 = (14 * 60 + 59) as f64;
const OFFSET_RANGE: RangeInclusive<f64> = -MAX_OFFSET_MINUTES..=MAX_OFFSET_MINUTES;
/// libgit2 writes the timestamp as an unsigned 32-bit integer.
const TIMESTAMP_RANGE: RangeInclusive<f64> = 0.0..=u32::MAX as f64;

#[napi(object)]
#[derive(Clone)]
/// A signature read from the repository: who performed an action and when.
///
/// It can be passed as a `SignaturePayload` to write another object with the same time and offset.
/// This throws for the rare signature that libgit2 can read but not write, such as one with an empty email.
pub struct Signature {
  /// Name on the signature.
  pub name: String,
  /// Email on the signature.
  pub email: String,
  /// Seconds since the Unix epoch (UTC).
  pub timestamp: i64,
  /// Timezone offset in minutes east of UTC, e.g. `540` for `+09:00` and `-300` for `-05:00`.
  pub offset: i32,
}

impl<'a> TryFrom<git2::Signature<'a>> for Signature {
  type Error = crate::Error;

  fn try_from(value: git2::Signature<'a>) -> Result<Self, Self::Error> {
    let name = std::str::from_utf8(value.name_bytes())?.to_string();
    let email = std::str::from_utf8(value.email_bytes())?.to_string();
    let timestamp = value.when().seconds();
    let offset = value.when().offset_minutes();
    Ok(Self {
      name,
      email,
      timestamp,
      offset,
    })
  }
}

#[derive(Clone)]
/// Marks that a property was passed, whatever its value.
pub struct Passed;

impl FromNapiValue for Passed {
  unsafe fn from_napi_value(_env: sys::napi_env, _value: sys::napi_value) -> napi::Result<Self> {
    Ok(Self)
  }
}

impl ToNapiValue for Passed {
  unsafe fn to_napi_value(env: sys::napi_env, _value: Self) -> napi::Result<sys::napi_value> {
    unsafe { <()>::to_napi_value(env, ()) }
  }
}

#[napi(object)]
#[derive(Clone)]
/// A signature to write: who performs an action and when.
///
/// `timestamp` and `offset` are optional; a `Signature` read from the repository can be used as a payload.
/// When both are omitted, the signature has the current time in the local timezone.
pub struct SignaturePayload {
  /// Name on the signature.
  pub name: String,
  /// Email on the signature.
  pub email: String,
  /// Seconds since the Unix epoch (UTC). Must be an integer from `0` to `4294967295`. Defaults to the current time.
  pub timestamp: Option<f64>,
  /// Timezone offset in minutes east of UTC, e.g. `540` for `+09:00` and `-300` for `-05:00`.
  /// Must be an integer from `-899` to `899` (`-14:59` to `+14:59`).
  /// Defaults to the local timezone offset when `timestamp` is omitted too, and to `0` otherwise.
  pub offset: Option<f64>,
  #[napi(skip_typescript)]
  /// Replaced by `timestamp` and `offset`. Rejected, because ignoring it would write the wrong time.
  pub time_options: Option<Passed>,
}

/// The current time with the local timezone offset in effect at that time.
///
/// `git2::Signature::now` is not used because libgit2 can pick the offset from the other side of a
/// daylight saving change that is only hours away.
fn local_now() -> git2::Time {
  let now = chrono::Local::now();
  git2::Time::new(now.timestamp(), now.offset().local_minus_utc() / 60)
}

/// The identity configured for `repo` with the time of `local_now`.
pub(crate) fn configured_signature(repo: &git2::Repository) -> Result<git2::Signature<'static>, git2::Error> {
  let configured = repo.signature()?;
  match (configured.name(), configured.email()) {
    (Some(name), Some(email)) => git2::Signature::new(name, email, &local_now()),
    // `git2::Signature::new` only takes UTF-8.
    _ => Ok(configured),
  }
}

/// `value` as an integer, or `None` when it has a fractional part, is not finite, or lies outside `range`.
#[allow(
  clippy::cast_possible_truncation,
  reason = "the value is an integer within range, which fits i64, before the cast"
)]
fn checked_integer(value: f64, range: RangeInclusive<f64>) -> Option<i64> {
  (value.fract() == 0.0 && range.contains(&value)).then_some(value as i64)
}

impl TryFrom<SignaturePayload> for git2::Signature<'static> {
  type Error = crate::Error;

  fn try_from(value: SignaturePayload) -> Result<Self, Self::Error> {
    if value.time_options.is_some() {
      return Err(crate::Error::InvalidSignature(
        "timeOptions is not supported, set timestamp and offset on the signature itself".to_string(),
      ));
    }
    let name = reject_nul("name", value.name)?;
    let email = reject_nul("email", value.email)?;
    if value.timestamp.is_none() && value.offset.is_none() {
      return Ok(git2::Signature::new(&name, &email, &local_now())?);
    }
    let timestamp = match value.timestamp {
      Some(timestamp) => checked_integer(timestamp, TIMESTAMP_RANGE).ok_or_else(|| {
        crate::Error::InvalidSignature(format!(
          "timestamp must be an integer number of seconds from 0 to {}, got {timestamp}",
          u32::MAX
        ))
      })?,
      None => chrono::Utc::now().timestamp(),
    };
    let offset = match value.offset {
      Some(offset) => checked_integer(offset, OFFSET_RANGE)
        .and_then(|minutes| i32::try_from(minutes).ok())
        .ok_or_else(|| {
          crate::Error::InvalidSignature(format!(
            "offset must be an integer number of minutes from -{MAX_OFFSET_MINUTES} to {MAX_OFFSET_MINUTES}, got {offset}"
          ))
        })?,
      None => 0,
    };
    let signature = git2::Signature::new(&name, &email, &git2::Time::new(timestamp, offset))?;
    Ok(signature)
  }
}

impl TryFrom<SignaturePayload> for Signature {
  type Error = crate::Error;

  fn try_from(value: SignaturePayload) -> Result<Self, Self::Error> {
    Signature::try_from(git2::Signature::try_from(value)?)
  }
}

pub(crate) fn to_git_signature(payload: Option<SignaturePayload>) -> crate::Result<Option<git2::Signature<'static>>> {
  payload.map(git2::Signature::try_from).transpose()
}

#[napi(catch_unwind)]
/// Create a signature from a payload, filling in the defaults.
///
/// @category Signature
/// @signature
/// ```ts
/// function createSignature(payload: SignaturePayload): Signature;
/// ```
///
/// @param {SignaturePayload} payload - Name, email and optional time of the signature.
///
/// @returns The signature. Without `timestamp` and `offset` it has the current time in the local timezone.
/// @throws If `timestamp` is not an integer from `0` to `4294967295`, or `offset` is not an integer from `-899` to `899`.
/// @throws If the payload has the removed `timeOptions` property.
///
/// @example
/// ```ts
/// import { createSignature } from 'es-git';
///
/// const author = createSignature({
///   name: 'Seokju Na',
///   email: 'seokju.me@toss.im',
///   timestamp: 1734280068,
///   offset: 540,
/// });
/// ```
pub fn create_signature(payload: SignaturePayload) -> crate::Result<Signature> {
  Signature::try_from(payload)
}
