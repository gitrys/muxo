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
use crate::settings::MpvPlacement;
use crate::window_state::{Screen, WindowState};

/// The playback speeds the setting allows; 1 is normal speed.
pub const MIN_SPEED: f64 = 0.25;
pub const MAX_SPEED: f64 = 4.0;
/// mpv's window, as in the old app.
const GEOMETRY: &str = "960x540";
const WINDOW_WIDTH: u32 = 960;
const WINDOW_HEIGHT: u32 = 540;
/// Room between Muxo's window and mpv's.
const WINDOW_GAP: i32 = 8;

/// Where mpv opens for `placement` (D106): beside Muxo's window `muxo` (its last saved place),
/// on the asked side, else on the other; `None` lets the system choose: placement "System", no
/// saved place, a maximized Muxo, or no room on any of `screens`. Only places with both
/// coordinates from 0 count: mpv takes "+X+Y", a screen left of or above the main one is left to
/// the system.
pub fn mpv_position(
    placement: MpvPlacement,
    muxo: Option<&WindowState>,
    screens: &[Screen],
) -> Option<(i32, i32)> {
    let muxo = muxo.filter(|m| !m.maximized)?;
    let width = i32::try_from(WINDOW_WIDTH).ok()?;
    let right = (
        muxo.x.saturating_add(i32::try_from(muxo.width).ok()?) + WINDOW_GAP,
        muxo.y,
    );
    let left = (muxo.x - WINDOW_GAP - width, muxo.y);
    let sides = match placement {
        MpvPlacement::System => return None,
        MpvPlacement::RightOfMuxo => [right, left],
        MpvPlacement::LeftOfMuxo => [left, right],
    };
    sides.into_iter().find(|&(x, y)| {
        x >= 0
            && y >= 0
            && screens.iter().any(|s| {
                let (sx, sy) = (i64::from(s.x), i64::from(s.y));
                let (x, y) = (i64::from(x), i64::from(y));
                x >= sx
                    && y >= sy
                    && x + i64::from(WINDOW_WIDTH) <= sx + i64::from(s.width)
                    && y + i64::from(WINDOW_HEIGHT) <= sy + i64::from(s.height)
            })
    })
}

/// How a new mpv window opens: where (D106; `None`: where the system puts it) and whether it stays
/// above other windows (D107).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MpvWindow {
    pub at: Option<(i32, i32)>,
    pub on_top: bool,
    /// mpv in the editor (D109): the child window of Muxo's (its handle as a number) mpv draws
    /// into (`--wid`); `at` and `on_top` do not count then.
    pub embed: Option<isize>,
}

/// mpv's arguments with its window as `window` says: at its place, above other windows if asked.
/// Options go before the `--` that ends them.
pub fn placed(mut args: Vec<OsString>, window: MpvWindow) -> Vec<OsString> {
    let size = OsString::from(format!("--geometry={GEOMETRY}"));
    if let Some(wid) = window.embed {
        // Drawn into Muxo's child window (D109): its size is the window's, no place of its own.
        if let Some(arg) = args.iter_mut().find(|a| **a == size) {
            *arg = format!("--wid={wid}").into();
        }
        return args;
    }
    if let Some((x, y)) = window.at
        && let Some(arg) = args.iter_mut().find(|a| **a == size)
    {
        *arg = format!("--geometry={GEOMETRY}+{x}+{y}").into();
    }
    if window.on_top {
        let end = args.iter().position(|a| a == "--").unwrap_or(args.len());
        args.insert(end, "--ontop".into());
    }
    args
}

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
/// one is chosen (D100), its window as `window` says (D106, D107).
pub fn play(
    mpv: &Path,
    video: &Path,
    tracks: &[Track],
    id: u32,
    audio_id: Option<u32>,
    speed: f64,
    window: MpvWindow,
) -> Result<(), AppError> {
    let subtitle = checked_choice(video, tracks, id)?;
    let aid = audio_id.map(|a| audio_choice(tracks, a)).transpose()?;
    let args = mpv_args(video, &subtitle, aid, checked_speed(speed)?);
    platform::spawn_detached(mpv, placed(args, window))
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
    /// Drawn into this child window of Muxo's (D109); `None`: a window of its own.
    pub embed: Option<isize>,
    /// Started for Audio sync (D146): without a subtitle, with the track to add in a second mpv.
    /// The cue list and a sync by hand start it anew.
    pub audio_sync: bool,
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

/// mpv's arguments for A in Audio sync (D146): the reference with its audio track `aid` (mpv's
/// 1-based place among the audio tracks), no subtitle, at normal speed, standing still at
/// `start_ms`, jumping exactly ([`audio_play::SEEK_MARGIN_ARG`](crate::audio_play::SEEK_MARGIN_ARG)),
/// listening at `ipc`. Its window opens as [`placed`] says. Without mpv's own keys (D147): `.`
/// or `,` would step A a frame and leave B behind; the user's input.conf, the on-screen controller
/// and closing the window still work.
pub fn audio_sync_args(video: &Path, aid: usize, start_ms: u64, ipc: &Path) -> Vec<OsString> {
    let mut server = OsString::from("--input-ipc-server=");
    server.push(ipc.as_os_str());
    vec![
        "--force-window=immediate".into(),
        "--keep-open=yes".into(),
        format!("--geometry={GEOMETRY}").into(),
        "--sid=no".into(),
        format!("--aid={aid}").into(),
        "--pause".into(),
        "--hr-seek=yes".into(),
        crate::audio_play::SEEK_MARGIN_ARG.into(),
        format!("--start={}", seconds(start_ms)).into(),
        "--input-default-bindings=no".into(),
        server,
        "--".into(),
        video.as_os_str().to_owned(),
    ]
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
    /// How a new mpv window opens (D106, D107). A window that is kept keeps its place and its
    /// "on top", which the user may have switched in mpv (key T).
    pub window: MpvWindow,
}

/// Plays `video` with its subtitle track `id` from `start_ms` on (D75, the cue list): if the mpv
/// Muxo started (`shown`, listening at `ipc`) still shows this file and track, it jumps there and
/// plays, after switching to another subtitle file or audio track in the same window if asked
/// (D106: the window stays where the user put it); else that mpv is closed, so one window stays,
/// and a new one starts at the cue. Returns what mpv shows now.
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
        window,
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
        embed: window.embed,
        audio_sync: false,
    };
    let listening = platform::mpv_command(ipc, &[json!("get_property"), json!("path")]);
    let same_file =
        matches!(&listening, Ok(Some(Value::String(path))) if same_path(Path::new(path), video));
    // Into Muxo's window or a window of its own is chosen at the start (`--wid`): another choice
    // starts mpv anew (D109).
    let before = shown.filter(|s| {
        !s.audio_sync && s.video == now.video && s.track_id == now.track_id && s.embed == now.embed
    });
    if let (true, Some(before)) = (same_file, before) {
        if before.subtitle != now.subtitle {
            select_subtitle(ipc, &subtitle)?;
        }
        if before.audio_id != now.audio_id {
            let aid = aid.map_or(json!("auto"), |place| json!(place));
            platform::mpv_command(ipc, &[json!("set_property"), json!("aid"), aid])?;
        }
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
    platform::spawn_detached(mpv, placed(args, window))?;
    Ok(now)
}

/// Makes the mpv at `ipc` show `subtitle` without starting anew (D106): a track of the file by
/// its place, a file it has loaded already by its track (read again, as it may have changed since,
/// e.g. after "Apply"), any other file added.
fn select_subtitle(ipc: &Path, subtitle: &SubtitleChoice) -> Result<(), AppError> {
    let path = match subtitle {
        SubtitleChoice::Embedded { sid } => {
            platform::mpv_command(ipc, &[json!("set_property"), json!("sid"), json!(sid)])?;
            return Ok(());
        }
        SubtitleChoice::External { path, .. } => path,
    };
    let tracks = platform::mpv_command(ipc, &[json!("get_property"), json!("track-list")])?;
    let loaded = tracks.as_ref().and_then(Value::as_array).and_then(|list| {
        list.iter()
            .filter(|t| t.get("type").and_then(Value::as_str) == Some("sub"))
            .find(|t| {
                t.get("external-filename")
                    .and_then(Value::as_str)
                    .is_some_and(|file| same_path(Path::new(file), path))
            })
            .and_then(|t| t.get("id").cloned())
    });
    match loaded {
        Some(id) => {
            platform::mpv_command(ipc, &[json!("set_property"), json!("sid"), id])?;
            platform::mpv_command(ipc, &[json!("sub-reload")])?;
        }
        None => {
            let file = path.to_string_lossy();
            platform::mpv_command(ipc, &[json!("sub-add"), json!(file), json!("select")])?;
        }
    }
    Ok(())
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

/// Pauses the mpv at `ipc`, or closes it (`close`) (mpv in the editor, D109: its place hidden, or
/// switched off); quiet when no mpv listens.
pub fn pause_or_close(ipc: &Path, close: bool) -> Result<(), AppError> {
    let command = if close {
        vec![json!("quit")]
    } else {
        vec![json!("set_property"), json!("pause"), json!(true)]
    };
    platform::mpv_command(ipc, &command).map(|_| ())
}

/// Makes the mpv at `ipc` read its subtitle file again (D104: the preview changed); `false`
/// when no mpv listens.
pub fn reload_subtitle(ipc: &Path) -> Result<bool, AppError> {
    Ok(platform::mpv_command(ipc, &[json!("sub-reload")])?.is_some())
}

/// Keeps the mpv at `ipc` above other windows or not (D107), in its running window; `false` when
/// no mpv listens there.
pub fn set_on_top(ipc: &Path, on: bool) -> Result<bool, AppError> {
    Ok(platform::mpv_command(ipc, &[json!("set_property"), json!("ontop"), json!(on)])?.is_some())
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
pub fn close(ipc: &Path) {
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

/// Whether an mpv answers at `ipc`, so it can be used on.
pub fn answers(ipc: &Path) -> bool {
    matches!(
        platform::mpv_command(ipc, &[json!("get_property"), json!("path")]),
        Ok(Some(_))
    )
}

#[cfg(test)]
mod placement_tests {
    use super::*;

    fn muxo(x: i32, y: i32, width: u32) -> WindowState {
        WindowState {
            x,
            y,
            width,
            height: 800,
            maximized: false,
            on_top: false,
        }
    }

    const FULL_HD: Screen = Screen {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };

    #[test]
    fn mpv_opens_beside_muxo_on_the_asked_side_else_on_the_other() {
        let screens = [FULL_HD];
        // Muxo on the left half: room on the right.
        let left_half = muxo(0, 40, 900);
        assert_eq!(
            mpv_position(MpvPlacement::RightOfMuxo, Some(&left_half), &screens),
            Some((908, 40))
        );
        // Asked for the left, but no room there: the right.
        assert_eq!(
            mpv_position(MpvPlacement::LeftOfMuxo, Some(&left_half), &screens),
            Some((908, 40))
        );
        // Muxo on the right half: the left, also when asked for the right.
        let right_half = muxo(970, 40, 940);
        assert_eq!(
            mpv_position(MpvPlacement::LeftOfMuxo, Some(&right_half), &screens),
            Some((2, 40))
        );
        assert_eq!(
            mpv_position(MpvPlacement::RightOfMuxo, Some(&right_half), &screens),
            Some((2, 40))
        );
    }

    #[test]
    fn the_system_chooses_without_room_a_saved_place_or_when_asked() {
        let screens = [FULL_HD];
        let wide = muxo(100, 40, 1700);
        assert_eq!(
            mpv_position(MpvPlacement::RightOfMuxo, Some(&wide), &screens),
            None
        );
        let maximized = WindowState {
            maximized: true,
            ..muxo(0, 0, 900)
        };
        assert_eq!(
            mpv_position(MpvPlacement::RightOfMuxo, Some(&maximized), &screens),
            None
        );
        assert_eq!(
            mpv_position(MpvPlacement::RightOfMuxo, None, &screens),
            None
        );
        assert_eq!(
            mpv_position(MpvPlacement::System, Some(&muxo(0, 40, 900)), &screens),
            None
        );
    }

    #[test]
    fn a_second_screen_takes_mpv_and_one_left_of_the_main_screen_does_not() {
        // Muxo fills the main screen; a second one to the right has room.
        let second_right = [
            FULL_HD,
            Screen {
                x: 1920,
                y: 0,
                width: 1920,
                height: 1080,
            },
        ];
        let filling = muxo(0, 0, 1912);
        assert_eq!(
            mpv_position(MpvPlacement::RightOfMuxo, Some(&filling), &second_right),
            Some((1920, 0))
        );
        // A screen left of the main one has negative coordinates: left to the system.
        let second_left = [
            FULL_HD,
            Screen {
                x: -1920,
                y: 0,
                width: 1920,
                height: 1080,
            },
        ];
        assert_eq!(
            mpv_position(
                MpvPlacement::LeftOfMuxo,
                Some(&muxo(0, 0, 1912)),
                &second_left
            ),
            None
        );
    }

    #[test]
    fn the_place_goes_into_the_geometry() {
        let args = vec![
            OsString::from("--force-window=immediate"),
            OsString::from("--geometry=960x540"),
        ];
        let at = |at| MpvWindow {
            at,
            ..MpvWindow::default()
        };
        assert_eq!(
            placed(args.clone(), at(Some((908, 40))))[1],
            OsString::from("--geometry=960x540+908+40")
        );
        assert_eq!(placed(args.clone(), at(None)), args);
    }

    #[test]
    fn an_mpv_in_muxos_window_gets_its_handle_instead_of_a_place() {
        // D109: `--wid` instead of the geometry; no place of its own and not above other windows.
        let args = vec![
            OsString::from("--force-window=immediate"),
            OsString::from("--geometry=960x540"),
            OsString::from("--"),
            OsString::from("film.mkv"),
        ];
        let embedded = MpvWindow {
            at: Some((908, 40)),
            on_top: true,
            embed: Some(4242),
        };
        assert_eq!(
            placed(args, embedded),
            vec![
                OsString::from("--force-window=immediate"),
                OsString::from("--wid=4242"),
                OsString::from("--"),
                OsString::from("film.mkv"),
            ]
        );
    }

    #[test]
    fn on_top_goes_before_the_end_of_the_options() {
        let args = vec![
            OsString::from("--geometry=960x540"),
            OsString::from("--"),
            OsString::from("--weird name.mkv"),
        ];
        let on_top = MpvWindow {
            on_top: true,
            ..MpvWindow::default()
        };
        assert_eq!(
            placed(args.clone(), on_top),
            vec![
                OsString::from("--geometry=960x540"),
                OsString::from("--ontop"),
                OsString::from("--"),
                OsString::from("--weird name.mkv"),
            ]
        );
        assert_eq!(placed(args.clone(), MpvWindow::default()), args);
    }

    #[test]
    fn the_reference_for_audio_sync_stands_still_without_subtitle_and_can_be_placed() {
        let args = audio_sync_args(Path::new("film.mkv"), 2, 12_500, Path::new("pipe"));
        let text: Vec<String> = args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        for wanted in [
            "--sid=no",
            "--aid=2",
            "--pause",
            "--hr-seek=yes",
            crate::audio_play::SEEK_MARGIN_ARG,
            "--start=12.5",
            "--input-ipc-server=pipe",
            // D147: a key in the picture must not step A alone (`.` is a frame step in mpv).
            "--input-default-bindings=no",
        ] {
            assert!(
                text.iter().any(|a| a == wanted),
                "{wanted} missing: {text:?}"
            );
        }
        assert!(!text.iter().any(|a| a.starts_with("--speed")), "{text:?}");
        // Into Muxo's window like the editor's mpv (D109).
        let embedded = MpvWindow {
            embed: Some(7),
            ..MpvWindow::default()
        };
        let placed = placed(args, embedded);
        assert!(placed.contains(&OsString::from("--wid=7")), "{placed:?}");
        assert_eq!(placed.last(), Some(&OsString::from("film.mkv")));
    }
}
