//! Downloading a SubDL result (D72, Issue #12 part 2), as the old app did
//! (`electron/subdl/download.ts`): only `https://dl.subdl.com/subtitle/<id>.zip`, at most 20 MB,
//! with the key first and once without it when SubDL refuses it. The archive waits in the data
//! folder for an hour, so choosing another subtitle in it is no second download. One subtitle of
//! it is then exported to the place the user chose, or with "Add to file" added like "Add
//! subtitle…" under a name Muxo reads again (D34), leaving only Muxo's copy (D96).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use specta::Type;

use super::{Subdl, flag_hints};
use crate::AppError;
use crate::extract::{checked_target, free_path, reserve_free_path};
use crate::folders::archive;
use crate::library::{self, Library};
use crate::{external, series, sidecar};

pub const DOWNLOAD_HOST: &str = "https://dl.subdl.com";
pub const MAX_DOWNLOAD_BYTES: u64 = 20 * 1024 * 1024;
pub const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a downloaded archive is used again instead of a new download.
pub const KEEP_ARCHIVE: Duration = Duration::from_secs(60 * 60);
const MAX_LINK_NAME: usize = 200;

pub fn too_large() -> AppError {
    AppError::ToolFailed("The download is larger than 20 MB; Muxo does not take it.".to_owned())
}

/// A result link of the store: SubDL's (see [`checked_subdl_link`]) or an OpenSubtitles result,
/// `opensubtitles:<file id>`, whose file OpenSubtitles keeps here as a ZIP of one entry (D187).
pub fn checked_link(url: &str) -> Result<&str, AppError> {
    if url.starts_with("opensubtitles:") {
        crate::opensubtitles::download::file_id_of(url)?;
        return Ok(url);
    }
    // SubSource's ZIP as it sends it (D194).
    if url.starts_with("subsource:") {
        crate::subsource::download::id_of(url)?;
        return Ok(url);
    }
    // A Jimaku file, put in a ZIP of its own when it is a single subtitle (D195).
    if crate::jimaku::download::is_jimaku_link(url) {
        return Ok(url);
    }
    checked_subdl_link(url)
}

/// A result link as SubDL gives it (key already removed): `/subtitle/<name>.zip`, the name of
/// letters, digits, `.`, `_` and `-` only. Nothing else is downloaded from SubDL.
pub fn checked_subdl_link(url: &str) -> Result<&str, AppError> {
    let name = url
        .strip_prefix("/subtitle/")
        .and_then(|rest| rest.strip_suffix(".zip"));
    match name {
        Some(name)
            if !name.is_empty()
                && name.len() <= MAX_LINK_NAME
                && !name.contains("..")
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')) =>
        {
            Ok(url)
        }
        _ => Err(AppError::InvalidInput(
            "This is no SubDL download link.".to_owned(),
        )),
    }
}

/// A subtitle file in a downloaded archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveEntry {
    /// "/"-separated path inside the archive.
    pub name: String,
    #[specta(type = f64)]
    pub size: u64,
}

/// What `download` found in the archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Downloaded {
    pub entries: Vec<ArchiveEntry>,
    /// The one to take without asking: the only subtitle, or the one with the video's episode.
    pub suggested: Option<String>,
    /// Fetched from SubDL just now (counts as a download); `false` when the archive was there.
    pub downloaded: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TakeMode {
    /// Save, then add as a subtitle track of the file (D34).
    AddToFile,
    SaveOnly,
}

/// Which subtitle of a downloaded archive to take, for which listed file, as what.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TakeRequest {
    /// The listed video.
    pub path: String,
    pub url: String,
    /// The entry of the archive, as `download` listed it.
    pub entry: String,
    /// SubDL's language code (`DE`); `None` or an unusable one: from the entry's name.
    pub language: Option<String>,
    pub forced: bool,
    pub hearing_impaired: bool,
    pub mode: TakeMode,
    /// Where "Save only" exports it, the place the user chose (D96); "Add to file" needs none.
    #[serde(default)]
    pub target: Option<String>,
}

/// The subtitle as it was taken.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Saved {
    /// Where it was exported; `None` when it was only added, as Muxo's copy (D96).
    pub path: Option<String>,
    pub file_name: String,
    /// The language in the name; `None` when neither SubDL nor the entry's name gave one.
    pub language: Option<String>,
    pub forced: bool,
    pub hearing_impaired: bool,
    /// The entry's own name changed the choice of forced or HI ("Film.en.sdh.srt").
    pub by_file_name: bool,
}

/// The subtitles of the archive Muxo adds (SRT, ASS, SSA, VTT, as D34); no VobSub, whose index
/// needs its `.sub` (D191).
pub fn subtitle_entries(archive: &Path) -> Result<Vec<ArchiveEntry>, AppError> {
    Ok(archive::zip_files(archive)?
        .into_iter()
        .filter(|e| sidecar::is_text_subtitle(Path::new(&e.name)))
        .map(|e| ArchiveEntry {
            name: e.name,
            size: e.size,
        })
        .collect())
}

/// The entry to take without asking: the only one, else the only one with the episode of `video`.
pub fn suggest(entries: &[ArchiveEntry], video: Option<&Path>) -> Option<String> {
    if let [only] = entries {
        return Some(only.name.clone());
    }
    let wanted = series::detect(video?)?;
    let episode = wanted.episode?;
    let mut same = entries.iter().filter(|e| {
        series::detect(Path::new(&e.name))
            .is_some_and(|s| s.season == wanted.season && s.episode == Some(episode))
    });
    match (same.next(), same.next()) {
        (Some(one), None) => Some(one.name.clone()),
        _ => None,
    }
}

/// The last part of an entry's path.
fn base_name(entry: &str) -> &str {
    entry.rsplit('/').next().unwrap_or(entry)
}

/// "Film.de.forced.sdh.srt": the video's name, the language, the flags, the extension; the name
/// Muxo reads again (D34).
pub fn file_name_for(
    video: &Path,
    language: Option<&str>,
    forced: bool,
    hearing_impaired: bool,
    extension: &str,
) -> String {
    let stem = video.file_stem().map_or_else(
        || "subtitle".to_owned(),
        |s| s.to_string_lossy().into_owned(),
    );
    let mut name = stem;
    if let Some(language) = language {
        name.push('.');
        name.push_str(language);
    }
    if forced {
        name.push_str(".forced");
    }
    if hearing_impaired {
        name.push_str(".sdh");
    }
    format!("{name}.{}", extension.to_ascii_lowercase())
}

/// Forced / HI as chosen, but what the entry's own name says wins ("deu forced.srt",
/// "Film.en.sdh.srt", "Film.en.nonhi.srt"): `(forced, hearing impaired, changed by the name)`.
pub fn flags_for(entry: &str, forced: bool, hearing_impaired: bool) -> (bool, bool, bool) {
    let name = base_name(entry);
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let taken = flag_hints(stem, None, "").take(forced, hearing_impaired);
    let (taken_forced, taken_hi) = (taken.forced, taken.hearing_impaired);
    (
        taken_forced,
        taken_hi,
        taken_forced != forced || taken_hi != hearing_impaired,
    )
}

/// The language for the name: the service's code when it is 2–3 letters (OpenSubtitles' `PT-BR`
/// as `pt`, D187), else the one the entry's name gives, else none.
fn language_for(subdl: Option<&str>, entry: &str) -> Option<String> {
    let code = subdl.map(|c| {
        let c = c.trim().to_ascii_lowercase();
        match c.split_once('-') {
            Some((primary, _)) => primary.to_owned(),
            None => c,
        }
    });
    match code {
        Some(code)
            if (2..=3).contains(&code.len()) && code.chars().all(|c| c.is_ascii_lowercase()) =>
        {
            Some(code)
        }
        _ => {
            let from_name = sidecar::read_name(base_name(entry)).language;
            (!from_name.is_empty()).then_some(from_name)
        }
    }
}

/// Writes `bytes` as a new file `name` in `folder` (made if missing): the name is taken first
/// with an empty file (so nothing appears under it meanwhile), the content goes to a temporary
/// file that then replaces it. A failure leaves nothing behind.
fn write_new(folder: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, AppError> {
    fs::create_dir_all(folder).map_err(|e| {
        AppError::Io(format!(
            "The folder {} could not be made: {e}.",
            folder.display()
        ))
    })?;
    let target = reserve_free_path(folder, name)?;
    let file_name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let part = folder.join(format!(".{file_name}.muxo-part"));
    let written = fs::write(&part, bytes).and_then(|()| fs::rename(&part, &target));
    if let Err(e) = written {
        let _ = fs::remove_file(&part);
        let _ = fs::remove_file(&target);
        return Err(AppError::Io(format!(
            "{} could not be written: {e}.",
            target.display()
        )));
    }
    Ok(target)
}

/// Writes `bytes` to `target`, replacing a file there: first to a temporary file next to it, so
/// a failure leaves the old file as it was.
fn write_replacing(target: &Path, bytes: &[u8]) -> Result<(), AppError> {
    let (Some(folder), Some(name)) = (target.parent(), target.file_name()) else {
        return Err(AppError::InvalidInput(format!(
            "{} is no place for a file.",
            target.display()
        )));
    };
    let part = folder.join(format!(".{}.muxo-part", name.to_string_lossy()));
    let written = fs::write(&part, bytes).and_then(|()| fs::rename(&part, target));
    if let Err(e) = written {
        let _ = fs::remove_file(&part);
        return Err(AppError::Io(format!(
            "{} could not be written: {e}.",
            target.display()
        )));
    }
    Ok(())
}

/// The folder in the archive folder where "Add to file" writes before Muxo's copy is made (D96).
const TAKE_DIR: &str = "take";

/// The chosen subtitle of an archive and what Muxo makes of it.
struct Planned {
    archive: PathBuf,
    entry: String,
    /// The name Muxo gives it ("Film.de.forced.srt", D34).
    name: String,
    extension: String,
    language: Option<String>,
    forced: bool,
    hearing_impaired: bool,
    by_file_name: bool,
}

impl Planned {
    fn saved(self, exported: Option<&Path>) -> Saved {
        Saved {
            path: exported.map(|p| p.to_string_lossy().into_owned()),
            file_name: exported
                .and_then(Path::file_name)
                .map_or(self.name, |n| n.to_string_lossy().into_owned()),
            language: self.language,
            forced: self.forced,
            hearing_impaired: self.hearing_impaired,
            by_file_name: self.by_file_name,
        }
    }
}

/// Where the save dialog of an export starts, and the extension the file must keep (D96).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportPlace {
    pub path: String,
    pub extension: String,
}

/// Adds the saved subtitle to the listed file `video` as "Add subtitle…" does (D34).
pub fn add_saved(
    library: &Mutex<Library>,
    mkvmerge: &Path,
    store: &Path,
    video: &str,
    saved: &Path,
) -> Result<(), AppError> {
    let (_, next) = library::lock(library).externals_of(video)?;
    let added = external::import(mkvmerge, store, Path::new(video), saved, next, None)?;
    let known = library::lock(library).add_external(video, vec![added])?;
    external::refuse_known(&known)
}

impl Subdl {
    fn archive_dir(&self) -> Result<&Path, AppError> {
        self.archives.as_deref().ok_or_else(|| {
            AppError::InvalidState(
                "Subtitles cannot be downloaded: the data folder is not available.".to_owned(),
            )
        })
    }

    /// Where the archive of `link` waits: named by a hash of the link.
    fn archive_path(&self, link: &str) -> Result<PathBuf, AppError> {
        let hash = Sha256::digest(link.as_bytes());
        let name: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        Ok(self.archive_dir()?.join(format!("{name}.zip")))
    }

    /// Removes waiting archives older than [`KEEP_ARCHIVE`] and temporary files; `everything`
    /// (on start) removes all of them.
    pub fn clean_archives(&self, everything: bool) {
        let Some(dir) = &self.archives else { return };
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            // The work folders of "Add to file" (D96): normally gone at once; left by a crash,
            // they go on the next start.
            if path.is_dir() {
                if everything && let Err(e) = fs::remove_dir_all(&path) {
                    log::warn!("A work folder of SubDL could not be removed: {e}");
                }
                continue;
            }
            let old = everything
                || path.extension().is_some_and(|e| e == "part")
                || entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.elapsed().ok())
                    .is_none_or(|age| age >= KEEP_ARCHIVE);
            if old && let Err(e) = fs::remove_file(&path) {
                log::warn!("A downloaded archive could not be removed: {e}");
            }
        }
    }

    /// Downloads the result `url` (or takes it from the last hour) and lists its subtitles, with
    /// the one to take without asking for the listed `video`.
    pub fn download(&self, url: &str, video: Option<&Path>) -> Result<Downloaded, AppError> {
        let link = checked_subdl_link(url)?;
        self.download_with(link, video, || self.fetch(link))
    }

    /// As [`Subdl::download`], with `fetch` giving the archive when the store has none from the
    /// last hour: for OpenSubtitles, its file as a ZIP of one entry (D187).
    pub fn download_with(
        &self,
        url: &str,
        video: Option<&Path>,
        fetch: impl FnOnce() -> Result<Vec<u8>, AppError>,
    ) -> Result<Downloaded, AppError> {
        let link = checked_link(url)?;
        let target = self.archive_path(link)?;
        let fresh = fs::metadata(&target)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age < KEEP_ARCHIVE);
        if !fresh {
            self.clean_archives(false);
            let bytes = fetch()?;
            let dir = self.archive_dir()?;
            fs::create_dir_all(dir).map_err(|e| {
                AppError::Io(format!(
                    "The folder {} could not be made: {e}.",
                    dir.display()
                ))
            })?;
            let part = target.with_extension("part");
            fs::write(&part, &bytes)
                .and_then(|()| fs::rename(&part, &target))
                .map_err(|e| {
                    let _ = fs::remove_file(&part);
                    AppError::Io(format!("The download could not be kept: {e}."))
                })?;
        }
        let entries = subtitle_entries(&target).inspect_err(|_| {
            // An archive that cannot be read is not used again.
            let _ = fs::remove_file(&target);
        })?;
        if entries.is_empty() {
            return Err(AppError::InvalidInput(
                "The archive holds no subtitle Muxo can add (.srt, .ass, .ssa or .vtt).".to_owned(),
            ));
        }
        let suggested = suggest(&entries, video);
        Ok(Downloaded {
            entries,
            suggested,
            downloaded: !fresh,
        })
    }

    /// The archive bytes: with the key first; refused, once without it (SubDL counts anonymous
    /// downloads apart).
    fn fetch(&self, link: &str) -> Result<Vec<u8>, AppError> {
        let key = self.secrets.key();
        let mut answer = self.transport.download(link, key.as_ref())?;
        if key.is_some() && matches!(answer.0, 401 | 403) {
            log::info!("SubDL download: the key was refused, trying without it");
            answer = self.transport.download(link, None)?;
        }
        let (status, bytes) = answer;
        match status {
            200..=299 => {}
            401 | 403 => {
                return Err(AppError::InvalidState(
                    "SubDL refused the download. Check the key under Settings › SubDL.".to_owned(),
                ));
            }
            404 | 410 => {
                return Err(AppError::InvalidInput(
                    "SubDL no longer has this subtitle.".to_owned(),
                ));
            }
            429 => {
                return Err(AppError::ToolFailed(
                    "SubDL's download limit is reached. Try again tomorrow.".to_owned(),
                ));
            }
            status => {
                return Err(AppError::ToolFailed(format!(
                    "SubDL answered HTTP {status} to the download. Try again later."
                )));
            }
        }
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_DOWNLOAD_BYTES {
            return Err(too_large());
        }
        if !bytes.starts_with(b"PK") {
            return Err(AppError::ToolFailed(
                "SubDL sent no ZIP archive. Try again later.".to_owned(),
            ));
        }
        log::info!("SubDL download: {} KB", bytes.len().div_ceil(1024));
        Ok(bytes)
    }

    /// The chosen subtitle of a downloaded archive, and the name and flags Muxo gives it.
    fn plan(&self, request: &TakeRequest) -> Result<Planned, AppError> {
        let link = checked_link(&request.url)?;
        let archive = self.archive_path(link)?;
        if !archive.is_file() {
            return Err(AppError::InvalidState(
                "The download is no longer there; download it again.".to_owned(),
            ));
        }
        let entries = subtitle_entries(&archive)?;
        let entry = entries
            .iter()
            .find(|e| e.name == request.entry)
            .ok_or_else(|| {
                AppError::InvalidInput(format!("\"{}\" is not in the archive.", request.entry))
            })?;
        let (forced, hearing_impaired, by_file_name) =
            flags_for(&entry.name, request.forced, request.hearing_impaired);
        let language = language_for(request.language.as_deref(), &entry.name);
        let extension = Path::new(base_name(&entry.name))
            .extension()
            .map_or_else(|| "srt".to_owned(), |e| e.to_string_lossy().into_owned());
        let name = file_name_for(
            Path::new(&request.path),
            language.as_deref(),
            forced,
            hearing_impaired,
            &extension,
        );
        Ok(Planned {
            archive,
            entry: entry.name.clone(),
            name,
            extension,
            language,
            forced,
            hearing_impaired,
            by_file_name,
        })
    }

    /// Where an export of the chosen subtitle goes unless the user picks another place: next to
    /// the video, under a name no file there has yet (D96).
    pub fn export_place(&self, request: &TakeRequest) -> Result<ExportPlace, AppError> {
        let planned = self.plan(request)?;
        let video = Path::new(&request.path);
        let folder = video
            .parent()
            .ok_or_else(|| AppError::InvalidInput(format!("{} has no folder.", video.display())))?;
        Ok(ExportPlace {
            path: free_path(folder, &planned.name)?
                .to_string_lossy()
                .into_owned(),
            extension: planned.extension,
        })
    }

    /// Exports the chosen subtitle to `target`, the place the user chose (D96); a file there is
    /// replaced, the save dialog asked. Only exports can be shown in their folder.
    pub fn export(&self, request: &TakeRequest, target: &Path) -> Result<Saved, AppError> {
        let planned = self.plan(request)?;
        let target = checked_target(target, &planned.extension)?;
        let bytes = archive::read_entry(&planned.archive, &planned.entry, None)?;
        write_replacing(&target, &bytes)?;
        log::info!("SubDL subtitle exported: {}", target.display());
        self.saved
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(target.clone());
        Ok(planned.saved(Some(&target)))
    }

    /// Writes the chosen subtitle into a work folder of its own, under the name Muxo reads again
    /// (D34), for "Add to file": the caller adds it ([`add_saved`]) and removes the folder, so
    /// only Muxo's copy stays (D96). Returns what was taken and the file in the work folder.
    pub fn take_for_adding(&self, request: &TakeRequest) -> Result<(Saved, PathBuf), AppError> {
        let planned = self.plan(request)?;
        let bytes = archive::read_entry(&planned.archive, &planned.entry, None)?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let work = self.archive_dir()?.join(TAKE_DIR).join(stamp.to_string());
        let file = write_new(&work, &planned.name, &bytes)?;
        Ok((planned.saved(None), file))
    }

    /// True if `path` was saved from SubDL in this session (only those are shown in the folder).
    pub fn was_saved(&self, path: &Path) -> bool {
        self.saved
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .any(|p| p == path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str) -> ArchiveEntry {
        ArchiveEntry {
            name: name.to_owned(),
            size: 1,
        }
    }

    #[test]
    fn only_subdl_result_links_are_downloaded() {
        assert!(checked_link("/subtitle/3197651-3213944.zip").is_ok());
        assert!(checked_link("opensubtitles:42").is_ok());
        assert!(checked_subdl_link("opensubtitles:42").is_err());
        assert!(checked_link("opensubtitles:4x2").is_err());
        assert!(checked_link("subsource:42").is_ok());
        assert!(checked_link("subsource:4x2").is_err());
        assert!(checked_subdl_link("subsource:42").is_err());
        assert!(checked_link("https://jimaku.cc/entry/1/download/a.srt").is_ok());
        assert!(checked_link("https://example.com/entry/1/download/a.srt").is_err());
        assert!(checked_link("/subtitle/a_b.c-d.zip").is_ok());
        for bad in [
            "/subtitle/.zip",
            "/subtitle/../x.zip",
            "/subtitle/a/b.zip",
            "/subtitle/a.zip?api_key=x",
            "https://evil.example/subtitle/1.zip",
            "/subtitle/1.rar",
            "/other/1.zip",
        ] {
            assert!(checked_link(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_only_subtitle_or_the_episode_is_taken_without_asking() {
        assert_eq!(suggest(&[entry("a.srt")], None).as_deref(), Some("a.srt"));
        let pack = [
            entry("Show.S01E01.srt"),
            entry("Show.S01E02.srt"),
            entry("Show.S02E02.srt"),
        ];
        let video = Path::new("D:/Show/Show - S01E02 - Title.mkv");
        assert_eq!(
            suggest(&pack, Some(video)).as_deref(),
            Some("Show.S01E02.srt")
        );
        assert_eq!(suggest(&pack, None), None);
        assert_eq!(suggest(&pack, Some(Path::new("D:/Film (2010).mkv"))), None);
        // Two of the episode (e.g. en and de): the user chooses.
        let twice = [entry("Show.S01E02.en.srt"), entry("Show.S01E02.de.srt")];
        assert_eq!(suggest(&twice, Some(video)), None);
    }

    #[test]
    fn the_name_says_language_and_flags() {
        let video = Path::new("D:/Films/The.Intern.2015.WEBDL-2160p.mkv");
        assert_eq!(
            file_name_for(video, Some("de"), false, false, "SRT"),
            "The.Intern.2015.WEBDL-2160p.de.srt"
        );
        assert_eq!(
            file_name_for(video, Some("en"), true, true, "ass"),
            "The.Intern.2015.WEBDL-2160p.en.forced.sdh.ass"
        );
        assert_eq!(
            file_name_for(video, None, true, false, "srt"),
            "The.Intern.2015.WEBDL-2160p.forced.srt"
        );
        // Muxo reads its own name back as the subtitle of this video (D34).
        let info = sidecar::read_name("The.Intern.2015.WEBDL-2160p.en.forced.sdh.ass");
        assert_eq!(
            (info.language.as_str(), info.forced, info.hearing_impaired),
            ("en", true, true)
        );
        assert!(sidecar::belongs_to(
            "The.Intern.2015.WEBDL-2160p.en.forced.sdh.ass",
            "The.Intern.2015.WEBDL-2160p.mkv"
        ));
    }

    #[test]
    fn the_entry_name_wins_over_the_choice() {
        assert_eq!(
            flags_for("Subs/deu forced in.srt", false, false),
            (true, false, true)
        );
        assert_eq!(
            flags_for("Movie.en.sdh.srt", false, false),
            (false, true, true)
        );
        assert_eq!(
            flags_for("Movie.en.nonhi.srt", false, true),
            (false, false, true)
        );
        assert_eq!(flags_for("Movie.en.srt", true, true), (true, true, false));
    }

    #[test]
    fn the_language_comes_from_subdl_or_the_entry() {
        assert_eq!(language_for(Some("DE"), "x.srt").as_deref(), Some("de"));
        assert_eq!(
            language_for(Some("BR_PT"), "Film.pt.srt").as_deref(),
            Some("pt")
        );
        assert_eq!(
            language_for(None, "Folder/Film.fre.srt").as_deref(),
            Some("fre")
        );
        assert_eq!(language_for(None, "Film.srt"), None);
        assert_eq!(language_for(Some("PT-BR"), "x.srt").as_deref(), Some("pt"));
    }

    #[test]
    fn free_names_never_overwrite_and_keep_the_extension() {
        let dir = std::env::temp_dir().join(format!("muxo-subdl-write-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let first = write_new(&dir, "Film.de.ass", b"one").unwrap();
        let second = write_new(&dir, "Film.de.ass", b"two").unwrap();
        assert_eq!(first.file_name().unwrap(), "Film.de.ass");
        assert_eq!(second.file_name().unwrap(), "Film.de.2.ass");
        assert_eq!(fs::read(&first).unwrap(), b"one");
        assert_eq!(fs::read(&second).unwrap(), b"two");
        // No temporary file is left.
        let names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 2, "{names:?}");
        let _ = fs::remove_dir_all(&dir);
    }
}
