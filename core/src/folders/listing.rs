//! One level of a favorite folder for the sidebar (D37): what is in it, sorted, with a time limit
//! for drives that do not answer.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::{AppError, scan, sidecar};

/// At most this many entries per folder, so a huge folder cannot stall the window.
pub const MAX_ENTRIES: usize = 2000;

/// A sleeping network drive can block reading a folder for a long time; after this the window
/// hears "not reachable" and can go on.
pub const LIST_TIMEOUT: Duration = Duration::from_secs(5);

const ARCHIVE_EXTENSIONS: [&str; 3] = ["zip", "rar", "7z"];
const HIDDEN_NAMES: [&str; 2] = ["desktop.ini", "thumbs.db"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum EntryKind {
    Directory,
    Video,
    Subtitle,
    Archive,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FolderEntry {
    pub name: String,
    /// Inside the favorite, with the system's separator.
    pub rel_path: String,
    /// The full path, e.g. to add the file to the list.
    pub path: String,
    pub kind: EntryKind,
    /// Bytes; 0 for folders and when unknown.
    pub size: f64,
    /// Milliseconds since 1970-01-01 UTC; 0 when unknown.
    pub modified_ms: f64,
    /// When the file came into this folder, as `modified_ms`; 0 when the file system does not
    /// tell (D56). Copying keeps the old `modified_ms` on Windows, but not this.
    pub created_ms: f64,
    /// Created or changed since the folder was last left (D56); never a folder, never on the
    /// first visit.
    pub is_new: bool,
    /// What the name of a subtitle says (D44); `None` for other kinds.
    pub subtitle: Option<SubtitleTags>,
    /// Opens like a folder: a folder, a ZIP archive (D59), RAR and 7z when 7-Zip is there (D61).
    /// Set by `archive::mark_openable` (D85).
    pub opens: bool,
    /// Why an archive does not open, for its tooltip; `None` for anything else.
    pub closed_reason: Option<String>,
}

/// Whether `entry` is new since `last_visit` (D56): a file created or changed after it.
pub fn is_new(entry: &FolderEntry, last_visit: Option<i64>) -> bool {
    entry.kind != EntryKind::Directory
        && last_visit.is_some_and(|seen| entry.created_ms.max(entry.modified_ms) > seen as f64)
}

/// The tags of a subtitle file name (`sidecar::read_name`), e.g. "Film.en.sdh.srt".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleTags {
    /// Lowercase code of 2 or 3 letters, "" when the name has none.
    pub language: String,
    pub forced: bool,
    pub hearing_impaired: bool,
    pub commentary: bool,
}

impl SubtitleTags {
    pub(crate) fn of(name: &str) -> Self {
        let info = sidecar::read_name(name);
        Self {
            language: info.language,
            forced: info.forced,
            hearing_impaired: info.hearing_impaired,
            commentary: info.commentary,
        }
    }
}

/// The entries of one folder, folders first, then by name ("Ep 2" before "Ep 10").
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    /// The folder itself, e.g. to add all of it to the list (D44).
    pub path: String,
    pub entries: Vec<FolderEntry>,
    /// More than [`MAX_ENTRIES`] were there; only the first are listed.
    pub truncated: bool,
    /// A folder inside a ZIP archive (D59): read only.
    pub in_archive: bool,
}

/// The folder `rel` inside `root`, and `rel` written the same way every time. `rel` comes from the
/// window and is not trusted: it must stay inside `root` (no `..`, no root, no drive).
pub fn resolve(root: &Path, rel: &str) -> Result<(PathBuf, String), AppError> {
    let refuse =
        || AppError::InvalidInput(format!("\"{rel}\" is not a folder inside the favorite."));
    if rel.contains('\0') {
        return Err(refuse());
    }
    let mut target = root.to_path_buf();
    let mut parts = Vec::new();
    // Both separators, so a path from Windows also works on Linux and the other way round.
    for part in rel.split(['/', '\\']).filter(|p| !p.is_empty()) {
        let mut components = Path::new(part).components();
        match (components.next(), components.next()) {
            (Some(Component::Normal(name)), None) => {
                target.push(name);
                parts.push(part);
            }
            // "..", ".", "C:" and the like.
            _ => return Err(refuse()),
        }
    }
    if rel.starts_with(['/', '\\']) {
        return Err(refuse());
    }
    Ok((target, parts.join(std::path::MAIN_SEPARATOR_STR)))
}

/// Lists `folder` (inside `root`, see [`resolve`]). Reads the disk and may block for long on a
/// network drive; run it through [`Lister`].
pub fn list(root: &Path, folder: &Path) -> Result<Listing, AppError> {
    let read_error = |e: std::io::Error| {
        AppError::Io(format!(
            "The folder {} could not be read: {e}.",
            folder.display()
        ))
    };
    let mut found: Vec<(String, PathBuf, EntryKind)> = Vec::new();
    for entry in fs::read_dir(folder).map_err(read_error)? {
        let entry = entry.map_err(read_error)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_hidden(&name) {
            continue;
        }
        let path = entry.path();
        if let Some(kind) = kind_of(&entry, &path) {
            found.push((name, path, kind));
        }
    }
    found.sort_by(|a, b| compare_entries(&a.0, a.2, &b.0, b.2));
    let truncated = found.len() > MAX_ENTRIES;
    found.truncate(MAX_ENTRIES);

    let entries = found
        .into_iter()
        .map(|(name, path, kind)| {
            // A file that vanished since keeps unknown size and time.
            let (size, modified_ms, created_ms) = match (kind, fs::metadata(&path)) {
                (EntryKind::Directory, _) | (_, Err(_)) => (0.0, 0.0, 0.0),
                (_, Ok(meta)) => (
                    meta.len() as f64,
                    millis(meta.modified()),
                    millis(meta.created()),
                ),
            };
            let rel_path = path
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            FolderEntry {
                subtitle: (kind == EntryKind::Subtitle).then(|| SubtitleTags::of(&name)),
                name,
                rel_path,
                path: path.to_string_lossy().into_owned(),
                kind,
                size,
                modified_ms,
                created_ms,
                is_new: false,
                opens: kind == EntryKind::Directory,
                closed_reason: None,
            }
        })
        .collect();
    Ok(Listing {
        path: folder.to_string_lossy().into_owned(),
        entries,
        truncated,
        in_archive: false,
    })
}

fn is_hidden(name: &str) -> bool {
    name.starts_with('.') || HIDDEN_NAMES.contains(&name.to_lowercase().as_str())
}

/// Links are followed; a link that leads nowhere is left out.
fn kind_of(entry: &fs::DirEntry, path: &Path) -> Option<EntryKind> {
    let file_type = entry.file_type().ok()?;
    let (is_dir, is_file) = if file_type.is_symlink() {
        let target = fs::metadata(path).ok()?;
        (target.is_dir(), target.is_file())
    } else {
        (file_type.is_dir(), file_type.is_file())
    };
    if is_dir {
        Some(EntryKind::Directory)
    } else if is_file {
        Some(kind_of_file(path))
    } else {
        None
    }
}

pub fn kind_of_file(path: &Path) -> EntryKind {
    let archive = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ARCHIVE_EXTENSIONS.iter().any(|a| a.eq_ignore_ascii_case(e)));
    if scan::is_video(path) {
        EntryKind::Video
    } else if sidecar::is_subtitle(path) {
        EntryKind::Subtitle
    } else if archive {
        EntryKind::Archive
    } else {
        EntryKind::Other
    }
}

/// A file time in milliseconds since 1970; 0 when the file system does not tell.
fn millis(time: std::io::Result<std::time::SystemTime>) -> f64 {
    time.ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_millis() as f64)
}

/// Folders first, then by name with numbers by value and without case.
pub fn compare_entries(a: &str, a_kind: EntryKind, b: &str, b_kind: EntryKind) -> Ordering {
    let a_dir = a_kind == EntryKind::Directory;
    let b_dir = b_kind == EntryKind::Directory;
    b_dir
        .cmp(&a_dir)
        .then_with(|| natural_cmp(a, b))
        .then_with(|| a.cmp(b))
}

/// "Ep 2" before "Ep 10"; upper and lower case count the same.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a, b);
    loop {
        match (chunk(a), chunk(b)) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some((x, x_rest)), Some((y, y_rest))) => {
                let order = match (is_number(x), is_number(y)) {
                    (true, true) => {
                        let (x, y) = (x.trim_start_matches('0'), y.trim_start_matches('0'));
                        x.len().cmp(&y.len()).then_with(|| x.cmp(y))
                    }
                    _ => x.to_lowercase().cmp(&y.to_lowercase()),
                };
                if order != Ordering::Equal {
                    return order;
                }
                (a, b) = (x_rest, y_rest);
            }
        }
    }
}

/// The leading run of digits or of other characters, and the rest.
fn chunk(text: &str) -> Option<(&str, &str)> {
    let first = text.chars().next()?;
    let digits = first.is_ascii_digit();
    let end = text
        .char_indices()
        .find(|(_, c)| c.is_ascii_digit() != digits)
        .map_or(text.len(), |(i, _)| i);
    Some(text.split_at(end))
}

fn is_number(chunk: &str) -> bool {
    chunk.starts_with(|c: char| c.is_ascii_digit())
}

type Shared = Arc<(Mutex<Option<Result<Listing, AppError>>>, Condvar)>;

/// Runs the reading of folders on background threads with a time limit (D37). A folder that
/// still hangs gets no second thread: a new request waits for the running one.
#[derive(Default)]
pub struct Lister {
    running: Arc<Mutex<HashMap<PathBuf, Shared>>>,
}

impl Lister {
    /// Runs `read` for `folder`, or joins a read of the same folder still running; waits at most
    /// `timeout`. The thread of a read that times out goes on until the drive answers.
    pub fn run(
        &self,
        folder: &Path,
        timeout: Duration,
        read: impl FnOnce() -> Result<Listing, AppError> + Send + 'static,
    ) -> Result<Listing, AppError> {
        let shared = {
            let mut running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
            match running.get(folder) {
                Some(shared) => Arc::clone(shared),
                None => {
                    let shared: Shared = Arc::new((Mutex::new(None), Condvar::new()));
                    self.spawn(folder, Arc::clone(&shared), read)?;
                    running.insert(folder.to_path_buf(), Arc::clone(&shared));
                    shared
                }
            }
        };
        let (result, done) = &*shared;
        let deadline = Instant::now() + timeout;
        let mut result = result.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if let Some(result) = result.as_ref() {
                return result.clone();
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(AppError::Io(format!(
                    "The folder {} did not answer within {} seconds. Is the drive or server online?",
                    folder.display(),
                    timeout.as_secs()
                )));
            }
            result = done
                .wait_timeout(result, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    /// Whether a read of `folder` still runs (for the tests).
    pub fn is_running(&self, folder: &Path) -> bool {
        self.running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains_key(folder)
    }

    fn spawn(
        &self,
        folder: &Path,
        shared: Shared,
        read: impl FnOnce() -> Result<Listing, AppError> + Send + 'static,
    ) -> Result<(), AppError> {
        let running = Arc::clone(&self.running);
        let key = folder.to_path_buf();
        thread::Builder::new()
            .name("muxo-list-folder".to_owned())
            .spawn(move || {
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(read))
                    .unwrap_or_else(|_| {
                        Err(AppError::Internal(
                            "Reading the folder stopped unexpectedly.".to_owned(),
                        ))
                    });
                // Off the list first: a request after this point starts a fresh read.
                running
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .remove(&key);
                let (result, done) = &*shared;
                *result.lock().unwrap_or_else(PoisonError::into_inner) = Some(outcome);
                done.notify_all();
            })
            .map(|_| ())
            .map_err(|e| AppError::Internal(format!("Reading the folder could not start: {e}.")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_order_counts_numbers_by_value_and_ignores_case() {
        let mut names = vec!["ep 10", "Ep 2", "ep 1", "Ep 02b", "alpha", "Beta"];
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(names, ["alpha", "Beta", "ep 1", "Ep 2", "Ep 02b", "ep 10"]);
    }

    #[test]
    fn folders_come_before_files() {
        assert_eq!(
            compare_entries("a.mkv", EntryKind::Video, "z", EntryKind::Directory),
            Ordering::Greater
        );
    }

    #[test]
    fn resolve_keeps_the_path_inside_the_favorite() {
        let root = Path::new("root");
        let (target, rel) = resolve(root, "Season 1/sub").unwrap();
        assert_eq!(target, root.join("Season 1").join("sub"));
        assert_eq!(rel, format!("Season 1{}sub", std::path::MAIN_SEPARATOR));
        assert_eq!(resolve(root, "").unwrap().1, "");
        for bad in ["..", "a/../..", "./a", "/etc", "\\x", "a\0b"] {
            assert!(resolve(root, bad).is_err(), "{bad:?} was accepted");
        }
        // A drive only means something on Windows; on Linux "C:" is a plain folder name.
        if cfg!(windows) {
            for bad in ["C:", "C:\\Windows", "D:x"] {
                assert!(resolve(root, bad).is_err(), "{bad:?} was accepted");
            }
        }
    }
}
