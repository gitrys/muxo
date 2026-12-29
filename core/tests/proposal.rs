//! Track proposals (D22) on the analysed tracks of the real fixtures. Needs mkvmerge.
//!
//! Most fixtures carry no Original flag, so their original language is unknown and the fallback
//! profile applies. Where a test needs a known original language, it sets the flag on the
//! analysed tracks, as a manual choice (MVP 3c) or TMDB (MVP 6) will do later.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::edits::FileEdits;
use muxo_core::language::LanguageTag;
use muxo_core::mkvmerge::Track;
use muxo_core::platform;
use muxo_core::proposal::{self, Proposal, TrackProposal};
use muxo_core::rules::{AudioSlot, LanguageRef, Profile, RuleSet, SubtitleKind, SubtitleSlot};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn tracks_of(relative: &str) -> Vec<Track> {
    let mkvmerge = platform::find_tool(&muxo_core::mkvmerge::TOOL, &[repo_root()])
        .unwrap_or_else(|e| panic!("{e} These tests need mkvmerge, see tests/fixtures/README.md."));
    let tools = AnalysisTools {
        mkvmerge: Ok(mkvmerge),
        ffprobe: None,
    };
    let file = repo_root().join("tests").join("fixtures").join(relative);
    analysis::analyze_file(&tools, &file, None).unwrap()
}

/// The tracks of `relative` with the Original flag set on track `id`.
fn with_original(relative: &str, id: u32) -> Vec<Track> {
    let mut tracks = tracks_of(relative);
    tracks
        .iter_mut()
        .find(|t| t.id == id)
        .unwrap()
        .flags
        .original = true;
    tracks
}

fn kept(p: &Proposal) -> Vec<u32> {
    p.tracks.iter().filter(|t| t.keep).map(|t| t.id).collect()
}

fn removed(p: &Proposal) -> Vec<u32> {
    p.tracks.iter().filter(|t| !t.keep).map(|t| t.id).collect()
}

fn get(p: &Proposal, id: u32) -> &TrackProposal {
    p.tracks.iter().find(|t| t.id == id).unwrap()
}

/// Ids of the kept tracks the proposal makes default.
fn defaults(p: &Proposal) -> Vec<u32> {
    p.tracks
        .iter()
        .filter(|t| t.keep && t.default.value)
        .map(|t| t.id)
        .collect()
}

fn tag(s: &str) -> LanguageTag {
    LanguageTag::parse(s).unwrap()
}

#[test]
fn english_movie_with_known_original_language() {
    // Audio EN 5.1 (1), DE 5.1 (2), FR 2.0 (3); subtitles EN Forced (4), EN Full (5), DE Full
    // (6), FR Full (7).
    let p = proposal::propose(
        &with_original("movies/test-en-movie.mkv", 1),
        &RuleSet::default(),
    );
    assert_eq!(p.profile.as_deref(), Some("English original"));
    assert_eq!(kept(&p), [0, 1, 2, 4, 6, 5]);
    assert_eq!(removed(&p), [3, 7]);
    assert_eq!(defaults(&p), [0, 1, 4]);
    assert_eq!(get(&p, 4).subtitle_kind, Some(SubtitleKind::Forced));
    assert!(get(&p, 5).original.value && get(&p, 4).original.value);
    assert!(!get(&p, 6).original.value);
}

#[test]
fn english_movie_without_original_flag_falls_back() {
    // Unknown original language: the fallback takes German; English and French stay until the
    // language is known, as either may be the original (D227).
    let p = proposal::propose(&tracks_of("movies/test-en-movie.mkv"), &RuleSet::default());
    assert_eq!(p.profile.as_deref(), Some("Other original"));
    assert_eq!(p.original_language, None);
    assert_eq!(kept(&p), [0, 2, 1, 3, 6, 5]);
    assert_eq!(p.maybe_original, [1, 3]);
    assert_eq!(defaults(&p), [0, 6]);
}

#[test]
fn german_movie_keeps_german_only() {
    // Audio DE 5.1 (1), EN 5.1 (2), DE 2.0 (3); subtitles DE Forced (4), DE Full (5), EN Full (6).
    let p = proposal::propose(
        &with_original("movies/test-de-movie.mkv", 1),
        &RuleSet::default(),
    );
    assert_eq!(p.profile.as_deref(), Some("German original"));
    assert_eq!(kept(&p), [0, 1, 3, 4, 5]);
    assert_eq!(removed(&p), [2, 6]);
    assert_eq!(defaults(&p), [0, 1, 4]);
    // The German full subtitle was default in the file; the forced one takes over.
    assert!(!get(&p, 5).default.value);
    assert!(
        get(&p, 5).default.reason.is_some(),
        "was default in the file"
    );
}

#[test]
fn the_flag_from_the_file_makes_the_original_language() {
    // Mandarin (1, Original flag), Cantonese (2), English (3); subtitles zh-Hans, zh-Hant, en.
    let p = proposal::propose(&tracks_of("edge/original-zh.mkv"), &RuleSet::default());
    assert_eq!(p.original_language, Some(tag("zh")));
    assert_eq!(p.profile.as_deref(), Some("Other original"));
    // Cantonese is not the original language, though the legacy code calls both "chi".
    assert_eq!(kept(&p), [0, 1, 6]);
    assert_eq!(defaults(&p), [0, 1]);
}

#[test]
fn anime_keeps_japanese_audio_and_german_and_english_subtitles() {
    let p = proposal::propose(&tracks_of("edge/anime-ja.mkv"), &RuleSet::default());
    assert_eq!(p.original_language, Some(tag("ja")));
    // Audio ja (1) stays, en (2) goes; subtitles: Full de (5) before Full en (3); the English
    // "Signs & Songs" (4, forced flag) has no slot in this profile.
    assert_eq!(kept(&p), [0, 1, 5, 3]);
    assert_eq!(removed(&p), [2, 4]);
    assert_eq!(defaults(&p), [0, 1, 5]);
}

#[test]
fn real_world_titles_get_their_kinds() {
    // 2 "" en, 3 "English (SDH)" HI flag, 4 "English [Forced]" forced, 5 "Deutsch (Erzwungen)"
    // forced, 6 "Deutsch" HI flag only, 7 "Español (Latinoamérica)".
    let p = proposal::propose(
        &with_original("edge/real-world-titles.mkv", 1),
        &RuleSet::default(),
    );
    let kinds: Vec<_> = (2..=7).map(|id| get(&p, id).subtitle_kind).collect();
    use SubtitleKind::*;
    assert_eq!(
        kinds,
        [
            Some(Full),
            Some(Sdh),
            Some(Forced),
            Some(Forced),
            Some(Sdh),
            Some(Full)
        ]
    );
    // English profile: Forced en, Forced de, SDH de, Full en; Spanish goes, and SDH en goes
    // beside the kept Full en (D129). German has no Full track, so its SDH stays.
    assert_eq!(kept(&p), [0, 1, 4, 5, 6, 2]);
    assert_eq!(removed(&p), [3, 7]);
    assert_eq!(defaults(&p), [0, 1, 4]);
}

#[test]
fn more_channels_come_first_within_a_language() {
    // FLAC 7.1 (1), AC-3 5.1 (2), AC-3 2.0 (3), AAC 1.0 (4), all English.
    let p = proposal::propose(
        &with_original("movies/test-multi-channel-en.mkv", 4),
        &RuleSet::default(),
    );
    assert_eq!(kept(&p), [0, 1, 2, 3, 4]);
    assert_eq!(defaults(&p), [0, 1]);
}

#[test]
fn without_any_slot_the_best_audio_track_stays() {
    // A Japanese original, only English audio: the fallback takes none of it.
    let p = proposal::propose_with(
        &tracks_of("movies/test-multi-channel-en.mkv"),
        &RuleSet::default(),
        Some(proposal::GivenOriginal {
            language: tag("ja"),
            reason: "Set by you".to_owned(),
        }),
        &FileEdits::default(),
        "Film",
    );
    assert_eq!(kept(&p), [0, 1]);
    assert!(
        get(&p, 1)
            .keep_reason
            .contains("no audio track would remain")
    );
}

#[test]
fn profiles_tell_language_variants_apart() {
    // Audio pt-BR (1), pt (2), es-419 (3), es-ES (4); subtitles pt-BR (5), es-419 (6), zh-Hans
    // (7), zh-Hant (8), yue (9), de-CH (10), ar, ja, ko, ru (11-14).
    let rules = RuleSet {
        profiles: vec![Profile {
            name: "Brazilian".to_owned(),
            preset: None,
            original_languages: vec![tag("pt-BR")],
            audio: vec![AudioSlot {
                language: LanguageRef::Original,
                default: true,
                conditions: Vec::new(),
                enabled: true,
                best_only: false,
            }],
            subtitles: vec![
                SubtitleSlot {
                    language: LanguageRef::Code(tag("pt-BR")),
                    kind: SubtitleKind::Full,
                    default: false,
                    conditions: Vec::new(),
                    enabled: true,
                },
                SubtitleSlot {
                    language: LanguageRef::Code(tag("de")),
                    kind: SubtitleKind::Full,
                    default: false,
                    conditions: Vec::new(),
                    enabled: true,
                },
                SubtitleSlot {
                    language: LanguageRef::Code(tag("zh-Hant")),
                    kind: SubtitleKind::Full,
                    default: false,
                    conditions: Vec::new(),
                    enabled: true,
                },
            ],
        }],
        ..RuleSet::default()
    };
    let p = proposal::propose(&with_original("edge/language-variants.mkv", 1), &rules);
    assert_eq!(p.profile.as_deref(), Some("Brazilian"));
    // pt-BR audio, not European Portuguese; "de" takes de-CH; zh-Hant, not zh-Hans or yue.
    assert_eq!(kept(&p), [0, 1, 5, 10, 8]);
}

#[test]
fn every_track_appears_once() {
    for file in [
        "movies/test-en-movie.mkv",
        "movies/test-subtitle-types.mkv",
        "edge/many-languages.mkv",
        "edge/many-tracks.mkv",
        "edge/untagged.mkv",
    ] {
        let tracks = tracks_of(file);
        let p = proposal::propose(&tracks, &RuleSet::default());
        let mut ids: Vec<u32> = p.tracks.iter().map(|t| t.id).collect();
        ids.sort_unstable();
        let expected: Vec<u32> = tracks.iter().map(|t| t.id).collect();
        assert_eq!(ids, expected, "{file}");
        assert!(p.tracks.iter().all(|t| !t.keep_reason.is_empty()), "{file}");
    }
}

// --- Names from templates (D24) --------------------------------------------------------------

fn names(p: &Proposal, ids: &[u32]) -> Vec<Option<String>> {
    ids.iter()
        .map(|id| get(p, *id).name.value.clone())
        .collect()
}

fn some(names: &[&str]) -> Vec<Option<String>> {
    names.iter().map(|n| Some((*n).to_owned())).collect()
}

#[test]
fn audio_tracks_are_named_with_codec_and_channels() {
    let tracks = tracks_of("edge/audio-codecs.mkv");
    let p = proposal::propose_with(
        &tracks,
        &RuleSet::default(),
        None,
        &FileEdits::default(),
        "audio-codecs",
    );
    assert_eq!(
        names(&p, &[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        some(&[
            "audio-codecs",
            "English DTS 5.1",
            "English TrueHD 5.1",
            "English EAC3 5.1",
            "English FLAC 2.0",
            "English AAC 2.0",
            // Commentary flag; "Audio Description" holds a commentary keyword.
            "English Commentary AC3 2.0",
            "English Commentary AAC 2.0",
            "German AC3 2.0",
        ])
    );
}

#[test]
fn subtitles_are_named_by_kind_and_language() {
    // 2 "" en, 3 "English (SDH)" HI, 4 "English [Forced]", 5 "Deutsch (Erzwungen)" forced,
    // 6 "Deutsch" HI, 7 "Español (Latinoamérica)" es.
    let p = proposal::propose(
        &tracks_of("edge/real-world-titles.mkv"),
        &RuleSet::default(),
    );
    assert_eq!(
        names(&p, &[2, 3, 4, 5, 6, 7]),
        some(&[
            "Full English",
            "SDH English",
            "Forced English",
            "Forced German",
            "SDH German",
            "Full Spanish",
        ])
    );
    let p = proposal::propose(
        &tracks_of("edge/language-variants.mkv"),
        &RuleSet::default(),
    );
    // D179: a region shows only where tracks of the same kind have the language in another
    // region (audio es-419 and es-ES); `pt` without a region does not count; a script stays.
    assert_eq!(
        names(&p, &[1, 3, 8, 9, 10]),
        some(&[
            "Portuguese AC3 2.0",
            "Spanish (419) AC3 2.0",
            "Full Chinese (Hant)",
            "Full Cantonese",
            "Full German",
        ])
    );
    let mut rules = RuleSet::default();
    rules.naming.regions_always = vec![LanguageTag::parse("pt-BR").unwrap()];
    let p = proposal::propose(&tracks_of("edge/language-variants.mkv"), &rules);
    assert_eq!(
        names(&p, &[1, 10]),
        some(&["Portuguese (BR) AC3 2.0", "Full German"])
    );
    rules.naming.regions_only_when_needed = false;
    let p = proposal::propose(&tracks_of("edge/language-variants.mkv"), &rules);
    assert_eq!(
        names(&p, &[1, 3, 8, 10]),
        some(&[
            "Portuguese (BR) AC3 2.0",
            "Spanish (419) AC3 2.0",
            "Full Chinese (Hant)",
            "Full German (CH)",
        ])
    );
}

// --- Language correction, duplicate formats (D25) --------------------------------------------

#[test]
fn of_two_formats_with_one_name_the_srt_stays() {
    // Subtitles 2 (SRT) and 3 (ASS), both "Full English".
    let p = proposal::propose(
        &with_original("movies/test-formats.mkv", 1),
        &RuleSet::default(),
    );
    assert!(get(&p, 2).keep);
    assert!(!get(&p, 3).keep);
    assert_eq!(
        get(&p, 3).keep_reason,
        "Removed: track 2 has the same name and language in a preferred format (SRT)"
    );
}

#[test]
fn titles_name_the_language_of_untagged_tracks() {
    // 1 und "English 5.1", 2 ger "English 2.0" (wrong tag), 3 und "Deutsch", 4 eng "Deutsch Full",
    // 5 und without title.
    let p = proposal::propose(&tracks_of("edge/untagged.mkv"), &RuleSet::default());
    let language = |id: u32| get(&p, id).language.value.clone();
    assert_eq!(language(1).as_deref(), Some("en"));
    assert_eq!(
        language(2).as_deref(),
        Some("de"),
        "a language in the file stays"
    );
    assert_eq!(language(3).as_deref(), Some("de"));
    assert_eq!(language(4).as_deref(), Some("en"));
    assert_eq!(language(5), None);
    assert_eq!(
        get(&p, 3).language.reason.as_deref(),
        Some("Title contains \"deutsch\"")
    );
    // Corrected languages are known; only track 5 has none, and counts if it is kept (6.6).
    let expected: Vec<u32> = [5].into_iter().filter(|id| get(&p, *id).keep).collect();
    assert_eq!(p.unknown_languages, expected);
}
