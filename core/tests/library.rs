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
use muxo_core::library::{self, FileStatus, Library};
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
    let (library, _) = Library::load(open(dir)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(files.to_vec());
    let tools = analysis::AnalysisTools {
        mkvmerge: Ok(mkvmerge_path()),
        ffprobe: None,
    };
    analysis::analyze(
        &library,
        &added.to_analyze,
        &tools,
        2,
        &AtomicBool::new(false),
        |_, _, _| {},
    );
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
    assert_eq!(db::schema_version(&db, "library_files").unwrap(), 1);
    let (library, to_analyze) = Library::load(db).unwrap();

    assert!(
        to_analyze.is_empty(),
        "unchanged files need no new analysis: {to_analyze:?}"
    );
    let snapshot = library.snapshot();
    let names: Vec<_> = snapshot.files.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["a.mkv", "b.mp4", "c.mkv"], "order is kept");
    assert!(
        matches!(status_of(&library, &files[0]), FileStatus::Ready { ref tracks } if tracks.len() == 7)
    );
    assert!(
        matches!(status_of(&library, &files[1]), FileStatus::Ready { ref tracks } if tracks.len() == 2)
    );
    assert!(matches!(
        status_of(&library, &files[2]),
        FileStatus::Failed {
            error: AppError::UnsupportedFile(_)
        }
    ));
    assert_eq!(snapshot.warning, None);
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
