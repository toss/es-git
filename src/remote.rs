use crate::js::{AwaitedAnswer, AwaitedCallback, JsCallback, JsCallbackExt};
use crate::repository::Repository;
use napi::bindgen_prelude::*;
use napi::{JsValue, ValueType};
use napi_derive::napi;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};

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
/// A interface to represent git credentials in libgit2.
pub struct Credential {
  pub r#type: CredentialType,
  pub username: Option<String>,
  pub public_key_path: Option<String>,
  pub public_key: Option<String>,
  pub private_key_path: Option<String>,
  pub private_key: Option<String>,
  pub passphrase: Option<String>,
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
    match self.repo_path {
      Some(path) => git2::Repository::open(path)?.config(),
      None => git2::Config::open_default(),
    }
  }
}

impl Credential {
  pub(crate) fn to_git2_cred(&self, request: &CredentialRequest<'_>) -> std::result::Result<git2::Cred, git2::Error> {
    // The match below unwraps the required fields, and a panic there would abort the process.
    if let Some((field_name, credential_type)) = self.missing_required_field() {
      return Err(git2::Error::from_str(&required_credential_field_message(
        field_name,
        credential_type,
      )));
    }
    let fallback = "git".to_string();
    let cred = match self.r#type {
      CredentialType::Username => git2::Cred::username(self.username.as_deref().unwrap_or("git")),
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
      CredentialType::SSHKeyFromAgent => {
        git2::Cred::ssh_key_from_agent(self.username.to_owned().unwrap_or(fallback).as_ref())
      }
      CredentialType::SSHKeyFromPath => git2::Cred::ssh_key(
        self.username.to_owned().unwrap_or(fallback).as_ref(),
        self.public_key_path.as_ref().map(Path::new),
        Path::new(&self.private_key_path.to_owned().unwrap()),
        self.passphrase.as_ref().map(String::as_ref),
      ),
      CredentialType::SSHKey => git2::Cred::ssh_key_from_memory(
        self.username.to_owned().unwrap_or(fallback).as_ref(),
        self.public_key.as_ref().map(String::as_ref),
        &self.private_key.to_owned().unwrap(),
        self.passphrase.as_ref().map(String::as_ref),
      ),
      CredentialType::Plain => git2::Cred::userpass_plaintext(
        self.username.to_owned().unwrap_or(fallback).as_ref(),
        &self.password.to_owned().unwrap(),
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
  /// Answer the credential requests of `callbacks`. `repo_path` is the git directory whose config a
  /// `CredentialHelper` credential reads; `None` reads the global config.
  pub(crate) fn install<'a>(&'a self, callbacks: &mut git2::RemoteCallbacks<'a>, repo_path: Option<&'a Path>) {
    match self {
      Self::Static(cred) => {
        callbacks.credentials(move |url, username_from_url, _allowed| {
          cred.to_git2_cred(&CredentialRequest {
            url,
            username_from_url,
            repo_path,
          })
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

impl Credential {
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

#[napi(string_enum = "camelCase")]
#[derive(Copy, Clone)]
/// Type of an SSH host key.
///
/// - `rsa` : `ssh-rsa`.
/// - `dss` : `ssh-dss`.
/// - `ecdsa256` : `ecdsa-sha2-nistp256`.
/// - `ecdsa384` : `ecdsa-sha2-nistp384`.
/// - `ecdsa521` : `ecdsa-sha2-nistp521`.
/// - `ed25519` : `ssh-ed25519`.
/// - `unknown` : A type libgit2 does not know.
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

#[napi(discriminant = "type", discriminant_case = "camelCase", object_from_js = false)]
/// Certificate or host key the remote presented, passed to a certificate check callback.
///
/// - `x509` : TLS certificate of an HTTPS remote. `data` is the DER encoded certificate.
/// - `hostkey` : Host key of an SSH remote. Each hash and the raw key are present only when the SSH
///   transport provides them.
// One value is built per connection and handed straight to JavaScript, so its size does not matter.
#[allow(clippy::large_enum_variant)]
pub enum Certificate {
  X509 {
    data: Uint8Array,
  },
  Hostkey {
    hostkey_type: Option<SshHostKeyType>,
    md5: Option<Uint8Array>,
    sha1: Option<Uint8Array>,
    sha256: Option<Uint8Array>,
    hostkey: Option<Uint8Array>,
  },
}

impl Certificate {
  fn from_git2(cert: &git2::cert::Cert<'_>) -> Option<Self> {
    if let Some(x509) = cert.as_x509() {
      return Some(Self::X509 {
        data: Uint8Array::from(x509.data()),
      });
    }
    let hostkey = cert.as_hostkey()?;
    Some(Self::Hostkey {
      hostkey_type: hostkey.hostkey_type().map(SshHostKeyType::from),
      md5: hostkey.hash_md5().map(|x| Uint8Array::from(&x[..])),
      sha1: hostkey.hash_sha1().map(|x| Uint8Array::from(&x[..])),
      sha256: hostkey.hash_sha256().map(|x| Uint8Array::from(&x[..])),
      hostkey: hostkey.hostkey().map(Uint8Array::from),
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
  pub(crate) fn to_git2_proxy_options(&self) -> git2::ProxyOptions<'static> {
    let mut proxy_options = git2::ProxyOptions::new();
    if let Some(true) = self.auto {
      proxy_options.auto();
    }
    if let Some(url) = &self.url {
      proxy_options.url(url);
    }
    proxy_options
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
  pub received_bytes: u32,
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
      received_bytes: progress.received_bytes() as u32,
    }
  }
}

#[napi(string_enum = "snake_case")]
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

pub type TransferProgress = JsCallback<RemoteTransferProgress>;
pub type SidebandProgress = JsCallback<Uint8Array>;
pub type UpdateTips = JsCallback<FnArgs<(String, String, String)>>;
pub type PushUpdateReference = JsCallback<FnArgs<(String, Option<String>)>>;
pub type PushTransferProgress = JsCallback<FnArgs<(u32, u32, u32)>>;
pub type PackProgress = JsCallback<FnArgs<(PackBuilderStage, u32, u32)>>;
pub type PushNegotiation = JsCallback<Vec<PushUpdate>>;

#[napi(object, object_to_js = false)]
pub struct RemoteCallbacks {
  /// Called with transfer progress during fetch.
  #[napi(ts_type = "(data: RemoteTransferProgress) => void")]
  pub transfer_progress: Option<TransferProgress>,
  /// Textual progress from the remote.
  ///
  /// Text sent over the progress side-band will be passed to this function
  /// (this is the 'counting objects' output).
  #[napi(ts_type = "(data: Uint8Array) => void")]
  pub sideband_progress: Option<SidebandProgress>,
  /// Each time a reference is updated locally, the callback will be called
  /// with information about it.
  #[napi(ts_type = "(refname: string, oldId: string, newId: string) => void")]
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
  /// Set a callback to get invoked for each updated reference on a push.
  ///
  /// The first argument to the callback is the name of the reference and the
  /// second is a status message sent by the server. If the status is not `null`
  /// then the push was rejected.
  #[napi(ts_type = "(refname: string, status: string | null) => void")]
  pub push_update_reference: Option<PushUpdateReference>,
  /// The callback through which progress of push transfer is monitored
  #[napi(ts_type = "(current: number, total: number, bytes: number) => void")]
  pub push_transfer_progress: Option<PushTransferProgress>,
  /// Function to call with progress information during pack building.
  ///
  /// Be aware that this is called inline with pack building operations,
  /// so performance may be affected.
  #[napi(ts_type = "(stage: PackBuilderStage, current: number, total: number) => void")]
  pub pack_progress: Option<PackProgress>,
  /// The callback is called once between the negotiation step and the upload.
  ///
  /// The argument to the callback is a slice containing the updates which
  /// will be sent as commands to the destination.
  #[napi(ts_type = "(update: PushUpdate[]) => void")]
  pub push_negotiation: Option<PushNegotiation>,
}

#[napi(object, object_to_js = false)]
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
  pub callbacks: Option<RemoteCallbacks>,
  /// Set the proxy options to use for the fetch operation.
  pub proxy: Option<ProxyOptions>,
  /// Set whether to perform a prune after the fetch.
  pub prune: Option<FetchPrune>,
  /// Set fetch depth, a value less or equal to 0 is interpreted as pull
  /// everything (effectively the same as not declaring a limit depth).
  pub depth: Option<i32>,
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

trait ApplyRemoteCallbacks {
  fn apply(&mut self, cbs: &RemoteCallbacks) -> &mut Self;
}

impl<'a> ApplyRemoteCallbacks for git2::RemoteCallbacks<'a> {
  fn apply(&mut self, cbs: &RemoteCallbacks) -> &mut Self {
    if let Some(cb) = &cbs.transfer_progress {
      self.transfer_progress({
        let cb = cb.clone();
        move |progress| {
          let _ = cb.invoke(RemoteTransferProgress::from(progress));
          true
        }
      });
    }
    if let Some(cb) = &cbs.sideband_progress {
      self.sideband_progress({
        let cb = cb.clone();
        move |data| {
          let _ = cb.invoke(Uint8Array::from(data));
          true
        }
      });
    }
    if let Some(cb) = &cbs.update_tips {
      self.update_tips({
        let cb = cb.clone();
        move |refname, old_oid, new_oid| {
          let refname = refname.to_string();
          let old_oid = old_oid.to_string();
          let new_oid = new_oid.to_string();
          let _ = cb.invoke((refname, old_oid, new_oid).into());
          true
        }
      });
    }
    if let Some(cb) = &cbs.certificate_check {
      let cb = cb.clone();
      self.certificate_check(move |cert, host| cb.check(cert, host));
    }
    if let Some(cb) = &cbs.push_update_reference {
      self.push_update_reference({
        let cb = cb.clone();
        move |refname, status| {
          let _ = cb.invoke((refname.to_string(), status.map(|x| x.to_string())).into());
          Ok(())
        }
      });
    }
    if let Some(cb) = &cbs.push_transfer_progress {
      let cb = cb.clone();
      self.push_transfer_progress(move |current, total, bytes| {
        let _ = cb.invoke((current as u32, total as u32, bytes as u32).into());
      });
    }
    if let Some(cb) = &cbs.pack_progress {
      let cb = cb.clone();
      self.pack_progress(move |stage, current, total| {
        let _ = cb.invoke((stage.into(), current as u32, total as u32).into());
      });
    }
    if let Some(cb) = &cbs.push_negotiation {
      let cb = cb.clone();
      self.push_negotiation(move |update| {
        let updates = update.iter().map(PushUpdate::from).collect::<Vec<_>>();
        let _ = cb.invoke(updates);
        Ok(())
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

/// The error a callback in `fetch` failed with, in place of the error libgit2 reported for that failure.
pub(crate) fn restore_fetch_callback_failure(fetch: Option<&FetchOptions>, error: git2::Error) -> git2::Error {
  match fetch.and_then(|x| x.callbacks.as_ref()) {
    Some(cbs) => cbs.restore_failure(error),
    None => error,
  }
}

impl<'a> FetchOptions {
  /// `repo_path` is the git directory whose config a `CredentialHelper` credential reads; `None` reads
  /// the global config.
  pub(crate) fn to_git2_fetch_options(&'a self, repo_path: Option<&'a Path>) -> git2::FetchOptions<'a> {
    let mut fetch = git2::FetchOptions::new();
    let mut callbacks = git2::RemoteCallbacks::new();
    if let Some(cred) = &self.credential {
      cred.install(&mut callbacks, repo_path);
    }
    if let Some(cbs) = &self.callbacks {
      callbacks.apply(cbs);
    }
    fetch.remote_callbacks(callbacks);
    if let Some(proxy) = &self.proxy {
      fetch.proxy_options(proxy.to_git2_proxy_options());
    }
    if let Some(prune) = self.prune {
      fetch.prune(prune.into());
    }
    if let Some(depth) = self.depth {
      fetch.depth(depth);
    }
    if let Some(download_tags) = self.download_tags {
      fetch.download_tags(download_tags.into());
    }
    if let Some(follow_redirects) = self.follow_redirects {
      fetch.follow_redirects(follow_redirects.into());
    }
    if let Some(custom_headers) = &self.custom_headers {
      fetch.custom_headers(&custom_headers.iter().map(|x| x.as_str()).collect::<Vec<_>>());
    }
    fetch
  }
}

#[napi(object, object_to_js = false)]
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
}

impl<'a> PushOptions {
  /// The error a callback failed with, in place of the error libgit2 reported for that failure.
  pub(crate) fn restore_callback_failure(&self, error: git2::Error) -> git2::Error {
    match &self.callbacks {
      Some(cbs) => cbs.restore_failure(error),
      None => error,
    }
  }

  /// `repo_path` is the git directory whose config a `CredentialHelper` credential reads.
  pub(crate) fn to_git2_push_options(&'a self, repo_path: &'a Path) -> git2::PushOptions<'a> {
    let mut push = git2::PushOptions::new();
    let mut callbacks = git2::RemoteCallbacks::new();
    if let Some(cred) = &self.credential {
      cred.install(&mut callbacks, Some(repo_path));
    }
    if let Some(cbs) = &self.callbacks {
      callbacks.apply(cbs);
    }
    push.remote_callbacks(callbacks);
    if let Some(proxy) = &self.proxy {
      push.proxy_options(proxy.to_git2_proxy_options());
    }
    if let Some(pb_parallelism) = self.pb_parallelism {
      push.packbuilder_parallelism(pb_parallelism);
    }
    if let Some(follow_redirects) = self.follow_redirects {
      push.follow_redirects(follow_redirects.into());
    }
    if let Some(custom_headers) = &self.custom_headers {
      push.custom_headers(&custom_headers.iter().map(|x| x.as_str()).collect::<Vec<_>>());
    }
    if let Some(remote_options) = &self.remote_options {
      push.remote_push_options(&remote_options.iter().map(|x| x.as_str()).collect::<Vec<_>>());
    }
    push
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
  remote: RwLock<Reference<Remote>>,
  repo_path: PathBuf,
  refspecs: Vec<String>,
  options: Option<FetchRemoteOptions>,
}

unsafe impl Send for FetchRemoteTask {}

#[napi]
impl Task for FetchRemoteTask {
  type Output = ();
  type JsValue = ();

  fn compute(&mut self) -> Result<Self::Output> {
    let mut remote = self
      .remote
      .write()
      .map_err(|e| Error::new(Status::GenericFailure, format!("{e}")))?;
    let fetch = self.options.as_ref().and_then(|x| x.fetch.as_ref());
    let mut fetch_options = fetch.map(|x| x.to_git2_fetch_options(Some(&self.repo_path)));
    let reflog_msg = match &self.options {
      Some(FetchRemoteOptions {
        reflog_msg: Some(reflog_msg),
        ..
      }) => Some(reflog_msg.as_str()),
      _ => None,
    };
    remote
      .inner
      .fetch(&self.refspecs, fetch_options.as_mut(), reflog_msg)
      .map_err(|e| restore_fetch_callback_failure(fetch, e))
      .map_err(crate::Error::from)?;
    Ok(())
  }

  fn resolve(&mut self, _env: Env, _output: Self::Output) -> Result<Self::JsValue> {
    Ok(())
  }
}

pub struct PushRemoteTask {
  remote: RwLock<Reference<Remote>>,
  repo_path: PathBuf,
  refspecs: Vec<String>,
  options: Option<PushOptions>,
}

unsafe impl Send for PushRemoteTask {}

#[napi]
impl Task for PushRemoteTask {
  type Output = ();
  type JsValue = ();

  fn compute(&mut self) -> Result<Self::Output> {
    let mut remote = self
      .remote
      .write()
      .map_err(|e| Error::new(Status::GenericFailure, format!("{e}")))?;
    let mut push_options = self.options.as_ref().map(|x| x.to_git2_push_options(&self.repo_path));
    remote
      .inner
      .push(&self.refspecs, push_options.as_mut())
      .map_err(|e| match &self.options {
        Some(options) => options.restore_callback_failure(e),
        None => e,
      })
      .map_err(crate::Error::from)?;
    Ok(())
  }

  fn resolve(&mut self, _env: Env, _output: Self::Output) -> Result<Self::JsValue> {
    Ok(())
  }
}

pub struct PruneRemoteTask {
  remote: RwLock<Reference<Remote>>,
  repo_path: PathBuf,
  options: Option<PruneOptions>,
}

unsafe impl Send for PruneRemoteTask {}

#[napi]
impl Task for PruneRemoteTask {
  type Output = ();
  type JsValue = ();

  fn compute(&mut self) -> Result<Self::Output> {
    let mut remote = self
      .remote
      .write()
      .map_err(|e| Error::new(Status::GenericFailure, format!("{e}")))?;
    let callbacks = match &self.options {
      Some(PruneOptions {
        credential: Some(cred), ..
      }) => {
        let mut callbacks = git2::RemoteCallbacks::new();
        cred.install(&mut callbacks, Some(&self.repo_path));
        Some(callbacks)
      }
      _ => None,
    };
    remote.inner.prune(callbacks).map_err(crate::Error::from)?;
    Ok(())
  }

  fn resolve(&mut self, _env: Env, _output: Self::Output) -> Result<Self::JsValue> {
    Ok(())
  }
}

pub struct GetRemoteDefaultBranchTask {
  remote: RwLock<Reference<Remote>>,
}

unsafe impl Send for GetRemoteDefaultBranchTask {}

#[napi]
impl Task for GetRemoteDefaultBranchTask {
  type Output = String;
  type JsValue = String;

  fn compute(&mut self) -> Result<Self::Output> {
    let mut remote = self
      .remote
      .write()
      .map_err(|e| Error::new(Status::GenericFailure, format!("{e}")))?;
    remote
      .inner
      .connect(git2::Direction::Fetch)
      .map_err(crate::Error::from)?;
    let buf = remote.inner.default_branch().map_err(crate::Error::from)?;
    let branch = std::str::from_utf8(&buf).map_err(crate::Error::from)?.to_string();
    remote.inner.disconnect().map_err(crate::Error::from)?;
    Ok(branch)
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
  pub(crate) inner: SharedReference<Repository, git2::Remote<'static>>,
}

#[napi]
impl Remote {
  #[napi]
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
    let name = match self.inner.name_bytes() {
      Some(bytes) => Some(std::str::from_utf8(bytes)?.to_string()),
      None => None,
    };
    Ok(name)
  }

  #[napi]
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
    let url = std::str::from_utf8(self.inner.url_bytes())?.to_string();
    Ok(url)
  }

  #[napi]
  /// Get the remote's URL.
  ///
  /// @category Remote/Methods
  /// @signature
  /// ```ts
  /// class Remote {
  ///   pushurl(): string | null;
  /// }
  /// ```
  ///
  /// @returns Returns `null` if push url not exists.
  /// @throws Throws error if the URL is not valid utf-8.
  pub fn pushurl(&self) -> crate::Result<Option<String>> {
    let pushurl = match self.inner.pushurl_bytes() {
      Some(bytes) => Some(std::str::from_utf8(bytes)?.to_string()),
      None => None,
    };
    Ok(pushurl)
  }

  #[napi]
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
  pub fn refspecs(&self) -> Vec<Refspec> {
    self
      .inner
      .refspecs()
      .filter_map(|x| Refspec::try_from(x).ok())
      .collect::<Vec<_>>()
  }

  #[napi]
  /// Download new data and update tips.
  ///
  /// Convenience function to connect to a remote, download the data, disconnect and update the remote-tracking branches.
  ///
  /// @category Remote/Methods
  /// @signature
  /// ```ts
  /// class Remote {
  ///   fetch(
  ///     refspecs: string[],
  ///     options?: FetchRemoteOptions | null | undefined,
  ///     signal?: AbortSignal | null | undefined,
  ///   ): Promise<void>;
  /// }
  /// ```
  ///
  /// @param {string[]} refspecs - Refspecs to fetch from remote.
  /// @param {FetchRemoteOptions} [options] - Options for fetch remote.
  /// @param {AbortSignal} [signal] Abort signal.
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
    env: Env,
    self_ref: Reference<Remote>,
    refspecs: Vec<String>,
    options: Option<FetchRemoteOptions>,
    signal: Option<AbortSignal>,
  ) -> Result<AsyncTask<FetchRemoteTask>> {
    Ok(AsyncTask::with_optional_signal(
      FetchRemoteTask {
        repo_path: self.repo_path(env)?,
        remote: RwLock::new(self_ref),
        refspecs,
        options,
      },
      signal,
    ))
  }

  #[napi]
  /// Perform a push.
  ///
  /// Perform all the steps for a push.
  /// If no refspecs are passed, then the configured refspecs will be used.
  ///
  /// @category Remote/Methods
  /// @signature
  /// ```ts
  /// class Remote {
  ///   push(
  ///     refspecs: string[],
  ///     options?: PushOptions | null | undefined,
  ///     signal?: AbortSignal | null | undefined,
  ///   ): Promise<void>;
  /// }
  /// ```
  ///
  /// @param {string[]} refspecs - Refspecs to push to remote.
  /// @param {FetchRemoteOptions} [options] - Options for push remote.
  /// @param {AbortSignal} [signal] Abort signal.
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
  pub fn push(
    &self,
    env: Env,
    self_ref: Reference<Remote>,
    refspecs: Vec<String>,
    options: Option<PushOptions>,
    signal: Option<AbortSignal>,
  ) -> Result<AsyncTask<PushRemoteTask>> {
    Ok(AsyncTask::with_optional_signal(
      PushRemoteTask {
        repo_path: self.repo_path(env)?,
        remote: RwLock::new(self_ref),
        refspecs,
        options,
      },
      signal,
    ))
  }

  #[napi]
  /// Prune tracking refs that are no longer present on remote.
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
  pub fn prune(
    &self,
    env: Env,
    self_ref: Reference<Remote>,
    options: Option<PruneOptions>,
    signal: Option<AbortSignal>,
  ) -> Result<AsyncTask<PruneRemoteTask>> {
    Ok(AsyncTask::with_optional_signal(
      PruneRemoteTask {
        repo_path: self.repo_path(env)?,
        remote: RwLock::new(self_ref),
        options,
      },
      signal,
    ))
  }

  fn repo_path(&self, env: Env) -> Result<PathBuf> {
    Ok(self.inner.clone_owner(env)?.inner.path().to_path_buf())
  }

  #[napi]
  /// Get the remote’s default branch.
  ///
  /// The `fetch` operation from the remote is also performed.
  ///
  /// @category Remote/Methods
  /// @signature
  /// ```ts
  /// class Remote {
  ///   defaultBranch(signal?: AbortSignal | null | undefined): Promise<string>;
  /// }
  /// ```
  ///
  /// @param {AbortSignal} [signal] Abort signal.
  /// @returns Default branch name.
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
  /// ```
  pub fn default_branch(
    &self,
    self_ref: Reference<Remote>,
    signal: Option<AbortSignal>,
  ) -> AsyncTask<GetRemoteDefaultBranchTask> {
    AsyncTask::with_optional_signal(
      GetRemoteDefaultBranchTask {
        remote: RwLock::new(self_ref),
      },
      signal,
    )
  }
}

#[napi]
impl Repository {
  #[napi]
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
      .remotes()
      .map(|names| names.into_iter().flatten().map(|x| x.to_owned()).collect::<Vec<_>>())?;
    Ok(remotes)
  }

  #[napi]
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
  pub fn get_remote(&self, this: Reference<Repository>, env: Env, name: String) -> crate::Result<Remote> {
    let remote = Remote {
      inner: this.share_with(env, move |repo| {
        repo
          .inner
          .find_remote(&name)
          .map_err(crate::Error::from)
          .map_err(|e| e.into())
      })?,
    };
    Ok(remote)
  }

  #[napi]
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
  pub fn find_remote(&self, this: Reference<Repository>, env: Env, name: String) -> Option<Remote> {
    self.get_remote(this, env, name).ok()
  }

  #[napi]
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
    this: Reference<Repository>,
    env: Env,
    name: String,
    url: String,
    options: Option<CreateRemoteOptions>,
  ) -> crate::Result<Remote> {
    let remote = Remote {
      inner: this.share_with(env, move |repo| {
        if let Some(CreateRemoteOptions {
          fetch_refspec: Some(refspec),
        }) = options
        {
          repo.inner.remote_with_fetch(&name, &url, &refspec)
        } else {
          repo.inner.remote(&name, &url)
        }
        .map_err(crate::Error::from)
        .map_err(|e| e.into())
      })?,
    };
    Ok(remote)
  }
}
