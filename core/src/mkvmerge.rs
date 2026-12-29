//! Reads the tracks of a Matroska file with `mkvmerge -J`.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::platform::{self, Tool};

pub const TOOL: Tool = Tool {
    name: "mkvmerge",
    folder: "mkvtoolnix",
    env_var: "MUXO_MKVMERGE",
};

const TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TrackKind {
    Video,
    Audio,
    Subtitles,
    /// Anything else mkvmerge reports (e.g. DVD buttons).
    Other,
}

/// Matroska track flags. Absent flags take the Matroska defaults (default and enabled: yes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackFlags {
    pub default: bool,
    pub forced: bool,
    pub enabled: bool,
    pub hearing_impaired: bool,
    pub visual_impaired: bool,
    pub commentary: bool,
    pub original: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    /// Track ID as used by mkvmerge (0-based).
    pub id: u32,
    pub kind: TrackKind,
    pub codec: String,
    /// Legacy ISO 639-2 code (`ger`, `chi`, `und`); loses region and script.
    pub language: Option<String>,
    /// IETF BCP 47 tag (`de-CH`, `zh-Hant`, `yue`); prefer this one when it is present.
    pub language_ietf: Option<String>,
    pub name: Option<String>,
    pub channels: Option<u32>,
    pub flags: TrackFlags,
    /// Subtitle tracks: number of entries (cues), which tells forced subtitles (few) from full
    /// ones; `None` when unknown or not a subtitle track. Missing in results saved before MVP 2.
    #[serde(default)]
    pub cues: Option<u32>,
    /// `cues` comes from the index and may differ from the real count (shown as "~").
    #[serde(default)]
    pub cues_estimated: bool,
    /// The Matroska track number (`properties.number`), which mkvpropedit addresses tracks by
    /// (`track:@N`, D28). Missing in results saved before MVP 5; Quick-Edit reads the file anew.
    #[serde(default)]
    pub number: Option<u32>,
    /// For a subtitle file added to the video (D34): Muxo's copy of it; `None` for a track of the
    /// file itself.
    #[serde(default)]
    pub external: Option<ExternalSource>,
    /// Video tracks: the duration of one frame in nanoseconds (mkvmerge's `default_duration`),
    /// which gives the frame rate; `None` when the file does not say or for other kinds. Missing
    /// in results saved before D163.
    #[serde(default)]
    pub frame_duration_ns: Option<u32>,
    /// Audio tracks: ffprobe's `profile` ("Dolby Digital Plus + Dolby Atmos"), which tells what
    /// mkvmerge's codec name leaves out (D178); `None` when not asked or unknown. Missing in
    /// results saved before D178.
    #[serde(default)]
    pub audio_profile: Option<String>,
}

impl Track {
    /// A track of the file itself, not of a subtitle file added to it (D34): only these are stored
    /// as the file's tracks and addressed as `0:<id>` by mkvmerge (ta_06 B9).
    pub fn is_own(&self) -> bool {
        self.external.is_none()
    }

    /// The format shown and named by the rules (D178): mkvmerge's codec, with Atmos or DTS:X added
    /// when ffprobe's profile has it and the codec does not ("E-AC-3 Atmos"). `codec` itself stays
    /// mkvmerge's name, which remux and Quick-Edit compare with a fresh `mkvmerge -J`.
    pub fn format(&self) -> String {
        let Some(profile) = self.audio_profile.as_deref() else {
            return self.codec.clone();
        };
        let profile = profile.to_ascii_lowercase();
        let codec = self.codec.to_ascii_lowercase();
        if profile.contains("atmos") && !codec.contains("atmos") {
            format!("{} Atmos", self.codec)
        } else if profile.contains("dts:x") && !codec.contains("dts:x") {
            format!("{} / DTS:X", self.codec)
        } else {
            self.codec.clone()
        }
    }
}

/// Where an added subtitle track comes from (D34).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExternalSource {
    /// Muxo's copy, which the remux reads.
    pub path: String,
    /// The name of the user's file, as shown.
    pub file_name: String,
    /// The track's ID within the copy (0 for a text subtitle).
    pub source_id: u32,
    /// The character set of the text, for `--sub-charset` (D34); `None` leaves it to mkvmerge
    /// (a UTF-16 file with its byte order mark).
    #[serde(default)]
    pub charset: Option<String>,
    /// The copy is gone: the remux is refused until it is back or the track removed. Set when
    /// the file list is made, not stored.
    #[serde(default)]
    pub missing: bool,
}

/// Runs `mkvmerge -J` on `file` and returns its tracks.
pub fn identify(mkvmerge: &Path, file: &Path) -> Result<Vec<Track>, AppError> {
    identify_cancellable(mkvmerge, file, None)
}

/// Like [`identify`], and stops mkvmerge as soon as `cancel` is set.
pub fn identify_cancellable(
    mkvmerge: &Path,
    file: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<Track>, AppError> {
    identify_with_length(mkvmerge, file, cancel).map(|(tracks, _)| tracks)
}

/// Like [`identify_cancellable`], and how long the file runs by its header; `None` when mkvmerge
/// gives no length (MP4, a live recording).
pub fn identify_with_length(
    mkvmerge: &Path,
    file: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<(Vec<Track>, Option<Duration>), AppError> {
    let output = platform::run_cancellable(
        mkvmerge,
        [
            "--ui-language".as_ref(),
            platform::mkvtoolnix_english().as_ref(),
            "-J".as_ref(),
            file.as_os_str(),
        ],
        TIMEOUT,
        cancel,
    )?;
    let file_display = file.display();

    // mkvmerge -J also prints JSON for files it rejects (exit code 2), so the JSON comes first.
    // Errors before the identification (e.g. an unknown option) go to stdout as plain text.
    let identification: Identification = serde_json::from_slice(&output.stdout).map_err(|e| {
        AppError::ToolFailed(format!(
            "mkvmerge wrote no readable result for {file_display} (exit code {:?}): {e}. {}",
            output.exit_code,
            output.messages()
        ))
    })?;

    let recognized = identification
        .container
        .as_ref()
        .is_some_and(|c| c.recognized && c.supported);
    if !recognized {
        let reason = if identification.errors.is_empty() {
            "mkvmerge does not recognize the format".to_owned()
        } else {
            identification.errors.join(" ")
        };
        return Err(AppError::UnsupportedFile(format!(
            "{file_display} cannot be read: {reason}"
        )));
    }

    let length = identification
        .container
        .and_then(|c| c.properties.duration)
        .filter(|ns| *ns > 0)
        .map(Duration::from_nanos);
    let tracks = identification.tracks.into_iter().map(Track::from).collect();
    Ok((tracks, length))
}

// --- Subset of the mkvmerge JSON output (schema: mkvmerge-identification-output-schema) ---

#[derive(Deserialize)]
struct Identification {
    container: Option<Container>,
    #[serde(default)]
    tracks: Vec<RawTrack>,
    #[serde(default)]
    errors: Vec<String>,
}

#[derive(Deserialize)]
struct Container {
    recognized: bool,
    supported: bool,
    #[serde(default)]
    properties: ContainerProperties,
}

#[derive(Default, Deserialize)]
struct ContainerProperties {
    /// Nanoseconds.
    duration: Option<u64>,
}

#[derive(Deserialize)]
struct RawTrack {
    id: u32,
    #[serde(rename = "type")]
    kind: String,
    codec: String,
    #[serde(default)]
    properties: RawProperties,
}

#[derive(Default, Deserialize)]
struct RawProperties {
    language: Option<String>,
    language_ietf: Option<String>,
    track_name: Option<String>,
    audio_channels: Option<u32>,
    default_track: Option<bool>,
    forced_track: Option<bool>,
    enabled_track: Option<bool>,
    flag_hearing_impaired: Option<bool>,
    flag_visual_impaired: Option<bool>,
    flag_commentary: Option<bool>,
    flag_original: Option<bool>,
    /// From the statistics tags mkvmerge writes, as text (e.g. `"125"`); exact.
    tag_number_of_frames: Option<String>,
    /// Entries in the cues index; only an estimate, 0 when the file has no index for the track.
    num_index_entries: Option<u64>,
    /// The Matroska track number.
    number: Option<u32>,
    /// Nanoseconds per frame (per sample for some audio codecs); only read for video tracks.
    default_duration: Option<u64>,
}

/// Number of entries of a subtitle track and whether it is only estimated: the statistics tag
/// first, then the index; `None` when neither tells.
fn subtitle_cues(p: &RawProperties) -> (Option<u32>, bool) {
    if let Some(count) = p
        .tag_number_of_frames
        .as_deref()
        .and_then(|t| t.trim().parse().ok())
    {
        return (Some(count), false);
    }
    match p.num_index_entries.and_then(|n| u32::try_from(n).ok()) {
        Some(count) if count > 0 => (Some(count), true),
        _ => (None, false),
    }
}

/// The duration of one video frame in nanoseconds; `None` when mkvmerge gives none, 0 or more than
/// fits (over 4 s per frame is no video rate worth showing).
fn frame_duration(p: &RawProperties) -> Option<u32> {
    p.default_duration
        .filter(|&ns| ns > 0)
        .and_then(|ns| u32::try_from(ns).ok())
}

impl From<RawTrack> for Track {
    fn from(raw: RawTrack) -> Self {
        let p = raw.properties;
        let kind = match raw.kind.as_str() {
            "video" => TrackKind::Video,
            "audio" => TrackKind::Audio,
            "subtitles" => TrackKind::Subtitles,
            _ => TrackKind::Other,
        };
        let (cues, cues_estimated) = if kind == TrackKind::Subtitles {
            subtitle_cues(&p)
        } else {
            (None, false)
        };
        let frame_duration_ns = if kind == TrackKind::Video {
            frame_duration(&p)
        } else {
            None
        };
        Track {
            cues,
            cues_estimated,
            number: p.number,
            external: None,
            frame_duration_ns,
            audio_profile: None,
            id: raw.id,
            kind,
            codec: raw.codec,
            language: p.language,
            language_ietf: p.language_ietf,
            name: p.track_name.filter(|name| !name.is_empty()),
            channels: p.audio_channels,
            flags: TrackFlags {
                default: p.default_track.unwrap_or(true),
                forced: p.forced_track.unwrap_or(false),
                enabled: p.enabled_track.unwrap_or(true),
                hearing_impaired: p.flag_hearing_impaired.unwrap_or(false),
                visual_impaired: p.flag_visual_impaired.unwrap_or(false),
                commentary: p.flag_commentary.unwrap_or(false),
                original: p.flag_original.unwrap_or(false),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn props(tag: Option<&str>, index: Option<u64>) -> RawProperties {
        RawProperties {
            tag_number_of_frames: tag.map(str::to_owned),
            num_index_entries: index,
            ..RawProperties::default()
        }
    }

    #[test]
    fn subtitle_cues_prefer_the_statistics_tag_then_the_index() {
        // As mkvmerge -J writes them: the tag as text, the index as a number.
        assert_eq!(
            subtitle_cues(&props(Some("125"), Some(3))),
            (Some(125), false)
        );
        assert_eq!(subtitle_cues(&props(None, Some(3))), (Some(3), true));
        // An index of 0 means the file has none for this track, not "no cues".
        assert_eq!(subtitle_cues(&props(None, Some(0))), (None, false));
        assert_eq!(subtitle_cues(&props(Some("x"), None)), (None, false));
        assert_eq!(subtitle_cues(&props(None, None)), (None, false));
    }

    #[test]
    fn saved_tracks_without_cues_still_load() {
        // A track as stored by MVP 1a, before cues existed.
        let json = r#"{"id":4,"kind":"subtitles","codec":"SubRip/SRT","language":"eng",
            "languageIetf":"en","name":null,"channels":null,"flags":{"default":false,
            "forced":true,"enabled":true,"hearingImpaired":false,"visualImpaired":false,
            "commentary":false,"original":false}}"#;
        let track: Track = serde_json::from_str(json).unwrap();
        assert_eq!((track.cues, track.cues_estimated), (None, false));
        assert_eq!(track.frame_duration_ns, None);
        assert_eq!(track.audio_profile, None);
    }

    #[test]
    fn the_format_adds_what_ffprobe_s_profile_tells() {
        let with = |codec: &str, profile: Option<&str>| {
            let mut track = raw("audio", None);
            track.codec = codec.to_owned();
            track.audio_profile = profile.map(str::to_owned);
            track.format()
        };
        // mkvmerge -J reads both as "E-AC-3" (D178).
        assert_eq!(
            with("E-AC-3", Some("Dolby Digital Plus + Dolby Atmos")),
            "E-AC-3 Atmos"
        );
        assert_eq!(with("E-AC-3", Some("Dolby Digital Plus")), "E-AC-3");
        assert_eq!(with("E-AC-3", None), "E-AC-3");
        // mkvmerge names TrueHD Atmos itself: no second "Atmos".
        assert_eq!(
            with("TrueHD Atmos", Some("Dolby TrueHD + Dolby Atmos")),
            "TrueHD Atmos"
        );
        // As the default audio list names it ("DTS-HD Master Audio / DTS:X").
        assert_eq!(
            with("DTS-HD Master Audio", Some("DTS-HD MA + DTS:X")),
            "DTS-HD Master Audio / DTS:X"
        );
        assert_eq!(
            with("DTS-HD Master Audio", Some("DTS-HD MA")),
            "DTS-HD Master Audio"
        );
    }

    /// A track as `mkvmerge -J` writes it, with `default_duration` when given.
    fn raw(kind: &str, default_duration: Option<u64>) -> Track {
        let mut json = serde_json::json!({ "id": 0, "type": kind, "codec": "x", "properties": {} });
        if let Some(ns) = default_duration {
            json["properties"]["default_duration"] = ns.into();
        }
        Track::from(serde_json::from_value::<RawTrack>(json).unwrap())
    }

    #[test]
    fn video_tracks_keep_the_frame_duration() {
        // 24000/1001 frames per second, as mkvmerge writes it.
        assert_eq!(
            raw("video", Some(41_708_333)).frame_duration_ns,
            Some(41_708_333)
        );
        assert_eq!(raw("video", None).frame_duration_ns, None);
        assert_eq!(raw("video", Some(0)).frame_duration_ns, None);
        // More than fits (over 4 s per frame) is no rate worth showing.
        assert_eq!(raw("video", Some(5_000_000_000)).frame_duration_ns, None);
        // Audio tracks have a duration per sample block, which is no frame rate.
        assert_eq!(raw("audio", Some(32_000_000)).frame_duration_ns, None);
    }
}
