//! Where people speak, from subtitles (D144): the lines of subtitle tracks or SRT files on a
//! file's time, for the waveform dock of the Audio sync tab, where a dub's dialogue (which differs
//! from the original's) can be told from the shared sound to line up by. Every source is timed
//! to the file it belongs to: a subtitle track to its own file, an SRT file to the file it was
//! chosen for. Measuring does not use them: leaving speech out was tried and dropped (D144).

use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::extract::{self, ExtractTools};
use crate::mkvmerge::{Track, TrackKind};
use crate::sidecar;
use crate::subtitles::drift;
use crate::subtitles::srt::{self, Cue};
use crate::sync;
use crate::track_cues;

/// Where the speech of one file comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SpeechSource {
    /// A text subtitle track of the file, by mkvmerge's id.
    Track { id: u32 },
    /// An SRT file timed to the file.
    File { path: String },
}

/// Which file of the Audio sync tab a lane belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SpeechSide {
    Reference,
    Other,
}

/// The lines of one source, on the time of its own file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SpeechLane {
    pub side: SpeechSide,
    pub source: SpeechSource,
    /// Start and end of each line in ms, sorted, overlapping ones joined.
    pub lines: Vec<(i32, i32)>,
}

/// Whether `source` can give the speech of the file whose tracks are `tracks`; else why not.
pub fn check(tracks: &[Track], source: &SpeechSource) -> Result<(), AppError> {
    match source {
        SpeechSource::Track { id } => {
            let track = tracks
                .iter()
                .find(|t| t.id == *id)
                .ok_or_else(|| AppError::InvalidInput(format!("The file has no track {id}.")))?;
            if track.kind != TrackKind::Subtitles {
                return Err(AppError::InvalidInput(format!(
                    "Track {id} is no subtitle track."
                )));
            }
            if !extract::is_text_subtitle(&track.codec) {
                return Err(AppError::InvalidInput(format!(
                    "Track {id} ({}) is an image subtitle; speech is read from text subtitles only.",
                    track.codec
                )));
            }
            Ok(())
        }
        SpeechSource::File { path } => {
            let path = Path::new(path);
            if !path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("srt"))
            {
                return Err(AppError::InvalidInput(format!(
                    "{} is no SRT file; speech is read from SRT files only.",
                    path.display()
                )));
            }
            if !path.is_file() {
                return Err(AppError::InvalidInput(format!(
                    "{} does not exist.",
                    path.display()
                )));
            }
            Ok(())
        }
    }
}

/// A time of an SRT line in ms; `None` when it cannot be read (`timestamp_ms` gives 0 then).
fn time(ts: &str) -> Option<i64> {
    let ms = drift::timestamp_ms(ts);
    (ms != 0
        || ts
            .trim()
            .trim_start_matches(['0', ':', ',', '.'])
            .is_empty())
    .then_some(ms)
}

/// The lines (ms) of `cues` that have text, sorted, overlapping ones joined. Lines without
/// readable times or ending before they start are left out.
pub fn lines(cues: &[Cue]) -> Vec<(i32, i32)> {
    let ms = |t: i64| i32::try_from(t).unwrap_or(i32::MAX);
    let mut lines: Vec<(i32, i32)> = cues
        .iter()
        .filter(|cue| !srt::is_empty_text(&cue.text))
        .filter_map(|cue| Some((time(&cue.start)?, time(&cue.end)?)))
        .filter(|(start, end)| end > start)
        .map(|(start, end)| (ms(start), ms(end)))
        .collect();
    lines.sort_unstable();
    let mut joined: Vec<(i32, i32)> = Vec::with_capacity(lines.len());
    for (start, end) in lines {
        match joined.last_mut() {
            Some(last) if start < last.1 => last.1 = last.1.max(end),
            _ => joined.push((start, end)),
        }
    }
    joined
}

/// The SRT text of `source` for `video`: a track from the cache of cues (D97), or taken out
/// into it with ffmpeg, so "View cues…" has it at once too; a file as it is.
fn srt_text(
    video: &Path,
    tracks: &[Track],
    source: &SpeechSource,
    tools: &ExtractTools,
    cue_cache: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<String, AppError> {
    check(tracks, source)?;
    let path = match source {
        SpeechSource::File { path } => Path::new(path).to_path_buf(),
        SpeechSource::Track { id } => {
            let cached = track_cues::cache_path(cue_cache, video, *id)?;
            if !cached.is_file() {
                fs::create_dir_all(cue_cache).map_err(|e| {
                    AppError::Io(format!("{} could not be made: {e}.", cue_cache.display()))
                })?;
                extract::extract(tools, video, tracks, *id, &cached, None, cancel)?;
            }
            cached
        }
    };
    let bytes = fs::read(&path)
        .map_err(|e| AppError::Io(format!("{} cannot be read: {e}.", path.display())))?;
    Ok(sync::decode(&bytes, sidecar::charset_of(&bytes)))
}

/// The lines of each of `sources` for `video`, one lane each, on `side`.
pub fn lanes(
    video: &Path,
    side: SpeechSide,
    tracks: &[Track],
    sources: &[SpeechSource],
    tools: &ExtractTools,
    cue_cache: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<SpeechLane>, AppError> {
    sources
        .iter()
        .map(|source| {
            let text = srt_text(video, tracks, source, tools, cue_cache, cancel)?;
            Ok(SpeechLane {
                side,
                source: source.clone(),
                lines: lines(&srt::parse(&text)),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(start: &str, end: &str, text: &str) -> Cue {
        Cue {
            start: start.to_owned(),
            end: end.to_owned(),
            text: text.to_owned(),
        }
    }

    #[test]
    fn lines_are_sorted_and_overlapping_ones_joined() {
        let cues = [
            cue("00:01:00,000", "00:01:01,500", "Later"),
            cue("00:00:05,000", "00:00:07,000", "Hello"),
            // Right after the first: stays a line of its own.
            cue("00:00:07,000", "00:00:08,000", "again"),
            // Over both of these.
            cue("00:00:59,000", "00:01:00,500", "Over"),
        ];
        assert_eq!(
            lines(&cues),
            vec![(5_000, 7_000), (7_000, 8_000), (59_000, 61_500)]
        );
    }

    #[test]
    fn a_line_inside_another_is_part_of_it() {
        let cues = [
            cue("00:00:09,000", "00:00:15,000", "A"),
            cue("00:00:11,000", "00:00:11,500", "B"),
            cue("00:00:00,000", "00:00:01,000", "First"),
        ];
        assert_eq!(lines(&cues), vec![(0, 1_000), (9_000, 15_000)]);
    }

    #[test]
    fn lines_without_times_or_text_are_left_out() {
        let cues = [
            cue("garbage", "00:00:03,000", "No start"),
            cue("00:00:04,000", "nonsense", "No end"),
            cue("00:00:06,000", "00:00:05,000", "Backwards"),
            cue("00:00:08,000", "00:00:09,000", " <i></i> "),
            cue("00:00:20,000", "00:00:21,000", "Kept"),
        ];
        assert_eq!(lines(&cues), vec![(20_000, 21_000)]);
        assert!(lines(&[]).is_empty());
    }

    fn track(id: u32, kind: TrackKind, codec: &str) -> Track {
        Track {
            id,
            kind,
            codec: codec.to_owned(),
            language: None,
            language_ietf: None,
            name: None,
            channels: None,
            flags: crate::mkvmerge::TrackFlags {
                default: false,
                forced: false,
                enabled: true,
                hearing_impaired: false,
                visual_impaired: false,
                commentary: false,
                original: false,
            },
            cues: None,
            cues_estimated: false,
            frame_duration_ns: None,
            audio_profile: None,
            number: None,
            external: None,
        }
    }

    #[test]
    fn only_text_subtitles_and_srt_files_are_sources() {
        let tracks = [
            track(1, TrackKind::Audio, "AC-3"),
            track(2, TrackKind::Subtitles, "SubRip/SRT"),
            track(3, TrackKind::Subtitles, "HDMV PGS"),
        ];
        assert!(check(&tracks, &SpeechSource::Track { id: 2 }).is_ok());
        let refused = |source: SpeechSource| check(&tracks, &source).unwrap_err().to_string();
        assert!(refused(SpeechSource::Track { id: 1 }).contains("no subtitle track"));
        assert!(refused(SpeechSource::Track { id: 3 }).contains("image subtitle"));
        assert!(refused(SpeechSource::Track { id: 9 }).contains("no track 9"));
        assert!(
            refused(SpeechSource::File {
                path: "film.ass".to_owned()
            })
            .contains("no SRT file")
        );
        assert!(
            refused(SpeechSource::File {
                path: "missing-for-sure.srt".to_owned()
            })
            .contains("does not exist")
        );
    }
}
