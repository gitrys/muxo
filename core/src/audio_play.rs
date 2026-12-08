//! What the Audio sync tab asks to hear (D146, D155): the pair, the offset, what is heard and how
//! it lies on the ears, where to jump, whether it plays, and the marked stretch. Muxo's own sound
//! plays it ([`crate::sound`]); until D155 two mpv kept in step did.

use serde::{Deserialize, Serialize};
use specta::Type;

/// What is heard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Hear {
    Reference,
    TrackToAdd,
    #[default]
    Both,
}

/// A marked stretch of the reference, in ms: played once (then it stops at its end) or looped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Stretch {
    pub from_ms: u32,
    pub to_ms: u32,
    pub looped: bool,
}

/// What the Audio sync tab wants played: the reference and the track to add (tracks as mkvmerge
/// numbers them), the offset (positive: the track to add later, as `mkvmerge --sync`), what is
/// heard, how much of the reference goes to the left ear with both heard (0–100, D155), where to
/// jump (`None`: stay), whether it plays, and the marked stretch.
#[derive(Debug, Clone, PartialEq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AudioWish {
    pub reference_path: String,
    pub reference_track_id: u32,
    pub add_path: String,
    pub add_track_id: u32,
    pub offset_ms: i32,
    pub hear: Hear,
    pub ears: u8,
    pub at_ms: Option<u32>,
    pub playing: bool,
    pub stretch: Option<Stretch>,
    /// How much longer the track to add plays, stretched as when it is written (D174,
    /// [`crate::audio_merge::SpeedChange::ratio`]); `None` plays it as it is.
    #[serde(default)]
    pub ratio: Option<f64>,
}
