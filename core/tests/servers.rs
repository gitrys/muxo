//! The servers (D50) against a real SQLite file and real sockets on this computer.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::net::{Ipv4Addr, TcpListener, UdpSocket};
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use muxo_core::AppError;
use muxo_core::db::Db;
use muxo_core::servers::monitor::{self, ServerMonitor, ServerState, ServerStatus};
use muxo_core::servers::{ServerInput, Servers, wol};

/// A fresh data folder per test; removed when dropped (best effort).
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("muxo-servers-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn input(name: &str, address: &str, check_port: u16) -> ServerInput {
    ServerInput {
        name: name.to_owned(),
        address: address.to_owned(),
        mac: "aa-bb-cc-01-02-03".to_owned(),
        broadcast: "255.255.255.255".to_owned(),
        wol_port: 9,
        check_port,
    }
}

#[test]
fn servers_are_saved_changed_and_removed() {
    let dir = TempDir::new("saved");
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    let mut servers = Servers::load(Arc::clone(&db)).unwrap();
    let nas = servers.add(&input(" NAS ", "nas.local", 22)).unwrap();
    let box_ = servers.add(&input("Box", "192.168.1.20", 445)).unwrap();
    assert_eq!(nas.name, "NAS");
    assert_eq!(nas.mac, "AA:BB:CC:01:02:03");
    servers
        .update(
            nas.id,
            &ServerInput {
                address: "10.0.0.5".to_owned(),
                ..input("NAS", "", 22)
            },
        )
        .unwrap();
    drop(servers);

    let mut servers = Servers::load(Arc::clone(&db)).unwrap();
    let names: Vec<_> = servers
        .list()
        .iter()
        .map(|s| (s.name.as_str(), s.address.as_str()))
        .collect();
    assert_eq!(names, [("NAS", "10.0.0.5"), ("Box", "192.168.1.20")]);
    servers.remove(nas.id).unwrap();
    drop(servers);

    let servers = Servers::load(db).unwrap();
    assert_eq!(servers.list().len(), 1);
    assert_eq!(servers.list()[0].id, box_.id);
}

#[test]
fn wrong_input_is_refused_with_what_is_wrong() {
    let mut servers = Servers::in_memory();
    let refused = |input: ServerInput| match Servers::in_memory().add(&input) {
        Err(AppError::InvalidInput(message)) => message,
        other => panic!("expected InvalidInput, got {other:?}"),
    };
    assert!(refused(input("", "nas", 22)).contains("name"));
    assert!(refused(input("NAS", "my nas", 22)).contains("host name"));
    assert!(
        refused(ServerInput {
            mac: "aa:bb".to_owned(),
            ..input("NAS", "nas", 22)
        })
        .contains("MAC")
    );
    assert!(
        refused(ServerInput {
            broadcast: "nas".to_owned(),
            ..input("NAS", "nas", 22)
        })
        .contains("IPv4")
    );
    assert!(refused(input("NAS", "nas", 0)).contains("Check port"));
    assert!(servers.list().is_empty());
    // Changing a server that was removed meanwhile says so.
    assert!(matches!(
        servers.update(7, &input("NAS", "nas", 22)),
        Err(AppError::InvalidState(_))
    ));
}

#[test]
fn a_row_that_cannot_work_is_left_out_when_reading() {
    let dir = TempDir::new("bad-row");
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    Servers::load(Arc::clone(&db))
        .unwrap()
        .add(&input("NAS", "nas", 22))
        .unwrap();
    db.write(|t| {
        t.execute(
            "INSERT INTO servers (name, address, mac, broadcast, wol_port, check_port, position)
             VALUES ('Broken', 'x', 'not a mac', '255.255.255.255', 9, 22, 1)",
            [],
        )
    })
    .unwrap();
    let servers = Servers::load(db).unwrap();
    let names: Vec<_> = servers.list().iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["NAS"]);
}

#[test]
fn the_magic_packet_reaches_its_port() {
    assert_eq!(
        wol::magic_packet("AA:BB:CC:01:02:03").unwrap()[..12],
        [
            0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xAA, 0xBB, 0xCC, 0x01, 0x02, 0x03
        ]
    );
    let receiver = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    receiver
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let port = receiver.local_addr().unwrap().port();
    let mut servers = Servers::in_memory();
    let server = servers
        .add(&ServerInput {
            broadcast: "127.0.0.1".to_owned(),
            wol_port: port,
            ..input("NAS", "nas", 22)
        })
        .unwrap();
    wol::wake(&server).unwrap();
    let mut buffer = [0u8; 200];
    let (len, _) = receiver.recv_from(&mut buffer).unwrap();
    assert_eq!(len, 102);
    assert_eq!(buffer[..6], [0xFF; 6]);
    for copy in 0..16 {
        let start = 6 + copy * 6;
        assert_eq!(
            buffer[start..start + 6],
            [0xAA, 0xBB, 0xCC, 0x01, 0x02, 0x03]
        );
    }
}

/// A port on this computer nobody listens on (bound once, then closed).
fn closed_port() -> u16 {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

#[test]
fn a_listening_port_counts_as_online() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let open = listener.local_addr().unwrap().port();
    assert!(monitor::reachable(
        "127.0.0.1",
        open,
        monitor::CONNECT_TIMEOUT
    ));
    assert!(!monitor::reachable(
        "127.0.0.1",
        closed_port(),
        monitor::CONNECT_TIMEOUT
    ));
    assert!(!monitor::reachable(
        "name.that.does.not.exist.invalid",
        22,
        monitor::CONNECT_TIMEOUT
    ));
}

#[test]
fn the_monitor_reports_each_server_and_its_changes() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let open = listener.local_addr().unwrap().port();
    let servers = Arc::new(Mutex::new(Servers::in_memory()));
    let up = servers
        .lock()
        .unwrap()
        .add(&input("Up", "127.0.0.1", open))
        .unwrap();
    let down = servers
        .lock()
        .unwrap()
        .add(&input("Down", "127.0.0.1", closed_port()))
        .unwrap();
    let (sender, received) = mpsc::channel::<Vec<ServerStatus>>();
    let monitor = ServerMonitor::start(Arc::clone(&servers), move |statuses| {
        let _ = sender.send(statuses);
    })
    .unwrap();
    let wait = || received.recv_timeout(Duration::from_secs(10)).unwrap();

    let first = wait();
    assert_eq!(
        first,
        [
            ServerStatus {
                id: up.id,
                state: ServerState::Online
            },
            ServerStatus {
                id: down.id,
                state: ServerState::Offline
            },
        ]
    );
    assert_eq!(monitor.statuses(), first);

    // A changed server is "checking" until checked again, then reported with its new state.
    servers
        .lock()
        .unwrap()
        .update(down.id, &input("Down", "127.0.0.1", open))
        .unwrap();
    assert_eq!(monitor.statuses()[1].state, ServerState::Checking);
    monitor.check_now();
    assert_eq!(
        wait()[1],
        ServerStatus {
            id: down.id,
            state: ServerState::Online
        }
    );
}
