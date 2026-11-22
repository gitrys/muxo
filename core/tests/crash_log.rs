//! The panic hook of the crash log (D20). Its own test binary: the hook is global to the process,
//! so it must not catch the panics of other tests.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::PathBuf;

use muxo_core::crash_log;

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("muxo-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_panic_is_written_to_the_crash_log() {
    let dir = TempDir::new("crash-hook");
    let logs = dir.0.join("logs");
    crash_log::install(logs.clone());

    let crashed = std::thread::Builder::new()
        .name("crashing".to_owned())
        .spawn(|| panic!("broken on purpose"))
        .unwrap()
        .join();
    assert!(crashed.is_err());

    let text = fs::read_to_string(logs.join(crash_log::FILE_NAME)).unwrap();
    assert!(
        text.contains("panic in thread 'crashing' at ")
            && text.contains("crash_log.rs")
            && text.trim_end().ends_with(": broken on purpose"),
        "unexpected crash log: {text}"
    );
}
