//! Crash log (D20): panics and fatal start errors go to `crash.log` in the log folder.
//!
//! Release builds on Windows have no console, so the standard panic message on stderr is lost.
//! This file is the only trace a crash leaves there. It is not a general log.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::panic::{self, PanicHookInfo};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The log file inside the log folder.
pub const FILE_NAME: &str = "crash.log";
/// The previous log, kept once `crash.log` grew past [`MAX_BYTES`].
pub const OLD_FILE_NAME: &str = "crash.old.log";
/// Above this size `crash.log` becomes `crash.old.log` before the next entry.
pub const MAX_BYTES: u64 = 1024 * 1024;

/// Logs every panic to `<log_dir>/crash.log`, then hands it to the previous hook (which prints it
/// on stderr in development).
pub fn install(log_dir: PathBuf) {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        // A panic hook cannot report an error, and a panic inside it would abort the app. A failed
        // write is dropped on purpose; the previous hook still prints the panic.
        let _ = append(&log_dir, &panic_text(info));
        previous(info);
    }));
}

/// Appends one entry (`[<unix seconds>] <text>`) to `<log_dir>/crash.log`, creating the folder
/// if needed and moving a log larger than [`MAX_BYTES`] to `crash.old.log` first.
pub fn append(log_dir: &Path, text: &str) -> io::Result<()> {
    fs::create_dir_all(log_dir)?;
    let path = log_dir.join(FILE_NAME);
    if fs::metadata(&path).is_ok_and(|meta| meta.len() > MAX_BYTES) {
        // Replaces an older crash.old.log (also on Windows).
        fs::rename(&path, log_dir.join(OLD_FILE_NAME))?;
    }
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
    writeln!(file, "[{seconds}] {text}")
}

/// `panic in thread 'name' at file:line:column: message`.
fn panic_text(info: &PanicHookInfo<'_>) -> String {
    let thread = std::thread::current();
    let thread = thread.name().unwrap_or("unnamed");
    let message = info.payload_as_str().unwrap_or("(no message)");
    let location = info
        .location()
        .map_or_else(|| "an unknown location".to_owned(), ToString::to_string);
    format!("panic in thread '{thread}' at {location}: {message}")
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> TempDir {
            let dir =
                std::env::temp_dir().join(format!("muxo-test-crash-{name}-{}", std::process::id()));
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
    fn append_creates_the_folder_and_adds_lines() {
        let dir = TempDir::new("append");
        let logs = dir.0.join("logs");
        append(&logs, "first").unwrap();
        append(&logs, "second").unwrap();

        let text = fs::read_to_string(logs.join(FILE_NAME)).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with('[') && lines[0].ends_with("] first"));
        assert!(lines[1].ends_with("] second"));
    }

    #[test]
    fn a_full_log_becomes_the_old_log() {
        let dir = TempDir::new("rotate");
        let big = vec![b'x'; usize::try_from(MAX_BYTES).unwrap() + 1];
        fs::write(dir.0.join(FILE_NAME), &big).unwrap();
        fs::write(dir.0.join(OLD_FILE_NAME), "older").unwrap();

        append(&dir.0, "after").unwrap();

        assert_eq!(fs::read(dir.0.join(OLD_FILE_NAME)).unwrap(), big);
        let text = fs::read_to_string(dir.0.join(FILE_NAME)).unwrap();
        assert!(text.ends_with("] after\n") && text.lines().count() == 1);
    }

    #[test]
    fn a_log_at_the_limit_is_kept() {
        let dir = TempDir::new("limit");
        let full = vec![b'x'; usize::try_from(MAX_BYTES).unwrap()];
        fs::write(dir.0.join(FILE_NAME), &full).unwrap();

        append(&dir.0, "still here").unwrap();

        assert!(!dir.0.join(OLD_FILE_NAME).exists());
        let text = fs::read(dir.0.join(FILE_NAME)).unwrap();
        assert!(text.starts_with(&full) && text.ends_with(b"] still here\n"));
    }

    #[test]
    fn an_unusable_folder_is_an_error_not_a_panic() {
        let dir = TempDir::new("blocked");
        // A file where the log folder should be: the folder cannot be created.
        let blocker = dir.0.join("logs");
        fs::write(&blocker, "not a folder").unwrap();

        assert!(append(&blocker.join("inner"), "lost").is_err());
    }
}
