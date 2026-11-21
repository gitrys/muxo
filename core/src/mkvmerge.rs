//! Reads the tracks of a Matroska file with `mkvmerge -J`.

use std::path::Path;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TrackKind {
    Video,
    Audio,
    Subtitles,
    /// Anything else mkvmerge reports (e.g. DVD buttons).
    Other,
}

/// Matroska track flags. Absent flags take the Matroska defaults (default and enabled: yes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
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
}

/// Runs `mkvmerge -J` on `file` and returns its tracks.
pub fn identify(mkvmerge: &Path, file: &Path) -> Result<Vec<Track>, AppError> {
    let output = platform::run(
        mkvmerge,
        [
            "--ui-language".as_ref(),
            platform::mkvtoolnix_english().as_ref(),
            "-J".as_ref(),
            file.as_os_str(),
        ],
        TIMEOUT,
    )?;
    let file_display = file.display();

    // mkvmerge -J also prints JSON for files it rejects (exit code 2), so the JSON comes first.
    // Errors before the identification (e.g. an unknown option) go to stdout as plain text.
    let identification: Identification = serde_json::from_slice(&output.stdout).map_err(|e| {
        AppError::ToolFailed(format!(
            "mkvmerge wrote no readable result for {file_display} (exit code {:?}): {e}. {}",
            output.exit_code,
            tool_messages(&output)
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

    Ok(identification.tracks.into_iter().map(Track::from).collect())
}

/// Longest tool text taken into an error message; a broken-off JSON can be hundreds of KB.
const MAX_MESSAGE_CHARS: usize = 500;

/// What the tool printed on stdout and stderr, trimmed and shortened for an error message.
fn tool_messages(output: &platform::ProcessOutput) -> String {
    let text = [&output.stdout, &output.stderr]
        .iter()
        .map(|bytes| String::from_utf8_lossy(bytes).trim().to_owned())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if text.chars().count() <= MAX_MESSAGE_CHARS {
        return text;
    }
    let shortened: String = text.chars().take(MAX_MESSAGE_CHARS).collect();
    format!("{shortened} …")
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
        Track {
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

    fn output(stdout: &str, stderr: &str) -> platform::ProcessOutput {
        platform::ProcessOutput {
            exit_code: Some(2),
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        }
    }

    #[test]
    fn tool_messages_joins_stdout_and_stderr_and_skips_empty_parts() {
        assert_eq!(
            tool_messages(&output("Error: unknown option.\n", "")),
            "Error: unknown option."
        );
        assert_eq!(tool_messages(&output(" a ", " b ")), "a b");
        assert_eq!(tool_messages(&output("", "")), "");
    }

    #[test]
    fn tool_messages_shortens_long_output_on_a_character_boundary() {
        let long = "ü".repeat(MAX_MESSAGE_CHARS + 10);
        let text = tool_messages(&output(&long, ""));
        assert_eq!(text, format!("{} …", "ü".repeat(MAX_MESSAGE_CHARS)));
    }
}
