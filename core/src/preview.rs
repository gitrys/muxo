//! Plays a file with a chosen subtitle track in mpv (D64, inventory 8.1 and 8.3), in mpv's own
//! window (D6), as the old app did. Muxo starts mpv and leaves it; it does not control it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::AppError;
use crate::mkvmerge::{Track, TrackKind};
use crate::platform;

/// The playback speeds the setting allows; 1 is normal speed.
pub const MIN_SPEED: f64 = 0.25;
pub const MAX_SPEED: f64 = 4.0;
/// mpv's window, as in the old app.
const GEOMETRY: &str = "960x540";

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

/// mpv's arguments: its own window at once and kept open at the end, the subtitle, the speed
/// unless normal, and the file after `--`, so no file name is read as an option.
pub fn mpv_args(video: &Path, subtitle: &SubtitleChoice, speed: f64) -> Vec<OsString> {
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
    args.push("--".into());
    args.push(video.as_os_str().to_owned());
    args
}

/// Starts mpv with `video` and its subtitle track `id` (D64).
pub fn play(
    mpv: &Path,
    video: &Path,
    tracks: &[Track],
    id: u32,
    speed: f64,
) -> Result<(), AppError> {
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
    platform::spawn_detached(mpv, mpv_args(video, &subtitle, checked_speed(speed)?))
}
