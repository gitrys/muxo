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

/// How many lines Settings › Logging shows at most (D95).
pub const RECENT_LINES: usize = 2000;
/// How much of each file is read for them at most, from its end.
pub const RECENT_BYTES: u64 = 1024 * 1024;

/// One line of the log as Settings › Logging shows it; `level` when the line has one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LogLine {
    pub text: String,
    pub level: Option<LogLevel>,
}

/// The newest lines of the log (D95), oldest first, and whether a `crash.log` is there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecentLog {
    pub lines: Vec<LogLine>,
    pub crash_log: bool,
}

/// The newest `max_lines` lines of `dir/muxo.log`, topped up from `muxo.log.1` when the current
/// file has fewer; each file read from its end, at most `max_bytes` of it. A file that is not
/// there counts as empty (no message yet); one that cannot be read is an error.
pub fn recent_lines(dir: &Path, max_lines: usize, max_bytes: u64) -> Result<RecentLog, AppError> {
    let mut lines = tail_lines(&dir.join(FILE_NAME), max_lines, max_bytes)?;
    if lines.len() < max_lines {
        let mut older = tail_lines(&dir.join(OLD_FILE_NAME), max_lines - lines.len(), max_bytes)?;
        older.append(&mut lines);
        lines = older;
    }
    Ok(RecentLog {
        lines: lines
            .into_iter()
            .map(|text| LogLine {
                level: level_of(&text),
                text,
            })
            .collect(),
        crash_log: dir.join(crate::crash_log::FILE_NAME).is_file(),
    })
}

/// The last `max_lines` whole lines of `path`, read from at most its last `max_bytes`; a line cut
/// by that limit is left out. Bytes that are not UTF-8 are replaced, not refused.
fn tail_lines(path: &Path, max_lines: usize, max_bytes: u64) -> Result<Vec<String>, AppError> {
    use std::io::{Read, Seek, SeekFrom};
    let unreadable = |e: std::io::Error| {
        AppError::Internal(format!(
            "The log file {} could not be read: {e}.",
            path.display()
        ))
    };
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(unreadable(e)),
    };
    let size = file.metadata().map_err(unreadable)?.len();
    let start = size.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start)).map_err(unreadable)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(unreadable)?;
    let text = String::from_utf8_lossy(&bytes);
    let mut lines: Vec<&str> = text.split('\n').collect();
    // The piece after the final line break is empty; a line still being written stays.
    if lines.last().is_some_and(|last| last.is_empty()) {
        lines.pop();
    }
    if start > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    let skip = lines.len().saturating_sub(max_lines);
    Ok(lines[skip..]
        .iter()
        .map(|line| line.trim_end_matches('\r').to_owned())
        .collect())
}

/// The level of a line as `format_line` writes it (date, time, level, …); `None` for another.
fn level_of(line: &str) -> Option<LogLevel> {
    match line.split_whitespace().nth(2)? {
        "ERROR" => Some(LogLevel::Error),
        "WARN" => Some(LogLevel::Warn),
        "INFO" => Some(LogLevel::Info),
        "DEBUG" | "TRACE" => Some(LogLevel::Debug),
        _ => None,
    }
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

    /// A fresh folder for one test.
    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("muxo-log-recent-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        dir
    }

    fn texts(log: &RecentLog) -> Vec<&str> {
        log.lines.iter().map(|l| l.text.as_str()).collect()
    }

    #[test]
    fn recent_lines_are_the_newest_whole_lines_with_their_level() {
        let dir = folder("newest");
        // Nothing logged yet: no lines, no error.
        let empty = recent_lines(&dir, 10, RECENT_BYTES).unwrap_or_else(|e| panic!("{e}"));
        assert!(empty.lines.is_empty() && !empty.crash_log);

        let at = UNIX_EPOCH + Duration::from_secs(1_795_372_280);
        let lines = [
            format_line(at, Level::Info, "muxo_core::jobs", "one"),
            format_line(at, Level::Warn, "muxo_core::jobs", "two"),
            format_line(at, Level::Error, "muxo", "three"),
        ];
        // A Windows line end and a line still being written at the end.
        fs::write(
            dir.join(FILE_NAME),
            format!("{}\r\n{}\n{}\npartial", lines[0], lines[1], lines[2]),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let log = recent_lines(&dir, 2, RECENT_BYTES).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(texts(&log), [lines[2].as_str(), "partial"]);
        assert_eq!(log.lines[0].level, Some(LogLevel::Error));
        assert_eq!(log.lines[1].level, None, "not a line of the log's form");
        let all = recent_lines(&dir, 10, RECENT_BYTES).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(all.lines[0].text, lines[0], "no \\r left");
        assert_eq!(all.lines[1].level, Some(LogLevel::Warn));

        // From the end of a long file: the line cut by the byte limit is left out.
        fs::write(dir.join(FILE_NAME), "aaaaaaaaaa\nbbbb\ncccc\n")
            .unwrap_or_else(|e| panic!("{e}"));
        let tail = recent_lines(&dir, 10, 8).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(texts(&tail), ["cccc"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn recent_lines_go_on_in_the_older_file_and_name_a_crash_log() {
        let dir = folder("older");
        fs::write(dir.join(OLD_FILE_NAME), "old 1\nold 2\nold 3\n")
            .unwrap_or_else(|e| panic!("{e}"));
        fs::write(dir.join(FILE_NAME), "new 1\nnew 2\n").unwrap_or_else(|e| panic!("{e}"));
        let log = recent_lines(&dir, 4, RECENT_BYTES).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(texts(&log), ["old 2", "old 3", "new 1", "new 2"]);
        // Enough in the current file: the older one is not read.
        let log = recent_lines(&dir, 2, RECENT_BYTES).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(texts(&log), ["new 1", "new 2"]);

        fs::write(dir.join(crate::crash_log::FILE_NAME), "[1] panic")
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(
            recent_lines(&dir, 1, RECENT_BYTES)
                .unwrap_or_else(|e| panic!("{e}"))
                .crash_log
        );
        // Bytes that are not UTF-8 are replaced, the line stays.
        fs::write(dir.join(FILE_NAME), b"caf\xE9\n").unwrap_or_else(|e| panic!("{e}"));
        let log = recent_lines(&dir, 1, RECENT_BYTES).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(texts(&log), ["caf\u{FFFD}"]);
        let _ = fs::remove_dir_all(&dir);
    }
}
