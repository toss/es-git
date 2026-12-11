use crate::js::WaitableCallback;
use crate::repository::Repository;
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, RwLock};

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
#[derive(Copy, Clone)]
pub enum CredentialType {
  Default,
  SSHKeyFromAgent,
  SSHKeyFromPath,
  SSHKey,
  Plain,
}

#[napi(object)]
#[derive(Clone)]
/// An interface to represent git credentials in libgit2.
///
/// `SSHKeyFromPath` requires `privateKeyPath`, `SSHKey` requires `privateKey`, and
/// `Plain` requires `password` (an empty password is allowed). The username defaults
/// to `"git"`. Public keys and passphrases are optional.
///
/// Credentials are validated before connecting, even for public or local remotes
/// that do not require authentication. Omit `credential` when authentication is not needed.
pub struct Credential {
  pub r#type: CredentialType,
  /// Username. Defaults to `"git"`.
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
      _ => None,
    }
  }

  // Required-field checks are defensive: options conversion calls validate() before
  // installing the callback, so these checks cannot fail through the public APIs.
  pub(crate) fn to_git2_cred(&self) -> std::result::Result<git2::Cred, git2::Error> {
    let username = self.username();
    let cred = match self.r#type {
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

#[cfg(test)]
mod credential_tests {
  use super::{Credential, CredentialType};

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
    let git2_error = match credential.to_git2_cred() {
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
    assert!(ssh_key_from_path.to_git2_cred().is_ok());

    let mut ssh_key = credential(CredentialType::SSHKey);
    ssh_key.private_key = Some("private-key".to_string());
    assert!(ssh_key.to_git2_cred().is_ok());

    let mut plain = credential(CredentialType::Plain);
    plain.password = Some("password".to_string());
    assert!(plain.to_git2_cred().is_ok());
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
/// If a callback throws, no further callback is called, the operation stops
/// and its promise rejects with the thrown error. A thrown value that is not an
/// `Error` is wrapped in one, with the value as its `cause`. libgit2 cannot be stopped
/// from `pushTransferProgress` or `packProgress`, so after a throw there the
/// push may still complete before the promise rejects.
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
  // TODO: certificate_check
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
  pub credential: Option<Credential>,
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
  /// what it throws. Returns `true` if the operation may continue.
  fn run<Args>(&self, callback: &WaitableCallback<Args>, args: Args) -> bool
  where
    Args: 'static + Send + JsValuesTupleIntoVec,
  {
    let mut slot = self.lock();
    if slot.is_some() {
      return false;
    }
    match callback.invoke_and_wait(args) {
      Some(err) => {
        *slot = Some(err);
        false
      }
      None => true,
    }
  }

  /// Returns the error a callback threw, if any, ahead of the operation's own result.
  pub(crate) fn check<T>(&self, result: std::result::Result<T, git2::Error>) -> crate::Result<T> {
    if let Some(err) = self.lock().take() {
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
  fn apply(&mut self, cbs: &RemoteCallbacks, errors: &CallbackError) -> &mut Self;
}

impl<'a> ApplyRemoteCallbacks for git2::RemoteCallbacks<'a> {
  fn apply(&mut self, cbs: &RemoteCallbacks, errors: &CallbackError) -> &mut Self {
    if let Some(cb) = &cbs.transfer_progress {
      let (cb, errors) = (cb.clone(), errors.clone());
      self.transfer_progress(move |progress| errors.run(&cb, RemoteTransferProgress::from(progress)));
    }
    if let Some(cb) = &cbs.sideband_progress {
      let (cb, errors) = (cb.clone(), errors.clone());
      self.sideband_progress(move |data| errors.run(&cb, Uint8Array::from(data)));
    }
    if let Some(cb) = &cbs.update_tips {
      let (cb, errors) = (cb.clone(), errors.clone());
      self.update_tips(move |refname, old_oid, new_oid| {
        let args = (refname.to_string(), old_oid.to_string(), new_oid.to_string());
        errors.run(&cb, args.into())
      });
    }
    if let Some(cb) = &cbs.push_update_reference {
      let (cb, errors) = (cb.clone(), errors.clone());
      self.push_update_reference(move |refname, status| {
        let args = (refname.to_string(), status.map(|x| x.to_string()));
        match errors.run(&cb, args.into()) {
          true => Ok(()),
          false => Err(stop_with_callback_error()),
        }
      });
    }
    if let Some(cb) = &cbs.push_transfer_progress {
      let (cb, errors) = (cb.clone(), errors.clone());
      self.push_transfer_progress(move |current, total, bytes| {
        #[expect(
          clippy::cast_possible_truncation,
          reason = "libgit2 reports the counts as unsigned int"
        )]
        errors.run(&cb, (current as u32, total as u32, bytes as f64).into());
      });
    }
    if let Some(cb) = &cbs.pack_progress {
      let (cb, errors) = (cb.clone(), errors.clone());
      self.pack_progress(move |stage, current, total| {
        #[expect(clippy::cast_possible_truncation, reason = "libgit2 reports the counts as uint32_t")]
        errors.run(&cb, (stage.into(), current as u32, total as u32).into());
      });
    }
    if let Some(cb) = &cbs.push_negotiation {
      let (cb, errors) = (cb.clone(), errors.clone());
      self.push_negotiation(move |update| {
        let updates = update.iter().map(PushUpdate::from).collect::<Vec<_>>();
        match errors.run(&cb, updates) {
          true => Ok(()),
          false => Err(stop_with_callback_error()),
        }
      });
    }
    self
  }
}

impl<'a> FetchOptions {
  pub(crate) fn to_git2_fetch_options(&'a self, errors: &CallbackError) -> Result<git2::FetchOptions<'a>> {
    let mut fetch = git2::FetchOptions::new();
    let mut callbacks = git2::RemoteCallbacks::new();
    if let Some(cred) = &self.credential {
      cred.validate()?;
      // TODO: support credential callback
      callbacks.credentials(move |_url, _username, _cred| cred.to_git2_cred());
    }
    if let Some(cbs) = &self.callbacks {
      callbacks.apply(cbs, errors);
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
    Ok(fetch)
  }
}

#[napi(object, object_to_js = false)]
/// Options to control the behavior of a git push.
pub struct PushOptions {
  pub credential: Option<Credential>,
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
  pub(crate) fn to_git2_push_options(&'a self, errors: &CallbackError) -> Result<git2::PushOptions<'a>> {
    let mut push = git2::PushOptions::new();
    let mut callbacks = git2::RemoteCallbacks::new();
    if let Some(cred) = &self.credential {
      cred.validate()?;
      // TODO: support credential callback
      callbacks.credentials(move |_url, _username, _cred| cred.to_git2_cred());
    }
    if let Some(cbs) = &self.callbacks {
      callbacks.apply(cbs, errors);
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

#[napi(object)]
pub struct PruneOptions {
  pub credential: Option<Credential>,
}

pub struct FetchRemoteTask {
  remote: RwLock<Reference<Remote>>,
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
    let callback_error = CallbackError::default();
    let mut fetch_options = match &self.options {
      Some(FetchRemoteOptions { fetch: Some(fetch), .. }) => Some(fetch.to_git2_fetch_options(&callback_error)?),
      _ => None,
    };
    let reflog_msg = match &self.options {
      Some(FetchRemoteOptions {
        reflog_msg: Some(reflog_msg),
        ..
      }) => Some(reflog_msg.as_str()),
      _ => None,
    };
    let result = remote.inner.fetch(&self.refspecs, fetch_options.as_mut(), reflog_msg);
    callback_error.check(result)?;
    Ok(())
  }

  fn resolve(&mut self, _env: Env, _output: Self::Output) -> Result<Self::JsValue> {
    Ok(())
  }
}

pub struct PushRemoteTask {
  remote: RwLock<Reference<Remote>>,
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
    let callback_error = CallbackError::default();
    let mut push_options = self
      .options
      .as_ref()
      .map(|x| x.to_git2_push_options(&callback_error))
      .transpose()?;
    let result = remote.inner.push(&self.refspecs, push_options.as_mut());
    callback_error.check(result)?;
    Ok(())
  }

  fn resolve(&mut self, _env: Env, _output: Self::Output) -> Result<Self::JsValue> {
    Ok(())
  }
}

pub struct PruneRemoteTask {
  remote: RwLock<Reference<Remote>>,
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
        cred.validate()?;
        let mut callbacks = git2::RemoteCallbacks::new();
        callbacks.credentials(move |_url, _username, _cred| cred.to_git2_cred());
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
  /// @throws Throws an `InvalidArg` error if `options.fetch.credential` is missing a field required by its `type`
  /// (`privateKeyPath` for `SSHKeyFromPath`, `privateKey` for `SSHKey`, `password` for `Plain`),
  /// even if the remote does not require authentication. Throws an error if the fetch fails.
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
  pub fn fetch(
    &self,
    self_ref: Reference<Remote>,
    refspecs: Vec<String>,
    options: Option<FetchRemoteOptions>,
    signal: Option<AbortSignal>,
  ) -> AsyncTask<FetchRemoteTask> {
    AsyncTask::with_optional_signal(
      FetchRemoteTask {
        remote: RwLock::new(self_ref),
        refspecs,
        options,
      },
      signal,
    )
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
  /// @param {PushOptions} [options] - Options for push remote.
  /// @param {AbortSignal} [signal] Abort signal.
  ///
  /// @throws Throws an `InvalidArg` error if `options.credential` is missing a field required by its `type`
  /// (`privateKeyPath` for `SSHKeyFromPath`, `privateKey` for `SSHKey`, `password` for `Plain`),
  /// even if the remote does not require authentication. Throws an error if the push fails.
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
    self_ref: Reference<Remote>,
    refspecs: Vec<String>,
    options: Option<PushOptions>,
    signal: Option<AbortSignal>,
  ) -> AsyncTask<PushRemoteTask> {
    AsyncTask::with_optional_signal(
      PushRemoteTask {
        remote: RwLock::new(self_ref),
        refspecs,
        options,
      },
      signal,
    )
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
  ///
  /// @throws Throws an `InvalidArg` error if `options.credential` is missing a field required by its `type`
  /// (`privateKeyPath` for `SSHKeyFromPath`, `privateKey` for `SSHKey`, `password` for `Plain`),
  /// even if the remote does not require authentication. Throws an error if the prune fails.
  pub fn prune(
    &self,
    self_ref: Reference<Remote>,
    options: Option<PruneOptions>,
    signal: Option<AbortSignal>,
  ) -> AsyncTask<PruneRemoteTask> {
    AsyncTask::with_optional_signal(
      PruneRemoteTask {
        remote: RwLock::new(self_ref),
        options,
      },
      signal,
    )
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
