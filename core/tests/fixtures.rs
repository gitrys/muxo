//! Tests against the real files in tests/fixtures (AGENTS.md: no mock files).
//! They need mkvmerge: tools/mkvtoolnix/, the PATH or MUXO_MKVMERGE.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use std::sync::atomic::AtomicBool;

use muxo_core::analysis;
use muxo_core::library::{self, FileStatus, Library};
use muxo_core::mkvmerge::{self, TrackKind};
use muxo_core::platform::{Tool, ToolSource};
use muxo_core::tools::{
    self, Program, ProgramState, ToolFolders, ToolLocator, ToolPackage, VersionStyle,
};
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
fn scan_finds_video_files_recursively_sorted_and_without_duplicates() {
    let edge = fixture("edge");
    // The same folder twice and a file inside it: every file must appear once.
    let result =
        scan::collect_video_files(&[edge.clone(), edge.clone(), edge.join("anime-ja.mkv")]);
    assert!(result.skipped.is_empty(), "{:?}", result.skipped);
    let files = result.files;

    assert!(files.contains(&edge.join("anime-ja.mkv")));
    // Other formats than MKV are found too (D17).
    assert!(files.contains(&edge.join("formats").join("sample.mp4")));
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
    assert!(files.iter().all(|f| scan::is_video(f)));
    let mut sorted = files.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(files, sorted);
}

#[test]
fn scan_ignores_other_files_and_skips_missing_paths() {
    let subs = scan::collect_video_files(&[fixture("subs")]);
    assert!(subs.files.is_empty(), "subs/ only holds subtitle files");

    // A missing path is reported, and the other paths are still searched.
    let result = scan::collect_video_files(&[fixture("does-not-exist"), fixture("movies")]);
    assert_eq!(result.skipped.len(), 1, "{:?}", result.skipped);
    assert!(result.skipped[0].path.ends_with("does-not-exist"));
    assert!(!result.files.is_empty());
}

/// A folder whose server does not answer is reported at once with the reason and not searched
/// (ta06 B5); the other folders are still searched.
#[test]
fn scan_skips_a_path_the_reach_check_refuses() {
    let (movies, edge) = (fixture("movies"), fixture("edge"));
    let refused = movies.clone();
    let result = scan::collect_reachable_video_files(
        &[movies.clone(), edge.clone()],
        &scan::Exclusions::default(),
        |path| {
            if path == refused {
                Err(AppError::Io("The server NAS is off.".to_owned()))
            } else {
                Ok(())
            }
        },
    );
    assert_eq!(
        result.skipped,
        vec![scan::SkippedPath {
            path: movies.display().to_string(),
            reason: "The server NAS is off.".to_owned(),
        }]
    );
    assert!(!result.files.is_empty());
    assert!(
        result.files.iter().all(|f| f.starts_with(&edge)),
        "{:?}",
        result.files
    );
}

/// Only on Unix: Windows has no simple way to make a folder unreadable for its own user.
#[cfg(unix)]
#[test]
fn scan_skips_an_unreadable_folder_and_keeps_the_rest() {
    use std::os::unix::fs::PermissionsExt;

    let root = std::env::temp_dir().join(format!("muxo-scan-locked-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let locked = root.join("locked");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::create_dir_all(root.join("open")).unwrap();
    std::fs::write(locked.join("a.mkv"), b"x").unwrap();
    std::fs::write(root.join("open").join("b.mp4"), b"x").unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();

    let result = scan::collect_video_files(std::slice::from_ref(&root));
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::remove_dir_all(&root).unwrap();

    assert_eq!(result.files, vec![root.join("open").join("b.mp4")]);
    assert_eq!(result.skipped.len(), 1, "{:?}", result.skipped);
    assert!(result.skipped[0].path.ends_with("locked"));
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
fn series_are_recognised_in_the_fixture_tree() {
    let result = scan::collect_video_files(&[fixture("edge/series")]);
    // Every file below edge/series is an episode.
    let found: Vec<(String, muxo_core::series::SeriesInfo)> = result
        .files
        .iter()
        .map(|path| {
            let info = muxo_core::series::detect(path)
                .unwrap_or_else(|| panic!("{} is an episode", path.display()));
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                info,
            )
        })
        .collect();
    assert_eq!(found.len(), 8);

    let get = |name: &str| found.iter().find(|f| f.0 == name).unwrap().1.clone();
    let double = get("Test Show - S02E02-E03 - Double Feature.mkv");
    assert_eq!(double.key, "test show");
    assert_eq!(
        (double.season, double.episode, double.last_episode),
        (2, Some(2), Some(3))
    );
    let special = get("Test Show - S00E01 - Special.mkv");
    assert_eq!((special.season, special.episode), (0, Some(1)));
    // Two spellings of the same show end up under one key.
    assert_eq!(
        get("Another Show 1x01.mkv").key,
        get("another.show.s01e02.mkv").key
    );

    // The movies are no episodes.
    assert_eq!(
        muxo_core::series::detect(&fixture("movies/test-en-movie.mkv")),
        None
    );
}

#[test]
fn identify_reads_an_mp4_file() {
    let tracks = mkvmerge::identify(&mkvmerge_path(), &fixture("edge/formats/sample.mp4")).unwrap();
    let kinds: Vec<_> = tracks.iter().map(|t| t.kind).collect();
    assert_eq!(kinds, vec![TrackKind::Video, TrackKind::Audio]);
    assert_eq!(tracks[1].language.as_deref(), Some("eng"));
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
    let library = Mutex::new(Library::in_memory());
    let good = fixture("movies/test-de-movie.mkv");
    let bad = fixture("edge/broken/not-a-video.mkv");

    let added = library::lock(&library).add_pending(vec![good.clone(), bad.clone(), good.clone()]);
    assert_eq!(added.to_analyze, vec![good.clone(), bad.clone()]);
    assert_eq!((added.added, added.already_listed), (2, 1));
    let again = library::lock(&library).add_pending(vec![good.clone()]);
    assert!(again.to_analyze.is_empty());
    assert_eq!(again.already_listed, 1);

    let reports = Mutex::new(Vec::new());
    let tools = analysis::AnalysisTools {
        mkvmerge: Ok(mkvmerge_path()),
        ffprobe: None,
    };
    let cancelled = analysis::analyze(
        &library,
        &added.to_analyze,
        &tools,
        2,
        &AtomicBool::new(false),
        |done, total| reports.lock().unwrap().push((done, total)),
    );
    assert!(!cancelled);

    let mut reports = reports.into_inner().unwrap();
    reports.sort_unstable();
    assert_eq!(reports, [(1, 2), (2, 2)], "one report per analysed file");
    let last = library::lock(&library).snapshot();
    assert!(
        matches!(last.files[0].status, FileStatus::Ready { ref tracks, .. } if tracks.len() == 7)
    );
    assert!(matches!(
        last.files[1].status,
        FileStatus::Failed {
            error: AppError::UnsupportedFile(_)
        }
    ));
}

#[test]
fn library_marks_every_file_failed_when_mkvmerge_is_missing() {
    let library = Mutex::new(Library::in_memory());
    let files = library::lock(&library).add_pending(vec![fixture("movies/test-en-movie.mkv")]);
    let tools = analysis::AnalysisTools {
        mkvmerge: Err(AppError::ToolNotFound("mkvmerge was not found.".to_owned())),
        ffprobe: None,
    };

    analysis::analyze(
        &library,
        &files.to_analyze,
        &tools,
        1,
        &AtomicBool::new(false),
        |_, _| {},
    );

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

#[test]
fn check_tools_finds_mkvmerge_with_its_version() {
    let status = tools::check_tools(&ToolLocator::new(vec![repo_root()]));
    let mkvtoolnix = status
        .packages
        .iter()
        .find(|p| p.package == ToolPackage::MkvToolNix)
        .unwrap();
    let mkvmerge = mkvtoolnix
        .programs
        .iter()
        .find(|p| p.name == "mkvmerge")
        .unwrap();
    match &mkvmerge.state {
        ProgramState::Found { version, .. } => {
            let version = version.as_deref().expect("mkvmerge reports its version");
            assert!(
                version.starts_with(|c: char| c.is_ascii_digit()),
                "{version}"
            );
        }
        other => panic!("mkvmerge should be found: {other:?}"),
    }
    // ffmpeg is optional for the tests; whatever its state, a package that is not ready has a hint.
    for package in &status.packages {
        assert_eq!(package.ready, package.hint.is_none(), "{package:?}");
    }
}

fn unknown_tool(name: &'static str) -> Program {
    Program {
        tool: Tool {
            name,
            folder: "muxo-test",
            env_var: "MUXO_TEST_TOOL_THAT_IS_NEVER_SET",
        },
        style: VersionStyle::Ffmpeg,
    }
}

#[test]
fn check_program_reports_a_missing_program() {
    let status = tools::check_program(
        &unknown_tool("muxo-no-such-tool"),
        &ToolLocator::new(vec![repo_root()]),
    );
    assert_eq!(status.state, ProgramState::Missing);
}

#[test]
fn check_program_reports_a_file_that_does_not_run_as_broken() {
    // A text file under the program's name: found, but it cannot run.
    let root = std::env::temp_dir().join(format!("muxo-broken-tool-{}", std::process::id()));
    let folder = root.join("tools").join("muxo-test");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join(platform::executable_name("muxo-broken-tool")),
        "not a program",
    )
    .unwrap();

    let status = tools::check_program(
        &unknown_tool("muxo-broken-tool"),
        &ToolLocator::new(vec![root.clone()]),
    );
    std::fs::remove_dir_all(&root).unwrap();

    assert!(
        matches!(status.state, ProgramState::Broken { .. }),
        "{status:?}"
    );
}

#[test]
fn locate_tool_tells_where_mkvmerge_was_found() {
    let (path, source) = platform::locate_tool(&mkvmerge::TOOL, &[repo_root()]).unwrap();
    assert!(path.is_file());
    match std::env::var_os("MUXO_MKVMERGE") {
        // Set for a run without tools/, e.g. in a worktree (AGENTS.md §9).
        Some(var) => {
            assert_eq!(source, ToolSource::EnvVar);
            assert_eq!(path, std::path::PathBuf::from(var));
        }
        // tools/ (Windows checkout) or the PATH (Linux package).
        None => assert!(
            matches!(source, ToolSource::ToolsFolder | ToolSource::Path),
            "{source:?}"
        ),
    }
}

// --- A folder chosen under Settings › Tools (D30) --------------------------------------------------

fn mkvtoolnix_of(status: &tools::ToolsStatus) -> &tools::PackageStatus {
    status
        .packages
        .iter()
        .find(|p| p.package == ToolPackage::MkvToolNix)
        .unwrap()
}

#[test]
fn a_chosen_folder_is_the_only_place_muxo_looks() {
    let locator = ToolLocator::new(vec![repo_root()]);
    let mkvmerge_path = locator.find(&mkvmerge::TOOL).unwrap();
    let folder = mkvmerge_path
        .parent()
        .unwrap()
        .to_string_lossy()
        .into_owned();

    locator.set_folders(ToolFolders {
        mkvtoolnix: Some(folder.clone()),
        ffmpeg: None,
        alass: None,
        python: None,
        mpv: None,
        lapse: None,
    });
    let (found, source) = locator.locate(&mkvmerge::TOOL).unwrap();
    assert_eq!(found, mkvmerge_path);
    assert_eq!(source, ToolSource::Setting);
    let status = tools::check_tools(&locator);
    let mkvtoolnix = mkvtoolnix_of(&status);
    assert_eq!(mkvtoolnix.folder, Some(folder));
    assert!(mkvtoolnix.ready, "{mkvtoolnix:?}");

    // A folder without the programs: they are missing, even though they exist elsewhere.
    let empty = std::env::temp_dir().join(format!("muxo-empty-tools-{}", std::process::id()));
    std::fs::create_dir_all(&empty).unwrap();
    locator.set_folders(ToolFolders {
        mkvtoolnix: Some(empty.to_string_lossy().into_owned()),
        ffmpeg: None,
        alass: None,
        python: None,
        mpv: None,
        lapse: None,
    });
    match locator.find(&mkvmerge::TOOL) {
        Err(AppError::ToolNotFound(message)) => {
            assert!(message.contains(&empty.display().to_string()), "{message}");
        }
        other => panic!("mkvmerge should be missing in the empty folder: {other:?}"),
    }
    let status = tools::check_tools(&locator);
    std::fs::remove_dir_all(&empty).unwrap();
    let mkvtoolnix = mkvtoolnix_of(&status);
    assert!(!mkvtoolnix.ready);
    assert!(
        !mkvtoolnix.installable,
        "installing does not help while a folder is chosen"
    );
    let hint = mkvtoolnix.hint.as_deref().unwrap();
    assert!(hint.contains("looks only in the folder"), "{hint}");

    // The automatic search again.
    locator.set_folders(ToolFolders::default());
    let (_, source) = locator.locate(&mkvmerge::TOOL).unwrap();
    assert_ne!(source, ToolSource::Setting);
}

// --- Exclusions of the folder search (D31) ---------------------------------------------------------

#[test]
fn exclusions_leave_out_named_subfolders_and_files_but_never_a_chosen_path() {
    let root = std::env::temp_dir().join(format!("muxo-exclusions-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let file = |relative: &str| {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"").unwrap();
        path
    };
    let movie = file("Movie (2020)/Movie (2020).mkv");
    let sample = file("Movie (2020)/movie-sample.mkv");
    file("Movie (2020)/Extras/Interview.mkv");
    file("Movie (2020)/Extras/Deeper/Scene.mkv");
    let collection = file("Movie (2020)/Extras.Collection/Part.mkv");
    let special = file("Show/Specials/Show S00E01.mkv");
    let chosen_sample = file("Trailers/Movie.Trailer.mkv");

    let exclusions = scan::Exclusions::default();
    let result = scan::collect_video_files_excluding(
        &[
            root.clone(),
            root.join("Movie (2020)/Extras"),
            chosen_sample.clone(),
        ],
        &exclusions,
    );
    // The chosen "Extras" folder is searched, its subfolders by the same rules; a chosen file is
    // added whatever its name. Specials are not left out by default.
    let mut expected = vec![
        movie.clone(),
        collection.clone(),
        root.join("Movie (2020)/Extras/Interview.mkv"),
        root.join("Movie (2020)/Extras/Deeper/Scene.mkv"),
        special.clone(),
        chosen_sample.clone(),
    ];
    expected.sort();
    assert_eq!(result.files, expected);
    // "movie-sample.mkv"; the trailer inside the root is chosen itself, so it counts as added.
    // Left out as a folder: "Extras" inside the root.
    assert_eq!(result.excluded_files, 1);
    assert_eq!(result.excluded_folders, 1);
    assert!(!result.files.contains(&sample));

    // Without exclusions everything is found, as before.
    let all = scan::collect_video_files(std::slice::from_ref(&root));
    assert_eq!(all.files.len(), 7);
    assert_eq!((all.excluded_files, all.excluded_folders), (0, 0));
    std::fs::remove_dir_all(&root).unwrap();
}
