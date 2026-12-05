//! Whether a folder can be reached without stalling (D112), against real folders and real
//! sockets on this computer.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// Only the Windows tests use sockets (the network checks are Windows only).
#[cfg(windows)]
use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use muxo_core::AppError;
use muxo_core::reach;

/// A fresh folder per test; removed when dropped (best effort).
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("muxo-reach-{name}-{}", std::process::id()));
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

/// A port on this computer nobody listens on (bound once, then closed).
#[cfg(windows)]
fn closed_port() -> u16 {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn message(error: AppError) -> String {
    match error {
        AppError::Io(m) => m,
        other => panic!("expected an Io error, got {other:?}"),
    }
}

#[test]
fn work_that_takes_too_long_is_given_up_on() {
    assert_eq!(
        reach::within(Duration::from_secs(5), || 7).unwrap(),
        Some(7)
    );
    // Stands for a folder on a server that is off: the system keeps the thread for a long time.
    let started = Instant::now();
    let late = reach::within(Duration::from_millis(100), || {
        std::thread::sleep(Duration::from_secs(3));
        7
    })
    .unwrap();
    assert_eq!(late, None);
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "waited for the late work"
    );
}

#[test]
fn a_local_folder_needs_no_server() {
    let dir = TempDir::new("local");
    reach::check_host(&dir.0, None).unwrap();
    // Even when a server is reported off: it does not hold a local folder.
    reach::check_host(&dir.0, Some("NAS".to_owned())).unwrap();
}

#[test]
fn the_folder_itself_must_exist() {
    let dir = TempDir::new("folder");
    reach::check_folder(&dir.0, None).unwrap();

    let missing = message(reach::check_folder(&dir.0.join("missing"), None).unwrap_err());
    assert!(missing.contains("does not exist"), "{missing}");

    let file = dir.0.join("file.txt");
    std::fs::write(&file, b"x").unwrap();
    assert!(
        reach::check_folder(&file, None).is_err(),
        "a file is no folder"
    );
}

// Only Windows reads the server from the path (`platform::network_host`).
#[cfg(windows)]
#[test]
fn a_server_the_online_check_found_off_is_refused_at_once() {
    // 192.0.2.1 is a test address nobody answers: asked, it would take the full time limit.
    let path = Path::new(r"\\192.0.2.1\films");
    let started = Instant::now();
    let refused = message(reach::check_folder(path, Some("NAS".to_owned())).unwrap_err());
    assert!(started.elapsed() < Duration::from_millis(500), "it waited");
    assert!(refused.contains("NAS is off"), "{refused}");
}

#[cfg(windows)]
#[test]
fn a_server_is_asked_by_its_file_sharing_port() {
    let path = Path::new(r"\\127.0.0.1\films");
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let open = listener.local_addr().unwrap().port();
    reach::check_host_on(path, None, open).unwrap();

    let started = Instant::now();
    let refused = message(reach::check_host_on(path, None, closed_port()).unwrap_err());
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "it waited too long"
    );
    assert!(refused.contains("127.0.0.1 does not answer"), "{refused}");
}

#[cfg(windows)]
#[test]
fn a_server_that_does_not_answer_is_given_up_on_after_the_probe() {
    // A computer that is off does not refuse the connection, it says nothing at all.
    let started = Instant::now();
    let refused = reach::check_host(Path::new(r"\\192.0.2.1\films"), None);
    assert!(refused.is_err());
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "it waited too long"
    );
}

#[test]
fn a_file_is_checked_like_a_folder() {
    let dir = TempDir::new("path");
    let file = dir.0.join("a.mkv");
    std::fs::write(&file, b"x").unwrap();
    reach::check_path(&file, None).unwrap();
    reach::check_path(&dir.0, None).unwrap();
    let missing = message(reach::check_path(&dir.0.join("gone.mkv"), None).unwrap_err());
    assert!(missing.contains("does not exist"), "{missing}");
}

#[test]
fn many_paths_are_checked_in_their_order() {
    let dir = TempDir::new("all");
    let file = dir.0.join("a.mkv");
    std::fs::write(&file, b"x").unwrap();
    let gone = dir.0.join("gone.mkv");
    let found = reach::exist_all(&[file.clone(), gone, file], |_| None).unwrap();
    assert_eq!(found, [true, false, true]);
    assert!(reach::exist_all(&[], |_| None).unwrap().is_empty());
}

#[cfg(windows)]
#[test]
fn many_paths_on_a_server_that_is_off_ask_it_once_and_at_once() {
    let dir = TempDir::new("all-off");
    let file = dir.0.join("a.mkv");
    std::fs::write(&file, b"x").unwrap();
    let asked = std::sync::atomic::AtomicUsize::new(0);
    let started = Instant::now();
    let found = reach::exist_all(
        &[
            PathBuf::from(r"\\192.0.2.1\films\a.mkv"),
            file,
            PathBuf::from(r"\\192.0.2.1\films\b.mkv"),
        ],
        |_| {
            asked.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Some("NAS".to_owned())
        },
    )
    .unwrap();
    assert_eq!(found, [false, true, false]);
    assert_eq!(asked.into_inner(), 1, "the server is asked once");
    assert!(started.elapsed() < Duration::from_millis(500), "it waited");
}

#[cfg(not(windows))]
#[test]
fn on_linux_the_path_names_no_server() {
    // A share is a mount point there; the folder check with its time limit decides.
    reach::check_host(Path::new("/mnt/nas/films"), Some("NAS".to_owned())).unwrap();
}

#[test]
fn a_cancel_does_not_wait_for_the_work() {
    use std::sync::atomic::{AtomicBool, Ordering};
    assert_eq!(reach::unless_cancelled(None, || Ok(7)).unwrap(), 7);
    let refused = reach::unless_cancelled(None, || -> Result<(), AppError> {
        Err(AppError::Io("gone".to_owned()))
    });
    assert!(matches!(refused, Err(AppError::Io(m)) if m == "gone"));

    // Stands for a folder on a server that is off: the system keeps the thread for a long time.
    let cancel = AtomicBool::new(false);
    let started = Instant::now();
    let result = std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(100));
            cancel.store(true, Ordering::Relaxed);
        });
        reach::unless_cancelled(Some(&cancel), || {
            std::thread::sleep(Duration::from_secs(3));
            Ok(7)
        })
    });
    assert!(matches!(result, Err(AppError::Cancelled(_))), "{result:?}");
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "waited for the work"
    );
}
