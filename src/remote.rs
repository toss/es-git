use crate::abort::{check_aborted, stop_from_callback, stoppable, AbortFlag, AbortSignal, AsyncTask};
use crate::handle::{find, Hold, Shared};
use crate::js::{AwaitedAnswer, AwaitedCallback, WaitableCallback};
use crate::options::OptionsArg;
use crate::repository::Repository;
use crate::util::{panic_message, reject_nul, reject_nul_in};
use napi::bindgen_prelude::*;
use napi::{JsValue, ValueType};
use napi_derive::napi;
use std::cell::RefCell;
use std::collections::HashMap;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::SystemTime;

#[napi(string_enum)]
/// - `Fetch` : Fetch direction.
/// - `Push` : Push direction.
pub enum Direction {
  Fetch,
  Push,
}

impl From<git2::Direction> for Direction {
  fn from(value: git2::Direction) -> Self {
    match value {
      git2::Direction::Fetch => Direction::Fetch,
      git2::Direction::Push => Direction::Push,
    }
  }
}

#[napi(object)]
/// A data object to represent a git [refspec][1].
///
/// Refspecs are currently mainly accessed/created through a `Remote`.
///
/// [1]: https://git-scm.com/book/en/Git-Internals-The-Refspec
pub struct Refspec {
  pub direction: Direction,
  /// The source specifier.
  pub src: String,
  /// The destination specifier.
  pub dst: String,
  /// Force update setting.
  pub force: bool,
}

impl<'a> TryFrom<git2::Refspec<'a>> for Refspec {
  type Error = crate::Error;

  fn try_from(value: git2::Refspec<'a>) -> std::result::Result<Self, Self::Error> {
    let src = std::str::from_utf8(value.src_bytes())?.to_string();
    let dst = std::str::from_utf8(value.dst_bytes())?.to_string();
    Ok(Self {
      direction: value.direction().into(),
      src,
      dst,
      force: value.is_force(),
    })
  }
}

#[napi(string_enum)]
#[derive(Copy, Clone, Debug)]
/// - `Default` : Default credential of the platform, such as NTLM or Negotiate (HTTP).
/// - `SSHKeyFromAgent` : SSH key from the SSH agent.
/// - `SSHKeyFromPath` : SSH key read from files.
/// - `SSHKey` : SSH key given in memory.
/// - `Plain` : Username and password (HTTP).
/// - `CredentialHelper` : Username and password from the git credential helper configured in git
///   config (`credential.helper`).
/// - `Username` : Username alone, which SSH remotes ask for first when the URL has none.
pub enum CredentialType {
  Default,
  SSHKeyFromAgent,
  SSHKeyFromPath,
  SSHKey,
  Plain,
  CredentialHelper,
  Username,
}

impl CredentialType {
  const ALL: [CredentialType; 7] = [
    CredentialType::Default,
    CredentialType::SSHKeyFromAgent,
    CredentialType::SSHKeyFromPath,
    CredentialType::SSHKey,
    CredentialType::Plain,
    CredentialType::CredentialHelper,
    CredentialType::Username,
  ];

  fn to_git2(self) -> git2::CredentialType {
    match self {
      CredentialType::Default => git2::CredentialType::DEFAULT,
      CredentialType::SSHKeyFromAgent | CredentialType::SSHKeyFromPath => git2::CredentialType::SSH_KEY,
      CredentialType::SSHKey => git2::CredentialType::SSH_MEMORY,
      CredentialType::Plain | CredentialType::CredentialHelper => git2::CredentialType::USER_PASS_PLAINTEXT,
      CredentialType::Username => git2::CredentialType::USERNAME,
    }
  }

  fn allowed_by(allowed: git2::CredentialType) -> Vec<CredentialType> {
    Self::ALL
      .into_iter()
      .filter(|x| allowed.intersects(x.to_git2()))
      .collect()
  }
}

#[napi(object)]
#[derive(Clone)]
/// An interface to represent git credentials in libgit2.
///
/// `SSHKeyFromPath` requires `privateKeyPath`, `SSHKey` requires `privateKey`,
/// `Plain` requires `password` (an empty password is allowed), and `Username` requires
/// `username`. Other types default the username to `"git"`, or to the username in the URL for
/// `CredentialHelper`. Public keys and passphrases are optional.
///
/// Credentials are validated before connecting, even for public or local remotes
/// that do not require authentication. Omit `credential` when authentication is not needed.
pub struct Credential {
  pub r#type: CredentialType,
  /// Username. Required for `Username`. Defaults to `"git"`, or to the username in the URL for
  /// `CredentialHelper`.
  pub username: Option<String>,
  /// Path to the public key. Optional for `SSHKeyFromPath`.
  pub public_key_path: Option<String>,
  /// Public key contents. Optional for `SSHKey`.
  pub public_key: Option<String>,
  /// Path to the private key. Required for `SSHKeyFromPath`.
  pub private_key_path: Option<String>,
  /// Private key contents. Required for `SSHKey`.
  pub private_key: Option<String>,
  /// Passphrase for the private key, if it is encrypted. Optional for SSH keys.
  pub passphrase: Option<String>,
  /// Password or personal access token. Required for `Plain`; an empty string is allowed.
  pub password: Option<String>,
}

/// The authentication request a credential answers.
pub(crate) struct CredentialRequest<'a> {
  url: &'a str,
  username_from_url: Option<&'a str>,
  /// Git directory whose config a `CredentialHelper` credential reads; the global config without one.
  repo_path: Option<&'a Path>,
}

impl CredentialRequest<'_> {
  fn open_config(&self) -> std::result::Result<git2::Config, git2::Error> {
    open_config(self.repo_path)
  }
}

fn open_config(repo_path: Option<&Path>) -> std::result::Result<git2::Config, git2::Error> {
  match repo_path {
    Some(path) => git2::Repository::open(path)?.config(),
    None => git2::Config::open_default(),
  }
}

impl Credential {
  fn username(&self) -> &str {
    self.username.as_deref().unwrap_or("git")
  }

  fn validate(&self) -> Result<()> {
    if let Some((field_name, credential_type)) = self.missing_required_field() {
      return Err(Error::new(
        Status::InvalidArg,
        required_credential_field_message(field_name, credential_type),
      ));
    }
    Ok(())
  }

  fn missing_required_field(&self) -> Option<(&'static str, &'static str)> {
    match self.r#type {
      CredentialType::SSHKeyFromPath if self.private_key_path.is_none() => {
        Some(("credential.privateKeyPath", "SSHKeyFromPath"))
      }
      CredentialType::SSHKey if self.private_key.is_none() => Some(("credential.privateKey", "SSHKey")),
      CredentialType::Plain if self.password.is_none() => Some(("credential.password", "Plain")),
      CredentialType::Username if self.username.is_none() => Some(("credential.username", "Username")),
      _ => None,
    }
  }

  // Static credentials are validated before connecting; these checks catch a credential
  // returned by a credential callback, with the same messages.
  pub(crate) fn to_git2_cred(&self, request: &CredentialRequest<'_>) -> std::result::Result<git2::Cred, git2::Error> {
    let username = self.username();
    let cred = match self.r#type {
      CredentialType::Username => git2::Cred::username(required_credential_field(
        &self.username,
        "credential.username",
        "Username",
      )?),
      CredentialType::CredentialHelper => {
        let config = request.open_config()?;
        let username = self.username.as_deref().or(request.username_from_url);
        git2::Cred::credential_helper(&config, request.url, username).map_err(|_| {
          credential_error(format!(
            "credential helper gave no username and password for {}",
            without_userinfo(request.url)
          ))
        })
      }
      CredentialType::Default => git2::Cred::default(),
      CredentialType::SSHKeyFromAgent => git2::Cred::ssh_key_from_agent(username),
      CredentialType::SSHKeyFromPath => git2::Cred::ssh_key(
        username,
        self.public_key_path.as_ref().map(Path::new),
        Path::new(required_credential_field(
          &self.private_key_path,
          "credential.privateKeyPath",
          "SSHKeyFromPath",
        )?),
        self.passphrase.as_ref().map(String::as_ref),
      ),
      CredentialType::SSHKey => git2::Cred::ssh_key_from_memory(
        username,
        self.public_key.as_ref().map(String::as_ref),
        required_credential_field(&self.private_key, "credential.privateKey", "SSHKey")?,
        self.passphrase.as_ref().map(String::as_ref),
      ),
      CredentialType::Plain => git2::Cred::userpass_plaintext(
        username,
        required_credential_field(&self.password, "credential.password", "Plain")?,
      ),
    }?;
    Ok(cred)
  }
}

/// How many times a credential callback may be called for a single operation.
///
/// libgit2 asks again whenever the remote rejects a credential, and its SSH transport never gives up
/// on its own, so a callback that keeps returning the same rejected credential would loop forever.
const MAX_CREDENTIAL_ATTEMPTS: usize = 10;

#[napi(object, object_from_js = false, use_nullable = true)]
/// Arguments passed to a credential callback.
pub struct CredentialCallbackArgs {
  /// URL of the remote that asks for authentication.
  pub url: String,
  /// Username embedded in the URL, such as `git` in `ssh://git@github.com/toss/es-git`.
  /// `null` if the URL has none.
  pub username_from_url: Option<String>,
  /// Credential types the remote accepts. The returned credential must be one of these.
  ///
  /// SSH remotes without a username in the URL first ask for the username alone; this list is
  /// `['Username']` then. Any returned credential with a `username` answers it.
  #[napi(ts_type = "CredentialType[]")]
  pub allowed_types: Vec<CredentialType>,
}

impl AwaitedAnswer for Option<Credential> {
  const CALLBACK_NAME: &'static str = "credential callback";

  fn from_js(value: Unknown) -> std::result::Result<Self, String> {
    match value.get_type() {
      Ok(ValueType::Null | ValueType::Undefined) => Ok(None),
      _ => unsafe { Credential::from_napi_value(value.value().env, value.raw()) }
        .map(Some)
        .map_err(|e| invalid_credential_message(&e.reason)),
    }
  }
}

pub type CredentialCallback = AwaitedCallback<CredentialCallbackArgs, Option<Credential>>;

/// Either a static `Credential` or a function returning one, accepted by `credential` options.
pub enum CredentialOption {
  Static(Credential),
  Callback(CredentialCallback),
}

impl TypeName for CredentialOption {
  fn type_name() -> &'static str {
    "Credential | CredentialCallback"
  }

  fn value_type() -> ValueType {
    ValueType::Unknown
  }
}

impl FromNapiValue for CredentialOption {
  unsafe fn from_napi_value(env: napi::sys::napi_env, napi_val: napi::sys::napi_value) -> Result<Self> {
    let value = unsafe { Unknown::from_napi_value(env, napi_val) }?;
    if value.get_type()? == ValueType::Function {
      let callback = unsafe { CredentialCallback::from_napi_value(env, napi_val) }?;
      return Ok(Self::Callback(callback));
    }
    let credential = unsafe { Credential::from_napi_value(env, napi_val) }?;
    Ok(Self::Static(credential))
  }
}

impl CredentialOption {
  /// Rejects a static credential missing a required field. A credential returned by a callback is
  /// checked when the callback answers.
  pub(crate) fn validate(&self) -> Result<()> {
    match self {
      Self::Static(cred) => cred.validate(),
      Self::Callback(_) => Ok(()),
    }
  }

  /// Answer the credential requests of `callbacks`. `repo_path` is the git directory whose config a
  /// `CredentialHelper` credential reads; `None` reads the global config.
  pub(crate) fn install<'a>(&'a self, callbacks: &mut git2::RemoteCallbacks<'a>, repo_path: Option<&'a Path>) {
    match self {
      Self::Static(cred) => {
        callbacks.credentials(move |url, username_from_url, _allowed| {
          check_aborted()?;
          let cred = cred.to_git2_cred(&CredentialRequest {
            url,
            username_from_url,
            repo_path,
          })?;
          // A credential helper may have waited for the user.
          check_aborted()?;
          Ok(cred)
        });
      }
      Self::Callback(callback) => {
        let mut attempts = 0;
        callbacks.credentials(move |url, username_from_url, allowed| {
          attempts += 1;
          if attempts > MAX_CREDENTIAL_ATTEMPTS {
            return Err(credential_error(format!(
              "credential callback was called {MAX_CREDENTIAL_ATTEMPTS} times for {} without a successful authentication; giving up",
              without_userinfo(url)
            )));
          }
          let request = CredentialRequest {
            url,
            username_from_url,
            repo_path,
          };
          request_credential(callback, &request, allowed)
        });
      }
    }
  }
}

/// Ask the JavaScript callback for a credential and block until it answers.
///
/// This runs on the libuv worker thread executing the git operation, never on the JavaScript thread,
/// so blocking here leaves the JavaScript thread free to run the callback and settle its promise.
fn request_credential(
  callback: &CredentialCallback,
  request: &CredentialRequest<'_>,
  allowed: git2::CredentialType,
) -> std::result::Result<git2::Cred, git2::Error> {
  let CredentialRequest {
    url, username_from_url, ..
  } = *request;
  let args = CredentialCallbackArgs {
    url: url.to_string(),
    username_from_url: username_from_url.map(str::to_string),
    allowed_types: CredentialType::allowed_by(allowed),
  };
  let cred = callback.call_blocking(args).map_err(credential_error)?.ok_or_else(|| {
    credential_error(format!(
      "credential callback returned no credential for {}",
      without_userinfo(url)
    ))
  })?;
  if !allowed.intersects(cred.r#type.to_git2()) {
    if allowed.contains(git2::CredentialType::USERNAME) {
      return git2::Cred::username(cred.username.as_deref().unwrap_or("git"));
    }
    let accepted = CredentialType::allowed_by(allowed)
      .iter()
      .map(|x| format!("{x:?}"))
      .collect::<Vec<_>>();
    let accepted = match accepted.is_empty() {
      true => "no supported credential type".to_string(),
      false => format!("only {}", accepted.join(", ")),
    };
    return Err(credential_error(format!(
      "credential callback returned a {:?} credential, but {} accepts {accepted}",
      cred.r#type,
      without_userinfo(url)
    )));
  }
  cred.to_git2_cred(request)
}

fn required_credential_field<'a>(
  value: &'a Option<String>,
  field_name: &str,
  credential_type: &str,
) -> std::result::Result<&'a str, git2::Error> {
  value
    .as_deref()
    .ok_or_else(|| git2::Error::from_str(&required_credential_field_message(field_name, credential_type)))
}

fn required_credential_field_message(field_name: &str, credential_type: &str) -> String {
  format!("{field_name} is required for {credential_type} credentials")
}

/// Name the offending field without the napi reason, which quotes the value and may hold a secret.
fn invalid_credential_message(reason: &str) -> String {
  match reason.rsplit_once(" on Credential.") {
    Some((_, field)) => format!("credential callback returned an invalid credential: invalid value for `{field}`"),
    None => "credential callback returned an invalid credential".to_string(),
  }
}

/// The URL with its `user:password@` part removed, for error messages.
fn without_userinfo(url: &str) -> String {
  let Some((scheme, rest)) = url.split_once("://") else {
    return url.to_string();
  };
  let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
  let path = rest.strip_prefix(authority).unwrap_or_default();
  match authority.rsplit_once('@') {
    Some((_, host)) => format!("{scheme}://{host}{path}"),
    None => url.to_string(),
  }
}

fn credential_error(message: impl AsRef<str>) -> git2::Error {
  callback_error(git2::ErrorCode::Auth, message)
}

fn certificate_error(message: impl AsRef<str>) -> git2::Error {
  callback_error(git2::ErrorCode::Certificate, message)
}

fn callback_error(code: git2::ErrorCode, message: impl AsRef<str>) -> git2::Error {
  // git2 turns the message into a C string with `unwrap()`, and a panic there aborts the process.
  let message = message.as_ref().replace('\0', "\\0");
  git2::Error::new(code, git2::ErrorClass::Callback, message)
}

#[napi(string_enum)]
#[derive(Copy, Clone)]
/// Type of an SSH host key.
///
/// - `Rsa` : `ssh-rsa`.
/// - `Dss` : `ssh-dss`.
/// - `Ecdsa256` : `ecdsa-sha2-nistp256`.
/// - `Ecdsa384` : `ecdsa-sha2-nistp384`.
/// - `Ecdsa521` : `ecdsa-sha2-nistp521`.
/// - `Ed25519` : `ssh-ed25519`.
/// - `Unknown` : A type libgit2 does not know.
pub enum SshHostKeyType {
  Rsa,
  Dss,
  Ecdsa256,
  Ecdsa384,
  Ecdsa521,
  Ed25519,
  Unknown,
}

impl From<git2::cert::SshHostKeyType> for SshHostKeyType {
  fn from(value: git2::cert::SshHostKeyType) -> Self {
    match value {
      git2::cert::SshHostKeyType::Rsa => Self::Rsa,
      git2::cert::SshHostKeyType::Dss => Self::Dss,
      git2::cert::SshHostKeyType::Ecdsa256 => Self::Ecdsa256,
      git2::cert::SshHostKeyType::Ecdsa384 => Self::Ecdsa384,
      git2::cert::SshHostKeyType::Ecdsa521 => Self::Ecdsa521,
      git2::cert::SshHostKeyType::Ed255219 => Self::Ed25519,
      _ => Self::Unknown,
    }
  }
}

#[napi(discriminant = "type", object_from_js = false)]
/// Certificate or host key the remote presented, passed to a certificate check callback.
///
/// - `X509` : TLS certificate of an HTTPS remote. `data` is the DER encoded certificate.
/// - `HostKey` : Host key of an SSH remote. Each hash and the raw key are present only when the SSH
///   transport provides them.
// One value is built per connection and handed straight to JavaScript, so its size does not matter.
#[allow(clippy::large_enum_variant)]
pub enum Certificate {
  X509 {
    data: Uint8Array,
  },
  HostKey {
    host_key_type: Option<SshHostKeyType>,
    md5: Option<Uint8Array>,
    sha1: Option<Uint8Array>,
    sha256: Option<Uint8Array>,
    host_key: Option<Uint8Array>,
  },
}

impl Certificate {
  fn from_git2(cert: &git2::cert::Cert<'_>) -> Option<Self> {
    if let Some(x509) = cert.as_x509() {
      return Some(Self::X509 {
        data: Uint8Array::from(x509.data()),
      });
    }
    let host_key = cert.as_hostkey()?;
    Some(Self::HostKey {
      host_key_type: host_key.hostkey_type().map(SshHostKeyType::from),
      md5: host_key.hash_md5().map(|x| Uint8Array::from(&x[..])),
      sha1: host_key.hash_sha1().map(|x| Uint8Array::from(&x[..])),
      sha256: host_key.hash_sha256().map(|x| Uint8Array::from(&x[..])),
      host_key: host_key.hostkey().map(Uint8Array::from),
    })
  }
}

#[napi(object, object_from_js = false)]
/// Arguments passed to a certificate check callback.
pub struct CertificateCheckArgs {
  /// Host name of the remote, without port or credentials.
  pub host: String,
  /// Certificate or host key the remote presented.
  #[napi(ts_type = "Certificate")]
  pub certificate: Certificate,
}

pub enum CertificateVerdict {
  Accept,
  Reject,
  Default,
}

impl AwaitedAnswer for CertificateVerdict {
  const CALLBACK_NAME: &'static str = "certificate check callback";

  fn from_js(value: Unknown) -> std::result::Result<Self, String> {
    match value.get_type() {
      Ok(ValueType::Null | ValueType::Undefined) => Ok(Self::Default),
      Ok(ValueType::Boolean) => match unsafe { bool::from_napi_value(value.value().env, value.raw()) } {
        Ok(true) => Ok(Self::Accept),
        Ok(false) => Ok(Self::Reject),
        Err(_) => Err(invalid_certificate_verdict()),
      },
      _ => Err(invalid_certificate_verdict()),
    }
  }
}

fn invalid_certificate_verdict() -> String {
  "certificate check callback must return true, false or undefined".to_string()
}

/// The user's certificate check function, with the failure it caused in the current operation.
#[derive(Clone)]
pub struct CertificateCheck {
  callback: AwaitedCallback<CertificateCheckArgs, CertificateVerdict>,
  // libgit2's SSH transport replaces the callback's error message with a generic one, so the
  // operation restores it from here.
  failure: Arc<Mutex<Option<git2::Error>>>,
}

impl TypeName for CertificateCheck {
  fn type_name() -> &'static str {
    "Function"
  }

  fn value_type() -> ValueType {
    ValueType::Function
  }
}

impl FromNapiValue for CertificateCheck {
  unsafe fn from_napi_value(env: napi::sys::napi_env, napi_val: napi::sys::napi_value) -> Result<Self> {
    let callback = unsafe { AwaitedCallback::from_napi_value(env, napi_val) }?;
    Ok(Self {
      callback,
      failure: Arc::default(),
    })
  }
}

impl CertificateCheck {
  fn check(
    &self,
    cert: &git2::cert::Cert<'_>,
    host: &str,
  ) -> std::result::Result<git2::CertificateCheckStatus, git2::Error> {
    check_certificate(&self.callback, cert, host).inspect_err(|e| {
      if let Ok(mut failure) = self.failure.lock() {
        *failure = Some(git2::Error::new(e.code(), e.class(), e.message()));
      }
    })
  }

  /// The callback's own error if it made the operation fail with `error`.
  fn restore_failure(&self, error: git2::Error) -> git2::Error {
    if error.code() != git2::ErrorCode::Certificate {
      return error;
    }
    match self.failure.lock().ok().and_then(|mut x| x.take()) {
      Some(failure) => failure,
      None => error,
    }
  }
}

/// Ask the JavaScript callback about the certificate and block until it answers.
///
/// Runs on the libuv worker thread executing the git operation, like `request_credential`.
fn check_certificate(
  callback: &AwaitedCallback<CertificateCheckArgs, CertificateVerdict>,
  cert: &git2::cert::Cert<'_>,
  host: &str,
) -> std::result::Result<git2::CertificateCheckStatus, git2::Error> {
  // Fail closed: passing an unknown kind through would skip the check the caller asked for.
  let certificate = Certificate::from_git2(cert).ok_or_else(|| {
    certificate_error(format!(
      "certificate check callback cannot inspect the kind of certificate {host} presented"
    ))
  })?;
  let args = CertificateCheckArgs {
    host: host.to_string(),
    certificate,
  };
  match callback.call_blocking(args).map_err(certificate_error)? {
    CertificateVerdict::Accept => Ok(git2::CertificateCheckStatus::CertificateOk),
    CertificateVerdict::Default => Ok(git2::CertificateCheckStatus::CertificatePassthrough),
    CertificateVerdict::Reject => Err(certificate_error(format!(
      "certificate check callback rejected the certificate of {host}"
    ))),
  }
}

#[cfg(test)]
mod credential_tests {
  use super::{Credential, CredentialRequest, CredentialType};

  fn convert(credential: &Credential) -> Result<git2::Cred, git2::Error> {
    credential.to_git2_cred(&CredentialRequest {
      url: "https://example.com/repo.git",
      username_from_url: None,
      repo_path: None,
    })
  }

  fn credential(r#type: CredentialType) -> Credential {
    Credential {
      r#type,
      username: None,
      public_key_path: None,
      public_key: None,
      private_key_path: None,
      private_key: None,
      passphrase: None,
      password: None,
    }
  }

  fn assert_missing_field_error(credential: Credential, message: &str) {
    let git2_error = match convert(&credential) {
      Ok(_) => panic!("credential conversion should fail"),
      Err(error) => error,
    };
    assert_eq!(git2_error.message(), message);
  }

  #[test]
  fn missing_private_key_path_returns_an_error() {
    assert_missing_field_error(
      credential(CredentialType::SSHKeyFromPath),
      "credential.privateKeyPath is required for SSHKeyFromPath credentials",
    );
  }

  #[test]
  fn missing_private_key_returns_an_error() {
    assert_missing_field_error(
      credential(CredentialType::SSHKey),
      "credential.privateKey is required for SSHKey credentials",
    );
  }

  #[test]
  fn missing_password_returns_an_error() {
    assert_missing_field_error(
      credential(CredentialType::Plain),
      "credential.password is required for Plain credentials",
    );
  }

  #[test]
  fn defaults_username_to_git() {
    assert_eq!(credential(CredentialType::Plain).username(), "git");

    let mut credential = credential(CredentialType::Plain);
    credential.username = Some("custom".to_string());
    assert_eq!(credential.username(), "custom");
  }

  #[test]
  fn converts_valid_credentials() {
    let mut ssh_key_from_path = credential(CredentialType::SSHKeyFromPath);
    ssh_key_from_path.private_key_path = Some("private-key".to_string());
    assert!(convert(&ssh_key_from_path).is_ok());

    let mut ssh_key = credential(CredentialType::SSHKey);
    ssh_key.private_key = Some("private-key".to_string());
    assert!(convert(&ssh_key).is_ok());

    let mut plain = credential(CredentialType::Plain);
    plain.password = Some("password".to_string());
    assert!(convert(&plain).is_ok());
  }
}

#[napi(object)]
pub struct ProxyOptions {
  /// Try to auto-detect the proxy from the git configuration.
  ///
  /// Note that this will override `url` specified before.
  pub auto: Option<bool>,
  /// Specify the exact URL of the proxy to use.
  ///
  /// Note that this will override `auto` specified before.
  pub url: Option<String>,
}

impl ProxyOptions {
  pub(crate) fn to_git2_proxy_options(&self) -> Result<git2::ProxyOptions<'static>> {
    let mut proxy_options = git2::ProxyOptions::new();
    if let Some(true) = self.auto {
      proxy_options.auto();
    }
    if let Some(url) = &self.url {
      proxy_options.url(reject_nul("proxy.url", url)?);
    }
    Ok(proxy_options)
  }
}

#[napi(string_enum)]
#[derive(Copy, Clone)]
/// - `Unspecified` : Use the setting from the configuration.
/// - `On` : Force pruning on.
/// - `Off` : Force pruning off
pub enum FetchPrune {
  Unspecified,
  On,
  Off,
}

impl From<FetchPrune> for git2::FetchPrune {
  fn from(value: FetchPrune) -> Self {
    match value {
      FetchPrune::Unspecified => git2::FetchPrune::Unspecified,
      FetchPrune::On => git2::FetchPrune::On,
      FetchPrune::Off => git2::FetchPrune::Off,
    }
  }
}

#[napi(string_enum)]
#[derive(Copy, Clone)]
/// - `Unspecified` : Use the setting from the remote's configuration
/// - `Auto` : Ask the server for tags pointing to objects we're already downloading
/// - `None` : Don't ask for any tags beyond the refspecs
/// - `All` : Ask for all the tags
pub enum AutotagOption {
  Unspecified,
  Auto,
  None,
  All,
}

impl From<AutotagOption> for git2::AutotagOption {
  fn from(value: AutotagOption) -> Self {
    match value {
      AutotagOption::Unspecified => git2::AutotagOption::Unspecified,
      AutotagOption::Auto => git2::AutotagOption::Auto,
      AutotagOption::None => git2::AutotagOption::None,
      AutotagOption::All => git2::AutotagOption::All,
    }
  }
}

#[napi(string_enum)]
#[derive(Copy, Clone)]
/// - `None` : Do not follow any off-site redirects at any stage of the fetch or push.
/// - `Initial` : Allow off-site redirects only upon the initial request. This is the default.
/// - `All` : Allow redirects at any stage in the fetch or push.
pub enum RemoteRedirect {
  None,
  Initial,
  All,
}

impl From<RemoteRedirect> for git2::RemoteRedirect {
  fn from(value: RemoteRedirect) -> Self {
    match value {
      RemoteRedirect::None => git2::RemoteRedirect::None,
      RemoteRedirect::Initial => git2::RemoteRedirect::Initial,
      RemoteRedirect::All => git2::RemoteRedirect::All,
    }
  }
}

#[napi(object)]
pub struct RemoteTransferProgress {
  pub total_objects: u32,
  pub indexed_objects: u32,
  pub received_objects: u32,
  pub local_objects: u32,
  pub total_deltas: u32,
  pub indexed_deltas: u32,
  pub received_bytes: f64,
}

impl From<git2::Progress<'_>> for RemoteTransferProgress {
  fn from(progress: git2::Progress<'_>) -> Self {
    Self {
      total_objects: progress.total_objects() as u32,
      indexed_objects: progress.indexed_objects() as u32,
      received_objects: progress.received_objects() as u32,
      local_objects: progress.local_objects() as u32,
      total_deltas: progress.total_deltas() as u32,
      indexed_deltas: progress.indexed_deltas() as u32,
      received_bytes: progress.received_bytes() as f64,
    }
  }
}

#[napi(string_enum)]
pub enum PackBuilderStage {
  AddingObjects,
  Deltafication,
}

impl From<git2::PackBuilderStage> for PackBuilderStage {
  fn from(stage: git2::PackBuilderStage) -> Self {
    match stage {
      git2::PackBuilderStage::AddingObjects => PackBuilderStage::AddingObjects,
      git2::PackBuilderStage::Deltafication => PackBuilderStage::Deltafication,
    }
  }
}

#[napi(object)]
pub struct PushUpdate {
  /// The source name of the reference, or `null` if it is not valid UTF-8.
  pub src_refname: Option<String>,
  /// The name of the reference to update on the server, or `null` if it is not valid UTF-8.
  pub dst_refname: Option<String>,
  /// The current target oid of the reference.
  pub src: String,
  /// The new target oid for the reference.
  pub dst: String,
}

impl From<&git2::PushUpdate<'_>> for PushUpdate {
  fn from(update: &git2::PushUpdate<'_>) -> Self {
    let src_refname = std::str::from_utf8(update.src_refname_bytes())
      .ok()
      .map(|x| x.to_string());
    let dst_refname = std::str::from_utf8(update.dst_refname_bytes())
      .ok()
      .map(|x| x.to_string());
    Self {
      src_refname,
      dst_refname,
      src: update.src().to_string(),
      dst: update.dst().to_string(),
    }
  }
}

pub type TransferProgress = WaitableCallback<RemoteTransferProgress>;
pub type SidebandProgress = WaitableCallback<Uint8Array>;
pub type UpdateTips = WaitableCallback<FnArgs<(String, String, String)>>;
pub type PushUpdateReference = WaitableCallback<FnArgs<(String, Option<String>)>>;
pub type PushTransferProgress = WaitableCallback<FnArgs<(u32, u32, f64)>>;
pub type PackProgress = WaitableCallback<FnArgs<(PackBuilderStage, u32, u32)>>;
pub type PushNegotiation = WaitableCallback<Vec<PushUpdate>>;

#[napi(object, object_to_js = false)]
/// Callbacks invoked during a fetch, push or clone. Each runs before the
/// operation's promise settles.
///
/// If a callback returns a promise, the operation waits for it. Other returned
/// values are ignored, except from `certificateCheck`. They are reserved, so
/// return nothing.
///
/// If a callback other than `certificateCheck` throws or rejects, no further callback is called,
/// the operation stops and its promise rejects with the same error. A value that is not an
/// `Error` is wrapped in one, with the value as its `cause`. libgit2 cannot be stopped
/// from `pushTransferProgress` or `packProgress`, so after an error there the
/// push may still complete before the promise rejects.
///
/// Do not wait in a callback for the promise of its own operation: each then waits for the other.
/// Other calls on the same `Remote` are fine. A waiting callback occupies a
/// libuv threadpool thread, so do not make it wait for other threadpool work (such as
/// `fs.promises`) when the pool may be exhausted by waiting operations.
///
/// Aborting the signal ends the wait, and a promise that rejects after the abort does not replace the
/// signal's `reason`. An error thrown without a promise still does. An abort does not apply where the
/// operation can no longer be stopped: in
/// `updateTips`, `pushUpdateReference`, and, during a push, `sidebandProgress` and every
/// `pushTransferProgress` whose `current` equals `total`. A promise that never settles there can keep
/// the operation waiting.
pub struct RemoteCallbacks {
  /// Called with transfer progress during fetch.
  #[napi(ts_type = "(data: RemoteTransferProgress) => void | Promise<void>")]
  pub transfer_progress: Option<TransferProgress>,
  /// Textual progress from the remote.
  ///
  /// Text sent over the progress side-band will be passed to this function
  /// (this is the 'counting objects' output).
  #[napi(ts_type = "(data: Uint8Array) => void | Promise<void>")]
  pub sideband_progress: Option<SidebandProgress>,
  /// Each time a reference is updated locally, the callback will be called
  /// with information about it.
  #[napi(ts_type = "(refname: string, oldId: string, newId: string) => void | Promise<void>")]
  pub update_tips: Option<UpdateTips>,
  /// Decide whether to trust the certificate (HTTPS) or host key (SSH) the remote presents.
  ///
  /// Called once per connection with the remote's `host` and `certificate`. Return (or resolve to)
  /// `true` to accept it, `false` to reject it and fail the operation, or `undefined` to leave the
  /// decision to libgit2's own verification. Throwing or rejecting fails the operation with that
  /// reason.
  ///
  /// Without this callback, libgit2 verifies the certificate against the system's trust store
  /// (HTTPS) or `known_hosts` (SSH). Returning `true` skips that verification for the connection,
  /// so return it only for a certificate you checked yourself, such as a pinned fingerprint.
  /// The callback is not told libgit2's own verdict; return `undefined` to keep it.
  ///
  /// The operation waits for the callback like it waits for a `credential` callback.
  #[napi(ts_type = "(args: CertificateCheckArgs) => boolean | null | undefined | Promise<boolean | null | undefined>")]
  pub certificate_check: Option<CertificateCheck>,
  /// Set a callback to get invoked for each reference on a push.
  ///
  /// The first argument to the callback is the name of the reference and the
  /// second is a status message sent by the server. The status is `null` if the
  /// remote accepted the reference, also when it was already up to date.
  /// Otherwise the remote rejected it.
  #[napi(ts_type = "(refname: string, status: string | null) => void | Promise<void>")]
  pub push_update_reference: Option<PushUpdateReference>,
  /// The callback through which progress of push transfer is monitored
  #[napi(ts_type = "(current: number, total: number, bytes: number) => void | Promise<void>")]
  pub push_transfer_progress: Option<PushTransferProgress>,
  /// Function to call with progress information during pack building.
  ///
  /// Be aware that this is called inline with pack building operations,
  /// so performance may be affected.
  #[napi(ts_type = "(stage: PackBuilderStage, current: number, total: number) => void | Promise<void>")]
  pub pack_progress: Option<PackProgress>,
  /// Called once after connecting, before any reference or object is sent. Throw or reject to prevent the push.
  ///
  /// The argument to the callback is a slice containing the updates which
  /// will be sent as commands to the destination.
  #[napi(ts_type = "(update: PushUpdate[]) => void | Promise<void>")]
  pub push_negotiation: Option<PushNegotiation>,
}

#[napi(object, object_to_js = false)]
#[derive(Default)]
pub struct FetchOptions {
  /// Credential to authenticate with, or a function that returns one.
  ///
  /// A function is called only when the remote asks for authentication, with the remote URL, the
  /// username in the URL and the credential types the remote accepts. It may return the credential
  /// or a promise for it. It is called again whenever the remote rejects the credential; return
  /// `null`/`undefined` or throw to give up, which fails the operation with that reason. After
  /// 10 calls in one operation the operation fails.
  ///
  /// The operation waits for the function, so a promise that never settles never finishes it.
  /// The wait occupies a libuv threadpool thread, so do not make the function wait for other
  /// threadpool work (such as `fs.promises`) when the pool may be exhausted by waiting operations.
  #[napi(
    ts_type = "Credential | ((args: CredentialCallbackArgs) => Credential | null | undefined | Promise<Credential | null | undefined>)"
  )]
  pub credential: Option<CredentialOption>,
  /// Functions called while the operation runs. It waits for a promise they return. If one throws or
  /// rejects, the operation stops and rejects with the same error, except for `certificateCheck`, whose
  /// error becomes the message of a `GitError`.
  pub callbacks: Option<RemoteCallbacks>,
  /// Set the proxy options to use for the fetch operation.
  pub proxy: Option<ProxyOptions>,
  /// Set whether to perform a prune after the fetch.
  pub prune: Option<FetchPrune>,
  /// Set fetch depth, the number of commits to fetch from the tip of each
  /// remote branch. A depth greater than 0 creates a shallow repository
  /// (see `Repository.isShallow()`).
  ///
  /// A value less or equal to 0 is interpreted as pull everything
  /// (effectively the same as not declaring a limit depth). This does not
  /// unshallow an existing shallow repository; use `unshallow` for that.
  ///
  /// Shallow fetches are not supported by the local transport, so `depth`
  /// fails for local paths and `file://` URLs.
  pub depth: Option<i32>,
  /// Fetch the history missing from a shallow repository, like
  /// `git fetch --unshallow`. If the remote repository is itself shallow,
  /// fetch as much history as it has.
  ///
  /// An already open `Repository` may still see the shortened history. Open it
  /// again with `openRepository()` to read the added commits.
  ///
  /// When `true`, `depth` is ignored.
  pub unshallow: Option<bool>,
  /// Set how to behave regarding tags on the remote, such as auto-downloading
  /// tags for objects we're downloading or downloading all of them.
  ///
  /// The default is to auto-follow tags.
  pub download_tags: Option<AutotagOption>,
  /// Set remote redirection settings; whether redirects to another host are
  /// permitted.
  ///
  /// By default, git will follow a redirect on the initial request
  /// (`/info/refs`), but not subsequent requests.
  pub follow_redirects: Option<RemoteRedirect>,
  /// Set extra headers for this fetch operation.
  pub custom_headers: Option<Vec<String>>,
}

/// Holds the first error thrown by a user callback during one remote
/// operation, so the operation can stop and reject with it.
///
/// The error references the thrown JavaScript value, which may only be
/// released on the JavaScript thread: pass the operation's result through
/// `check()` so the error leaves the worker thread instead of being dropped there.
#[derive(Clone, Default)]
pub(crate) struct CallbackError(Arc<Mutex<Option<Error>>>);

impl CallbackError {
  /// Runs `callback` unless an earlier callback already threw, and records
  /// what it throws or rejects with. Returns `true` if the operation may continue.
  ///
  /// `abort` ends the wait for a promise. Pass `None` where the signal must not stop the operation.
  fn run<Args>(&self, callback: &WaitableCallback<Args>, args: Args, abort: Option<&AbortFlag>) -> bool
  where
    Args: 'static + Send + JsValuesTupleIntoVec,
  {
    let mut slot = self.lock();
    if slot.is_some() {
      return false;
    }
    match callback.invoke_and_wait(args, abort) {
      Some(err) => {
        *slot = Some(err);
        false
      }
      None => true,
    }
  }

  /// Whether a callback that threw, or the signal of the current task, stopped the operation.
  fn has_stopped_work(&self) -> bool {
    self.lock().is_some() || AbortFlag::current().is_some_and(|x| x.has_stopped())
  }

  /// Returns the error a callback threw, if any, ahead of the operation's own result.
  pub(crate) fn check<T>(&self, result: std::result::Result<T, git2::Error>) -> crate::Result<T> {
    if let Some(err) = self.lock().take() {
      if let Some(flag) = AbortFlag::current() {
        flag.clear_stopped();
      }
      return Err(err.into());
    }
    Ok(result?)
  }

  fn lock(&self) -> MutexGuard<'_, Option<Error>> {
    self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
  }
}

fn stop_with_callback_error() -> git2::Error {
  git2::Error::from_str("aborted by a callback that threw")
}

trait ApplyRemoteCallbacks {
  fn apply(&mut self, cbs: Option<&RemoteCallbacks>, errors: &CallbackError, direction: git2::Direction) -> &mut Self;
}

impl<'a> ApplyRemoteCallbacks for git2::RemoteCallbacks<'a> {
  fn apply(&mut self, cbs: Option<&RemoteCallbacks>, errors: &CallbackError, direction: git2::Direction) -> &mut Self {
    let flag = AbortFlag::current();
    let is_aborted = move |flag: &Option<AbortFlag>| flag.as_ref().is_some_and(AbortFlag::stops);
    let transfer_progress = cbs.and_then(|x| x.transfer_progress.clone());
    if transfer_progress.is_some() || flag.is_some() {
      let (flag, errors) = (flag.clone(), errors.clone());
      self.transfer_progress(move |progress| {
        let goes_on = transfer_progress
          .as_ref()
          .is_none_or(|cb| errors.run(cb, RemoteTransferProgress::from(progress), flag.as_ref()));
        goes_on && !is_aborted(&flag)
      });
    }
    let sideband_progress = cbs.and_then(|x| x.sideband_progress.clone());
    // In a push these messages arrive after the server has all objects, when it may already be applying them.
    let sideband_flag = flag.clone().filter(|_| direction == git2::Direction::Fetch);
    if sideband_progress.is_some() || sideband_flag.is_some() {
      let errors = errors.clone();
      self.sideband_progress(move |data| {
        let goes_on = sideband_progress
          .as_ref()
          .is_none_or(|cb| errors.run(cb, Uint8Array::from(data), sideband_flag.as_ref()));
        goes_on && !is_aborted(&sideband_flag)
      });
    }
    if let Some(cb) = cbs.and_then(|x| x.update_tips.as_ref()) {
      let (cb, errors) = (cb.clone(), errors.clone());
      self.update_tips(move |refname, old_oid, new_oid| {
        let args = (refname.to_string(), old_oid.to_string(), new_oid.to_string());
        errors.run(&cb, args.into(), None)
      });
    }
    if let Some(cb) = cbs.and_then(|x| x.certificate_check.as_ref()) {
      let cb = cb.clone();
      self.certificate_check(move |cert, host| cb.check(cert, host));
    }
    let push_transfer_progress = cbs.and_then(|x| x.push_transfer_progress.clone());
    if push_transfer_progress.is_some() || flag.is_some() {
      let (flag, errors) = (flag.clone(), errors.clone());
      self.push_transfer_progress(move |current, total, bytes| {
        // libgit2 makes the last of these calls after the server has answered.
        let flag = flag.as_ref().filter(|_| current < total);
        if let Some(cb) = &push_transfer_progress {
          #[expect(
            clippy::cast_possible_truncation,
            reason = "libgit2 reports the counts as unsigned int"
          )]
          errors.run(cb, (current as u32, total as u32, bytes as f64).into(), flag);
        }
        if flag.is_some_and(AbortFlag::stops) {
          stop_from_callback();
        }
      });
    }
    let pack_progress = cbs.and_then(|x| x.pack_progress.clone());
    if pack_progress.is_some() || flag.is_some() {
      let (flag, errors) = (flag.clone(), errors.clone());
      self.pack_progress(move |stage, current, total| {
        if let Some(cb) = &pack_progress {
          #[expect(clippy::cast_possible_truncation, reason = "libgit2 reports the counts as uint32_t")]
          errors.run(cb, (stage.into(), current as u32, total as u32).into(), flag.as_ref());
        }
        if is_aborted(&flag) {
          stop_from_callback();
        }
      });
    }
    let push_negotiation = cbs.and_then(|x| x.push_negotiation.clone());
    if push_negotiation.is_some() || flag.is_some() {
      let errors = errors.clone();
      self.push_negotiation(move |update| {
        let goes_on = push_negotiation.as_ref().is_none_or(|cb| {
          errors.run(
            cb,
            update.iter().map(PushUpdate::from).collect::<Vec<_>>(),
            flag.as_ref(),
          )
        });
        match goes_on && !is_aborted(&flag) {
          true => Ok(()),
          false => Err(stop_with_callback_error()),
        }
      });
    }
    self
  }
}

impl RemoteCallbacks {
  fn restore_failure(&self, error: git2::Error) -> git2::Error {
    match &self.certificate_check {
      Some(check) => check.restore_failure(error),
      None => error,
    }
  }
}

/// Fetch options that only let the signal of the current task stop the fetch.
pub(crate) fn default_fetch_options() -> git2::FetchOptions<'static> {
  let mut callbacks = git2::RemoteCallbacks::new();
  callbacks.apply(None, &CallbackError::default(), git2::Direction::Fetch);
  let mut options = git2::FetchOptions::new();
  options.remote_callbacks(callbacks);
  options
}

impl<'a> FetchOptions {
  /// The error a callback failed with, in place of the error libgit2 reported for that failure.
  pub(crate) fn restore_callback_failure(&self, error: git2::Error) -> git2::Error {
    match &self.callbacks {
      Some(cbs) => cbs.restore_failure(error),
      None => error,
    }
  }

  /// `repo_path` is the git directory whose config a `CredentialHelper` credential and the default redirect
  /// policy read; `None` reads the global config.
  pub(crate) fn to_git2_fetch_options(
    &'a self,
    repo_path: Option<&'a Path>,
    errors: &CallbackError,
  ) -> Result<git2::FetchOptions<'a>> {
    self.to_git2_fetch_options_with_redirect(repo_path, self.resolve_redirect(repo_path)?, errors)
  }

  /// Like `to_git2_fetch_options`, but also writes each update of a local reference to `updates`.
  fn to_git2_fetch_options_recording(
    &'a self,
    repo_path: Option<&'a Path>,
    errors: &CallbackError,
    updates: &'a RefCell<Vec<ReferenceUpdate>>,
  ) -> Result<git2::FetchOptions<'a>> {
    let follow_redirects = self.resolve_redirect(repo_path)?;
    let mut callbacks = self.to_git2_callbacks(repo_path, errors)?;
    let on_update = self.callbacks.as_ref().and_then(|x| x.update_tips.clone());
    let errors = errors.clone();
    callbacks.update_tips(move |refname, old_id, new_id| {
      updates.borrow_mut().push(ReferenceUpdate {
        refname: refname.to_string(),
        old_id,
        new_id,
      });
      on_update.as_ref().is_none_or(|cb| {
        let args = (refname.to_string(), old_id.to_string(), new_id.to_string());
        errors.run(cb, args.into(), None)
      })
    });
    self.to_git2_fetch_options_with_callbacks(callbacks, follow_redirects)
  }

  /// Like `to_git2_fetch_options`, but with a redirect policy the caller has resolved.
  pub(crate) fn to_git2_fetch_options_with_redirect(
    &'a self,
    repo_path: Option<&'a Path>,
    follow_redirects: RemoteRedirect,
    errors: &CallbackError,
  ) -> Result<git2::FetchOptions<'a>> {
    let callbacks = self.to_git2_callbacks(repo_path, errors)?;
    self.to_git2_fetch_options_with_callbacks(callbacks, follow_redirects)
  }

  fn resolve_redirect(&self, repo_path: Option<&Path>) -> Result<RemoteRedirect> {
    match self.follow_redirects {
      Some(x) => Ok(x),
      None => Ok(configured_redirect(
        open_config(repo_path).map_err(crate::Error::from)?,
      )?),
    }
  }

  fn to_git2_callbacks(
    &'a self,
    repo_path: Option<&'a Path>,
    errors: &CallbackError,
  ) -> Result<git2::RemoteCallbacks<'a>> {
    let mut callbacks = git2::RemoteCallbacks::new();
    if let Some(cred) = &self.credential {
      cred.validate()?;
      cred.install(&mut callbacks, repo_path);
    }
    callbacks.apply(self.callbacks.as_ref(), errors, git2::Direction::Fetch);
    Ok(callbacks)
  }

  fn to_git2_fetch_options_with_callbacks(
    &'a self,
    callbacks: git2::RemoteCallbacks<'a>,
    follow_redirects: RemoteRedirect,
  ) -> Result<git2::FetchOptions<'a>> {
    let mut fetch = git2::FetchOptions::new();
    fetch.remote_callbacks(callbacks);
    if let Some(proxy) = &self.proxy {
      fetch.proxy_options(proxy.to_git2_proxy_options()?);
    }
    if let Some(prune) = self.prune {
      fetch.prune(prune.into());
    }
    if self.unshallow == Some(true) {
      // libgit2's `GIT_FETCH_DEPTH_UNSHALLOW`
      fetch.depth(i32::MAX);
    } else if let Some(depth) = self.depth {
      fetch.depth(depth);
    }
    if let Some(download_tags) = self.download_tags {
      fetch.download_tags(download_tags.into());
    }
    fetch.follow_redirects(follow_redirects.into());
    if let Some(custom_headers) = &self.custom_headers {
      fetch.custom_headers(&reject_nul_in("customHeaders", custom_headers)?);
    }
    Ok(fetch)
  }
}

#[napi(object, object_from_js = false, use_nullable = true)]
/// How a fetch changed one local reference.
pub struct FetchReferenceResult {
  /// Name of the local reference, such as `refs/remotes/origin/main` or `refs/tags/v1.0.0`.
  pub refname: String,
  /// Id the reference pointed to before the fetch, or `null` if the fetch created it.
  pub old_id: Option<String>,
  /// Id the reference points to after the fetch, or `null` if the fetch deleted it (see `FetchOptions.prune`).
  pub new_id: Option<String>,
}

#[napi(object, object_from_js = false)]
/// Result of `Remote.fetch()`.
pub struct FetchResult {
  /// One entry for each local reference the fetch created, moved or deleted. Empty if it changed none. References whose
  /// name is not valid UTF-8 are left out.
  pub references: Vec<FetchReferenceResult>,
}

/// A change of a local reference as libgit2 reports it: a zero id stands for a missing reference.
struct ReferenceUpdate {
  refname: String,
  old_id: git2::Oid,
  new_id: git2::Oid,
}

/// Combines the updates of each reference into one. A fetch can write a reference more than once, for example when two
/// refspecs have the same destination, and may leave it as it was.
fn combine_updates(updates: Vec<ReferenceUpdate>) -> Vec<FetchReferenceResult> {
  let mut positions = HashMap::new();
  let mut combined: Vec<ReferenceUpdate> = Vec::new();
  for update in updates {
    let position = *positions.entry(update.refname.clone()).or_insert(combined.len());
    match combined.get_mut(position) {
      Some(earlier) => earlier.new_id = update.new_id,
      None => combined.push(update),
    }
  }
  let existing = |id: git2::Oid| (!id.is_zero()).then(|| id.to_string());
  combined
    .into_iter()
    .filter(|x| x.old_id != x.new_id)
    .map(|x| FetchReferenceResult {
      refname: x.refname,
      old_id: existing(x.old_id),
      new_id: existing(x.new_id),
    })
    .collect()
}

#[napi(object, object_from_js = false, use_nullable = true)]
/// What the remote did with one reference of a push.
#[derive(Clone, Debug)]
pub struct PushReferenceResult {
  /// Name of the reference on the remote, such as `refs/heads/main`.
  pub refname: String,
  /// `null` if the remote accepted the reference, also when it was already up to date. Otherwise the reason it gave
  /// for rejecting it, such as `pre-receive hook declined`.
  pub status: Option<String>,
}

#[napi(object, object_from_js = false)]
/// Result of `Remote.push()`.
pub struct PushResult {
  /// One entry for each reference the remote reported on.
  pub references: Vec<PushReferenceResult>,
}

#[napi(object, object_to_js = false)]
#[derive(Default)]
/// Options to control the behavior of a git push.
pub struct PushOptions {
  /// Credential to authenticate with, or a function that returns one.
  ///
  /// A function is called only when the remote asks for authentication, with the remote URL, the
  /// username in the URL and the credential types the remote accepts. It may return the credential
  /// or a promise for it. It is called again whenever the remote rejects the credential; return
  /// `null`/`undefined` or throw to give up, which fails the operation with that reason. After
  /// 10 calls in one operation the operation fails.
  ///
  /// The operation waits for the function, so a promise that never settles never finishes it.
  /// The wait occupies a libuv threadpool thread, so do not make the function wait for other
  /// threadpool work (such as `fs.promises`) when the pool may be exhausted by waiting operations.
  #[napi(
    ts_type = "Credential | ((args: CredentialCallbackArgs) => Credential | null | undefined | Promise<Credential | null | undefined>)"
  )]
  pub credential: Option<CredentialOption>,
  /// Functions called while the operation runs. It waits for a promise they return. If one throws or
  /// rejects, the operation stops and rejects with the same error, except for `certificateCheck`, whose
  /// error becomes the message of a `GitError`.
  pub callbacks: Option<RemoteCallbacks>,
  /// Set the proxy options to use for the push operation.
  pub proxy: Option<ProxyOptions>,
  /// If the transport being used to push to the remote requires the creation
  /// of a pack file, this controls the number of worker threads used by the
  /// packbuilder when creating that pack file to be sent to the remote.
  ///
  /// If set to 0, the packbuilder will auto-detect the number of threads to
  /// create, and the default value is 1.
  pub pb_parallelism: Option<u32>,
  /// Set remote redirection settings; whether redirects to another host are
  /// permitted.
  ///
  /// By default, git will follow a redirect on the initial request
  /// (`/info/refs`), but not subsequent requests.
  pub follow_redirects: Option<RemoteRedirect>,
  /// Set extra headers for this push operation.
  pub custom_headers: Option<Vec<String>>,
  /// Set "push options" to deliver to the remote.
  pub remote_options: Option<Vec<String>>,
  /// If `true`, resolve even if the remote rejected some of the references, and leave checking the
  /// `status` of each reference to the caller.
  ///
  /// Defaults to `false`.
  pub allow_rejected: Option<bool>,
}

impl<'a> PushOptions {
  /// The error a callback failed with, in place of the error libgit2 reported for that failure.
  pub(crate) fn restore_callback_failure(&self, error: git2::Error) -> git2::Error {
    match &self.callbacks {
      Some(cbs) => cbs.restore_failure(error),
      None => error,
    }
  }

  /// `repo_path` is the git directory whose config a `CredentialHelper` credential and the default redirect
  /// policy read.
  pub(crate) fn to_git2_push_options(
    &'a self,
    repo_path: &'a Path,
    errors: &CallbackError,
    references: &'a RefCell<Vec<PushReferenceResult>>,
  ) -> Result<git2::PushOptions<'a>> {
    let mut push = git2::PushOptions::new();
    let mut callbacks = git2::RemoteCallbacks::new();
    if let Some(cred) = &self.credential {
      cred.validate()?;
      cred.install(&mut callbacks, Some(repo_path));
    }
    callbacks.apply(self.callbacks.as_ref(), errors, git2::Direction::Push);
    let on_reference = self.callbacks.as_ref().and_then(|x| x.push_update_reference.clone());
    let errors = errors.clone();
    callbacks.push_update_reference(move |refname, status| {
      let (refname, status) = (refname.to_string(), status.map(|x| x.to_string()));
      references.borrow_mut().push(PushReferenceResult {
        refname: refname.clone(),
        status: status.clone(),
      });
      match &on_reference {
        Some(cb) if !errors.run(cb, (refname, status).into(), None) => Err(stop_with_callback_error()),
        _ => Ok(()),
      }
    });
    push.remote_callbacks(callbacks);
    if let Some(proxy) = &self.proxy {
      push.proxy_options(proxy.to_git2_proxy_options()?);
    }
    if let Some(pb_parallelism) = self.pb_parallelism {
      push.packbuilder_parallelism(pb_parallelism);
    }
    let follow_redirects = match self.follow_redirects {
      Some(x) => x,
      None => configured_redirect(open_config(Some(repo_path)).map_err(crate::Error::from)?)?,
    };
    push.follow_redirects(follow_redirects.into());
    if let Some(custom_headers) = &self.custom_headers {
      push.custom_headers(&reject_nul_in("customHeaders", custom_headers)?);
    }
    if let Some(remote_options) = &self.remote_options {
      push.remote_push_options(&reject_nul_in("remoteOptions", remote_options)?);
    }
    Ok(push)
  }
}

#[napi(object)]
pub struct CreateRemoteOptions {
  pub fetch_refspec: Option<String>,
}

#[napi(object, object_to_js = false)]
pub struct FetchRemoteOptions {
  /// Options which can be specified to various fetch operations.
  pub fetch: Option<FetchOptions>,
  pub reflog_msg: Option<String>,
}

#[napi(object, object_to_js = false)]
pub struct PruneOptions {
  /// Credential to authenticate with, or a function that returns one.
  ///
  /// Pruning compares against the references from the last connection to the remote and does not
  /// connect again, so this is currently never used.
  #[napi(
    ts_type = "Credential | ((args: CredentialCallbackArgs) => Credential | null | undefined | Promise<Credential | null | undefined>)"
  )]
  pub credential: Option<CredentialOption>,
}

pub struct FetchRemoteTask {
  remote: Hold<Mutex<RemoteSlot>>,
  repo_path: PathBuf,
  refspecs: Vec<String>,
  options: Option<FetchRemoteOptions>,
}

impl FetchRemoteTask {
  /// Repeats the part of a fetch that follows the download, without the network and without telling git2 of each update,
  /// and adds what it changed to `updates`.
  ///
  /// git2 panics on an update of a reference whose name is not valid UTF-8, which leaves the fetch half done.
  fn finish_unrecorded(
    &self,
    remote: &mut git2::Remote<'_>,
    updates: &RefCell<Vec<ReferenceUpdate>>,
  ) -> std::result::Result<(), git2::Error> {
    check_aborted()?;
    let fetch = self.options.as_ref().and_then(|x| x.fetch.as_ref());
    let download_tags = fetch.and_then(|x| x.download_tags);
    let reflog_msg = match self.options.as_ref().and_then(|x| x.reflog_msg.clone()) {
      Some(x) => x,
      None => format!(
        "fetch {}",
        String::from_utf8_lossy(remote.name_bytes().unwrap_or(remote.url_bytes()))
      ),
    };
    let repo = git2::Repository::open(&self.repo_path)?;
    let before = LocalReference::list(&repo)?;
    // libgit2 lists a followed tag in `FETCH_HEAD` only in the run that creates it.
    for created in updates.borrow().iter().filter(|x| x.old_id.is_zero()) {
      match repo.find_reference(&created.refname) {
        Ok(mut tag) if tag.is_tag() && tag.target() == Some(created.new_id) => tag.delete()?,
        _ => {}
      }
    }
    let prune = match fetch.and_then(|x| x.prune.as_ref()) {
      Some(FetchPrune::On) => true,
      Some(FetchPrune::Off) => false,
      Some(FetchPrune::Unspecified) | None => configured_prune(&repo, remote.name())?,
    };
    remote.update_tips(
      None,
      git2::RemoteUpdateFlags::UPDATE_FETCHHEAD,
      download_tags.map_or(git2::AutotagOption::Unspecified, Into::into),
      Some(&reflog_msg),
    )?;
    if prune {
      remote.prune(None)?;
    }
    let after = LocalReference::list(&repo)?;
    updates.borrow_mut().extend(LocalReference::updates(&before, &after));
    Ok(())
  }
}

/// When `FETCH_HEAD` was last written, and its size. libgit2 truncates the file once the download has finished, before
/// it updates the first reference.
fn fetch_head_stamp(repo_path: &Path) -> Option<(SystemTime, u64)> {
  let metadata = std::fs::metadata(repo_path.join("FETCH_HEAD")).ok()?;
  Some((metadata.modified().ok()?, metadata.len()))
}

/// Whether libgit2 prunes after a fetch that does not say so itself.
fn configured_prune(repo: &git2::Repository, remote: Option<&str>) -> std::result::Result<bool, git2::Error> {
  let config = repo.config()?.snapshot()?;
  let keys = remote
    .map(|x| format!("remote.{x}.prune"))
    .into_iter()
    .chain(["fetch.prune".to_string()]);
  for key in keys {
    match config.get_bool(&key) {
      Err(e) if e.code() == git2::ErrorCode::NotFound => {}
      result => return result,
    }
  }
  Ok(false)
}

struct LocalReference {
  id: git2::Oid,
  is_symbolic: bool,
}

impl LocalReference {
  /// References by name, without those whose name is not valid UTF-8 and those that resolve to nothing.
  fn list(repo: &git2::Repository) -> std::result::Result<HashMap<String, Self>, git2::Error> {
    let mut references = HashMap::new();
    for reference in repo.references()? {
      let reference = reference?;
      let id = reference.resolve().ok().and_then(|x| x.target());
      if let (Some(name), Some(id)) = (reference.name(), id) {
        let is_symbolic = reference.kind() == Some(git2::ReferenceType::Symbolic);
        references.insert(name.to_string(), Self { id, is_symbolic });
      }
    }
    Ok(references)
  }

  /// Leaves out symbolic references: a fetch never writes one, but its id follows the reference it names.
  fn updates(before: &HashMap<String, Self>, after: &HashMap<String, Self>) -> Vec<ReferenceUpdate> {
    let written = after.iter().filter(|(_, x)| !x.is_symbolic).map(|(name, x)| {
      let old_id = before.get(name).map_or(git2::Oid::zero(), |x| x.id);
      (name, old_id, x.id)
    });
    let deleted = before
      .iter()
      .filter(|(name, x)| !x.is_symbolic && !after.contains_key(*name))
      .map(|(name, x)| (name, x.id, git2::Oid::zero()));
    written
      .chain(deleted)
      .filter(|(_, old_id, new_id)| old_id != new_id)
      .map(|(name, old_id, new_id)| ReferenceUpdate {
        refname: name.clone(),
        old_id,
        new_id,
      })
      .collect()
  }
}

#[napi]
impl Task for FetchRemoteTask {
  type Output = FetchResult;
  type JsValue = FetchResult;

  fn compute(&mut self) -> Result<Self::Output> {
    let callback_error = CallbackError::default();
    let updates = RefCell::default();
    let default_options = FetchOptions::default();
    let fetch = self.options.as_ref().and_then(|x| x.fetch.as_ref());
    let fetch = fetch.unwrap_or(&default_options);
    let has_update_tips = fetch.callbacks.as_ref().is_some_and(|x| x.update_tips.is_some());
    // git2 also panics with a `Utf8Error` on the host name of a certificate, while it still connects or downloads.
    let has_certificate_check = fetch.callbacks.as_ref().is_some_and(|x| x.certificate_check.is_some());
    let stamp = has_certificate_check.then(|| fetch_head_stamp(&self.repo_path));
    let has_downloaded = || stamp.is_none_or(|x| x != fetch_head_stamp(&self.repo_path));
    let mut fetch_options = fetch.to_git2_fetch_options_recording(Some(&self.repo_path), &callback_error, &updates)?;
    let reflog_msg = match &self.options {
      Some(FetchRemoteOptions {
        reflog_msg: Some(reflog_msg),
        ..
      }) => Some(reflog_msg.as_str()),
      _ => None,
    };
    let result = run(&self.remote, true, &callback_error, |remote| {
      let result = catch_unwind(AssertUnwindSafe(|| {
        remote.fetch(&self.refspecs, Some(&mut fetch_options), reflog_msg)
      }));
      match result {
        Ok(result) => result,
        Err(panic) if !has_update_tips && panic_message(panic.as_ref()).contains("Utf8Error") && has_downloaded() => {
          self.finish_unrecorded(remote, &updates)
        }
        Err(panic) => resume_unwind(panic),
      }
    })
    .map_err(|e| fetch.restore_callback_failure(e));
    drop(fetch_options);
    callback_error.check(result)?;
    Ok(FetchResult {
      references: combine_updates(updates.into_inner()),
    })
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    Err(crate::error::reject(env, err))
  }

  fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
    Ok(output)
  }
}

pub struct PushRemoteTask {
  remote: Hold<Mutex<RemoteSlot>>,
  repo_path: PathBuf,
  refspecs: Vec<String>,
  options: PushOptions,
}

#[napi]
impl Task for PushRemoteTask {
  type Output = PushResult;
  type JsValue = PushResult;

  fn compute(&mut self) -> Result<Self::Output> {
    let callback_error = CallbackError::default();
    let references = RefCell::default();
    let mut push_options = self
      .options
      .to_git2_push_options(&self.repo_path, &callback_error, &references)?;
    let result = run(&self.remote, true, &callback_error, |remote| {
      stoppable(|| remote.push(&self.refspecs, Some(&mut push_options)))
    })
    .map_err(|e| self.options.restore_callback_failure(e));
    drop(push_options);
    callback_error.check(result)?;
    let references = references.into_inner();
    if self.options.allow_rejected != Some(true) {
      ensure_none_rejected(&references)?;
    }
    Ok(PushResult { references })
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    Err(crate::error::reject(env, err))
  }

  fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
    Ok(output)
  }
}

/// The redirect policy of `http.followRedirects`. git2 always sends one, which makes libgit2 ignore the config.
pub(crate) fn configured_redirect(mut config: git2::Config) -> crate::Result<RemoteRedirect> {
  let config = config.snapshot()?;
  match config.get_str("http.followRedirects") {
    Ok(value) if value.eq_ignore_ascii_case("initial") => Ok(RemoteRedirect::Initial),
    Ok(value) => Ok(match git2::Config::parse_bool(value)? {
      true => RemoteRedirect::All,
      false => RemoteRedirect::None,
    }),
    Err(e) if e.code() == git2::ErrorCode::NotFound => Ok(RemoteRedirect::Initial),
    Err(e) => Err(e.into()),
  }
}

fn ensure_none_rejected(references: &[PushReferenceResult]) -> crate::Result<()> {
  let rejected = references
    .iter()
    .filter(|x| x.status.is_some())
    .cloned()
    .collect::<Vec<_>>();
  if rejected.is_empty() {
    return Ok(());
  }
  let reasons = rejected
    .iter()
    .map(|x| format!("{} ({})", x.refname, x.status.as_deref().unwrap_or_default()))
    .collect::<Vec<_>>();
  Err(crate::Error::PushRejected {
    message: format!(
      "the remote rejected {} of {} references: {}",
      rejected.len(),
      references.len(),
      reasons.join(", ")
    ),
    references: rejected,
  })
}

pub struct PruneRemoteTask {
  remote: Hold<Mutex<RemoteSlot>>,
  repo_path: PathBuf,
  options: Option<PruneOptions>,
}

#[napi]
impl Task for PruneRemoteTask {
  type Output = ();
  type JsValue = ();

  fn compute(&mut self) -> Result<Self::Output> {
    let callbacks = match &self.options {
      Some(PruneOptions {
        credential: Some(cred), ..
      }) => {
        cred.validate()?;
        let mut callbacks = git2::RemoteCallbacks::new();
        cred.install(&mut callbacks, Some(&self.repo_path));
        Some(callbacks)
      }
      _ => None,
    };
    lock(&self.remote).inner.prune(callbacks).map_err(crate::Error::from)?;
    Ok(())
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    Err(crate::error::reject(env, err))
  }

  fn resolve(&mut self, _env: Env, _output: Self::Output) -> Result<Self::JsValue> {
    Ok(())
  }
}

#[napi(object, object_to_js = false)]
#[derive(Default)]
/// Options for `Remote.defaultBranch()`.
///
/// `customHeaders` and `followRedirects` of `FetchOptions` are not available, because git2 only takes them for a
/// transfer.
pub struct DefaultBranchOptions {
  /// Credential to authenticate with, or a function that returns one. See `FetchOptions.credential`.
  #[napi(
    ts_type = "Credential | ((args: CredentialCallbackArgs) => Credential | null | undefined | Promise<Credential | null | undefined>)"
  )]
  pub credential: Option<CredentialOption>,
  /// Nothing is transferred, so only the callbacks about the connection, such as `certificateCheck`, are called.
  pub callbacks: Option<RemoteCallbacks>,
  /// Set the proxy options to use for the connection.
  pub proxy: Option<ProxyOptions>,
}

pub struct GetRemoteDefaultBranchTask {
  remote: Hold<Mutex<RemoteSlot>>,
  repo_path: PathBuf,
  options: DefaultBranchOptions,
}

#[napi]
impl Task for GetRemoteDefaultBranchTask {
  type Output = String;
  type JsValue = String;

  fn compute(&mut self) -> Result<Self::Output> {
    let DefaultBranchOptions {
      credential,
      callbacks: user_callbacks,
      proxy,
    } = &self.options;
    let callback_error = CallbackError::default();
    let mut callbacks = git2::RemoteCallbacks::new();
    if let Some(cred) = credential {
      cred.validate()?;
      cred.install(&mut callbacks, Some(&self.repo_path));
    }
    callbacks.apply(user_callbacks.as_ref(), &callback_error, git2::Direction::Fetch);
    let proxy = proxy.as_ref().map(ProxyOptions::to_git2_proxy_options).transpose()?;
    let result = run(&self.remote, false, &callback_error, |remote| {
      remote
        .connect_auth(git2::Direction::Fetch, Some(callbacks), proxy)?
        .default_branch()
    })
    .map_err(|e| match user_callbacks {
      Some(cbs) => cbs.restore_failure(e),
      None => e,
    });
    let buf = callback_error.check(result)?;
    let branch = std::str::from_utf8(&buf).map_err(crate::Error::from)?.to_string();
    Ok(branch)
  }

  fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
    Err(crate::error::reject(env, err))
  }

  fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
    Ok(output.to_owned())
  }
}

#[napi]
/// A class representing a [remote][1] of a git repository.
///
/// [1]: https://git-scm.com/book/en/Git-Basics-Working-with-Remotes
pub struct Remote {
  inner: Shared<Mutex<RemoteSlot>>,
  repo_path: PathBuf,
}

/// The libgit2 remote behind a [`Remote`]. While an operation runs on it, a copy takes its place.
struct RemoteSlot {
  inner: git2::Remote<'static>,
  /// A copy lacks the connection and the active refspecs that `prune()` needs.
  is_copy: bool,
}

// SAFETY: a remote may move between threads, and only the thread that holds the lock or has taken it out uses it.
// Of its repository it uses the config, the references and the objects, which libgit2 guards with locks of its own.
unsafe impl Send for RemoteSlot {}

impl RemoteSlot {
  fn new(inner: git2::Remote<'static>) -> Mutex<Self> {
    Mutex::new(Self { inner, is_copy: false })
  }
}

/// Hold the guard only for work that neither uses the network nor waits on JavaScript, because the
/// JavaScript thread takes this lock too.
fn lock(slot: &Mutex<RemoteSlot>) -> MutexGuard<'_, RemoteSlot> {
  slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Run a network operation without holding the lock. libgit2 keeps the connection and the active
/// refspecs in the remote, so two operations must never run on the same one.
///
/// A panic becomes an error, so that the caller can still pass the result through `CallbackError::check()`.
///
/// `updates_refspecs` tells whether success leaves the remote ready for `prune()` even if it was a copy.
fn run<T>(
  remote: &Mutex<RemoteSlot>,
  updates_refspecs: bool,
  callback_error: &CallbackError,
  operation: impl FnOnce(&mut git2::Remote<'static>) -> std::result::Result<T, git2::Error>,
) -> std::result::Result<T, git2::Error> {
  let mut taken = {
    let mut slot = lock(remote);
    let copy = RemoteSlot {
      inner: slot.inner.clone(),
      is_copy: true,
    };
    std::mem::replace(&mut *slot, copy)
  };
  let result = catch_unwind(AssertUnwindSafe(|| operation(&mut taken.inner)));
  let succeeded = matches!(result, Ok(Ok(_)));
  let updated = updates_refspecs && succeeded;
  // libgit2 would reuse a connection that a callback interrupted, with its unread data and marked as cancelled.
  let is_interrupted = !succeeded && callback_error.has_stopped_work();
  let mut slot = lock(remote);
  if updated || (slot.is_copy && !taken.is_copy && !is_interrupted) {
    taken.is_copy = false;
    *slot = taken;
  }
  drop(slot);
  result.unwrap_or_else(|panic| Err(git2::Error::from_str(&panic_message(panic.as_ref()))))
}

#[napi]
impl Remote {
  #[napi(catch_unwind)]
  /// Get the remote's name.
  ///
  /// @category Remote/Methods
  /// @signature
  /// ```ts
  /// class Remote {
  ///   name(): string | null;
  /// }
  /// ```
  ///
  /// @returns Returns `null` if this remote has not yet been named.
  /// @throws Throws error if the name is not valid utf-8.
  pub fn name(&self) -> crate::Result<Option<String>> {
    let name = match lock(&*self.inner.get()?).inner.name_bytes() {
      Some(bytes) => Some(std::str::from_utf8(bytes)?.to_string()),
      None => None,
    };
    Ok(name)
  }

  #[napi(catch_unwind)]
  /// Get the remote's URL.
  ///
  /// @category Remote/Methods
  /// @signature
  /// ```ts
  /// class Remote {
  ///   url(): string;
  /// }
  /// ```
  ///
  /// @throws Throws error if the URL is not valid utf-8.
  pub fn url(&self) -> crate::Result<String> {
    let url = std::str::from_utf8(lock(&*self.inner.get()?).inner.url_bytes())?.to_string();
    Ok(url)
  }

  #[napi(catch_unwind)]
  /// Get the remote's push URL.
  ///
  /// @category Remote/Methods
  /// @signature
  /// ```ts
  /// class Remote {
  ///   pushUrl(): string | null;
  /// }
  /// ```
  ///
  /// @returns Returns `null` if push url not exists.
  /// @throws Throws error if the URL is not valid utf-8.
  pub fn push_url(&self) -> crate::Result<Option<String>> {
    let push_url = match lock(&*self.inner.get()?).inner.pushurl_bytes() {
      Some(bytes) => Some(std::str::from_utf8(bytes)?.to_string()),
      None => None,
    };
    Ok(push_url)
  }

  #[napi(catch_unwind)]
  /// List all refspecs.
  ///
  /// Filter refspec if has not valid `src` or `dst` with utf-8.
  ///
  /// @category Remote/Methods
  /// @signature
  /// ```ts
  /// class Remote {
  ///   refspecs(): Refspec[];
  /// }
  /// ```
  ///
  /// @returns List all refspecs.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('/path/to/repo');
  /// const remote = repo.getRemote('origin');
  ///
  /// // Retrieving the Refspecs configured for this remote
  /// const refspecs = remote.refspecs();
  /// console.log(refspecs[0]);
  /// // For the "+refs/heads/*:refs/remotes/origin/*" Refspec
  /// // {
  /// //   "direction": "Fetch",
  /// //   "src": "refs/heads/*",
  /// //   "dst": "refs/remotes/origin/*",
  /// //   "force": true
  /// // }
  /// ```
  pub fn refspecs(&self) -> crate::Result<Vec<Refspec>> {
    Ok(
      lock(&*self.inner.get()?)
        .inner
        .refspecs()
        .filter_map(|x| Refspec::try_from(x).ok())
        .collect::<Vec<_>>(),
    )
  }

  #[napi(catch_unwind)]
  /// Download new data and update tips.
  ///
  /// Convenience function to connect to a remote, download the data, disconnect and update the remote-tracking branches.
  ///
  /// Do not change the config of the repository until the returned promise settles: it is read on another thread, and a
  /// change at the same time can crash the process.
  ///
  /// @category Remote/Methods
  /// @signature
  /// ```ts
  /// class Remote {
  ///   fetch(
  ///     refspecs: string[],
  ///     options?: FetchRemoteOptions | null | undefined,
  ///     signal?: AbortSignal | null | undefined,
  ///   ): Promise<FetchResult>;
  /// }
  /// ```
  ///
  /// @param {string[]} refspecs - Refspecs to fetch from remote.
  /// @param {FetchRemoteOptions} [options] - Options for fetch remote.
  /// @param {AbortSignal} [signal] Abort signal.
  ///
  /// @returns The local references the fetch created, moved or deleted, including tags. `references` is empty if
  /// nothing changed, or if the fetch only wrote `FETCH_HEAD`. References whose name is not valid UTF-8 are left out.
  ///
  /// @throws Throws an `InvalidArg` error if `options.fetch.credential` is missing a field required by its `type`
  /// (`privateKeyPath` for `SSHKeyFromPath`, `privateKey` for `SSHKey`, `password` for `Plain`,
  /// `username` for `Username`),
  /// even if the remote does not require authentication. Throws an error if the fetch fails. With an
  /// `updateTips` callback, that includes a change of a reference whose name is not valid UTF-8. References updated before
  /// the error stay updated.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('/path/to/repo');
  /// const remote = repo.getRemote('origin');
  ///
  /// // Fetching data from the "main" branch
  /// await remote.fetch(['main']);
  ///
  /// // Providing an empty array fetches data using the default Refspec configured for the remote
  /// await remote.fetch([]);
  /// ```
  ///
  /// Find out what the fetch changed.
  ///
  /// ```ts
  /// const { references } = await remote.fetch([], { fetch: { prune: 'On' } });
  /// const created = references.filter(({ oldId }) => oldId == null);
  /// const deleted = references.filter(({ newId }) => newId == null);
  /// ```
  ///
  /// Pick a credential when the remote asks for one.
  ///
  /// ```ts
  /// await remote.fetch(['main'], {
  ///   fetch: {
  ///     credential: ({ url, usernameFromUrl, allowedTypes }) => {
  ///       if (allowedTypes.includes('SSHKeyFromAgent')) {
  ///         return { type: 'SSHKeyFromAgent', username: usernameFromUrl ?? 'git' };
  ///       }
  ///       // Return `null` to give up.
  ///       return { type: 'Plain', password: tokenFor(new URL(url).host) };
  ///     },
  ///   },
  /// });
  /// ```
  pub fn fetch(
    &self,
    refspecs: Vec<String>,
    options: Option<OptionsArg<FetchRemoteOptions>>,
    signal: Option<AbortSignal>,
  ) -> AsyncTask<FetchRemoteTask> {
    let task = self.inner.hold().map(|remote| FetchRemoteTask {
      repo_path: self.repo_path.clone(),
      remote,
      refspecs,
      options: options.map(|x| x.0),
    });
    AsyncTask::try_with_optional_signal(task, signal)
  }

  #[napi(catch_unwind)]
  /// Perform a push.
  ///
  /// Perform all the steps for a push.
  /// If no refspecs are passed, then the configured refspecs will be used.
  ///
  /// Do not change the config of the repository until the returned promise settles: it is read on another thread, and a
  /// change at the same time can crash the process.
  ///
  /// @category Remote/Methods
  /// @signature
  /// ```ts
  /// class Remote {
  ///   push(
  ///     refspecs: string[],
  ///     options?: PushOptions | null | undefined,
  ///     signal?: AbortSignal | null | undefined,
  ///   ): Promise<PushResult>;
  /// }
  /// ```
  ///
  /// @param {string[]} refspecs - Refspecs to push to remote.
  /// @param {PushOptions} [options] - Options for push remote.
  /// @param {AbortSignal} [signal] Abort signal.
  ///
  /// @returns What the remote did with each reference.
  ///
  /// @throws Throws an `InvalidArg` error if `options.credential` is missing a field required by its `type`
  /// (`privateKeyPath` for `SSHKeyFromPath`, `privateKey` for `SSHKey`, `password` for `Plain`,
  /// `username` for `Username`),
  /// even if the remote does not require authentication. Throws an error if the push fails, or if the remote
  /// rejects any reference (for example in a hook) and `options.allowRejected` is not `true`. The latter is a
  /// `PushRejectedError`, whose `references` are the rejected ones. The other references of that push may still have
  /// been updated.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('/path/to/repo');
  /// const remote = repo.getRemote('origin');
  ///
  /// // Push the local "main" branch to the remote "other" branch
  /// await remote.push(['refs/heads/main:refs/heads/other']);
  ///
  /// // Push with credential.
  /// await remote.push(['refs/heads/main:refs/heads/other'], {
  ///   credential: {
  ///     type: 'Plain',
  ///     password: '<personal access token>',
  ///   },
  /// });
  /// ```
  ///
  /// Find out which references the remote rejected.
  ///
  /// ```ts
  /// const { references } = await remote.push(['refs/heads/main', 'refs/heads/topic'], { allowRejected: true });
  /// const rejected = references.filter(({ status }) => status != null);
  /// ```
  pub fn push(
    &self,
    refspecs: Vec<String>,
    options: Option<OptionsArg<PushOptions>>,
    signal: Option<AbortSignal>,
  ) -> AsyncTask<PushRemoteTask> {
    let task = self.inner.hold().map(|remote| PushRemoteTask {
      repo_path: self.repo_path.clone(),
      remote,
      refspecs,
      options: options.map(|x| x.0).unwrap_or_default(),
    });
    AsyncTask::try_with_optional_signal(task, signal)
  }

  #[napi(catch_unwind)]
  /// Prune tracking refs that are no longer present on remote.
  ///
  /// Compares with the references the remote had when this `Remote` last connected to it, so call `fetch([])` first.
  /// Do so again after a signal or an error in a callback interrupted a call.
  ///
  /// @category Remote/Methods
  /// @signature
  /// ```ts
  /// class Remote {
  ///   prune(options?: PruneOptions | null | undefined, signal?: AbortSignal | null | undefined): Promise<void>;
  /// }
  /// ```
  ///
  /// @param {PruneOptions} [options] - Options for prune remote.
  /// @param {AbortSignal} [signal] Abort signal.
  ///
  /// @throws Throws an `InvalidArg` error if `options.credential` is missing a field required by its `type`
  /// (`privateKeyPath` for `SSHKeyFromPath`, `privateKey` for `SSHKey`, `password` for `Plain`,
  /// `username` for `Username`),
  /// even if the remote does not require authentication. Throws an error if the prune fails.
  pub fn prune(
    &self,
    options: Option<OptionsArg<PruneOptions>>,
    signal: Option<AbortSignal>,
  ) -> AsyncTask<PruneRemoteTask> {
    let task = self.inner.hold().map(|remote| PruneRemoteTask {
      repo_path: self.repo_path.clone(),
      remote,
      options: options.map(|x| x.0),
    });
    AsyncTask::try_with_optional_signal(task, signal)
  }

  #[napi(catch_unwind)]
  /// Get the remote’s default branch.
  ///
  /// This connects to the remote and asks for the branch. It does not fetch any data.
  ///
  /// @category Remote/Methods
  /// @signature
  /// ```ts
  /// class Remote {
  ///   defaultBranch(
  ///     options?: DefaultBranchOptions | null | undefined,
  ///     signal?: AbortSignal | null | undefined,
  ///   ): Promise<string>;
  /// }
  /// ```
  ///
  /// @param {DefaultBranchOptions} [options] - Options for the connection to the remote. Unlike `fetch()`, it cannot set custom headers
  /// or redirects.
  /// @param {AbortSignal} [signal] Abort signal.
  /// @returns Default branch name.
  ///
  /// @throws Throws an `InvalidArg` error if `options.credential` is missing a field required by its `type`.
  /// Throws an error if the connection fails.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('/path/to/repo');
  /// const remote = repo.getRemote('origin');
  ///
  /// const branch = await remote.defaultBranch();
  /// console.log(branch); // "refs/heads/main"
  ///
  /// // Ask a remote that requires authentication
  /// await remote.defaultBranch({ credential: { type: 'Plain', password: '<personal access token>' } });
  /// ```
  pub fn default_branch(
    &self,
    options: Option<OptionsArg<DefaultBranchOptions>>,
    signal: Option<AbortSignal>,
  ) -> AsyncTask<GetRemoteDefaultBranchTask> {
    let task = self.inner.hold().map(|remote| GetRemoteDefaultBranchTask {
      repo_path: self.repo_path.clone(),
      remote,
      options: options.map(|x| x.0).unwrap_or_default(),
    });
    AsyncTask::try_with_optional_signal(task, signal)
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// List all remotes for a given repository
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   remoteNames(): string[];
  /// }
  /// ```
  ///
  /// @returns All remote names for this repository.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('/path/to/repo');
  /// console.log(repo.remoteNames()); // ["origin"]
  /// ```
  pub fn remote_names(&self) -> crate::Result<Vec<String>> {
    let remotes = self
      .inner
      .get()?
      .remotes()
      .map(|names| names.into_iter().flatten().map(|x| x.to_owned()).collect::<Vec<_>>())?;
    Ok(remotes)
  }

  #[napi(catch_unwind)]
  /// Get remote from repository.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   getRemote(name: string): Remote;
  /// }
  /// ```
  ///
  /// @returns Remote instance.
  /// @throws Throws error if remote does not exist.
  pub fn get_remote(&self, name: String) -> crate::Result<Remote> {
    Ok(Remote {
      inner: self.inner.derive(|repo| repo.find_remote(&name).map(RemoteSlot::new))?,
      repo_path: self.inner.get()?.path().to_path_buf(),
    })
  }

  #[napi(catch_unwind)]
  /// Find remote from repository.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   findRemote(name: string): Remote | null;
  /// }
  /// ```
  ///
  /// @returns Returns `null` if remote does not exist.
  /// @throws Throws the same error as `getRemote` for any other failure, such as an invalid name or refspec.
  pub fn find_remote(&self, name: String) -> crate::Result<Option<Remote>> {
    find(self.get_remote(name))
  }

  #[napi(catch_unwind)]
  /// Add a remote with the default fetch refspec to the repository’s configuration.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   createRemote(name: string, url: string, options?: CreateRemoteOptions | null | undefined): Remote;
  /// }
  /// ```
  ///
  /// @param {string} name - The name of the remote.
  /// @param {string} url - Remote url.
  /// @param {CreateRemoteOptions} [options] - Options for creating remote.
  /// @returns Created remote.
  pub fn create_remote(
    &self,
    name: String,
    url: String,
    options: Option<CreateRemoteOptions>,
  ) -> crate::Result<Remote> {
    let fetch_refspec = options.and_then(|x| x.fetch_refspec);
    let inner = self.inner.derive(|repo| {
      match fetch_refspec {
        Some(refspec) => repo.remote_with_fetch(&name, &url, &refspec),
        None => repo.remote(&name, &url),
      }
      .map(RemoteSlot::new)
    })?;
    Ok(Remote {
      inner,
      repo_path: self.inner.get()?.path().to_path_buf(),
    })
  }
}
