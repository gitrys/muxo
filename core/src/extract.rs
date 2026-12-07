//! Saves a subtitle track of a file as SRT (D65, issue #11 part 1, inventory 7.4), with ffmpeg as
//! the old app did, also without the text for the hearing impaired and then added to the file as a
//! track (D66, part 2). Only text subtitles can become SRT; image subtitles (PGS, VobSub) cannot.
//! A job of its own: ffmpeg reads the whole file, which takes a while.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::external;
use crate::jobs::{JobContext, JobKind, JobOutcome};
use crate::library::{self, FileStatus, Library, LibrarySnapshot};
use crate::mkvmerge::{self, Track, TrackKind};
use crate::platform;
use crate::remux;
use crate::subtitles::hi::{self, HiRules};
use crate::tools::{self, ToolLocator};

pub const JOB_KIND: &str = "subtitle-extract";

/// ffmpeg reads the whole file (also over a network) before the last cue is written.
const TIMEOUT: Duration = Duration::from_secs(60 * 60);
const PROBE_TIMEOUT: Duration = Duration::from_secs(60);

/// The subtitle codecs stored as text, by mkvmerge's names; ffmpeg turns these into SRT. Also a
/// constant of the bindings, so the window offers "Save as SRT" for the same ones.
pub const TEXT_SUBTITLE_CODECS: &[&str] =
    &["SubRip/SRT", "SubStationAlpha", "WebVTT", "Timed Text"];

/// True for a subtitle stored as text ([`TEXT_SUBTITLE_CODECS`]).
pub fn is_text_subtitle(codec: &str) -> bool {
    TEXT_SUBTITLE_CODECS
        .iter()
        .any(|name| codec.eq_ignore_ascii_case(name))
}

/// What becomes of the track.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ExtractMode {
    /// Saved as SRT (D65).
    #[default]
    Srt,
    /// Saved as SRT without the text for the hearing impaired, "….no-hi.srt" (D66).
    NoHi,
    /// As `NoHi`, then added to the file as a subtitle track (D34, D66).
    AddNoHi,
}

impl ExtractMode {
    fn removes_hi(self) -> bool {
        self != ExtractMode::Srt
    }
}

/// The own subtitle track `id` of `tracks`, if it can be saved as SRT; else why not.
pub fn extractable(tracks: &[Track], id: u32) -> Result<&Track, AppError> {
    let track = tracks
        .iter()
        .find(|t| t.id == id)
        .ok_or_else(|| AppError::InvalidState(format!("The file has no track {id}.")))?;
    if track.kind != TrackKind::Subtitles {
        return Err(AppError::InvalidInput(format!(
            "Track {id} is no subtitle track."
        )));
    }
    if !track.is_own() {
        return Err(AppError::InvalidInput(
            "An added subtitle is a file already.".to_owned(),
        ));
    }
    if !is_text_subtitle(&track.codec) {
        return Err(AppError::InvalidInput(format!(
            "{} is an image subtitle; it cannot become text.",
            track.codec
        )));
    }
    Ok(track)
}

/// "Film.ID3.de.srt", or "Film.ID3.de.no-hi.srt" without HI: the video's name, the track and its
/// language, as in the old app. "no-hi" reads as "HI removed" when the file is added (D34).
pub fn srt_name(video: &Path, track: &Track, no_hi: bool) -> String {
    let stem = video.file_stem().map_or_else(
        || "subtitle".to_owned(),
        |s| s.to_string_lossy().into_owned(),
    );
    let language: String = track
        .language_ietf
        .as_deref()
        .or(track.language.as_deref())
        .unwrap_or("und")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    let language = if language.is_empty() {
        "und".to_owned()
    } else {
        language
    };
    let hi = if no_hi { ".no-hi" } else { "" };
    format!("{stem}.ID{}.{language}{hi}.srt", track.id)
}

/// The names [`free_path`] and [`reserve_free_path`] try for `name` in `folder`: `name`, then
/// "Film.ID3.de.2.srt" and so on; the number goes before the extension, whatever it is
/// ("Film.de.2.ass", D72).
fn candidates<'a>(folder: &'a Path, name: &'a str) -> impl Iterator<Item = PathBuf> + 'a {
    let (base, extension) = match name.rsplit_once('.') {
        Some((base, extension)) if !base.is_empty() => (base, format!(".{extension}")),
        _ => (name, String::new()),
    };
    std::iter::once(folder.join(name))
        .chain((2..=MAX_NUMBER).map(move |n| folder.join(format!("{base}.{n}{extension}"))))
}

/// The highest number a free name gets before Muxo gives up.
const MAX_NUMBER: u32 = 9999;

fn no_free_name(folder: &Path, name: &str) -> AppError {
    AppError::Io(format!(
        "{} has no free name for {name}; tidy up the folder.",
        folder.display()
    ))
}

/// A path for `name` in `folder` that no file has, as offered in the save dialog (D96). A name
/// that cannot be checked is an error, not free (DS B8). Nothing is written: whatever writes
/// there takes the name with [`reserve_free_path`] or asks first.
pub fn free_path(folder: &Path, name: &str) -> Result<PathBuf, AppError> {
    for path in candidates(folder, name) {
        match path.try_exists() {
            Ok(false) => return Ok(path),
            Ok(true) => {}
            Err(e) => return Err(remux::not_checked(&path, &e)),
        }
    }
    Err(no_free_name(folder, name))
}

/// Takes the first free name of [`free_path`] with an empty file made by `create_new` and returns
/// it, so a file that is there (or appears meanwhile) is never replaced: what is written then
/// replaces only Muxo's own empty stand-in (DS B8). The caller removes it if writing fails.
pub fn reserve_free_path(folder: &Path, name: &str) -> Result<PathBuf, AppError> {
    for path in candidates(folder, name) {
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(remux::not_checked(&path, &e)),
        }
    }
    Err(no_free_name(folder, name))
}

/// True if stream `id` of `video` is a subtitle for ffmpeg too, so `-map 0:<id>` takes the track
/// mkvmerge calls `id` (both count in file order, D19) and not something else.
fn is_subtitle_stream(ffprobe: &Path, video: &Path, id: u32) -> Result<bool, AppError> {
    let output = platform::run(
        ffprobe,
        [
            "-v".as_ref(),
            "error".as_ref(),
            "-select_streams".as_ref(),
            id.to_string().as_ref(),
            "-show_entries".as_ref(),
            "stream=codec_type".as_ref(),
            "-of".as_ref(),
            "csv=p=0".as_ref(),
            video.as_os_str(),
        ],
        PROBE_TIMEOUT,
    )?;
    if output.exit_code != Some(0) {
        return Err(AppError::ToolFailed(format!(
            "ffprobe could not read {}: {}",
            video.display(),
            output.messages()
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim() == "subtitle")
}

/// The temporary file ffmpeg writes before the SRT gets its name.
fn part_path(folder: &Path, name: &str) -> PathBuf {
    folder.join(format!(".{name}.muxo-part"))
}

/// Where an export of track `track` of `video` goes unless the user picks another place (D96):
/// next to the video, under a name no file there has yet.
pub fn export_path(video: &Path, track: &Track, no_hi: bool) -> Result<PathBuf, AppError> {
    let folder = video
        .parent()
        .ok_or_else(|| AppError::InvalidInput(format!("{} has no folder.", video.display())))?;
    free_path(folder, &srt_name(video, track, no_hi))
}

/// [`export_path`] asked without stalling (D114): the video's folder first, with a time limit, so
/// a server that is off is reported within seconds; then the free name. Run away from the main
/// thread.
pub fn reachable_export_path(
    video: &Path,
    track: &Track,
    no_hi: bool,
    offline_server: Option<String>,
) -> Result<PathBuf, AppError> {
    let folder = video
        .parent()
        .ok_or_else(|| AppError::InvalidInput(format!("{} has no folder.", video.display())))?;
    crate::reach::check_folder(folder, offline_server)?;
    export_path(video, track, no_hi)
}

/// A place the user chose to export a subtitle to (D96): a full path, ending in `.extension`, in
/// a folder that exists, not a folder itself. The save dialog asked about an existing file
/// already, so one may be replaced.
pub fn checked_target(target: &Path, extension: &str) -> Result<PathBuf, AppError> {
    if !target.is_absolute() {
        return Err(AppError::InvalidInput(format!(
            "{} is not a full path.",
            target.display()
        )));
    }
    let fits = target
        .extension()
        .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case(extension));
    if !fits {
        return Err(AppError::InvalidInput(format!(
            "{} does not end in .{extension}.",
            target.display()
        )));
    }
    if target.is_dir() || !target.parent().is_some_and(Path::is_dir) {
        return Err(AppError::InvalidInput(format!(
            "{} is no place for a file.",
            target.display()
        )));
    }
    Ok(target.to_path_buf())
}

/// Saves track `id` of `video` as SRT to `target` (its folder must exist; a file there is
/// replaced) and returns it; with `no_hi`, without the text for the hearing impaired by those
/// rules. ffmpeg writes to a temporary file next to it first, which only gets the name once
/// complete; a cancel or a failure leaves nothing behind.
pub fn extract(
    tools: &ExtractTools,
    video: &Path,
    tracks: &[Track],
    id: u32,
    target: &Path,
    no_hi: Option<&HiRules>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<PathBuf, AppError> {
    if !video.is_file() {
        return Err(AppError::Io(format!("{} does not exist.", video.display())));
    }
    extractable(tracks, id)?;
    if !is_subtitle_stream(&tools.ffprobe, video, id)? {
        return Err(AppError::ToolFailed(format!(
            "ffmpeg numbers the streams of {} differently; track {id} is not a subtitle there, \
             so nothing was saved.",
            video.display()
        )));
    }
    let (Some(folder), Some(name)) = (target.parent(), target.file_name()) else {
        return Err(AppError::InvalidInput(format!(
            "{} is no place for a file.",
            target.display()
        )));
    };
    let name = name.to_string_lossy();
    let part = part_path(folder, &name);
    let map = format!("0:{id}");
    let args = [
        "-nostdin".as_ref(),
        "-v".as_ref(),
        "error".as_ref(),
        "-y".as_ref(),
        "-i".as_ref(),
        video.as_os_str(),
        "-map".as_ref(),
        map.as_ref(),
        "-c:s".as_ref(),
        "srt".as_ref(),
        "-f".as_ref(),
        "srt".as_ref(),
        part.as_os_str(),
    ];
    let result = platform::run_cancellable(&tools.ffmpeg, args, TIMEOUT, cancel)
        .and_then(|output| {
            if output.exit_code == Some(0) && part.is_file() {
                Ok(())
            } else {
                Err(AppError::ToolFailed(format!(
                    "ffmpeg could not save the subtitle: {}",
                    output.messages()
                )))
            }
        })
        .and_then(|()| match no_hi {
            None => Ok(()),
            Some(rules) => {
                let io = |e: std::io::Error| {
                    AppError::Io(format!("{} could not be read: {e}.", part.display()))
                };
                let text = fs::read_to_string(&part).map_err(io)?;
                fs::write(&part, hi::remove_from_srt(&text, rules)).map_err(io)
            }
        });
    if let Err(e) = result {
        let _ = fs::remove_file(&part);
        return Err(e);
    }
    fs::rename(&part, target).map_err(|e| {
        let _ = fs::remove_file(&part);
        AppError::Io(format!("{} could not be written: {e}.", target.display()))
    })?;
    Ok(target.to_path_buf())
}

/// ffmpeg and ffprobe, found.
pub struct ExtractTools {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
}

// --- The job --------------------------------------------------------------------------------

/// What one job does; the place and the rules are those set when it was asked for, so a retry
/// does the same. An export goes to `target`, the place the user chose (D96); "Add as track
/// without HI" needs none (a field `folder` of older jobs is ignored).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractParams {
    pub path: String,
    pub track_id: u32,
    #[serde(default)]
    pub mode: ExtractMode,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub rules: HiRules,
}

/// The `subtitle-extract` job kind: one track per job. On success the job's message is the path
/// of the new file, which the window shows and reveals.
pub struct ExtractKind {
    library: Arc<Mutex<Library>>,
    tools: Arc<ToolLocator>,
    /// Where added subtitles are kept (D34); `None` without a data folder.
    store: Option<PathBuf>,
    /// Muxo's temporary folder: "Add as track without HI" writes under `subtitle-extract/` there
    /// and leaves nothing (D96); `None` without a data folder.
    temp_dir: Option<PathBuf>,
    notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync>,
}

impl ExtractKind {
    pub fn new(
        library: Arc<Mutex<Library>>,
        tools: Arc<ToolLocator>,
        store: Option<PathBuf>,
        temp_dir: Option<PathBuf>,
        notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync>,
    ) -> Self {
        ExtractKind {
            library,
            tools,
            store,
            temp_dir,
            notify,
        }
    }

    /// Where "Add as track without HI" works; `None` without a data folder.
    fn work_root(&self) -> Option<PathBuf> {
        self.temp_dir.as_ref().map(|t| t.join("subtitle-extract"))
    }

    /// Adds `saved` to the file `path` as a subtitle track, as "Add subtitle…" does (D34).
    fn add(&self, path: &str, saved: &Path) -> Result<(), AppError> {
        let store = self.store.as_ref().ok_or_else(|| {
            AppError::InvalidState(
                "The subtitle was saved, but cannot be added: the data folder is not available."
                    .to_owned(),
            )
        })?;
        let mkvmerge = self.tools.find(&mkvmerge::TOOL)?;
        let (_, next) = library::lock(&self.library).externals_of(path)?;
        let added = external::import(&mkvmerge, store, Path::new(path), saved, next, None)?;
        let (known, snapshot) = {
            let mut library = library::lock(&self.library);
            let known = library.add_external(path, vec![added])?;
            (known, library.snapshot())
        };
        (self.notify)(snapshot);
        external::refuse_known(&known)
    }
}

impl JobKind for ExtractKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let params: ExtractParams = serde_json::from_value(params.clone())
            .map_err(|e| AppError::Internal(format!("Invalid extraction parameters: {e}.")))?;
        context.check_cancelled()?;
        let tracks = ready_tracks(&self.library, &params.path)?;
        let tools = ExtractTools {
            ffmpeg: self.tools.find(&tools::FFMPEG)?,
            ffprobe: self.tools.find(&tools::FFPROBE)?,
        };
        if let Err(e) = context.progress(None, "Saving the subtitle…") {
            log::warn!("Storing the progress of job {} failed: {e}", context.id());
        }
        let video = Path::new(&params.path);
        let no_hi = params.mode.removes_hi().then_some(&params.rules);
        if params.mode == ExtractMode::AddNoHi {
            // Only Muxo's copy stays (D96): written in a work folder, added, and the folder goes,
            // whatever happened.
            let (Some(_), Some(root)) = (&self.store, self.work_root()) else {
                return Err(AppError::InvalidState(
                    "Subtitles cannot be added: the data folder is not available.".to_owned(),
                ));
            };
            let work = root.join(context.id().to_string());
            let track = extractable(&tracks, params.track_id)?;
            let target = work.join(srt_name(video, track, true));
            let added = fs::create_dir_all(&work)
                .map_err(|e| AppError::Io(format!("{} could not be made: {e}.", work.display())))
                .and_then(|()| {
                    extract(
                        &tools,
                        video,
                        &tracks,
                        params.track_id,
                        &target,
                        no_hi,
                        Some(context.cancel_flag()),
                    )
                })
                .and_then(|saved| self.add(&params.path, &saved));
            let _ = fs::remove_dir_all(&work);
            added?;
            let name = target
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            return context.finish(
                &format!("Added {name}"),
                Some(JobOutcome::SubtitleSaved {
                    path: name,
                    added: true,
                }),
            );
        }
        let target = params.target.as_deref().ok_or_else(|| {
            AppError::InvalidInput("Export it again and choose where to save it.".to_owned())
        })?;
        let target = checked_target(Path::new(target), "srt")?;
        let saved = extract(
            &tools,
            video,
            &tracks,
            params.track_id,
            &target,
            no_hi,
            Some(context.cancel_flag()),
        )?;
        let path = saved.to_string_lossy();
        context.finish(
            &path,
            Some(JobOutcome::SubtitleSaved {
                path: path.clone().into_owned(),
                added: false,
            }),
        )
    }

    /// A temporary file left by a crash goes; the next run starts afresh. For "Add …" that is the
    /// whole work folder: only one job runs at a time, so what is there belongs to none. The part
    /// file beside an export target goes in the background (D161): it may be on a server that is
    /// off.
    fn recover(&self, params: &serde_json::Value) -> Result<(), AppError> {
        let Ok(params) = serde_json::from_value::<ExtractParams>(params.clone()) else {
            return Ok(());
        };
        if params.mode == ExtractMode::AddNoHi {
            if let Some(root) = self.work_root() {
                let _ = fs::remove_dir_all(root);
            }
            return Ok(());
        }
        let Some(target) = params.target.map(PathBuf::from) else {
            return Ok(());
        };
        crate::jobs::clean_up_in_background("subtitle-extract-cleanup", move || {
            if let (Some(folder), Some(name)) = (target.parent(), target.file_name()) {
                let _ = fs::remove_file(part_path(folder, &name.to_string_lossy()));
            }
        });
        Ok(())
    }
}

/// The tracks of the listed, analysed file `path`.
pub(crate) fn ready_tracks(library: &Mutex<Library>, path: &str) -> Result<Vec<Track>, AppError> {
    let library = library::lock(library);
    let file = library
        .file(path)
        .ok_or_else(|| AppError::InvalidState(format!("{path} is no longer in the file list.")))?;
    match &file.status {
        FileStatus::Ready { tracks, .. } => Ok(tracks.clone()),
        _ => Err(AppError::InvalidState(format!(
            "{} is not analysed, so its subtitles cannot be saved.",
            file.name
        ))),
    }
}
