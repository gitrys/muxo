//! Tests against the real files in tests/fixtures (AGENTS.md: no mock files).
//! They need mkvmerge: tools/mkvtoolnix/, the PATH or MUXO_MKVMERGE.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use muxo_core::library::{self, FileStatus, Library};
use muxo_core::mkvmerge::{self, TrackKind};
use muxo_core::{AppError, platform, scan};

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

#[test]
fn scan_finds_mkv_files_recursively_sorted_and_without_duplicates() {
    let edge = fixture("edge");
    // The same folder twice and a file inside it: every file must appear once.
    let files =
        scan::collect_mkv_files(&[edge.clone(), edge.clone(), edge.join("anime-ja.mkv")]).unwrap();

    assert!(files.contains(&edge.join("anime-ja.mkv")));
    assert!(
        files.contains(
            &edge
                .join("series")
                .join("Test Show")
                .join("Season 02")
                .join("Test Show - S02E02-E03 - Double Feature.mkv")
        )
    );
    assert!(files.contains(&edge.join("broken").join("not-a-video.mkv")));
    assert!(files.iter().all(|f| f.extension().unwrap() == "mkv"));
    let mut sorted = files.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(files, sorted);
}

#[test]
fn scan_ignores_other_files_and_reports_missing_paths() {
    let subs = scan::collect_mkv_files(&[fixture("subs")]).unwrap();
    assert!(subs.is_empty(), "subs/ only holds subtitle files");

    let missing = scan::collect_mkv_files(&[fixture("does-not-exist")]);
    assert!(matches!(missing, Err(AppError::Io(_))));
}

#[test]
fn identify_reads_track_kinds_languages_and_flags() {
    let tracks =
        mkvmerge::identify(&mkvmerge_path(), &fixture("movies/test-en-movie.mkv")).unwrap();

    let kinds: Vec<_> = tracks.iter().map(|t| t.kind).collect();
    assert_eq!(kinds[0], TrackKind::Video);
    assert_eq!(kinds.iter().filter(|k| **k == TrackKind::Audio).count(), 3);
    assert_eq!(
        kinds.iter().filter(|k| **k == TrackKind::Subtitles).count(),
        4
    );

    let forced = tracks
        .iter()
        .find(|t| t.name.as_deref() == Some("Forced"))
        .unwrap();
    assert!(forced.flags.forced);
    assert!(!forced.flags.default);
    assert_eq!(forced.language.as_deref(), Some("eng"));
    assert_eq!(forced.language_ietf.as_deref(), Some("en"));
}

#[test]
fn identify_keeps_ietf_tags_that_the_legacy_code_loses() {
    let tracks =
        mkvmerge::identify(&mkvmerge_path(), &fixture("edge/language-variants.mkv")).unwrap();
    let cantonese = tracks
        .iter()
        .find(|t| t.language_ietf.as_deref() == Some("yue"))
        .unwrap();
    assert_eq!(cantonese.language.as_deref(), Some("chi"));
    assert!(
        tracks
            .iter()
            .any(|t| t.language_ietf.as_deref() == Some("zh-Hant"))
    );
    assert!(
        tracks
            .iter()
            .any(|t| t.name.as_deref() == Some("中文（繁體）"))
    );
}

#[test]
fn identify_reads_the_stress_file_with_251_tracks() {
    let tracks = mkvmerge::identify(&mkvmerge_path(), &fixture("edge/many-tracks.mkv")).unwrap();
    assert_eq!(tracks.len(), 251);
}

#[test]
fn identify_reads_a_truncated_file_and_rejects_a_text_file() {
    let truncated =
        mkvmerge::identify(&mkvmerge_path(), &fixture("edge/broken/truncated.mkv")).unwrap();
    assert!(!truncated.is_empty());

    let not_video = mkvmerge::identify(&mkvmerge_path(), &fixture("edge/broken/not-a-video.mkv"));
    assert!(
        matches!(not_video, Err(AppError::UnsupportedFile(_))),
        "{not_video:?}"
    );
}

#[test]
fn library_adds_each_file_once_and_stores_results() {
    let library = Mutex::new(Library::default());
    let good = fixture("movies/test-de-movie.mkv");
    let bad = fixture("edge/broken/not-a-video.mkv");

    let added = library::lock(&library).add_pending(vec![good.clone(), bad.clone(), good.clone()]);
    assert_eq!(added, vec![good.clone(), bad.clone()]);
    assert!(
        library::lock(&library)
            .add_pending(vec![good.clone()])
            .is_empty()
    );

    let snapshots = Mutex::new(Vec::new());
    library::analyze_files(&library, &added, &Ok(mkvmerge_path()), |s| {
        snapshots.lock().unwrap().push(s)
    });

    let snapshots = snapshots.into_inner().unwrap();
    assert_eq!(snapshots.len(), 2, "one snapshot per analysed file");
    let last = snapshots.last().unwrap();
    assert!(matches!(last.files[0].status, FileStatus::Ready { ref tracks } if tracks.len() == 7));
    assert!(matches!(
        last.files[1].status,
        FileStatus::Failed {
            error: AppError::UnsupportedFile(_)
        }
    ));
}

#[test]
fn library_marks_every_file_failed_when_mkvmerge_is_missing() {
    let library = Mutex::new(Library::default());
    let files = library::lock(&library).add_pending(vec![fixture("movies/test-en-movie.mkv")]);
    let missing = Err(AppError::ToolNotFound("mkvmerge was not found.".to_owned()));

    library::analyze_files(&library, &files, &missing, |_| {});

    let snapshot = library::lock(&library).snapshot();
    assert!(matches!(
        snapshot.files[0].status,
        FileStatus::Failed {
            error: AppError::ToolNotFound(_)
        }
    ));
}

#[test]
fn find_tool_finds_mkvmerge_in_the_repository_tools_folder() {
    let found = platform::find_tool(&mkvmerge::TOOL, &[repo_root()]).unwrap();
    assert!(found.is_file());
}
