//! Whether the servers are online (Inventar 10.3, D50): a TCP connection to each server's check
//! port, in a thread of its own. Every 15 s; after Wake on LAN every 3 s for a while, so "online"
//! shows soon. Reports each change through a callback (the app sends it to the window).

use std::collections::HashMap;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;
use specta::Type;

use super::{SharedServers, lock};
use crate::{AppError, platform};

/// How long a server may take to accept the connection.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const INTERVAL: Duration = Duration::from_secs(15);
const FAST_INTERVAL: Duration = Duration::from_secs(3);
/// How long the fast checks last after Wake on LAN; servers often take a minute or two to boot.
const FAST_FOR: Duration = Duration::from_secs(180);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ServerState {
    /// Not checked yet (new, changed or just started).
    Checking,
    Online,
    Offline,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatus {
    pub id: u32,
    pub state: ServerState,
}

/// Whether something accepts a TCP connection on `address:port` within `timeout`. A name that
/// cannot be resolved counts as offline.
pub fn reachable(address: &str, port: u16, timeout: Duration) -> bool {
    match (address, port).to_socket_addrs() {
        Ok(addresses) => addresses
            .into_iter()
            .any(|a| TcpStream::connect_timeout(&a, timeout).is_ok()),
        Err(_) => false,
    }
}

#[derive(Debug, Default)]
struct State {
    /// The last result per server, with the address and port it was for: a changed server is
    /// "checking" again until its next check.
    results: HashMap<u32, (String, u16, bool)>,
    /// Check again now instead of waiting.
    poke: bool,
    fast_until: Option<Instant>,
    stop: bool,
}

#[derive(Debug, Default)]
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The running check; stops its thread when dropped.
#[derive(Debug)]
pub struct ServerMonitor {
    servers: SharedServers,
    shared: Arc<Shared>,
}

impl ServerMonitor {
    /// Starts checking the servers in `servers`; `on_change` gets the states of all servers
    /// whenever one changes.
    pub fn start(
        servers: SharedServers,
        on_change: impl Fn(Vec<ServerStatus>) + Send + 'static,
    ) -> Result<ServerMonitor, AppError> {
        let shared = Arc::new(Shared::default());
        let monitor = ServerMonitor {
            servers: Arc::clone(&servers),
            shared: Arc::clone(&shared),
        };
        std::thread::Builder::new()
            .name("server-monitor".to_owned())
            .spawn(move || run(&servers, &shared, &on_change))
            .map_err(|e| {
                AppError::Internal(format!(
                    "The online check of the servers could not start: {e}."
                ))
            })?;
        Ok(monitor)
    }

    /// The state of every server in the list now.
    pub fn statuses(&self) -> Vec<ServerStatus> {
        let targets = targets(&self.servers);
        statuses(&targets, &self.shared.lock().results)
    }

    /// The name of the server that holds `path` when its last check found it offline (D112), so
    /// Muxo can say so at once instead of asking the disk. By the server in the path (see
    /// [`platform::network_host`]) and the address of the server as typed, without case; a server
    /// named by another address (name instead of IP) is not found. Touches neither disk nor net.
    pub fn offline_server_for(&self, path: &Path) -> Option<String> {
        let host = platform::network_host(path)?;
        let candidates: Vec<(u32, String, String, u16)> = lock(&self.servers)
            .list()
            .iter()
            .filter(|s| s.address.eq_ignore_ascii_case(&host))
            .map(|s| (s.id, s.name.clone(), s.address.clone(), s.check_port))
            .collect();
        let state = self.shared.lock();
        candidates
            .into_iter()
            .find(|(id, _, address, port)| {
                matches!(state.results.get(id), Some((a, p, false)) if a == address && p == port)
            })
            .map(|(_, name, _, _)| name)
    }

    /// Checks again now, e.g. after a server was added or changed.
    pub fn check_now(&self) {
        self.shared.lock().poke = true;
        self.shared.wake.notify_all();
    }

    /// Checks now and then often for a while: after Wake on LAN.
    pub fn check_often(&self) {
        {
            let mut state = self.shared.lock();
            state.poke = true;
            state.fast_until = Some(Instant::now() + FAST_FOR);
        }
        self.shared.wake.notify_all();
    }
}

impl Drop for ServerMonitor {
    fn drop(&mut self) {
        self.shared.lock().stop = true;
        self.shared.wake.notify_all();
    }
}

/// Id, address and check port of each server, read under the lock and checked without it.
fn targets(servers: &SharedServers) -> Vec<(u32, String, u16)> {
    lock(servers)
        .list()
        .iter()
        .map(|s| (s.id, s.address.clone(), s.check_port))
        .collect()
}

fn statuses(
    targets: &[(u32, String, u16)],
    results: &HashMap<u32, (String, u16, bool)>,
) -> Vec<ServerStatus> {
    targets
        .iter()
        .map(|(id, address, port)| {
            let state = match results.get(id) {
                Some((a, p, online)) if a == address && p == port => {
                    if *online {
                        ServerState::Online
                    } else {
                        ServerState::Offline
                    }
                }
                _ => ServerState::Checking,
            };
            ServerStatus { id: *id, state }
        })
        .collect()
}

fn run(servers: &SharedServers, shared: &Shared, on_change: &impl Fn(Vec<ServerStatus>)) {
    let mut reported: Option<Vec<ServerStatus>> = None;
    loop {
        let targets = targets(servers);
        // All servers at once, so one that does not answer does not hold up the others.
        let checked: Vec<(u32, String, u16, bool)> = std::thread::scope(|scope| {
            let handles: Vec<_> = targets
                .iter()
                .map(|(id, address, port)| {
                    scope.spawn(move || {
                        let online = reachable(address, *port, CONNECT_TIMEOUT);
                        (*id, address.clone(), *port, online)
                    })
                })
                .collect();
            handles.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        let now = {
            let mut state = shared.lock();
            if state.stop {
                return;
            }
            state.results = checked
                .into_iter()
                .map(|(id, address, port, online)| (id, (address, port, online)))
                .collect();
            // The list may have changed during the checks: report against the current one.
            statuses(&self::targets(servers), &state.results)
        };
        if reported.as_ref() != Some(&now) {
            on_change(now.clone());
            reported = Some(now);
        }
        let mut state = shared.lock();
        let interval = match state.fast_until {
            Some(until) if Instant::now() < until => FAST_INTERVAL,
            _ => INTERVAL,
        };
        let deadline = Instant::now() + interval;
        while !state.poke && !state.stop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            state = shared
                .wake
                .wait_timeout(state, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        if state.stop {
            return;
        }
        state.poke = false;
    }
}
