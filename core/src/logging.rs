//! The log file (Inventar 11.10, D33): `logs/muxo.log` in the data folder, one line per message
//! with time, level and source. Muxo's own messages go in from the chosen level on; those of the
//! libraries below it (Tauri, ureq, …) only from Warn on, so Debug does not fill the file with
//! them. At 5 MB the file is moved to `muxo.log.1` and a new one begun. Panics keep going to
//! `crash.log` (D20).

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use log::{Level, LevelFilter, Log, Metadata, Record};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;

pub const FILE_NAME: &str = "muxo.log";
const OLD_FILE_NAME: &str = "muxo.log.1";
const MAX_BYTES: u64 = 5 * 1024 * 1024;
/// Muxo's own crates; messages of others are kept from Warn on only.
const OWN_TARGETS: [&str; 2] = ["muxo_core", "muxo"];

/// From which level on messages are written (D33).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum LogLevel {
    Error,
    Warn,
    #[default]
    Info,
    Debug,
}

impl LogLevel {
    fn filter(self) -> LevelFilter {
        match self {
            LogLevel::Error => LevelFilter::Error,
            LogLevel::Warn => LevelFilter::Warn,
            LogLevel::Info => LevelFilter::Info,
            LogLevel::Debug => LevelFilter::Debug,
        }
    }
}

/// The log file with its size limit: whole lines appended, moved to `muxo.log.1` when the next
/// line would pass the limit.
pub struct LogFile {
    path: PathBuf,
    max_bytes: u64,
    file: File,
    written: u64,
}

impl LogFile {
    pub fn open(dir: &Path, max_bytes: u64) -> Result<LogFile, AppError> {
        fs::create_dir_all(dir).map_err(|e| {
            AppError::Internal(format!(
                "The log folder {} could not be made: {e}.",
                dir.display()
            ))
        })?;
        let path = dir.join(FILE_NAME);
        let file = append_to(&path)?;
        let written = file.metadata().map(|m| m.len()).unwrap_or(0);
        Ok(LogFile {
            path,
            max_bytes,
            file,
            written,
        })
    }

    pub fn write_line(&mut self, line: &str) -> Result<(), AppError> {
        let length = line.len() as u64 + 1;
        if self.written > 0 && self.written + length > self.max_bytes {
            self.rotate()?;
        }
        writeln!(self.file, "{line}")
            .map_err(|e| AppError::Internal(format!("The log file could not be written: {e}.")))?;
        self.written += length;
        Ok(())
    }

    fn rotate(&mut self) -> Result<(), AppError> {
        let old = self.path.with_file_name(OLD_FILE_NAME);
        // The older file goes; a failure here only means the next rename replaces it or fails.
        let _ = fs::remove_file(&old);
        fs::rename(&self.path, &old).map_err(|e| {
            AppError::Internal(format!("The log file could not be moved aside: {e}."))
        })?;
        self.file = append_to(&self.path)?;
        self.written = 0;
        Ok(())
    }
}

fn append_to(path: &Path) -> Result<File, AppError> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| {
            AppError::Internal(format!(
                "The log file {} could not be opened: {e}.",
                path.display()
            ))
        })
}

/// One line: `2026-11-22 18:51:20.123Z INFO  muxo_core::jobs: Job 4 started`. Line breaks in the
/// message become spaces, so a line is one message.
pub fn format_line(at: SystemTime, level: Level, target: &str, message: &str) -> String {
    let message = message.replace(['\r', '\n'], " ");
    format!("{} {level:<5} {target}: {message}", utc_timestamp(at))
}

/// `YYYY-MM-DD HH:MM:SS.mmmZ` in UTC, without a date library.
fn utc_timestamp(at: SystemTime) -> String {
    let since = at.duration_since(UNIX_EPOCH).unwrap_or_default();
    let seconds = since.as_secs();
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}.{:03}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60,
        since.subsec_millis()
    )
}

/// The date of a day count since 1970-01-01 (Howard Hinnant's `civil_from_days`).
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

fn is_own(target: &str) -> bool {
    OWN_TARGETS
        .iter()
        .any(|own| target == *own || target.starts_with(&format!("{own}::")))
}

/// True if a message of `level` from `target` is written at `max` (the chosen level).
pub fn passes(target: &str, level: Level, max: LevelFilter) -> bool {
    let limit = if is_own(target) {
        max
    } else {
        max.min(LevelFilter::Warn)
    };
    level <= limit
}

struct FileLogger {
    file: Mutex<LogFile>,
}

impl Log for FileLogger {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        passes(metadata.target(), metadata.level(), log::max_level())
    }

    fn log(&self, record: &Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let line = format_line(
            SystemTime::now(),
            record.level(),
            record.target(),
            &record.args().to_string(),
        );
        // During development the terminal shows it too.
        if cfg!(debug_assertions) {
            eprintln!("{line}");
        }
        let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(e) = file.write_line(&line) {
            eprintln!("{e}");
        }
    }

    fn flush(&self) {}
}

/// Writes the log to `dir/muxo.log` from `level` on, for the rest of the process. Once per
/// process: a second call fails.
pub fn install(dir: &Path, level: LogLevel) -> Result<(), AppError> {
    let file = LogFile::open(dir, MAX_BYTES)?;
    log::set_boxed_logger(Box::new(FileLogger {
        file: Mutex::new(file),
    }))
    .map_err(|e| AppError::Internal(format!("The log could not be started: {e}.")))?;
    set_level(level);
    Ok(())
}

/// Applies from the next message on.
pub fn set_level(level: LogLevel) {
    log::set_max_level(level.filter());
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_line_has_utc_time_level_source_and_one_line_of_text() {
        let at = UNIX_EPOCH + Duration::from_millis(1_795_372_280_123);
        assert_eq!(
            format_line(at, Level::Warn, "muxo_core::jobs", "Job 4\nfailed"),
            "2026-11-22 18:31:20.123Z WARN  muxo_core::jobs: Job 4 failed"
        );
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19_782), (2024, 2, 29));
    }

    #[test]
    fn other_crates_pass_from_warn_on_only() {
        assert!(passes("muxo_core::tmdb", Level::Debug, LevelFilter::Debug));
        assert!(passes("muxo", Level::Info, LevelFilter::Info));
        assert!(!passes("muxo_core::tmdb", Level::Debug, LevelFilter::Info));
        assert!(!passes("ureq::unit", Level::Debug, LevelFilter::Debug));
        assert!(!passes("tauri::app", Level::Info, LevelFilter::Debug));
        assert!(passes("tauri::app", Level::Warn, LevelFilter::Debug));
        assert!(!passes("tauri::app", Level::Warn, LevelFilter::Error));
        assert!(!passes("muxo_corex", Level::Info, LevelFilter::Info));
    }

    #[test]
    fn a_full_file_is_moved_aside() {
        let dir = std::env::temp_dir().join(format!("muxo-log-rotate-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut log = LogFile::open(&dir, 30).unwrap_or_else(|e| panic!("{e}"));
        log.write_line("first line, 20 bytes")
            .unwrap_or_else(|e| panic!("{e}"));
        log.write_line("second line")
            .unwrap_or_else(|e| panic!("{e}"));
        let old = fs::read_to_string(dir.join(OLD_FILE_NAME)).unwrap_or_default();
        let new = fs::read_to_string(dir.join(FILE_NAME)).unwrap_or_default();
        assert_eq!(old, "first line, 20 bytes\n");
        assert_eq!(new, "second line\n");

        // Opened again, the file goes on where it was.
        drop(log);
        let mut log = LogFile::open(&dir, 30).unwrap_or_else(|e| panic!("{e}"));
        log.write_line("third").unwrap_or_else(|e| panic!("{e}"));
        let new = fs::read_to_string(dir.join(FILE_NAME)).unwrap_or_default();
        assert_eq!(new, "second line\nthird\n");
        let _ = fs::remove_dir_all(&dir);
    }
}
