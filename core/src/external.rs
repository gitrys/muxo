//! Subtitle files added to a video (Inventar 7.1, 7.3, 1.9, D34). Muxo copies each file into its
//! data folder (`subtitles/<video>_<hash>/`), so moving or deleting the original does no harm,
//! and reads the copy with mkvmerge. The copy becomes a track of the video in the proposal with
//! a fixed ID from 1000 on; the remux adds it as a further input.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::AppError;
use crate::folders;
use crate::language::LanguageTag;
use crate::mkvmerge::{self, ExternalSource, Track, TrackKind};
use crate::scan::SkippedPath;
use crate::sidecar;

/// The ID of the first added subtitle of a file; mkvmerge numbers a file's own tracks from 0.
pub const FIRST_ID: u32 = 1000;
/// Characters of the video name in the folder name, for recognising it.
const FOLDER_PREFIX_CHARS: usize = 10;

/// A subtitle file added to a video, as stored with the file list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalSubtitle {
    /// The track's ID in the proposal; never given to another subtitle of the same file.
    pub id: u32,
    /// The user's file, only to not add the same file twice.
    pub original: String,
    /// The track as mkvmerge reads the copy, with language and flags from the file name.
    pub track: Track,
    /// HI removal or a sync changed the copy since it was added or restored (D103). Missing in
    /// subtitles added before, which may have been changed: then they count as changed.
    #[serde(default = "changed_before")]
    pub changed: bool,
}

fn changed_before() -> bool {
    true
}

/// What restoring an added subtitle gave: its cues and character set as added (D103).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restored {
    pub cues: u32,
    pub charset: Option<String>,
}

/// Where the subtitle as it was added is kept, next to Muxo's copy (D103): HI removal and sync
/// change the copy, "Restore original" takes this back.
pub fn backup_of(copy: &Path) -> PathBuf {
    let mut name = copy.as_os_str().to_owned();
    name.push(".muxo-original");
    PathBuf::from(name)
}

impl ExternalSubtitle {
    pub fn copy(&self) -> Option<&Path> {
        self.track
            .external
            .as_ref()
            .map(|e| Path::new(e.path.as_str()))
    }

    /// Why "Restore original" cannot work (D103); `None` when it can.
    pub fn restore_blocked(&self) -> Option<String> {
        let Some(copy) = self.copy() else {
            return Some("Muxo has no copy of this subtitle.".to_owned());
        };
        if !copy.is_file() {
            return Some("Muxo's copy is missing; add the subtitle again.".to_owned());
        }
        if !self.changed {
            return Some("Unchanged since it was added.".to_owned());
        }
        if !backup_of(copy).is_file() && !original_there(Path::new(&self.original)) {
            return Some(format!(
                "Muxo kept no original of it, and {} is gone.",
                self.original
            ));
        }
        None
    }

    /// The track for the proposal, marked missing when the copy is gone.
    pub fn current_track(&self) -> Track {
        let mut track = self.track.clone();
        if let Some(external) = &mut track.external {
            external.missing = !sidecar::copy_complete(Path::new(&external.path));
        }
        track
    }
}

/// Where the copies go, and whether subtitles next to a video come with it (D34). Shared by the
/// analysis, which adds those, and the settings, which switch it.
#[derive(Debug)]
pub struct SubtitleStore {
    root: PathBuf,
    sidecars: AtomicBool,
}

impl SubtitleStore {
    pub fn new(root: PathBuf, sidecars: bool) -> SubtitleStore {
        SubtitleStore {
            root,
            sidecars: AtomicBool::new(sidecars),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Where the copies of subtitles without a video go (D116): `loose-subtitles/` next to
    /// `root`, apart from the copies of added subtitles, whose tidy-up keeps only folders of
    /// listed videos.
    pub fn loose_root(&self) -> PathBuf {
        self.root.with_file_name("loose-subtitles")
    }

    pub fn sidecars(&self) -> bool {
        self.sidecars.load(Ordering::Relaxed)
    }

    pub fn set_sidecars(&self, on: bool) {
        self.sidecars.store(on, Ordering::Relaxed);
    }
}

/// The folder of a video's copies: the start of its name and a hash of its full path, so videos
/// with the same name start (episodes of a season) do not share one.
pub fn folder_for(root: &Path, video: &Path) -> PathBuf {
    let stem: String = video
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '.' | '-' | '_'))
        .take(FOLDER_PREFIX_CHARS)
        .collect();
    let hash = Sha256::digest(video.to_string_lossy().as_bytes());
    let hex: String = hash.iter().take(4).map(|b| format!("{b:02x}")).collect();
    root.join(format!("{}_{hex}", stem.trim()))
}

/// The subtitle files next to `video` that belong to it by name (`Film.de.srt` for `Film.mkv`),
/// sorted. A folder that cannot be read gives none.
pub fn sidecars_of(video: &Path) -> Vec<PathBuf> {
    let (Some(dir), Some(name)) = (video.parent(), video.file_name()) else {
        return Vec::new();
    };
    let video_name = name.to_string_lossy();
    let mut found: Vec<PathBuf> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
                .filter(|e| sidecar::belongs_to(&e.file_name().to_string_lossy(), &video_name))
                .map(|e| e.path())
                // A VobSub index without its pictures cannot be read (D191).
                .filter(|p| !sidecar::is_vobsub(p) || sidecar::vobsub_pictures(p).is_some())
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    found
}

/// What adding several subtitle files to a video did (D34).
#[derive(Debug, Default)]
pub struct Imported {
    /// Copied and read, with IDs counted on from `next`.
    pub added: Vec<ExternalSubtitle>,
    /// Added before (or twice in the list): left alone.
    pub known: Vec<PathBuf>,
    /// Not added, with the reason.
    pub failed: Vec<(PathBuf, AppError)>,
}

/// Adds the subtitle files `originals` to `video`: each one not added yet (by its path, in
/// `known` or earlier in the list) is copied and read with the next free ID from `next` on. The
/// one way both the automatic pick-up and "Add subtitle…" take files (ta_06 B1).
pub fn import_all(
    mkvmerge: &Path,
    root: &Path,
    video: &Path,
    originals: &[PathBuf],
    known: &[ExternalSubtitle],
    next: u32,
    seven_zip: Option<&Path>,
) -> Imported {
    let mut imported = Imported::default();
    let mut next = next;
    for original in originals {
        let key = original.to_string_lossy();
        let seen = known.iter().any(|e| e.original == key)
            || imported.added.iter().any(|e| e.original == key);
        if seen {
            imported.known.push(original.clone());
            continue;
        }
        match import(mkvmerge, root, video, original, next, seven_zip) {
            Ok(subtitle) => {
                imported.added.push(subtitle);
                next = next.saturating_add(1);
            }
            Err(error) => {
                log::warn!("The subtitle {} was not added: {error}", original.display());
                imported.failed.push((original.clone(), error));
            }
        }
    }
    imported
}

/// Copies the subtitles without a video among `files` (D116) into `root` and reads them, each
/// keyed by the user's file as a video keys its added subtitles. SRT only, as the HI removal reads
/// only SRT. A file in `known` (in the list already) or given twice is left out, like one that
/// cannot be read, with the reason. Called off the main thread: copies may go over the network.
pub fn import_loose(
    mkvmerge: &Path,
    root: &Path,
    files: Vec<String>,
    known: &[String],
    seven_zip: Option<&Path>,
) -> (Vec<ExternalSubtitle>, Vec<SkippedPath>) {
    let mut added: Vec<ExternalSubtitle> = Vec::new();
    let mut failed = Vec::new();
    for file in files {
        let original = PathBuf::from(&file);
        let skip = |reason: &str| SkippedPath {
            path: file.clone(),
            reason: reason.to_owned(),
        };
        if known.contains(&file) || added.iter().any(|a| a.original == file) {
            failed.push(skip("in the list already"));
            continue;
        }
        let srt = original
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("srt"));
        if !srt {
            failed.push(skip(
                "only SRT subtitles can be worked on without a video (HI removal)",
            ));
            continue;
        }
        // The user's file is the key of its folder, as a video is for added subtitles.
        match import(
            mkvmerge,
            root,
            &original,
            &original,
            crate::library::LOOSE_ID,
            seven_zip,
        ) {
            Ok(subtitle) => added.push(subtitle),
            Err(e) => failed.push(skip(&e.to_string())),
        }
    }
    (added, failed)
}

/// Copies `original` into the folder of `video` and reads the copy: one subtitle track, with
/// language and flags from the file name and the cues counted. A VobSub index comes with its
/// `.sub`, copied under the same name (D191). On a failure the copy is removed again.
pub fn import(
    mkvmerge: &Path,
    root: &Path,
    video: &Path,
    original: &Path,
    id: u32,
    seven_zip: Option<&Path>,
) -> Result<ExternalSubtitle, AppError> {
    let file_name = original
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| AppError::InvalidInput(format!("{} is no file.", original.display())))?;
    if !sidecar::is_subtitle(original) {
        return Err(AppError::InvalidInput(format!(
            "{file_name} is no subtitle file Muxo adds (.srt, .ass, .ssa, .vtt or .idx with its .sub)."
        )));
    }
    let vobsub = sidecar::is_vobsub(original);
    let content = read_original(original, seven_zip)?;
    let pictures = if vobsub {
        Some(read_pictures(original, &file_name, seven_zip)?)
    } else {
        None
    };
    let folder = folder_for(root, video);
    fs::create_dir_all(&folder).map_err(|e| {
        AppError::Io(format!(
            "The folder {} could not be made: {e}.",
            folder.display()
        ))
    })?;
    let copy = reserve_name(&folder, &file_name, vobsub)?;
    let written = fs::write(&copy, &content).and_then(|()| match &pictures {
        Some(pictures) => fs::write(sidecar::vobsub_pictures_name(&copy), pictures),
        None => Ok(()),
    });
    if let Err(e) = written {
        remove_files(&copy);
        return Err(AppError::Io(format!(
            "{} could not be copied: {e}.",
            original.display()
        )));
    }

    // The subtitle as added stays next to the copy, for "Restore original" (D103).
    let read = fs::write(backup_of(&copy), &content)
        .map_err(|e| {
            AppError::Io(format!(
                "{} could not be kept as added: {e}.",
                original.display()
            ))
        })
        .and_then(|()| read_copy(mkvmerge, &copy, &file_name, video, &content, id));
    match read {
        Ok(track) => Ok(ExternalSubtitle {
            id,
            original: original.to_string_lossy().into_owned(),
            track,
            changed: false,
        }),
        Err(error) => {
            remove_files(&copy);
            let _ = fs::remove_file(backup_of(&copy));
            remove_if_empty(&folder);
            Err(error)
        }
    }
}

/// Removes a copy that failed, with the `.sub` of a VobSub index.
fn remove_files(copy: &Path) {
    let _ = fs::remove_file(copy);
    if sidecar::is_vobsub(copy) {
        let _ = fs::remove_file(sidecar::vobsub_pictures_name(copy));
    }
}

/// The pictures of the VobSub index `original` (D191): the `.sub` of the same name next to it, in
/// a folder or in the same archive.
fn read_pictures(
    original: &Path,
    file_name: &str,
    seven_zip: Option<&Path>,
) -> Result<Vec<u8>, AppError> {
    let missing = || {
        AppError::InvalidInput(format!(
            "{file_name} is a VobSub index; its pictures ({}) must lie next to it.",
            sidecar::vobsub_pictures_name(Path::new(file_name)).display()
        ))
    };
    if !original.is_file()
        && let Some((zip, inner)) = folders::archive::locate(original)
        && !inner.is_empty()
    {
        // The entry name in either case, as on disk.
        let inner = Path::new(&inner);
        for candidate in [inner.with_extension("sub"), inner.with_extension("SUB")] {
            if let Ok(bytes) =
                folders::archive::read_entry(&zip, &candidate.to_string_lossy(), seven_zip)
            {
                return Ok(bytes);
            }
        }
        return Err(missing());
    }
    let pictures = sidecar::vobsub_pictures(original).ok_or_else(missing)?;
    fs::read(&pictures)
        .map_err(|e| AppError::Io(format!("{} could not be read: {e}.", pictures.display())))
}

/// Whether the user's file `original` can still be read: a file, or a subtitle in an archive.
fn original_there(original: &Path) -> bool {
    original.is_file()
        || folders::archive::locate(original).is_some_and(|(_, inner)| !inner.is_empty())
}

/// Puts the subtitle back as it was added (D103): Muxo's copy gets the content kept next to it,
/// or, for a subtitle added before Muxo kept one, the user's file again (which is then kept too).
/// Written under another name and renamed, so a failure leaves the copy as it was.
pub fn restore(
    subtitle: &ExternalSubtitle,
    seven_zip: Option<&Path>,
) -> Result<Restored, AppError> {
    if let Some(reason) = subtitle.restore_blocked() {
        return Err(AppError::InvalidState(reason));
    }
    let (Some(copy), Some(external)) = (subtitle.copy(), subtitle.track.external.as_ref()) else {
        return Err(AppError::Internal(
            "The added subtitle has no copy.".to_owned(),
        ));
    };
    let io = |path: &Path, e: std::io::Error| AppError::Io(format!("{}: {e}.", path.display()));
    let backup = backup_of(copy);
    let content = if backup.is_file() {
        fs::read(&backup).map_err(|e| io(&backup, e))?
    } else {
        let content = read_original(Path::new(&subtitle.original), seven_zip)?;
        fs::write(&backup, &content).map_err(|e| io(&backup, e))?;
        content
    };
    let mut part = copy.as_os_str().to_owned();
    part.push(".muxo-part");
    let part = PathBuf::from(part);
    fs::write(&part, &content).map_err(|e| io(&part, e))?;
    fs::rename(&part, copy).map_err(|e| {
        let _ = fs::remove_file(&part);
        io(copy, e)
    })?;
    let extension = Path::new(&external.file_name)
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(Restored {
        cues: sidecar::count_cues(&content, &extension),
        charset: sidecar::charset_of(&content).map(str::to_owned),
    })
}

/// The bytes of `original`: a file, or a subtitle inside an archive the sidebar shows (D59; RAR
/// and 7z with 7-Zip, D61), read straight out of it.
fn read_original(original: &Path, seven_zip: Option<&Path>) -> Result<Vec<u8>, AppError> {
    if !original.is_file()
        && let Some((zip, inner)) = folders::archive::locate(original)
        && !inner.is_empty()
    {
        return folders::archive::read_entry(&zip, &inner, seven_zip);
    }
    fs::read(original)
        .map_err(|e| AppError::Io(format!("{} could not be read: {e}.", original.display())))
}

fn read_copy(
    mkvmerge: &Path,
    copy: &Path,
    file_name: &str,
    video: &Path,
    content: &[u8],
    id: u32,
) -> Result<Track, AppError> {
    let tracks = mkvmerge::identify(mkvmerge, copy)?;
    let mut track = match tracks.as_slice() {
        [one] if one.kind == TrackKind::Subtitles => one.clone(),
        _ => {
            return Err(AppError::UnsupportedFile(format!(
                "{file_name} holds no single subtitle track mkvmerge can read."
            )));
        }
    };
    // A subtitle without a video is its own key (`import_loose`): nothing to compare its name with.
    let info = match video.file_name().map(|n| n.to_string_lossy()) {
        Some(video_name) if video_name != file_name => {
            sidecar::read_name_beside(file_name, &video_name)
        }
        _ => sidecar::read_name(file_name),
    };
    let extension = Path::new(file_name)
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_default();
    let source_id = track.id;
    track.id = id;
    track.language = None;
    track.language_ietf = LanguageTag::parse(&info.language).map(|l| l.to_string());
    track.flags.default = false;
    track.flags.forced = info.forced;
    track.flags.hearing_impaired = info.hearing_impaired;
    track.flags.commentary = info.commentary;
    track.cues = Some(sidecar::count_cues(content, &extension));
    track.cues_estimated = false;
    track.number = None;
    // VobSub holds pictures: no character set for mkvmerge (D191).
    let charset = if sidecar::is_vobsub(copy) {
        None
    } else {
        sidecar::charset_of(content).map(str::to_owned)
    };
    track.external = Some(ExternalSource {
        path: copy.to_string_lossy().into_owned(),
        file_name: file_name.to_owned(),
        source_id,
        charset,
        missing: false,
    });
    Ok(track)
}

/// Takes `name` in `folder`, else "name (2).ext" and so on, with an empty file made by
/// `create_new`, so another copy there is never replaced (DS B8). With `pictures` (a VobSub
/// index, D191) the `.sub` of the same name is taken too, so both keep one name. The caller
/// removes them if writing fails.
fn reserve_name(folder: &Path, name: &str, pictures: bool) -> Result<PathBuf, AppError> {
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let numbered = (2..=9999).map(|n| folder.join(format!("{stem} ({n}).{ext}")));
    let take = |path: &Path| {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map(|_| ())
    };
    for path in std::iter::once(folder.join(name)).chain(numbered) {
        match take(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(crate::remux::not_checked(&path, &e)),
        }
        if !pictures {
            return Ok(path);
        }
        let sub = sidecar::vobsub_pictures_name(&path);
        match take(&sub) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let _ = fs::remove_file(&path);
            }
            Err(e) => {
                let _ = fs::remove_file(&path);
                return Err(crate::remux::not_checked(&sub, &e));
            }
        }
    }
    Err(AppError::Io(format!(
        "{} has no free name for {name}.",
        folder.display()
    )))
}

/// Deletes Muxo's copy of an added subtitle (never the user's file) and its folder once empty.
pub fn remove_copy(subtitle: &ExternalSubtitle) {
    let Some(copy) = subtitle.copy() else {
        return;
    };
    let mut files = vec![copy.to_path_buf(), backup_of(copy)];
    if sidecar::is_vobsub(copy) {
        files.push(sidecar::vobsub_pictures_name(copy));
    }
    for file in files {
        if let Err(e) = fs::remove_file(&file)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            log::warn!("The copy {} could not be deleted: {e}", file.display());
        }
    }
    if let Some(folder) = copy.parent() {
        remove_if_empty(folder);
    }
}

/// For a subtitle added on its own (a saved export, a download): those [`Library::add_external`]
/// skipped because their user file is added already lose their copy, and adding them failed
/// instead of seeming to work (D34 addendum).
///
/// [`Library::add_external`]: crate::library::Library::add_external
pub fn refuse_known(known: &[ExternalSubtitle]) -> Result<(), AppError> {
    let Some(first) = known.first() else {
        return Ok(());
    };
    known.iter().for_each(remove_copy);
    let name = Path::new(&first.original).file_name().map_or_else(
        || first.original.clone(),
        |n| n.to_string_lossy().into_owned(),
    );
    Err(AppError::InvalidState(format!(
        "{name} is added to this file already."
    )))
}

/// Deletes the copies of a video that left the list.
pub fn remove_folder(root: &Path, video: &Path) {
    let folder = folder_for(root, video);
    if let Err(e) = fs::remove_dir_all(&folder)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        log::warn!(
            "The copies in {} could not be deleted: {e}",
            folder.display()
        );
    }
}

/// Deletes the folders of copies in `root` that belong to none of `listed` (D96): left when
/// deleting a folder failed once, or by a crash. Only folders right in `root` go; files there and
/// the user's files elsewhere stay. Returns how many went; a failure is logged and the folder
/// tried again on the next start. Call it only with the whole list as loaded, never with one that
/// could not be read: then every folder would look like an orphan.
pub fn remove_orphans(root: &Path, listed: &[PathBuf]) -> usize {
    let mut removed = 0;
    for path in orphans(root, listed) {
        match fs::remove_dir_all(&path) {
            Ok(()) => removed += 1,
            Err(e) => log::warn!(
                "The orphaned copies in {} could not be deleted: {e}",
                path.display()
            ),
        }
    }
    removed
}

/// As [`remove_orphans`], but moves the folders into `aside`: after a restore that lost the file list
/// they may hold the user's work on files it named (D231). A folder there of the same name stays, and
/// the new one gets a number. Returns how many were moved; one that fails stays where it is.
pub fn set_aside_orphans(root: &Path, listed: &[PathBuf], aside: &Path) -> usize {
    let mut moved = 0;
    for path in orphans(root, listed) {
        let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            continue;
        };
        let free = std::iter::once(aside.join(&name))
            .chain((2..).map(|n| aside.join(format!("{name} ({n})"))))
            .find(|target| !target.exists());
        let Some(target) = free else { continue };
        match fs::create_dir_all(aside).and_then(|()| fs::rename(&path, &target)) {
            Ok(()) => moved += 1,
            Err(e) => log::warn!(
                "The copies in {} could not be moved to {}: {e}",
                path.display(),
                target.display()
            ),
        }
    }
    moved
}

/// The folders right in `root` that belong to none of `listed`.
fn orphans(root: &Path, listed: &[PathBuf]) -> Vec<PathBuf> {
    let keep: std::collections::HashSet<PathBuf> =
        listed.iter().map(|video| folder_for(root, video)).collect();
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .map(|entry| entry.path())
        .filter(|path| !keep.contains(path))
        .collect()
}

fn remove_if_empty(folder: &Path) {
    // Fails while files are in it, which is the point.
    let _ = fs::remove_dir(folder);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn episodes_of_a_season_get_their_own_folders() {
        let root = Path::new("data/subtitles");
        let one = folder_for(root, Path::new("D:/Show/Season 01/Show S01E01.mkv"));
        let two = folder_for(root, Path::new("D:/Show/Season 01/Show S01E02.mkv"));
        assert_ne!(one, two);
        let name = one
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        assert!(name.starts_with("Show S01E0_"), "{name}");
        assert_eq!(name.len(), "Show S01E0_".len() + 8);
    }
}
