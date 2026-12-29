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
    /// Checked with `LanguageTag::from_input_to_write` before it is applied.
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

    /// True if it switches on a flag that only counts in the remuxed file (Default, Original,
    /// Enabled): set at a removed track, the user wants the track (D97 addendum). Forced, SDH and
    /// Commentary say what the track is instead.
    pub fn asks_for_the_track(&self) -> bool {
        matches!(
            self,
            TrackChange::Default(Some(true))
                | TrackChange::Original(Some(true))
                | TrackChange::Enabled(Some(true))
        )
    }

    /// What switching on Forced, SDH or Commentary at a track of `kind` switches off (D98): a
    /// track is one of them at most; audio has no Forced.
    pub fn other_kinds(&self, kind: TrackKind) -> Vec<TrackChange> {
        let off = |make: SetFlag| make(Some(false));
        let subtitles = kind == TrackKind::Subtitles;
        match self {
            TrackChange::Forced(Some(true)) if subtitles => {
                vec![
                    off(TrackChange::HearingImpaired),
                    off(TrackChange::Commentary),
                ]
            }
            TrackChange::HearingImpaired(Some(true)) if subtitles => {
                vec![off(TrackChange::Forced), off(TrackChange::Commentary)]
            }
            TrackChange::Commentary(Some(true)) if subtitles => {
                vec![off(TrackChange::Forced), off(TrackChange::HearingImpaired)]
            }
            TrackChange::HearingImpaired(Some(true)) if kind == TrackKind::Audio => {
                vec![off(TrackChange::Commentary)]
            }
            TrackChange::Commentary(Some(true)) if kind == TrackKind::Audio => {
                vec![off(TrackChange::HearingImpaired)]
            }
            _ => Vec::new(),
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

/// Makes the change of one flag from its value.
type SetFlag = fn(Option<bool>) -> TrackChange;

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
    /// `keep` came with a Default, Original or Enabled switched on at a removed track (D97
    /// addendum 2): it goes again once none of them is on by the user. Setting the keep by hand
    /// clears it. Not a change of its own, stored only when set.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub keep_by_flag: bool,
}

impl TrackEdits {
    fn apply(&mut self, change: TrackChange) {
        let (slot, value) = match change {
            TrackChange::Keep(v) => {
                self.keep_by_flag = false;
                (&mut self.keep, v)
            }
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

    /// The values the user set, each as the change that sets it.
    fn changes(&self) -> Vec<TrackChange> {
        let flags: [(Option<bool>, SetFlag); 7] = [
            (self.keep, TrackChange::Keep),
            (self.default, TrackChange::Default),
            (self.forced, TrackChange::Forced),
            (self.hearing_impaired, TrackChange::HearingImpaired),
            (self.commentary, TrackChange::Commentary),
            (self.original, TrackChange::Original),
            (self.enabled, TrackChange::Enabled),
        ];
        let mut changes: Vec<TrackChange> = flags
            .into_iter()
            .filter(|(value, _)| value.is_some())
            .map(|(value, make)| make(value))
            .collect();
        if let Some(language) = &self.language {
            changes.push(TrackChange::Language(Some(language.clone())));
        }
        if let Some(name) = &self.name {
            changes.push(TrackChange::Name(Some(name.clone())));
        }
        changes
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
        .filter(|t| t.is_own())
        .map(|t| TrackPrint {
            id: t.id,
            kind: t.kind,
            codec: t.codec.clone(),
            language: t.language.clone(),
            language_ietf: t.language_ietf.clone(),
        })
        .collect()
}

/// "audio tracks", "1 video track": the kind in words for a count.
fn kind_words(kind: TrackKind, count: usize) -> String {
    let word = match kind {
        TrackKind::Video => "video track",
        TrackKind::Audio => "audio track",
        TrackKind::Subtitles => "subtitle track",
        TrackKind::Other => "other track",
    };
    if count == 1 {
        format!("1 {word}")
    } else {
        format!("{count} {word}s")
    }
}

/// Why `other` does not have the same tracks as `tracks`, in the sense of [`FileEdits::fits`]
/// (D62): the first difference, said of `other`; `None` for the same tracks. Only the files' own
/// tracks count, as for the fingerprint.
pub fn layout_difference(tracks: &[Track], other: &[Track]) -> Option<String> {
    let (mine, theirs) = (fingerprint(tracks), fingerprint(other));
    if mine == theirs {
        return None;
    }
    for kind in [
        TrackKind::Video,
        TrackKind::Audio,
        TrackKind::Subtitles,
        TrackKind::Other,
    ] {
        let count = |prints: &[TrackPrint]| prints.iter().filter(|t| t.kind == kind).count();
        let (expected, found) = (count(&mine), count(&theirs));
        if expected != found {
            return Some(format!("{} instead of {expected}", kind_words(kind, found)));
        }
    }
    for (i, (a, b)) in mine.iter().zip(&theirs).enumerate() {
        if a.id != b.id || a.kind != b.kind {
            return Some("The tracks are in another order".to_owned());
        }
        // "Audio track 2": counted within its kind, as the table shows them.
        let n = mine[..=i].iter().filter(|t| t.kind == a.kind).count();
        let which = match a.kind {
            TrackKind::Video => format!("Video track {n}"),
            TrackKind::Audio => format!("Audio track {n}"),
            TrackKind::Subtitles => format!("Subtitle track {n}"),
            TrackKind::Other => format!("Other track {n}"),
        };
        if a.codec != b.codec {
            return Some(format!("{which}: {} instead of {}", b.codec, a.codec));
        }
        let shown = |p: &TrackPrint| {
            p.language_ietf
                .clone()
                .or_else(|| p.language.clone())
                .unwrap_or_else(|| "no language".to_owned())
        };
        if a.language != b.language || a.language_ietf != b.language_ietf {
            return Some(format!("{which}: {} instead of {}", shown(b), shown(a)));
        }
    }
    Some("Other tracks".to_owned())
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

    /// Keeps track `id` for a flag the user switched on there (D97 addendum): see
    /// [`TrackEdits::keep_by_flag`].
    pub fn keep_for_flag(&mut self, tracks: &[Track], id: u32) {
        self.change(tracks, id, TrackChange::Keep(Some(true)));
        if let Some(edits) = self.tracks.get_mut(&id) {
            edits.keep_by_flag = true;
        }
    }

    /// Drops each keep that came with a flag when the user no longer has Default, Original or
    /// Enabled on there: the rules place the track again (D97 addendum 2).
    pub fn release_flag_keeps(&mut self) {
        let released: Vec<u32> = self
            .tracks
            .iter()
            .filter(|(_, e)| {
                e.keep_by_flag && ![e.default, e.original, e.enabled].contains(&Some(true))
            })
            .map(|(id, _)| *id)
            .collect();
        for id in released {
            self.set(id, TrackChange::Keep(None));
        }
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

    /// The changes for another file with the same tracks (D62), or why its tracks differ
    /// ([`layout_difference`]). Left out: changes to added subtitle files (D34), which belong to
    /// this file only, and names of video tracks, which name this one film or episode.
    pub fn copy_to(&self, tracks: &[Track], other: &[Track]) -> Result<FileEdits, String> {
        if let Some(difference) = layout_difference(tracks, other) {
            return Err(difference);
        }
        let own = |id: &u32| tracks.iter().any(|t| t.id == *id && t.is_own());
        let video = |id: &u32| {
            tracks
                .iter()
                .any(|t| t.id == *id && t.kind == TrackKind::Video)
        };
        let mut copy = FileEdits::default();
        for (id, edits) in self.tracks.iter().filter(|(id, _)| own(id)) {
            let mut edits = edits.clone();
            if video(id) {
                edits.name = None;
            }
            if edits.count() > 0 {
                copy.tracks.insert(*id, edits);
            }
        }
        copy.order = self.order.iter().copied().filter(|id| own(id)).collect();
        if !copy.is_empty() {
            copy.fingerprint = fingerprint(other);
        }
        Ok(copy)
    }

    /// The changes moved onto `tracks`, the file's tracks after an audio track was added at
    /// `place` among its own (audio merge with "Replace source", D141 addendum): each own track
    /// takes the ID of the same track in `tracks`, the new one gets no changes. `None` if there
    /// are no changes or `tracks` are not the old ones with one audio track at `place`; the
    /// changes are then dropped as for any other change of the tracks. Changes to added subtitle
    /// files (D34) keep their IDs.
    pub fn with_track_inserted(&self, place: usize, tracks: &[Track]) -> Option<FileEdits> {
        if self.is_empty() {
            return None;
        }
        let new = fingerprint(tracks);
        let (before, rest) = new.split_at_checked(place)?;
        let (added, after) = rest.split_first()?;
        if added.kind != TrackKind::Audio || self.fingerprint.len() != before.len() + after.len() {
            return None;
        }
        let same = |was: &TrackPrint, now: &TrackPrint| {
            was.kind == now.kind
                && was.codec == now.codec
                && was.language == now.language
                && was.language_ietf == now.language_ietf
        };
        let mut moved_to = BTreeMap::new();
        for (was, now) in self.fingerprint.iter().zip(before.iter().chain(after)) {
            if !same(was, now) {
                return None;
            }
            moved_to.insert(was.id, now.id);
        }
        let new_id = |id: &u32| moved_to.get(id).copied().unwrap_or(*id);
        Some(FileEdits {
            tracks: self
                .tracks
                .iter()
                .map(|(id, edits)| (new_id(id), edits.clone()))
                .collect(),
            order: self.order.iter().map(new_id).collect(),
            fingerprint: new,
        })
    }

    /// Drops the changes to tracks `tracks` no longer has (an added subtitle removed since).
    pub fn keep_known(&mut self, tracks: &[Track]) {
        let known = |id: &u32| tracks.iter().any(|t| t.id == *id);
        self.tracks.retain(|id, _| known(id));
        self.order.retain(known);
        self.forget_if_empty();
    }

    /// Every value the user set, as (track ID, the change that sets it).
    pub fn changes(&self) -> Vec<(u32, TrackChange)> {
        self.tracks
            .iter()
            .flat_map(|(id, edits)| edits.changes().into_iter().map(move |c| (*id, c)))
            .collect()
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
            frame_duration_ns: None,
            audio_profile: None,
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

    /// Video 0, audio 1 (eng), audio 2 (ger), subtitles 3 (ger), and an added subtitle 1000.
    fn merged_reference() -> Vec<Track> {
        let mut added = track(crate::external::FIRST_ID, TrackKind::Subtitles, "eng");
        added.external = Some(crate::mkvmerge::ExternalSource {
            path: "copy.srt".to_owned(),
            file_name: "film.srt".to_owned(),
            source_id: 0,
            charset: None,
            missing: false,
        });
        vec![
            track(0, TrackKind::Video, "und"),
            track(1, TrackKind::Audio, "eng"),
            track(2, TrackKind::Audio, "ger"),
            track(3, TrackKind::Subtitles, "ger"),
            added,
        ]
    }

    /// `tracks` with a Norwegian audio track at `place` and the IDs mkvmerge then gives.
    fn with_audio_at(tracks: &[Track], place: usize) -> Vec<Track> {
        let mut own: Vec<Track> = tracks.iter().filter(|t| t.is_own()).cloned().collect();
        own.insert(place, track(0, TrackKind::Audio, "nor"));
        for (id, t) in own.iter_mut().enumerate() {
            t.id = id as u32;
        }
        own
    }

    #[test]
    fn changes_follow_their_tracks_when_an_audio_track_is_added() {
        let before = merged_reference();
        let mut edits = FileEdits::default();
        edits.change(&before, 1, TrackChange::Name(Some("English".to_owned())));
        edits.change(&before, 2, TrackChange::Default(Some(true)));
        edits.change(&before, 3, TrackChange::Keep(Some(false)));
        edits.change(&before, 1000, TrackChange::Forced(Some(true)));
        edits.set_order(&before, TrackKind::Audio, vec![2, 1]);

        // After the last audio track: the subtitle behind it moves from 3 to 4.
        let after = with_audio_at(&before, 3);
        let moved = edits.with_track_inserted(3, &after).expect("same tracks");
        assert!(moved.fits(&after));
        assert_eq!(
            moved.track(1).and_then(|t| t.name.as_deref()),
            Some("English")
        );
        assert_eq!(moved.track(2).and_then(|t| t.default), Some(true));
        assert!(moved.track(3).is_none(), "the new track has no changes");
        assert_eq!(moved.track(4).and_then(|t| t.keep), Some(false));
        assert_eq!(moved.track(1000).and_then(|t| t.forced), Some(true));
        assert_eq!(moved.order(), &[2, 1]);
        assert_eq!(moved.count(), edits.count());

        // Before the first audio track: every audio and subtitle ID moves.
        let after = with_audio_at(&before, 1);
        let moved = edits.with_track_inserted(1, &after).expect("same tracks");
        assert_eq!(
            moved.track(2).and_then(|t| t.name.as_deref()),
            Some("English")
        );
        assert_eq!(moved.track(3).and_then(|t| t.default), Some(true));
        assert_eq!(moved.order(), &[3, 2]);
    }

    #[test]
    fn changes_are_not_moved_onto_other_tracks() {
        let before = merged_reference();
        let mut edits = FileEdits::default();
        edits.change(&before, 2, TrackChange::Default(Some(true)));
        let after = with_audio_at(&before, 3);

        // Not where the track was added, or not an audio track there.
        assert_eq!(edits.with_track_inserted(2, &after), None);
        assert_eq!(edits.with_track_inserted(9, &after), None);
        let mut subtitle_added = after.clone();
        subtitle_added[3].kind = TrackKind::Subtitles;
        assert_eq!(edits.with_track_inserted(3, &subtitle_added), None);
        // Another track changed too, or no track was added.
        let mut other_language = after.clone();
        other_language[2].language = Some("fre".to_owned());
        assert_eq!(edits.with_track_inserted(3, &other_language), None);
        assert_eq!(edits.with_track_inserted(3, &before), None);
        // Nothing to move.
        assert_eq!(FileEdits::default().with_track_inserted(3, &after), None);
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
    fn a_layout_difference_is_named() {
        assert_eq!(layout_difference(&tracks(), &tracks()), None);
        let mut renamed = tracks();
        renamed[1].name = Some("English".to_owned());
        assert_eq!(layout_difference(&tracks(), &renamed), None);

        let mut one_more = tracks();
        one_more.push(track(2, TrackKind::Audio, "ger"));
        assert_eq!(
            layout_difference(&tracks(), &one_more).as_deref(),
            Some("2 audio tracks instead of 1")
        );
        let mut german = tracks();
        german[1].language = Some("ger".to_owned());
        assert_eq!(
            layout_difference(&tracks(), &german).as_deref(),
            Some("Audio track 1: ger instead of eng")
        );
        let mut aac = tracks();
        aac[1].codec = "AAC".to_owned();
        assert_eq!(
            layout_difference(&tracks(), &aac).as_deref(),
            Some("Audio track 1: AAC instead of AC-3")
        );
        let swapped = vec![
            track(0, TrackKind::Audio, "eng"),
            track(1, TrackKind::Video, "und"),
        ];
        assert_eq!(
            layout_difference(&tracks(), &swapped).as_deref(),
            Some("The tracks are in another order")
        );
    }

    #[test]
    fn a_copy_leaves_out_video_names_and_added_subtitles() {
        let mut source = tracks();
        let mut added = track(2, TrackKind::Subtitles, "ger");
        added.external = Some(crate::mkvmerge::ExternalSource {
            path: "copy.srt".to_owned(),
            file_name: "Film.de.srt".to_owned(),
            source_id: 0,
            charset: None,
            missing: false,
        });
        source.push(added);
        let mut edits = FileEdits::default();
        edits.change(&source, 0, TrackChange::Name(Some("Film".to_owned())));
        edits.change(&source, 0, TrackChange::Default(Some(true)));
        edits.change(&source, 1, TrackChange::Name(Some("English".to_owned())));
        edits.change(&source, 2, TrackChange::Forced(Some(true)));

        let copy = edits.copy_to(&source, &tracks()).unwrap();
        assert_eq!(
            copy.track(0).map(|t| (t.name.clone(), t.default)),
            Some((None, Some(true)))
        );
        assert_eq!(
            copy.track(1).and_then(|t| t.name.clone()).as_deref(),
            Some("English")
        );
        assert_eq!(copy.track(2), None);
        assert_eq!(copy.count(), 2);
        assert!(copy.fits(&tracks()));

        let mut german = tracks();
        german[1].language = Some("ger".to_owned());
        assert!(edits.copy_to(&source, &german).is_err());
    }

    /// D97 addendum 2: a keep that came with a flag goes with it, is stored only when set and
    /// becomes the user's own once they set the keep by hand.
    #[test]
    fn a_keep_for_a_flag_goes_with_the_flag() {
        let tracks = tracks();
        let mut edits = FileEdits::default();
        edits.change(&tracks, 1, TrackChange::Default(Some(true)));
        edits.keep_for_flag(&tracks, 1);
        assert_eq!(edits.count(), 2, "the marker is no change of its own");
        let json = edits.to_json().unwrap();
        assert!(json.contains("keepByFlag"), "{json}");
        assert_eq!(FileEdits::from_json(&json).unwrap(), edits);
        edits.release_flag_keeps();
        assert_eq!(edits.count(), 2, "Default is still on");

        edits.change(&tracks, 1, TrackChange::Default(None));
        edits.release_flag_keeps();
        assert!(edits.is_empty(), "{edits:?}");

        // Set by hand: stays when the flag goes.
        edits.change(&tracks, 1, TrackChange::Default(Some(true)));
        edits.keep_for_flag(&tracks, 1);
        edits.change(&tracks, 1, TrackChange::Keep(Some(true)));
        edits.change(&tracks, 1, TrackChange::Default(None));
        edits.release_flag_keeps();
        assert_eq!(edits.track(1).and_then(|t| t.keep), Some(true));
        assert!(!edits.to_json().unwrap().contains("keepByFlag"));

        // Stored before the marker: a keep of the user's.
        let old = FileEdits::from_json(r#"{"tracks":{"1":{"keep":true}},"fingerprint":[]}"#);
        assert!(old.unwrap().track(1).is_some_and(|t| !t.keep_by_flag));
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
