//! The settings of the syncs (Settings › Subtitle files › Sync).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use specta::Type;

use super::engines::{ENGINES, Engine, OptionValues, engine, resolved_values};

/// The sync settings (Settings › Subtitle files › Sync): the engine chosen by default, the check,
/// the options of every engine by its id (so a new engine needs no migration), and whether silero
/// is switched on (D70).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct SyncSettings {
    pub engine: String,
    /// Keep the subtitle as it was when the cues moved unevenly (as in the old app).
    pub reject_implausible: bool,
    pub options: BTreeMap<String, OptionValues>,
    /// silero for ffsubsync; switching it on sets it up (`set_silero`).
    pub silero: bool,
    /// The lines Visual sync starts its scenes on (D105 addendum). Missing in settings saved
    /// before: the 5th and the 5th from the end.
    pub visual_lines: VisualLines,
    /// How long "Play … and back" of Visual sync plays for scene A, in ms (D106 addendum): from
    /// [`VISUAL_PLAY_MIN_MS`] to [`VISUAL_PLAY_MAX_MS`] in steps of [`VISUAL_PLAY_STEP_MS`]. Takes
    /// the one length saved before there was one per scene; missing: 2 s.
    #[serde(alias = "visualPlayMs")]
    pub visual_play_a_ms: u32,
    /// The same for scene B; missing: 2 s.
    pub visual_play_b_ms: u32,
    /// How long the audio a sync cut out is kept (D122). Missing in settings saved before: until
    /// the file is done, up to 5 GB.
    pub keep_audio: AudioKeeping,
}

/// How long the audio a sync cut out is kept (D122).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum KeepAudio {
    /// Until the file is remuxed or edited in place, or leaves the list; also across starts.
    #[default]
    UntilDone,
    /// The last three used, until Muxo starts again (D101).
    UntilClosed,
}

/// How long cut-out audio is kept, and while that is until the file is done, how much of it at
/// most (D122).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct AudioKeeping {
    pub until: KeepAudio,
    /// From [`AUDIO_LIMIT_MIN_GB`] to [`AUDIO_LIMIT_MAX_GB`].
    pub limit_gb: u32,
}

pub const AUDIO_LIMIT_MIN_GB: u32 = 1;
pub const AUDIO_LIMIT_MAX_GB: u32 = 500;

impl Default for AudioKeeping {
    fn default() -> Self {
        AudioKeeping {
            until: KeepAudio::UntilDone,
            // About 20 films of two hours (115 MB per hour, D101).
            limit_gb: 5,
        }
    }
}

pub const VISUAL_PLAY_MIN_MS: u32 = 500;
pub const VISUAL_PLAY_MAX_MS: u32 = 10_000;
pub const VISUAL_PLAY_STEP_MS: u32 = 500;
const VISUAL_PLAY_DEFAULT_MS: u32 = 2000;

impl Default for SyncSettings {
    fn default() -> Self {
        SyncSettings {
            engine: ENGINES[0].id.to_owned(),
            // Off by default (D119): with the full mix it only threw away good results.
            reject_implausible: false,
            options: BTreeMap::new(),
            silero: false,
            visual_lines: VisualLines::default(),
            visual_play_a_ms: VISUAL_PLAY_DEFAULT_MS,
            visual_play_b_ms: VISUAL_PLAY_DEFAULT_MS,
            keep_audio: AudioKeeping::default(),
        }
    }
}

/// Largest line number Visual sync starts a scene on; more is a typing slip.
pub const VISUAL_LINE_MAX: u32 = 99;

/// The lines Visual sync starts its two scenes on (D105 addendum): scene A on the `from_start`-th
/// line, scene B on the `from_end`-th from the end. Not the first and last: those are often notes
/// like "Subtitles by …" that nobody speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct VisualLines {
    pub from_start: u32,
    pub from_end: u32,
}

impl Default for VisualLines {
    fn default() -> Self {
        VisualLines {
            from_start: 5,
            from_end: 5,
        }
    }
}

impl SyncSettings {
    /// The settings with an unknown engine replaced by the default and every value checked.
    pub fn checked(mut self) -> SyncSettings {
        if engine(&self.engine).is_err() {
            self.engine = ENGINES[0].id.to_owned();
        }
        let line = |n: u32| n.clamp(1, VISUAL_LINE_MAX);
        self.visual_lines = VisualLines {
            from_start: line(self.visual_lines.from_start),
            from_end: line(self.visual_lines.from_end),
        };
        let play = |ms: u32| {
            let steps = (ms + VISUAL_PLAY_STEP_MS / 2) / VISUAL_PLAY_STEP_MS;
            (steps * VISUAL_PLAY_STEP_MS).clamp(VISUAL_PLAY_MIN_MS, VISUAL_PLAY_MAX_MS)
        };
        self.visual_play_a_ms = play(self.visual_play_a_ms);
        self.visual_play_b_ms = play(self.visual_play_b_ms);
        self.keep_audio.limit_gb = self
            .keep_audio
            .limit_gb
            .clamp(AUDIO_LIMIT_MIN_GB, AUDIO_LIMIT_MAX_GB);
        self.options = ENGINES
            .iter()
            .map(|engine| {
                (
                    engine.id.to_owned(),
                    resolved_values(engine, self.options.get(engine.id)),
                )
            })
            .collect();
        self
    }

    pub fn values(&self, engine: &Engine) -> OptionValues {
        resolved_values(engine, self.options.get(engine.id))
    }
}

#[cfg(test)]
mod tests {
    use crate::sync::OptionValue;

    use super::*;

    #[test]
    fn defaults_follow_the_sync_bench() {
        // D119: the check off, ffsubsync with a largest shift of 120 s and the fine search on.
        assert!(!SyncSettings::default().reject_implausible);
        let saved_before: SyncSettings = serde_json::from_str(r#"{"engine":"alass"}"#).unwrap();
        assert!(!saved_before.reject_implausible);
        let values = resolved_values(engine("ffsubsync").unwrap(), None);
        assert_eq!(values.get("maxOffset"), Some(&OptionValue::Number(120.0)));
        assert_eq!(values.get("fineFps"), Some(&OptionValue::Toggle(true)));
        assert_eq!(
            values.get("vad"),
            Some(&OptionValue::Choice("webrtc".to_owned()))
        );
        assert_eq!(values.get("splitPenalty"), Some(&OptionValue::Number(0.0)));
    }

    #[test]
    fn stored_values_are_checked_against_the_options() {
        let alass = engine("alass").unwrap();
        let mut stored = OptionValues::new();
        stored.insert("splitPenalty".to_owned(), OptionValue::Number(5000.0));
        stored.insert("noSplit".to_owned(), OptionValue::Toggle(true));
        stored.insert("guessFps".to_owned(), OptionValue::Number(1.0));
        stored.insert("gone".to_owned(), OptionValue::Toggle(true));
        let values = resolved_values(alass, Some(&stored));
        assert_eq!(values.get("splitPenalty"), Some(&OptionValue::Number(7.0)));
        assert_eq!(values.get("noSplit"), Some(&OptionValue::Toggle(true)));
        assert_eq!(values.get("guessFps"), Some(&OptionValue::Toggle(true)));
        assert!(!values.contains_key("gone"));
        let settings = SyncSettings {
            engine: "nothing".to_owned(),
            ..SyncSettings::default()
        }
        .checked();
        // An unknown engine falls back to the default, LAPSE since D121.
        assert_eq!(settings.engine, "lapse");
        assert_eq!(settings.values(alass), resolved_values(alass, None));
    }

    #[test]
    fn visual_sync_starts_on_the_fifth_lines_unless_set_and_within_its_range() {
        // Saved before the setting (D105 addendum): the 5th and the 5th from the end.
        let before: SyncSettings =
            serde_json::from_str(r#"{"engine":"alass","rejectImplausible":true}"#).unwrap();
        assert_eq!(
            before.visual_lines,
            VisualLines {
                from_start: 5,
                from_end: 5
            }
        );
        let checked = SyncSettings {
            visual_lines: VisualLines {
                from_start: 0,
                from_end: 500,
            },
            ..SyncSettings::default()
        }
        .checked();
        assert_eq!(
            checked.visual_lines,
            VisualLines {
                from_start: 1,
                from_end: VISUAL_LINE_MAX
            }
        );
    }

    #[test]
    fn play_and_back_plays_two_seconds_per_scene_unless_set_in_half_seconds_within_its_range() {
        // Saved before the setting (D106): 2 s for both scenes.
        let before: SyncSettings = serde_json::from_str(r#"{"engine":"alass"}"#).unwrap();
        assert_eq!(
            (before.visual_play_a_ms, before.visual_play_b_ms),
            (2000, 2000)
        );
        // Saved with one length for both (D106): scene A keeps it, B starts at 2 s (addendum).
        let one: SyncSettings =
            serde_json::from_str(r#"{"engine":"alass","visualPlayMs":3500}"#).unwrap();
        assert_eq!((one.visual_play_a_ms, one.visual_play_b_ms), (3500, 2000));
        let with = |a: u32, b: u32| {
            let checked = SyncSettings {
                visual_play_a_ms: a,
                visual_play_b_ms: b,
                ..SyncSettings::default()
            }
            .checked();
            (checked.visual_play_a_ms, checked.visual_play_b_ms)
        };
        assert_eq!(with(2600, 2750), (2500, 3000));
        assert_eq!(with(0, 60_000), (VISUAL_PLAY_MIN_MS, VISUAL_PLAY_MAX_MS));
    }

    #[test]
    fn lapse_is_the_default_and_a_saved_engine_stays() {
        assert_eq!(ENGINES[0].id, "lapse");
        assert_eq!(SyncSettings::default().engine, "lapse");
        let saved: SyncSettings = serde_json::from_str(r#"{"engine":"alass"}"#).unwrap();
        assert_eq!(saved.checked().engine, "alass");
    }

    #[test]
    fn keeping_audio_until_done_is_the_default_within_its_limit() {
        // Settings saved before D122: until done, 5 GB.
        let before: SyncSettings = serde_json::from_str(r#"{"engine":"alass"}"#).unwrap();
        assert_eq!(before.keep_audio, AudioKeeping::default());
        assert_eq!(
            AudioKeeping::default(),
            AudioKeeping {
                until: KeepAudio::UntilDone,
                limit_gb: 5
            }
        );
        let saved: SyncSettings = serde_json::from_str(
            r#"{"engine":"alass","keepAudio":{"until":"untilClosed","limitGb":0}}"#,
        )
        .unwrap();
        let checked = saved.checked();
        assert_eq!(checked.keep_audio.until, KeepAudio::UntilClosed);
        assert_eq!(checked.keep_audio.limit_gb, AUDIO_LIMIT_MIN_GB);
        let huge = SyncSettings {
            keep_audio: AudioKeeping {
                until: KeepAudio::UntilDone,
                limit_gb: 100_000,
            },
            ..SyncSettings::default()
        }
        .checked();
        assert_eq!(huge.keep_audio.limit_gb, AUDIO_LIMIT_MAX_GB);
    }
}
