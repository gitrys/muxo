//! Plays a file with a chosen subtitle track in mpv (D64, inventory 8.1 and 8.3), in mpv's own
//! window (D6), as the old app did. The track table's "Play" starts mpv and leaves it; the cue
//! list of the Subtitles tab (D75) keeps one mpv it controls over mpv's IPC channel.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use specta::Type;

use crate::AppError;
use crate::mkvmerge::{Track, TrackKind};
use crate::platform;

/// The playback speeds the setting allows; 1 is normal speed.
pub const MIN_SPEED: f64 = 0.25;
pub const MAX_SPEED: f64 = 4.0;
/// mpv's window, as in the old app.
const GEOMETRY: &str = "960x540";

/// What the window asks to play (D64, D75, D100): the listed file, its subtitle track and the
/// audio track.
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PlayRequest {
    pub path: String,
    pub track_id: u32,
    /// `None`: mpv's own choice, the file's default audio track.
    pub audio_track_id: Option<u32>,
}

/// What the window asks the controlled mpv to show for a sync by hand (D104): the listed file, its
/// added subtitle and audio track, where to stand (or play from), and the cues moved so (a
/// preview; `None`: the subtitle as it is).
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MpvShow {
    pub path: String,
    pub track_id: u32,
    pub audio_track_id: Option<u32>,
    pub at_ms: u32,
    pub paused: bool,
    pub retime: Option<crate::retime::Retime>,
}

/// Which subtitle mpv shows.
#[derive(Debug, Clone, PartialEq)]
pub enum SubtitleChoice {
    /// A track of the file: mpv's `--sid`, the 1-based place among the file's subtitle tracks.
    Embedded { sid: usize },
    /// A subtitle file added to the video (D34): Muxo's copy, which mpv lists after the file's
    /// own subtitle tracks, so its `--sid` is one more than their number.
    External { path: PathBuf, sid: usize },
}

/// The subtitle mpv shows for track `id` of `tracks` (the file's own tracks, then the added ones).
pub fn subtitle_choice(tracks: &[Track], id: u32) -> Result<SubtitleChoice, AppError> {
    let track = tracks
        .iter()
        .find(|t| t.id == id)
        .ok_or_else(|| AppError::InvalidState(format!("The file has no track {id}.")))?;
    if track.kind != TrackKind::Subtitles {
        return Err(AppError::InvalidInput(format!(
            "Track {id} is no subtitle track."
        )));
    }
    let mut own: Vec<u32> = tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Subtitles && t.is_own())
        .map(|t| t.id)
        .collect();
    own.sort_unstable();
    match &track.external {
        None => {
            let place = own.iter().position(|other| *other == id).ok_or_else(|| {
                AppError::Internal(format!("Track {id} is not among the subtitle tracks."))
            })?;
            Ok(SubtitleChoice::Embedded { sid: place + 1 })
        }
        Some(external) if external.missing => Err(AppError::InvalidState(format!(
            "Muxo's copy of {} is missing; add the subtitle again.",
            external.file_name
        ))),
        Some(external) => Ok(SubtitleChoice::External {
            path: PathBuf::from(&external.path),
            sid: own.len() + 1,
        }),
    }
}

/// mpv's `--aid` for the audio track `id` of `tracks`: its 1-based place among the file's own
/// audio tracks in file order, as mpv counts them (D100).
pub fn audio_choice(tracks: &[Track], id: u32) -> Result<usize, AppError> {
    let track = tracks
        .iter()
        .find(|t| t.id == id)
        .ok_or_else(|| AppError::InvalidState(format!("The file has no track {id}.")))?;
    if track.kind != TrackKind::Audio || !track.is_own() {
        return Err(AppError::InvalidInput(format!(
            "Track {id} is no audio track of the file."
        )));
    }
    let mut own: Vec<u32> = tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Audio && t.is_own())
        .map(|t| t.id)
        .collect();
    own.sort_unstable();
    own.iter()
        .position(|other| *other == id)
        .map(|place| place + 1)
        .ok_or_else(|| AppError::Internal(format!("Track {id} is not among the audio tracks.")))
}

/// The speed for mpv: the setting within [`MIN_SPEED`] and [`MAX_SPEED`], else normal speed.
pub fn checked_speed(speed: f64) -> Result<f64, AppError> {
    if speed.is_finite() && (MIN_SPEED..=MAX_SPEED).contains(&speed) {
        Ok(speed)
    } else {
        Err(AppError::InvalidInput(format!(
            "The playback speed must be between {MIN_SPEED} and {MAX_SPEED}."
        )))
    }
}

/// mpv's arguments: its own window at once and kept open at the end, the subtitle, the audio
/// track if one is chosen (`--aid`, D100; else mpv's own choice, the file's default), the speed
/// unless normal, and the file after `--`, so no file name is read as an option.
pub fn mpv_args(
    video: &Path,
    subtitle: &SubtitleChoice,
    aid: Option<usize>,
    speed: f64,
) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![
        "--force-window=immediate".into(),
        "--keep-open=yes".into(),
        format!("--geometry={GEOMETRY}").into(),
    ];
    if (speed - 1.0).abs() > f64::EPSILON {
        args.push(format!("--speed={speed}").into());
    }
    match subtitle {
        SubtitleChoice::Embedded { sid } => args.push(format!("--sid={sid}").into()),
        SubtitleChoice::External { path, sid } => {
            let mut file = OsString::from("--sub-file=");
            file.push(path.as_os_str());
            args.push(file);
            args.push(format!("--sid={sid}").into());
        }
    }
    if let Some(aid) = aid {
        args.push(format!("--aid={aid}").into());
    }
    args.push("--".into());
    args.push(video.as_os_str().to_owned());
    args
}

/// Starts mpv with `video`, its subtitle track `id` (D64) and the audio track `audio_id`, if
/// one is chosen (D100).
pub fn play(
    mpv: &Path,
    video: &Path,
    tracks: &[Track],
    id: u32,
    audio_id: Option<u32>,
    speed: f64,
) -> Result<(), AppError> {
    let subtitle = checked_choice(video, tracks, id)?;
    let aid = audio_id.map(|a| audio_choice(tracks, a)).transpose()?;
    platform::spawn_detached(mpv, mpv_args(video, &subtitle, aid, checked_speed(speed)?))
}

/// The subtitle for mpv, once the video and the copy of an added subtitle are there.
fn checked_choice(video: &Path, tracks: &[Track], id: u32) -> Result<SubtitleChoice, AppError> {
    if !video.is_file() {
        return Err(AppError::Io(format!("{} does not exist.", video.display())));
    }
    let subtitle = subtitle_choice(tracks, id)?;
    if let SubtitleChoice::External { path, .. } = &subtitle
        && !path.is_file()
    {
        return Err(AppError::InvalidState(format!(
            "Muxo's copy of the subtitle is missing ({}); add it again.",
            path.display()
        )));
    }
    Ok(subtitle)
}

// --- The controlled mpv of the cue list (D75) ---------------------------------------------------

/// What Muxo's controlled mpv was started with: the file, its subtitle track and the audio track
/// (none: mpv's own choice).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub video: PathBuf,
    pub track_id: u32,
    pub audio_id: Option<u32>,
    /// Another file shown for the track, e.g. a preview of moved cues (D104); `None`: the track.
    pub subtitle: Option<PathBuf>,
}

/// The channel of Muxo's controlled mpv: one per running Muxo.
pub fn ipc_path(temp_dir: &Path) -> PathBuf {
    platform::mpv_ipc_path(&format!("muxo-mpv-{}", std::process::id()), temp_dir)
}

/// mpv's arguments for playing from `start_ms` on and listening at `ipc`: those of [`mpv_args`],
/// with `--start` and `--input-ipc-server` before the file.
pub fn mpv_args_at(
    video: &Path,
    subtitle: &SubtitleChoice,
    aid: Option<usize>,
    speed: f64,
    start_ms: u64,
    ipc: &Path,
) -> Vec<OsString> {
    let mut args = mpv_args(video, subtitle, aid, speed);
    // The last two are "--" and the file.
    let at = args.len().saturating_sub(2);
    let mut server = OsString::from("--input-ipc-server=");
    server.push(ipc.as_os_str());
    args.splice(
        at..at,
        [format!("--start={}", seconds(start_ms)).into(), server],
    );
    args
}

/// [`mpv_args_at`] for an mpv that starts paused there (D104: a scene to sync stands still).
pub fn mpv_args_paused_at(
    video: &Path,
    subtitle: &SubtitleChoice,
    aid: Option<usize>,
    speed: f64,
    start_ms: u64,
    ipc: &Path,
) -> Vec<OsString> {
    let mut args = mpv_args_at(video, subtitle, aid, speed, start_ms, ipc);
    let at = args.len().saturating_sub(2);
    args.insert(at, "--pause".into());
    args
}

fn seconds(ms: u64) -> f64 {
    ms as f64 / 1000.0
}

/// What [`play_at`] plays: the file with its tracks, the subtitle and the audio track (none:
/// mpv's own choice), the speed and where.
#[derive(Debug, Clone, Copy)]
pub struct PlayAt<'a> {
    pub video: &'a Path,
    pub tracks: &'a [Track],
    pub track_id: u32,
    pub audio_id: Option<u32>,
    pub speed: f64,
    pub start_ms: u64,
    /// Stand still there instead of playing (D104).
    pub paused: bool,
    /// Show this file for the added subtitle instead of Muxo's copy, e.g. a preview (D104).
    pub subtitle: Option<&'a Path>,
}

/// Plays `video` with its subtitle track `id` from `start_ms` on (D75, the cue list): if the mpv
/// Muxo started (`shown`, listening at `ipc`) still shows this file, track and audio track, it
/// jumps there and plays; else that mpv is closed, so one window stays, and a new one starts at
/// the cue. Returns what mpv shows now.
pub fn play_at(
    mpv: &Path,
    request: &PlayAt<'_>,
    ipc: &Path,
    shown: Option<&Shown>,
) -> Result<Shown, AppError> {
    let PlayAt {
        video,
        tracks,
        track_id: id,
        audio_id,
        speed,
        start_ms,
        paused,
        subtitle: other,
    } = *request;
    let mut subtitle = checked_choice(video, tracks, id)?;
    if let Some(other) = other {
        let SubtitleChoice::External { sid, .. } = subtitle else {
            return Err(AppError::InvalidInput(
                "Only an added subtitle can be shown with other times.".to_owned(),
            ));
        };
        subtitle = SubtitleChoice::External {
            path: other.to_path_buf(),
            sid,
        };
    }
    let aid = audio_id.map(|a| audio_choice(tracks, a)).transpose()?;
    let speed = checked_speed(speed)?;
    let now = Shown {
        video: video.to_path_buf(),
        track_id: id,
        audio_id,
        subtitle: other.map(Path::to_path_buf),
    };
    let listening = platform::mpv_command(ipc, &[json!("get_property"), json!("path")]);
    let same_file =
        matches!(&listening, Ok(Some(Value::String(path))) if same_path(Path::new(path), video));
    if same_file && shown == Some(&now) {
        // Exact: a scene to sync is set to the frame, not to the keyframe before it (D104).
        platform::mpv_command(
            ipc,
            &[
                json!("seek"),
                json!(seconds(start_ms)),
                json!("absolute+exact"),
            ],
        )?;
        platform::mpv_command(ipc, &[json!("set_property"), json!("pause"), json!(paused)])?;
        return Ok(now);
    }
    if matches!(listening, Ok(Some(_)) | Err(_)) {
        close(ipc);
    }
    let args = if paused {
        mpv_args_paused_at(video, &subtitle, aid, speed, start_ms, ipc)
    } else {
        mpv_args_at(video, &subtitle, aid, speed, start_ms, ipc)
    };
    platform::spawn_detached(mpv, args)?;
    Ok(now)
}

/// One step of the mpv Muxo controls (D104).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MpvStep {
    FrameBack,
    FrameForward,
    /// Later by `ms` (negative: earlier), to the frame.
    By {
        ms: i32,
    },
}

/// Where the mpv listening at `ipc` is, in ms; `None` when no mpv listens or it shows no file.
pub fn position(ipc: &Path) -> Result<Option<u32>, AppError> {
    let at = platform::mpv_command(ipc, &[json!("get_property"), json!("time-pos")]);
    Ok(match at {
        Ok(Some(Value::Number(seconds))) => seconds
            .as_f64()
            .map(|s| (s.max(0.0) * 1000.0).round() as u32),
        Ok(_) => None,
        // No file open yet: mpv answers "property unavailable".
        Err(AppError::ToolFailed(_)) => None,
        Err(e) => return Err(e),
    })
}

/// Steps the mpv at `ipc` and returns where it is then; `None` when no mpv listens. A frame step
/// takes a moment, so the position is read until it changed (at most half a second).
pub fn step(ipc: &Path, step: MpvStep) -> Result<Option<u32>, AppError> {
    let Some(before) = position(ipc)? else {
        return Ok(None);
    };
    let command = match step {
        MpvStep::FrameBack => vec![json!("frame-back-step")],
        MpvStep::FrameForward => vec![json!("frame-step")],
        MpvStep::By { ms } => vec![
            json!("seek"),
            json!(f64::from(ms) / 1000.0),
            json!("relative+exact"),
        ],
    };
    if platform::mpv_command(ipc, &command)?.is_none() {
        return Ok(None);
    }
    let deadline = Instant::now() + Duration::from_millis(500);
    loop {
        let now = position(ipc)?;
        if now != Some(before) || Instant::now() >= deadline {
            return Ok(now);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Makes the mpv at `ipc` read its subtitle file again (D104: the preview changed); `false`
/// when no mpv listens.
pub fn reload_subtitle(ipc: &Path) -> Result<bool, AppError> {
    Ok(platform::mpv_command(ipc, &[json!("sub-reload")])?.is_some())
}

/// Whether two paths name the same file: mpv reports its file normalized (`..` resolved, `\` on
/// Windows), so both are resolved first.
fn same_path(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Asks the mpv at `ipc` to quit and waits briefly until its channel is gone, so the new one can
/// take it. An mpv that does not go keeps its window; the new one still starts.
fn close(ipc: &Path) {
    let _ = platform::mpv_command(ipc, &[json!("quit")]);
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        if let Ok(None) = platform::mpv_command(ipc, &[json!("get_property"), json!("path")]) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    log::warn!("The previous mpv did not close; a second one starts.");
}
