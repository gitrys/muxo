//! The file list in SQLite (D17), on copies of the real fixtures in a temporary folder so files can
//! be changed and deleted. Needs mkvmerge like the other fixture tests.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use muxo_core::analysis;
use muxo_core::db::{self, Db};
use muxo_core::language::LanguageTag;
use muxo_core::library::{self, FileStatus, Library, LibraryFile};
use muxo_core::proposal::Proposal;
use muxo_core::{AppError, mkvmerge, platform};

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

/// `dir/media/a.mkv` (good), `b.mp4` (good) and `c.mkv` (not a video), copied from the fixtures.
fn media(dir: &Path) -> [PathBuf; 3] {
    let media = dir.join("media");
    fs::create_dir_all(&media).unwrap();
    let files = [
        media.join("a.mkv"),
        media.join("b.mp4"),
        media.join("c.mkv"),
    ];
    fs::copy(fixture("movies/test-de-movie.mkv"), &files[0]).unwrap();
    fs::copy(fixture("edge/formats/sample.mp4"), &files[1]).unwrap();
    fs::copy(fixture("edge/broken/not-a-video.mkv"), &files[2]).unwrap();
    files
}

fn open(dir: &Path) -> Arc<Db> {
    Arc::new(Db::open_in(&dir.join("data")).unwrap())
}

/// Adds and analyses `files` in a library loaded from the database in `dir`.
fn add_and_analyze(dir: &Path, files: &[PathBuf]) {
    add_and_analyze_with(dir, files, Ok(mkvmerge_path()));
}

/// Like [`add_and_analyze`] with the given mkvmerge (an error stands for a missing one); always
/// without ffprobe, so counts mkvmerge cannot give stay unknown.
fn add_and_analyze_with(dir: &Path, files: &[PathBuf], mkvmerge: Result<PathBuf, AppError>) {
    let (library, _) = Library::load(open(dir)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(files.to_vec());
    analyze(&library, &added.to_analyze, mkvmerge);
}

fn analyze(library: &Mutex<Library>, files: &[PathBuf], mkvmerge: Result<PathBuf, AppError>) {
    let tools = analysis::AnalysisTools {
        mkvmerge,
        ffprobe: None,
    };
    analysis::analyze(
        library,
        files,
        &tools,
        2,
        &AtomicBool::new(false),
        |_, _, _| {},
    );
}

fn no_mkvmerge() -> Result<PathBuf, AppError> {
    Err(AppError::ToolNotFound("mkvmerge was not found.".to_owned()))
}

fn key(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn status_of(library: &Library, path: &Path) -> FileStatus {
    let key = path.to_string_lossy();
    library
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == key)
        .unwrap_or_else(|| panic!("{key} is not listed"))
        .status
}

#[test]
fn the_list_and_its_results_survive_a_restart() {
    let dir = TempDir::new("library-restart");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files);

    let db = open(&dir.0);
    assert_eq!(db::schema_version(&db, "library_files").unwrap(), 2);
    let (library, to_analyze) = Library::load(db).unwrap();

    assert!(
        to_analyze.is_empty(),
        "unchanged files need no new analysis: {to_analyze:?}"
    );
    let snapshot = library.snapshot();
    let names: Vec<_> = snapshot.files.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["a.mkv", "b.mp4", "c.mkv"], "order is kept");
    assert!(
        matches!(status_of(&library, &files[0]), FileStatus::Ready { ref tracks, .. } if tracks.len() == 7)
    );
    assert!(
        matches!(status_of(&library, &files[1]), FileStatus::Ready { ref tracks, .. } if tracks.len() == 2)
    );
    assert!(matches!(
        status_of(&library, &files[2]),
        FileStatus::Failed {
            error: AppError::UnsupportedFile(_)
        }
    ));
    assert_eq!(snapshot.warning, None);
    // The proposal is not stored; it is made again from the stored tracks (D22).
    let FileStatus::Ready { proposal, .. } = status_of(&library, &files[0]) else {
        panic!("a.mkv is ready");
    };
    assert_eq!(proposal.tracks.len(), 7);
    assert!(proposal.profile.is_some());
}

#[test]
fn a_changed_file_is_analysed_again() {
    let dir = TempDir::new("library-changed");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files);

    // A different size means a different file, whatever its modification time says.
    let mut bytes = fs::read(&files[0]).unwrap();
    bytes.push(0);
    fs::write(&files[0], bytes).unwrap();

    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(to_analyze, vec![files[0].clone()]);
    assert_eq!(status_of(&library, &files[0]), FileStatus::Pending);
    assert!(matches!(
        status_of(&library, &files[1]),
        FileStatus::Ready { .. }
    ));
}

#[test]
fn a_deleted_file_is_missing_until_it_comes_back() {
    let dir = TempDir::new("library-missing");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files);
    let saved = dir.0.join("saved.mkv");
    fs::rename(&files[0], &saved).unwrap();

    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert!(to_analyze.is_empty());
    assert_eq!(status_of(&library, &files[0]), FileStatus::Missing);
    drop(library);

    // Still missing after another restart (the state was saved).
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(status_of(&library, &files[0]), FileStatus::Missing);
    drop(library);

    // Back again: found on the next start and analysed.
    fs::rename(&saved, &files[0]).unwrap();
    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(to_analyze, vec![files[0].clone()]);
    assert_eq!(status_of(&library, &files[0]), FileStatus::Pending);
}

#[test]
fn adding_a_missing_file_that_is_back_analyses_it_again() {
    let dir = TempDir::new("library-readd");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files);
    let saved = dir.0.join("saved.mkv");
    fs::rename(&files[0], &saved).unwrap();
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(status_of(&library, &files[0]), FileStatus::Missing);

    fs::rename(&saved, &files[0]).unwrap();
    let added = library.add_pending(vec![files[0].clone()]);
    assert_eq!((added.added, added.already_listed), (0, 1));
    assert_eq!(added.to_analyze, vec![files[0].clone()]);
    assert_eq!(status_of(&library, &files[0]), FileStatus::Pending);
}

#[test]
fn a_failure_caused_outside_the_file_is_tried_again_on_start() {
    let dir = TempDir::new("library-retry-start");
    let files = media(&dir.0);
    add_and_analyze_with(&dir.0, &files, no_mkvmerge());

    // Every file failed because mkvmerge was missing; none of that is the files' fault.
    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(to_analyze, files.to_vec());
    assert_eq!(status_of(&library, &files[0]), FileStatus::Pending);
    let library = Mutex::new(library);
    analyze(&library, &to_analyze, Ok(mkvmerge_path()));
    drop(library);

    // Now mkvmerge read every file; the one it rejected stays failed until it changes.
    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert!(to_analyze.is_empty(), "{to_analyze:?}");
    assert!(matches!(
        status_of(&library, &files[0]),
        FileStatus::Ready { .. }
    ));
    assert!(matches!(
        status_of(&library, &files[2]),
        FileStatus::Failed {
            error: AppError::UnsupportedFile(_)
        }
    ));
}

#[test]
fn reanalysing_drops_the_results_and_skips_what_it_cannot_analyse() {
    let dir = TempDir::new("library-reanalyze");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    fs::remove_file(&files[1]).unwrap();

    let to_analyze = library.reanalyze(&[
        key(&files[2]),
        key(&files[0]),
        key(&files[1]),
        "not listed".to_owned(),
    ]);
    // In list order; the deleted file is marked missing instead.
    assert_eq!(to_analyze, vec![files[0].clone(), files[2].clone()]);
    assert_eq!(status_of(&library, &files[0]), FileStatus::Pending);
    assert_eq!(status_of(&library, &files[1]), FileStatus::Missing);
    assert_eq!(status_of(&library, &files[2]), FileStatus::Pending);
    // Waiting files are not queued twice.
    assert!(library.reanalyze(&[key(&files[0])]).is_empty());
    assert_eq!(library.snapshot().files.len(), 3);
    drop(library);

    // Saved: on the next start both are still to be analysed, the old results are gone.
    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(to_analyze, vec![files[0].clone(), files[2].clone()]);
    assert_eq!(status_of(&library, &files[1]), FileStatus::Missing);
}

#[test]
fn after_a_tool_install_failures_and_unknown_counts_are_tried_again() {
    let dir = TempDir::new("library-retry-install");
    let [known, _, rejected] = media(&dir.0);
    let unknown = dir.0.join("media").join("no-cues.mkv");
    fs::copy(fixture("edge/formats/no-statistics-no-cues.mkv"), &unknown).unwrap();
    let failed = dir.0.join("media").join("failed.mkv");
    fs::copy(fixture("movies/test-de-movie.mkv"), &failed).unwrap();
    add_and_analyze(&dir.0, &[known.clone(), unknown.clone(), rejected.clone()]);
    add_and_analyze_with(&dir.0, std::slice::from_ref(&failed), no_mkvmerge());

    // The start retries only the failure from the missing mkvmerge; let it fail again.
    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(to_analyze, vec![failed.clone()]);
    let library = Mutex::new(library);
    analyze(&library, &to_analyze, no_mkvmerge());
    let mut library = library.into_inner().unwrap();
    assert!(matches!(
        status_of(&library, &failed),
        FileStatus::Failed {
            error: AppError::ToolNotFound(_)
        }
    ));

    let to_analyze = library.retry_after_tool_install();
    // Not the complete result and not the file mkvmerge rejected.
    assert_eq!(to_analyze, vec![unknown.clone(), failed.clone()]);
    assert!(matches!(
        status_of(&library, &known),
        FileStatus::Ready { .. }
    ));
    assert!(matches!(
        status_of(&library, &rejected),
        FileStatus::Failed { .. }
    ));
    assert_eq!(status_of(&library, &unknown), FileStatus::Pending);
}

#[test]
fn removed_files_stay_removed_after_a_restart() {
    let dir = TempDir::new("library-remove");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files);

    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    let key = files[1].to_string_lossy().into_owned();
    assert_eq!(library.remove(&[key, "not listed".to_owned()]), 1);
    drop(library);

    let (library, _) = Library::load(open(&dir.0)).unwrap();
    let names: Vec<_> = library
        .snapshot()
        .files
        .into_iter()
        .map(|f| f.name)
        .collect();
    assert_eq!(names, ["a.mkv", "c.mkv"]);
    // Only removed from the list, not from the disk.
    assert!(files[1].is_file());
}

#[test]
fn a_failed_save_is_reported_and_the_list_still_works() {
    let dir = TempDir::new("library-save-error");
    let files = media(&dir.0);
    let db = open(&dir.0);
    let (mut library, _) = Library::load(Arc::clone(&db)).unwrap();
    // Break the table, as a damaged or locked file would.
    db.write(|t| t.execute_batch("DROP TABLE library_files;"))
        .unwrap();

    let added = library.add_pending(vec![files[0].clone()]);
    assert_eq!(added.added, 1);
    let snapshot = library.snapshot();
    assert_eq!(snapshot.files.len(), 1, "the change stays in memory");
    let warning = snapshot.warning.expect("the failed save is reported");
    assert!(warning.contains("could not be saved"), "{warning}");
}

#[test]
fn without_a_database_the_list_works_in_memory() {
    let dir = TempDir::new("library-memory");
    let files = media(&dir.0);
    let mut library = Library::in_memory();
    let added = library.add_pending(files.to_vec());
    assert_eq!(added.added, 3);
    assert_eq!(
        library.remove(&[files[0].to_string_lossy().into_owned()]),
        1
    );
    let snapshot = library.snapshot();
    assert_eq!(snapshot.files.len(), 2);
    assert_eq!(snapshot.warning, None);
}

// --- Original language set by hand (MVP 3c-1) ---------------------------------------------------

fn file_of(library: &Library, path: &Path) -> LibraryFile {
    let key = path.to_string_lossy();
    library
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == key)
        .unwrap_or_else(|| panic!("{key} is not listed"))
}

fn proposal_of(library: &Library, path: &Path) -> Proposal {
    match file_of(library, path).status {
        FileStatus::Ready { proposal, .. } => proposal,
        other => panic!("{} is not ready: {other:?}", path.display()),
    }
}

fn lang(code: &str) -> LanguageTag {
    LanguageTag::from_input(code).unwrap()
}

/// Two episodes of "Test Show", copied with their names so the series is recognised.
fn episodes(dir: &Path) -> [PathBuf; 2] {
    let season = dir.join("media").join("Season 01");
    fs::create_dir_all(&season).unwrap();
    [
        "Test Show - S01E01 - Pilot.mkv",
        "Test Show - S01E02 - Second Episode.mkv",
    ]
    .map(|name| {
        let target = season.join(name);
        fs::copy(
            fixture(&format!("edge/series/Test Show/Season 01/{name}")),
            &target,
        )
        .unwrap();
        target
    })
}

#[test]
fn an_original_language_set_by_hand_survives_a_restart() {
    let dir = TempDir::new("library-original");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files[..1]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    // a.mkv has no Original flag: the fallback profile applies.
    assert_eq!(
        proposal_of(&library, &files[0]).profile.as_deref(),
        Some("Other original")
    );

    let listed =
        library.set_original_language(&[key(&files[0]), "not listed".to_owned()], Some(lang("de")));
    assert_eq!(listed, 1);
    assert_eq!(
        proposal_of(&library, &files[0]).profile.as_deref(),
        Some("German original")
    );
    drop(library);

    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(
        file_of(&library, &files[0]).original_language,
        Some(lang("de"))
    );
    let proposal = proposal_of(&library, &files[0]);
    assert_eq!(
        proposal.original_language_reason,
        "Set by you for this file"
    );
    assert_eq!(proposal.profile.as_deref(), Some("German original"));

    // "Automatic" again: back to the file's flags, saved as well.
    library.set_original_language(&[key(&files[0])], None);
    drop(library);
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(file_of(&library, &files[0]).original_language, None);
    assert_eq!(
        proposal_of(&library, &files[0]).profile.as_deref(),
        Some("Other original")
    );
}

#[test]
fn a_series_language_applies_to_every_episode_also_later_ones() {
    let dir = TempDir::new("library-series-language");
    let [first, second] = episodes(&dir.0);
    add_and_analyze(&dir.0, std::slice::from_ref(&first));
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    let series = file_of(&library, &first).series.expect("an episode");
    assert!(library.has_series(&series.key));
    assert!(!library.has_series("another show"));

    assert_eq!(
        library.set_series_language(&series.key, Some(lang("en"))),
        1
    );
    let reason = proposal_of(&library, &first).original_language_reason;
    assert_eq!(reason, "Set by you for the series Test Show");
    drop(library);

    // An episode added later gets the series language, also after a restart.
    add_and_analyze(&dir.0, std::slice::from_ref(&second));
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(file_of(&library, &second).series_language, Some(lang("en")));
    assert_eq!(
        proposal_of(&library, &second).original_language,
        Some(lang("en"))
    );

    // The file's own setting wins over the series.
    library.set_original_language(&[key(&second)], Some(lang("de")));
    assert_eq!(
        proposal_of(&library, &second).original_language,
        Some(lang("de"))
    );
    assert_eq!(
        proposal_of(&library, &first).original_language,
        Some(lang("en"))
    );

    // Clearing the series leaves the file's own setting.
    assert_eq!(library.set_series_language(&series.key, None), 2);
    assert_eq!(file_of(&library, &first).series_language, None);
    assert!(
        !proposal_of(&library, &first)
            .original_language_reason
            .starts_with("Set by you")
    );
    assert_eq!(
        proposal_of(&library, &second).original_language,
        Some(lang("de"))
    );
}

#[test]
fn a_series_language_stays_when_its_episodes_are_removed() {
    let dir = TempDir::new("library-series-kept");
    let [first, _] = episodes(&dir.0);
    add_and_analyze(&dir.0, std::slice::from_ref(&first));
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    let series = file_of(&library, &first).series.unwrap();
    library.set_series_language(&series.key, Some(lang("ja")));
    library.remove(&[key(&first)]);
    drop(library);

    add_and_analyze(&dir.0, std::slice::from_ref(&first));
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(file_of(&library, &first).series_language, Some(lang("ja")));
}

#[test]
fn a_list_saved_before_the_original_language_column_is_migrated() {
    let dir = TempDir::new("library-migrate-v1");
    let files = media(&dir.0);
    let data = dir.0.join("data");
    fs::create_dir_all(&data).unwrap();
    // The library table as saved by Muxo before 3c-1 (schema v1), with one listed file.
    let connection = rusqlite::Connection::open(data.join(db::FILE_NAME)).unwrap();
    connection
        .execute_batch(
            "CREATE TABLE schema_versions (table_name TEXT PRIMARY KEY NOT NULL, version INTEGER NOT NULL);
             INSERT INTO schema_versions VALUES ('library_files', 1);
             CREATE TABLE library_files (
                 path TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, position INTEGER NOT NULL,
                 status TEXT NOT NULL, tracks TEXT, error TEXT, file_size INTEGER,
                 file_modified INTEGER, added_at INTEGER NOT NULL
             );",
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO library_files (path, name, position, status, added_at)
             VALUES (?1, 'a.mkv', 0, 'pending', 0)",
            [key(&files[0])],
        )
        .unwrap();
    drop(connection);

    let db = open(&dir.0);
    assert_eq!(db::schema_version(&db, "library_files").unwrap(), 2);
    assert_eq!(db::schema_version(&db, "series_languages").unwrap(), 1);
    let (library, to_analyze) = Library::load(db).unwrap();
    assert_eq!(to_analyze, vec![files[0].clone()]);
    let file = file_of(&library, &files[0]);
    assert_eq!(file.name, "a.mkv");
    assert_eq!(file.original_language, None);
    assert_eq!(library.snapshot().warning, None);
}
