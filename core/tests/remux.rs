//! Remux against the real fixtures (MVP 4a, D27): mkvmerge writes the file, `mkvmerge -J` reads
//! it back, and every kept track must carry what the proposal says, in its order.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use muxo_core::edits::{FileEdits, TrackChange};
use muxo_core::language::{self, LanguageTag};
use muxo_core::mkvmerge::{self, Track, TrackKind};
use muxo_core::proposal::{self, Proposal};
use muxo_core::remux::{self, RemuxRequest};
use muxo_core::rules::RuleSet;
use muxo_core::{AppError, platform, tools};

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("muxo-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fixture(relative: &str) -> PathBuf {
    repo_root().join("tests").join("fixtures").join(relative)
}

fn mkvmerge_path() -> PathBuf {
    platform::find_tool(&mkvmerge::TOOL, &[repo_root()])
        .unwrap_or_else(|e| panic!("{e} These tests need mkvmerge, see tests/fixtures/README.md."))
}

fn propose(source: &Path, tracks: &[Track], edits: &FileEdits) -> Proposal {
    let title = source.file_stem().unwrap().to_string_lossy().into_owned();
    proposal::propose_with(tracks, &RuleSet::default(), None, edits, &title)
}

/// Remuxes `source` into `out` and returns the new file.
fn remux(source: &Path, tracks: &[Track], proposal: &Proposal, out: &Path) -> PathBuf {
    let mkvmerge = mkvmerge_path();
    let partial = remux::partial_path(out, source, "test");
    let mut seen = Vec::new();
    let outcome = remux::remux_file(
        &RemuxRequest {
            mkvmerge: &mkvmerge,
            source,
            tracks,
            proposal,
            output_dir: out,
            name: &source.file_stem().unwrap().to_string_lossy(),
            partial: &partial,
        },
        None,
        |p| seen.push(p),
    )
    .unwrap_or_else(|e| panic!("{}: {e}", source.display()));
    assert!(!partial.exists(), "the partial file is renamed");
    assert_eq!(seen.last(), Some(&1.0), "progress reaches 100 %");
    assert_eq!(outcome.warnings, None);
    // The check after the remux (D131) finds the file as planned: no false alarm.
    assert_eq!(
        outcome.differences,
        Vec::<String>::new(),
        "{}",
        source.display()
    );
    outcome.output
}

/// The new file holds the kept tracks of the proposal, in its order, with its values.
fn assert_matches(output: &[Track], tracks: &[Track], proposal: &Proposal, file: &str) {
    let kept: Vec<_> = proposal.tracks.iter().filter(|p| p.keep).collect();
    assert_eq!(output.len(), kept.len(), "{file}: kept tracks");
    for (i, (out, p)) in output.iter().zip(&kept).enumerate() {
        let source = tracks.iter().find(|t| t.id == p.id).unwrap();
        let at = format!("{file}, output track {i} (source track {})", p.id);
        assert_eq!(out.kind, source.kind, "{at}: kind");
        assert_eq!(out.codec, source.codec, "{at}: codec");
        assert_eq!(
            language::of_track(out).map(|l| l.to_string()),
            p.language.value,
            "{at}: language"
        );
        assert_eq!(out.name, p.name.value, "{at}: name");
        assert_eq!(out.flags.default, p.default.value, "{at}: default");
        assert_eq!(out.flags.enabled, p.enabled.value, "{at}: enabled");
        assert_eq!(out.flags.original, p.original.value, "{at}: original");
        // Every kind: forced set on audio or video in the source is switched off (D182).
        assert_eq!(out.flags.forced, p.forced.value, "{at}: forced");
        if matches!(out.kind, TrackKind::Audio | TrackKind::Subtitles) {
            assert_eq!(
                out.flags.hearing_impaired, p.hearing_impaired.value,
                "{at}: hearing impaired"
            );
            assert_eq!(out.flags.commentary, p.commentary.value, "{at}: commentary");
        }
    }
}

#[test]
fn a_remuxed_file_carries_the_proposal() {
    let out = TempDir::new("remux-proposal");
    let mkvmerge = mkvmerge_path();
    for file in [
        "movies/test-de-movie.mkv",
        "movies/test-en-movie.mkv",
        "movies/test-subtitle-types.mkv",
        "movies/test-multi-channel-en.mkv",
        "edge/anime-ja.mkv",
        "edge/untagged.mkv",
        "edge/formats/sample.mp4",
    ] {
        let source = fixture(file);
        let tracks = mkvmerge::identify(&mkvmerge, &source).unwrap();
        let proposal = propose(&source, &tracks, &FileEdits::default());
        let written = remux(&source, &tracks, &proposal, &out.0);
        assert_eq!(written.extension().unwrap(), "mkv", "{file}");
        let output = mkvmerge::identify(&mkvmerge, &written).unwrap();
        assert_matches(&output, &tracks, &proposal, file);
    }
}

#[test]
fn the_check_names_what_the_file_does_not_have() {
    let out = TempDir::new("remux-check");
    let mkvmerge = mkvmerge_path();
    let source = fixture("movies/test-de-movie.mkv");
    let tracks = mkvmerge::identify(&mkvmerge, &source).unwrap();
    let proposal = propose(&source, &tracks, &FileEdits::default());
    let written = remux(&source, &tracks, &proposal, &out.0);
    let output = mkvmerge::identify(&mkvmerge, &written).unwrap();

    // A plan the file was not written by: the first kept audio track in French, renamed.
    let mut other = proposal.clone();
    let audio = other
        .tracks
        .iter_mut()
        .find(|p| {
            p.keep
                && tracks
                    .iter()
                    .any(|t| t.id == p.id && t.kind == TrackKind::Audio)
        })
        .unwrap();
    let id = audio.id;
    audio.language.value = Some("fr".to_owned());
    audio.name.value = Some("Français".to_owned());
    let found = remux::differences(&tracks, &other, &output);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found[0].starts_with(&format!(
            "Track {id} (audio): language should be fr, the file has "
        )),
        "{found:?}"
    );
    assert!(
        found[1].starts_with(&format!("Track {id} (audio): name should be \"Français\"")),
        "{found:?}"
    );

    // A track fewer in the file than in the plan.
    assert_eq!(
        remux::differences(&tracks, &proposal, &output[1..]),
        [format!(
            "The file has {} tracks, the plan {}.",
            output.len() - 1,
            output.len()
        )]
    );
}

/// A copy of `relative` in `dir` with forced set on the first video and the first audio track,
/// as Blu-ray remuxes have it ("The Odyssey").
fn with_forced_video_and_audio(dir: &Path, relative: &str) -> PathBuf {
    let file = dir.join("Forced.mkv");
    fs::copy(fixture(relative), &file).unwrap();
    let mkvpropedit =
        platform::find_tool(&tools::MKVPROPEDIT, &[repo_root()]).unwrap_or_else(|e| {
            panic!("{e} These tests need MKVToolNix, see tests/fixtures/README.md.")
        });
    let status = std::process::Command::new(mkvpropedit)
        .arg(&file)
        .args(["--edit", "track:v1", "--set", "flag-forced=1"])
        .args(["--edit", "track:a1", "--set", "flag-forced=1"])
        .status()
        .unwrap();
    assert!(status.success(), "mkvpropedit sets forced");
    file
}

#[test]
fn forced_on_video_or_audio_in_the_source_is_switched_off() {
    let dir = TempDir::new("remux-forced");
    let out = dir.0.join("out");
    fs::create_dir_all(&out).unwrap();
    let mkvmerge = mkvmerge_path();
    let source = with_forced_video_and_audio(&dir.0, "movies/test-de-movie.mkv");
    let tracks = mkvmerge::identify(&mkvmerge, &source).unwrap();
    let forced: Vec<u32> = tracks
        .iter()
        .filter(|t| t.flags.forced && t.kind != TrackKind::Subtitles)
        .map(|t| t.id)
        .collect();
    assert_eq!(forced.len(), 2, "video and audio carry forced: {tracks:?}");
    let proposal = propose(&source, &tracks, &FileEdits::default());
    for id in &forced {
        let p = proposal.tracks.iter().find(|p| p.id == *id).unwrap();
        assert!(p.keep && !p.forced.value, "track {id}: {p:?}");
    }

    // The check after the remux (in `remux`) finds no difference, and the file has it off.
    let written = remux(&source, &tracks, &proposal, &out);
    let output = mkvmerge::identify(&mkvmerge, &written).unwrap();
    assert_matches(&output, &tracks, &proposal, "Forced.mkv");
    let left: Vec<_> = output
        .iter()
        .filter(|t| t.flags.forced && t.kind != TrackKind::Subtitles)
        .collect();
    assert!(left.is_empty(), "forced stays on: {left:?}");

    // Had it stayed on, the check would say so.
    let mut stale = output.clone();
    let video = stale
        .iter_mut()
        .find(|t| t.kind == TrackKind::Video)
        .unwrap();
    video.flags.forced = true;
    let found = remux::differences(&tracks, &proposal, &stale);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("should be off"), "{found:?}");
}

#[test]
fn changes_by_hand_reach_the_file() {
    let out = TempDir::new("remux-edits");
    let mkvmerge = mkvmerge_path();
    let source = fixture("movies/test-de-movie.mkv");
    let tracks = mkvmerge::identify(&mkvmerge, &source).unwrap();
    let mut edits = FileEdits::default();
    // Keep the English audio track the rules remove, put it first, rename and relabel it.
    edits.change(&tracks, 2, TrackChange::Keep(Some(true)));
    edits.set_order(&tracks, TrackKind::Audio, vec![2, 1]);
    edits.change(&tracks, 2, TrackChange::Name(Some("Mein Name".to_owned())));
    edits.change(
        &tracks,
        2,
        TrackChange::Language(Some(LanguageTag::parse("en-GB").unwrap())),
    );
    edits.change(&tracks, 1, TrackChange::Name(Some(String::new())));
    edits.change(&tracks, 2, TrackChange::Commentary(Some(true)));
    let proposal = propose(&source, &tracks, &edits);

    let written = remux(&source, &tracks, &proposal, &out.0);
    let output = mkvmerge::identify(&mkvmerge, &written).unwrap();
    assert_matches(
        &output,
        &tracks,
        &proposal,
        "test-de-movie.mkv with changes",
    );
    let audio: Vec<&Track> = output
        .iter()
        .filter(|t| t.kind == TrackKind::Audio)
        .collect();
    assert_eq!(audio[0].name.as_deref(), Some("Mein Name"));
    assert_eq!(audio[0].language_ietf.as_deref(), Some("en-GB"));
    assert!(audio[0].flags.commentary);
    assert_eq!(audio[1].name, None, "an empty name removes the name");
}

/// D234: a code of the file or of an older Muxo that mkvmerge refuses is not passed on; the check
/// after the remux names it.
#[test]
fn a_language_mkvmerge_does_not_know_does_not_stop_the_remux() {
    let out = TempDir::new("remux-unknown-language");
    let mkvmerge = mkvmerge_path();
    let source = fixture("movies/test-de-movie.mkv");
    let mut tracks = mkvmerge::identify(&mkvmerge, &source).unwrap();
    tracks[1].language = None;
    tracks[1].language_ietf = Some("jp".to_owned());
    let proposal = propose(&source, &tracks, &FileEdits::default());
    let partial = remux::partial_path(&out.0, &source, "test");
    let outcome = remux::remux_file(
        &RemuxRequest {
            mkvmerge: &mkvmerge,
            source: &source,
            tracks: &tracks,
            proposal: &proposal,
            output_dir: &out.0,
            name: "Film",
            partial: &partial,
        },
        None,
        |_| {},
    )
    .unwrap();
    assert!(outcome.output.is_file());
    assert_eq!(outcome.differences.len(), 1, "{:?}", outcome.differences);
    assert!(outcome.differences[0].contains("language should be jp"));
}

#[test]
fn a_taken_name_gets_a_number_and_the_source_stays() {
    let dir = TempDir::new("remux-names");
    let mkvmerge = mkvmerge_path();
    let source = dir.0.join("Film.mkv");
    fs::copy(fixture("movies/test-de-movie.mkv"), &source).unwrap();
    let before = fs::read(&source).unwrap();
    let tracks = mkvmerge::identify(&mkvmerge, &source).unwrap();
    let proposal = propose(&source, &tracks, &FileEdits::default());

    // The output folder is the source's own folder: the source's name is taken.
    let first = remux(&source, &tracks, &proposal, &dir.0);
    assert_eq!(first, dir.0.join("Film (2).mkv"));
    let second = remux(&source, &tracks, &proposal, &dir.0);
    assert_eq!(second, dir.0.join("Film (3).mkv"));
    assert_eq!(
        fs::read(&source).unwrap(),
        before,
        "the source is only read"
    );
}

/// A name that cannot be checked is not free (DS B8): `exists()` said "not there" for any error,
/// and the rename after it replaces what is there.
#[test]
fn a_name_that_cannot_be_checked_is_not_taken_as_free() {
    let unreadable = PathBuf::from(format!("films{}out", char::from(0)));
    let refused = remux::target_path(&unreadable, "Film");
    assert!(
        matches!(&refused, Err(AppError::Io(m)) if m.contains("could not check whether")),
        "{refused:?}"
    );
}

/// The written file takes a name nobody has, reserved first: a file there stays as it is (DS B8).
#[test]
fn the_new_file_takes_a_free_name_and_never_replaces_one() {
    let dir = TempDir::new("remux-free-name");
    let taken = dir.0.join("Film.mkv");
    fs::write(&taken, b"the user's film").unwrap();
    let partial = dir.0.join("Film.muxo-1.partial.mkv");
    fs::write(&partial, b"new").unwrap();

    let named = remux::move_into_free_name(&partial, &dir.0, "Film").unwrap();
    assert_eq!(named, dir.0.join("Film (2).mkv"));
    assert_eq!(fs::read(&named).unwrap(), b"new");
    assert_eq!(fs::read(&taken).unwrap(), b"the user's film");
    assert!(!partial.exists());

    // Without a written file nothing keeps the reserved name.
    let gone = dir.0.join("Gone.muxo-2.partial.mkv");
    assert!(remux::move_into_free_name(&gone, &dir.0, "Gone").is_err());
    assert!(!dir.0.join("Gone.mkv").exists());
}

/// A film that is not all there (D226): cut off it is refused, as mkvmerge would write the part it
/// finds without a word; with an empty rest (its size reserved before the copy) it is told.
#[test]
fn an_incomplete_film_is_never_done_without_a_word() {
    let dir = TempDir::new("remux-incomplete");
    let mkvmerge = mkvmerge_path();
    let out = dir.0.join("out");
    fs::create_dir_all(&out).unwrap();
    let whole = fs::read(fixture("align/reference.mkv")).unwrap();
    let half = whole.len() / 2;
    let run = |name: &str, bytes: &[u8]| {
        let source = dir.0.join(format!("{name}.mkv"));
        fs::write(&source, bytes).unwrap();
        let tracks = mkvmerge::identify(&mkvmerge, &source).unwrap();
        let proposal = propose(&source, &tracks, &FileEdits::default());
        let partial = remux::partial_path(&out, &source, "test");
        remux::remux_file(
            &RemuxRequest {
                mkvmerge: &mkvmerge,
                source: &source,
                tracks: &tracks,
                proposal: &proposal,
                output_dir: &out,
                name,
                partial: &partial,
            },
            None,
            |_| {},
        )
    };

    for cut in [half, whole.len() - 1] {
        let error = run("cut", &whole[..cut]).unwrap_err();
        assert!(
            matches!(&error, AppError::InvalidState(m) if m.contains("cut.mkv is incomplete")),
            "{error:?}"
        );
    }
    assert_eq!(fs::read_dir(&out).unwrap().count(), 0, "nothing is written");

    let mut empty_rest = whole.clone();
    empty_rest[half..].fill(0);
    let outcome = run("empty-rest", &empty_rest).unwrap();
    assert!(
        outcome
            .differences
            .iter()
            .any(|d| d.contains("the source 0:00:45")),
        "{outcome:?}"
    );

    let outcome = run("whole", &whole).unwrap();
    assert_eq!(outcome.differences, Vec::<String>::new());
}

#[test]
fn a_failed_or_cancelled_remux_leaves_no_partial_file() {
    let dir = TempDir::new("remux-fail");
    let mkvmerge = mkvmerge_path();
    let out = dir.0.join("out");
    fs::create_dir_all(&out).unwrap();
    let broken = dir.0.join("broken.mkv");
    fs::copy(fixture("edge/broken/not-a-video.mkv"), &broken).unwrap();
    let proposal = propose(&broken, &[], &FileEdits::default());
    let partial = remux::partial_path(&out, &broken, "test");
    let request = RemuxRequest {
        mkvmerge: &mkvmerge,
        source: &broken,
        tracks: &[],
        proposal: &proposal,
        output_dir: &out,
        name: "broken",
        partial: &partial,
    };

    // A partial file of an interrupted earlier try is there.
    fs::write(&partial, b"half").unwrap();
    let error = remux::remux_file(&request, None, |_| {}).unwrap_err();
    assert!(
        matches!(&error, AppError::ToolFailed(m) if m.contains("could not be recognized")),
        "{error:?}"
    );
    assert!(!partial.exists());
    assert_eq!(
        fs::read_dir(&out).unwrap().count(),
        0,
        "nothing is left behind"
    );

    fs::write(&partial, b"half").unwrap();
    let cancelled = AtomicBool::new(true);
    let error = remux::remux_file(&request, Some(&cancelled), |_| {}).unwrap_err();
    assert!(matches!(error, AppError::Cancelled(_)), "{error:?}");
    assert!(!partial.exists());

    let missing = RemuxRequest {
        output_dir: &dir.0.join("gone"),
        ..request
    };
    let error = remux::remux_file(&missing, None, |_| {}).unwrap_err();
    assert!(
        matches!(&error, AppError::Io(m) if m.contains("does not exist")),
        "{error:?}"
    );
}
