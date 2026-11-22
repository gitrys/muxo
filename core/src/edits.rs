//! Changes the user makes to the proposal of a file (D23): keep or remove a track, set or clear
//! its flags, its language and its name. They win over the rules; the proposal is made around
//! them. Stored per file with the tracks they were made on, so a new analysis with other tracks
//! drops them instead of applying them to the wrong tracks.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::language::LanguageTag;
use crate::mkvmerge::{Track, TrackKind};

/// One change to one track, as the frontend sends it; `None` returns the value to the proposal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "flag", content = "value", rename_all = "camelCase")]
pub enum TrackChange {
    Keep(Option<bool>),
    Default(Option<bool>),
    Forced(Option<bool>),
    HearingImpaired(Option<bool>),
    Commentary(Option<bool>),
    Original(Option<bool>),
    Enabled(Option<bool>),
    /// Checked with `LanguageTag::from_input` before it is applied.
    Language(Option<LanguageTag>),
    /// An empty name means "no title".
    Name(Option<String>),
}

impl TrackChange {
    /// True if the change sets a value (rather than returning to the proposal).
    pub fn is_set(&self) -> bool {
        match self {
            TrackChange::Keep(v)
            | TrackChange::Default(v)
            | TrackChange::Forced(v)
            | TrackChange::HearingImpaired(v)
            | TrackChange::Commentary(v)
            | TrackChange::Original(v)
            | TrackChange::Enabled(v) => v.is_some(),
            TrackChange::Language(v) => v.is_some(),
            TrackChange::Name(v) => v.is_some(),
        }
    }

    /// The same field, back to the proposal.
    pub fn cleared(&self) -> TrackChange {
        match self {
            TrackChange::Keep(_) => TrackChange::Keep(None),
            TrackChange::Default(_) => TrackChange::Default(None),
            TrackChange::Forced(_) => TrackChange::Forced(None),
            TrackChange::HearingImpaired(_) => TrackChange::HearingImpaired(None),
            TrackChange::Commentary(_) => TrackChange::Commentary(None),
            TrackChange::Original(_) => TrackChange::Original(None),
            TrackChange::Enabled(_) => TrackChange::Enabled(None),
            TrackChange::Language(_) => TrackChange::Language(None),
            TrackChange::Name(_) => TrackChange::Name(None),
        }
    }
}

/// Which way a track moves among the kept tracks of its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum MoveDirection {
    Up,
    Down,
}

/// What the user set for one track; `None` follows the proposal.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TrackEdits {
    pub keep: Option<bool>,
    pub default: Option<bool>,
    pub forced: Option<bool>,
    pub hearing_impaired: Option<bool>,
    pub commentary: Option<bool>,
    pub original: Option<bool>,
    pub enabled: Option<bool>,
    pub language: Option<LanguageTag>,
    pub name: Option<String>,
}

impl TrackEdits {
    fn apply(&mut self, change: TrackChange) {
        let (slot, value) = match change {
            TrackChange::Keep(v) => (&mut self.keep, v),
            TrackChange::Default(v) => (&mut self.default, v),
            TrackChange::Forced(v) => (&mut self.forced, v),
            TrackChange::HearingImpaired(v) => (&mut self.hearing_impaired, v),
            TrackChange::Commentary(v) => (&mut self.commentary, v),
            TrackChange::Original(v) => (&mut self.original, v),
            TrackChange::Enabled(v) => (&mut self.enabled, v),
            TrackChange::Language(v) => {
                self.language = v;
                return;
            }
            TrackChange::Name(v) => {
                self.name = v;
                return;
            }
        };
        *slot = value;
    }

    /// How many values the user set.
    pub fn count(&self) -> u32 {
        let flags = [
            self.keep,
            self.default,
            self.forced,
            self.hearing_impaired,
            self.commentary,
            self.original,
            self.enabled,
        ];
        let set = flags.iter().filter(|v| v.is_some()).count()
            + usize::from(self.language.is_some())
            + usize::from(self.name.is_some());
        set as u32
    }
}

/// What identifies a track across analyses: if any of it differs, edits no longer fit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TrackPrint {
    id: u32,
    kind: TrackKind,
    codec: String,
    language: Option<String>,
    language_ietf: Option<String>,
}

/// Only the tracks of the file itself: adding or removing a subtitle file (D34) keeps the changes.
fn fingerprint(tracks: &[Track]) -> Vec<TrackPrint> {
    tracks
        .iter()
        .filter(|t| t.external.is_none())
        .map(|t| TrackPrint {
            id: t.id,
            kind: t.kind,
            codec: t.codec.clone(),
            language: t.language.clone(),
            language_ietf: t.language_ietf.clone(),
        })
        .collect()
}

/// All changes to one file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FileEdits {
    tracks: BTreeMap<u32, TrackEdits>,
    /// Kept tracks the user put in order, by ID; each kind's IDs stand together. Tracks of a
    /// kind not listed here follow the rules' order behind the listed ones.
    order: Vec<u32>,
    /// The tracks the changes were made on.
    fingerprint: Vec<TrackPrint>,
}

impl FileEdits {
    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty() && self.order.is_empty()
    }

    /// The changes to track `id`, if any.
    pub fn track(&self, id: u32) -> Option<&TrackEdits> {
        self.tracks.get(&id)
    }

    /// The tracks the user put in order (see the field).
    pub fn order(&self) -> &[u32] {
        &self.order
    }

    /// How many values the user set in the file; an own order counts as one.
    pub fn count(&self) -> u32 {
        self.tracks.values().map(TrackEdits::count).sum::<u32>() + u32::from(!self.order.is_empty())
    }

    /// Applies `change` to track `id` of `tracks` (the file's tracks now). A player takes one
    /// default track per kind, so making a track default drops a default the user set on another
    /// track of the same kind.
    pub fn change(&mut self, tracks: &[Track], id: u32, change: TrackChange) {
        self.remember(tracks);
        if change == TrackChange::Default(Some(true)) {
            let kind = tracks.iter().find(|t| t.id == id).map(|t| t.kind);
            let others: Vec<u32> = tracks
                .iter()
                .filter(|t| t.id != id && Some(t.kind) == kind)
                .map(|t| t.id)
                .collect();
            for other in others {
                self.set(other, TrackChange::Default(None));
            }
        }
        self.set(id, change);
        self.forget_if_empty();
    }

    fn set(&mut self, id: u32, change: TrackChange) {
        let edits = self.tracks.entry(id).or_default();
        edits.apply(change);
        if edits.count() == 0 {
            self.tracks.remove(&id);
        }
    }

    /// Puts the tracks of `kind` in the order `ids` (empty: back to the rules' order for that
    /// kind); the order of other kinds stays.
    pub fn set_order(&mut self, tracks: &[Track], kind: TrackKind, ids: Vec<u32>) {
        self.remember(tracks);
        let kind_of = |id: &u32| tracks.iter().find(|t| t.id == *id).map(|t| t.kind);
        self.order.retain(|id| kind_of(id) != Some(kind));
        self.order.extend(ids);
        self.forget_if_empty();
    }

    /// Drops the changes to track `id`, its place in the user's order included; returns its
    /// values to the proposal.
    pub fn revert_track(&mut self, id: u32) {
        self.tracks.remove(&id);
        self.order.retain(|other| *other != id);
        self.forget_if_empty();
    }

    /// Notes the tracks the first change is made on.
    fn remember(&mut self, tracks: &[Track]) {
        if self.is_empty() {
            self.fingerprint = fingerprint(tracks);
        }
    }

    fn forget_if_empty(&mut self) {
        if self.is_empty() {
            self.fingerprint.clear();
        }
    }

    /// True if the changes were made on tracks like `tracks` (or there are none).
    pub fn fits(&self, tracks: &[Track]) -> bool {
        self.is_empty() || self.fingerprint == fingerprint(tracks)
    }

    /// The form stored in the database; `None` when there are no changes.
    pub fn to_json(&self) -> Option<String> {
        if self.is_empty() {
            return None;
        }
        serde_json::to_string(self).ok()
    }

    pub fn from_json(json: &str) -> Result<FileEdits, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mkvmerge::TrackFlags;

    fn track(id: u32, kind: TrackKind, language: &str) -> Track {
        Track {
            id,
            kind,
            codec: "AC-3".to_owned(),
            language: Some(language.to_owned()),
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
            cues: None,
            cues_estimated: false,
            number: None,
            external: None,
        }
    }

    fn tracks() -> Vec<Track> {
        vec![
            track(0, TrackKind::Video, "und"),
            track(1, TrackKind::Audio, "eng"),
        ]
    }

    #[test]
    fn changes_add_up_and_clear_again() {
        let mut edits = FileEdits::default();
        edits.change(&tracks(), 1, TrackChange::Keep(Some(false)));
        edits.change(&tracks(), 1, TrackChange::Default(Some(true)));
        assert_eq!(edits.count(), 2);
        assert_eq!(edits.track(1).and_then(|t| t.keep), Some(false));

        edits.change(&tracks(), 1, TrackChange::Keep(None));
        edits.change(&tracks(), 1, TrackChange::Default(None));
        assert!(edits.is_empty());
        assert_eq!(edits.to_json(), None);
    }

    #[test]
    fn a_default_moves_within_its_kind() {
        let mut tracks = tracks();
        tracks.push(track(2, TrackKind::Audio, "ger"));
        tracks.push(track(3, TrackKind::Subtitles, "ger"));
        let mut edits = FileEdits::default();
        edits.change(&tracks, 1, TrackChange::Default(Some(true)));
        edits.change(&tracks, 3, TrackChange::Default(Some(true)));
        edits.change(&tracks, 2, TrackChange::Default(Some(true)));
        // Audio 2 took it from audio 1; the subtitle keeps its own.
        assert!(edits.track(1).is_none());
        assert_eq!(edits.track(2).and_then(|t| t.default), Some(true));
        assert_eq!(edits.track(3).and_then(|t| t.default), Some(true));
        // Switching a default off leaves the others alone.
        edits.change(&tracks, 2, TrackChange::Default(Some(false)));
        assert_eq!(edits.track(3).and_then(|t| t.default), Some(true));
    }

    #[test]
    fn reverting_a_track_drops_only_its_changes() {
        let mut edits = FileEdits::default();
        edits.change(&tracks(), 0, TrackChange::Original(Some(true)));
        edits.change(&tracks(), 1, TrackChange::Forced(Some(false)));
        edits.revert_track(1);
        assert_eq!(edits.count(), 1);
        assert!(edits.track(1).is_none());
    }

    #[test]
    fn they_fit_the_same_tracks_only() {
        let mut edits = FileEdits::default();
        assert!(edits.fits(&[]), "no changes fit anything");
        edits.change(&tracks(), 1, TrackChange::Keep(Some(true)));
        assert!(edits.fits(&tracks()));

        let mut other_language = tracks();
        other_language[1].language = Some("ger".to_owned());
        assert!(!edits.fits(&other_language));
        let mut one_more = tracks();
        one_more.push(track(2, TrackKind::Subtitles, "eng"));
        assert!(!edits.fits(&one_more));
        // Flags and names may differ: a new analysis of the same file still fits.
        let mut renamed = tracks();
        renamed[1].name = Some("English".to_owned());
        renamed[1].flags.default = true;
        assert!(edits.fits(&renamed));
    }

    #[test]
    fn the_stored_form_reads_back() {
        let mut edits = FileEdits::default();
        edits.change(&tracks(), 1, TrackChange::HearingImpaired(Some(true)));
        let json = edits.to_json().unwrap();
        assert_eq!(FileEdits::from_json(&json).unwrap(), edits);
        assert!(FileEdits::from_json("{\"tracks\": 3}").is_err());
    }

    #[test]
    fn the_frontend_form_of_a_change() {
        let change: TrackChange =
            serde_json::from_str(r#"{"flag":"hearingImpaired","value":null}"#).unwrap();
        assert_eq!(change, TrackChange::HearingImpaired(None));
    }

    #[test]
    fn language_and_name_count_and_clear_like_flags() {
        let mut edits = FileEdits::default();
        let de = LanguageTag::parse("de").unwrap();
        edits.change(&tracks(), 1, TrackChange::Language(Some(de.clone())));
        edits.change(&tracks(), 1, TrackChange::Name(Some(String::new())));
        assert_eq!(edits.count(), 2);
        assert_eq!(edits.track(1).and_then(|t| t.language.clone()), Some(de));
        assert_eq!(
            edits.track(1).and_then(|t| t.name.clone()),
            Some(String::new())
        );
        edits.change(&tracks(), 1, TrackChange::Language(None));
        edits.change(&tracks(), 1, TrackChange::Name(None));
        assert!(edits.is_empty());
    }

    #[test]
    fn changes_stored_before_language_and_name_still_read() {
        // As 3c-2a stored them: no language or name fields.
        let json = r#"{"tracks":{"1":{"keep":false}},"fingerprint":[]}"#;
        let edits = FileEdits::from_json(json).unwrap();
        let track = edits.track(1).unwrap();
        assert_eq!(track.keep, Some(false));
        assert_eq!(track.language, None);
        assert_eq!(track.name, None);
    }

    #[test]
    fn the_frontend_form_of_a_text_change() {
        let change: TrackChange =
            serde_json::from_str(r#"{"flag":"language","value":"pt-BR"}"#).unwrap();
        assert_eq!(change, TrackChange::Language(LanguageTag::parse("pt-BR")));
        assert!(change.is_set());
        assert_eq!(change.cleared(), TrackChange::Language(None));
    }

    #[test]
    fn an_order_is_kept_per_kind_and_counts_as_one_change() {
        let mut tracks = tracks();
        tracks.push(track(2, TrackKind::Audio, "ger"));
        tracks.push(track(3, TrackKind::Subtitles, "ger"));
        tracks.push(track(4, TrackKind::Subtitles, "eng"));
        let mut edits = FileEdits::default();
        edits.set_order(&tracks, TrackKind::Audio, vec![2, 1]);
        edits.set_order(&tracks, TrackKind::Subtitles, vec![4, 3]);
        assert_eq!(edits.order(), [2, 1, 4, 3]);
        assert_eq!(edits.count(), 1);
        assert!(edits.fits(&tracks));

        // Replacing one kind leaves the other.
        edits.set_order(&tracks, TrackKind::Audio, vec![1, 2]);
        assert_eq!(edits.order(), [4, 3, 1, 2]);
        edits.set_order(&tracks, TrackKind::Audio, Vec::new());
        assert_eq!(edits.order(), [4, 3]);

        // Reverting a track takes it out of the order; the last one empties everything.
        edits.revert_track(4);
        assert_eq!(edits.order(), [3]);
        edits.revert_track(3);
        assert!(edits.is_empty());
        assert_eq!(edits.to_json(), None);
    }

    #[test]
    fn changes_stored_without_an_order_still_read() {
        let json = r#"{"tracks":{"1":{"keep":true}},"fingerprint":[]}"#;
        let edits = FileEdits::from_json(json).unwrap();
        assert!(edits.order().is_empty());
        assert_eq!(edits.count(), 1);
    }
}
