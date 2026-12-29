//! Suspend by SSH (D51) against a real SSH server: russh's server side, on 127.0.0.1 in a thread of
//! its own. It checks the password, keeps the authorized_keys lines it is sent, accepts only those
//! keys and answers the suspend command as the test asks. The keyring is a stand-in.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use muxo_core::AppError;
use muxo_core::secrets::{SecretStore, SecretVault, StoreError};
use muxo_core::servers::ssh::{self, SshKeys, SuspendOutcome};
use muxo_core::servers::{
    KeepOnTime, ServerInput, Servers, SharedServers, SuspendPermission, SuspendVia,
};
use russh::keys::{Algorithm, PrivateKey, PublicKey};
use russh::server::{self, Auth, Msg, Response, Session};
use russh::{Channel, ChannelId, MethodKind, MethodSet};

const USER: &str = "media";
const PASSWORD: &str = "secret";

/// How the test server answers the suspend command.
#[derive(Clone, Copy)]
enum Answer {
    Succeed,
    /// Exit 1 with polkit's message, as without the rule.
    Refuse,
    /// Ends the connection without an exit status, as a server that falls asleep at once.
    Vanish,
}

#[derive(Default)]
struct Recorded {
    /// The authorized_keys lines the server was sent.
    lines: Vec<String>,
    commands: Vec<String>,
    /// The passwords tried, right or wrong.
    passwords: Vec<String>,
}

#[derive(Clone)]
struct TestServer {
    recorded: Arc<Mutex<Recorded>>,
    answer: Arc<Mutex<Answer>>,
}

impl TestServer {
    fn authorized(&self, key: &PublicKey) -> bool {
        self.recorded.lock().unwrap().lines.iter().any(|line| {
            let mut parts = line
                .split_whitespace()
                .skip_while(|p| !p.starts_with("ssh-"));
            match (parts.next(), parts.next()) {
                (Some(kind), Some(data)) => PublicKey::from_openssh(&format!("{kind} {data}"))
                    .is_ok_and(|k| k.key_data() == key.key_data()),
                _ => false,
            }
        })
    }
}

impl server::Handler for TestServer {
    type Error = russh::Error;

    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth, Self::Error> {
        self.recorded
            .lock()
            .unwrap()
            .passwords
            .push(password.to_owned());
        Ok(if user == USER && password == PASSWORD {
            Auth::Accept
        } else {
            Auth::reject()
        })
    }

    async fn auth_keyboard_interactive<'a>(
        &'a mut self,
        user: &str,
        _submethods: &str,
        response: Option<Response<'a>>,
    ) -> Result<Auth, Self::Error> {
        Ok(match response {
            None => Auth::Partial {
                name: Cow::Borrowed(""),
                instructions: Cow::Borrowed(""),
                prompts: Cow::Owned(vec![(Cow::Borrowed("Password: "), false)]),
            },
            Some(mut answers) => {
                let given = answers
                    .next()
                    .map(|b| String::from_utf8_lossy(&b).into_owned());
                if user == USER && given.as_deref() == Some(PASSWORD) {
                    Auth::Accept
                } else {
                    Auth::reject()
                }
            }
        })
    }

    async fn auth_publickey(
        &mut self,
        user: &str,
        key: server::VerifiedPublicKey<'_>,
    ) -> Result<Auth, Self::Error> {
        Ok(if user == USER && self.authorized(key.public_key) {
            Auth::Accept
        } else {
            Auth::reject()
        })
    }

    async fn channel_open_session(
        &mut self,
        _channel: Channel<Msg>,
        reply: server::ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        reply.accept().await;
        Ok(())
    }

    async fn exec_request(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        let command = String::from_utf8_lossy(data).into_owned();
        session.channel_success(channel)?;
        if command.contains("authorized_keys") {
            // The line between the quotes of `printf '%s\n' '…'`.
            let line = command
                .split("printf '%s\\n' '")
                .nth(1)
                .and_then(|rest| rest.split('\'').next())
                .unwrap()
                .to_owned();
            let mut recorded = self.recorded.lock().unwrap();
            if !recorded.lines.contains(&line) {
                recorded.lines.push(line);
            }
            recorded.commands.push(command);
            session.exit_status_request(channel, 0)?;
            session.close(channel)?;
            return Ok(());
        }
        self.recorded.lock().unwrap().commands.push(command);
        match *self.answer.lock().unwrap() {
            Answer::Succeed => {
                session.exit_status_request(channel, 0)?;
                session.close(channel)?;
            }
            Answer::Refuse => {
                session.extended_data(
                    channel,
                    1,
                    "Failed to suspend system via logind: Interactive authentication required.\n",
                )?;
                session.exit_status_request(channel, 1)?;
                session.close(channel)?;
            }
            Answer::Vanish => {
                session.disconnect(russh::Disconnect::ByApplication, "", "")?;
            }
        }
        Ok(())
    }
}

/// A running test server; it stops with the test process.
struct Running {
    port: u16,
    server: TestServer,
}

/// Starts a server with a new host key that offers `methods` for login.
fn start(methods: &[MethodKind]) -> Running {
    start_with_key(
        methods,
        PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519).unwrap(),
    )
}

fn start_with_key(methods: &[MethodKind], host_key: PrivateKey) -> Running {
    let server = TestServer {
        recorded: Arc::new(Mutex::new(Recorded::default())),
        answer: Arc::new(Mutex::new(Answer::Succeed)),
    };
    let config = Arc::new(server::Config {
        methods: MethodSet::from(methods),
        auth_rejection_time: Duration::from_millis(10),
        auth_rejection_time_initial: Some(Duration::ZERO),
        inactivity_timeout: None,
        keys: vec![host_key],
        ..Default::default()
    });
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    listener.set_nonblocking(true).unwrap();
    let handler = server.clone();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        runtime.block_on(async move {
            let listener = tokio::net::TcpListener::from_std(listener).unwrap();
            loop {
                let (socket, _) = listener.accept().await.unwrap();
                let (config, handler) = (Arc::clone(&config), handler.clone());
                tokio::spawn(async move {
                    if let Ok(session) = server::run_stream(config, socket, handler).await {
                        let _ = session.await;
                    }
                });
            }
        });
    });
    Running { port, server }
}

/// A keyring stand-in with named entries; `available: false` is a system without one.
#[derive(Clone)]
struct Vault {
    entries: Arc<Mutex<HashMap<String, String>>>,
    available: bool,
}

impl Vault {
    fn new(available: bool) -> Vault {
        Vault {
            entries: Arc::new(Mutex::new(HashMap::new())),
            available,
        }
    }
}

struct Entry {
    vault: Vault,
    name: String,
}

impl SecretStore for Entry {
    fn get(&self) -> Result<Option<String>, StoreError> {
        Ok(self.vault.entries.lock().unwrap().get(&self.name).cloned())
    }

    fn set(&self, value: &str) -> Result<(), StoreError> {
        if !self.vault.available {
            return Err(StoreError::Unavailable("no Secret Service".to_owned()));
        }
        self.vault
            .entries
            .lock()
            .unwrap()
            .insert(self.name.clone(), value.to_owned());
        Ok(())
    }

    fn delete(&self) -> Result<(), StoreError> {
        self.vault.entries.lock().unwrap().remove(&self.name);
        Ok(())
    }
}

impl SecretVault for Vault {
    fn entry(&self, name: &str) -> Box<dyn SecretStore> {
        Box::new(Entry {
            vault: self.clone(),
            name: name.to_owned(),
        })
    }
}

fn servers_with(port: u16, via: SuspendVia) -> (SharedServers, u32) {
    let mut servers = Servers::in_memory();
    let server = servers
        .add(&ServerInput {
            name: "NAS".to_owned(),
            address: "127.0.0.1".to_owned(),
            mac: "AA:BB:CC:01:02:03".to_owned(),
            broadcast: "255.255.255.255".to_owned(),
            wol_port: 9,
            check_port: port,
            ssh_user: USER.to_owned(),
            ssh_port: port,
            suspend_via: via,
            keep_on: Vec::new(),
        })
        .unwrap();
    (Arc::new(Mutex::new(servers)), server.id)
}

/// The fingerprint shown at the first contact, as the user confirms it.
fn shown(servers: &SharedServers, id: u32) -> Result<Option<String>, AppError> {
    Ok(ssh::unknown_host_key(servers, id)?.map(|key| key.fingerprint))
}

fn set_up(
    servers: &SharedServers,
    keys: &SshKeys,
    id: u32,
    password: &str,
) -> Result<String, AppError> {
    ssh::set_up(servers, keys, id, password, shown(servers, id)?.as_deref())
}

fn confirm(servers: &SharedServers, keys: &SshKeys, id: u32) -> Result<String, AppError> {
    ssh::confirm(servers, keys, id, shown(servers, id)?.as_deref())
}

fn message(result: Result<impl std::fmt::Debug, AppError>) -> String {
    match result {
        Err(e) => e.to_string(),
        Ok(value) => panic!("expected an error, got {value:?}"),
    }
}

#[test]
fn set_up_adds_a_restricted_key_and_suspend_runs_with_it() {
    let running = start(&[MethodKind::Password, MethodKind::PublicKey]);
    let (servers, id) = servers_with(running.port, SuspendVia::Polkit);
    let vault = Vault::new(true);
    let keys = SshKeys::new(Arc::new(vault.clone()));

    let fingerprint = set_up(&servers, &keys, id, PASSWORD).unwrap();
    assert!(fingerprint.starts_with("SHA256:"), "{fingerprint}");
    let lines = running.server.recorded.lock().unwrap().lines.clone();
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].starts_with("restrict,command=\"systemctl suspend\" ssh-ed25519 "),
        "{}",
        lines[0]
    );
    assert!(lines[0].ends_with(" muxo-server-1"), "{}", lines[0]);
    // The private key is in the keyring, never in the list.
    assert!(vault.entries.lock().unwrap()["ssh-key-server-1"].contains("OPENSSH PRIVATE KEY"));
    let server = servers.lock().unwrap().get(id).unwrap().clone();
    assert!(server.ssh_ready);
    assert!(server.host_key.unwrap().starts_with("ssh-ed25519 "));

    assert_eq!(ssh::test(&servers, &keys, id).unwrap(), fingerprint);
    assert_eq!(
        ssh::suspend(&servers, &keys, id).unwrap(),
        SuspendOutcome::Confirmed
    );
    let commands = running.server.recorded.lock().unwrap().commands.clone();
    // The install command, then suspend: the test ran no command.
    assert_eq!(commands.last().unwrap(), "systemctl suspend");
    assert_eq!(commands.len(), 2);
}

/// D165: in a keep-on time the server stays on after the jobs, without a connection; outside it
/// goes to sleep as usual.
#[test]
fn after_the_jobs_a_keep_on_time_keeps_the_server_on() {
    let running = start(&[MethodKind::Password, MethodKind::PublicKey]);
    let (servers, id) = servers_with(running.port, SuspendVia::Polkit);
    let keys = SshKeys::new(Arc::new(Vault::new(true)));
    set_up(&servers, &keys, id, PASSWORD).unwrap();
    let mut input = {
        let server = servers.lock().unwrap().get(id).unwrap().clone();
        ServerInput {
            name: server.name,
            address: server.address,
            mac: server.mac,
            broadcast: server.broadcast,
            wol_port: server.wol_port,
            check_port: server.check_port,
            ssh_user: server.ssh_user,
            ssh_port: server.ssh_port,
            suspend_via: server.suspend_via,
            keep_on: Vec::new(),
        }
    };
    input.keep_on = vec![KeepOnTime {
        days: vec![1],
        from: 120,
        to: 360,
    }];
    servers.lock().unwrap().update(id, &input).unwrap();
    let before = running.server.recorded.lock().unwrap().commands.len();

    // Monday 03:00.
    assert_eq!(
        message(ssh::sleep_after_jobs(&servers, &keys, id, 1, 180)),
        "NAS stays on: Mon 02:00–06:00 is a keep-on time."
    );
    assert_eq!(
        running.server.recorded.lock().unwrap().commands.len(),
        before,
        "no command reached the server"
    );

    // Monday 06:00: the time is over.
    assert_eq!(
        ssh::sleep_after_jobs(&servers, &keys, id, 1, 360).unwrap(),
        SuspendOutcome::Confirmed
    );
    let commands = running.server.recorded.lock().unwrap().commands.clone();
    assert_eq!(commands.last().unwrap(), "systemctl suspend");
}

#[test]
fn a_password_by_keyboard_interactive_works_too() {
    let running = start(&[MethodKind::KeyboardInteractive, MethodKind::PublicKey]);
    let (servers, id) = servers_with(running.port, SuspendVia::Sudo);
    let keys = SshKeys::new(Arc::new(Vault::new(true)));
    set_up(&servers, &keys, id, PASSWORD).unwrap();
    let line = running.server.recorded.lock().unwrap().lines[0].clone();
    assert!(
        line.starts_with("restrict,command=\"sudo -n systemctl suspend\" "),
        "{line}"
    );
}

#[test]
fn a_wrong_password_or_no_keyring_changes_nothing() {
    let running = start(&[MethodKind::Password, MethodKind::PublicKey]);
    let (servers, id) = servers_with(running.port, SuspendVia::Polkit);
    let vault = Vault::new(true);
    let keys = SshKeys::new(Arc::new(vault.clone()));
    let wrong = message(set_up(&servers, &keys, id, "guess"));
    assert!(wrong.contains("did not accept the password"), "{wrong}");
    assert!(vault.entries.lock().unwrap().is_empty());
    assert!(!servers.lock().unwrap().get(id).unwrap().ssh_ready);

    let none = SshKeys::new(Arc::new(Vault::new(false)));
    let refused = message(set_up(&servers, &none, id, PASSWORD));
    assert!(refused.contains("No system keyring"), "{refused}");
    assert!(running.server.recorded.lock().unwrap().lines.is_empty());
}

#[test]
fn a_server_without_password_login_is_told_apart() {
    let running = start(&[MethodKind::PublicKey]);
    let (servers, id) = servers_with(running.port, SuspendVia::Polkit);
    let keys = SshKeys::new(Arc::new(Vault::new(true)));
    let refused = message(set_up(&servers, &keys, id, PASSWORD));
    assert!(refused.contains("does not accept passwords"), "{refused}");
}

#[test]
fn a_changed_host_key_is_refused() {
    let host_key = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519).unwrap();
    let first = start_with_key(&[MethodKind::Password, MethodKind::PublicKey], host_key);
    let (servers, id) = servers_with(first.port, SuspendVia::Polkit);
    let keys = SshKeys::new(Arc::new(Vault::new(true)));
    set_up(&servers, &keys, id, PASSWORD).unwrap();

    // Another machine on the same address and port, with the same authorized key.
    let other = start(&[MethodKind::Password, MethodKind::PublicKey]);
    other.server.recorded.lock().unwrap().lines =
        first.server.recorded.lock().unwrap().lines.clone();
    let mut input = ServerInput {
        name: "NAS".to_owned(),
        address: "127.0.0.1".to_owned(),
        mac: "AA:BB:CC:01:02:03".to_owned(),
        broadcast: "255.255.255.255".to_owned(),
        wol_port: 9,
        check_port: other.port,
        ssh_user: USER.to_owned(),
        ssh_port: first.port,
        suspend_via: SuspendVia::Polkit,
        keep_on: Vec::new(),
    };
    // Changing only the check port keeps the setup; pointing SSH elsewhere would void it, so
    // the other server is reached through the remembered host key check instead.
    servers.lock().unwrap().update(id, &input).unwrap();
    assert!(servers.lock().unwrap().get(id).unwrap().ssh_ready);
    let host_key = servers
        .lock()
        .unwrap()
        .get(id)
        .unwrap()
        .host_key
        .clone()
        .unwrap();
    input.ssh_port = other.port;
    servers.lock().unwrap().update(id, &input).unwrap();
    assert!(
        !servers.lock().unwrap().get(id).unwrap().ssh_ready,
        "a new SSH port voids the setup"
    );
    servers.lock().unwrap().set_host_key(id, &host_key).unwrap();
    servers.lock().unwrap().set_ssh_ready(id, true).unwrap();

    let changed = message(ssh::suspend(&servers, &keys, id));
    assert!(changed.contains("host key of NAS has changed"), "{changed}");
    assert!(other.server.recorded.lock().unwrap().commands.is_empty());
}

/// D250: the first contact only shows the host key; the password waits until it is confirmed.
#[test]
fn the_password_goes_only_to_the_host_key_the_user_confirmed() {
    let running = start(&[MethodKind::Password, MethodKind::PublicKey]);
    let (servers, id) = servers_with(running.port, SuspendVia::Polkit);
    let vault = Vault::new(true);
    let keys = SshKeys::new(Arc::new(vault.clone()));
    let untouched = || {
        let recorded = running.server.recorded.lock().unwrap();
        assert!(recorded.passwords.is_empty(), "{:?}", recorded.passwords);
        assert!(recorded.lines.is_empty() && recorded.commands.is_empty());
        assert!(vault.entries.lock().unwrap().is_empty());
        assert!(servers.lock().unwrap().get(id).unwrap().host_key.is_none());
    };

    let host_key = ssh::unknown_host_key(&servers, id).unwrap().unwrap();
    assert!(host_key.fingerprint.starts_with("SHA256:"));
    assert_eq!(host_key.algorithm, "ssh-ed25519");
    untouched();

    let unasked = message(ssh::set_up(&servers, &keys, id, PASSWORD, None));
    assert!(unasked.contains("not confirmed yet"), "{unasked}");
    let other = message(ssh::set_up(
        &servers,
        &keys,
        id,
        PASSWORD,
        Some("SHA256:other"),
    ));
    assert!(other.contains("another host key"), "{other}");
    untouched();

    let confirmed = Some(host_key.fingerprint.as_str());
    assert_eq!(
        ssh::set_up(&servers, &keys, id, PASSWORD, confirmed).unwrap(),
        host_key.fingerprint
    );
    // Remembered from now on, so there is nothing to ask.
    assert_eq!(ssh::unknown_host_key(&servers, id).unwrap(), None);
}

#[test]
fn setting_up_again_sends_no_password_to_a_changed_host() {
    let first = start(&[MethodKind::Password, MethodKind::PublicKey]);
    let (servers, id) = servers_with(first.port, SuspendVia::Polkit);
    let keys = SshKeys::new(Arc::new(Vault::new(true)));
    set_up(&servers, &keys, id, PASSWORD).unwrap();
    let host_key = servers
        .lock()
        .unwrap()
        .get(id)
        .unwrap()
        .host_key
        .clone()
        .unwrap();

    // Another machine answers on the SSH target; the remembered host key stays, as it does for a
    // server that only got a new key.
    let other = start(&[MethodKind::Password, MethodKind::PublicKey]);
    let input = ServerInput {
        name: "NAS".to_owned(),
        address: "127.0.0.1".to_owned(),
        mac: "AA:BB:CC:01:02:03".to_owned(),
        broadcast: "255.255.255.255".to_owned(),
        wol_port: 9,
        check_port: other.port,
        ssh_user: USER.to_owned(),
        ssh_port: other.port,
        suspend_via: SuspendVia::Polkit,
        keep_on: Vec::new(),
    };
    servers.lock().unwrap().update(id, &input).unwrap();
    servers.lock().unwrap().set_host_key(id, &host_key).unwrap();

    let changed = message(set_up(&servers, &keys, id, PASSWORD));
    assert!(changed.contains("host key of NAS has changed"), "{changed}");
    let recorded = other.server.recorded.lock().unwrap();
    assert!(recorded.passwords.is_empty(), "{:?}", recorded.passwords);
    assert!(recorded.lines.is_empty());
}

#[test]
fn suspend_reports_a_refusal_and_a_server_that_falls_asleep() {
    let running = start(&[MethodKind::Password, MethodKind::PublicKey]);
    let (servers, id) = servers_with(running.port, SuspendVia::Polkit);
    let keys = SshKeys::new(Arc::new(Vault::new(true)));
    set_up(&servers, &keys, id, PASSWORD).unwrap();
    let permission = || servers.lock().unwrap().get(id).unwrap().suspend_permission;
    // Logging in says nothing about the permission on the server.
    assert_eq!(permission(), SuspendPermission::Unknown);

    *running.server.answer.lock().unwrap() = Answer::Refuse;
    let refused = message(ssh::suspend(&servers, &keys, id));
    assert!(refused.contains("refused to suspend (exit 1"), "{refused}");
    assert!(refused.contains("polkit rule"), "{refused}");
    assert_eq!(permission(), SuspendPermission::Missing);

    *running.server.answer.lock().unwrap() = Answer::Vanish;
    assert_eq!(
        ssh::suspend(&servers, &keys, id).unwrap(),
        SuspendOutcome::ConnectionLost
    );
    assert_eq!(permission(), SuspendPermission::Ok);
}

#[test]
fn reset_forgets_the_key_and_suspend_asks_for_a_setup() {
    let running = start(&[MethodKind::Password, MethodKind::PublicKey]);
    let (servers, id) = servers_with(running.port, SuspendVia::Polkit);
    let vault = Vault::new(true);
    let keys = SshKeys::new(Arc::new(vault.clone()));
    set_up(&servers, &keys, id, PASSWORD).unwrap();
    ssh::suspend(&servers, &keys, id).unwrap();
    assert_eq!(
        servers.lock().unwrap().get(id).unwrap().suspend_permission,
        SuspendPermission::Ok
    );
    ssh::reset(&servers, &keys, id).unwrap();
    assert!(vault.entries.lock().unwrap().is_empty());
    let server = servers.lock().unwrap().get(id).unwrap().clone();
    assert!(!server.ssh_ready && server.host_key.is_none());
    assert_eq!(server.suspend_permission, SuspendPermission::Unknown);
    let asked = message(ssh::suspend(&servers, &keys, id));
    assert!(asked.contains("not set up for NAS yet"), "{asked}");
}

#[test]
fn a_line_added_by_hand_is_confirmed_and_reused_by_a_later_setup() {
    let running = start(&[MethodKind::PublicKey]);
    let (servers, id) = servers_with(running.port, SuspendVia::Polkit);
    let keys = SshKeys::new(Arc::new(Vault::new(true)));
    let asked = message(confirm(&servers, &keys, id));
    assert!(asked.contains("Show the line"), "{asked}");

    let line = ssh::key_line(&servers, &keys, id).unwrap();
    assert!(
        line.starts_with("restrict,command=\"systemctl suspend\" ssh-ed25519 "),
        "{line}"
    );
    assert_eq!(
        ssh::key_line(&servers, &keys, id).unwrap(),
        line,
        "the same key each time"
    );
    // The user adds the line on the server.
    running
        .server
        .recorded
        .lock()
        .unwrap()
        .lines
        .push(line.clone());
    let fingerprint = confirm(&servers, &keys, id).unwrap();
    assert!(fingerprint.starts_with("SHA256:"));
    assert!(servers.lock().unwrap().get(id).unwrap().ssh_ready);
    assert_eq!(
        ssh::suspend(&servers, &keys, id).unwrap(),
        SuspendOutcome::Confirmed
    );

    // A setup by password on another server keeps the key whose line is already out there.
    let other = start(&[MethodKind::Password, MethodKind::PublicKey]);
    let (servers, id) = servers_with(other.port, SuspendVia::Polkit);
    let shown = ssh::key_line(&servers, &keys, id).unwrap();
    set_up(&servers, &keys, id, PASSWORD).unwrap();
    assert_eq!(other.server.recorded.lock().unwrap().lines, vec![shown]);
}
