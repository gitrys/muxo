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

// --- Audio profiles (D178) ------------------------------------------------------------------------

/// Reading the stream headers is quick; only a slow network share takes longer.
const PROFILE_TIMEOUT: Duration = Duration::from_secs(60);

/// The profile of an audio stream, by stream index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamProfile {
    pub index: u32,
    pub profile: String,
}

#[derive(Deserialize)]
struct ProfileProbe {
    #[serde(default)]
    streams: Vec<RawProfile>,
}

#[derive(Deserialize)]
struct RawProfile {
    index: u32,
    codec_type: Option<String>,
    profile: Option<String>,
}

/// Asks ffprobe for the profiles of the audio streams of `file` ("Dolby Digital Plus + Dolby
/// Atmos"), which mkvmerge's codec name leaves out. Reads only the headers, not the whole file.
pub fn audio_profiles(
    ffprobe: &Path,
    file: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<StreamProfile>, AppError> {
    let output = platform::run_cancellable(
        ffprobe,
        [
            "-v".as_ref(),
            "error".as_ref(),
            "-select_streams".as_ref(),
            "a".as_ref(),
            "-show_entries".as_ref(),
            "stream=index,codec_type,profile".as_ref(),
            "-of".as_ref(),
            "json".as_ref(),
            file.as_os_str(),
        ],
        PROFILE_TIMEOUT,
        cancel,
    )?;
    if output.exit_code != Some(0) {
        return Err(AppError::ToolFailed(format!(
            "ffprobe could not read the audio formats of {} (exit code {:?}). {}",
            file.display(),
            output.exit_code,
            output.messages()
        )));
    }
    parse_profiles(&output.stdout)
}

fn parse_profiles(stdout: &[u8]) -> Result<Vec<StreamProfile>, AppError> {
    let probe: ProfileProbe = serde_json::from_slice(stdout)
        .map_err(|e| AppError::ToolFailed(format!("ffprobe wrote no readable result: {e}.")))?;
    Ok(probe
        .streams
        .into_iter()
        .filter(|s| s.codec_type.as_deref() == Some("audio"))
        .filter_map(|s| {
            let profile = s.profile?.trim().to_owned();
            (!profile.is_empty()).then_some(StreamProfile {
                index: s.index,
                profile,
            })
        })
        .collect())
}

/// Sets `audio_profile` of audio tracks from ffprobe's answer, matched by index as in
/// `fill_missing_cues`. A track without a profile in the answer gets none.
pub fn fill_audio_profiles(tracks: &mut [Track], profiles: &[StreamProfile]) {
    for track in tracks.iter_mut().filter(|t| t.kind == TrackKind::Audio) {
        track.audio_profile = profiles
            .iter()
            .find(|p| p.index == track.id)
            .map(|p| p.profile.clone());
    }
}

/// True if some audio track is E-AC-3 or DTS, whose Atmos or DTS:X only ffprobe's profile tells
/// (mkvmerge names TrueHD Atmos itself).
pub fn needs_profiles(tracks: &[Track]) -> bool {
    tracks.iter().any(|t| {
        let codec = t.codec.to_ascii_uppercase();
        t.kind == TrackKind::Audio && (codec.starts_with("E-AC-3") || codec.starts_with("DTS"))
    })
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
            audio_profile: None,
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

    fn audio(id: u32, codec: &str) -> Track {
        Track {
            codec: codec.to_owned(),
            ..track(id, TrackKind::Audio, None)
        }
    }

    #[test]
    fn parses_the_audio_profiles() {
        // ffprobe 8's answer for a WEB-DL with a plain E-AC-3 (1) and an E-AC-3 Atmos (2) track.
        let json = br#"{"streams":[
            {"index":1,"codec_type":"audio"},
            {"index":2,"profile":"Dolby Digital Plus + Dolby Atmos","codec_type":"audio"},
            {"index":3,"profile":"","codec_type":"audio"},
            {"index":4,"profile":"Main","codec_type":"video"}]}"#;
        assert_eq!(
            parse_profiles(json).unwrap(),
            vec![StreamProfile {
                index: 2,
                profile: "Dolby Digital Plus + Dolby Atmos".to_owned()
            }]
        );
        assert!(parse_profiles(b"not json").is_err());
    }

    #[test]
    fn fills_the_profiles_of_audio_tracks_by_index() {
        let mut tracks = vec![
            track(0, TrackKind::Video, None),
            audio(1, "E-AC-3"),
            audio(2, "E-AC-3"),
        ];
        tracks[1].audio_profile = Some("stale".to_owned());
        let profiles = [
            StreamProfile {
                index: 0,
                profile: "Main 10".to_owned(),
            },
            StreamProfile {
                index: 2,
                profile: "Dolby Digital Plus + Dolby Atmos".to_owned(),
            },
        ];
        fill_audio_profiles(&mut tracks, &profiles);
        assert_eq!(tracks[0].audio_profile, None);
        // A track the answer has no profile for gets none, not an older one.
        assert_eq!(tracks[1].audio_profile, None);
        assert_eq!(tracks[1].format(), "E-AC-3");
        assert_eq!(tracks[2].format(), "E-AC-3 Atmos");
    }

    #[test]
    fn asks_for_profiles_only_for_e_ac_3_and_dts() {
        assert!(needs_profiles(&[audio(1, "E-AC-3")]));
        assert!(needs_profiles(&[audio(1, "DTS-HD Master Audio")]));
        assert!(needs_profiles(&[audio(1, "DTS")]));
        for codec in ["AC-3", "AAC", "TrueHD Atmos", "FLAC", "Opus"] {
            assert!(!needs_profiles(&[audio(1, codec)]), "{codec}");
        }
        // Only audio tracks count.
        assert!(!needs_profiles(&[Track {
            codec: "DTS".to_owned(),
            ..track(1, TrackKind::Subtitles, None)
        }]));
    }
}
