//! Track proposals (D22): which tracks of a file to keep, in which order, with which flags, and
//! why. A pure function of the analysed tracks, the rules and the user's changes (D23); it reads
//! no file and keeps no state, so it can be computed again whenever the rules change.

use std::collections::HashMap;

use serde::Serialize;
use specta::Type;

use crate::edits::{FileEdits, TrackChange, TrackEdits};
use crate::language::{self, LanguageTag};
use crate::mkvmerge::{Track, TrackKind};
use crate::rules::{
    self, ConditionKind, Keywords, LanguageRef, Naming, Profile, RuleSet, SubtitleDuplicates,
    SubtitleKind, Unlisted, VideoNaming, WhenMet,
};

/// The reason of every value the user set.
const BY_YOU: &str = "Set by you";

/// The setting a reason comes from (D54), so the table can open it beside the reason. `None` in
/// its place means no setting decides it: the user set the value, the file has it, or a fixed
/// rule does ("video tracks are always kept").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ReasonSource {
    /// One profile, by its place in the rules' list (profiles have no other identity).
    Profile {
        index: u32,
    },
    /// The profiles as a whole: that none applies, or what happens to tracks no slot takes.
    Profiles,
    /// Keywords in the title for forced, SDH and commentary.
    SubtitleKeywords,
    /// Forced subtitles by their number of entries.
    ForcedByCues,
    /// A word in the title names the language (D25).
    LanguageCorrection,
    /// The file's language code counts as another (D158).
    LanguageMapping,
    /// Subtitles with a word from "Remove by title" in the title are removed (D25).
    DubSubtitles,
    /// Of subtitles alike, the preferred format stays (D25).
    SubtitleFormats,
    /// The name templates (D24), per kind of track.
    VideoName,
    AudioNames,
    SubtitleNames,
    /// The file's original language, not a setting: the file's own dialog sets it (D29).
    OriginalLanguage,
}

/// A reason and the setting it comes from, while the proposal is made.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Why {
    text: String,
    source: Option<ReasonSource>,
}

impl Why {
    fn new(text: impl Into<String>, source: ReasonSource) -> Why {
        Why {
            text: text.into(),
            source: Some(source),
        }
    }

    /// A reason no setting decides: the user, the file or a fixed rule.
    fn fixed(text: impl Into<String>) -> Why {
        Why {
            text: text.into(),
            source: None,
        }
    }
}

/// A proposed flag value; `reason` says which rule set it, `None` when it stays as in the file
/// without a rule having a say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Decision {
    pub value: bool,
    pub reason: Option<String>,
    /// The setting behind `reason` (D54).
    pub source: Option<ReasonSource>,
    /// Set by the user (D23), not by a rule.
    pub manual: bool,
}

impl Decision {
    fn by_rule(value: bool, why: Option<&Why>) -> Decision {
        Decision {
            value,
            reason: why.map(|w| w.text.clone()),
            source: why.and_then(|w| w.source),
            manual: false,
        }
    }
}

/// A proposed text value (language, name) next to the one in the file, for the comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TextDecision {
    /// `None` for no value (no language, no title).
    pub value: Option<String>,
    /// The value in the file (a language in canonical form).
    pub in_file: Option<String>,
    pub reason: Option<String>,
    /// The setting behind `reason` (D54).
    pub source: Option<ReasonSource>,
    /// Set by the user (D23), not by a rule.
    pub manual: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackProposal {
    /// The track's mkvmerge ID (its position in the file).
    pub id: u32,
    pub keep: bool,
    pub keep_reason: String,
    /// The setting behind `keep_reason` (D54).
    pub keep_source: Option<ReasonSource>,
    /// Kept or removed by the user (D23), not by a rule.
    pub keep_manual: bool,
    /// Put in its place by the user (D23), not by the rules.
    pub position_manual: bool,
    /// Subtitles: the kind Muxo takes the track for.
    pub subtitle_kind: Option<SubtitleKind>,
    pub subtitle_kind_reason: Option<String>,
    /// The setting behind `subtitle_kind_reason` (D54).
    pub subtitle_kind_source: Option<ReasonSource>,
    pub default: Decision,
    pub forced: Decision,
    pub hearing_impaired: Decision,
    pub commentary: Decision,
    pub original: Decision,
    pub enabled: Decision,
    /// The track's language as the rules use it (canonical form, D22).
    pub language: TextDecision,
    pub name: TextDecision,
    /// The codec by the names of the rules ("AC-3" → "AC3"), else mkvmerge's.
    pub codec: String,
    /// The channels by the names of the rules (6 → "5.1", else "N ch"); `None` without channels.
    pub channels: Option<String>,
    /// What the remux writes differently from the file (D89).
    pub changes: TrackChanges,
    /// Where it can move among the kept tracks of its kind (D89).
    pub movable: Movable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Proposal {
    /// Name of the profile that applies; `None` if none does (the tracks then stay as they are).
    pub profile: Option<String>,
    /// Its place in the rules' list, for a link to it (D54); the order of the tracks comes from it.
    pub profile_index: Option<u32>,
    pub profile_reason: String,
    pub original_language: Option<LanguageTag>,
    pub original_language_reason: String,
    /// How many values the user set (D23).
    pub edit_count: u32,
    /// Things to look at before the remux, e.g. that no audio track is kept.
    pub warnings: Vec<String>,
    /// Kept audio and subtitle tracks without a language, in the proposed order: the remux writes
    /// them as undetermined (Inventar 6.6).
    pub unknown_languages: Vec<u32>,
    /// Whether mkvpropedit can write the proposal into the file itself (Quick-Edit, D28).
    pub quick_edit: QuickEdit,
    /// Every track in the proposed order: kept ones first (video, audio, subtitles, other), then
    /// the removed ones in the same order.
    pub tracks: Vec<TrackProposal>,
}

/// Why mkvpropedit cannot write the proposal into the file (D28): it only sets names, languages
/// and flags, it cannot remove or reorder tracks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum QuickEditBlocker {
    /// An added subtitle file is kept (D34): only a remux can put it in.
    External,
    /// A track is removed: only a remux can do that.
    Removed,
    /// The kept tracks are not in the file's order.
    Moved,
    /// No name, language or flag differs from the file.
    Nothing,
}

impl QuickEditBlocker {
    pub fn text(self) -> &'static str {
        match self {
            QuickEditBlocker::External => "subtitle files are added, which needs a remux",
            QuickEditBlocker::Removed => "tracks are removed, which needs a remux",
            QuickEditBlocker::Moved => "tracks are reordered, which needs a remux",
            QuickEditBlocker::Nothing => "nothing to change",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct QuickEdit {
    /// Tracks whose name, language or flags the proposal changes against the file.
    pub changed: u32,
    /// `None`: Quick-Edit can write the proposal.
    pub blocker: Option<QuickEditBlocker>,
}

/// A flag of a track (D39, D89): the one list of which flags a track carries, for the window,
/// the remux and Quick-Edit alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TrackFlag {
    Default,
    Forced,
    HearingImpaired,
    Commentary,
    Original,
    Enabled,
}

impl TrackFlag {
    /// Every flag, in the order the track table shows them.
    pub const ALL: [TrackFlag; 6] = [
        TrackFlag::Default,
        TrackFlag::Forced,
        TrackFlag::HearingImpaired,
        TrackFlag::Commentary,
        TrackFlag::Original,
        TrackFlag::Enabled,
    ];

    /// Whether a track of `kind` carries the flag, as the track table shows it: forced only
    /// subtitles, hearing impaired and commentary audio and subtitles, the others every track.
    /// What the remux and Quick-Edit write is [`TrackFlag::written`].
    pub fn applies(self, kind: TrackKind) -> bool {
        match self {
            TrackFlag::Forced => kind == TrackKind::Subtitles,
            TrackFlag::HearingImpaired | TrackFlag::Commentary => {
                matches!(kind, TrackKind::Audio | TrackKind::Subtitles)
            }
            TrackFlag::Default | TrackFlag::Original | TrackFlag::Enabled => true,
        }
    }

    /// The flags of a track of `kind`, in table order.
    pub fn of_kind(kind: TrackKind) -> Vec<TrackFlag> {
        TrackFlag::ALL
            .into_iter()
            .filter(|flag| flag.applies(kind))
            .collect()
    }

    /// Whether the remux and Quick-Edit write the flag for `track`: the flags of its kind, and a
    /// flag set in the file that its kind does not carry, such as forced on an audio track, so the
    /// proposal can switch it off (D182). Otherwise mkvmerge would copy it from the source.
    pub fn written(self, track: &Track) -> bool {
        self.applies(track.kind) || self.in_file(track)
    }

    /// The flags written for `track` ([`TrackFlag::written`]), in table order.
    pub fn written_for(track: &Track) -> Vec<TrackFlag> {
        TrackFlag::ALL
            .into_iter()
            .filter(|flag| flag.written(track))
            .collect()
    }

    /// The proposed value.
    pub fn proposed(self, proposal: &TrackProposal) -> &Decision {
        match self {
            TrackFlag::Default => &proposal.default,
            TrackFlag::Forced => &proposal.forced,
            TrackFlag::HearingImpaired => &proposal.hearing_impaired,
            TrackFlag::Commentary => &proposal.commentary,
            TrackFlag::Original => &proposal.original,
            TrackFlag::Enabled => &proposal.enabled,
        }
    }

    /// The value in the file.
    pub fn in_file(self, track: &Track) -> bool {
        let flags = track.flags;
        match self {
            TrackFlag::Default => flags.default,
            TrackFlag::Forced => flags.forced,
            TrackFlag::HearingImpaired => flags.hearing_impaired,
            TrackFlag::Commentary => flags.commentary,
            TrackFlag::Original => flags.original,
            TrackFlag::Enabled => flags.enabled,
        }
    }
}

/// The flags each kind of track carries, as a constant of the bindings (D89): it depends only on
/// the kind, so it does not come with every track of every file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TrackFlagsByKind {
    pub video: Vec<TrackFlag>,
    pub audio: Vec<TrackFlag>,
    pub subtitles: Vec<TrackFlag>,
    pub other: Vec<TrackFlag>,
}

/// [`TrackFlag::of_kind`] for every kind; the field names are those of `TrackKind`.
pub fn track_flags_by_kind() -> TrackFlagsByKind {
    TrackFlagsByKind {
        video: TrackFlag::of_kind(TrackKind::Video),
        audio: TrackFlag::of_kind(TrackKind::Audio),
        subtitles: TrackFlag::of_kind(TrackKind::Subtitles),
        other: TrackFlag::of_kind(TrackKind::Other),
    }
}

/// True if the proposal gives `track` another name, language or flag than the file has, among
/// the flags written for it ([`TrackFlag::written`]). Leaves out keep and position.
pub fn writes_change(proposed: &TrackProposal, track: &Track) -> bool {
    let changes = values_changed(proposed, track);
    changes.language || changes.name || !changes.flags.is_empty()
}

/// Where a kept track stands among the kept tracks: in the file's order and in the proposed one
/// (both from 1). Removed tracks do not count, so removing a track alone moves nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct KeptPosition {
    pub in_file: u32,
    pub proposed: u32,
}

/// What the remux writes for a track differently from the file (D89). A removed track changes
/// nothing but being removed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackChanges {
    pub removed: bool,
    /// `None` for a removed track.
    pub position: Option<KeptPosition>,
    pub moved: bool,
    pub language: bool,
    pub name: bool,
    /// The flags of its kind whose value differs, in table order.
    pub flags: Vec<TrackFlag>,
}

/// Whether the kept track can move one place up or down among the kept tracks of its kind, as
/// `Library::move_track` does it (D23).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Movable {
    pub up: bool,
    pub down: bool,
}

/// The kept tracks of `kind`, in the proposed order: what a move takes place among.
pub fn kept_of_kind(proposal: &[TrackProposal], tracks: &[Track], kind: TrackKind) -> Vec<u32> {
    kept_ids_of_kind(proposal, kind, |id| {
        tracks.iter().find(|t| t.id == id).map(|t| t.kind)
    })
}

fn kept_ids_of_kind(
    proposal: &[TrackProposal],
    kind: TrackKind,
    kind_of: impl Fn(u32) -> Option<TrackKind>,
) -> Vec<u32> {
    proposal
        .iter()
        .filter(|t| t.keep && kind_of(t.id) == Some(kind))
        .map(|t| t.id)
        .collect()
}

/// Fills in what the window shows of each track beyond its decisions (D89): what the remux
/// changes and where it can move. Which flags it carries depends only on its kind
/// ([`TrackFlagsByKind`]), so it is not sent with every track.
fn annotate(proposal: &mut [TrackProposal], tracks: &[&Track]) {
    let kind_of = |id: u32| tracks.iter().find(|t| t.id == id).map(|t| t.kind);
    let kept: Vec<u32> = proposal.iter().filter(|t| t.keep).map(|t| t.id).collect();
    let mut in_file_order = kept.clone();
    in_file_order.sort_unstable();
    let place = |list: &[u32], id: u32| {
        list.iter()
            .position(|other| *other == id)
            .and_then(|i| u32::try_from(i + 1).ok())
    };
    let filled: Vec<Option<(TrackChanges, Movable)>> = proposal
        .iter()
        .map(|p| {
            let track = tracks.iter().find(|t| t.id == p.id)?;
            if !p.keep {
                let changes = TrackChanges {
                    removed: true,
                    ..TrackChanges::default()
                };
                return Some((changes, Movable::default()));
            }
            let mut changes = values_changed(p, track);
            if let (Some(in_file), Some(proposed)) =
                (place(&in_file_order, p.id), place(&kept, p.id))
            {
                changes.position = Some(KeptPosition { in_file, proposed });
                changes.moved = in_file != proposed;
            }
            let of_kind = kept_ids_of_kind(proposal, track.kind, kind_of);
            let index = of_kind.iter().position(|id| *id == p.id).unwrap_or(0);
            let movable = Movable {
                up: index > 0,
                down: index + 1 < of_kind.len(),
            };
            Some((changes, movable))
        })
        .collect();
    for (p, filled) in proposal.iter_mut().zip(filled) {
        if let Some((changes, movable)) = filled {
            p.changes = changes;
            p.movable = movable;
        }
    }
}

/// Language, name and flags that differ from the file, whether kept or not.
fn values_changed(proposed: &TrackProposal, track: &Track) -> TrackChanges {
    TrackChanges {
        removed: false,
        position: None,
        moved: false,
        language: proposed.language.value != proposed.language.in_file,
        name: proposed.name.value != proposed.name.in_file,
        flags: TrackFlag::written_for(track)
            .into_iter()
            .filter(|flag| flag.proposed(proposed).value != flag.in_file(track))
            .collect(),
    }
}

/// Whether Quick-Edit can write `proposed` (in the proposed order) into a file with `tracks`.
fn quick_edit_of(proposed: &[TrackProposal], tracks: &[&Track]) -> QuickEdit {
    let track_of = |id: u32| tracks.iter().find(|t| t.id == id).copied();
    let is_external = |p: &TrackProposal| track_of(p.id).is_some_and(|t| !t.is_own());
    // Added subtitles (D34) are not in the file: they neither count as removed nor as moved.
    let own: Vec<&TrackProposal> = proposed.iter().filter(|p| !is_external(p)).collect();
    let changed = own
        .iter()
        .filter(|p| p.keep && track_of(p.id).is_some_and(|t| writes_change(p, t)))
        .count();
    let changed = u32::try_from(changed).unwrap_or(u32::MAX);
    let in_file_order = own.windows(2).all(|pair| pair[0].id < pair[1].id);
    let blocker = if proposed.iter().any(|p| p.keep && is_external(p)) {
        Some(QuickEditBlocker::External)
    } else if own.iter().any(|p| !p.keep) {
        Some(QuickEditBlocker::Removed)
    } else if !in_file_order {
        Some(QuickEditBlocker::Moved)
    } else if changed == 0 {
        Some(QuickEditBlocker::Nothing)
    } else {
        None
    };
    QuickEdit { changed, blocker }
}

impl TrackProposal {
    /// True if the proposal already has the value `change` sets (false for a change that only
    /// returns to the proposal).
    pub fn shows(&self, change: &TrackChange) -> bool {
        let flag = |value: &Option<bool>, proposed: bool| *value == Some(proposed);
        match change {
            TrackChange::Keep(v) => flag(v, self.keep),
            TrackChange::Default(v) => flag(v, self.default.value),
            TrackChange::Forced(v) => flag(v, self.forced.value),
            TrackChange::HearingImpaired(v) => flag(v, self.hearing_impaired.value),
            TrackChange::Commentary(v) => flag(v, self.commentary.value),
            TrackChange::Original(v) => flag(v, self.original.value),
            TrackChange::Enabled(v) => flag(v, self.enabled.value),
            TrackChange::Language(v) => {
                v.is_some() && v.as_ref().map(LanguageTag::as_str) == self.language.value.as_deref()
            }
            TrackChange::Name(v) => {
                v.is_some()
                    && v.as_deref().unwrap_or_default()
                        == self.name.value.as_deref().unwrap_or_default()
            }
        }
    }
}

/// An original language from outside the file (set by hand; later TMDB) and where it comes from,
/// e.g. "Set by you for this file".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GivenOriginal {
    pub language: LanguageTag,
    pub reason: String,
}

/// Proposes what to do with `tracks` (in file order) under `rules`; the original language comes
/// from the file's Original flag.
pub fn propose(tracks: &[Track], rules: &RuleSet) -> Proposal {
    propose_with(tracks, rules, None, &FileEdits::default(), "")
}

/// Like [`propose`]; a `given` original language wins over the file's Original flag, and the
/// user's `edits` win over the rules, which decide everything else around them. `file_name` (no
/// extension) names the video track when the rules say so (D24).
pub fn propose_with(
    tracks: &[Track],
    rules: &RuleSet,
    given: Option<GivenOriginal>,
    edits: &FileEdits,
    file_name: &str,
) -> Proposal {
    let (original, original_reason) = match given {
        Some(given) => (Some(given.language), given.reason),
        None => original_language(tracks),
    };
    // The original language counts as its mapped one too (D158), wherever it comes from.
    let (original, original_reason) = match original
        .as_ref()
        .and_then(|o| o.mapped(&rules.language_mappings))
    {
        Some(found) => (
            Some(found.tag),
            format!(
                "{original_reason} ({} counts as {})",
                found.code, found.language
            ),
        ),
        None => (original, original_reason),
    };
    let (profile, profile_reason) = choose_profile(rules, original.as_ref());
    let profile_index = profile
        .and_then(|p| rules.profiles.iter().position(|q| std::ptr::eq(q, p)))
        .map(|i| u32::try_from(i).unwrap_or(u32::MAX));
    let profile_source = profile_index.map(|index| ReasonSource::Profile { index });
    let cue_hints = forced_by_cues(tracks, rules, edits);

    let no_edits = TrackEdits::default();
    let mut infos: Vec<Info<'_>> = tracks
        .iter()
        .enumerate()
        .map(|(index, track)| {
            let manual = edits.track(track.id).unwrap_or(&no_edits);
            Info::new(
                track,
                index,
                original.as_ref(),
                &rules.keywords,
                rules,
                &cue_hints,
                manual,
            )
        })
        .collect();
    let several = several_regions(
        infos
            .iter()
            .filter_map(|info| info.own.as_ref().map(|l| (info.track.kind, l))),
    );
    for info in &mut infos {
        let formats = &rules.subtitle_duplicates;
        info.rule_name = name_by_rules(info, &rules.naming, &several, Some(formats), file_name);
        if info.track.kind == TrackKind::Subtitles {
            info.rule_name_without_format =
                name_by_rules(info, &rules.naming, &several, None, file_name).map(|(name, _)| name);
        }
    }

    let mut keep = match profile {
        Some(profile) => {
            for info in &mut infos {
                info.slot = match info.track.kind {
                    TrackKind::Audio => audio_slot(profile, info, original.as_ref()),
                    TrackKind::Subtitles => subtitle_slot(profile, info, original.as_ref()),
                    TrackKind::Video | TrackKind::Other => None,
                };
            }
            decide_keep(&infos, profile, profile_source, rules, original.as_ref())
        }
        // Without a profile the tracks stay as they are, apart from the user's changes.
        None => infos
            .iter()
            .map(|info| match info.manual.keep {
                Some(keep) => Keep::by_you(keep),
                None => Keep::rule(
                    true,
                    Why::new("Kept: no profile applies", ReasonSource::Profiles),
                ),
            })
            .collect(),
    };

    // A subtitle file the user added stays: adding it was the decision (as in the old app). The
    // rules still give it language, kind, name and flags; only removing it takes it away (D34
    // addendum). A "keep" set by hand before this rule no longer counts.
    for (info, k) in infos.iter().zip(keep.iter_mut()) {
        if !info.track.is_own() {
            *k = Keep::rule(true, Why::fixed("Kept: a subtitle file you added"));
        }
    }

    let mut warnings = Vec::new();
    let mut audio = infos
        .iter()
        .zip(&keep)
        .filter(|(info, _)| info.track.kind == TrackKind::Audio);
    if audio.clone().next().is_some() && audio.all(|(_, k)| !k.keep) {
        warnings.push("No audio track is kept.".to_owned());
    }

    // Within a kind, the kept tracks the user put in order come first, in that order; the rest
    // follows the rules. Kinds stay in their blocks, removed tracks at the end.
    let by_hand_index: HashMap<u32, usize> = edits
        .order()
        .iter()
        .enumerate()
        .map(|(index, id)| (*id, index))
        .collect();
    let by_hand = |i: usize| {
        keep[i]
            .keep
            .then(|| by_hand_index.get(&infos[i].track.id).copied())
            .flatten()
    };
    let mut order: Vec<usize> = (0..infos.len()).collect();
    order.sort_by_key(|&i| {
        (
            !keep[i].keep,
            infos[i].kind_rank(),
            by_hand(i).unwrap_or(usize::MAX),
            infos[i].sort_key(),
        )
    });

    // Kept audio and subtitle tracks without a language of their own (the user's, the file's or a
    // corrected one), in the proposed order (Inventar 6.6). The rules took an audio track like
    // that for the original language, but the remux writes "undetermined": worth a look.
    let unknown_languages: Vec<u32> = order
        .iter()
        .filter(|&&i| {
            keep[i].plays()
                && matches!(infos[i].track.kind, TrackKind::Audio | TrackKind::Subtitles)
                && infos[i].own.is_none()
        })
        .map(|&i| infos[i].track.id)
        .collect();
    if !unknown_languages.is_empty() {
        let ids: Vec<String> = unknown_languages.iter().map(u32::to_string).collect();
        let (tracks, have) = match ids.as_slice() {
            [one] => (format!("Track {one}"), "has"),
            [init @ .., last] => (format!("Tracks {} and {last}", init.join(", ")), "have"),
            [] => (String::new(), "have"),
        };
        warnings.push(format!(
            "{tracks} {have} no language; the remux writes them as undetermined. Set the language \
             if you know it."
        ));
    }

    let defaults = choose_defaults(&infos, &order, &keep, profile, profile_source);
    // Tracks no slot takes are switched on by the rules only while they disable the others (D138).
    let manages_enabled = profile.is_some() && rules.unlisted == Unlisted::Disable;
    let tracks = order
        .iter()
        .map(|&i| {
            let info = &infos[i];
            let mut proposal = if keep[i].keep {
                info.kept(
                    &keep[i],
                    defaults.get(&i).cloned(),
                    enabled_by_rules(info, &keep[i], manages_enabled, profile, profile_source),
                    original.as_ref(),
                    profile.is_some(),
                )
            } else {
                info.unchanged(&keep[i])
            };
            proposal.position_manual = by_hand(i).is_some();
            // What the table shows for codec and channels: the names of the rules, as in the
            // track names (D24), not mkvmerge's raw ones; for subtitles the format (D45).
            proposal.codec = if info.track.kind == TrackKind::Subtitles {
                rules.subtitle_duplicates.format_name(&info.track.codec)
            } else {
                rules
                    .naming
                    .codec_label(info.track.kind, &info.track.format())
            };
            proposal.channels = info.track.channels.map(|n| rules.naming.channels_label(n));
            proposal
        })
        .collect::<Vec<_>>();
    let file_tracks: Vec<&Track> = infos.iter().map(|info| info.track).collect();
    let mut tracks = tracks;
    annotate(&mut tracks, &file_tracks);
    let quick_edit = quick_edit_of(&tracks, &file_tracks);

    Proposal {
        profile: profile.map(|p| p.name.clone()),
        profile_index,
        profile_reason,
        original_language: original,
        original_language_reason: original_reason,
        edit_count: edits.count(),
        warnings,
        unknown_languages,
        quick_edit,
        tracks,
    }
}

/// Kept or removed, why, and whether the user decided it.
struct Keep {
    keep: bool,
    why: Why,
    manual: bool,
    /// Kept but switched off: a track no slot takes while the rules disable those (D138).
    disable: bool,
}

impl Keep {
    fn rule(keep: bool, why: Why) -> Keep {
        Keep {
            keep,
            why,
            manual: false,
            disable: false,
        }
    }

    /// Kept, switched off by the rules (D138).
    fn disabled(why: Why) -> Keep {
        Keep {
            keep: true,
            why,
            manual: false,
            disable: true,
        }
    }

    /// Kept and on: what counts as a track the file offers (slot conditions, D137).
    fn plays(&self) -> bool {
        self.keep && !self.disable
    }

    fn by_you(keep: bool) -> Keep {
        let reason = if keep {
            "Kept: set by you"
        } else {
            "Removed: set by you"
        };
        Keep {
            keep,
            why: Why::fixed(reason),
            manual: true,
            disable: false,
        }
    }
}

/// What the rules need to know about one track.
struct Info<'a> {
    track: &'a Track,
    /// Position in the file.
    index: usize,
    /// What the user set for the track; empty when nothing.
    manual: &'a TrackEdits,
    /// The track's own language: the user's, else the file's, else one its title names (D25).
    own: Option<LanguageTag>,
    /// Why `own` is not the file's own code: a word in the title (D25) or a mapped code (D158).
    corrected: Option<Why>,
    /// The track's language; an audio track without one counts as the original language.
    language: Option<LanguageTag>,
    /// Subtitles: kind and why.
    subtitle_kind: Option<(SubtitleKind, Why)>,
    /// Audio: SDH, Commentary or Full (the main sound) and why (D98): one of them, as for
    /// subtitles.
    audio_kind: Option<(SubtitleKind, Option<Why>)>,
    /// Index of the profile slot the track matches, and whether that slot may become default.
    slot: Option<(usize, bool, String)>,
    /// The name the rules give the track (`None` inside: no title) and why; `None` when the
    /// file's name stays.
    rule_name: Option<(Option<String>, Why)>,
    /// A subtitle's rule name with `{format}` left as it is (D130): the format in a name does not
    /// make two subtitles different for `remove_duplicate_formats`. `None` when the file's name
    /// stays.
    rule_name_without_format: Option<Option<String>>,
}

impl<'a> Info<'a> {
    fn new(
        track: &'a Track,
        index: usize,
        original: Option<&LanguageTag>,
        keywords: &Keywords,
        rules: &RuleSet,
        cue_hints: &HashMap<u32, String>,
        manual: &'a TrackEdits,
    ) -> Info<'a> {
        let (own, corrected) = own_language_of(track, manual, rules);
        let language = match (&own, track.kind) {
            (None, TrackKind::Audio) => original.cloned(),
            _ => own.clone(),
        };
        let title = track.name.as_deref().unwrap_or("");
        let keyword = |list: &[String]| {
            rules::find_keyword(title, list).map(|k| {
                Why::new(
                    format!("Title contains \"{k}\""),
                    ReasonSource::SubtitleKeywords,
                )
            })
        };
        let sdh_hint = keyword(&keywords.sdh);
        let commentary_hint = if track.flags.commentary {
            Some(Why::fixed("Commentary flag set in the file"))
        } else {
            keyword(&keywords.commentary)
        };
        let subtitle_kind = (track.kind == TrackKind::Subtitles)
            .then(|| subtitle_kind(track, keywords, cue_hints.get(&track.id), manual));
        let audio_kind = (track.kind == TrackKind::Audio)
            .then(|| audio_kind(track, sdh_hint.as_ref(), commentary_hint.as_ref(), manual));
        Info {
            track,
            index,
            manual,
            own,
            corrected,
            language,
            subtitle_kind,
            audio_kind,
            slot: None,
            rule_name: None,
            rule_name_without_format: None,
        }
    }

    /// An audio commentary (D98: not when it is taken for SDH).
    fn is_commentary(&self) -> bool {
        matches!(self.audio_kind, Some((SubtitleKind::Commentary, _)))
    }

    /// Video, audio, subtitles, other: the blocks of the proposed order.
    fn kind_rank(&self) -> u8 {
        match self.track.kind {
            TrackKind::Video => 0,
            TrackKind::Audio => 1,
            TrackKind::Subtitles => 2,
            TrackKind::Other => 3,
        }
    }

    /// Kind first (video, audio, subtitles, other), then slot, then within a slot: main audio
    /// before commentary, more channels and better formats first; last the file order.
    fn sort_key(&self) -> (u8, usize, bool, std::cmp::Reverse<u32>, usize) {
        let slot = self.slot.as_ref().map_or(usize::MAX, |(i, _, _)| *i);
        match self.track.kind {
            TrackKind::Video => (0, 0, false, std::cmp::Reverse(0), self.index),
            TrackKind::Audio => (
                1,
                slot,
                self.is_commentary(),
                std::cmp::Reverse(audio_score(self.track)),
                self.index,
            ),
            TrackKind::Subtitles => (2, slot, false, std::cmp::Reverse(0), self.index),
            TrackKind::Other => (3, 0, false, std::cmp::Reverse(0), self.index),
        }
    }

    fn subtitle_kind_parts(&self) -> (Option<SubtitleKind>, Option<Why>) {
        match &self.subtitle_kind {
            Some((kind, why)) => (Some(*kind), Some(why.clone())),
            None => (None, None),
        }
    }

    /// A removed track: its flags as they are in the file (they do not reach the new file).
    /// A removed track: what the file has, but a flag the user set shows as theirs (D97), so the
    /// table can show it; it applies once the track is kept, and Forced, SDH and Commentary place
    /// the track among the slots already.
    fn unchanged(&self, keep: &Keep) -> TrackProposal {
        let flags = &self.track.flags;
        let manual = &self.manual;
        let flag =
            |set: Option<bool>, in_file: bool| by_you(set).unwrap_or_else(|| keep_flag(in_file));
        let (subtitle_kind, subtitle_kind_why) = self.subtitle_kind_parts();
        TrackProposal {
            id: self.track.id,
            keep: keep.keep,
            keep_reason: keep.why.text.clone(),
            keep_source: keep.why.source,
            keep_manual: keep.manual,
            position_manual: false,
            subtitle_kind,
            subtitle_kind_reason: subtitle_kind_why.as_ref().map(|w| w.text.clone()),
            subtitle_kind_source: subtitle_kind_why.and_then(|w| w.source),
            default: flag(manual.default, flags.default),
            forced: flag(manual.forced, flags.forced),
            hearing_impaired: flag(manual.hearing_impaired, flags.hearing_impaired),
            commentary: flag(manual.commentary, flags.commentary),
            original: flag(manual.original, flags.original),
            enabled: flag(manual.enabled, flags.enabled),
            language: self.language_decision(),
            name: self.name_decision(),
            // Set with the rules by `propose_with`.
            codec: self.track.format(),
            channels: None,
            changes: TrackChanges::default(),
            movable: Movable::default(),
        }
    }

    /// The track's own language (see `own_language_of`); unlike `language` never the guessed
    /// original language of an audio track without one.
    fn own_language(&self) -> Option<LanguageTag> {
        self.own.clone()
    }

    fn language_decision(&self) -> TextDecision {
        let in_file = language::of_track(self.track).map(|l| l.to_string());
        let (reason, source) = if self.manual.language.is_some() {
            (Some(BY_YOU.to_owned()), None)
        } else {
            match &self.corrected {
                Some(why) => (Some(why.text.clone()), why.source),
                None => (None, None),
            }
        };
        TextDecision {
            value: self.own.as_ref().map(LanguageTag::to_string),
            in_file,
            reason,
            source,
            manual: self.manual.language.is_some(),
        }
    }

    /// The name the proposal gives the track: the user's (empty: no title), else the rules'
    /// (D24), else the file's.
    fn proposed_name(&self) -> Option<String> {
        match (&self.manual.name, &self.rule_name) {
            (Some(name), _) => (!name.is_empty()).then(|| name.clone()),
            (None, Some((name, _))) => name.clone(),
            (None, None) => self.track.name.clone(),
        }
    }

    /// The name subtitles are compared by for duplicate formats (D25, D130): the proposed name,
    /// but a rule name without its `{format}` filled in.
    fn name_without_format(&self) -> Option<String> {
        match (&self.manual.name, &self.rule_name_without_format) {
            (None, Some(name)) => name.clone(),
            _ => self.proposed_name(),
        }
    }

    /// The name as typed by the user (empty: no title), else the rules' (D24), else the file's.
    fn name_decision(&self) -> TextDecision {
        let in_file = self.track.name.clone();
        match (&self.manual.name, &self.rule_name) {
            (Some(name), _) => TextDecision {
                value: (!name.is_empty()).then(|| name.clone()),
                in_file,
                reason: Some(BY_YOU.to_owned()),
                source: None,
                manual: true,
            },
            (None, Some((name, why))) => TextDecision {
                value: name.clone(),
                in_file,
                reason: Some(why.text.clone()),
                source: why.source,
                manual: false,
            },
            (None, None) => TextDecision {
                value: in_file.clone(),
                in_file,
                reason: None,
                source: None,
                manual: false,
            },
        }
    }

    /// The proposal for a kept track: the user's values, else the rules' (`automatic`, false
    /// without a profile), else the file's. `default` is `None` for kind "other"; `enabled` is
    /// `None` where the file's flag stays (`enabled_by_rules`).
    fn kept(
        &self,
        keep: &Keep,
        default: Option<Decision>,
        enabled: Option<Decision>,
        original: Option<&LanguageTag>,
        automatic: bool,
    ) -> TrackProposal {
        let flags = &self.track.flags;
        let kind = self.track.kind;
        let manual = self.manual;
        let media = automatic && matches!(kind, TrackKind::Audio | TrackKind::Subtitles);
        let (subtitle_kind, subtitle_kind_why) = self.subtitle_kind_parts();

        // Audio and subtitles are one kind at most: SDH or Commentary, for subtitles also Forced
        // (D98). The kind's flag is on, the others are off, also when the file has them.
        let (media_kind, media_why) = match (&self.subtitle_kind, &self.audio_kind) {
            (Some((kind, why)), _) => (Some(*kind), Some(why.clone())),
            (None, Some((kind, why))) => (Some(*kind), why.clone()),
            (None, None) => (None, None),
        };
        let kind_flag = |in_file: bool, flag_kind: SubtitleKind| match media_kind {
            Some(taken) if media => one_kind_flag(in_file, taken, flag_kind, media_why.as_ref()),
            _ => keep_flag(in_file),
        };
        let forced = by_you(manual.forced).unwrap_or_else(|| match kind {
            _ if !automatic => keep_flag(flags.forced),
            TrackKind::Subtitles => kind_flag(flags.forced, SubtitleKind::Forced),
            TrackKind::Audio | TrackKind::Video if flags.forced => {
                Decision::by_rule(false, Some(&Why::fixed("Forced applies to subtitles only")))
            }
            _ => keep_flag(flags.forced),
        });
        let hearing_impaired = by_you(manual.hearing_impaired)
            .unwrap_or_else(|| kind_flag(flags.hearing_impaired, SubtitleKind::Sdh));
        let commentary = by_you(manual.commentary)
            .unwrap_or_else(|| kind_flag(flags.commentary, SubtitleKind::Commentary));
        let original = by_you(manual.original).unwrap_or_else(|| {
            if !automatic {
                return keep_flag(flags.original);
            }
            let own_language = self.own_language();
            let in_original = match (original, &own_language) {
                (Some(original), Some(language)) => original.covers(language),
                _ => false,
            };
            let why = original.map(|o| {
                Why::new(
                    format!("The track is in the original language ({o})"),
                    ReasonSource::OriginalLanguage,
                )
            });
            add_flag(flags.original, in_original, why.as_ref())
        });

        TrackProposal {
            id: self.track.id,
            keep: true,
            keep_reason: keep.why.text.clone(),
            keep_source: keep.why.source,
            keep_manual: keep.manual,
            position_manual: false,
            subtitle_kind,
            subtitle_kind_reason: subtitle_kind_why.as_ref().map(|w| w.text.clone()),
            subtitle_kind_source: subtitle_kind_why.and_then(|w| w.source),
            default: default
                .unwrap_or_else(|| by_you(manual.default).unwrap_or(keep_flag(flags.default))),
            forced,
            hearing_impaired,
            commentary,
            original,
            enabled: enabled
                .unwrap_or_else(|| by_you(manual.enabled).unwrap_or(keep_flag(flags.enabled))),
            language: self.language_decision(),
            name: self.name_decision(),
            // Set with the rules by `propose_with`.
            codec: self.track.format(),
            channels: None,
            changes: TrackChanges::default(),
            movable: Movable::default(),
        }
    }
}

fn keep_flag(value: bool) -> Decision {
    Decision::by_rule(value, None)
}

/// The user's value as a decision, if they set one.
fn by_you(value: Option<bool>) -> Option<Decision> {
    value.map(|value| Decision {
        value,
        reason: Some(BY_YOU.to_owned()),
        source: None,
        manual: true,
    })
}

/// The flag of `flag_kind` (Forced, SDH, Commentary) for a track taken for `taken` (D98): on
/// for its own kind, off for the others even when the file has them, since a track is one of
/// them at most.
fn one_kind_flag(
    in_file: bool,
    taken: SubtitleKind,
    flag_kind: SubtitleKind,
    why: Option<&Why>,
) -> Decision {
    if taken == flag_kind {
        add_flag(in_file, true, why)
    } else if in_file {
        let why = Why::fixed(format!(
            "Taken for {}: a track is only one of Forced, SDH and Commentary",
            taken.label()
        ));
        Decision::by_rule(false, Some(&why))
    } else {
        keep_flag(false)
    }
}

/// A flag the rules may set but never take away: a flag set in the file stays.
fn add_flag(in_file: bool, suggested: bool, why: Option<&Why>) -> Decision {
    if !in_file && suggested {
        Decision::by_rule(true, why)
    } else {
        keep_flag(in_file)
    }
}

/// A track's own language: the user's, else the file's (as the language it counts as, D158),
/// else for audio and subtitles without one the language a word in the title names (language
/// correction, D25); with the reason when it is not the user's or the file's own code.
fn own_language_of(
    track: &Track,
    manual: &TrackEdits,
    rules: &RuleSet,
) -> (Option<LanguageTag>, Option<Why>) {
    if let Some(language) = manual.language.clone() {
        return (Some(language), None);
    }
    if let Some(language) = language::of_track(track) {
        return match language.mapped(&rules.language_mappings) {
            Some(found) => (
                Some(found.tag),
                Some(Why::new(
                    format!("{} counts as {}", found.code, found.language),
                    ReasonSource::LanguageMapping,
                )),
            ),
            None => (Some(language), None),
        };
    }
    if !matches!(track.kind, TrackKind::Audio | TrackKind::Subtitles) {
        return (None, None);
    }
    let title = track.name.as_deref().unwrap_or("");
    rules
        .language_corrections
        .iter()
        .find_map(|c| {
            rules::find_keyword(title, &c.keywords).map(|k| {
                (
                    Some(c.language.clone()),
                    Some(Why::new(
                        format!("Title contains \"{k}\""),
                        ReasonSource::LanguageCorrection,
                    )),
                )
            })
        })
        .unwrap_or((None, None))
}

/// The name the rules give a track (D24), with the reason; `None` when the file's name stays.
/// The language is the track's own (the user's, else the file's), never a guessed one.
/// `{format}` of a subtitle is its format from `formats` (D130), else mkvmerge's codec name;
/// without `formats` it stays as it is. `{language}` shows a region only when `naming` says so
/// (D179); `several` are the languages the file has in more than one region, by track kind.
fn name_by_rules(
    info: &Info<'_>,
    naming: &Naming,
    several: &[(TrackKind, LanguageTag)],
    formats: Option<&SubtitleDuplicates>,
    file_name: &str,
) -> Option<(Option<String>, Why)> {
    let track = info.track;
    let language = info
        .own_language()
        .map(|l| {
            let needed = several.contains(&(track.kind, l.without_region()));
            l.display_name_with(naming.shows_region(&l, needed))
        })
        .unwrap_or_default();
    let source = match track.kind {
        TrackKind::Video => ReasonSource::VideoName,
        TrackKind::Audio => ReasonSource::AudioNames,
        _ => ReasonSource::SubtitleNames,
    };
    let template = |template: &str, values: &[(&str, &str)]| {
        Some((
            fill(template, values),
            Why::new(format!("Template \"{template}\""), source),
        ))
    };
    match track.kind {
        TrackKind::Video => match &naming.video {
            VideoNaming::FileName => Some((
                fill(file_name, &[]),
                Why::new("The file name", ReasonSource::VideoName),
            )),
            VideoNaming::Template(t) => template(t, &[("{language}", &language)]),
            VideoNaming::Keep => None,
        },
        TrackKind::Audio => {
            // One kind at most (D98).
            let kind = match &info.audio_kind {
                Some((SubtitleKind::Sdh, _)) => "SDH",
                Some((SubtitleKind::Commentary, _)) => "Commentary",
                _ => "",
            };
            // `{codec}` in the audio template: the audio list (D92).
            let codec = naming.codec_label(TrackKind::Audio, &track.format());
            let channels = track
                .channels
                .map(|n| naming.channels_label(n))
                .unwrap_or_default();
            template(
                &naming.audio,
                &[
                    ("{language}", &language),
                    ("{type}", kind),
                    ("{codec}", &codec),
                    ("{channels}", &channels),
                ],
            )
        }
        TrackKind::Subtitles => {
            let (kind, _) = info.subtitle_kind.as_ref()?;
            let format = formats.map_or_else(
                || "{format}".to_owned(),
                |formats| formats.format_name(&track.codec),
            );
            template(
                naming.subtitles.for_kind(*kind),
                &[("{language}", &language), ("{format}", &format)],
            )
        }
        TrackKind::Other => None,
    }
}

/// Fills the placeholders of `template` and tidies the spaces; `None` when nothing is left.
fn fill(template: &str, values: &[(&str, &str)]) -> Option<String> {
    let mut name = template.to_owned();
    for (placeholder, value) in values {
        name = name.replace(placeholder, value);
    }
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    (!name.is_empty()).then_some(name)
}

/// The language of the first audio track with the Original flag.
fn original_language(tracks: &[Track]) -> (Option<LanguageTag>, String) {
    let flagged = tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Audio && t.flags.original);
    for track in flagged {
        if let Some(language) = language::of_track(track) {
            let reason = format!("Original flag of audio track {}", track.id);
            return (Some(language), reason);
        }
    }
    (
        None,
        "No audio track with a language has the Original flag".to_owned(),
    )
}

fn choose_profile<'r>(
    rules: &'r RuleSet,
    original: Option<&LanguageTag>,
) -> (Option<&'r Profile>, String) {
    if let Some(original) = original
        && let Some(profile) = rules
            .profiles
            .iter()
            .find(|p| p.original_languages.iter().any(|l| l.covers(original)))
    {
        let reason = format!("{} applies to original language {original}", profile.name);
        return (Some(profile), reason);
    }
    match rules
        .profiles
        .iter()
        .find(|p| p.original_languages.is_empty())
    {
        Some(profile) => {
            let reason = match original {
                Some(original) => format!(
                    "No profile names original language {original}; {} applies to all others",
                    profile.name
                ),
                None => format!(
                    "The original language is unknown; {} applies to all others",
                    profile.name
                ),
            };
            (Some(profile), reason)
        }
        None => (
            None,
            "No profile applies; the tracks stay as they are".to_owned(),
        ),
    }
}

/// The kind of a subtitle. A flag the user set decides; one they cleared rules out that kind
/// (its flag, keyword and, for Forced, the cue count no longer count).
fn subtitle_kind(
    track: &Track,
    keywords: &Keywords,
    cue_hint: Option<&String>,
    manual: &TrackEdits,
) -> (SubtitleKind, Why) {
    let title = track.name.as_deref().unwrap_or("");
    let keyword = |list: &[String]| {
        rules::find_keyword(title, list).map(|k| {
            Why::new(
                format!("Title contains \"{k}\""),
                ReasonSource::SubtitleKeywords,
            )
        })
    };
    match manual.forced {
        Some(true) => return (SubtitleKind::Forced, Why::fixed(BY_YOU)),
        Some(false) => {}
        None => {
            if track.flags.forced {
                return (
                    SubtitleKind::Forced,
                    Why::fixed("Forced flag set in the file"),
                );
            }
            if let Some(why) = keyword(&keywords.forced) {
                return (SubtitleKind::Forced, why);
            }
            if let Some(reason) = cue_hint {
                return (
                    SubtitleKind::Forced,
                    Why::new(reason.clone(), ReasonSource::ForcedByCues),
                );
            }
        }
    }
    match manual.hearing_impaired {
        Some(true) => return (SubtitleKind::Sdh, Why::fixed(BY_YOU)),
        Some(false) => {}
        None => {
            if track.flags.hearing_impaired {
                return (
                    SubtitleKind::Sdh,
                    Why::fixed("Hearing-impaired flag set in the file"),
                );
            }
            if let Some(why) = keyword(&keywords.sdh) {
                return (SubtitleKind::Sdh, why);
            }
        }
    }
    match manual.commentary {
        Some(true) => return (SubtitleKind::Commentary, Why::fixed(BY_YOU)),
        Some(false) => {}
        None => {
            if track.flags.commentary {
                return (
                    SubtitleKind::Commentary,
                    Why::fixed("Commentary flag set in the file"),
                );
            }
            if let Some(why) = keyword(&keywords.commentary) {
                return (SubtitleKind::Commentary, why);
            }
        }
    }
    // No keyword matched: the keywords are where to add one.
    (
        SubtitleKind::Full,
        Why::new(
            "No forced, SDH or commentary hint",
            ReasonSource::SubtitleKeywords,
        ),
    )
}

/// The kind of an audio track (D98): SDH, else Commentary, else Full (the main sound), in the
/// order of the subtitle kinds. A flag the user set decides; one they cleared rules that kind out.
fn audio_kind(
    track: &Track,
    sdh_hint: Option<&Why>,
    commentary_hint: Option<&Why>,
    manual: &TrackEdits,
) -> (SubtitleKind, Option<Why>) {
    let sdh = match manual.hearing_impaired {
        Some(set) => set.then(|| Why::fixed(BY_YOU)),
        None if track.flags.hearing_impaired => {
            Some(Why::fixed("Hearing-impaired flag set in the file"))
        }
        None => sdh_hint.cloned(),
    };
    if let Some(why) = sdh {
        return (SubtitleKind::Sdh, Some(why));
    }
    let commentary = match manual.commentary {
        Some(set) => set.then(|| Why::fixed(BY_YOU)),
        None => commentary_hint.cloned(),
    };
    match commentary {
        Some(why) => (SubtitleKind::Commentary, Some(why)),
        None => (SubtitleKind::Full, None),
    }
}

/// What the rules make of a subtitle title alone: kind and reason (MVP 3d-2, the test field of
/// the rule editor).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TitleKind {
    pub kind: SubtitleKind,
    pub reason: String,
}

/// The kind a subtitle with this title gets from `keywords`, by the same rule as in proposals
/// ([`subtitle_kind`]): for a subtitle without flags, cue hint or change by hand, so only the
/// title counts.
pub fn explain_subtitle_title(title: &str, keywords: &Keywords) -> TitleKind {
    let track = sample_track(0, TrackKind::Subtitles, "", None, Some(title), None);
    let (kind, why) = subtitle_kind(&track, keywords, None, &TrackEdits::default());
    TitleKind {
        kind,
        reason: why.text,
    }
}

/// A track as mkvmerge would report it, without flags (enabled, as Matroska assumes).
fn sample_track(
    id: u32,
    kind: TrackKind,
    codec: &str,
    language: Option<&str>,
    name: Option<&str>,
    channels: Option<u32>,
) -> Track {
    Track {
        id,
        kind,
        codec: codec.to_owned(),
        language: None,
        language_ietf: language.map(str::to_owned),
        name: name.map(str::to_owned),
        channels,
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

/// One track of the name preview: what it is, and the name the rules give it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NamePreview {
    /// E.g. "Audio · German · AC-3 · 6 ch".
    pub track: String,
    /// `None`: the track gets no name.
    pub name: Option<String>,
}

/// The example file of the name preview, without extension.
const PREVIEW_FILE: &str = "Example Movie (2020)";

/// The names `naming` gives the tracks of a small example file (MVP 3d-3, the preview of the
/// rule editor): one video, three audio and five subtitle tracks, one of them in PGS for
/// `{format}` (D130). Made by [`propose_with`] like every proposal, with the default rules for
/// everything but the names and the subtitle `formats`; the kinds of the subtitles come from
/// flags, so the keywords do not matter here.
pub fn preview_track_names(naming: &Naming, formats: &SubtitleDuplicates) -> Vec<NamePreview> {
    let srt = "SubRip/SRT";
    let mut tracks = vec![
        sample_track(
            0,
            TrackKind::Video,
            "AVC/H.264/MPEG-4p10",
            Some("en"),
            Some("Example.Movie.2020.1080p"),
            None,
        ),
        sample_track(
            1,
            TrackKind::Audio,
            "AC-3",
            Some("de"),
            Some("Deutsch"),
            Some(6),
        ),
        sample_track(
            2,
            TrackKind::Audio,
            "E-AC-3",
            Some("en"),
            Some("English"),
            Some(8),
        ),
        sample_track(
            3,
            TrackKind::Audio,
            "AAC",
            Some("en"),
            Some("Comments"),
            Some(2),
        ),
        sample_track(4, TrackKind::Subtitles, srt, Some("de"), None, None),
        sample_track(5, TrackKind::Subtitles, srt, Some("de"), None, None),
        sample_track(6, TrackKind::Subtitles, "HDMV PGS", Some("de"), None, None),
        // With a region, so the preview shows what "Region only when needed" does (D179).
        sample_track(7, TrackKind::Subtitles, srt, Some("en-US"), None, None),
        sample_track(8, TrackKind::Subtitles, srt, Some("en-US"), None, None),
    ];
    tracks[2].flags.original = true;
    tracks[3].flags.commentary = true;
    tracks[4].flags.forced = true;
    tracks[7].flags.hearing_impaired = true;
    tracks[8].flags.commentary = true;
    let rules = RuleSet {
        naming: naming.clone(),
        subtitle_duplicates: formats.clone(),
        ..RuleSet::default()
    };
    let proposal = propose_with(&tracks, &rules, None, &FileEdits::default(), PREVIEW_FILE);
    tracks
        .iter()
        .filter_map(|track| {
            let proposed = proposal.tracks.iter().find(|t| t.id == track.id)?;
            Some(NamePreview {
                track: describe_sample(track, proposed, formats),
                name: proposed.name.value.clone(),
            })
        })
        .collect()
}

/// The languages that tracks of one kind have in more than one region (D179): `en` for audio
/// when one audio track is `en-US` and another `en-GB`. A track without a region does not count.
/// Each language is given without its region.
fn several_regions<'a>(
    languages: impl IntoIterator<Item = (TrackKind, &'a LanguageTag)>,
) -> Vec<(TrackKind, LanguageTag)> {
    let mut regions: Vec<(TrackKind, LanguageTag, &'a str)> = Vec::new();
    for (kind, tag) in languages {
        let Some(region) = tag.region() else {
            continue;
        };
        let entry = (kind, tag.without_region(), region);
        if !regions.contains(&entry) {
            regions.push(entry);
        }
    }
    let mut several: Vec<(TrackKind, LanguageTag)> = Vec::new();
    for (kind, base, _) in &regions {
        let count = regions
            .iter()
            .filter(|(k, b, _)| k == kind && b == base)
            .count();
        let entry = (*kind, base.clone());
        if count > 1 && !several.contains(&entry) {
            several.push(entry);
        }
    }
    several
}

/// Why a language code gets the name it has in [`preview_language_names`] (D179).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum LanguageNameReason {
    /// No region (a script such as `zh-Hant`): the name keeps the code's other parts.
    NoRegion,
    /// The region goes, unless a file has the language in another region too.
    RegionLeftOut,
    /// The language is listed under "Always show the region for".
    Listed,
    /// "Region only when needed" is off: every region shows.
    SwitchedOff,
}

/// One language code of the files in the list, with the name `{language}` gives it (D179).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LanguageNamePreview {
    /// `en-US`, `zh-Hant`.
    pub code: String,
    /// The name in a file without another region of the language: "English", "Chinese (Hant)".
    pub name: String,
    pub reason: LanguageNameReason,
    /// Files with a track in this language.
    pub files: u32,
    /// Of those, files where the region still shows because a track of the same kind has the
    /// language in another region (only with `RegionLeftOut`).
    pub region_kept_in: u32,
}

/// The language codes with more than a language (`en-US`, `zh-Hant`) of the analysed files, each
/// with the name `naming` gives it, sorted by code (D179, the preview of the rule editor). A file
/// is its tracks with its proposal, whose languages (the user's, mapped or corrected) count.
pub fn preview_language_names<'a>(
    naming: &Naming,
    files: impl IntoIterator<Item = (&'a [Track], &'a Proposal)>,
) -> Vec<LanguageNamePreview> {
    let mut rows: Vec<LanguageNamePreview> = Vec::new();
    for (tracks, proposal) in files {
        let languages: Vec<(TrackKind, LanguageTag)> = proposal
            .tracks
            .iter()
            .filter_map(|p| {
                let kind = tracks.iter().find(|t| t.id == p.id)?.kind;
                let tag = LanguageTag::parse(p.language.value.as_deref()?)?;
                Some((kind, tag))
            })
            .collect();
        let several = several_regions(languages.iter().map(|(k, t)| (*k, t)));
        let mut counted: Vec<&LanguageTag> = Vec::new();
        for (_, tag) in &languages {
            if tag.as_str() == tag.primary() || counted.contains(&tag) {
                continue;
            }
            counted.push(tag);
            let kept_here = languages
                .iter()
                .any(|(kind, t)| t == tag && several.contains(&(*kind, tag.without_region())));
            let at = match rows.iter().position(|r| r.code == tag.as_str()) {
                Some(at) => at,
                None => {
                    let reason = if tag.region().is_none() {
                        LanguageNameReason::NoRegion
                    } else if !naming.regions_only_when_needed {
                        LanguageNameReason::SwitchedOff
                    } else if naming.shows_region(tag, false) {
                        LanguageNameReason::Listed
                    } else {
                        LanguageNameReason::RegionLeftOut
                    };
                    rows.push(LanguageNamePreview {
                        code: tag.to_string(),
                        name: tag.display_name_with(naming.shows_region(tag, false)),
                        reason,
                        files: 0,
                        region_kept_in: 0,
                    });
                    rows.len() - 1
                }
            };
            let row = &mut rows[at];
            row.files += 1;
            if kept_here && row.reason == LanguageNameReason::RegionLeftOut {
                row.region_kept_in += 1;
            }
        }
    }
    rows.sort_by(|a, b| a.code.cmp(&b.code));
    rows
}

/// "Video · English", "Audio · German · AC-3 · 6 ch", "Subtitles · English · SDH · SRT".
fn describe_sample(
    track: &Track,
    proposed: &TrackProposal,
    formats: &SubtitleDuplicates,
) -> String {
    let mut parts: Vec<String> = vec![
        match track.kind {
            TrackKind::Video => "Video",
            TrackKind::Audio => "Audio",
            TrackKind::Subtitles => "Subtitles",
            TrackKind::Other => "Other",
        }
        .to_owned(),
    ];
    parts.extend(language::of_track(track).map(|l| l.display_name()));
    if track.kind == TrackKind::Audio {
        parts.push(track.format());
        parts.extend(track.channels.map(|n| format!("{n} ch")));
        if track.flags.commentary {
            parts.push("commentary flag".to_owned());
        }
    }
    if let Some(kind) = proposed.subtitle_kind {
        parts.push(kind.label().to_owned());
        parts.push(formats.format_name(&track.codec));
    }
    parts.join(" · ")
}

// --- Forced by cue count ---------------------------------------------------------------------
// Kept in two small functions so that comparing across formats later (e.g. SRT with PGS/2) only
// changes `cue_value` and `cue_group`.

/// The value a subtitle is compared by. For now its entry count as is: formats are not mixed
/// (see `cue_group`), because PGS stores about two packets per line (show and clear).
fn cue_value(track: &Track) -> Option<u32> {
    track.cues
}

/// Which subtitles are compared with each other: same language (the user's, else the file's) and
/// same codec. A subtitle without a language is not compared.
fn cue_group(track: &Track, edits: &FileEdits, rules: &RuleSet) -> Option<(LanguageTag, String)> {
    let no_edits = TrackEdits::default();
    let manual = edits.track(track.id).unwrap_or(&no_edits);
    let language = own_language_of(track, manual, rules).0?;
    Some((language, track.codec.clone()))
}

fn cue_text(track: &Track, value: u32) -> String {
    let tilde = if track.cues_estimated { "~" } else { "" };
    format!("{tilde}{value}")
}

/// Subtitles with far fewer entries than the longest one of their group, with the reason.
fn forced_by_cues(tracks: &[Track], rules: &RuleSet, edits: &FileEdits) -> HashMap<u32, String> {
    let rule = rules.forced_by_cues;
    if !rule.enabled {
        return HashMap::new();
    }
    let subtitles: Vec<(&Track, (LanguageTag, String), u32)> = tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Subtitles)
        .filter_map(|t| Some((t, cue_group(t, edits, rules)?, cue_value(t)?)))
        .collect();
    let mut hints = HashMap::new();
    for (track, group, value) in &subtitles {
        let longest = subtitles
            .iter()
            .filter(|(_, g, _)| g == group)
            .max_by_key(|(t, _, v)| (*v, std::cmp::Reverse(t.id)));
        let Some((reference, _, reference_value)) = longest else {
            continue;
        };
        let few =
            u64::from(*value) * 100 < u64::from(*reference_value) * u64::from(rule.max_percent);
        if reference.id != track.id && *reference_value >= rule.min_reference && few {
            hints.insert(
                track.id,
                format!(
                    "{} vs. {} cues in the longest {} {} subtitle (track {})",
                    cue_text(track, *value),
                    cue_text(reference, *reference_value),
                    group.0,
                    group.1,
                    reference.id
                ),
            );
        }
    }
    hints
}

// --- Slots, keeping, defaults ----------------------------------------------------------------

fn resolve<'a>(
    language: &'a LanguageRef,
    original: Option<&'a LanguageTag>,
) -> Option<&'a LanguageTag> {
    match language {
        LanguageRef::Code(tag) => Some(tag),
        LanguageRef::Original => original,
    }
}

fn slot_language(language: &LanguageRef, original: Option<&LanguageTag>) -> String {
    match (language, original) {
        (LanguageRef::Code(tag), _) => tag.to_string(),
        (LanguageRef::Original, Some(original)) => format!("original language ({original})"),
        (LanguageRef::Original, None) => "original language".to_owned(),
    }
}

fn audio_slot(
    profile: &Profile,
    info: &Info<'_>,
    original: Option<&LanguageTag>,
) -> Option<(usize, bool, String)> {
    let language = info.language.as_ref()?;
    profile.audio.iter().enumerate().find_map(|(i, slot)| {
        resolve(&slot.language, original)
            .is_some_and(|l| l.covers(language))
            .then(|| {
                (
                    i,
                    slot.default,
                    format!("audio {}", slot_language(&slot.language, original)),
                )
            })
    })
}

fn subtitle_slot(
    profile: &Profile,
    info: &Info<'_>,
    original: Option<&LanguageTag>,
) -> Option<(usize, bool, String)> {
    let language = info.language.as_ref()?;
    let (kind, _) = info.subtitle_kind.as_ref()?;
    profile.subtitles.iter().enumerate().find_map(|(i, slot)| {
        (slot.kind == *kind
            && resolve(&slot.language, original).is_some_and(|l| l.covers(language)))
        .then(|| {
            let label = format!(
                "{} {}",
                kind.label(),
                slot_language(&slot.language, original)
            );
            (i, slot.default, label)
        })
    })
}

/// What the track is, for a removal reason: "audio fr", "Full fr", "subtitles without language".
/// A slot's switches (D139): whether it is on, and what a met condition does. Slots that do not
/// exist count as on and removing, as before D139.
fn slot_switches(profile: &Profile, kind: TrackKind, index: usize) -> (bool, WhenMet) {
    let switches = match kind {
        TrackKind::Audio => profile.audio.get(index).map(|s| (s.enabled, s.when_met)),
        TrackKind::Subtitles => profile
            .subtitles
            .get(index)
            .map(|s| (s.enabled, s.when_met)),
        TrackKind::Video | TrackKind::Other => None,
    };
    switches.unwrap_or((true, WhenMet::Remove))
}

/// Why a track the rules would switch off stays on: the user made it the default or switched it
/// on (D138, D139).
fn switched_on_by_you(info: &Info<'_>) -> Option<&'static str> {
    if info.manual.default == Some(true) {
        Some("you made it the default")
    } else if info.manual.enabled == Some(true) {
        Some("you switched it on")
    } else {
        None
    }
}

fn describe(info: &Info<'_>) -> String {
    let language = info.language.as_ref().map(LanguageTag::to_string);
    match (info.track.kind, &info.subtitle_kind, language) {
        (TrackKind::Subtitles, Some((kind, _)), Some(language)) => {
            format!("{} {language}", kind.label())
        }
        (TrackKind::Subtitles, _, None) => "subtitles without language".to_owned(),
        (_, _, Some(language)) => format!("audio {language}"),
        (_, _, None) => "audio without language".to_owned(),
    }
}

/// Per track: kept or not, and why ("Kept: …" / "Removed: …"). The user's choice wins; then
/// subtitles for a dub go, then slots decide, then duplicate formats go (D25), then the slots'
/// conditions (D137, with "Only without Full" of D129 among them).
/// `source` is the profile's link (D54), `None` only if it is not in `rules`.
fn decide_keep(
    infos: &[Info<'_>],
    profile: &Profile,
    source: Option<ReasonSource>,
    rules: &RuleSet,
    original: Option<&LanguageTag>,
) -> Vec<Keep> {
    let by_profile = |text: String| Why { text, source };
    let unlisted = rules.unlisted;
    let mut keep: Vec<Keep> = infos
        .iter()
        .map(|info| {
            if let Some(keep) = info.manual.keep {
                return Keep::by_you(keep);
            }
            if info.track.kind == TrackKind::Subtitles {
                let title = info.track.name.as_deref().unwrap_or("");
                if let Some(k) = rules::find_keyword(title, &rules.subtitle_duplicates.dub_keywords)
                {
                    return Keep::rule(
                        false,
                        Why::new(
                            format!("Removed: title contains \"{k}\""),
                            ReasonSource::DubSubtitles,
                        ),
                    );
                }
            }
            match (info.track.kind, &info.slot) {
                (TrackKind::Video, _) => {
                    Keep::rule(true, Why::fixed("Kept: video tracks are always kept"))
                }
                (TrackKind::Other, _) => Keep::rule(
                    true,
                    Why::fixed("Kept: not a video, audio or subtitle track"),
                ),
                (kind, Some((i, _, label))) => {
                    let slot = format!("slot {} of {} ({label})", i + 1, profile.name);
                    // A switched-off slot keeps its tracks off (D139), unless the user switched
                    // one on or made it the default.
                    if slot_switches(profile, kind, *i).0 {
                        Keep::rule(true, by_profile(format!("Kept: {slot}")))
                    } else if let Some(why) = switched_on_by_you(info) {
                        Keep::rule(
                            true,
                            by_profile(format!("Kept: {slot} is switched off, but {why}")),
                        )
                    } else {
                        Keep::disabled(by_profile(format!("Disabled: {slot} is switched off")))
                    }
                }
                (_, None) if unlisted == Unlisted::Remove => Keep::rule(
                    false,
                    by_profile(format!(
                        "Removed: no slot of {} takes {}",
                        profile.name,
                        describe(info)
                    )),
                ),
                // Switched off (D138), unless the user switched it on or made it the default.
                (_, None) if unlisted == Unlisted::Disable => match switched_on_by_you(info) {
                    None => Keep::disabled(by_profile(format!(
                        "Disabled: no slot of {} takes {}",
                        profile.name,
                        describe(info)
                    ))),
                    Some(why) => Keep::rule(
                        true,
                        by_profile(format!(
                            "Kept: no slot of {} takes {}, but {why}",
                            profile.name,
                            describe(info)
                        )),
                    ),
                },
                // Kept by the switch for tracks no slot takes, which sits with all profiles.
                (_, None) => Keep::rule(
                    true,
                    Why::new(
                        format!(
                            "Kept: no slot of {} takes {}, but unlisted tracks are not removed",
                            profile.name,
                            describe(info)
                        ),
                        ReasonSource::Profiles,
                    ),
                ),
            }
        })
        .collect();

    remove_duplicate_formats(infos, &mut keep, &rules.subtitle_duplicates);
    keep_best_audio(infos, &mut keep, profile, source);
    apply_slot_conditions(infos, &mut keep, profile, source, original);

    // Never remove every audio track by rule: keep the best one the user left to the rules (most
    // channels, then file order). Removing all of them by hand stays possible.
    let audio: Vec<usize> = (0..infos.len())
        .filter(|&i| infos[i].track.kind == TrackKind::Audio)
        .collect();
    if audio.iter().all(|&i| !keep[i].keep) {
        let best = audio
            .iter()
            .copied()
            .filter(|&i| !keep[i].manual)
            .max_by_key(|&i| (audio_score(infos[i].track), std::cmp::Reverse(i)));
        if let Some(best) = best {
            keep[best] = Keep::rule(
                true,
                by_profile(format!(
                    "Kept: no slot of {} takes {}, but otherwise no audio track would remain",
                    profile.name,
                    describe(&infos[best])
                )),
            );
        }
    }
    // Nor switch every audio track off (D138, D139): the best one the rules disabled stays on.
    if audio.iter().any(|&i| keep[i].disable) && !audio.iter().any(|&i| keep[i].plays()) {
        let best = audio
            .iter()
            .copied()
            .filter(|&i| keep[i].disable)
            .max_by_key(|&i| (audio_score(infos[i].track), std::cmp::Reverse(i)));
        if let Some(best) = best {
            keep[best] = Keep::rule(
                true,
                by_profile(format!(
                    "Kept: {} would be switched off, but otherwise no audio track would play",
                    describe(&infos[best])
                )),
            );
        }
    }
    keep
}

/// The slots' conditions (D137): a track the rules keep on a slot with conditions goes when the
/// file keeps a track one of them names, or is switched off when the slot says so (D139);
/// otherwise its reason lists what is not kept. All conditions look at what is kept before any
/// of them applies, so the order of the slots does not matter: with "en only without de" and
/// "en SDH only without en Full", both English tracks go when de is kept. A track counts when it
/// is kept, by the rules or by hand, or is a subtitle file the user added (which stays anyway);
/// not when the rules switched it off (D138, D139), never the track itself or one on the same
/// slot. Audio commentary does not count. A condition on the original language is skipped while
/// that is unknown. Tracks the user kept by hand are left alone.
fn apply_slot_conditions(
    infos: &[Info<'_>],
    keep: &mut [Keep],
    profile: &Profile,
    source: Option<ReasonSource>,
    original: Option<&LanguageTag>,
) {
    let counts: Vec<bool> = infos
        .iter()
        .zip(keep.iter())
        .map(|(info, k)| k.plays() || !info.track.is_own())
        .collect();
    for (i, info) in infos.iter().enumerate() {
        if !keep[i].keep || keep[i].manual {
            continue;
        }
        let Some((slot_index, _, label)) = &info.slot else {
            continue;
        };
        // The conditions as (language, kind of subtitle; `None` for audio).
        let conditions: Vec<(LanguageRef, Option<ConditionKind>)> = match info.track.kind {
            TrackKind::Audio => match profile.audio.get(*slot_index) {
                Some(slot) => slot
                    .conditions
                    .iter()
                    .map(|c| (c.language.resolve(&slot.language), None))
                    .collect(),
                None => continue,
            },
            TrackKind::Subtitles => match profile.subtitles.get(*slot_index) {
                Some(slot) => slot
                    .conditions
                    .iter()
                    .map(|c| (c.language.resolve(&slot.language), Some(c.kind)))
                    .collect(),
                None => continue,
            },
            TrackKind::Video | TrackKind::Other => continue,
        };
        let slot_text = format!("slot {} of {}", slot_index + 1, profile.name);
        let mut not_kept: Vec<String> = Vec::new();
        let mut removed: Option<Keep> = None;
        for (language, kind) in &conditions {
            let Some(covered) = resolve(language, original) else {
                continue;
            };
            let found = (0..infos.len()).find(|&j| {
                let other = &infos[j];
                j != i
                    && counts[j]
                    && other.track.kind == info.track.kind
                    && other.slot.as_ref().map(|s| s.0) != Some(*slot_index)
                    && other.language.as_ref().is_some_and(|l| covered.covers(l))
                    && match kind {
                        Some(kind) => other
                            .subtitle_kind
                            .as_ref()
                            .is_some_and(|(k, _)| kind.matches(*k)),
                        None => !other.is_commentary(),
                    }
            });
            let named = slot_language(language, original);
            if let Some(j) = found {
                let other = &infos[j];
                let what = match &other.subtitle_kind {
                    Some((k, _)) => k.label(),
                    None => "audio",
                };
                let language = other
                    .language
                    .as_ref()
                    .map(LanguageTag::to_string)
                    .unwrap_or_default();
                let cause = format!(
                    "{what} {language} (track {}) is kept; {slot_text} takes {label} only \
                     without it",
                    other.track.id
                );
                let why = |text: String| Why { text, source };
                removed = Some(
                    match slot_switches(profile, info.track.kind, *slot_index).1 {
                        WhenMet::Remove => Keep::rule(false, why(format!("Removed: {cause}"))),
                        // Switched off instead (D139), unless the user switched it on.
                        WhenMet::Disable => match switched_on_by_you(info) {
                            None => Keep::disabled(why(format!("Disabled: {cause}"))),
                            Some(by_you) => {
                                Keep::rule(true, why(format!("Kept: {cause}, but {by_you}")))
                            }
                        },
                    },
                );
                break;
            }
            not_kept.push(match kind {
                Some(kind) => format!("no {} {named} is kept", kind.label()),
                None => format!("no audio {named} is kept"),
            });
        }
        if let Some(removed) = removed {
            keep[i] = removed;
        } else if !not_kept.is_empty() && !keep[i].disable {
            // A switched-off slot's track keeps saying so (D139).
            keep[i] = Keep::rule(
                true,
                Why {
                    text: format!("Kept: {slot_text} ({label}), {}", not_kept.join(", ")),
                    source,
                },
            );
        }
    }
}

/// Of the subtitles the rules keep with the same proposed name and language, only one stays: the
/// best format by priority, else the first in the file (D25). Tracks the user kept by hand are
/// left alone. Tracks the rules switched off are compared among themselves (D139 addendum).
fn remove_duplicate_formats(infos: &[Info<'_>], keep: &mut [Keep], rules: &SubtitleDuplicates) {
    type Key = (Option<String>, Option<LanguageTag>, bool);
    let mut groups: Vec<(Key, Vec<usize>)> = Vec::new();
    for (i, info) in infos.iter().enumerate() {
        if info.track.kind != TrackKind::Subtitles || !keep[i].keep || keep[i].manual {
            continue;
        }
        // A track the rules switched off never pushes out one that plays (D138), so the two
        // never share a group.
        let key = (
            info.name_without_format(),
            info.own_language(),
            keep[i].disable,
        );
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, members)) => members.push(i),
            None => groups.push((key, vec![i])),
        }
    }
    for (_, members) in groups {
        let best = members
            .iter()
            .copied()
            .min_by_key(|&i| (rules.rank(&infos[i].track.codec).unwrap_or(usize::MAX), i));
        let Some(best) = best else {
            continue;
        };
        let best_id = infos[best].track.id;
        let best_rank = rules.rank(&infos[best].track.codec);
        for i in members.into_iter().filter(|&i| i != best) {
            let reason = if rules.rank(&infos[i].track.codec) == best_rank {
                format!(
                    "Removed: track {best_id} has the same name, language and format and comes first"
                )
            } else {
                format!(
                    "Removed: track {best_id} has the same name and language in a preferred format ({})",
                    rules.format_name(&infos[best].track.codec)
                )
            };
            keep[i] = Keep::rule(false, Why::new(reason, ReasonSource::SubtitleFormats));
        }
    }
}

/// "Best only" on an audio slot (D181): of the slot's main audio tracks (not commentary, not
/// SDH) the rules keep, a track goes when another one is a better copy of the same sound (see
/// `better_copy`). Tracks the user kept by hand are left alone; tracks the rules switched off are
/// compared among themselves.
fn keep_best_audio(
    infos: &[Info<'_>],
    keep: &mut [Keep],
    profile: &Profile,
    source: Option<ReasonSource>,
) {
    type Key = (usize, bool, String);
    let mut groups: Vec<(Key, Vec<usize>)> = Vec::new();
    for (i, info) in infos.iter().enumerate() {
        let Some((slot, _, _)) = &info.slot else {
            continue;
        };
        let best_only = profile.audio.get(*slot).is_some_and(|s| s.best_only);
        let main = matches!(info.audio_kind, Some((SubtitleKind::Full, _)));
        if info.track.kind != TrackKind::Audio
            || !best_only
            || !main
            || !keep[i].keep
            || keep[i].manual
        {
            continue;
        }
        let key = (
            *slot,
            keep[i].disable,
            sound_title(info.track.name.as_deref()),
        );
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, members)) => members.push(i),
            None => groups.push((key, vec![i])),
        }
    }
    for ((slot, _, _), members) in groups {
        let label = infos[members[0]]
            .slot
            .as_ref()
            .map_or(String::new(), |(_, _, label)| label.clone());
        let goes: Vec<(usize, usize)> = members
            .iter()
            .filter_map(|&b| {
                members
                    .iter()
                    .copied()
                    .filter(|&a| better_copy(&infos[a], &infos[b]))
                    .max_by_key(|&a| {
                        let t = infos[a].track;
                        (audio_quality(t), t.channels, std::cmp::Reverse(a))
                    })
                    .map(|a| (b, a))
            })
            .collect();
        for (b, a) in goes {
            let better = infos[a].track;
            let channels = better
                .channels
                .map_or(String::new(), |n| format!(", {n} channels"));
            keep[b] = Keep::rule(
                false,
                Why {
                    text: format!(
                        "Removed: track {} ({}{channels}) is a better copy of the same sound; slot {} of {} ({label}) keeps the best only",
                        better.id,
                        better.format(),
                        slot + 1,
                        profile.name
                    ),
                    source,
                },
            );
        }
    }
}

/// Whether `a` is a better copy of the sound of `b` (D181): at least as good a format
/// (`audio_quality`) and at least as many channels; stereo and mono only give way to the same
/// count, since a 2.0 track next to a 5.1 one may be the original mix. With the same format and
/// channels the first in the file stays. Without a channel count nothing is compared.
fn better_copy(a: &Info<'_>, b: &Info<'_>) -> bool {
    let (Some(ca), Some(cb)) = (a.track.channels, b.track.channels) else {
        return false;
    };
    let (qa, qb) = (audio_quality(a.track), audio_quality(b.track));
    if a.index == b.index || qa < qb || ca < cb || (ca != cb && cb < 6) {
        return false;
    }
    qa > qb || ca > cb || a.index < b.index
}

/// How good an audio format is for "Best only" (D181), higher is better: lossless first, then
/// object-based (Atmos, DTS:X), then the codec's step.
fn audio_quality(track: &Track) -> (bool, bool, u8) {
    let format = track.format().to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| format.contains(w));
    let lossless = has(&[
        "truehd",
        "dts-hd master",
        "dts-hd ma",
        "flac",
        "pcm",
        "alac",
    ]);
    let object = has(&["atmos", "dts:x"]);
    let step = if lossless {
        7
    } else if has(&["dts-hd high", "dts-hd hra"]) {
        6
    } else if has(&["dts"]) {
        5
    } else if has(&["e-ac-3", "eac3"]) {
        4
    } else if has(&["ac-3", "ac3"]) {
        3
    } else if has(&["aac", "opus", "vorbis"]) {
        2
    } else if has(&["mp3", "mp2"]) {
        1
    } else {
        0
    };
    (lossless, object, step)
}

/// Words of an audio title that only name the format or the channels (D181).
const FORMAT_WORDS: &[&str] = &[
    "dd", "ddp", "dd+", "dolby", "digital", "plus", "ac3", "ac-3", "eac3", "e-ac3", "e-ac-3",
    "dts", "dts-hd", "dts-es", "dts:x", "dtsx", "ma", "hra", "master", "audio", "truehd", "atmos",
    "flac", "pcm", "lpcm", "alac", "aac", "opus", "mp3", "mp2", "vorbis", "surround", "stereo",
    "mono", "ch",
];

/// A track's title without the words for format and channels, lower case (D181): "BTM DD 5.1"
/// and "BTM DTS-HD Master" are both "btm", "Kinosynchro DTS" and "TV-Synchro AC3" stay apart.
fn sound_title(title: Option<&str>) -> String {
    let words = title
        .unwrap_or("")
        .split(|c: char| c.is_whitespace() || "()[],_/|".contains(c))
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .filter_map(|word| {
            let word = without_channels(&word);
            let bitrate = word
                .strip_suffix("kbps")
                .or_else(|| word.strip_suffix("kbit"))
                .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
            (!word.is_empty() && !bitrate && !FORMAT_WORDS.contains(&word)).then(|| word.to_owned())
        })
        .collect::<Vec<_>>();
    words.join(" ")
}

/// A word without channels at its end: "ddp5.1" → "ddp", "5.1ch" and "2ch" → "", "7.1" → "";
/// other words stay as they are ("dutch").
fn without_channels(word: &str) -> &str {
    let bare = word.strip_suffix("ch").unwrap_or(word);
    if word.len() > bare.len() && !bare.is_empty() && bare.bytes().all(|b| b.is_ascii_digit()) {
        return "";
    }
    let bytes = bare.as_bytes();
    let n = bytes.len();
    if n >= 3
        && bytes[n - 1].is_ascii_digit()
        && bytes[n - 2] == b'.'
        && bytes[n - 3].is_ascii_digit()
    {
        &bare[..n - 3]
    } else {
        word
    }
}

/// Enabled of a kept audio or subtitle track by the rules: the user's value, else off for a
/// track the rules switched off (D138, D139), else on for a track a slot takes, which is enabled
/// then (D180). While the rules disable tracks no slot takes (`switch_on`, D138), any other kept
/// track the file had switched off plays again too. `None` where the file's flag stays, and for
/// video and other tracks.
fn enabled_by_rules(
    info: &Info<'_>,
    keep: &Keep,
    switch_on: bool,
    profile: Option<&Profile>,
    source: Option<ReasonSource>,
) -> Option<Decision> {
    if !matches!(info.track.kind, TrackKind::Audio | TrackKind::Subtitles) {
        return None;
    }
    if let Some(decision) = by_you(info.manual.enabled) {
        return Some(decision);
    }
    if keep.disable {
        return Some(Decision::by_rule(false, Some(&keep.why)));
    }
    if info.track.flags.enabled {
        return None;
    }
    if let (Some((i, _, label)), Some(profile)) = (&info.slot, profile) {
        let why = Why {
            text: format!(
                "Switched on: slot {} of {} ({label}) is enabled",
                i + 1,
                profile.name
            ),
            source,
        };
        return Some(Decision::by_rule(true, Some(&why)));
    }
    if !switch_on {
        return None;
    }
    let why = Why::new(
        "Switched on: only tracks no slot takes are switched off",
        ReasonSource::Profiles,
    );
    Some(Decision::by_rule(true, Some(&why)))
}

/// Default flags of kept video, audio and subtitle tracks, by index into `infos`. A default the
/// user set wins and clears the rules' choice of that kind; otherwise the first kept video track,
/// and the first kept audio and subtitle track on a default slot. Without a profile only the
/// user's values change anything.
fn choose_defaults(
    infos: &[Info<'_>],
    order: &[usize],
    keep: &[Keep],
    profile: Option<&Profile>,
    profile_source: Option<ReasonSource>,
) -> HashMap<usize, Decision> {
    let mut defaults = HashMap::new();
    for kind in [TrackKind::Video, TrackKind::Audio, TrackKind::Subtitles] {
        let kept: Vec<usize> = order
            .iter()
            .copied()
            .filter(|&i| keep[i].keep && infos[i].track.kind == kind)
            .collect();
        let by_hand = kept
            .iter()
            .copied()
            .find(|&i| infos[i].manual.default == Some(true));
        let chosen = by_hand.or_else(|| {
            profile?;
            // Only a track that plays (D139): a switched-off one on the default slot passes.
            kept.iter().copied().find(|&i| {
                keep[i].plays()
                    && infos[i].manual.default != Some(false)
                    && match kind {
                        TrackKind::Video => true,
                        _ => infos[i]
                            .slot
                            .as_ref()
                            .is_some_and(|(_, default, _)| *default),
                    }
            })
        });
        let noun = match kind {
            TrackKind::Video => "video",
            TrackKind::Audio => "audio",
            _ => "subtitle",
        };
        for i in kept {
            let in_file = infos[i].track.flags.default;
            let decision = if let Some(decision) = by_you(infos[i].manual.default) {
                decision
            } else if profile.is_none() {
                keep_flag(in_file)
            } else if Some(i) == chosen {
                let why = match (&infos[i].slot, profile) {
                    (Some((_, _, label)), Some(profile)) => Why {
                        text: format!(
                            "First kept {noun} track on a default slot of {} ({label})",
                            profile.name
                        ),
                        source: profile_source,
                    },
                    _ => Why::fixed(format!("First kept {noun} track")),
                };
                Decision::by_rule(true, Some(&why))
            } else if in_file {
                let why = match (chosen, profile) {
                    (Some(c), _) if by_hand.is_some() => Why::fixed(format!(
                        "Track {} is the default {noun} track (set by you)",
                        infos[c].track.id
                    )),
                    (Some(c), _) => Why::fixed(format!(
                        "Track {} is the default {noun} track",
                        infos[c].track.id
                    )),
                    (None, Some(profile)) => Why {
                        text: format!(
                            "No kept {noun} track is on a default slot of {}",
                            profile.name
                        ),
                        source: profile_source,
                    },
                    (None, None) => Why::fixed(format!("No kept {noun} track is the default")),
                };
                Decision::by_rule(false, Some(&why))
            } else {
                keep_flag(false)
            };
            defaults.insert(i, decision);
        }
    }
    defaults
}

/// Ranks audio tracks of one slot: channels first, lossless and object-based formats a bit higher.
fn audio_score(track: &Track) -> u32 {
    let codec = track.format().to_lowercase();
    let mut score = track.channels.unwrap_or(0) * 10;
    if codec.contains("truehd") || codec.contains("atmos") {
        score += 50;
    }
    if codec.contains("dts-hd") || codec.contains("dts:x") {
        score += 30;
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mkvmerge::TrackFlags;

    fn track(id: u32, kind: TrackKind, language: &str, name: &str) -> Track {
        Track {
            id,
            kind,
            codec: match kind {
                TrackKind::Video => "AVC/H.264/MPEG-4p10",
                TrackKind::Audio => "AC-3",
                _ => "SubRip/SRT",
            }
            .to_owned(),
            language: None,
            language_ietf: (!language.is_empty()).then(|| language.to_owned()),
            name: (!name.is_empty()).then(|| name.to_owned()),
            channels: (kind == TrackKind::Audio).then_some(2),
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

    fn video() -> Track {
        track(0, TrackKind::Video, "", "")
    }

    fn audio(id: u32, language: &str) -> Track {
        track(id, TrackKind::Audio, language, "")
    }

    fn original_audio(id: u32, language: &str) -> Track {
        let mut t = audio(id, language);
        t.flags.original = true;
        t
    }

    fn sub(id: u32, language: &str, name: &str) -> Track {
        track(id, TrackKind::Subtitles, language, name)
    }

    fn with_cues(mut t: Track, cues: u32, codec: &str) -> Track {
        t.cues = Some(cues);
        t.codec = codec.to_owned();
        t
    }

    fn propose_default(tracks: &[Track]) -> Proposal {
        propose(tracks, &RuleSet::default())
    }

    fn get(proposal: &Proposal, id: u32) -> &TrackProposal {
        proposal
            .tracks
            .iter()
            .find(|t| t.id == id)
            .unwrap_or_else(|| panic!("track {id} missing"))
    }

    fn kept_ids(proposal: &Proposal) -> Vec<u32> {
        proposal
            .tracks
            .iter()
            .filter(|t| t.keep)
            .map(|t| t.id)
            .collect()
    }

    fn removed_ids(proposal: &Proposal) -> Vec<u32> {
        proposal
            .tracks
            .iter()
            .filter(|t| !t.keep)
            .map(|t| t.id)
            .collect()
    }

    #[test]
    fn the_original_flag_chooses_the_profile() {
        let p = propose_default(&[video(), original_audio(1, "en"), audio(2, "de")]);
        assert_eq!(p.profile.as_deref(), Some("English original"));
        assert_eq!(
            p.original_language.as_ref().map(LanguageTag::as_str),
            Some("en")
        );
        assert_eq!(p.original_language_reason, "Original flag of audio track 1");
    }

    #[test]
    fn an_unknown_original_language_uses_the_fallback() {
        let p = propose_default(&[video(), audio(1, "en"), audio(2, "de")]);
        assert_eq!(p.profile.as_deref(), Some("Other original"));
        assert_eq!(p.original_language, None);
        assert!(p.profile_reason.contains("unknown"), "{}", p.profile_reason);
        // {Original} matches nothing while unknown: only German stays.
        assert_eq!(kept_ids(&p), [0, 2]);
    }

    #[test]
    fn an_original_language_without_profile_uses_the_fallback_with_it() {
        let p = propose_default(&[
            video(),
            original_audio(1, "ja"),
            audio(2, "de"),
            audio(3, "en"),
        ]);
        assert_eq!(p.profile.as_deref(), Some("Other original"));
        assert_eq!(kept_ids(&p), [0, 1, 2]);
        assert!(get(&p, 1).default.value);
        assert!(get(&p, 1).keep_reason.contains("original language (ja)"));
    }

    #[test]
    fn english_profile_keeps_orders_and_sets_defaults() {
        let mut forced_en = sub(5, "en", "English");
        forced_en.flags.forced = true;
        let mut german_audio = audio(1, "de");
        german_audio.flags.default = true;
        let tracks = [
            video(),
            german_audio,
            original_audio(2, "en"),
            sub(3, "fr", "Français"),
            sub(4, "de", "Deutsch"),
            forced_en,
        ];
        let p = propose_default(&tracks);
        assert_eq!(kept_ids(&p), [0, 2, 1, 5, 4]);
        assert_eq!(removed_ids(&p), [3]);
        assert!(get(&p, 3).keep_reason.starts_with("Removed"));

        assert!(get(&p, 0).default.value);
        assert!(get(&p, 2).default.value);
        let german = get(&p, 1);
        assert!(!german.default.value);
        assert_eq!(
            german.default.reason.as_deref(),
            Some("Track 2 is the default audio track")
        );
        assert!(get(&p, 5).default.value);
        assert!(!get(&p, 4).default.value);
        // Original goes to the English tracks; the forced subtitle is English, too.
        assert!(get(&p, 2).original.value, "flag set in the file");
        assert!(get(&p, 5).original.value);
        assert!(!get(&p, 1).original.value);
    }

    #[test]
    fn within_a_slot_main_audio_and_more_channels_come_first() {
        let mut surround = audio(2, "en");
        surround.channels = Some(6);
        let mut commentary = audio(3, "en");
        commentary.channels = Some(8);
        commentary.name = Some("Director's Commentary".to_owned());
        let mut atmos = audio(4, "en");
        atmos.channels = Some(6);
        atmos.codec = "TrueHD Atmos".to_owned();
        let tracks = [
            video(),
            original_audio(1, "en"),
            surround,
            commentary,
            atmos,
        ];
        let p = propose_default(&tracks);
        assert_eq!(kept_ids(&p), [0, 4, 2, 1, 3]);
        assert!(get(&p, 4).default.value);
        // The first keyword of the list that matches is named.
        assert_eq!(
            get(&p, 3).commentary.reason.as_deref(),
            Some("Title contains \"commentary\"")
        );
    }

    #[test]
    fn the_title_test_says_what_a_proposal_says() {
        let rules = RuleSet::default();
        for title in [
            "English Forced",
            "English SDH",
            "Director's Commentary",
            "Forced SDH",
            "Soccer",
            "",
        ] {
            let p = propose(
                &[video(), original_audio(1, "en"), sub(2, "en", title)],
                &rules,
            );
            let track = get(&p, 2);
            let explained = explain_subtitle_title(title, &rules.keywords);
            assert_eq!(Some(explained.kind), track.subtitle_kind, "{title:?}");
            assert_eq!(
                Some(explained.reason),
                track.subtitle_kind_reason.clone(),
                "{title:?}"
            );
        }
    }

    #[test]
    fn the_name_preview_shows_the_default_names() {
        let rules = RuleSet::default();
        let preview = preview_track_names(&rules.naming, &rules.subtitle_duplicates);
        let rows: Vec<(&str, Option<&str>)> = preview
            .iter()
            .map(|p| (p.track.as_str(), p.name.as_deref()))
            .collect();
        assert_eq!(
            rows,
            [
                ("Video · English", Some("Example Movie (2020)")),
                ("Audio · German · AC-3 · 6 ch", Some("German AC3 5.1")),
                ("Audio · English · E-AC-3 · 8 ch", Some("English EAC3 7.1")),
                (
                    "Audio · English · AAC · 2 ch · commentary flag",
                    Some("English Commentary AAC 2.0")
                ),
                ("Subtitles · German · Forced · SRT", Some("Forced German")),
                ("Subtitles · German · Full · SRT", Some("Full German")),
                ("Subtitles · German · Full · PGS", Some("Full German")),
                ("Subtitles · English (US) · SDH · SRT", Some("SDH English")),
                (
                    "Subtitles · English (US) · Commentary · SRT",
                    Some("Commentary English")
                ),
            ]
        );
    }

    #[test]
    fn the_name_preview_follows_the_draft() {
        let formats = RuleSet::default().subtitle_duplicates;
        let mut naming = RuleSet::default().naming;
        // A typo stays visible in the names, so the preview shows it before saving.
        naming.audio = "{language} {chanels}".to_owned();
        naming.video = VideoNaming::Keep;
        naming.subtitles.full = String::new();
        naming.channels.retain(|(n, _)| *n != 6);
        let preview = preview_track_names(&naming, &formats);
        let name = |i: usize| preview[i].name.as_deref();
        assert_eq!(name(0), Some("Example.Movie.2020.1080p"));
        assert_eq!(name(1), Some("German {chanels}"));
        assert_eq!(name(5), None, "an empty template gives no name");

        naming.audio = "{codec} {channels}".to_owned();
        let preview = preview_track_names(&naming, &formats);
        assert_eq!(preview[1].name.as_deref(), Some("AC3 6 ch"));
    }

    #[test]
    fn the_name_preview_shows_the_subtitle_format() {
        let mut formats = RuleSet::default().subtitle_duplicates;
        // The format names are the user's (D45), not fixed ones.
        for (codec, format) in &mut formats.formats {
            if codec == "HDMV PGS" {
                *format = "Blu-ray".to_owned();
            }
        }
        let mut naming = RuleSet::default().naming;
        naming.subtitles.full = "{language} ({format})".to_owned();
        let preview = preview_track_names(&naming, &formats);
        assert_eq!(preview[5].name.as_deref(), Some("German (SRT)"));
        assert_eq!(preview[6].name.as_deref(), Some("German (Blu-ray)"));
        assert_eq!(preview[6].track, "Subtitles · German · Full · Blu-ray");
    }

    #[test]
    fn the_title_test_shows_order_and_whole_words() {
        let keywords = RuleSet::default().keywords;
        let both = explain_subtitle_title("Forced SDH", &keywords);
        assert_eq!(both.kind, SubtitleKind::Forced);
        assert_eq!(both.reason, "Title contains \"forced\"");
        assert_eq!(
            explain_subtitle_title("English CC", &keywords).kind,
            SubtitleKind::Sdh
        );
        let soccer = explain_subtitle_title("Soccer", &keywords);
        assert_eq!(soccer.kind, SubtitleKind::Full);
        assert_eq!(soccer.reason, "No forced, SDH or commentary hint");
    }

    #[test]
    fn subtitle_kinds_come_from_flags_then_keywords() {
        let mut hi_flag = sub(4, "en", "English");
        hi_flag.flags.hearing_impaired = true;
        let tracks = [
            video(),
            original_audio(1, "en"),
            sub(2, "en", "English CC"),
            sub(3, "en", "Soccer commentary-free"),
            hi_flag,
            sub(5, "en", "English [Forced]"),
        ];
        let p = propose_default(&tracks);
        let cc = get(&p, 2);
        assert_eq!(cc.subtitle_kind, Some(SubtitleKind::Sdh));
        assert!(cc.hearing_impaired.value);
        assert_eq!(
            cc.hearing_impaired.reason.as_deref(),
            Some("Title contains \"cc\"")
        );
        // "Soccer" holds no "cc" as a word; "commentary-free" does hold "commentary".
        assert_eq!(get(&p, 3).subtitle_kind, Some(SubtitleKind::Commentary));
        let flagged = get(&p, 4);
        assert_eq!(flagged.subtitle_kind, Some(SubtitleKind::Sdh));
        assert_eq!(
            flagged.hearing_impaired.reason, None,
            "already set in the file"
        );
        let forced = get(&p, 5);
        assert_eq!(forced.subtitle_kind, Some(SubtitleKind::Forced));
        assert!(forced.forced.value);
        assert_eq!(
            forced.forced.reason.as_deref(),
            Some("Title contains \"forced\"")
        );
    }

    #[test]
    fn flags_set_in_the_file_are_never_taken_away() {
        let mut odd = sub(2, "en", "English");
        odd.flags.commentary = true;
        odd.flags.original = true;
        let p = propose_default(&[video(), original_audio(1, "en"), odd]);
        let t = get(&p, 2);
        assert!(t.commentary.value);
        assert!(t.original.value);
    }

    /// D98: a track is one of Forced, SDH and Commentary at most; the flag of its kind stays, the
    /// others go, also when the file has them. Audio: SDH or Commentary.
    #[test]
    fn a_track_is_one_of_forced_sdh_and_commentary() {
        let mut forced_sdh = sub(2, "en", "English");
        forced_sdh.flags.forced = true;
        forced_sdh.flags.hearing_impaired = true;
        let mut sdh_commentary = sub(3, "de", "Deutsch");
        sdh_commentary.flags.hearing_impaired = true;
        sdh_commentary.flags.commentary = true;
        let mut audio_both = audio(4, "en");
        audio_both.flags.hearing_impaired = true;
        audio_both.flags.commentary = true;
        let tracks = [
            video(),
            original_audio(1, "en"),
            forced_sdh,
            sdh_commentary,
            audio_both,
        ];
        // Kept by hand, so the kept proposal speaks for each of them.
        let kept = [2, 3, 4].map(|id| (id, TrackChange::Keep(Some(true))));
        let p = propose_edited(&tracks, &kept);
        let only = |id: u32, kind: SubtitleKind| {
            let t = get(&p, id);
            let on = [
                (SubtitleKind::Forced, t.forced.value),
                (SubtitleKind::Sdh, t.hearing_impaired.value),
                (SubtitleKind::Commentary, t.commentary.value),
            ];
            let set: Vec<_> = on.iter().filter(|(_, v)| *v).map(|(k, _)| *k).collect();
            assert_eq!(set, [kind], "track {id}: {t:?}");
        };
        only(2, SubtitleKind::Forced);
        only(3, SubtitleKind::Sdh);
        only(4, SubtitleKind::Sdh);
        let reason = get(&p, 2)
            .hearing_impaired
            .reason
            .clone()
            .unwrap_or_default();
        assert!(reason.contains("only one of"), "{reason}");

        // A flag the user set decides the kind; the file's Forced, cleared by the user, no longer
        // counts.
        let p = propose_edited(
            &tracks,
            &[
                (2, TrackChange::Forced(Some(false))),
                (2, TrackChange::Keep(Some(true))),
                (4, TrackChange::HearingImpaired(Some(false))),
                (4, TrackChange::Keep(Some(true))),
            ],
        );
        assert_eq!(get(&p, 2).subtitle_kind, Some(SubtitleKind::Sdh));
        assert!(get(&p, 2).hearing_impaired.value && !get(&p, 2).forced.value);
        let a = get(&p, 4);
        assert!(a.commentary.value && !a.hearing_impaired.value, "{a:?}");
    }

    #[test]
    fn few_cues_against_the_same_format_suggest_forced() {
        let tracks = [
            video(),
            original_audio(1, "en"),
            with_cues(sub(2, "en", "English"), 1450, "HDMV PGS"),
            with_cues(sub(3, "en", "English"), 42, "HDMV PGS"),
        ];
        let p = propose_default(&tracks);
        let short = get(&p, 3);
        assert_eq!(short.subtitle_kind, Some(SubtitleKind::Forced));
        assert!(short.forced.value);
        assert_eq!(
            short.forced.reason.as_deref(),
            Some("42 vs. 1450 cues in the longest en HDMV PGS subtitle (track 2)")
        );
        assert_eq!(get(&p, 2).subtitle_kind, Some(SubtitleKind::Full));
    }

    #[test]
    fn the_cue_rule_switched_off_suggests_nothing() {
        let tracks = [
            video(),
            original_audio(1, "en"),
            with_cues(sub(2, "en", "English"), 1450, "HDMV PGS"),
            with_cues(sub(3, "en", "English"), 42, "HDMV PGS"),
        ];
        let mut rules = RuleSet::default();
        rules.forced_by_cues.enabled = false;
        let p = propose(&tracks, &rules);
        let short = get(&p, 3);
        assert_eq!(short.subtitle_kind, Some(SubtitleKind::Full));
        assert!(!short.forced.value, "{short:?}");
    }

    #[test]
    fn cues_of_different_formats_are_not_compared() {
        let tracks = [
            video(),
            original_audio(1, "en"),
            with_cues(sub(2, "en", "English"), 1450, "SubRip/SRT"),
            with_cues(sub(3, "en", "English"), 42, "HDMV PGS"),
        ];
        let p = propose_default(&tracks);
        assert_eq!(get(&p, 3).subtitle_kind, Some(SubtitleKind::Full));
        assert!(!get(&p, 3).forced.value);
    }

    #[test]
    fn cues_of_short_files_prove_nothing() {
        let tracks = [
            video(),
            original_audio(1, "en"),
            with_cues(sub(2, "en", "English"), 99, "SubRip/SRT"),
            with_cues(sub(3, "en", "English"), 2, "SubRip/SRT"),
        ];
        let p = propose_default(&tracks);
        assert_eq!(get(&p, 3).subtitle_kind, Some(SubtitleKind::Full));
    }

    #[test]
    fn an_estimated_count_is_shown_as_such() {
        let mut short = with_cues(sub(3, "en", ""), 42, "SubRip/SRT");
        short.cues_estimated = true;
        let tracks = [
            video(),
            original_audio(1, "en"),
            with_cues(sub(2, "en", ""), 500, "SubRip/SRT"),
            short,
        ];
        let p = propose_default(&tracks);
        let reason = get(&p, 3).forced.reason.clone().unwrap_or_default();
        assert!(reason.starts_with("~42 vs. 500 cues"), "{reason}");
    }

    #[test]
    fn the_last_audio_track_is_never_removed() {
        let mut stereo = audio(1, "fr");
        stereo.channels = Some(2);
        let mut surround = audio(2, "it");
        surround.channels = Some(6);
        // Unknown original: the fallback takes German audio only, which the file lacks.
        let p = propose_default(&[video(), stereo, surround]);
        assert_eq!(kept_ids(&p), [0, 2]);
        assert!(
            get(&p, 2)
                .keep_reason
                .contains("otherwise no audio track would remain")
        );
    }

    #[test]
    fn unlisted_tracks_stay_at_the_end_when_not_removed() {
        let rules = RuleSet {
            unlisted: Unlisted::Keep,
            ..RuleSet::default()
        };
        let p = propose(&[video(), audio(1, "fr"), original_audio(2, "en")], &rules);
        assert_eq!(kept_ids(&p), [0, 2, 1]);
        assert!(get(&p, 1).keep_reason.contains("not removed"));
    }

    #[test]
    fn audio_without_language_counts_as_the_original_language() {
        let p = propose_default(&[video(), original_audio(1, "de"), audio(2, "")]);
        assert_eq!(p.profile.as_deref(), Some("German original"));
        assert_eq!(kept_ids(&p), [0, 1, 2]);
        // ... but it does not get the Original flag from a guess.
        assert!(!get(&p, 2).original.value);
    }

    #[test]
    fn original_covers_scripts_but_not_other_languages() {
        let tracks = [
            video(),
            original_audio(1, "zh"),
            audio(2, "yue"),
            sub(3, "zh-Hans", ""),
            sub(4, "de", ""),
        ];
        let rules = RuleSet {
            unlisted: Unlisted::Keep,
            ..RuleSet::default()
        };
        let p = propose(&tracks, &rules);
        assert!(get(&p, 3).original.value);
        assert!(!get(&p, 2).original.value);
        assert!(!get(&p, 4).original.value);
    }

    #[test]
    fn without_a_profile_everything_stays() {
        let mut rules = RuleSet::default();
        rules.profiles.retain(|p| !p.original_languages.is_empty());
        let mut d = audio(1, "fr");
        d.flags.default = true;
        let p = propose(&[video(), d], &rules);
        assert_eq!(p.profile, None);
        assert_eq!(kept_ids(&p), [0, 1]);
        assert!(get(&p, 1).default.value);
        assert_eq!(get(&p, 1).default.reason, None);
    }

    #[test]
    fn a_given_original_language_wins_over_the_flag() {
        let given = GivenOriginal {
            language: LanguageTag::parse("de").unwrap(),
            reason: "Set by you for this file".to_owned(),
        };
        let tracks = [video(), original_audio(1, "en"), audio(2, "de")];
        let p = propose_with(
            &tracks,
            &RuleSet::default(),
            Some(given),
            &FileEdits::default(),
            "",
        );
        assert_eq!(
            p.original_language.as_ref().map(LanguageTag::as_str),
            Some("de")
        );
        assert_eq!(p.original_language_reason, "Set by you for this file");
        assert_eq!(p.profile.as_deref(), Some("German original"));
        // The English track with the Original flag goes: the given language decides.
        assert_eq!(kept_ids(&p), [0, 2]);
        assert!(!get(&p, 1).keep);
        assert!(get(&p, 2).original.value);
    }

    #[test]
    fn a_given_original_language_fills_the_original_slot() {
        let given = GivenOriginal {
            language: LanguageTag::parse("en").unwrap(),
            reason: "Set by you for the series Test Show".to_owned(),
        };
        // No Original flag: without the given language the fallback would keep German only.
        let tracks = [video(), audio(1, "en"), audio(2, "de")];
        let p = propose_with(
            &tracks,
            &RuleSet::default(),
            Some(given),
            &FileEdits::default(),
            "",
        );
        assert_eq!(p.profile.as_deref(), Some("English original"));
        assert_eq!(kept_ids(&p), [0, 1, 2]);
        assert!(get(&p, 1).original.value);
        assert_eq!(
            get(&p, 1).original.reason.as_deref(),
            Some("The track is in the original language (en)")
        );
    }

    // --- The user's changes (D23) ------------------------------------------------------------

    use crate::edits::TrackChange;

    fn edited(tracks: &[Track], changes: &[(u32, TrackChange)]) -> FileEdits {
        let mut edits = FileEdits::default();
        for (id, change) in changes {
            edits.change(tracks, *id, change.clone());
        }
        edits
    }

    fn propose_edited(tracks: &[Track], changes: &[(u32, TrackChange)]) -> Proposal {
        propose_with(
            tracks,
            &RuleSet::default(),
            None,
            &edited(tracks, changes),
            "",
        )
    }

    #[test]
    fn quick_edit_needs_all_tracks_in_file_order_and_a_change() {
        let tracks = [
            video(),
            audio(1, "en"),
            audio(2, "de"),
            sub(3, "en", "Full"),
        ];
        // The default rules remove French audio from an English file: only a remux helps.
        let mut english = tracks.clone();
        english[1].flags.original = true;
        english[2] = audio(2, "fr");
        let p = propose(&english, &RuleSet::default());
        assert!(!get(&p, 2).keep);
        assert_eq!(p.quick_edit.blocker, Some(QuickEditBlocker::Removed));

        // Without profiles every track stays in its place; the names from the templates differ.
        let keep_all = RuleSet {
            profiles: Vec::new(),
            ..RuleSet::default()
        };
        let p = propose_with(&tracks, &keep_all, None, &FileEdits::default(), "Film");
        assert_eq!(p.quick_edit.blocker, None);
        assert_eq!(p.quick_edit.changed, 4, "every track gets a template name");

        // Moved by hand: mkvpropedit cannot reorder.
        let moved = edited(&tracks, &[]);
        let mut moved = moved;
        moved.set_order(&tracks, TrackKind::Audio, vec![2, 1]);
        let p = propose_with(&tracks, &keep_all, None, &moved, "Film");
        assert_eq!(p.quick_edit.blocker, Some(QuickEditBlocker::Moved));

        // Every name as in the file: nothing to write.
        let same = edited(
            &tracks,
            &[
                (0, TrackChange::Name(Some(String::new()))),
                (1, TrackChange::Name(Some(String::new()))),
                (2, TrackChange::Name(Some(String::new()))),
                (3, TrackChange::Name(Some("Full".to_owned()))),
            ],
        );
        let p = propose_with(&tracks, &keep_all, None, &same, "Film");
        assert_eq!(p.quick_edit.changed, 0, "{:?}", p.tracks);
        assert_eq!(p.quick_edit.blocker, Some(QuickEditBlocker::Nothing));

        // One flag by hand is a change Quick-Edit can write.
        let mut flag = same.clone();
        flag.change(&tracks, 3, TrackChange::Forced(Some(true)));
        let p = propose_with(&tracks, &keep_all, None, &flag, "Film");
        assert_eq!(
            p.quick_edit,
            QuickEdit {
                changed: 1,
                blocker: None
            }
        );
    }

    #[test]
    fn kept_tracks_without_a_language_are_pointed_out() {
        // Video without a language does not count; "English" in a title corrects the language.
        let tracks = [
            video(),
            original_audio(1, "en"),
            audio(2, ""),
            sub(3, "", "Signs"),
            sub(4, "", "English"),
        ];
        let keep_all = RuleSet {
            unlisted: Unlisted::Keep,
            ..RuleSet::default()
        };
        let p = propose(&tracks, &keep_all);
        assert_eq!(p.unknown_languages, [2, 3]);
        assert!(
            p.warnings.contains(
                &"Tracks 2 and 3 have no language; the remux writes them as undetermined. Set \
                  the language if you know it."
                    .to_owned()
            ),
            "{:?}",
            p.warnings
        );

        // A removed track does not count: by default the subtitle without a language goes.
        let p = propose(&tracks, &RuleSet::default());
        assert!(!get(&p, 3).keep);
        assert_eq!(p.unknown_languages, [2]);
        assert!(
            p.warnings
                .iter()
                .any(|w| w.starts_with("Track 2 has no language"))
        );

        // Set by hand, the language is known.
        let p = propose_edited(
            &tracks,
            &[(
                2,
                TrackChange::Language(Some(LanguageTag::parse("de").unwrap())),
            )],
        );
        assert!(p.unknown_languages.is_empty());
        assert!(!p.warnings.iter().any(|w| w.contains("no language")));
    }

    #[test]
    fn keeping_and_removing_by_hand_win_over_the_rules() {
        let tracks = [
            video(),
            original_audio(1, "en"),
            audio(2, "de"),
            sub(3, "fr", ""),
            sub(4, "de", ""),
        ];
        let p = propose_edited(
            &tracks,
            &[
                (2, TrackChange::Keep(Some(false))),
                (3, TrackChange::Keep(Some(true))),
            ],
        );
        assert_eq!(kept_ids(&p), [0, 1, 4, 3], "the French subtitle comes last");
        assert_eq!(removed_ids(&p), [2]);
        let german = get(&p, 2);
        assert_eq!(german.keep_reason, "Removed: set by you");
        assert!(german.keep_manual);
        assert_eq!(get(&p, 3).keep_reason, "Kept: set by you");
        assert!(!get(&p, 4).keep_manual);
        assert_eq!(p.edit_count, 2);
    }

    #[test]
    fn a_default_set_by_hand_clears_the_rules_choice() {
        let mut english = original_audio(1, "en");
        english.flags.default = true;
        let tracks = [video(), english, audio(2, "de")];
        let p = propose_edited(&tracks, &[(2, TrackChange::Default(Some(true)))]);
        let german = get(&p, 2);
        assert!(german.default.value && german.default.manual);
        assert_eq!(german.default.reason.as_deref(), Some("Set by you"));
        let english = get(&p, 1);
        assert!(!english.default.value);
        assert_eq!(
            english.default.reason.as_deref(),
            Some("Track 2 is the default audio track (set by you)")
        );
        assert!(!english.default.manual);
    }

    #[test]
    fn a_default_cleared_by_hand_passes_to_the_next_track() {
        let mut surround = audio(2, "en");
        surround.channels = Some(6);
        let tracks = [video(), original_audio(1, "en"), surround];
        // The 5.1 track comes first and would be default.
        let p = propose_edited(&tracks, &[(2, TrackChange::Default(Some(false)))]);
        assert_eq!(kept_ids(&p), [0, 2, 1]);
        assert!(!get(&p, 2).default.value && get(&p, 2).default.manual);
        assert!(get(&p, 1).default.value && !get(&p, 1).default.manual);
    }

    #[test]
    fn clearing_forced_by_hand_changes_kind_slot_and_keeping() {
        // Unknown original: the fallback profile has no forced slot, so the forced English
        // subtitle goes; cleared by hand it is a full one, which the profile keeps.
        let tracks = [video(), audio(1, "de"), sub(2, "en", "English [Forced]")];
        let before = propose_default(&tracks);
        assert_eq!(removed_ids(&before), [2]);

        let p = propose_edited(&tracks, &[(2, TrackChange::Forced(Some(false)))]);
        let t = get(&p, 2);
        assert_eq!(t.subtitle_kind, Some(SubtitleKind::Full));
        assert!(t.keep);
        assert!(!t.forced.value && t.forced.manual);
    }

    #[test]
    fn a_flag_set_on_a_removed_subtitle_places_it_again_and_shows_as_yours() {
        // English original: one English full slot, so the second English subtitle goes.
        let english = [
            video(),
            original_audio(1, "en"),
            sub(2, "en", "English"),
            sub(3, "en", "English 2"),
        ];
        assert_eq!(removed_ids(&propose_default(&english)), [3]);
        // Forced by hand: the free English forced slot takes it, so it is kept (no Keep forced).
        let p = propose_edited(&english, &[(3, TrackChange::Forced(Some(true)))]);
        let t = get(&p, 3);
        assert_eq!(t.subtitle_kind, Some(SubtitleKind::Forced));
        assert!(t.keep && !t.keep_manual, "kept by the slot, not by hand");

        // Other original has no forced slot: forced by hand, it stays removed, and the table
        // shows the user's value on the removed track (D97).
        let other = [
            video(),
            original_audio(1, "fr"),
            sub(2, "de", "Deutsch"),
            sub(3, "de", "Deutsch 2"),
        ];
        assert_eq!(removed_ids(&propose_default(&other)), [3]);
        let p = propose_edited(&other, &[(3, TrackChange::Forced(Some(true)))]);
        let t = get(&p, 3);
        assert!(!t.keep);
        assert!(t.forced.value && t.forced.manual);

        // Default, Original and Enabled do not place a track: it stays removed, the value is kept
        // for when it is kept, and shows as the user's.
        for change in [
            TrackChange::Default(Some(true)),
            TrackChange::Original(Some(true)),
            TrackChange::Enabled(Some(false)),
        ] {
            let p = propose_edited(&english, &[(3, change.clone())]);
            assert_eq!(removed_ids(&p), [3], "{change:?}");
        }
        let p = propose_edited(&english, &[(3, TrackChange::Default(Some(true)))]);
        assert!(get(&p, 3).default.value && get(&p, 3).default.manual);
        // Without a change of the user's, a removed track shows the file's values, as before.
        let p = propose_default(&english);
        assert!(!get(&p, 3).default.manual && !get(&p, 3).forced.manual);
    }

    #[test]
    fn hearing_impaired_and_commentary_by_hand() {
        let mut commentary = audio(3, "en");
        commentary.channels = Some(8);
        let tracks = [
            video(),
            original_audio(1, "en"),
            sub(2, "en", "English"),
            commentary,
        ];
        let p = propose_edited(
            &tracks,
            &[
                (2, TrackChange::HearingImpaired(Some(true))),
                (3, TrackChange::Commentary(Some(true))),
            ],
        );
        let sdh = get(&p, 2);
        assert_eq!(sdh.subtitle_kind, Some(SubtitleKind::Sdh));
        assert_eq!(sdh.subtitle_kind_reason.as_deref(), Some("Set by you"));
        assert!(sdh.hearing_impaired.value && sdh.hearing_impaired.manual);
        // Commentary audio goes behind the main track despite more channels.
        assert_eq!(kept_ids(&p)[1..3], [1, 3]);
        assert!(get(&p, 3).commentary.manual);
    }

    #[test]
    fn removing_every_audio_track_by_hand_stays_with_a_warning() {
        let tracks = [video(), original_audio(1, "en"), audio(2, "de")];
        let p = propose_edited(
            &tracks,
            &[
                (1, TrackChange::Keep(Some(false))),
                (2, TrackChange::Keep(Some(false))),
            ],
        );
        assert_eq!(kept_ids(&p), [0]);
        assert_eq!(p.warnings, ["No audio track is kept."]);
    }

    #[test]
    fn the_audio_safety_net_uses_tracks_the_user_left_to_the_rules() {
        // Unknown original, no German audio: the rules would keep the best track (6 channels).
        let mut surround = audio(2, "fr");
        surround.channels = Some(6);
        let tracks = [video(), audio(1, "en"), surround];
        let p = propose_edited(&tracks, &[(2, TrackChange::Keep(Some(false)))]);
        assert_eq!(kept_ids(&p), [0, 1]);
        assert!(p.warnings.is_empty());
    }

    #[test]
    fn original_and_enabled_by_hand() {
        let tracks = [video(), original_audio(1, "en"), audio(2, "de")];
        let p = propose_edited(
            &tracks,
            &[
                (1, TrackChange::Original(Some(false))),
                (2, TrackChange::Enabled(Some(false))),
            ],
        );
        assert!(!get(&p, 1).original.value && get(&p, 1).original.manual);
        assert!(!get(&p, 2).enabled.value && get(&p, 2).enabled.manual);
        assert!(get(&p, 0).enabled.value && !get(&p, 0).enabled.manual);
    }

    #[test]
    fn without_a_profile_only_the_users_changes_apply() {
        let mut rules = RuleSet::default();
        rules.profiles.retain(|p| !p.original_languages.is_empty());
        let tracks = [video(), audio(1, "fr"), sub(2, "fr", "SDH")];
        let edits = edited(&tracks, &[(1, TrackChange::Keep(Some(false)))]);
        let p = propose_with(&tracks, &rules, None, &edits, "");
        assert_eq!(kept_ids(&p), [0, 2]);
        // No rule adds the HI flag the title suggests.
        assert!(!get(&p, 2).hearing_impaired.value);
    }

    fn lang(code: &str) -> LanguageTag {
        LanguageTag::parse(code).unwrap()
    }

    #[test]
    fn a_language_set_by_hand_counts_for_the_rules() {
        // Unknown original: the fallback profile keeps German full subtitles only.
        let tracks = [video(), audio(1, "de"), sub(2, "", "Untertitel")];
        assert_eq!(removed_ids(&propose_default(&tracks)), [2]);

        let p = propose_edited(&tracks, &[(2, TrackChange::Language(Some(lang("de"))))]);
        let t = get(&p, 2);
        assert!(t.keep, "{}", t.keep_reason);
        assert_eq!(t.language.value.as_deref(), Some("de"));
        assert_eq!(t.language.in_file, None);
        assert!(t.language.manual);
    }

    #[test]
    fn a_language_set_by_hand_decides_the_original_flag() {
        // English original; the second audio track is tagged German but is English.
        let tracks = [video(), original_audio(1, "en"), audio(2, "de")];
        let p = propose_edited(&tracks, &[(2, TrackChange::Language(Some(lang("en"))))]);
        let t = get(&p, 2);
        assert!(t.original.value);
        assert_eq!(t.language.in_file.as_deref(), Some("de"));
    }

    #[test]
    fn a_name_set_by_hand_passes_through() {
        let tracks = [video(), original_audio(1, "en"), sub(2, "en", "English")];
        let p = propose_edited(
            &tracks,
            &[(2, TrackChange::Name(Some("Full English".to_owned())))],
        );
        let name = &get(&p, 2).name;
        assert_eq!(name.value.as_deref(), Some("Full English"));
        assert_eq!(name.in_file.as_deref(), Some("English"));
        assert!(name.manual);
        // Empty means no title.
        let p = propose_edited(&tracks, &[(2, TrackChange::Name(Some(String::new())))]);
        assert_eq!(get(&p, 2).name.value, None);
        // Untouched: the file's name, nothing manual.
        assert!(!get(&p, 1).name.manual);
    }

    #[test]
    fn the_cue_comparison_uses_a_language_set_by_hand() {
        // A short subtitle tagged "und" is compared with the long German one once it is German.
        let tracks = [
            video(),
            original_audio(1, "de"),
            with_cues(sub(2, "de", ""), 1450, "SubRip/SRT"),
            with_cues(sub(3, "", ""), 42, "SubRip/SRT"),
        ];
        let p = propose_edited(&tracks, &[(3, TrackChange::Language(Some(lang("de"))))]);
        assert_eq!(get(&p, 3).subtitle_kind, Some(SubtitleKind::Forced));
    }

    #[test]
    fn shows_tells_whether_a_change_is_already_the_proposal() {
        let tracks = [video(), original_audio(1, "en"), sub(2, "en", "English")];
        let p = propose_default(&tracks);
        let t = get(&p, 2);
        assert!(t.shows(&TrackChange::Keep(Some(true))));
        assert!(!t.shows(&TrackChange::Keep(None)));
        assert!(t.shows(&TrackChange::Language(Some(lang("en")))));
        // The rules name it from the template (D24).
        assert!(t.shows(&TrackChange::Name(Some("Full English".to_owned()))));
        assert!(!t.shows(&TrackChange::Name(Some(String::new()))));
    }

    /// D89: the one list of flags per kind, for the window and the writers alike. Other tracks
    /// carry the flags every track has, as the remux and Quick-Edit always wrote them.
    #[test]
    fn each_kind_carries_its_flags() {
        use TrackFlag::*;
        assert_eq!(
            TrackFlag::of_kind(TrackKind::Video),
            [Default, Original, Enabled]
        );
        assert_eq!(
            TrackFlag::of_kind(TrackKind::Audio),
            [Default, HearingImpaired, Commentary, Original, Enabled]
        );
        assert_eq!(TrackFlag::of_kind(TrackKind::Subtitles), TrackFlag::ALL);
        assert_eq!(
            TrackFlag::of_kind(TrackKind::Other),
            [Default, Original, Enabled]
        );
        // The window gets the same lists by kind; serde names them as `TrackKind` does.
        let by_kind = serde_json::to_value(track_flags_by_kind()).unwrap();
        for kind in [
            TrackKind::Video,
            TrackKind::Audio,
            TrackKind::Subtitles,
            TrackKind::Other,
        ] {
            let name = serde_json::to_value(kind).unwrap();
            let list = &by_kind[name.as_str().unwrap()];
            assert_eq!(
                *list,
                serde_json::to_value(TrackFlag::of_kind(kind)).unwrap()
            );
        }
    }

    /// D89: where each track stands, what the remux changes and where it can move, as the window
    /// shows it (the cases of the former `keptPositions`, `diffOf` and `movable` of the window).
    #[test]
    fn the_proposal_says_what_changes_and_where_tracks_can_move() {
        let mut surround = audio(2, "en");
        surround.channels = Some(6);
        let tracks = [
            video(),
            original_audio(1, "en"),
            surround,
            sub(3, "en", "English"),
            sub(4, "de", "Deutsch"),
            audio(5, "fr"),
        ];
        let p = propose_default(&tracks);
        assert_eq!(kept_ids(&p), [0, 2, 1, 4, 3]);
        let position = |id| {
            get(&p, id)
                .changes
                .position
                .map(|k| (k.in_file, k.proposed))
        };
        // Among the kept tracks only: the removed French audio does not count.
        assert_eq!(position(0), Some((1, 1)));
        assert_eq!(position(2), Some((3, 2)));
        assert_eq!(position(1), Some((2, 3)));
        assert!(!get(&p, 0).changes.moved);
        assert!(get(&p, 2).changes.moved && get(&p, 1).changes.moved);
        // A removed track changes nothing but being removed, and does not move.
        let removed = get(&p, 5);
        assert!(removed.changes.removed);
        assert_eq!(removed.changes.position, None);
        assert!(!removed.changes.language && !removed.changes.name);
        assert!(removed.changes.flags.is_empty());
        assert_eq!(removed.movable, Movable::default());
        // Moves stay within the kept tracks of a kind, as `move_track` does it.
        let movable = |id| {
            let m = get(&p, id).movable;
            (m.up, m.down)
        };
        assert_eq!(movable(0), (false, false));
        assert_eq!(movable(2), (false, true));
        assert_eq!(movable(1), (true, false));
        assert_eq!(movable(4), (false, true));
        assert_eq!(movable(3), (true, false));
        // `writes_change` and `changes` are one rule.
        for proposed in p.tracks.iter().filter(|t| t.keep) {
            let track = tracks.iter().find(|t| t.id == proposed.id).unwrap();
            let c = &proposed.changes;
            assert_eq!(
                writes_change(proposed, track),
                c.language || c.name || !c.flags.is_empty(),
                "track {}",
                proposed.id
            );
        }
    }

    #[test]
    fn changes_name_the_language_name_and_flags_that_differ() {
        let tracks = [video(), original_audio(1, "en"), sub(2, "en", "English")];
        let p = propose_edited(
            &tracks,
            &[
                (2, TrackChange::Language(Some(lang("de")))),
                (2, TrackChange::Forced(Some(true))),
            ],
        );
        let changes = &get(&p, 2).changes;
        assert!(changes.language);
        assert!(changes.flags.contains(&TrackFlag::Forced));
        // An empty name by hand is no title (D23): against a file with a title it is a change.
        let p = propose_edited(&tracks, &[(2, TrackChange::Name(Some(String::new())))]);
        assert!(get(&p, 2).changes.name);
        assert_eq!(get(&p, 2).name.value, None);
    }

    #[test]
    fn forced_on_video_or_audio_in_the_file_is_a_change_that_is_written() {
        // Blu-ray remuxes carry forced on the video and the main audio ("The Odyssey"). The
        // rules switch it off; the remux and Quick-Edit must write that, or mkvmerge copies it.
        let mut forced_video = video();
        forced_video.flags.forced = true;
        let mut forced_audio = original_audio(1, "en");
        forced_audio.flags.forced = true;
        let tracks = [forced_video, forced_audio, sub(2, "en", "English")];
        let p = propose_default(&tracks);
        for (id, track) in [(0, &tracks[0]), (1, &tracks[1])] {
            let proposed = get(&p, id);
            assert!(!proposed.forced.value, "track {id}");
            assert!(TrackFlag::Forced.written(track), "track {id}");
            assert!(
                proposed.changes.flags.contains(&TrackFlag::Forced),
                "track {id}"
            );
            assert!(writes_change(proposed, track), "track {id}");
        }
        // Without forced in the file nothing is written for it on audio: the table's flags stay.
        let plain = original_audio(1, "en");
        assert!(!TrackFlag::Forced.written(&plain));
        assert!(!TrackFlag::written_for(&plain).contains(&TrackFlag::Forced));
    }

    #[test]
    fn the_users_order_wins_within_a_kind() {
        let mut surround = audio(2, "en");
        surround.channels = Some(6);
        let tracks = [
            video(),
            original_audio(1, "en"),
            surround,
            sub(3, "en", "English"),
            sub(4, "de", "Deutsch"),
            audio(5, "fr"),
        ];
        // Rules: 5.1 before stereo; German full before English full; French audio removed.
        assert_eq!(kept_ids(&propose_default(&tracks)), [0, 2, 1, 4, 3]);

        let mut edits = FileEdits::default();
        edits.set_order(&tracks, TrackKind::Audio, vec![1, 2]);
        let p = propose_with(&tracks, &RuleSet::default(), None, &edits, "");
        assert_eq!(
            kept_ids(&p),
            [0, 1, 2, 4, 3],
            "subtitles keep the rules' order"
        );
        assert!(get(&p, 1).position_manual && get(&p, 2).position_manual);
        assert!(!get(&p, 4).position_manual);
        // The default follows the order: the first kept English audio track.
        assert!(get(&p, 1).default.value && !get(&p, 2).default.value);

        // A track kept later stands behind the ordered ones.
        edits.change(&tracks, 5, TrackChange::Keep(Some(true)));
        let p = propose_with(&tracks, &RuleSet::default(), None, &edits, "");
        assert_eq!(kept_ids(&p), [0, 1, 2, 5, 4, 3]);
        assert!(!get(&p, 5).position_manual);
    }

    #[test]
    fn a_removed_track_in_the_users_order_stays_removed() {
        let tracks = [video(), original_audio(1, "en"), audio(2, "fr")];
        let mut edits = FileEdits::default();
        edits.set_order(&tracks, TrackKind::Audio, vec![2, 1]);
        let p = propose_with(&tracks, &RuleSet::default(), None, &edits, "");
        assert_eq!(kept_ids(&p), [0, 1]);
        assert_eq!(removed_ids(&p), [2]);
        assert!(!get(&p, 2).position_manual);
    }

    // --- Names from templates (D24) ----------------------------------------------------------

    fn name_of(p: &Proposal, id: u32) -> Option<&str> {
        get(p, id).name.value.as_deref()
    }

    #[test]
    fn tracks_are_named_from_the_templates() {
        let mut surround = audio(2, "en");
        surround.channels = Some(6);
        let mut commentary = audio(3, "en");
        commentary.flags.commentary = true;
        let mut opus = audio(4, "ja");
        opus.codec = "Opus".to_owned();
        let mut sdh = sub(6, "de", "Deutsch");
        sdh.flags.hearing_impaired = true;
        let tracks = [
            video(),
            original_audio(1, "en"),
            surround,
            commentary,
            opus,
            sub(5, "en", "English [Forced]"),
            sdh,
            sub(7, "pt-BR", "Português (Brasil)"),
            sub(8, "", ""),
        ];
        let p = propose_with(
            &tracks,
            &RuleSet::default(),
            None,
            &FileEdits::default(),
            "Film (2020)",
        );
        assert_eq!(name_of(&p, 0), Some("Film (2020)"));
        assert_eq!(get(&p, 0).name.reason.as_deref(), Some("The file name"));
        assert_eq!(name_of(&p, 1), Some("English AC3 2.0"));
        assert_eq!(name_of(&p, 2), Some("English AC3 5.1"));
        assert_eq!(name_of(&p, 3), Some("English Commentary AC3 2.0"));
        assert_eq!(name_of(&p, 4), Some("Japanese Opus 2.0"));
        assert_eq!(name_of(&p, 5), Some("Forced English"));
        assert_eq!(name_of(&p, 6), Some("SDH German"));
        // No other region of Portuguese among the subtitles: the region goes (D179).
        assert_eq!(name_of(&p, 7), Some("Full Portuguese"));
        assert_eq!(name_of(&p, 8), Some("Full"));
        assert_eq!(
            get(&p, 5).name.reason.as_deref(),
            Some("Template \"Forced {language}\"")
        );
        assert_eq!(get(&p, 5).name.in_file.as_deref(), Some("English [Forced]"));
    }

    // --- Region in names only when needed (D179) -------------------------------------------------

    fn region_tracks() -> Vec<Track> {
        vec![
            video(),
            original_audio(1, "en-US"),
            sub(2, "en-US", ""),
            sub(3, "en-GB", ""),
            sub(4, "de-CH", ""),
            sub(5, "pt-BR", ""),
            sub(6, "pt", ""),
            sub(7, "zh-Hant-TW", ""),
        ]
    }

    fn region_names(rules: &RuleSet) -> Vec<Option<String>> {
        let p = propose_with(&region_tracks(), rules, None, &FileEdits::default(), "");
        (1..=7)
            .map(|id| name_of(&p, id).map(str::to_owned))
            .collect()
    }

    #[test]
    fn a_region_shows_only_where_the_file_has_another_one() {
        let keep_all = RuleSet {
            profiles: Vec::new(),
            ..RuleSet::default()
        };
        assert_eq!(
            region_names(&keep_all),
            [
                // en-GB is a subtitle: another kind does not count.
                Some("English AC3 2.0".to_owned()),
                Some("Full English (US)".to_owned()),
                Some("Full English (GB)".to_owned()),
                Some("Full German".to_owned()),
                // `pt` has no region, so `pt-BR` is the only region of Portuguese.
                Some("Full Portuguese".to_owned()),
                Some("Full Portuguese".to_owned()),
                // The script stays.
                Some("Full Chinese (Hant)".to_owned()),
            ]
        );

        let mut listed = keep_all.clone();
        listed.naming.regions_always = vec![LanguageTag::canonical("pt-BR")];
        let names = region_names(&listed);
        assert_eq!(names[4].as_deref(), Some("Full Portuguese (BR)"));
        assert_eq!(names[3].as_deref(), Some("Full German"));

        let mut off = keep_all;
        off.naming.regions_only_when_needed = false;
        let names = region_names(&off);
        assert_eq!(names[0].as_deref(), Some("English (US) AC3 2.0"));
        assert_eq!(names[3].as_deref(), Some("Full German (CH)"));
        assert_eq!(names[6].as_deref(), Some("Full Chinese (Hant-TW)"));
    }

    #[test]
    fn a_language_set_by_hand_counts_for_the_region() {
        let keep_all = RuleSet {
            profiles: Vec::new(),
            ..RuleSet::default()
        };
        let tracks = region_tracks();
        // en-GB set to en: English has one region left among the subtitles.
        let edits = edited(
            &tracks,
            &[(3, TrackChange::Language(Some(LanguageTag::canonical("en"))))],
        );
        let p = propose_with(&tracks, &keep_all, None, &edits, "");
        assert_eq!(name_of(&p, 2), Some("Full English"));
        assert_eq!(name_of(&p, 3), Some("Full English"));
    }

    #[test]
    fn the_language_preview_lists_codes_with_their_names() {
        let keep_all = RuleSet {
            profiles: Vec::new(),
            ..RuleSet::default()
        };
        let both = region_tracks();
        let only_us = vec![video(), sub(1, "en-US", ""), sub(2, "zh-Hant", "")];
        let p_both = propose_with(&both, &keep_all, None, &FileEdits::default(), "");
        let p_us = propose_with(&only_us, &keep_all, None, &FileEdits::default(), "");
        let mut naming = keep_all.naming.clone();
        naming.regions_always = vec![LanguageTag::canonical("pt-BR")];
        let rows = preview_language_names(
            &naming,
            [(both.as_slice(), &p_both), (only_us.as_slice(), &p_us)],
        );
        let short: Vec<(&str, &str, LanguageNameReason, u32, u32)> = rows
            .iter()
            .map(|r| {
                (
                    r.code.as_str(),
                    r.name.as_str(),
                    r.reason,
                    r.files,
                    r.region_kept_in,
                )
            })
            .collect();
        use LanguageNameReason::*;
        assert_eq!(
            short,
            [
                ("de-CH", "German", RegionLeftOut, 1, 0),
                ("en-GB", "English", RegionLeftOut, 1, 1),
                // In both files; the region stays in the one with en-GB among the subtitles.
                ("en-US", "English", RegionLeftOut, 2, 1),
                ("pt-BR", "Portuguese (BR)", Listed, 1, 0),
                ("zh-Hant", "Chinese (Hant)", NoRegion, 1, 0),
                ("zh-Hant-TW", "Chinese (Hant)", RegionLeftOut, 1, 0),
            ]
        );

        naming.regions_only_when_needed = false;
        let off = preview_language_names(&naming, [(only_us.as_slice(), &p_us)]);
        assert_eq!(off[0].name, "English (US)");
        assert_eq!(off[0].reason, SwitchedOff);
    }

    #[test]
    fn names_follow_the_users_changes() {
        let tracks = [
            video(),
            original_audio(1, "en"),
            sub(2, "en", "English [Forced]"),
        ];
        let p = propose_edited(
            &tracks,
            &[
                (2, TrackChange::Forced(Some(false))),
                (1, TrackChange::Language(Some(lang("de")))),
            ],
        );
        // Not forced any more: a full subtitle; the audio track is German now.
        assert_eq!(name_of(&p, 2), Some("Full English"));
        assert_eq!(name_of(&p, 1), Some("German AC3 2.0"));
        // A name set by hand wins over the template.
        let p = propose_edited(&tracks, &[(2, TrackChange::Name(Some("Signs".to_owned())))]);
        assert_eq!(name_of(&p, 2), Some("Signs"));
    }

    #[test]
    fn unknown_codecs_and_channel_counts_keep_their_names() {
        let mut odd = audio(1, "en");
        odd.codec = "ALAC".to_owned();
        odd.channels = Some(3);
        let mut none = audio(2, "en");
        none.channels = None;
        let p = propose_default(&[video(), odd, none]);
        assert_eq!(name_of(&p, 1), Some("English ALAC 2.1"));
        assert_eq!(name_of(&p, 2), Some("English AC3"));
        let naming = RuleSet::default().naming;
        assert_eq!(naming.channels_label(10), "10 ch");
        assert_eq!(
            naming.codec_label(TrackKind::Audio, "dts-hd master audio"),
            "DTS-HD MA"
        );
    }

    #[test]
    fn every_track_carries_codec_and_channels_by_the_names_of_the_rules() {
        let mut odd = audio(2, "en");
        odd.codec = "ALAC".to_owned();
        odd.channels = Some(10);
        let mut surround = audio(1, "en");
        surround.channels = Some(6);
        let mut pgs = sub(3, "en", "");
        pgs.codec = "HDMV PGS".to_owned();
        let p = propose_default(&[video(), surround, odd, pgs]);
        // Subtitles show their format (D45).
        assert_eq!(get(&p, 3).codec, "PGS");
        let audio = get(&p, 1);
        assert_eq!(
            (audio.codec.as_str(), audio.channels.as_deref()),
            ("AC3", Some("5.1"))
        );
        let odd = get(&p, 2);
        assert_eq!(
            (odd.codec.as_str(), odd.channels.as_deref()),
            ("ALAC", Some("10 ch"))
        );
        assert_eq!(get(&p, 0).channels, None);
    }

    #[test]
    fn e_ac_3_with_atmos_is_named_and_ranked_as_atmos() {
        // mkvmerge says "E-AC-3" for both; only ffprobe's profile tells Atmos (D178).
        let e_ac_3 = |id: u32, profile: Option<&str>| {
            let mut t = audio(id, "en");
            t.codec = "E-AC-3".to_owned();
            t.channels = Some(6);
            t.audio_profile = profile.map(str::to_owned);
            t
        };
        let tracks = [
            video(),
            e_ac_3(1, None),
            e_ac_3(2, Some("Dolby Digital Plus + Dolby Atmos")),
        ];
        let p = propose_default(&tracks);
        // The default rules keep the best English track: Atmos beats the same channels without.
        assert_eq!(kept_ids(&p), [0, 2]);
        assert_eq!(get(&p, 2).codec, "EAC3 Atmos");
        assert_eq!(get(&p, 1).codec, "EAC3");
        assert_eq!(
            get(&p, 2).name.value.as_deref(),
            Some("English EAC3 Atmos 5.1")
        );
    }

    #[test]
    fn other_naming_rules_for_the_video_track() {
        use crate::rules::VideoNaming;
        let tracks = [
            track(0, TrackKind::Video, "en", "Old title"),
            original_audio(1, "en"),
        ];
        let mut rules = RuleSet::default();
        rules.naming.video = VideoNaming::Keep;
        let p = propose_with(&tracks, &rules, None, &FileEdits::default(), "Film");
        assert_eq!(name_of(&p, 0), Some("Old title"));
        assert_eq!(get(&p, 0).name.reason, None);
        rules.naming.video = VideoNaming::Template("Video {language}".to_owned());
        let p = propose_with(&tracks, &rules, None, &FileEdits::default(), "Film");
        assert_eq!(name_of(&p, 0), Some("Video English"));
    }

    // --- Language correction (D25) -----------------------------------------------------------

    #[test]
    fn a_title_names_the_language_of_a_track_without_one() {
        // Unknown original: the fallback keeps German full subtitles.
        let tracks = [video(), audio(1, "de"), sub(2, "", "Deutsch")];
        let p = propose_default(&tracks);
        let t = get(&p, 2);
        assert!(t.keep, "{}", t.keep_reason);
        assert_eq!(t.language.value.as_deref(), Some("de"));
        assert_eq!(t.language.in_file, None);
        assert_eq!(
            t.language.reason.as_deref(),
            Some("Title contains \"deutsch\"")
        );
        assert!(!t.language.manual);
        assert_eq!(name_of(&p, 2), Some("Full German"));
    }

    #[test]
    fn the_correction_needs_a_track_without_language_and_a_whole_word() {
        let mut video_titled = track(0, TrackKind::Video, "", "German Release");
        video_titled.language = None;
        let tracks = [
            video_titled,
            audio(1, "en"),
            sub(2, "en", "Deutsch"),
            sub(3, "", "Germany"),
        ];
        let p = propose_default(&tracks);
        assert_eq!(get(&p, 0).language.value, None, "never the video track");
        assert_eq!(get(&p, 2).language.value.as_deref(), Some("en"), "has one");
        assert_eq!(get(&p, 3).language.value, None, "not a whole word");
    }

    #[test]
    fn a_language_set_by_hand_wins_over_the_correction() {
        let tracks = [video(), audio(1, "de"), sub(2, "", "English")];
        let p = propose_edited(&tracks, &[(2, TrackChange::Language(Some(lang("fr"))))]);
        let t = get(&p, 2);
        assert_eq!(t.language.value.as_deref(), Some("fr"));
        assert_eq!(t.language.reason.as_deref(), Some("Set by you"));
    }

    // --- Dub filter and duplicate formats (D25) ----------------------------------------------

    fn sub_in(id: u32, language: &str, name: &str, codec: &str) -> Track {
        let mut t = sub(id, language, name);
        t.codec = codec.to_owned();
        t
    }

    #[test]
    fn of_the_same_name_and_language_the_preferred_format_stays() {
        let tracks = [
            video(),
            audio(1, "de"),
            sub_in(2, "de", "Deutsch", "HDMV PGS"),
            sub_in(3, "de", "Deutsch", "SubRip/SRT"),
            sub_in(4, "en", "English", "SubStationAlpha"),
        ];
        let p = propose_default(&tracks);
        // Both German ones are "Full German": SRT before PGS. English is another language.
        assert_eq!(kept_ids(&p), [0, 1, 3, 4]);
        assert_eq!(
            get(&p, 2).keep_reason,
            "Removed: track 3 has the same name and language in a preferred format (SRT)"
        );
    }

    #[test]
    fn the_format_placeholder_names_the_format_and_keeps_the_duplicate_check() {
        let tracks = [
            video(),
            audio(1, "de"),
            sub_in(2, "de", "Deutsch", "HDMV PGS"),
            sub_in(3, "de", "Deutsch", "SubRip/SRT"),
            sub_in(4, "en", "English", "S_TEXT/WEBVTT"),
        ];
        let mut rules = RuleSet::default();
        rules.naming.subtitles.full = "Full {language} ({format})".to_owned();
        // With a profile the format in the name does not make them different: SRT stays (D130).
        let p = propose(&tracks, &rules);
        assert_eq!(kept_ids(&p), [0, 1, 3, 4]);
        assert_eq!(
            get(&p, 2).keep_reason,
            "Removed: track 3 has the same name and language in a preferred format (SRT)"
        );
        assert_eq!(get(&p, 3).name.value.as_deref(), Some("Full German (SRT)"));
        // A codec not in the list keeps mkvmerge's name, as in the table.
        assert_eq!(
            get(&p, 4).name.value.as_deref(),
            Some("Full English (S_TEXT/WEBVTT)")
        );

        // Without a profile both stay, and the format tells them apart.
        rules.profiles.clear();
        let p = propose(&tracks, &rules);
        assert_eq!(kept_ids(&p), [0, 1, 2, 3, 4]);
        assert_eq!(get(&p, 2).name.value.as_deref(), Some("Full German (PGS)"));
    }

    #[test]
    fn of_the_same_format_the_first_stays() {
        let tracks = [
            video(),
            audio(1, "de"),
            sub_in(2, "de", "Deutsch", "SubRip/SRT"),
            sub_in(3, "de", "Deutsch (Quelle 2)", "SubRip/SRT"),
            sub_in(4, "de", "", "S_TEXT/WEBVTT"),
            sub_in(5, "de", "", "S_TEXT/WEBVTT"),
        ];
        let p = propose_default(&tracks);
        assert_eq!(removed_ids(&p), [3, 4, 5]);
        assert_eq!(
            get(&p, 3).keep_reason,
            "Removed: track 2 has the same name, language and format and comes first"
        );
        // An unranked format loses to a ranked one.
        assert!(get(&p, 4).keep_reason.contains("preferred format (SRT)"));
    }

    #[test]
    fn duplicates_kept_by_hand_stay() {
        let tracks = [
            video(),
            audio(1, "de"),
            sub_in(2, "de", "Deutsch", "SubRip/SRT"),
            sub_in(3, "de", "Deutsch", "HDMV PGS"),
        ];
        let p = propose_edited(&tracks, &[(3, TrackChange::Keep(Some(true)))]);
        assert_eq!(kept_ids(&p), [0, 1, 2, 3]);
    }

    #[test]
    fn subtitles_for_a_dub_are_removed_unless_kept_by_hand() {
        let tracks = [video(), audio(1, "de"), sub(2, "de", "Deutsch (Dubbed)")];
        let p = propose_default(&tracks);
        assert_eq!(get(&p, 2).keep_reason, "Removed: title contains \"dubbed\"");
        let p = propose_edited(&tracks, &[(2, TrackChange::Keep(Some(true)))]);
        assert!(get(&p, 2).keep);
    }

    // --- Sources of the reasons (D54) ---------------------------------------------------------

    fn profile_at(rules: &RuleSet, name: &str) -> Option<ReasonSource> {
        rules
            .profiles
            .iter()
            .position(|p| p.name == name)
            .map(|i| ReasonSource::Profile {
                index: u32::try_from(i).unwrap_or(u32::MAX),
            })
    }

    #[test]
    fn profile_reasons_name_the_profile_and_fixed_rules_nothing() {
        let mut german_audio = audio(1, "de");
        german_audio.flags.default = true;
        let mut forced_en = sub(5, "en", "English");
        forced_en.flags.forced = true;
        let tracks = [
            video(),
            german_audio,
            original_audio(2, "en"),
            sub(3, "fr", "Français"),
            sub(4, "de", "Deutsch"),
            forced_en,
        ];
        let p = propose_default(&tracks);
        let english = profile_at(&RuleSet::default(), "English original");
        assert!(english.is_some());
        assert_eq!(
            p.profile_index.map(|index| ReasonSource::Profile { index }),
            english
        );

        // Slots of the profile: kept, removed, default on a default slot, no default slot.
        assert_eq!(get(&p, 2).keep_source, english);
        assert_eq!(
            get(&p, 3).keep_source,
            english,
            "{}",
            get(&p, 3).keep_reason
        );
        assert_eq!(get(&p, 2).default.source, english);
        // Fixed rules and the file: no setting to open.
        assert_eq!(get(&p, 0).keep_source, None, "video tracks are always kept");
        assert_eq!(get(&p, 0).default.source, None, "first kept video track");
        assert_eq!(
            get(&p, 1).default.source,
            None,
            "another track is the default"
        );
        assert_eq!(
            get(&p, 5).subtitle_kind_source,
            None,
            "forced flag in the file"
        );
        // The original language is the file's, set in its own dialog.
        assert!(get(&p, 5).original.value);
        assert_eq!(
            get(&p, 5).original.source,
            Some(ReasonSource::OriginalLanguage)
        );
        // Names from the templates, per kind; "no hint" points at the keywords.
        assert_eq!(get(&p, 0).name.source, Some(ReasonSource::VideoName));
        assert_eq!(get(&p, 2).name.source, Some(ReasonSource::AudioNames));
        assert_eq!(get(&p, 4).name.source, Some(ReasonSource::SubtitleNames));
        assert_eq!(
            get(&p, 4).subtitle_kind_source,
            Some(ReasonSource::SubtitleKeywords)
        );
    }

    #[test]
    fn the_switch_for_unlisted_tracks_and_a_missing_profile_point_at_all_profiles() {
        let rules = RuleSet {
            unlisted: Unlisted::Keep,
            ..RuleSet::default()
        };
        let p = propose(&[video(), audio(1, "fr"), original_audio(2, "en")], &rules);
        assert_eq!(get(&p, 1).keep_source, Some(ReasonSource::Profiles));

        let mut rules = RuleSet::default();
        rules.profiles.retain(|p| !p.original_languages.is_empty());
        let p = propose(&[video(), audio(1, "fr")], &rules);
        assert_eq!(p.profile_index, None);
        assert_eq!(get(&p, 1).keep_source, Some(ReasonSource::Profiles));
    }

    #[test]
    fn keywords_cues_and_corrections_name_their_settings() {
        let tracks = [
            video(),
            original_audio(1, "en"),
            sub(2, "en", "English CC"),
            with_cues(sub(4, "en", "English"), 1450, "HDMV PGS"),
            with_cues(sub(5, "en", "English"), 42, "HDMV PGS"),
            sub(6, "", "Deutsch"),
        ];
        // English SDH stays beside the Full track 4 only without D129's option.
        let p = propose(&tracks, &rules_keeping_sdh());
        let keywords = Some(ReasonSource::SubtitleKeywords);
        assert_eq!(get(&p, 2).subtitle_kind_source, keywords);
        assert_eq!(get(&p, 2).hearing_impaired.source, keywords);
        let short = get(&p, 5);
        assert!(short.keep, "{}", short.keep_reason);
        assert_eq!(short.subtitle_kind_source, Some(ReasonSource::ForcedByCues));
        assert_eq!(short.forced.source, Some(ReasonSource::ForcedByCues));
        assert_eq!(
            get(&p, 6).language.source,
            Some(ReasonSource::LanguageCorrection)
        );
    }

    #[test]
    fn dub_and_duplicate_removals_name_their_settings() {
        let tracks = [
            video(),
            audio(1, "de"),
            sub(2, "de", "Deutsch (Dubbed)"),
            sub_in(3, "de", "Deutsch", "HDMV PGS"),
            sub_in(4, "de", "Deutsch", "SubRip/SRT"),
        ];
        let p = propose_default(&tracks);
        assert_eq!(get(&p, 2).keep_source, Some(ReasonSource::DubSubtitles));
        assert_eq!(get(&p, 3).keep_source, Some(ReasonSource::SubtitleFormats));
    }

    #[test]
    fn values_set_by_hand_have_no_setting() {
        let tracks = [video(), original_audio(1, "en"), sub(2, "en", "English CC")];
        let p = propose_edited(
            &tracks,
            &[
                (1, TrackChange::Keep(Some(true))),
                (2, TrackChange::Language(Some(lang("fr")))),
                (2, TrackChange::Name(Some("Mine".to_owned()))),
                (2, TrackChange::HearingImpaired(Some(true))),
                (2, TrackChange::Default(Some(true))),
            ],
        );
        let audio = get(&p, 1);
        assert_eq!(audio.keep_source, None, "{}", audio.keep_reason);
        let t = get(&p, 2);
        assert_eq!(t.language.source, None);
        assert_eq!(t.name.source, None);
        assert_eq!(t.hearing_impaired.source, None);
        assert_eq!(t.subtitle_kind_source, None);
        assert_eq!(t.default.source, None);
    }

    // --- Added subtitle files (D34 addendum) ----------------------------------------------------

    fn added(id: u32, language: &str, name: &str) -> Track {
        let mut t = sub(id, language, name);
        t.external = Some(crate::mkvmerge::ExternalSource {
            path: format!("copy-{id}.srt"),
            file_name: format!("Film.{language}.srt"),
            source_id: 0,
            charset: None,
            missing: false,
        });
        t
    }

    #[test]
    fn an_added_subtitle_file_stays_whatever_the_rules_or_a_keep_by_hand_say() {
        // English original: no slot takes French subtitles, so a track of the file goes.
        let own = [video(), original_audio(1, "en"), sub(2, "fr", "Français")];
        assert!(!get(&propose_default(&own), 2).keep);

        let tracks = [
            video(),
            original_audio(1, "en"),
            added(1000, "fr", "Français"),
        ];
        let p = propose_default(&tracks);
        let t = get(&p, 1000);
        assert!(t.keep, "{}", t.keep_reason);
        assert_eq!(t.keep_reason, "Kept: a subtitle file you added");
        assert_eq!(t.keep_source, None);
        // The rules still name it.
        assert_eq!(t.name.value.as_deref(), Some("Full French"));

        let p = propose_edited(&tracks, &[(1000, TrackChange::Keep(Some(false)))]);
        assert!(get(&p, 1000).keep, "only removing the file takes it away");
    }

    // --- SDH only without Full (D129) -------------------------------------------------------------

    /// English original keeps subtitles of these kinds: en SDH is slot 4.
    fn english(subs: Vec<Track>) -> Vec<Track> {
        let mut tracks = vec![video(), original_audio(1, "en")];
        tracks.extend(subs);
        tracks
    }

    #[test]
    fn sdh_goes_beside_a_kept_full_subtitle_in_its_language() {
        let tracks = english(vec![
            sub(2, "en-US", "English SDH"),
            sub(3, "en-GB", "English"),
            sub(4, "de", "Deutsch SDH"),
        ]);
        let p = propose_default(&tracks);
        let sdh = get(&p, 2);
        assert!(!sdh.keep);
        assert_eq!(
            sdh.keep_reason,
            "Removed: Full en-GB (track 3) is kept; slot 4 of English original takes SDH en only \
             without it"
        );
        assert_eq!(sdh.keep_source, Some(ReasonSource::Profile { index: 0 }));
        assert!(get(&p, 3).keep);
        // German has no Full track, so its SDH stays and says why.
        let german = get(&p, 4);
        assert!(german.keep);
        assert!(
            german.keep_reason.ends_with("no Full de is kept"),
            "{}",
            german.keep_reason
        );
    }

    #[test]
    fn sdh_stays_without_full_or_when_full_is_removed_by_hand() {
        let alone = propose_default(&english(vec![sub(2, "en", "English SDH")]));
        assert!(get(&alone, 2).keep, "{}", get(&alone, 2).keep_reason);

        let tracks = english(vec![sub(2, "en", "English SDH"), sub(3, "en", "English")]);
        let p = propose_edited(&tracks, &[(3, TrackChange::Keep(Some(false)))]);
        assert!(!get(&p, 3).keep);
        assert!(get(&p, 2).keep, "{}", get(&p, 2).keep_reason);
    }

    #[test]
    fn sdh_kept_by_hand_stays_beside_full() {
        let tracks = english(vec![sub(2, "en", "English SDH"), sub(3, "en", "English")]);
        let p = propose_edited(&tracks, &[(2, TrackChange::Keep(Some(true)))]);
        assert!(get(&p, 2).keep);
        assert_eq!(get(&p, 2).keep_reason, "Kept: set by you");
    }

    #[test]
    fn forced_subtitles_do_not_count_as_full() {
        let mut forced = sub(3, "en", "English");
        forced.flags.forced = true;
        let p = propose_default(&english(vec![sub(2, "en", "English SDH"), forced]));
        assert!(get(&p, 3).keep);
        assert!(get(&p, 2).keep, "{}", get(&p, 2).keep_reason);
    }

    #[test]
    fn an_added_full_subtitle_file_counts_as_kept() {
        let p = propose_default(&english(vec![
            sub(2, "en", "English SDH"),
            added(1000, "en", "English"),
        ]));
        assert!(get(&p, 1000).keep);
        assert!(!get(&p, 2).keep, "{}", get(&p, 2).keep_reason);
    }

    /// The default rules with every SDH slot keeping its tracks beside Full, as before D129.
    fn rules_keeping_sdh() -> RuleSet {
        let mut rules = RuleSet::default();
        for slot in rules.profiles.iter_mut().flat_map(|p| &mut p.subtitles) {
            slot.conditions.clear();
        }
        rules
    }

    #[test]
    fn without_the_option_sdh_stays_beside_full() {
        let tracks = english(vec![sub(2, "en", "English SDH"), sub(3, "en", "English")]);
        let p = propose(&tracks, &rules_keeping_sdh());
        assert!(get(&p, 2).keep);
        assert!(get(&p, 3).keep);
    }

    #[test]
    fn a_removed_sdh_track_does_not_become_the_default() {
        let mut rules = RuleSet::default();
        let subtitles = &mut rules.profiles[0].subtitles;
        assert_eq!(subtitles[3].kind, SubtitleKind::Sdh);
        for slot in subtitles.iter_mut() {
            slot.default = false;
        }
        subtitles[3].default = true;
        let tracks = english(vec![sub(2, "en", "English SDH"), sub(3, "en", "English")]);
        let p = propose(&tracks, &rules);
        assert!(!get(&p, 2).keep);
        assert!(!get(&p, 2).default.value);
        assert!(
            !get(&p, 3).default.value,
            "Full en is not on the default slot"
        );
    }

    // --- Slot conditions (D137) -------------------------------------------------------------------

    fn de_condition() -> rules::ConditionLanguage {
        rules::ConditionLanguage::Code(LanguageTag::canonical("de"))
    }

    /// Other original (profile 3) with English as a fall-back for German: audio slot 3 (en) and
    /// the English Full and SDH slots (2 and 4) only without German.
    fn other_with_english_fallback() -> RuleSet {
        let mut rules = RuleSet::default();
        let other = &mut rules.profiles[2];
        other.audio.push(rules::AudioSlot {
            language: LanguageRef::Code(LanguageTag::canonical("en")),
            default: false,
            conditions: vec![rules::AudioCondition {
                language: de_condition(),
            }],
            enabled: true,
            when_met: rules::WhenMet::Remove,
            best_only: false,
        });
        let fallback = rules::SubtitleCondition {
            language: de_condition(),
            kind: ConditionKind::FullOrSdh,
        };
        other.subtitles[1].conditions.push(fallback.clone());
        other.subtitles[3].conditions.push(fallback);
        rules
    }

    fn propose_rules_edited(
        tracks: &[Track],
        rules: &RuleSet,
        changes: &[(u32, TrackChange)],
    ) -> Proposal {
        propose_with(tracks, rules, None, &edited(tracks, changes), "")
    }

    // --- Tracks no slot takes, switched off (D138) ------------------------------------------------

    fn disabling() -> RuleSet {
        RuleSet {
            unlisted: Unlisted::Disable,
            ..RuleSet::default()
        }
    }

    #[test]
    fn tracks_no_slot_takes_stay_switched_off_after_the_slot_tracks() {
        let mut french = audio(1, "fr");
        french.flags.default = true;
        let tracks = [
            video(),
            french,
            original_audio(2, "en"),
            sub(3, "es", ""),
            sub(4, "en", ""),
        ];
        let p = propose(&tracks, &disabling());
        // Kept, each at the end of its kind, as with "Keep".
        assert_eq!(kept_ids(&p), [0, 2, 1, 4, 3]);
        for id in [1, 3] {
            let t = get(&p, id);
            assert!(
                t.keep_reason
                    .starts_with("Disabled: no slot of English original takes")
            );
            assert!(!t.enabled.value, "track {id}");
            assert_eq!(t.enabled.reason.as_deref(), Some(t.keep_reason.as_str()));
        }
        // The French track was the default in the file; the English one takes it.
        assert!(!get(&p, 1).default.value);
        assert!(get(&p, 2).default.value);
        for id in [0, 2, 4] {
            assert!(get(&p, id).enabled.value, "track {id}");
        }
        assert!(get(&p, 1).changes.flags.contains(&TrackFlag::Enabled));
        // "Keep" and "Remove" leave the flag alone, as before.
        let kept = propose(
            &tracks,
            &RuleSet {
                unlisted: Unlisted::Keep,
                ..RuleSet::default()
            },
        );
        assert!(get(&kept, 1).enabled.value && get(&kept, 3).enabled.value);
    }

    #[test]
    fn a_slot_track_the_file_switched_off_plays_again() {
        let mut english = original_audio(1, "en");
        english.flags.enabled = false;
        let tracks = [video(), english];
        // Whatever happens to tracks no slot takes (D180; before, only "Disable" switched it on).
        for unlisted in [Unlisted::Remove, Unlisted::Keep, Unlisted::Disable] {
            let p = propose(
                &tracks,
                &RuleSet {
                    unlisted,
                    ..RuleSet::default()
                },
            );
            let english = get(&p, 1);
            assert!(english.enabled.value, "{unlisted:?}");
            assert!(english.changes.flags.contains(&TrackFlag::Enabled));
            let reason = english.enabled.reason.as_deref().unwrap_or("");
            assert!(
                reason.starts_with("Switched on: slot 1 of English original (")
                    && reason.ends_with(") is enabled"),
                "{unlisted:?}: {reason}"
            );
        }
    }

    #[test]
    fn a_subtitle_on_an_enabled_slot_the_file_switched_off_plays_again() {
        let mut full = sub(2, "en", "");
        full.flags.enabled = false;
        let p = propose(
            &[video(), original_audio(1, "en"), full],
            &RuleSet::default(),
        );
        assert!(get(&p, 2).keep && get(&p, 2).enabled.value);
    }

    #[test]
    fn a_track_no_slot_takes_keeps_the_files_flag_with_keep() {
        let mut french = audio(2, "fr");
        french.flags.enabled = false;
        let tracks = [video(), original_audio(1, "en"), french];
        let p = propose(
            &tracks,
            &RuleSet {
                unlisted: Unlisted::Keep,
                ..RuleSet::default()
            },
        );
        assert!(get(&p, 2).keep && !get(&p, 2).enabled.value);
        assert!(!get(&p, 2).changes.flags.contains(&TrackFlag::Enabled));
    }

    #[test]
    fn a_switched_off_slot_or_the_user_keeps_a_track_off() {
        let mut english = original_audio(1, "en");
        english.flags.enabled = false;
        let tracks = [video(), english, audio(2, "de")];
        let mut rules = RuleSet::default();
        rules.profiles[0].audio[0].enabled = false;
        rules.profiles[0].audio[0].default = false;
        let p = propose(&tracks, &rules);
        assert!(!get(&p, 1).enabled.value);
        // Switched off by hand, it stays off on an enabled slot.
        let by_hand = propose_rules_edited(
            &tracks,
            &RuleSet::default(),
            &[(1, TrackChange::Enabled(Some(false)))],
        );
        assert!(!get(&by_hand, 1).enabled.value && get(&by_hand, 1).enabled.manual);
    }

    // --- Best only on audio slots (D181) ----------------------------------------------------------

    /// "English original" with Best only on both audio slots (en, de).
    fn best_only() -> RuleSet {
        let mut rules = RuleSet::default();
        for slot in &mut rules.profiles[0].audio {
            slot.best_only = true;
        }
        rules
    }

    fn sound(id: u32, language: &str, codec: &str, channels: u32, name: &str) -> Track {
        let mut t = if language == "en" {
            original_audio(id, language)
        } else {
            audio(id, language)
        };
        t.codec = codec.to_owned();
        t.channels = Some(channels);
        t.name = (!name.is_empty()).then(|| name.to_owned());
        t
    }

    /// "The Odyssey": DTS-HD MA and AC3 in English, DTS and AC3 in German, all 5.1.
    fn odyssey() -> [Track; 5] {
        [
            video(),
            sound(1, "en", "DTS-HD Master Audio", 6, "BTM DTS-HD Master"),
            sound(2, "en", "AC-3", 6, "BTM DD 5.1"),
            sound(7, "de", "DTS", 6, "BTM DTS 5.1"),
            sound(8, "de", "AC-3", 6, "BTM DD 5.1"),
        ]
    }

    #[test]
    fn best_only_removes_the_worse_copy_of_each_language() {
        let p = propose(&odyssey(), &best_only());
        assert_eq!(kept_ids(&p), [0, 1, 7]);
        assert_eq!(
            get(&p, 2).keep_reason,
            "Removed: track 1 (DTS-HD Master Audio, 6 channels) is a better copy of the same sound; slot 1 of English original (audio en) keeps the best only"
        );
        assert!(
            get(&p, 8)
                .keep_reason
                .starts_with("Removed: track 7 (DTS, 6 channels)")
        );
        // Off, as in rules stored before: all stay.
        assert_eq!(
            kept_ids(&propose(&odyssey(), &RuleSet::default())),
            [0, 1, 2, 7, 8]
        );
    }

    #[test]
    fn best_only_takes_atmos_before_the_same_codec_without() {
        let mut atmos = sound(1, "en", "E-AC-3", 6, "BTM DDP5.1 Atmos");
        atmos.audio_profile = Some("Dolby Digital Plus + Dolby Atmos".to_owned());
        let plain = sound(2, "en", "E-AC-3", 6, "BTM DDP5.1");
        let p = propose(&[video(), plain, atmos], &best_only());
        assert_eq!(kept_ids(&p), [0, 1]);
    }

    #[test]
    fn best_only_keeps_stereo_next_to_surround() {
        // A 2.0 track may be the original mix; it only gives way to one with the same channels.
        let tracks = [
            video(),
            sound(1, "en", "TrueHD Atmos", 8, ""),
            sound(2, "en", "AC-3", 6, ""),
            sound(3, "en", "AC-3", 2, ""),
            sound(4, "en", "FLAC", 2, ""),
        ];
        let p = propose(&tracks, &best_only());
        // AC3 5.1 goes next to TrueHD 7.1, AC3 2.0 next to FLAC 2.0.
        assert_eq!(kept_ids(&p), [0, 1, 4]);
        // A better format with fewer channels does not push out the one with more.
        let tracks = [
            video(),
            sound(1, "en", "FLAC", 2, ""),
            sound(2, "en", "AC-3", 6, ""),
        ];
        assert_eq!(kept_ids(&propose(&tracks, &best_only())), [0, 2, 1]);
    }

    #[test]
    fn best_only_keeps_another_version_by_its_title() {
        let tracks = [
            video(),
            sound(1, "en", "AC-3", 6, ""),
            sound(7, "de", "DTS", 6, "Kinosynchro DTS"),
            sound(8, "de", "AC-3", 6, "TV-Synchro AC3"),
        ];
        let p = propose(&tracks, &best_only());
        assert!(get(&p, 7).keep && get(&p, 8).keep);
    }

    #[test]
    fn best_only_takes_the_first_of_equal_copies_and_leaves_commentary() {
        let mut commentary = sound(3, "en", "AC-3", 6, "");
        commentary.flags.commentary = true;
        let tracks = [
            video(),
            sound(1, "en", "AC-3", 6, ""),
            sound(2, "en", "AC-3", 6, ""),
            commentary,
        ];
        let p = propose(&tracks, &best_only());
        assert!(get(&p, 1).keep && !get(&p, 2).keep && get(&p, 3).keep);
    }

    #[test]
    fn best_only_leaves_what_you_kept() {
        let p = propose_rules_edited(
            &odyssey(),
            &best_only(),
            &[(2, TrackChange::Keep(Some(true)))],
        );
        assert!(get(&p, 2).keep && !get(&p, 8).keep);
    }

    #[test]
    fn sound_title_drops_only_format_and_channels() {
        assert_eq!(sound_title(Some("BTM DD 5.1")), "btm");
        assert_eq!(sound_title(Some("BTM DTS-HD Master")), "btm");
        assert_eq!(sound_title(Some("BTM DDP5.1 Atmos")), "btm");
        assert_eq!(
            sound_title(Some("English (AC3, 640kbps, 5.1ch)")),
            "english"
        );
        assert_eq!(sound_title(Some("Dutch 2ch")), "dutch");
        assert_eq!(sound_title(Some("BTM DDP5.1 ES")), "btm es");
        assert_eq!(sound_title(None), "");
    }

    #[test]
    fn not_every_audio_track_is_switched_off() {
        let mut stereo = audio(1, "fr");
        stereo.channels = Some(2);
        let mut surround = audio(2, "it");
        surround.channels = Some(6);
        // Unknown original: the fallback takes German audio only, which the file lacks.
        let p = propose(&[video(), stereo, surround], &disabling());
        assert_eq!(kept_ids(&p), [0, 2, 1]);
        assert!(get(&p, 2).enabled.value);
        assert!(
            get(&p, 2)
                .keep_reason
                .contains("otherwise no audio track would play")
        );
        assert!(!get(&p, 1).enabled.value);
    }

    #[test]
    fn the_users_default_or_enabled_switches_a_track_on() {
        let tracks = [
            video(),
            audio(1, "fr"),
            original_audio(2, "en"),
            sub(3, "es", ""),
        ];
        let p = propose_rules_edited(
            &tracks,
            &disabling(),
            &[
                (1, TrackChange::Default(Some(true))),
                (3, TrackChange::Enabled(Some(true))),
            ],
        );
        assert!(get(&p, 1).enabled.value && get(&p, 1).default.value);
        assert!(
            get(&p, 1)
                .keep_reason
                .ends_with("but you made it the default")
        );
        assert!(get(&p, 3).enabled.value && get(&p, 3).enabled.manual);
        assert!(get(&p, 3).keep_reason.ends_with("but you switched it on"));
        // Switched off by hand: stays off, even on a slot.
        let p = propose_rules_edited(
            &tracks,
            &disabling(),
            &[(2, TrackChange::Enabled(Some(false)))],
        );
        assert!(!get(&p, 2).enabled.value && get(&p, 2).enabled.manual);
    }

    #[test]
    fn a_switched_off_track_does_not_count_for_a_condition() {
        let tracks = [
            video(),
            original_audio(1, "ja"),
            audio(2, "de"),
            audio(3, "en"),
        ];
        let mut rules = other_with_english_fallback();
        // No slot takes German audio any more.
        let de = LanguageRef::Code(LanguageTag::canonical("de"));
        rules.profiles[2].audio.retain(|slot| slot.language != de);
        // Kept as it is, German counts: the English fallback goes.
        rules.unlisted = Unlisted::Keep;
        assert_eq!(kept_ids(&propose(&tracks, &rules)), [0, 1, 2]);
        // Switched off, it does not: English stays and plays.
        rules.unlisted = Unlisted::Disable;
        let p = propose(&tracks, &rules);
        assert_eq!(kept_ids(&p), [0, 1, 3, 2]);
        assert!(get(&p, 3).enabled.value);
        assert!(!get(&p, 2).enabled.value);
    }

    #[test]
    fn a_switched_off_track_has_no_language_warning() {
        let tracks = [video(), original_audio(1, "en"), sub(2, "", "")];
        let unknown = |rules: &RuleSet| propose(&tracks, rules).unknown_languages;
        // A subtitle without language takes no slot of English original.
        assert_eq!(
            unknown(&RuleSet {
                unlisted: Unlisted::Keep,
                ..RuleSet::default()
            }),
            [2]
        );
        assert!(unknown(&disabling()).is_empty());
    }

    // --- Switched-off slots, conditions that switch off (D139) ------------------------------------

    /// English original with its English Full slot (7) switched off.
    fn english_full_off() -> RuleSet {
        let mut rules = RuleSet::default();
        rules.profiles[0].subtitles[6].enabled = false;
        rules
    }

    fn order(proposal: &Proposal) -> Vec<u32> {
        proposal.tracks.iter().map(|t| t.id).collect()
    }

    #[test]
    fn a_switched_off_slot_keeps_its_tracks_in_place_and_off() {
        let tracks = [
            video(),
            original_audio(1, "en"),
            sub(2, "en", ""),
            sub(3, "de", ""),
        ];
        let on = propose_default(&tracks);
        let p = propose(&tracks, &english_full_off());
        assert_eq!(kept_ids(&p), kept_ids(&on));
        assert_eq!(order(&p), order(&on));
        let full = get(&p, 2);
        assert!(
            full.keep_reason
                .starts_with("Disabled: slot 7 of English original (")
                && full.keep_reason.ends_with(") is switched off"),
            "{}",
            full.keep_reason
        );
        assert!(!full.enabled.value && !full.default.value);
        assert!(get(&on, 2).enabled.value);
        assert!(get(&p, 3).enabled.value);
    }

    #[test]
    fn of_switched_off_duplicates_one_stays() {
        let tracks = [
            video(),
            original_audio(1, "en"),
            sub_in(2, "en", "English", "SubRip/SRT"),
            sub_in(3, "en", "English", "SubRip/SRT"),
        ];
        let rules = english_full_off();
        let p = propose(&tracks, &rules);
        assert_eq!(removed_ids(&p), [3]);
        assert_eq!(
            get(&p, 3).keep_reason,
            "Removed: track 2 has the same name, language and format and comes first"
        );
        assert!(get(&p, 2).keep && !get(&p, 2).enabled.value);
        // One switched on by hand plays; the switched-off one does not push it out, nor the
        // other way round.
        let edits = edited(&tracks, &[(3, TrackChange::Enabled(Some(true)))]);
        let p = propose_with(&tracks, &rules, None, &edits, "");
        assert_eq!(kept_ids(&p), [0, 1, 2, 3]);
        assert!(!get(&p, 2).enabled.value && get(&p, 3).enabled.value);
    }

    #[test]
    fn a_switched_off_default_slot_gives_no_default() {
        let mut rules = RuleSet::default();
        rules.profiles[0].audio[0].enabled = false;
        let mut english = original_audio(1, "en");
        english.flags.default = true;
        let p = propose(&[video(), english, audio(2, "de")], &rules);
        assert_eq!(kept_ids(&p), [0, 1, 2]);
        assert!(!get(&p, 1).enabled.value && !get(&p, 1).default.value);
        // German plays, but its slot is not the default slot.
        assert!(get(&p, 2).enabled.value && !get(&p, 2).default.value);
    }

    #[test]
    fn a_met_condition_can_switch_off_instead_of_remove() {
        let tracks = [
            video(),
            original_audio(1, "ja"),
            audio(2, "de"),
            audio(3, "en"),
            sub(4, "de", "Deutsch"),
            sub(5, "en", "English"),
            sub(6, "en", "English SDH"),
        ];
        let mut rules = other_with_english_fallback();
        rules.profiles[2].audio[2].when_met = rules::WhenMet::Disable;
        rules.profiles[2].subtitles[1].when_met = rules::WhenMet::Disable;
        let p = propose(&tracks, &rules);
        assert_eq!(kept_ids(&p), [0, 1, 2, 3, 4, 5]);
        assert_eq!(
            get(&p, 3).keep_reason,
            "Disabled: audio de (track 2) is kept; slot 3 of Other original takes audio en only \
             without it"
        );
        assert!(!get(&p, 3).enabled.value);
        assert!(
            get(&p, 5)
                .keep_reason
                .starts_with("Disabled: Full de (track 4) is kept")
        );
        assert!(!get(&p, 5).enabled.value);
        // The SDH slot still removes, as before.
        assert!(get(&p, 6).keep_reason.starts_with("Removed: "));
    }

    #[test]
    fn a_switched_off_track_on_the_default_slot_is_not_the_default() {
        let mut rules = RuleSet::default();
        // English Forced is the default slot; it switches off beside German Forced.
        let forced = &mut rules.profiles[0].subtitles[0];
        forced.conditions = vec![rules::SubtitleCondition {
            language: rules::ConditionLanguage::Code(LanguageTag::canonical("de")),
            kind: ConditionKind::Forced,
        }];
        forced.when_met = rules::WhenMet::Disable;
        let tracks = [
            video(),
            original_audio(1, "en"),
            sub(2, "en", "Forced"),
            sub(3, "de", "Forced"),
        ];
        let p = propose(&tracks, &rules);
        assert!(!get(&p, 2).enabled.value && !get(&p, 2).default.value);
        assert!(
            !get(&p, 3).default.value,
            "German Forced is not on the default slot"
        );
    }

    #[test]
    fn the_users_default_keeps_a_switched_off_slot_track_on() {
        let tracks = [video(), original_audio(1, "en"), sub(2, "en", "")];
        let p = propose_rules_edited(
            &tracks,
            &english_full_off(),
            &[(2, TrackChange::Default(Some(true)))],
        );
        assert!(get(&p, 2).enabled.value && get(&p, 2).default.value);
        assert!(
            get(&p, 2)
                .keep_reason
                .ends_with("is switched off, but you made it the default")
        );
    }

    #[test]
    fn switching_off_every_audio_slot_still_leaves_one_playing() {
        let mut rules = RuleSet::default();
        for slot in &mut rules.profiles[0].audio {
            slot.enabled = false;
        }
        let mut surround = original_audio(1, "en");
        surround.channels = Some(6);
        let mut stereo = audio(2, "de");
        stereo.channels = Some(2);
        let p = propose(&[video(), surround, stereo], &rules);
        assert!(get(&p, 1).enabled.value);
        assert_eq!(
            get(&p, 1).keep_reason,
            "Kept: audio en would be switched off, but otherwise no audio track would play"
        );
        assert!(!get(&p, 2).enabled.value);
    }

    #[test]
    fn a_switched_off_slot_does_not_count_for_a_condition() {
        let tracks = [
            video(),
            original_audio(1, "ja"),
            audio(2, "de"),
            audio(3, "en"),
        ];
        let mut rules = other_with_english_fallback();
        // The German audio slot is off: English, the fallback, plays.
        rules.profiles[2].audio[1].enabled = false;
        let p = propose(&tracks, &rules);
        assert_eq!(kept_ids(&p), [0, 1, 2, 3]);
        assert!(!get(&p, 2).enabled.value);
        assert!(get(&p, 3).enabled.value);
    }

    #[test]
    fn a_switched_off_slot_with_conditions_keeps_saying_so() {
        let mut rules = RuleSet::default();
        // English SDH, only without English Full, switched off.
        rules.profiles[0].subtitles[3].enabled = false;
        let p = propose(
            &[
                video(),
                original_audio(1, "en"),
                sub(2, "en", "English SDH"),
            ],
            &rules,
        );
        assert!(
            get(&p, 2)
                .keep_reason
                .starts_with("Disabled: slot 4 of English original"),
            "{}",
            get(&p, 2).keep_reason
        );
        assert!(!get(&p, 2).enabled.value);
    }

    #[test]
    fn a_fallback_slot_goes_when_the_file_keeps_the_other_language() {
        let tracks = [
            video(),
            original_audio(1, "ja"),
            audio(2, "de"),
            audio(3, "en"),
            sub(4, "de", "Deutsch"),
            sub(5, "en", "English"),
            sub(6, "en", "English SDH"),
        ];
        let p = propose(&tracks, &other_with_english_fallback());
        assert_eq!(kept_ids(&p), [0, 1, 2, 4]);
        assert_eq!(
            get(&p, 3).keep_reason,
            "Removed: audio de (track 2) is kept; slot 3 of Other original takes audio en only \
             without it"
        );
        assert_eq!(
            get(&p, 3).keep_source,
            Some(ReasonSource::Profile { index: 2 })
        );
        assert_eq!(
            get(&p, 5).keep_reason,
            "Removed: Full de (track 4) is kept; slot 2 of Other original takes Full en only \
             without it"
        );
        // All conditions look at what was kept before any applied: English SDH goes beside the
        // English Full track, although that goes too.
        assert_eq!(
            get(&p, 6).keep_reason,
            "Removed: Full en (track 5) is kept; slot 4 of Other original takes SDH en only \
             without it"
        );
    }

    #[test]
    fn a_fallback_slot_keeps_its_tracks_without_the_other_language() {
        let tracks = [
            video(),
            original_audio(1, "ja"),
            audio(2, "en"),
            sub(3, "en", "English"),
            sub(4, "en", "English SDH"),
        ];
        let p = propose(&tracks, &other_with_english_fallback());
        assert_eq!(
            get(&p, 2).keep_reason,
            "Kept: slot 3 of Other original (audio en), no audio de is kept"
        );
        assert_eq!(
            get(&p, 3).keep_reason,
            "Kept: slot 2 of Other original (Full en), no Full or SDH de is kept"
        );
        assert!(!get(&p, 4).keep, "{}", get(&p, 4).keep_reason);
    }

    #[test]
    fn full_or_sdh_counts_both_and_full_only_full() {
        let tracks = [
            video(),
            original_audio(1, "ja"),
            sub(2, "de", "Deutsch SDH"),
            sub(3, "en", "English"),
        ];
        let mut rules = other_with_english_fallback();
        let p = propose(&tracks, &rules);
        assert!(get(&p, 2).keep, "{}", get(&p, 2).keep_reason);
        assert_eq!(
            get(&p, 3).keep_reason,
            "Removed: SDH de (track 2) is kept; slot 2 of Other original takes Full en only \
             without it"
        );
        rules.profiles[2].subtitles[1].conditions[0].kind = ConditionKind::Full;
        let p = propose(&tracks, &rules);
        assert_eq!(
            get(&p, 3).keep_reason,
            "Kept: slot 2 of Other original (Full en), no Full de is kept"
        );
    }

    #[test]
    fn the_other_language_removed_by_hand_does_not_count() {
        let tracks = [
            video(),
            original_audio(1, "ja"),
            audio(2, "de"),
            audio(3, "en"),
        ];
        let rules = other_with_english_fallback();
        let p = propose_rules_edited(&tracks, &rules, &[(2, TrackChange::Keep(Some(false)))]);
        assert_eq!(kept_ids(&p), [0, 1, 3]);
        // Kept by hand, the fall-back stays beside German.
        let p = propose_rules_edited(&tracks, &rules, &[(3, TrackChange::Keep(Some(true)))]);
        assert_eq!(kept_ids(&p), [0, 1, 2, 3]);
        assert_eq!(get(&p, 3).keep_reason, "Kept: set by you");
    }

    #[test]
    fn audio_commentary_does_not_count() {
        let mut commentary = audio(2, "de");
        commentary.flags.commentary = true;
        let tracks = [video(), original_audio(1, "ja"), commentary, audio(3, "en")];
        let p = propose(&tracks, &other_with_english_fallback());
        assert!(get(&p, 3).keep, "{}", get(&p, 3).keep_reason);
    }

    #[test]
    fn an_added_subtitle_file_counts_for_a_condition() {
        let tracks = [
            video(),
            original_audio(1, "ja"),
            sub(2, "en", "English"),
            added(1000, "de", "Deutsch"),
        ];
        let p = propose(&tracks, &other_with_english_fallback());
        assert!(!get(&p, 2).keep, "{}", get(&p, 2).keep_reason);
    }

    #[test]
    fn a_condition_on_the_original_language_waits_for_it() {
        let mut rules = RuleSet::default();
        let other = &mut rules.profiles[2];
        other.subtitles.push(rules::SubtitleSlot {
            language: LanguageRef::Original,
            kind: SubtitleKind::Full,
            default: false,
            conditions: Vec::new(),
            enabled: true,
            when_met: rules::WhenMet::Remove,
        });
        other.subtitles[1].conditions = vec![rules::SubtitleCondition {
            language: rules::ConditionLanguage::Original,
            kind: ConditionKind::Full,
        }];
        let english_and_japanese = |audio_track: Track| {
            [
                video(),
                audio_track,
                sub(2, "en", "English"),
                sub(3, "ja", "日本語"),
            ]
        };
        // Japanese original: its Full subtitle is kept, so English goes.
        let p = propose(&english_and_japanese(original_audio(1, "ja")), &rules);
        assert!(get(&p, 3).keep);
        assert_eq!(
            get(&p, 2).keep_reason,
            "Removed: Full ja (track 3) is kept; slot 2 of Other original takes Full en only \
             without it"
        );
        // Original language unknown: the condition is skipped and English stays as a slot keeps it.
        let p = propose(&english_and_japanese(audio(1, "")), &rules);
        assert_eq!(
            get(&p, 2).keep_reason,
            "Kept: slot 2 of Other original (Full en)"
        );
    }

    fn norwegian(language: &str) -> GivenOriginal {
        GivenOriginal {
            language: lang(language),
            reason: "TMDB".to_owned(),
        }
    }

    #[test]
    fn norwegian_written_forms_count_as_norwegian() {
        // A series TMDB calls "no" whose audio says "nob" (Bokmal), as in the user's library.
        let tracks = [
            video(),
            audio(1, "nob"),
            audio(2, "de"),
            sub(3, "nb-NO", ""),
        ];
        let p = propose_with(
            &tracks,
            &RuleSet::default(),
            Some(norwegian("no")),
            &FileEdits::default(),
            "",
        );
        let nb = get(&p, 1);
        assert_eq!(nb.language.value.as_deref(), Some("no"));
        assert_eq!(nb.language.in_file.as_deref(), Some("nb"));
        assert_eq!(nb.language.reason.as_deref(), Some("nb counts as no"));
        assert_eq!(nb.language.source, Some(ReasonSource::LanguageMapping));
        assert!(nb.keep, "{}", nb.keep_reason);
        assert!(nb.original.value);
        assert_eq!(get(&p, 3).language.value.as_deref(), Some("no-NO"));
        assert_eq!(get(&p, 2).language.source, None);
        // Without the table the track is not in the original language.
        let rules = RuleSet {
            language_mappings: Vec::new(),
            ..RuleSet::default()
        };
        let p = propose_with(
            &tracks,
            &rules,
            Some(norwegian("no")),
            &FileEdits::default(),
            "",
        );
        assert_eq!(get(&p, 1).language.value.as_deref(), Some("nb"));
        assert!(!get(&p, 1).original.value);
    }

    #[test]
    fn a_language_set_by_hand_wins_over_the_table() {
        let tracks = [video(), audio(1, "nb")];
        let edits = edited(&tracks, &[(1, TrackChange::Language(Some(lang("nn"))))]);
        let p = propose_with(
            &tracks,
            &RuleSet::default(),
            Some(norwegian("no")),
            &edits,
            "",
        );
        let track = get(&p, 1);
        assert_eq!(track.language.value.as_deref(), Some("nn"));
        assert!(track.language.manual);
        assert_ne!(track.language.source, Some(ReasonSource::LanguageMapping));
    }

    #[test]
    fn a_mapped_original_language_matches_tracks_of_the_language_it_counts_as() {
        let tracks = [video(), audio(1, "no"), audio(2, "de")];
        let p = propose_with(
            &tracks,
            &RuleSet::default(),
            Some(norwegian("nb")),
            &FileEdits::default(),
            "",
        );
        assert_eq!(
            p.original_language.as_ref().map(LanguageTag::as_str),
            Some("no")
        );
        assert_eq!(p.original_language_reason, "TMDB (nb counts as no)");
        assert!(get(&p, 1).original.value);
        // A title word still only names a language for tracks the file gives none.
        let corrected = propose_default(&[video(), sub(1, "", "English")]);
        assert_eq!(
            get(&corrected, 1).language.source,
            Some(ReasonSource::LanguageCorrection)
        );
    }
}
