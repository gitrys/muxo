//! Saves a subtitle track of a file as SRT next to the video (D65, issue #11 part 1, inventory
//! 7.4), with ffmpeg as the old app did. Only text subtitles can become SRT; image subtitles (PGS,
//! VobSub) cannot. A job of its own: ffmpeg reads the whole file, which takes a while.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::AppError;
use crate::jobs::{JobContext, JobKind};
use crate::library::{self, FileStatus, Library};
use crate::mkvmerge::{Track, TrackKind};
use crate::platform;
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

/// "Film.ID3.de.srt": the video's name, the track and its language, as in the old app.
pub fn srt_name(video: &Path, track: &Track) -> String {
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
    format!("{stem}.ID{}.{language}.srt", track.id)
}

/// A path for `name` in `folder` that no file has: `name`, else "Film.ID3.de.2.srt" and so on.
/// Nothing the user has is overwritten.
pub fn free_path(folder: &Path, name: &str) -> PathBuf {
    let first = folder.join(name);
    if !first.exists() {
        return first;
    }
    let base = name.strip_suffix(".srt").unwrap_or(name);
    (2u32..)
        .map(|n| folder.join(format!("{base}.{n}.srt")))
        .find(|path| !path.exists())
        .unwrap_or(first)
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

/// Saves track `id` of `video` as SRT next to it and returns the new file. ffmpeg writes to a
/// temporary file first, which only gets its name once complete; a cancel or a failure leaves
/// nothing behind.
pub fn extract(
    ffmpeg: &Path,
    ffprobe: &Path,
    video: &Path,
    tracks: &[Track],
    id: u32,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<PathBuf, AppError> {
    if !video.is_file() {
        return Err(AppError::Io(format!("{} does not exist.", video.display())));
    }
    let track = extractable(tracks, id)?;
    if !is_subtitle_stream(ffprobe, video, id)? {
        return Err(AppError::ToolFailed(format!(
            "ffmpeg numbers the streams of {} differently; track {id} is not a subtitle there, \
             so nothing was saved.",
            video.display()
        )));
    }
    let folder = video
        .parent()
        .ok_or_else(|| AppError::Io(format!("{} has no folder.", video.display())))?;
    let name = srt_name(video, track);
    let part = folder.join(format!(".{name}.muxo-part"));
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
    let result = platform::run_cancellable(ffmpeg, args, TIMEOUT, cancel).and_then(|output| {
        if output.exit_code == Some(0) && part.is_file() {
            Ok(())
        } else {
            Err(AppError::ToolFailed(format!(
                "ffmpeg could not save the subtitle: {}",
                output.messages()
            )))
        }
    });
    if let Err(e) = result {
        let _ = fs::remove_file(&part);
        return Err(e);
    }
    let target = free_path(folder, &name);
    fs::rename(&part, &target).map_err(|e| {
        let _ = fs::remove_file(&part);
        AppError::Io(format!("{} could not be written: {e}.", target.display()))
    })?;
    Ok(target)
}

// --- The job --------------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractParams {
    pub path: String,
    pub track_id: u32,
}

/// The `subtitle-extract` job kind: one track per job. On success the job's message is the path
/// of the new file, which the window shows and reveals.
pub struct ExtractKind {
    library: Arc<Mutex<Library>>,
    tools: Arc<ToolLocator>,
}

impl ExtractKind {
    pub fn new(library: Arc<Mutex<Library>>, tools: Arc<ToolLocator>) -> Self {
        ExtractKind { library, tools }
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
        let ffmpeg = self.tools.find(&tools::FFMPEG)?;
        let ffprobe = self.tools.find(&tools::FFPROBE)?;
        if let Err(e) = context.progress(None, "Saving the subtitle…") {
            log::warn!("Storing the progress of job {} failed: {e}", context.id());
        }
        let saved = extract(
            &ffmpeg,
            &ffprobe,
            Path::new(&params.path),
            &tracks,
            params.track_id,
            Some(context.cancel_flag()),
        )?;
        context.progress(Some(1.0), &saved.to_string_lossy())
    }

    /// A temporary file left by a crash goes; the next run starts afresh.
    fn recover(&self, params: &serde_json::Value) -> Result<(), AppError> {
        let Ok(params) = serde_json::from_value::<ExtractParams>(params.clone()) else {
            return Ok(());
        };
        let video = Path::new(&params.path);
        let (Some(folder), Ok(tracks)) =
            (video.parent(), ready_tracks(&self.library, &params.path))
        else {
            return Ok(());
        };
        if let Some(track) = tracks.iter().find(|t| t.id == params.track_id) {
            let _ = fs::remove_file(folder.join(format!(".{}.muxo-part", srt_name(video, track))));
        }
        Ok(())
    }
}

/// The tracks of the listed, analysed file `path`.
fn ready_tracks(library: &Mutex<Library>, path: &str) -> Result<Vec<Track>, AppError> {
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
