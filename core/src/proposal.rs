//! Track proposals (D22): which tracks of a file to keep, in which order, with which flags, and
//! why. A pure function of the analysed tracks and the rules; it reads no file and keeps no state,
//! so it can be computed again whenever the rules change.

use std::collections::HashMap;

use serde::Serialize;
use specta::Type;

use crate::language::{self, LanguageTag};
use crate::mkvmerge::{Track, TrackKind};
use crate::rules::{self, ForcedByCues, Keywords, LanguageRef, Profile, RuleSet, SubtitleKind};

/// A proposed flag value; `reason` says which rule set it, `None` when it stays as in the file
/// without a rule having a say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Decision {
    pub value: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackProposal {
    /// The track's mkvmerge ID (its position in the file).
    pub id: u32,
    pub keep: bool,
    pub keep_reason: String,
    /// Subtitles: the kind Muxo takes the track for.
    pub subtitle_kind: Option<SubtitleKind>,
    pub subtitle_kind_reason: Option<String>,
    pub default: Decision,
    pub forced: Decision,
    pub hearing_impaired: Decision,
    pub commentary: Decision,
    pub original: Decision,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Proposal {
    /// Name of the profile that applies; `None` if none does (the tracks then stay as they are).
    pub profile: Option<String>,
    pub profile_reason: String,
    pub original_language: Option<LanguageTag>,
    pub original_language_reason: String,
    /// Every track in the proposed order: kept ones first (video, audio, subtitles, other), then
    /// the removed ones in the same order.
    pub tracks: Vec<TrackProposal>,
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
    propose_with(tracks, rules, None)
}

/// Like [`propose`]; a `given` original language wins over the file's Original flag.
pub fn propose_with(tracks: &[Track], rules: &RuleSet, given: Option<GivenOriginal>) -> Proposal {
    let (original, original_reason) = match given {
        Some(given) => (Some(given.language), given.reason),
        None => original_language(tracks),
    };
    let (profile, profile_reason) = choose_profile(rules, original.as_ref());
    let cue_hints = forced_by_cues(tracks, rules.forced_by_cues);

    let mut infos: Vec<Info<'_>> = tracks
        .iter()
        .enumerate()
        .map(|(index, track)| {
            Info::new(track, index, original.as_ref(), &rules.keywords, &cue_hints)
        })
        .collect();

    let Some(profile) = profile else {
        return Proposal {
            profile: None,
            profile_reason,
            original_language: original,
            original_language_reason: original_reason,
            tracks: infos
                .iter()
                .map(|info| info.unchanged(true, "Kept: no profile applies"))
                .collect(),
        };
    };

    for info in &mut infos {
        info.slot = match info.track.kind {
            TrackKind::Audio => audio_slot(profile, info, original.as_ref()),
            TrackKind::Subtitles => subtitle_slot(profile, info, original.as_ref()),
            TrackKind::Video | TrackKind::Other => None,
        };
    }
    let keep = decide_keep(&infos, profile, rules.remove_unlisted);

    let mut order: Vec<usize> = (0..infos.len()).collect();
    order.sort_by_key(|&i| (!keep[i].0, infos[i].sort_key()));

    let defaults = choose_defaults(&infos, &order, &keep, profile);
    let tracks = order
        .iter()
        .map(|&i| {
            let info = &infos[i];
            let (kept, keep_reason) = &keep[i];
            if !kept {
                return info.unchanged(false, keep_reason);
            }
            info.kept(keep_reason, defaults.get(&i).cloned(), original.as_ref())
        })
        .collect();

    Proposal {
        profile: Some(profile.name.clone()),
        profile_reason,
        original_language: original,
        original_language_reason: original_reason,
        tracks,
    }
}

/// What the rules need to know about one track.
struct Info<'a> {
    track: &'a Track,
    /// Position in the file.
    index: usize,
    /// The track's language; an audio track without one counts as the original language.
    language: Option<LanguageTag>,
    /// Subtitles: kind and why.
    subtitle_kind: Option<(SubtitleKind, String)>,
    /// Keyword or flag that marks the track as hearing impaired or commentary.
    sdh_hint: Option<String>,
    commentary_hint: Option<String>,
    /// Index of the profile slot the track matches, and whether that slot may become default.
    slot: Option<(usize, bool, String)>,
}

impl<'a> Info<'a> {
    fn new(
        track: &'a Track,
        index: usize,
        original: Option<&LanguageTag>,
        keywords: &Keywords,
        cue_hints: &HashMap<u32, String>,
    ) -> Info<'a> {
        let own_language = language::of_track(track);
        let language = match (&own_language, track.kind) {
            (None, TrackKind::Audio) => original.cloned(),
            _ => own_language,
        };
        let title = track.name.as_deref().unwrap_or("");
        let sdh_hint =
            rules::find_keyword(title, &keywords.sdh).map(|k| format!("Title contains \"{k}\""));
        let commentary_hint = if track.flags.commentary {
            Some("Commentary flag set in the file".to_owned())
        } else {
            rules::find_keyword(title, &keywords.commentary)
                .map(|k| format!("Title contains \"{k}\""))
        };
        let subtitle_kind = (track.kind == TrackKind::Subtitles)
            .then(|| subtitle_kind(track, keywords, cue_hints.get(&track.id)));
        Info {
            track,
            index,
            language,
            subtitle_kind,
            sdh_hint,
            commentary_hint,
            slot: None,
        }
    }

    fn is_commentary(&self) -> bool {
        self.commentary_hint.is_some()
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

    /// The track's flags as they are in the file, with the decision to keep or remove it.
    fn unchanged(&self, keep: bool, keep_reason: &str) -> TrackProposal {
        let flags = &self.track.flags;
        let same = |value: bool| Decision {
            value,
            reason: None,
        };
        TrackProposal {
            id: self.track.id,
            keep,
            keep_reason: keep_reason.to_owned(),
            subtitle_kind: self.subtitle_kind.as_ref().map(|(k, _)| *k),
            subtitle_kind_reason: self.subtitle_kind.as_ref().map(|(_, r)| r.clone()),
            default: same(flags.default),
            forced: same(flags.forced),
            hearing_impaired: same(flags.hearing_impaired),
            commentary: same(flags.commentary),
            original: same(flags.original),
        }
    }

    /// The proposal for a kept track. `default` is `None` for tracks the default rule does not
    /// cover (kind "other").
    fn kept(
        &self,
        keep_reason: &str,
        default: Option<Decision>,
        original: Option<&LanguageTag>,
    ) -> TrackProposal {
        let flags = &self.track.flags;
        let kind = self.track.kind;
        let subtitle_kind = self.subtitle_kind.as_ref().map(|(k, _)| *k);
        let media = matches!(kind, TrackKind::Audio | TrackKind::Subtitles);

        let forced = match kind {
            TrackKind::Subtitles => add_flag(
                flags.forced,
                subtitle_kind == Some(SubtitleKind::Forced),
                self.subtitle_kind.as_ref().map(|(_, r)| r.as_str()),
            ),
            TrackKind::Audio | TrackKind::Video if flags.forced => Decision {
                value: false,
                reason: Some("Forced applies to subtitles only".to_owned()),
            },
            _ => keep_flag(flags.forced),
        };
        let hearing_impaired = if media {
            add_flag(
                flags.hearing_impaired,
                self.sdh_hint.is_some(),
                self.sdh_hint.as_deref(),
            )
        } else {
            keep_flag(flags.hearing_impaired)
        };
        let commentary = if media {
            add_flag(
                flags.commentary,
                self.is_commentary(),
                self.commentary_hint.as_deref(),
            )
        } else {
            keep_flag(flags.commentary)
        };
        let own_language = language::of_track(self.track);
        let in_original = match (original, &own_language) {
            (Some(original), Some(language)) => original.covers(language),
            _ => false,
        };
        let original_reason =
            original.map(|o| format!("The track is in the original language ({o})"));
        let original = add_flag(flags.original, in_original, original_reason.as_deref());

        TrackProposal {
            id: self.track.id,
            keep: true,
            keep_reason: keep_reason.to_owned(),
            subtitle_kind,
            subtitle_kind_reason: self.subtitle_kind.as_ref().map(|(_, r)| r.clone()),
            default: default.unwrap_or_else(|| keep_flag(flags.default)),
            forced,
            hearing_impaired,
            commentary,
            original,
        }
    }
}

fn keep_flag(value: bool) -> Decision {
    Decision {
        value,
        reason: None,
    }
}

/// A flag the rules may set but never take away: a flag set in the file stays.
fn add_flag(in_file: bool, suggested: bool, reason: Option<&str>) -> Decision {
    if !in_file && suggested {
        Decision {
            value: true,
            reason: reason.map(str::to_owned),
        }
    } else {
        keep_flag(in_file)
    }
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

fn subtitle_kind(
    track: &Track,
    keywords: &Keywords,
    cue_hint: Option<&String>,
) -> (SubtitleKind, String) {
    let title = track.name.as_deref().unwrap_or("");
    let keyword = |list: &[String]| {
        rules::find_keyword(title, list).map(|k| format!("Title contains \"{k}\""))
    };
    if track.flags.forced {
        return (
            SubtitleKind::Forced,
            "Forced flag set in the file".to_owned(),
        );
    }
    if let Some(reason) = keyword(&keywords.forced) {
        return (SubtitleKind::Forced, reason);
    }
    if let Some(reason) = cue_hint {
        return (SubtitleKind::Forced, reason.clone());
    }
    if track.flags.hearing_impaired {
        return (
            SubtitleKind::Sdh,
            "Hearing-impaired flag set in the file".to_owned(),
        );
    }
    if let Some(reason) = keyword(&keywords.sdh) {
        return (SubtitleKind::Sdh, reason);
    }
    if track.flags.commentary {
        return (
            SubtitleKind::Commentary,
            "Commentary flag set in the file".to_owned(),
        );
    }
    if let Some(reason) = keyword(&keywords.commentary) {
        return (SubtitleKind::Commentary, reason);
    }
    (
        SubtitleKind::Full,
        "No forced, SDH or commentary hint".to_owned(),
    )
}

// --- Forced by cue count ---------------------------------------------------------------------
// Kept in two small functions so that comparing across formats later (e.g. SRT with PGS/2) only
// changes `cue_value` and `cue_group`.

/// The value a subtitle is compared by. For now its entry count as is: formats are not mixed
/// (see `cue_group`), because PGS stores about two packets per line (show and clear).
fn cue_value(track: &Track) -> Option<u32> {
    track.cues
}

/// Which subtitles are compared with each other: same language and same codec. A subtitle
/// without a language is not compared.
fn cue_group(track: &Track) -> Option<(LanguageTag, String)> {
    Some((language::of_track(track)?, track.codec.clone()))
}

fn cue_text(track: &Track, value: u32) -> String {
    let tilde = if track.cues_estimated { "~" } else { "" };
    format!("{tilde}{value}")
}

/// Subtitles with far fewer entries than the longest one of their group, with the reason.
fn forced_by_cues(tracks: &[Track], rule: ForcedByCues) -> HashMap<u32, String> {
    let subtitles: Vec<(&Track, (LanguageTag, String), u32)> = tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Subtitles)
        .filter_map(|t| Some((t, cue_group(t)?, cue_value(t)?)))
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

/// Per track: kept or not, and why ("Kept: …" / "Removed: …").
fn decide_keep(
    infos: &[Info<'_>],
    profile: &Profile,
    remove_unlisted: bool,
) -> Vec<(bool, String)> {
    let mut keep: Vec<(bool, String)> = infos
        .iter()
        .map(|info| match (info.track.kind, &info.slot) {
            (TrackKind::Video, _) => (true, "Kept: video tracks are always kept".to_owned()),
            (TrackKind::Other, _) => (
                true,
                "Kept: not a video, audio or subtitle track".to_owned(),
            ),
            (_, Some((i, _, label))) => (
                true,
                format!("Kept: slot {} of {} ({label})", i + 1, profile.name),
            ),
            (_, None) if remove_unlisted => (
                false,
                format!(
                    "Removed: no slot of {} takes {}",
                    profile.name,
                    describe(info)
                ),
            ),
            (_, None) => (
                true,
                format!(
                    "Kept: no slot of {} takes {}, but unlisted tracks are not removed",
                    profile.name,
                    describe(info)
                ),
            ),
        })
        .collect();

    // Never remove every audio track: keep the best one (most channels, then file order).
    let audio: Vec<usize> = (0..infos.len())
        .filter(|&i| infos[i].track.kind == TrackKind::Audio)
        .collect();
    if !audio.is_empty() && audio.iter().all(|&i| !keep[i].0) {
        let best = audio
            .iter()
            .copied()
            .max_by_key(|&i| (audio_score(infos[i].track), std::cmp::Reverse(i)));
        if let Some(best) = best {
            keep[best] = (
                true,
                format!(
                    "Kept: no slot of {} takes {}, but otherwise no audio track would remain",
                    profile.name,
                    describe(&infos[best])
                ),
            );
        }
    }
    keep
}

/// Default flags of kept video, audio and subtitle tracks, by index into `infos`: the first kept
/// video track, and the first kept audio and subtitle track on a default slot.
fn choose_defaults(
    infos: &[Info<'_>],
    order: &[usize],
    keep: &[(bool, String)],
    profile: &Profile,
) -> HashMap<usize, Decision> {
    let mut defaults = HashMap::new();
    for kind in [TrackKind::Video, TrackKind::Audio, TrackKind::Subtitles] {
        let kept: Vec<usize> = order
            .iter()
            .copied()
            .filter(|&i| keep[i].0 && infos[i].track.kind == kind)
            .collect();
        let chosen = kept.iter().copied().find(|&i| match kind {
            TrackKind::Video => true,
            _ => infos[i]
                .slot
                .as_ref()
                .is_some_and(|(_, default, _)| *default),
        });
        let noun = match kind {
            TrackKind::Video => "video",
            TrackKind::Audio => "audio",
            _ => "subtitle",
        };
        for i in kept {
            let in_file = infos[i].track.flags.default;
            let decision = if Some(i) == chosen {
                let reason = match &infos[i].slot {
                    Some((_, _, label)) => {
                        format!(
                            "First kept {noun} track on a default slot of {} ({label})",
                            profile.name
                        )
                    }
                    None => format!("First kept {noun} track"),
                };
                Decision {
                    value: true,
                    reason: Some(reason),
                }
            } else if in_file {
                let reason = match chosen {
                    Some(c) => format!("Track {} is the default {noun} track", infos[c].track.id),
                    None => format!(
                        "No kept {noun} track is on a default slot of {}",
                        profile.name
                    ),
                };
                Decision {
                    value: false,
                    reason: Some(reason),
                }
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
    let codec = track.codec.to_lowercase();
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
            remove_unlisted: false,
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
            remove_unlisted: false,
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
        let p = propose_with(&tracks, &RuleSet::default(), Some(given));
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
        let p = propose_with(&tracks, &RuleSet::default(), Some(given));
        assert_eq!(p.profile.as_deref(), Some("English original"));
        assert_eq!(kept_ids(&p), [0, 1, 2]);
        assert!(get(&p, 1).original.value);
        assert_eq!(
            get(&p, 1).original.reason.as_deref(),
            Some("The track is in the original language (en)")
        );
    }
}
