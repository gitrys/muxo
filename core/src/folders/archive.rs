//! Archives in the folder sidebar (D59, D61), as in the old app (`archive-listing.ts`): browsed like
//! folders and read only; a subtitle inside one is read straight out of it when it is added to a
//! file (D34), so nothing is unpacked to disk. An entry has a path like any file, the archive's path
//! followed by the path inside it ("D:\Subs\film.zip\English\film.srt"); [`locate`] splits it.
//!
//! ZIP is read with the `zip` crate (D59); RAR and 7z with an external 7-Zip (D61), which is
//! optional: without it they are not opened.
//!
//! A crafted archive cannot point outside itself: only names [`zip::read::ZipFile::enclosed_name`]
//! accepts are used, and from 7-Zip only names without "..", "." or a root ("..", absolute paths
//! and the like are left out). At most [`MAX_ARCHIVE_ENTRIES`] are read, and an entry at most
//! [`MAX_ENTRY_BYTES`] (zip bombs), also while 7-Zip writes it.

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use super::listing::{self, EntryKind, FolderEntry, Listing, MAX_ENTRIES, SubtitleTags};
use crate::AppError;
use crate::platform;

/// Entries of an archive that are read; the rest is left out ("truncated").
pub const MAX_ARCHIVE_ENTRIES: usize = 10_000;

/// The most bytes read from one entry; a subtitle is far smaller.
pub const MAX_ENTRY_BYTES: u64 = 20 * 1024 * 1024;

/// Folders packers add that nobody wants to see (macOS resource forks).
const HIDDEN_FOLDERS: [&str; 1] = ["__MACOSX"];

/// How long 7-Zip may take to list an archive or unpack one entry.
const SEVEN_ZIP_TIMEOUT: Duration = Duration::from_secs(30);

/// The extensions of archives that open like folders: ZIP by Muxo, RAR and 7z with 7-Zip.
const ARCHIVE_EXTENSIONS: [&str; 3] = ["zip", "rar", "7z"];

/// Whether a file of this name is an archive that opens like a folder (ZIP; RAR and 7z with
/// 7-Zip, D61).
pub fn is_openable(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ARCHIVE_EXTENSIONS.iter().any(|a| a.eq_ignore_ascii_case(e)))
}

/// Marks which entries of `listing` open like a folder and why an archive does not (D85): a
/// folder always, ZIP always, RAR and 7z only with `seven_zip` found.
pub fn mark_openable(listing: &mut Listing, seven_zip: bool) {
    for entry in &mut listing.entries {
        if entry.kind != EntryKind::Archive {
            entry.opens = entry.kind == EntryKind::Directory;
            entry.closed_reason = None;
            continue;
        }
        let path = Path::new(&entry.name);
        let zip = is_zip(path);
        entry.opens = zip || (seven_zip && is_openable(path));
        entry.closed_reason = (!entry.opens).then(|| {
            if is_openable(path) {
                "RAR and 7z open with 7-Zip, which was not found (Settings › Tools)".to_owned()
            } else {
                "This archive type can't be opened".to_owned()
            }
        });
    }
}

fn is_zip(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
}

/// The 7-Zip a RAR or 7z archive needs, or why it cannot be opened.
fn needs_seven_zip(seven_zip: Option<&Path>) -> Result<&Path, AppError> {
    seven_zip.ok_or_else(|| {
        AppError::ToolNotFound(
            "RAR and 7z archives open with 7-Zip, which was not found; see Settings › Tools."
                .to_owned(),
        )
    })
}

/// The archive `path` lies in and the path inside it ("/"-separated, "" for the archive itself):
/// the first part of `path` that is an archive file. `None` outside archives. Reads the disk (only
/// for parts named like an archive).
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
#[derive(Debug, Clone, PartialEq)]
pub struct IndexEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified_ms: f64,
    /// The name as 7-Zip wrote it, to ask it for this entry; empty for ZIP.
    raw: String,
    encrypted: bool,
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
fn read_index(
    archive: &Path,
    seven_zip: Option<&Path>,
) -> Result<(Vec<IndexEntry>, bool), AppError> {
    if is_zip(archive) {
        read_zip_index(archive)
    } else {
        seven_zip_index(needs_seven_zip(seven_zip)?, archive)
    }
}

/// The files of the ZIP `archive` that can be read (no folders, nothing encrypted), with their
/// "/"-separated path inside it; at most [`MAX_ARCHIVE_ENTRIES`]. For a downloaded subtitle
/// archive (D72).
pub fn zip_files(archive: &Path) -> Result<Vec<IndexEntry>, AppError> {
    let (entries, _) = read_zip_index(archive)?;
    Ok(entries
        .into_iter()
        .filter(|e| !e.is_dir && !e.encrypted)
        .collect())
}

/// The files of any archive that can be read (no folders, nothing encrypted): ZIP by Muxo, RAR
/// and 7z with `seven_zip`; at most [`MAX_ARCHIVE_ENTRIES`]. For a downloaded Jimaku archive
/// (D197).
pub fn files(archive: &Path, seven_zip: Option<&Path>) -> Result<Vec<IndexEntry>, AppError> {
    let (entries, _) = read_index(archive, seven_zip)?;
    Ok(entries
        .into_iter()
        .filter(|e| !e.is_dir && !e.encrypted)
        .collect())
}

fn read_zip_index(archive: &Path) -> Result<(Vec<IndexEntry>, bool), AppError> {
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
            raw: String::new(),
            encrypted: entry.encrypted(),
        });
    }
    Ok((entries, total > MAX_ARCHIVE_ENTRIES))
}

/// The index 7-Zip lists for a RAR or 7z archive (D61).
fn seven_zip_index(exe: &Path, archive: &Path) -> Result<(Vec<IndexEntry>, bool), AppError> {
    seven_zip_index_as(exe, archive, None)
}

/// The `-t` switch that makes 7-Zip read an archive only as `format` (`rar`, `7z`), so a file with
/// another content under that name reaches no other decoder (audit 2026-12-11 ta08 N1, D204).
fn format_switch(format: Option<&str>) -> Option<String> {
    format.map(|f| format!("-t{f}"))
}

fn seven_zip_index_as(
    exe: &Path,
    archive: &Path,
    format: Option<&str>,
) -> Result<(Vec<IndexEntry>, bool), AppError> {
    let switch = format_switch(format);
    let mut args: Vec<&std::ffi::OsStr> = vec![
        "l".as_ref(),
        "-slt".as_ref(),
        "-ba".as_ref(),
        "-sccUTF-8".as_ref(),
    ];
    if let Some(switch) = &switch {
        args.push(switch.as_ref());
    }
    args.extend(["--".as_ref(), archive.as_os_str()]);
    let output = platform::run(exe, args, SEVEN_ZIP_TIMEOUT)?;
    if output.exit_code != Some(0) {
        return Err(AppError::Io(format!(
            "7-Zip could not read the archive {}: {}",
            archive.display(),
            output.messages()
        )));
    }
    Ok(parse_seven_zip_listing(&String::from_utf8_lossy(
        &output.stdout,
    )))
}

/// The files of a RAR or 7z archive that can be read (no folders, nothing encrypted), read by
/// 7-Zip only as `format`; at most [`MAX_ARCHIVE_ENTRIES`]. For a downloaded Jimaku archive
/// (D197, D204), whose entries [`read_seven_zip_listed`] then reads without listing again.
pub fn seven_zip_files(
    exe: &Path,
    archive: &Path,
    format: &str,
) -> Result<Vec<IndexEntry>, AppError> {
    let (entries, _) = seven_zip_index_as(exe, archive, Some(format))?;
    Ok(entries
        .into_iter()
        .filter(|e| !e.is_dir && !e.encrypted)
        .collect())
}

/// The entries of `7z l -slt -ba`: blocks of "Key = value" lines, one per entry. Names with "..",
/// "." or a root are left out; at most [`MAX_ARCHIVE_ENTRIES`].
pub fn parse_seven_zip_listing(text: &str) -> (Vec<IndexEntry>, bool) {
    let mut entries = Vec::new();
    let mut truncated = false;
    for block in text.replace("\r\n", "\n").split("\n\n") {
        let field = |key: &str| {
            block.lines().find_map(|line| {
                line.strip_prefix(key)
                    .and_then(|rest| rest.strip_prefix(" = ").or(rest.strip_prefix(" =")))
                    .map(str::trim)
            })
        };
        let Some(raw) = field("Path") else {
            continue;
        };
        let Some(name) = safe_seven_zip_name(raw) else {
            continue;
        };
        if entries.len() >= MAX_ARCHIVE_ENTRIES {
            truncated = true;
            break;
        }
        let is_dir =
            field("Folder") == Some("+") || field("Attributes").is_some_and(|a| a.starts_with('D'));
        entries.push(IndexEntry {
            name,
            is_dir,
            size: field("Size").and_then(|v| v.parse().ok()).unwrap_or(0),
            modified_ms: field("Modified").map_or(0.0, seven_zip_time_ms),
            raw: raw.to_owned(),
            encrypted: field("Encrypted") == Some("+"),
        });
    }
    (entries, truncated)
}

/// A name inside the archive written with "/", or `None` for one that could point outside it.
fn safe_seven_zip_name(raw: &str) -> Option<String> {
    if raw.starts_with(['/', '\\']) {
        return None;
    }
    let parts: Vec<&str> = raw.split(['/', '\\']).collect();
    let bad = |part: &&str| part.is_empty() || *part == "." || *part == ".." || part.contains(':');
    (!parts.iter().any(bad)).then(|| parts.join("/"))
}

/// "2026-11-24 13:41:43.3546696" as milliseconds since 1970, close enough to sort by.
fn seven_zip_time_ms(value: &str) -> f64 {
    let numbers: Vec<u16> = value
        .split(|c: char| !c.is_ascii_digit())
        .take(6)
        .filter_map(|n| n.parse().ok())
        .collect();
    match numbers.as_slice() {
        [y, mo, d, h, mi, s, ..] => {
            let small = |n: u16| u8::try_from(n).unwrap_or(0);
            zip_time_ms(*y, small(*mo), small(*d), small(*h), small(*mi), small(*s))
        }
        _ => 0.0,
    }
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
pub fn list(
    root: &Path,
    archive: &Path,
    inner: &str,
    seven_zip: Option<&Path>,
) -> Result<Listing, AppError> {
    let (index, mut truncated) = read_index(archive, seven_zip)?;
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
                opens: kind == EntryKind::Directory,
                closed_reason: None,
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

fn too_big(inner: &str) -> AppError {
    AppError::InvalidInput(format!(
        "\"{inner}\" is larger than {} MB; a subtitle is far smaller.",
        MAX_ENTRY_BYTES / (1024 * 1024)
    ))
}

/// The bytes of file `inner` of `archive`, e.g. a subtitle being added (D34); refused above
/// [`MAX_ENTRY_BYTES`], encrypted or packed in a way that cannot be read.
pub fn read_entry(
    archive: &Path,
    inner: &str,
    seven_zip: Option<&Path>,
) -> Result<Vec<u8>, AppError> {
    if !is_zip(archive) {
        return read_seven_zip_entry(needs_seven_zip(seven_zip)?, archive, inner);
    }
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
    if entry.size() > MAX_ENTRY_BYTES {
        return Err(too_big(inner));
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
        return Err(too_big(inner));
    }
    Ok(data)
}

/// One entry of a RAR or 7z archive, unpacked by 7-Zip to its output and cut off above
/// [`MAX_ENTRY_BYTES`]. 7-Zip ends without error for a name it does not find, so the entry is
/// looked up in the index first; `-spd` keeps wildcards in a name from matching others.
fn read_seven_zip_entry(exe: &Path, archive: &Path, inner: &str) -> Result<Vec<u8>, AppError> {
    let (index, _) = seven_zip_index(exe, archive)?;
    let Some(entry) = index.iter().find(|e| !e.is_dir && e.name == inner) else {
        return Err(AppError::Io(format!(
            "\"{inner}\" is not in the archive {}.",
            archive.display()
        )));
    };
    read_seven_zip_listed(exe, archive, entry, None)
}

/// An entry of a RAR or 7z archive as its index listed it: one 7-Zip start, no second listing
/// (audit 2026-12-11 ta08 N2, D204). With `format`, 7-Zip reads the archive only as that.
pub fn read_seven_zip_listed(
    exe: &Path,
    archive: &Path,
    entry: &IndexEntry,
    format: Option<&str>,
) -> Result<Vec<u8>, AppError> {
    let inner = entry.name.as_str();
    if entry.encrypted {
        return Err(AppError::InvalidInput(format!(
            "\"{inner}\" in {} is encrypted.",
            archive.display()
        )));
    }
    if entry.size > MAX_ENTRY_BYTES {
        return Err(too_big(inner));
    }
    let switch = format_switch(format);
    let mut args: Vec<&std::ffi::OsStr> = vec![
        "e".as_ref(),
        "-so".as_ref(),
        "-spd".as_ref(),
        "-sccUTF-8".as_ref(),
    ];
    if let Some(switch) = &switch {
        args.push(switch.as_ref());
    }
    args.extend(["--".as_ref(), archive.as_os_str(), entry.raw.as_ref()]);
    let output = platform::run_capped(exe, args, SEVEN_ZIP_TIMEOUT, MAX_ENTRY_BYTES).map_err(
        |e| match e {
            AppError::InvalidInput(_) => too_big(inner),
            other => other,
        },
    )?;
    if output.exit_code != Some(0) {
        return Err(AppError::Io(format!(
            "7-Zip could not unpack \"{inner}\" from {}: {}",
            archive.display(),
            output.messages()
        )));
    }
    Ok(output.stdout)
}
