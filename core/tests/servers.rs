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
use muxo_core::servers::{
    KeepOnTime, MAX_KEEP_ON_TIMES, ServerInput, Servers, SuspendPermission, SuspendVia, wol,
};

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
        ssh_user: String::new(),
        ssh_port: 22,
        suspend_via: SuspendVia::Polkit,
        keep_on: Vec::new(),
    }
}

fn time(days: &[u8], from: u16, to: u16) -> KeepOnTime {
    KeepOnTime {
        days: days.to_vec(),
        from,
        to,
    }
}

#[test]
fn a_keep_on_time_covers_its_days_and_runs_past_midnight() {
    // Monday 02:00–06:00: from counts, to does not.
    let backup = time(&[1], 120, 360);
    assert!(backup.covers(1, 120));
    assert!(backup.covers(1, 359));
    assert!(!backup.covers(1, 360));
    assert!(!backup.covers(1, 119));
    assert!(!backup.covers(2, 200), "another day");
    // Sunday 23:00–01:00: the part after midnight is Monday's, even across the week's end.
    let late = time(&[7], 23 * 60, 60);
    assert!(late.covers(7, 23 * 60 + 30));
    assert!(late.covers(1, 30));
    assert!(!late.covers(1, 60));
    assert!(
        !late.covers(7, 30),
        "Sunday's early morning belongs to Saturday"
    );
    assert!(!late.covers(6, 23 * 60 + 30));
    assert_eq!(backup.label(), "Mon 02:00–06:00");
    assert_eq!(time(&[1, 4], 23 * 60, 65).label(), "Mon, Thu 23:00–01:05");
}

#[test]
fn keep_on_times_are_checked_saved_and_keep_the_ssh_setup() {
    let dir = TempDir::new("keep-on");
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    let mut servers = Servers::load(Arc::clone(&db)).unwrap();
    let base = ServerInput {
        ssh_user: "media".to_owned(),
        ..input("NAS", "nas", 22)
    };
    let id = servers.add(&base).unwrap().id;
    servers.set_host_key(id, "ssh-ed25519 AAAA").unwrap();
    servers.set_ssh_ready(id, true).unwrap();
    let with_times = ServerInput {
        keep_on: vec![time(&[4, 1, 1], 120, 360), time(&[7], 23 * 60, 60)],
        ..base.clone()
    };
    let server = servers.update(id, &with_times).unwrap();
    assert_eq!(
        server.keep_on,
        [time(&[1, 4], 120, 360), time(&[7], 23 * 60, 60)],
        "days sorted, each once"
    );
    assert!(server.ssh_ready, "keep-on times do not void the setup");
    assert_eq!(
        server.keep_on_at(4, 200).map(KeepOnTime::label).as_deref(),
        Some("Mon, Thu 02:00–06:00")
    );
    assert!(server.keep_on_at(4, 400).is_none());
    drop(servers);

    let servers = Servers::load(Arc::clone(&db)).unwrap();
    let loaded = servers.get(id).unwrap().clone();
    assert_eq!(loaded.keep_on, server.keep_on, "they survive a restart");
    assert!(loaded.ssh_ready);

    let refused = |times: Vec<KeepOnTime>| match Servers::in_memory().add(&ServerInput {
        keep_on: times,
        ..base.clone()
    }) {
        Err(AppError::InvalidInput(message)) => message,
        other => panic!("expected InvalidInput, got {other:?}"),
    };
    assert!(refused(vec![time(&[], 120, 360)]).contains("at least one day"));
    assert!(refused(vec![time(&[8], 120, 360)]).contains("Monday to Sunday"));
    assert!(refused(vec![time(&[1], 120, 120)]).contains("same minute"));
    assert!(refused(vec![time(&[1], 120, 24 * 60)]).contains("23:59"));
    assert!(refused(vec![time(&[1], 120, 360); MAX_KEEP_ON_TIMES + 1]).contains("at most"));

    // A row whose times cannot be read (a hand edit) keeps the server, without times.
    db.write(|t| t.execute("UPDATE servers SET keep_on = 'not json'", []))
        .unwrap();
    drop(servers);
    let servers = Servers::load(db).unwrap();
    assert!(servers.get(id).unwrap().keep_on.is_empty());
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
            ..input("NAS", "127.0.0.1", 22)
        })
        .unwrap();
    wol::wake(&server).unwrap();
    let mut buffer = [0u8; 200];
    let (len, from) = receiver.recv_from(&mut buffer).unwrap();
    assert_eq!(len, 102);
    // Sent from this computer's address toward the server (D50 addendum).
    assert_eq!(from.ip(), Ipv4Addr::LOCALHOST);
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

#[test]
fn a_path_on_a_server_found_off_names_that_server() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let open = listener.local_addr().unwrap().port();
    let servers = Arc::new(Mutex::new(Servers::in_memory()));
    servers
        .lock()
        .unwrap()
        .add(&input("Down", "127.0.0.1", closed_port()))
        .unwrap();
    servers
        .lock()
        .unwrap()
        .add(&input("Up", "LOCALHOST", open))
        .unwrap();
    let (sender, received) = mpsc::channel::<Vec<ServerStatus>>();
    let monitor = ServerMonitor::start(Arc::clone(&servers), move |statuses| {
        let _ = sender.send(statuses);
    })
    .unwrap();
    received.recv_timeout(Duration::from_secs(10)).unwrap();

    let on = |path: &str| monitor.offline_server_for(std::path::Path::new(path));
    // Only Windows reads the server from the path (D112).
    let down = cfg!(windows).then(|| "Down".to_owned());
    assert_eq!(on(r"\\127.0.0.1\films\a.mkv"), down);
    assert_eq!(on(r"\\localhost\films"), None, "online");
    assert_eq!(on(r"\\other\films"), None, "not a known server");
    assert_eq!(on(&std::env::temp_dir().to_string_lossy()), None, "local");
}

#[test]
fn servers_saved_before_ssh_are_migrated_with_the_defaults() {
    let dir = TempDir::new("migrate-v1");
    // The servers table as saved by Muxo with D50 (schema v1), with one server.
    let connection = rusqlite::Connection::open(dir.0.join(muxo_core::db::FILE_NAME)).unwrap();
    connection
        .execute_batch(
            "CREATE TABLE schema_versions (table_name TEXT PRIMARY KEY NOT NULL, version INTEGER NOT NULL);
             INSERT INTO schema_versions VALUES ('servers', 1);
             CREATE TABLE servers (
                 id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, address TEXT NOT NULL,
                 mac TEXT NOT NULL, broadcast TEXT NOT NULL, wol_port INTEGER NOT NULL,
                 check_port INTEGER NOT NULL, position INTEGER NOT NULL
             );
             INSERT INTO servers (name, address, mac, broadcast, wol_port, check_port, position)
             VALUES ('NAS', 'nas.local', 'AA:BB:CC:01:02:03', '255.255.255.255', 9, 22, 0);",
        )
        .unwrap();
    drop(connection);

    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    assert_eq!(muxo_core::db::schema_version(&db, "servers").unwrap(), 4);
    let servers = Servers::load(db).unwrap();
    let nas = &servers.list()[0];
    assert_eq!(
        (nas.name.as_str(), nas.ssh_user.as_str(), nas.ssh_port),
        ("NAS", "", 22)
    );
    assert_eq!(nas.suspend_via, SuspendVia::Polkit);
    assert!(!nas.ssh_ready && nas.host_key.is_none());
    assert_eq!(nas.suspend_permission, SuspendPermission::Unknown);
    assert!(nas.keep_on.is_empty(), "no keep-on times (D165)");
}

#[test]
fn changing_where_ssh_goes_voids_the_setup_and_other_fields_keep_it() {
    let mut servers = Servers::in_memory();
    let ssh = |user: &str, port: u16, via: SuspendVia| ServerInput {
        ssh_user: user.to_owned(),
        ssh_port: port,
        suspend_via: via,
        ..input("NAS", "nas", 22)
    };
    let id = servers
        .add(&ssh("media", 22, SuspendVia::Polkit))
        .unwrap()
        .id;
    let set_up = |servers: &mut Servers| {
        servers.set_host_key(id, "ssh-ed25519 AAAA").unwrap();
        servers.set_ssh_ready(id, true).unwrap();
        servers
            .set_suspend_permission(id, SuspendPermission::Ok)
            .unwrap();
    };
    set_up(&mut servers);
    let kept = servers
        .update(
            id,
            &ServerInput {
                name: "Box".to_owned(),
                ..ssh("media", 22, SuspendVia::Polkit)
            },
        )
        .unwrap();
    assert!(kept.ssh_ready && kept.host_key.is_some());
    assert_eq!(kept.suspend_permission, SuspendPermission::Ok);
    for changed in [
        ssh("other", 22, SuspendVia::Polkit),
        ssh("media", 2222, SuspendVia::Polkit),
        ssh("media", 22, SuspendVia::Sudo),
        ServerInput {
            address: "10.0.0.9".to_owned(),
            ..ssh("media", 22, SuspendVia::Polkit)
        },
    ] {
        set_up(&mut servers);
        let voided = servers.update(id, &changed).unwrap();
        assert!(
            !voided.ssh_ready && voided.host_key.is_none(),
            "{changed:?}"
        );
        assert_eq!(voided.suspend_permission, SuspendPermission::Unknown);
    }
    assert!(matches!(
        servers.add(&ssh("root;reboot", 22, SuspendVia::Polkit)),
        Err(AppError::InvalidInput(_))
    ));
}

#[test]
fn the_adapter_toward_the_server_is_found_by_its_route() {
    assert_eq!(
        wol::local_address_toward("127.0.0.1"),
        Some(Ipv4Addr::LOCALHOST)
    );
    assert_eq!(
        wol::local_address_toward("name.that.does.not.exist.invalid"),
        None
    );
}
