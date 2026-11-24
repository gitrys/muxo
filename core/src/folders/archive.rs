//! ZIP archives in the folder sidebar (D59), as in the old app (`archive-listing.ts`): browsed like
//! folders and read only; a subtitle inside one is read straight out of it when it is added to a
//! file (D34), so nothing is unpacked to disk. An entry has a path like any file, the archive's path
//! followed by the path inside it ("D:\Subs\film.zip\English\film.srt"); [`locate`] splits it.
//!
//! A crafted archive cannot point outside itself: only names [`zip::read::ZipFile::enclosed_name`]
//! accepts are used ("..", absolute paths and the like are left out). At most
//! [`MAX_ARCHIVE_ENTRIES`] are read, and an entry at most [`MAX_ENTRY_BYTES`] (zip bombs).

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use super::listing::{self, EntryKind, FolderEntry, Listing, MAX_ENTRIES, SubtitleTags};
use crate::AppError;

/// Entries of an archive that are read; the rest is left out ("truncated").
pub const MAX_ARCHIVE_ENTRIES: usize = 10_000;

/// The most bytes read from one entry; a subtitle is far smaller.
pub const MAX_ENTRY_BYTES: u64 = 20 * 1024 * 1024;

/// Folders packers add that nobody wants to see (macOS resource forks).
const HIDDEN_FOLDERS: [&str; 1] = ["__MACOSX"];

/// Whether a file of this name can be opened like a folder: ZIP only for now (RAR and 7z need a
/// tool whose license is not settled yet).
pub fn is_openable(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
}

/// The archive `path` lies in and the path inside it ("/"-separated, "" for the archive itself):
/// the first part of `path` that is a ZIP file. `None` outside archives. Reads the disk (only for
/// parts named "*.zip").
pub fn locate(path: &Path) -> Option<(PathBuf, String)> {
    let parts: Vec<Component<'_>> = path.components().collect();
    let mut current = PathBuf::new();
    for (index, part) in parts.iter().enumerate() {
        current.push(part.as_os_str());
        if is_openable(&current) && current.is_file() {
            let inner = parts[index + 1..]
                .iter()
                .map(|p| p.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            return Some((current, inner));
        }
    }
    None
}

/// One entry of the archive's index: "/"-separated path inside it, without a trailing slash.
struct IndexEntry {
    name: String,
    is_dir: bool,
    size: u64,
    modified_ms: f64,
}

fn unreadable(archive: &Path) -> impl Fn(zip::result::ZipError) -> AppError + '_ {
    move |e| {
        AppError::Io(format!(
            "The archive {} could not be read: {e}.",
            archive.display()
        ))
    }
}

fn open(archive: &Path) -> Result<zip::ZipArchive<File>, AppError> {
    let file = File::open(archive).map_err(|e| {
        AppError::Io(format!(
            "The archive {} could not be opened: {e}.",
            archive.display()
        ))
    })?;
    zip::ZipArchive::new(file).map_err(unreadable(archive))
}

/// A name the archive may use: inside the archive, written with "/".
fn safe_name(entry: &zip::read::ZipFile<'_, File>) -> Option<String> {
    let name = entry.enclosed_name()?;
    let parts: Vec<String> = name
        .components()
        .filter_map(|c| match c {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// The archive's index, at most [`MAX_ARCHIVE_ENTRIES`] entries; `true` when there were more.
fn read_index(archive: &Path) -> Result<(Vec<IndexEntry>, bool), AppError> {
    let mut zip = open(archive)?;
    let total = zip.len();
    let mut entries = Vec::new();
    for index in 0..total.min(MAX_ARCHIVE_ENTRIES) {
        let entry = zip.by_index_raw(index).map_err(unreadable(archive))?;
        let Some(name) = safe_name(&entry) else {
            continue;
        };
        entries.push(IndexEntry {
            name,
            is_dir: entry.is_dir(),
            size: entry.size(),
            modified_ms: entry.last_modified().map_or(0.0, |t| {
                zip_time_ms(
                    t.year(),
                    t.month(),
                    t.day(),
                    t.hour(),
                    t.minute(),
                    t.second(),
                )
            }),
        });
    }
    Ok((entries, total > MAX_ARCHIVE_ENTRIES))
}

/// A ZIP time (local, without zone) as milliseconds since 1970, close enough to sort by.
fn zip_time_ms(year: u16, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> f64 {
    // Days since 1970-01-01 for a date of the proleptic Gregorian calendar (Howard Hinnant).
    let (y, m, d) = (i64::from(year), i64::from(month), i64::from(day));
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let seconds =
        days * 86_400 + i64::from(hour) * 3600 + i64::from(minute) * 60 + i64::from(second);
    seconds as f64 * 1000.0
}

/// The folder `inner` of `archive` (inside favorite `root`), listed like a folder: subfolders
/// first, then by name; read only, so nothing is new and nothing can be removed.
pub fn list(root: &Path, archive: &Path, inner: &str) -> Result<Listing, AppError> {
    let (index, mut truncated) = read_index(archive)?;
    let prefix = if inner.is_empty() {
        String::new()
    } else {
        format!("{inner}/")
    };
    if !inner.is_empty()
        && !index
            .iter()
            .any(|e| e.name == inner || e.name.starts_with(&prefix))
    {
        return Err(AppError::Io(format!(
            "\"{inner}\" is not in the archive {}.",
            archive.display()
        )));
    }
    // The direct children; a folder may only show in the paths below it.
    let mut children: HashMap<String, (EntryKind, u64, f64)> = HashMap::new();
    for entry in &index {
        let Some(rest) = entry.name.strip_prefix(&prefix) else {
            continue;
        };
        if rest.is_empty() {
            continue;
        }
        match rest.split_once('/') {
            Some((folder, _)) => {
                children
                    .entry(folder.to_owned())
                    .or_insert((EntryKind::Directory, 0, 0.0));
            }
            None if entry.is_dir => {
                children.entry(rest.to_owned()).or_insert((
                    EntryKind::Directory,
                    0,
                    entry.modified_ms,
                ));
            }
            None => {
                children.insert(
                    rest.to_owned(),
                    (
                        listing::kind_of_file(Path::new(rest)),
                        entry.size,
                        entry.modified_ms,
                    ),
                );
            }
        }
    }
    let mut found: Vec<(String, (EntryKind, u64, f64))> = children
        .into_iter()
        .filter(|(name, (kind, _, _))| {
            !(*kind == EntryKind::Directory
                && HIDDEN_FOLDERS.iter().any(|h| h.eq_ignore_ascii_case(name)))
                && !name.starts_with('.')
        })
        .collect();
    found.sort_by(|a, b| listing::compare_entries(&a.0, a.1.0, &b.0, b.1.0));
    truncated |= found.len() > MAX_ENTRIES;
    found.truncate(MAX_ENTRIES);

    let folder = inner
        .split('/')
        .filter(|p| !p.is_empty())
        .fold(archive.to_path_buf(), |path, part| path.join(part));
    let entries = found
        .into_iter()
        .map(|(name, (kind, size, modified_ms))| {
            let path = folder.join(&name);
            FolderEntry {
                subtitle: (kind == EntryKind::Subtitle).then(|| SubtitleTags::of(&name)),
                rel_path: path
                    .strip_prefix(root)
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                path: path.to_string_lossy().into_owned(),
                name,
                kind,
                size: size as f64,
                modified_ms,
                created_ms: 0.0,
                is_new: false,
            }
        })
        .collect();
    Ok(Listing {
        path: folder.to_string_lossy().into_owned(),
        entries,
        truncated,
        in_archive: true,
    })
}

/// The bytes of file `inner` of `archive`, e.g. a subtitle being added (D34); refused above
/// [`MAX_ENTRY_BYTES`], encrypted or packed in a way this build cannot read.
pub fn read_entry(archive: &Path, inner: &str) -> Result<Vec<u8>, AppError> {
    let mut zip = open(archive)?;
    let mut found = None;
    for index in 0..zip.len().min(MAX_ARCHIVE_ENTRIES) {
        let entry = zip.by_index_raw(index).map_err(unreadable(archive))?;
        if !entry.is_dir() && safe_name(&entry).as_deref() == Some(inner) {
            found = Some(index);
            break;
        }
    }
    let Some(index) = found else {
        return Err(AppError::Io(format!(
            "\"{inner}\" is not in the archive {}.",
            archive.display()
        )));
    };
    let entry = zip.by_index(index).map_err(|e| {
        AppError::Io(format!(
            "\"{inner}\" in {} could not be read: {e}.",
            archive.display()
        ))
    })?;
    let too_big = || {
        AppError::InvalidInput(format!(
            "\"{inner}\" is larger than {} MB; a subtitle is far smaller.",
            MAX_ENTRY_BYTES / (1024 * 1024)
        ))
    };
    if entry.size() > MAX_ENTRY_BYTES {
        return Err(too_big());
    }
    let mut data = Vec::new();
    entry
        .take(MAX_ENTRY_BYTES + 1)
        .read_to_end(&mut data)
        .map_err(|e| {
            AppError::Io(format!(
                "\"{inner}\" in {} could not be read: {e}.",
                archive.display()
            ))
        })?;
    if data.len() as u64 > MAX_ENTRY_BYTES {
        return Err(too_big());
    }
    Ok(data)
}
