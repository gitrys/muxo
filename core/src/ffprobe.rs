//! Counts the entries of subtitle tracks with ffprobe, for files whose subtitle tracks have neither
//! mkvmerge's statistics tags nor an index (D19). ffprobe reads the whole file for this, so it only
//! runs when needed.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use serde::Deserialize;

use crate::AppError;
use crate::mkvmerge::{Track, TrackKind};
use crate::platform;

/// Reading a large file takes a while; cancelling stops it earlier.
const TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// Packets per subtitle stream, by stream index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamCount {
    pub index: u32,
    pub packets: u32,
}

#[derive(Deserialize)]
struct Probe {
    #[serde(default)]
    streams: Vec<RawStream>,
}

#[derive(Deserialize)]
struct RawStream {
    index: u32,
    codec_type: Option<String>,
    /// ffprobe writes it as text, e.g. "17".
    nb_read_packets: Option<String>,
}

/// Runs `ffprobe -count_packets` on the subtitle streams of `file`.
pub fn count_subtitle_packets(
    ffprobe: &Path,
    file: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<StreamCount>, AppError> {
    let output = platform::run_cancellable(
        ffprobe,
        [
            "-v".as_ref(),
            "error".as_ref(),
            "-count_packets".as_ref(),
            "-select_streams".as_ref(),
            "s".as_ref(),
            "-show_entries".as_ref(),
            "stream=index,codec_type,nb_read_packets".as_ref(),
            "-of".as_ref(),
            "json".as_ref(),
            file.as_os_str(),
        ],
        TIMEOUT,
        cancel,
    )?;
    if output.exit_code != Some(0) {
        return Err(AppError::ToolFailed(format!(
            "ffprobe could not count the subtitles of {} (exit code {:?}). {}",
            file.display(),
            output.exit_code,
            output.messages()
        )));
    }
    parse(&output.stdout)
}

fn parse(stdout: &[u8]) -> Result<Vec<StreamCount>, AppError> {
    let probe: Probe = serde_json::from_slice(stdout)
        .map_err(|e| AppError::ToolFailed(format!("ffprobe wrote no readable result: {e}.")))?;
    Ok(probe
        .streams
        .into_iter()
        .filter(|s| s.codec_type.as_deref() == Some("subtitle"))
        .filter_map(|s| {
            Some(StreamCount {
                index: s.index,
                packets: s.nb_read_packets?.trim().parse().ok()?,
            })
        })
        .collect())
}

/// Fills `cues` of subtitle tracks that have none from ffprobe's counts. A track matches the
/// stream with the same index (mkvmerge and ffprobe both number tracks in file order); since only
/// subtitle streams are counted, a track whose index points to another kind stays unknown.
pub fn fill_missing_cues(tracks: &mut [Track], counts: &[StreamCount]) {
    for track in tracks
        .iter_mut()
        .filter(|t| t.kind == TrackKind::Subtitles && t.cues.is_none())
    {
        if let Some(count) = counts.iter().find(|c| c.index == track.id) {
            track.cues = Some(count.packets);
            track.cues_estimated = false;
        }
    }
}

/// True if some subtitle track has no count yet (then ffprobe is worth running).
pub fn needs_counting(tracks: &[Track]) -> bool {
    tracks
        .iter()
        .any(|t| t.kind == TrackKind::Subtitles && t.cues.is_none())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mkvmerge::TrackFlags;

    fn track(id: u32, kind: TrackKind, cues: Option<u32>) -> Track {
        Track {
            id,
            kind,
            codec: "x".to_owned(),
            language: None,
            language_ietf: None,
            name: None,
            channels: None,
            flags: TrackFlags {
                default: false,
                forced: false,
                enabled: true,
                hearing_impaired: false,
                visual_impaired: false,
                commentary: false,
                original: false,
            },
            cues,
            cues_estimated: cues.is_some(),
            frame_duration_ns: None,
            number: None,
            external: None,
        }
    }

    #[test]
    fn parses_the_ffprobe_answer() {
        // Shape of ffprobe 9.1's answer for test-en-movie.mkv (subtitle streams only).
        let json = br#"{"programs":[],"stream_groups":[],"streams":[
            {"index":4,"codec_type":"subtitle","nb_read_packets":"1"},
            {"index":5,"codec_type":"subtitle","nb_read_packets":"17"},
            {"index":6,"codec_type":"subtitle"}]}"#;
        assert_eq!(
            parse(json).unwrap(),
            vec![
                StreamCount {
                    index: 4,
                    packets: 1
                },
                StreamCount {
                    index: 5,
                    packets: 17
                }
            ]
        );
        assert!(parse(b"not json").is_err());
    }

    #[test]
    fn fills_only_missing_subtitle_counts_by_index() {
        let mut tracks = vec![
            track(0, TrackKind::Video, None),
            track(1, TrackKind::Subtitles, None),
            track(2, TrackKind::Subtitles, Some(5)),
            track(3, TrackKind::Subtitles, None),
        ];
        assert!(needs_counting(&tracks));
        let counts = [
            StreamCount {
                index: 1,
                packets: 40,
            },
            StreamCount {
                index: 2,
                packets: 99,
            },
            StreamCount {
                index: 0,
                packets: 7,
            },
        ];
        fill_missing_cues(&mut tracks, &counts);
        assert_eq!(
            (tracks[1].cues, tracks[1].cues_estimated),
            (Some(40), false)
        );
        // An existing count is kept, the video track is not touched, track 3 has no stream.
        assert_eq!((tracks[2].cues, tracks[2].cues_estimated), (Some(5), true));
        assert_eq!(tracks[0].cues, None);
        assert_eq!(tracks[3].cues, None);
        assert!(needs_counting(&tracks));
    }
}
