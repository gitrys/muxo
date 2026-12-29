//! Suspending a server by SSH (Inventar 10.2, 10.4, D51). Muxo makes its own ed25519 key per server
//! and, with the user's password once, appends it to `~/.ssh/authorized_keys` restricted to the
//! one suspend command (`restrict,command="…"`). The password is never kept; the private key lives
//! in the system keyring. The user confirms the server's host key at the first contact, before Muxo
//! logs in; after that only the same key is accepted.
//!
//! russh is async; each action runs on a small tokio runtime of its own, so callers stay plain
//! blocking code (the app runs them on a background thread).

use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use russh::client::{self, AuthResult, Handle, KeyboardInteractiveAuthResponse};
use russh::keys::ssh_key::LineEnding;
use russh::keys::{
    Algorithm, HashAlg, PrivateKey, PrivateKeyWithHashAlg, PublicKey, PublicKeyOrCertificate,
};
use russh::{ChannelMsg, Disconnect, MethodKind};
use serde::Serialize;
use specta::Type;

use super::{Server, SharedServers, SuspendPermission, lock};
use crate::AppError;
use crate::secrets::{SecretVault, StoreError};

/// How long connecting and logging in may take.
const LOGIN_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the command on the server may take to answer.
const COMMAND_TIMEOUT: Duration = Duration::from_secs(15);
/// A server may ask several keyboard-interactive rounds; more than this is not a password login.
const MAX_PROMPT_ROUNDS: usize = 5;

/// The name of a server's key in the keyring.
fn entry_name(id: u32) -> String {
    format!("ssh-key-server-{id}")
}

/// The start of the comment of Muxo's key on the server; the server's id follows. Also given to
/// the window (D86), whose setup guide removes the key by it.
pub const KEY_COMMENT_PREFIX: &str = "muxo-server-";

/// The comment of Muxo's key on the server, to find its line in authorized_keys.
pub fn key_comment(id: u32) -> String {
    format!("{KEY_COMMENT_PREFIX}{id}")
}

/// The line for `~/.ssh/authorized_keys`: the key may only run the suspend command, with no
/// shell, no forwarding and no terminal (`restrict`).
pub fn authorized_line(server: &Server, public_key: &str) -> String {
    format!(
        "restrict,command=\"{}\" {public_key}",
        server.suspend_via.command()
    )
}

/// The private keys of the servers, in the keyring.
pub struct SshKeys {
    vault: Arc<dyn SecretVault>,
}

impl SshKeys {
    pub fn new(vault: Arc<dyn SecretVault>) -> SshKeys {
        SshKeys { vault }
    }

    fn get(&self, id: u32) -> Result<Option<String>, AppError> {
        self.vault
            .entry(&entry_name(id))
            .get()
            .map_err(|e| keyring_error(&e, "read"))
    }

    fn set(&self, id: u32, key: &str) -> Result<(), AppError> {
        self.vault
            .entry(&entry_name(id))
            .set(key)
            .map_err(|e| keyring_error(&e, "save"))
    }

    /// The key of server `id`, for a backup with keys (D201); `None` when the keyring has none.
    pub fn key(&self, id: u32) -> Result<Option<String>, AppError> {
        self.get(id)
    }

    /// Keeps the key of server `id` from a backup (D201).
    pub fn adopt(&self, id: u32, key: &str) -> Result<(), AppError> {
        self.set(id, key)
    }

    /// Whether the keyring has the key of server `id` (D192); an error when it cannot be read.
    pub fn has_key(&self, id: u32) -> Result<bool, AppError> {
        self.get(id).map(|key| key.is_some())
    }

    /// Forgets the key of server `id`; a missing key or keyring is no error.
    pub fn forget(&self, id: u32) -> Result<(), AppError> {
        match self.vault.entry(&entry_name(id)).delete() {
            Ok(()) | Err(StoreError::Unavailable(_)) => Ok(()),
            Err(e) => Err(keyring_error(&e, "remove")),
        }
    }
}

fn keyring_error(e: &StoreError, action: &str) -> AppError {
    match e {
        StoreError::Unavailable(reason) => AppError::InvalidState(format!(
            "No system keyring was found ({reason}), so Muxo cannot keep the SSH key of a server. \
             On Linux, a Secret Service such as GNOME Keyring or KeePassXC keeps it."
        )),
        StoreError::Failed(reason) => AppError::Internal(format!(
            "The keyring could not {action} the SSH key of the server: {reason}."
        )),
    }
}

/// What a suspend ended with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SuspendOutcome {
    /// The server answered that the command succeeded.
    Confirmed,
    /// The connection ended without an answer, as it does when the server falls asleep at once.
    ConnectionLost,
}

/// The key of server `id` from the keyring; a new one, kept there first, when there is none.
/// Returns it and whether it was made now. Without a keyring nothing is made, so nothing on the
/// server can depend on a key that is lost.
fn key_of(keys: &SshKeys, server: &Server) -> Result<(PrivateKey, bool), AppError> {
    if let Some(pem) = keys.get(server.id)? {
        let key = PrivateKey::from_openssh(pem.as_bytes()).map_err(|e| {
            AppError::InvalidState(format!(
                "The SSH key of {} in the keyring cannot be read ({e}). Reset and set it up again.",
                server.name
            ))
        })?;
        return Ok((key, false));
    }
    let mut key = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519)
        .map_err(|e| AppError::Internal(format!("No SSH key could be made: {e}.")))?;
    key.set_comment(key_comment(server.id));
    let private = key
        .to_openssh(LineEnding::LF)
        .map_err(|e| AppError::Internal(format!("The SSH key could not be written: {e}.")))?;
    keys.set(server.id, &private)?;
    Ok((key, true))
}

fn public_line(server: &Server, key: &PrivateKey) -> Result<String, AppError> {
    let public = key
        .public_key()
        .to_openssh()
        .map_err(|e| AppError::Internal(format!("The SSH key could not be written: {e}.")))?;
    Ok(authorized_line(server, &public))
}

/// The authorized_keys line of server `id`, to add by hand on a server that takes no passwords
/// over SSH. Makes the key (in the keyring) when there is none yet; [`confirm`] finishes.
pub fn key_line(servers: &SharedServers, keys: &SshKeys, id: u32) -> Result<String, AppError> {
    let server = ssh_server(servers, id)?;
    let (key, _) = key_of(keys, &server)?;
    public_line(&server, &key)
}

/// The host key of a server Muxo meets for the first time, for the user to compare.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HostKey {
    /// "SHA256:…", as `ssh-keygen -l` writes it.
    pub fingerprint: String,
    /// As in the key file, e.g. "ssh-ed25519".
    pub algorithm: String,
}

/// Asks server `id` for its host key without logging in; `None` when Muxo remembers one from the
/// setup, which then is the only one it accepts.
pub fn unknown_host_key(servers: &SharedServers, id: u32) -> Result<Option<HostKey>, AppError> {
    let server = ssh_server(servers, id)?;
    if server.host_key.is_some() {
        return Ok(None);
    }
    let seen = run(async {
        let (session, seen) = connect_with(&server, Expected::Any).await?;
        let _ = session.disconnect(Disconnect::ByApplication, "", "").await;
        Ok(seen)
    })?;
    Ok(Some(HostKey {
        fingerprint: seen.fingerprint(HashAlg::Sha256).to_string(),
        algorithm: seen.algorithm().as_str().to_owned(),
    }))
}

/// Finishes a setup by hand: logs in with the key whose line the user added, remembers the host
/// key and marks the server ready. `confirmed` as in [`set_up`]. Returns its fingerprint.
pub fn confirm(
    servers: &SharedServers,
    keys: &SshKeys,
    id: u32,
    confirmed: Option<&str>,
) -> Result<String, AppError> {
    let server = ssh_server(servers, id)?;
    if keys.get(id)?.is_none() {
        return Err(AppError::InvalidState(format!(
            "{} has no key to check yet. Show the line for authorized_keys first.",
            server.name
        )));
    }
    let expected = expected(&server, confirmed)?;
    let (key, _) = key_of(keys, &server)?;
    let host_key = run(async {
        let (mut session, seen) = connect_with(&server, expected).await?;
        login_with_key(&mut session, &server, Arc::new(key)).await?;
        let _ = session.disconnect(Disconnect::ByApplication, "", "").await;
        Ok(seen)
    })?;
    mark_ready(servers, &server, &host_key)
}

/// Sets up suspend for server `id` with the user's `password`, used once and not kept: takes the
/// server's key (made and kept in the keyring first when there is none), appends it to
/// authorized_keys and logs in with it to check. `confirmed` is the fingerprint the user confirmed
/// (from [`unknown_host_key`]); the password goes to no other machine. Returns the fingerprint.
pub fn set_up(
    servers: &SharedServers,
    keys: &SshKeys,
    id: u32,
    password: &str,
    confirmed: Option<&str>,
) -> Result<String, AppError> {
    let server = ssh_server(servers, id)?;
    let expected = expected(&server, confirmed)?;
    // Into the keyring first: without one, nothing is changed on the server.
    let (key, made) = key_of(keys, &server)?;
    let line = public_line(&server, &key)?;
    let key = Arc::new(key);
    let result = run(async {
        let (mut session, seen) = connect_with(&server, expected).await?;
        login_with_password(&mut session, &server, password).await?;
        let (status, errors) = exec(&session, &install_command(&line)).await?;
        let _ = session.disconnect(Disconnect::ByApplication, "", "").await;
        if status != Some(0) {
            return Err(AppError::ToolFailed(format!(
                "The key could not be added to ~/.ssh/authorized_keys on {} ({}).",
                server.name,
                describe_failure(status, &errors)
            )));
        }
        // Log in with the new key, so "ready" means it works.
        let (mut session, _) = connect_with(&server, Expected::Key(seen.clone())).await?;
        login_with_key(&mut session, &server, Arc::clone(&key)).await?;
        let _ = session.disconnect(Disconnect::ByApplication, "", "").await;
        Ok(seen)
    });
    let host_key = match result {
        Ok(host_key) => host_key,
        Err(e) => {
            // A key made for this attempt is dropped; one shown before may be on the server.
            if made && let Err(forget) = keys.forget(id) {
                log::warn!("The unused SSH key of server {id} stays in the keyring: {forget}");
            }
            return Err(e);
        }
    };
    mark_ready(servers, &server, &host_key)
}

fn mark_ready(
    servers: &SharedServers,
    server: &Server,
    host_key: &PublicKey,
) -> Result<String, AppError> {
    let fingerprint = host_key.fingerprint(HashAlg::Sha256).to_string();
    let openssh = host_key
        .to_openssh()
        .map_err(|e| AppError::Internal(format!("The host key could not be written: {e}.")))?;
    let mut list = lock(servers);
    list.set_host_key(server.id, &openssh)?;
    list.set_ssh_ready(server.id, true)?;
    log::info!("SSH suspend set up for {} ({fingerprint})", server.name);
    Ok(fingerprint)
}

/// Logs in with Muxo's key and leaves at once, without running anything: the key may only
/// suspend, so any command would put the server to sleep. Returns the host key fingerprint.
pub fn test(servers: &SharedServers, keys: &SshKeys, id: u32) -> Result<String, AppError> {
    let (server, key) = ready_server(servers, keys, id)?;
    run(async {
        let (mut session, seen) = connect_trusted(&server).await?;
        login_with_key(&mut session, &server, key).await?;
        let _ = session.disconnect(Disconnect::ByApplication, "", "").await;
        Ok(seen.fingerprint(HashAlg::Sha256).to_string())
    })
}

/// Runs the suspend command on server `id` with Muxo's key.
pub fn suspend(
    servers: &SharedServers,
    keys: &SshKeys,
    id: u32,
) -> Result<SuspendOutcome, AppError> {
    let (server, key) = ready_server(servers, keys, id)?;
    // What the attempt tells about the server's permission: `None` when it tells nothing (no
    // connection, a timeout, another failure).
    let mut learned = None;
    let result = run(async {
        let (mut session, _) = connect_trusted(&server).await?;
        login_with_key(&mut session, &server, key).await?;
        // The key's forced command runs whatever is asked; the same command reads best in logs.
        match exec(&session, server.suspend_via.command()).await {
            Ok((Some(0), _)) => Ok(SuspendOutcome::Confirmed),
            Ok((None, _)) => Ok(SuspendOutcome::ConnectionLost),
            Ok((status, errors)) => {
                if permission_missing(&errors) {
                    learned = Some(SuspendPermission::Missing);
                }
                Err(suspend_refused(&server, status, &errors))
            }
            // Asleep before it could answer: the online check tells for sure.
            Err(AppError::Io(_)) => Ok(SuspendOutcome::ConnectionLost),
            Err(e) => Err(e),
        }
    });
    if result.is_ok() {
        learned = Some(SuspendPermission::Ok);
    }
    if let Some(permission) = learned
        && let Err(e) = lock(servers).set_suspend_permission(id, permission)
    {
        log::warn!("What suspend showed about {} is not kept: {e}", server.name);
    }
    let outcome = result?;
    log::info!("Suspend sent to {}: {outcome:?}", server.name);
    Ok(outcome)
}

/// Puts server `id` to sleep once all jobs are done (D162), unless `minute` (after midnight) on
/// `weekday` (1 = Monday, this PC's local time) lies in one of its keep-on times (D165): then it
/// stays on, without any connection, and the message says which time. The server's own button
/// suspends regardless: a click is meant.
pub fn sleep_after_jobs(
    servers: &SharedServers,
    keys: &SshKeys,
    id: u32,
    weekday: u8,
    minute: u16,
) -> Result<SuspendOutcome, AppError> {
    {
        let list = lock(servers);
        let server = list.get(id)?;
        if let Some(time) = server.keep_on_at(weekday, minute) {
            log::info!(
                "{} stays on after the jobs: {} is a keep-on time",
                server.name,
                time.label()
            );
            return Err(AppError::InvalidState(format!(
                "{} stays on: {} is a keep-on time.",
                server.name,
                time.label()
            )));
        }
    }
    suspend(servers, keys, id)
}

/// Forgets the setup of server `id`: its key in the keyring and the host key. The line on the
/// server stays until removed there (the guide shows how).
pub fn reset(servers: &SharedServers, keys: &SshKeys, id: u32) -> Result<(), AppError> {
    keys.forget(id)?;
    lock(servers).set_ssh_ready(id, false)
}

fn ssh_server(servers: &SharedServers, id: u32) -> Result<Server, AppError> {
    let server = lock(servers).get(id)?.clone();
    if server.ssh_user.is_empty() {
        return Err(AppError::InvalidInput(format!(
            "{} has no SSH user yet. Enter it in Settings › Servers.",
            server.name
        )));
    }
    Ok(server)
}

fn ready_server(
    servers: &SharedServers,
    keys: &SshKeys,
    id: u32,
) -> Result<(Server, Arc<PrivateKey>), AppError> {
    let server = ssh_server(servers, id)?;
    let not_set_up = || {
        AppError::InvalidState(format!(
            "Suspend is not set up for {} yet. Set it up in Settings › Servers.",
            server.name
        ))
    };
    if !server.ssh_ready || server.host_key.is_none() {
        return Err(not_set_up());
    }
    let pem = keys.get(id)?.ok_or_else(not_set_up)?;
    let key = PrivateKey::from_openssh(pem.as_bytes()).map_err(|e| {
        AppError::InvalidState(format!(
            "The SSH key of {} in the keyring cannot be read ({e}). Reset and set it up again.",
            server.name
        ))
    })?;
    Ok((server, Arc::new(key)))
}

/// Runs `work` on a runtime of its own.
fn run<T>(work: impl Future<Output = Result<T, AppError>>) -> Result<T, AppError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .map_err(|e| AppError::Internal(format!("SSH could not start: {e}.")))?;
    runtime.block_on(work)
}

/// Which host key a connection accepts.
#[derive(Clone)]
enum Expected {
    /// Any: only to read it, never to log in.
    Any,
    /// The one with the fingerprint the user confirmed at the first contact.
    Confirmed(String),
    /// The one remembered at setup.
    Key(PublicKey),
}

impl Expected {
    fn accepts(&self, shown: &PublicKey) -> bool {
        match self {
            Expected::Any => true,
            Expected::Confirmed(fingerprint) => {
                shown.fingerprint(HashAlg::Sha256).to_string() == *fingerprint
            }
            Expected::Key(known) => known.key_data() == shown.key_data(),
        }
    }
}

/// What a login may accept: the host key remembered at setup, else the one the user confirmed. A
/// changed host key is refused until the setup is reset, also with a new confirmation.
fn expected(server: &Server, confirmed: Option<&str>) -> Result<Expected, AppError> {
    if server.host_key.is_some() {
        return remembered(server);
    }
    confirmed
        .map(|fingerprint| Expected::Confirmed(fingerprint.to_owned()))
        .ok_or_else(|| {
            AppError::InvalidState(format!(
                "The host key of {} is not confirmed yet. Compare its fingerprint first.",
                server.name
            ))
        })
}

fn remembered(server: &Server) -> Result<Expected, AppError> {
    let text = server.host_key.as_deref().unwrap_or_default();
    PublicKey::from_openssh(text)
        .map(Expected::Key)
        .map_err(|e| {
            AppError::InvalidState(format!(
                "The remembered host key of {} cannot be read ({e}). Reset and set it up again.",
                server.name
            ))
        })
}

/// Checks the server's host key and notes the one it showed.
struct HostCheck {
    expected: Expected,
    seen: Arc<Mutex<Option<PublicKey>>>,
}

impl client::Handler for HostCheck {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let PublicKeyOrCertificate::PublicKey { key, .. } = server_key else {
            return Ok(false);
        };
        *self.seen.lock().unwrap_or_else(PoisonError::into_inner) = Some(key.clone());
        Ok(self.expected.accepts(key))
    }
}

/// Connects accepting only the host key remembered at setup.
async fn connect_trusted(server: &Server) -> Result<(Handle<HostCheck>, PublicKey), AppError> {
    connect_with(server, remembered(server)?).await
}

/// Connects without logging in; returns the host key the server showed too.
async fn connect_with(
    server: &Server,
    expected: Expected,
) -> Result<(Handle<HostCheck>, PublicKey), AppError> {
    let seen = Arc::new(Mutex::new(None));
    let handler = HostCheck {
        expected: expected.clone(),
        seen: Arc::clone(&seen),
    };
    let config = Arc::new(client::Config::default());
    let target = (server.address.as_str(), server.ssh_port);
    let connected = tokio::time::timeout(LOGIN_TIMEOUT, client::connect(config, target, handler))
        .await
        .map_err(|_| {
            AppError::Io(format!(
                "{} did not answer on {}:{} within {} seconds.",
                server.name,
                server.address,
                server.ssh_port,
                LOGIN_TIMEOUT.as_secs()
            ))
        })?;
    let shown = seen.lock().unwrap_or_else(PoisonError::into_inner).clone();
    match connected {
        Ok(session) => {
            let shown = shown.ok_or_else(|| {
                AppError::Internal(format!("{} showed no host key.", server.name))
            })?;
            Ok((session, shown))
        }
        Err(e) => match (expected, shown) {
            (Expected::Key(known), Some(shown)) if known.key_data() != shown.key_data() => {
                Err(AppError::InvalidState(format!(
                    "The host key of {} has changed (now {}, set up with {}). If the server was \
                     reinstalled, reset its SSH setup and set it up again; otherwise another \
                     machine may be answering in its place.",
                    server.name,
                    shown.fingerprint(HashAlg::Sha256),
                    known.fingerprint(HashAlg::Sha256)
                )))
            }
            (expected @ Expected::Confirmed(_), Some(shown)) if !expected.accepts(&shown) => {
                Err(AppError::InvalidState(format!(
                    "{} now shows another host key ({}) than the one you confirmed. Nothing was \
                     sent. Another machine may be answering in its place.",
                    server.name,
                    shown.fingerprint(HashAlg::Sha256)
                )))
            }
            _ => Err(AppError::Io(format!(
                "SSH to {} ({}:{}) failed: {e}.",
                server.name, server.address, server.ssh_port
            ))),
        },
    }
}

/// Logs in with the password, by the methods the server offers: "password", or
/// "keyboard-interactive" for servers that take passwords only that way. Which ones it offers
/// is asked first (login "none", as OpenSSH does), so a refused password is told apart from a
/// server that takes no passwords at all.
async fn login_with_password(
    session: &mut Handle<HostCheck>,
    server: &Server,
    password: &str,
) -> Result<(), AppError> {
    let user = server.ssh_user.as_str();
    let failed = |e: russh::Error| login_error(server, &e);
    let methods = match timed(session.authenticate_none(user))
        .await?
        .map_err(failed)?
    {
        AuthResult::Success => return Ok(()),
        AuthResult::Failure {
            remaining_methods, ..
        } => remaining_methods,
    };
    let accepts_passwords = methods.contains(&MethodKind::Password)
        || methods.contains(&MethodKind::KeyboardInteractive);
    if !accepts_passwords {
        return Err(AppError::InvalidInput(format!(
            "{} does not accept passwords over SSH. Add Muxo's key to ~/.ssh/authorized_keys \
             yourself (the guide in Settings › Servers shows the line).",
            server.name
        )));
    }
    if methods.contains(&MethodKind::Password)
        && timed(session.authenticate_password(user, password))
            .await?
            .map_err(failed)?
            .success()
    {
        return Ok(());
    }
    if methods.contains(&MethodKind::KeyboardInteractive) {
        let mut reply = timed(session.authenticate_keyboard_interactive_start(user, None))
            .await?
            .map_err(failed)?;
        for _ in 0..MAX_PROMPT_ROUNDS {
            match reply {
                KeyboardInteractiveAuthResponse::Success => return Ok(()),
                KeyboardInteractiveAuthResponse::Failure { .. } => break,
                KeyboardInteractiveAuthResponse::InfoRequest { prompts, .. } => {
                    // Each hidden prompt is the password; shown ones (rare) get nothing.
                    let answers = prompts
                        .iter()
                        .map(|p| {
                            if p.echo {
                                String::new()
                            } else {
                                password.to_owned()
                            }
                        })
                        .collect();
                    reply = timed(session.authenticate_keyboard_interactive_respond(answers))
                        .await?
                        .map_err(failed)?;
                }
            }
        }
    }
    Err(AppError::InvalidInput(format!(
        "{} did not accept the password for {}. Check the user name and the password.",
        server.name, server.ssh_user
    )))
}

async fn login_with_key(
    session: &mut Handle<HostCheck>,
    server: &Server,
    key: Arc<PrivateKey>,
) -> Result<(), AppError> {
    let login = session.authenticate_publickey(
        server.ssh_user.as_str(),
        PrivateKeyWithHashAlg::new(key, None),
    );
    match timed(login).await?.map_err(|e| login_error(server, &e))? {
        AuthResult::Success => Ok(()),
        AuthResult::Failure { .. } => Err(AppError::InvalidState(format!(
            "{} did not accept Muxo's key for {}. Its line in ~/.ssh/authorized_keys may have \
             been removed: reset and set it up again.",
            server.name, server.ssh_user
        ))),
    }
}

fn login_error(server: &Server, e: &russh::Error) -> AppError {
    AppError::Io(format!("Logging in to {} failed: {e}.", server.name))
}

async fn timed<T>(work: impl Future<Output = T>) -> Result<T, AppError> {
    tokio::time::timeout(LOGIN_TIMEOUT, work)
        .await
        .map_err(|_| {
            AppError::Io(format!(
                "The server did not answer the login within {} seconds.",
                LOGIN_TIMEOUT.as_secs()
            ))
        })
}

/// Runs `command`; returns its exit status (`None` when the connection ended without one) and
/// what it wrote to stderr. A connection that cannot even start the command is an `Io` error.
async fn exec(
    session: &Handle<HostCheck>,
    command: &str,
) -> Result<(Option<u32>, String), AppError> {
    let lost = |e: russh::Error| AppError::Io(format!("The SSH session ended: {e}."));
    let mut channel = session.channel_open_session().await.map_err(lost)?;
    channel.exec(true, command).await.map_err(lost)?;
    let mut status = None;
    let mut errors = Vec::new();
    let reading = async {
        while let Some(message) = channel.wait().await {
            match message {
                ChannelMsg::ExitStatus { exit_status } => status = Some(exit_status),
                ChannelMsg::ExtendedData { data, .. } => errors.extend_from_slice(&data),
                _ => {}
            }
        }
    };
    if tokio::time::timeout(COMMAND_TIMEOUT, reading)
        .await
        .is_err()
        && status.is_none()
    {
        return Err(AppError::ToolFailed(format!(
            "The command on the server gave no answer within {} seconds.",
            COMMAND_TIMEOUT.as_secs()
        )));
    }
    Ok((status, String::from_utf8_lossy(&errors).trim().to_owned()))
}

/// The shell command that adds `line` to authorized_keys unless it is there already. A last line
/// without a line break gets one first, or Muxo's key would hang on the user's (D228). POSIX sh; the
/// line holds no single quote (a key, `restrict` and a fixed command).
fn install_command(line: &str) -> String {
    format!(
        "umask 077 && mkdir -p ~/.ssh && touch ~/.ssh/authorized_keys && \
         {{ grep -qxF '{line}' ~/.ssh/authorized_keys || {{ \
         [ -z \"$(tail -c 1 ~/.ssh/authorized_keys)\" ] || echo >> ~/.ssh/authorized_keys; \
         printf '%s\\n' '{line}' >> ~/.ssh/authorized_keys; }}; }}"
    )
}

fn describe_failure(status: Option<u32>, errors: &str) -> String {
    let code = status.map_or_else(|| "no exit status".to_owned(), |s| format!("exit {s}"));
    if errors.is_empty() {
        code
    } else {
        format!("{code}: {errors}")
    }
}

/// Whether systemctl or sudo refused for lack of the polkit or sudoers rule.
fn permission_missing(errors: &str) -> bool {
    let lower = errors.to_lowercase();
    [
        "interactive authentication required",
        "access denied",
        "password is required",
        "not allowed",
    ]
    .iter()
    .any(|sign| lower.contains(sign))
}

/// Explains why the server refused to suspend, from what systemctl or sudo wrote.
fn suspend_refused(server: &Server, status: Option<u32>, errors: &str) -> AppError {
    let lower = errors.to_lowercase();
    let hint = if lower.contains("interactive authentication required")
        || lower.contains("access denied")
    {
        format!(
            " {} may not suspend without a password: add the polkit rule on the server (see the \
             guide in Settings › Servers).",
            server.ssh_user
        )
    } else if lower.contains("password is required") || lower.contains("not allowed") {
        format!(
            " sudo asks {} for a password: add the sudoers rule on the server (see the guide in \
             Settings › Servers).",
            server.ssh_user
        )
    } else {
        String::new()
    };
    AppError::ToolFailed(format!(
        "{} refused to suspend ({}).{hint}",
        server.name,
        describe_failure(status, errors)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_install_command_adds_the_line_once_with_its_quotes_intact() {
        let line = "restrict,command=\"systemctl suspend\" ssh-ed25519 AAAA muxo-server-1";
        let command = install_command(line);
        assert!(command.contains(&format!("grep -qxF '{line}'")));
        assert!(command.contains(&format!("printf '%s\\n' '{line}' >>")));
        assert!(!line.contains('\''));
    }

    /// D228: run in a real shell, twice each: Muxo's line stands alone, the user's key stays whole.
    #[cfg(unix)]
    #[test]
    fn the_install_command_never_hangs_its_line_on_another_key() {
        let line = "restrict,command=\"systemctl suspend\" ssh-ed25519 AAAA muxo-server-1";
        let key = "ssh-ed25519 BBBB";
        let cases = [
            ("no-file", None, format!("{line}\n")),
            ("empty", Some(String::new()), format!("{line}\n")),
            (
                "break",
                Some(format!("{key}\n")),
                format!("{key}\n{line}\n"),
            ),
            ("no-break", Some(key.to_owned()), format!("{key}\n{line}\n")),
        ];
        for (name, before, after) in cases {
            let home = std::env::temp_dir().join(format!(
                "muxo-test-ssh-install-{name}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&home);
            std::fs::create_dir_all(home.join(".ssh")).unwrap();
            let keys = home.join(".ssh").join("authorized_keys");
            if let Some(before) = before {
                std::fs::write(&keys, before).unwrap();
            }
            for run in 1..=2 {
                let status = std::process::Command::new("sh")
                    .args(["-c", &install_command(line)])
                    .env("HOME", &home)
                    .status()
                    .unwrap();
                assert!(status.success(), "{name}, run {run}");
                let written = std::fs::read_to_string(&keys).unwrap();
                assert_eq!(written, after, "{name}, run {run}");
            }
            std::fs::remove_dir_all(&home).unwrap();
        }
    }
}
