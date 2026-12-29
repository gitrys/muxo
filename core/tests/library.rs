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
use muxo_core::edits::{MoveDirection, TrackChange};
use muxo_core::language::LanguageTag;
use muxo_core::library::{self, FileStatus, Library, LibraryFile, Remuxed};
use muxo_core::mkvmerge::TrackKind;
use muxo_core::proposal::Proposal;
use muxo_core::remux::RemuxOutcome;
use muxo_core::rules::{AudioSlot, LanguageRef, RuleSet};
use muxo_core::seen::SeenKind;
use muxo_core::settings::Settings;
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

/// Like [`add_and_analyze`], for films whose original language is known: Japanese, which none of their
/// audio is in. The rules then keep the German tracks and remove the English ones; with an unknown one
/// they would keep both for now (D227).
fn add_and_analyze_japanese(dir: &Path, files: &[PathBuf]) {
    add_and_analyze(dir, files);
    let (mut library, _) = Library::load(open(dir)).unwrap();
    let paths: Vec<String> = files.iter().map(|f| key(f)).collect();
    library
        .set_original_language(&paths, Some(lang("ja")))
        .unwrap();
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
        |_, _| {},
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
    assert_eq!(db::schema_version(&db, "library_files").unwrap(), 8);
    let (library, to_analyze) = Library::load(db).unwrap();

    assert!(
        to_analyze.is_empty(),
        "unchanged files need no new analysis: {to_analyze:?}"
    );
    let snapshot = library.snapshot();
    let names: Vec<_> = snapshot.files.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["a.mkv", "b.mp4", "c.mkv"], "order is kept");
    // The size of the last analysis comes back with the list (the footer adds them up).
    let sizes: Vec<_> = snapshot.files.iter().map(|f| f.size).collect();
    let on_disk: Vec<_> = files
        .iter()
        .map(|f| Some(fs::metadata(f).unwrap().len() as f64))
        .collect();
    assert_eq!(sizes, on_disk);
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

    // Still missing after another restart.
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(status_of(&library, &files[0]), FileStatus::Missing);
    drop(library);

    // Back again, unchanged: its stored result counts (D229).
    fs::rename(&saved, &files[0]).unwrap();
    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert!(to_analyze.is_empty(), "{to_analyze:?}");
    assert!(matches!(
        status_of(&library, &files[0]),
        FileStatus::Ready { .. }
    ));
    drop(library);

    // Changed while it was away: analysed again.
    fs::rename(&files[0], &saved).unwrap();
    drop(Library::load(open(&dir.0)).unwrap());
    fs::copy(fixture("edge/formats/sample.mp4"), &files[0]).unwrap();
    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(to_analyze, vec![files[0].clone()]);
    assert_eq!(status_of(&library, &files[0]), FileStatus::Pending);
}

/// D229: a server that is off when Muxo starts costs neither "Done" nor the changes by hand.
#[test]
fn done_survives_a_start_without_the_file() {
    let dir = TempDir::new("library-done-away");
    let files = media(&dir.0);
    let (a, away) = (key(&files[0]), dir.0.join("away.mkv"));
    let done = |library: &Library| file_of(library, &files[0]).remuxed.is_some();
    add_and_analyze(&dir.0, &files[..1]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library
        .edit_track(&a, 3, TrackChange::Default(Some(true)))
        .unwrap();
    library.mark_edited_in_place(&a, None);
    drop(library);

    fs::rename(&files[0], &away).unwrap();
    drop(Library::load(open(&dir.0)).unwrap());
    fs::rename(&away, &files[0]).unwrap();
    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert!(to_analyze.is_empty() && done(&library));
    assert_eq!(edit_count(&library, &files[0]), 1);
    drop(library);

    // Back while Muxo runs, by "Re-analyse" and by adding it again: analysed anew, still done.
    for by_adding in [false, true] {
        fs::rename(&files[0], &away).unwrap();
        let (mut library, _) = Library::load(open(&dir.0)).unwrap();
        assert!(library.reanalyze(std::slice::from_ref(&a)).is_empty());
        assert_eq!(status_of(&library, &files[0]), FileStatus::Missing);
        fs::rename(&away, &files[0]).unwrap();
        let to_analyze = if by_adding {
            library.add_pending(vec![files[0].clone()]).to_analyze
        } else {
            library.reanalyze(std::slice::from_ref(&a))
        };
        assert_eq!(to_analyze, [files[0].clone()]);
        let library = Mutex::new(library);
        // mkvmerge missing: no verdict on the file, the next analysis has it.
        analyze(&library, &to_analyze, no_mkvmerge());
        let to_analyze = library::lock(&library).reanalyze(std::slice::from_ref(&a));
        analyze(&library, &to_analyze, Ok(mkvmerge_path()));
        assert!(
            done(&library.into_inner().unwrap()),
            "by adding: {by_adding}"
        );
        let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
        assert!(to_analyze.is_empty() && done(&library), "saved");
    }

    // Gone while Muxo runs: also only away.
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    fs::rename(&files[0], &away).unwrap();
    assert!(library.reanalyze(std::slice::from_ref(&a)).is_empty());
    drop(library);
    fs::rename(&away, &files[0]).unwrap();
    let (mut library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert!(to_analyze.is_empty() && done(&library));

    // Never away: "Re-analyse" looks at the file anew, as before.
    let to_analyze = library.reanalyze(std::slice::from_ref(&a));
    let library = Mutex::new(library);
    analyze(&library, &to_analyze, Ok(mkvmerge_path()));
    assert!(!done(&library.into_inner().unwrap()));
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert!(!done(&library));
}

/// D229: another file under the same name is not done.
#[test]
fn done_goes_when_the_file_comes_back_changed() {
    let dir = TempDir::new("library-done-changed");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files[..1]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library.mark_edited_in_place(&key(&files[0]), None);
    fs::remove_file(&files[0]).unwrap();
    assert!(library.reanalyze(&[key(&files[0])]).is_empty());
    fs::copy(fixture("align/reference.mkv"), &files[0]).unwrap();
    let to_analyze = library.reanalyze(&[key(&files[0])]);
    let library = Mutex::new(library);
    analyze(&library, &to_analyze, Ok(mkvmerge_path()));
    assert_eq!(
        file_of(&library.into_inner().unwrap(), &files[0]).remuxed,
        None
    );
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
fn the_first_file_to_analyse_is_the_first_new_one_in_the_order_given() {
    let dir = TempDir::new("library-first-added");
    let files = media(&dir.0);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library.add_pending(vec![files[0].clone()]);
    // Listed already, so not taken again: the window shows the first new one (ta_01).
    let added = library.add_pending(vec![files[0].clone(), files[1].clone()]);
    assert_eq!(added.already_listed, 1);
    assert_eq!(added.to_analyze.first(), Some(&files[1]));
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
fn reanalysing_a_shared_list_asks_the_disk_without_holding_it() {
    let dir = TempDir::new("library-reset-unlocked");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files);
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    let before = status_of(&library, &files[2]);
    fs::remove_file(&files[1]).unwrap();
    let library = Mutex::new(library);
    let keys = [key(&files[2]), key(&files[0]), key(&files[1])];

    let to_analyze = library::reset_unlocked(
        &library,
        |list| list.reanalyze_candidates(&keys),
        |_| None,
        |path| {
            // Asked after the disk (D114), with the list free for everyone else.
            assert!(library.try_lock().is_ok(), "the list is held");
            // Stands for a file whose remux started meanwhile.
            path != files[2].as_path()
        },
    )
    .unwrap();
    // As `reanalyze`: in list order, the deleted file missing; the refused file as it was.
    assert_eq!(to_analyze, vec![files[0].clone()]);
    let library = library.into_inner().unwrap();
    assert_eq!(status_of(&library, &files[0]), FileStatus::Pending);
    assert_eq!(status_of(&library, &files[1]), FileStatus::Missing);
    assert_eq!(status_of(&library, &files[2]), before);
    drop(library);

    // Saved like `reanalyze` saves.
    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(to_analyze, vec![files[0].clone()]);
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

/// While set, every write to the database fails, as with a full or read-only disk.
fn refuse_writes(db: &Db, on: bool) {
    db.read(|c| c.pragma_update(None, "query_only", on))
        .unwrap();
}

/// D232: the next save that works stores what failed before, all of it and in its order.
#[test]
fn what_could_not_be_saved_is_saved_with_the_next_change() {
    let dir = TempDir::new("library-save-again");
    let files = media(&dir.0);
    let german = LanguageTag::parse("de").unwrap();
    let french = LanguageTag::parse("fr").unwrap();
    let db = open(&dir.0);
    let (mut library, _) = Library::load(Arc::clone(&db)).unwrap();
    library.add_pending(files[..2].to_vec());

    refuse_writes(&db, true);
    library.add_pending(vec![files[2].clone()]);
    library
        .set_original_language(&[key(&files[2])], Some(german))
        .unwrap();
    library
        .set_original_language(&[key(&files[2])], Some(french.clone()))
        .unwrap();
    library.remove(&[key(&files[0])]);
    let warning = library.snapshot().warning.expect("the failure is shown");
    assert!(warning.contains("could not be saved"), "{warning}");

    refuse_writes(&db, false);
    // An unrelated change; nothing is left unsaved after it.
    library
        .set_original_language(&[key(&files[1])], Some(french.clone()))
        .unwrap();
    assert_eq!(library.snapshot().warning, None);
    let before = library.snapshot().files;
    drop(library);

    let (library, _) = Library::load(open(&dir.0)).unwrap();
    let after = library.snapshot().files;
    let paths = |files: &[LibraryFile]| files.iter().map(|f| f.path.clone()).collect::<Vec<_>>();
    assert_eq!(paths(&after), [key(&files[1]), key(&files[2])]);
    assert_eq!(paths(&after), paths(&before));
    assert!(
        after
            .iter()
            .all(|f| f.original_language.as_ref() == Some(&french))
    );
}

/// D232: a write the database refuses for what it says is named and does not hold up the others.
#[test]
fn a_change_the_database_refuses_does_not_block_the_next() {
    let dir = TempDir::new("library-save-refused");
    let files = media(&dir.0);
    let db = open(&dir.0);
    let (mut library, _) = Library::load(Arc::clone(&db)).unwrap();
    db.write(|t| {
        t.execute_batch(
            "CREATE TRIGGER refuse BEFORE INSERT ON library_files WHEN NEW.name = 'a.mkv'
             BEGIN SELECT RAISE(ABORT, 'refused'); END;",
        )
    })
    .unwrap();
    library.add_pending(vec![files[0].clone()]);
    library.add_pending(vec![files[1].clone()]);
    let warning = library.snapshot().warning.expect("the loss stays named");
    assert!(warning.contains("could not be saved"), "{warning}");
    drop(library);
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(library.snapshot().files.len(), 1);
    assert_eq!(library.snapshot().files[0].path, key(&files[1]));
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
        FileStatus::Ready { proposal, .. } => *proposal,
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

    let listed = library
        .set_original_language(&[key(&files[0]), "not listed".to_owned()], Some(lang("de")))
        .unwrap();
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
    library
        .set_original_language(&[key(&files[0])], None)
        .unwrap();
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
        library
            .set_series_language(&series.key, Some(lang("en")))
            .unwrap(),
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
    library
        .set_original_language(&[key(&second)], Some(lang("de")))
        .unwrap();
    assert_eq!(
        proposal_of(&library, &second).original_language,
        Some(lang("de"))
    );
    assert_eq!(
        proposal_of(&library, &first).original_language,
        Some(lang("en"))
    );

    // Clearing the series leaves the file's own setting.
    assert_eq!(library.set_series_language(&series.key, None).unwrap(), 2);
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
    library
        .set_series_language(&series.key, Some(lang("ja")))
        .unwrap();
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
    assert_eq!(db::schema_version(&db, "library_files").unwrap(), 8);
    assert_eq!(db::schema_version(&db, "series_languages").unwrap(), 1);
    let (library, to_analyze) = Library::load(db).unwrap();
    assert_eq!(to_analyze, vec![files[0].clone()]);
    let file = file_of(&library, &files[0]);
    assert_eq!(file.name, "a.mkv");
    assert_eq!(file.original_language, None);
    assert_eq!(library.snapshot().warning, None);
}

/// The frame duration of the first video track of an analysed file.
fn video_frame_duration(library: &Library, path: &Path) -> Option<u32> {
    match status_of(library, path) {
        FileStatus::Ready { tracks, .. } => {
            tracks
                .iter()
                .find(|t| t.kind == TrackKind::Video)
                .unwrap_or_else(|| panic!("{} has no video track", path.display()))
                .frame_duration_ns
        }
        other => panic!("{} is not ready: {other:?}", path.display()),
    }
}

#[test]
fn a_list_analysed_before_frame_rates_is_read_once_more_and_keeps_the_changes() {
    let dir = TempDir::new("library-migrate-v7");
    let files = media(&dir.0);
    add_and_analyze_japanese(&dir.0, &files[..1]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    // The fixture has 25 frames per second: 40 ms per frame.
    assert_eq!(video_frame_duration(&library, &files[0]), Some(40_000_000));
    library
        .edit_track(&key(&files[0]), 2, TrackChange::Keep(Some(true)))
        .unwrap();
    drop(library);

    // The list as saved before D163: schema v7, tracks without the frame duration.
    let connection = rusqlite::Connection::open(dir.0.join("data").join(db::FILE_NAME)).unwrap();
    let json: String = connection
        .query_row("SELECT tracks FROM library_files", [], |r| r.get(0))
        .unwrap();
    let mut tracks: serde_json::Value = serde_json::from_str(&json).unwrap();
    for track in tracks.as_array_mut().unwrap() {
        track
            .as_object_mut()
            .unwrap()
            .remove("frameDurationNs")
            .unwrap();
    }
    connection
        .execute("UPDATE library_files SET tracks = ?1", [tracks.to_string()])
        .unwrap();
    connection
        .execute(
            "UPDATE schema_versions SET version = 7 WHERE table_name = 'library_files'",
            [],
        )
        .unwrap();
    drop(connection);

    let db = open(&dir.0);
    assert_eq!(db::schema_version(&db, "library_files").unwrap(), 8);
    let (library, to_analyze) = Library::load(db).unwrap();
    assert_eq!(to_analyze, vec![files[0].clone()]);
    let library = Mutex::new(library);
    analyze(&library, &to_analyze, Ok(mkvmerge_path()));
    let library = library::lock(&library);
    assert_eq!(video_frame_duration(&library, &files[0]), Some(40_000_000));
    assert_eq!(
        edit_count(&library, &files[0]),
        1,
        "the change by hand stays"
    );
}

// --- The user's changes to the proposal (MVP 3c-2a) ----------------------------------------------

fn edit_count(library: &Library, path: &Path) -> u32 {
    proposal_of(library, path).edit_count
}

#[test]
fn changes_by_hand_survive_a_restart_and_can_be_reverted() {
    let dir = TempDir::new("library-edits");
    let files = media(&dir.0);
    add_and_analyze_japanese(&dir.0, &files[..1]);
    let a = key(&files[0]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library
        .edit_track(&a, 2, TrackChange::Keep(Some(true)))
        .unwrap();
    library
        .edit_track(&a, 3, TrackChange::Default(Some(true)))
        .unwrap();
    assert_eq!(edit_count(&library, &files[0]), 2);
    drop(library);

    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    let proposal = proposal_of(&library, &files[0]);
    assert_eq!(proposal.edit_count, 2);
    let track = proposal.tracks.iter().find(|t| t.id == 2).unwrap();
    // The English audio track, which the rules remove, is kept by hand.
    assert!(track.keep && track.keep_manual);

    library.revert_edits(&a, Some(2)).unwrap();
    assert_eq!(edit_count(&library, &files[0]), 1);
    library.revert_edits(&a, None).unwrap();
    assert_eq!(edit_count(&library, &files[0]), 0);
    drop(library);
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(edit_count(&library, &files[0]), 0);
}

#[test]
fn changes_stay_when_a_new_analysis_finds_the_same_tracks() {
    let dir = TempDir::new("library-edits-same");
    let files = media(&dir.0);
    add_and_analyze_japanese(&dir.0, &files[..1]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library
        .edit_track(&key(&files[0]), 2, TrackChange::Keep(Some(true)))
        .unwrap();
    let to_analyze = library.reanalyze(&[key(&files[0])]);
    let library = Mutex::new(library);
    analyze(&library, &to_analyze, Ok(mkvmerge_path()));
    let library = library.into_inner().unwrap();
    assert_eq!(edit_count(&library, &files[0]), 1);
    assert_eq!(file_of(&library, &files[0]).notice, None);
}

#[test]
fn changes_are_dropped_with_a_notice_when_the_tracks_change() {
    let dir = TempDir::new("library-edits-other");
    let files = media(&dir.0);
    add_and_analyze_japanese(&dir.0, &files[..1]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library
        .edit_track(&key(&files[0]), 2, TrackChange::Keep(Some(true)))
        .unwrap();
    drop(library);

    // Another file at the same path: other track languages.
    fs::copy(fixture("movies/test-fr-movie.mkv"), &files[0]).unwrap();
    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(to_analyze, vec![files[0].clone()]);
    let library = Mutex::new(library);
    analyze(&library, &to_analyze, Ok(mkvmerge_path()));
    let library = library.into_inner().unwrap();
    assert_eq!(edit_count(&library, &files[0]), 0);
    let notice = file_of(&library, &files[0]).notice.unwrap();
    assert!(notice.contains("tracks of the file changed"), "{notice}");
    drop(library);

    // Dropped for good, and the notice was only for that moment.
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(edit_count(&library, &files[0]), 0);
    assert_eq!(file_of(&library, &files[0]).notice, None);
}

#[test]
fn changes_need_a_listed_analysed_file_and_an_existing_track() {
    let dir = TempDir::new("library-edits-refused");
    let files = media(&dir.0);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library.add_pending(vec![files[0].clone()]);
    let change = TrackChange::Keep(Some(false));
    let refused = |r: Result<(), AppError>| matches!(r, Err(AppError::InvalidState(_)));
    assert!(
        refused(library.edit_track(&key(&files[0]), 1, change.clone())),
        "pending"
    );
    assert!(refused(library.edit_track("not listed", 1, change.clone())));
    assert!(refused(library.revert_edits("not listed", None)));
    drop(library);

    // Analysed now: the pending file comes back from the start.
    let (library, to_analyze) = Library::load(open(&dir.0)).unwrap();
    let library = Mutex::new(library);
    analyze(&library, &to_analyze, Ok(mkvmerge_path()));
    let mut library = library.into_inner().unwrap();
    assert!(refused(library.edit_track(
        &key(&files[0]),
        99,
        change.clone()
    )));
    assert!(library.edit_track(&key(&files[0]), 1, change).is_ok());
}

#[test]
fn unreadable_stored_changes_are_dropped_and_reported() {
    let dir = TempDir::new("library-edits-broken");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files[..1]);
    let db = open(&dir.0);
    db.write(|t| {
        t.execute(
            "UPDATE library_files SET edits = '{\"tracks\": 3}' WHERE path = ?1",
            [key(&files[0])],
        )
    })
    .unwrap();
    let (mut library, _) = Library::load(Arc::clone(&db)).unwrap();
    assert_eq!(edit_count(&library, &files[0]), 0);
    let warning = library.snapshot().warning.unwrap();
    assert!(
        warning.contains("could not be read") && warning.contains("a.mkv"),
        "{warning}"
    );
    // It stays through saves that work or fail (D232): the user closes it.
    library.add_pending(vec![files[1].clone()]);
    assert_eq!(library.snapshot().warning.as_ref(), Some(&warning));
    refuse_writes(&db, true);
    library.remove(&[key(&files[1])]);
    let both = library.snapshot().warning.unwrap();
    assert!(both.starts_with(&warning) && both.contains("could not be saved"));
    refuse_writes(&db, false);
    library.add_pending(vec![files[2].clone()]);
    assert_eq!(library.snapshot().warning.as_ref(), Some(&warning));
}

/// D97 addendum: Default, Original or Enabled switched on at a removed track keep it, in one step
/// that undo takes back whole; switching off keeps nothing.
#[test]
fn default_on_a_removed_track_keeps_it() {
    let dir = TempDir::new("library-edits-default-keeps");
    let files = media(&dir.0);
    add_and_analyze_japanese(&dir.0, &files[..1]);
    let a = key(&files[0]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    let track = |library: &Library, id: u32| {
        proposal_of(library, &files[0])
            .tracks
            .into_iter()
            .find(|t| t.id == id)
            .unwrap()
    };
    // Track 2, the English audio track, is removed by the rules.
    assert!(!track(&library, 2).keep);

    // Off at a removed track: only the flag.
    library
        .edit_track(&a, 2, TrackChange::Original(Some(false)))
        .unwrap();
    assert!(!track(&library, 2).keep);
    library.revert_edits(&a, None).unwrap();

    library
        .edit_track(&a, 2, TrackChange::Default(Some(true)))
        .unwrap();
    let kept = track(&library, 2);
    assert!(kept.keep && kept.keep_manual, "{kept:?}");
    assert!(kept.default.value && kept.default.manual, "{kept:?}");
    assert_eq!(edit_count(&library, &files[0]), 2);

    // One undo takes back the flag and the keep.
    library.step_history(library::Direction::Undo).unwrap();
    assert!(!track(&library, 2).keep);
    assert_eq!(edit_count(&library, &files[0]), 0);

    // Original switched on keeps it too.
    library
        .edit_track(&a, 2, TrackChange::Original(Some(true)))
        .unwrap();
    assert!(track(&library, 2).keep_manual);

    // SDH says what a subtitle is: the rules place it again, nothing is kept by hand.
    let subtitle = proposal_of(&library, &files[0])
        .tracks
        .into_iter()
        .find(|t| !t.keep && t.subtitle_kind.is_some())
        .expect("a.mkv has a removed subtitle");
    library
        .edit_track(&a, subtitle.id, TrackChange::HearingImpaired(Some(true)))
        .unwrap();
    let after = track(&library, subtitle.id);
    assert!(
        after.hearing_impaired.manual && !after.keep_manual,
        "{after:?}"
    );
}

/// D97 addendum 2: the keep that came with a flag goes when the flag goes, as in the window
/// (a second click sends the opposite value), also when another track takes the default.
#[test]
fn a_keep_from_a_flag_goes_with_the_flag() {
    let dir = TempDir::new("library-edits-flag-keep-goes");
    let files = media(&dir.0);
    add_and_analyze_japanese(&dir.0, &files[..1]);
    let a = key(&files[0]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    let track = |library: &Library, id: u32| {
        proposal_of(library, &files[0])
            .tracks
            .into_iter()
            .find(|t| t.id == id)
            .unwrap()
    };

    // On, then off again: back to the proposal.
    library
        .edit_track(&a, 2, TrackChange::Default(Some(true)))
        .unwrap();
    assert!(track(&library, 2).keep);
    library
        .edit_track(&a, 2, TrackChange::Default(Some(false)))
        .unwrap();
    assert!(!track(&library, 2).keep);
    assert_eq!(edit_count(&library, &files[0]), 0);

    // Kept by hand first: the keep stays when the flag goes.
    library
        .edit_track(&a, 2, TrackChange::Keep(Some(true)))
        .unwrap();
    library
        .edit_track(&a, 2, TrackChange::Default(Some(true)))
        .unwrap();
    library
        .edit_track(&a, 2, TrackChange::Default(Some(false)))
        .unwrap();
    let kept = track(&library, 2);
    assert!(kept.keep && kept.keep_manual, "{kept:?}");
    library.revert_edits(&a, None).unwrap();

    // The default moves to another subtitle (the kept German full one, 5): the removed one that
    // had it is removed again.
    let first = proposal_of(&library, &files[0])
        .tracks
        .into_iter()
        .find(|t| !t.keep && t.subtitle_kind.is_some())
        .expect("a.mkv has a removed subtitle")
        .id;
    let second = 5;
    assert!(track(&library, second).keep);
    library
        .edit_track(&a, first, TrackChange::Default(Some(true)))
        .unwrap();
    assert!(track(&library, first).keep);
    library
        .edit_track(&a, second, TrackChange::Default(Some(true)))
        .unwrap();
    assert!(track(&library, second).keep);
    assert!(!track(&library, first).keep);

    // After a restart the keep still goes with its flag.
    library
        .edit_track(&a, first, TrackChange::Default(Some(true)))
        .unwrap();
    drop(library);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert!(track(&library, first).keep);
    library
        .edit_track(&a, first, TrackChange::Default(Some(false)))
        .unwrap();
    assert!(!track(&library, first).keep);
}

/// D98: switching on Forced, SDH or Commentary switches the others off, so a track is one of
/// them; an off the rules give anyway is no change of its own, and one click is one undo.
#[test]
fn switching_on_forced_sdh_or_commentary_switches_the_others_off() {
    let dir = TempDir::new("library-edits-one-kind");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files[..1]);
    let a = key(&files[0]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    let track = |library: &Library, id: u32| {
        proposal_of(library, &files[0])
            .tracks
            .into_iter()
            .find(|t| t.id == id)
            .unwrap()
    };
    let on = |library: &Library, id: u32| {
        let t = track(library, id);
        [t.forced.value, t.hearing_impaired.value, t.commentary.value]
    };
    // The German full subtitle (5), kept by the rules.
    assert!(track(&library, 5).keep);

    library
        .edit_track(&a, 5, TrackChange::Forced(Some(true)))
        .unwrap();
    assert_eq!(on(&library, 5), [true, false, false]);
    library
        .edit_track(&a, 5, TrackChange::HearingImpaired(Some(true)))
        .unwrap();
    assert_eq!(on(&library, 5), [false, true, false]);
    assert_eq!(
        edit_count(&library, &files[0]),
        1,
        "the offs come from the rules"
    );
    library
        .edit_track(&a, 5, TrackChange::Commentary(Some(true)))
        .unwrap();
    assert_eq!(on(&library, 5), [false, false, true]);
    assert_eq!(
        track(&library, 5).subtitle_kind,
        Some(muxo_core::rules::SubtitleKind::Commentary)
    );

    // One undo: SDH again, as before the click.
    library.step_history(library::Direction::Undo).unwrap();
    assert_eq!(on(&library, 5), [false, true, false]);

    // Audio: SDH or Commentary (track 1, the German audio).
    library
        .edit_track(&a, 1, TrackChange::HearingImpaired(Some(true)))
        .unwrap();
    library
        .edit_track(&a, 1, TrackChange::Commentary(Some(true)))
        .unwrap();
    let audio = track(&library, 1);
    assert!(
        audio.commentary.value && !audio.hearing_impaired.value,
        "{audio:?}"
    );

    // Switching off leaves the others alone.
    library
        .edit_track(&a, 1, TrackChange::Commentary(Some(false)))
        .unwrap();
    let audio = track(&library, 1);
    assert!(!audio.commentary.value && !audio.hearing_impaired.value);
}

#[test]
fn switching_back_to_the_rules_value_drops_the_change() {
    // a.mkv: no Original flag, so "Other original" applies: the rules give no audio track the
    // default flag, but make the German full subtitle (5) default.
    let dir = TempDir::new("library-edits-back");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files[..1]);
    let a = key(&files[0]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();

    // On and off again, as in the window: back to the proposal, nothing left to count.
    library
        .edit_track(&a, 1, TrackChange::Default(Some(true)))
        .unwrap();
    assert_eq!(edit_count(&library, &files[0]), 1);
    library
        .edit_track(&a, 1, TrackChange::Default(Some(false)))
        .unwrap();
    assert_eq!(edit_count(&library, &files[0]), 0);

    // Setting what the rules set anyway is no change either.
    library
        .edit_track(&a, 3, TrackChange::Default(Some(false)))
        .unwrap();
    library
        .edit_track(&a, 1, TrackChange::Keep(Some(true)))
        .unwrap();
    assert_eq!(edit_count(&library, &files[0]), 0);

    // A value the rules would not set stays, with its dot.
    library
        .edit_track(&a, 5, TrackChange::Default(Some(false)))
        .unwrap();
    assert_eq!(edit_count(&library, &files[0]), 1);
    let proposal = proposal_of(&library, &files[0]);
    let subtitle = proposal.tracks.iter().find(|t| t.id == 5).unwrap();
    assert!(!subtitle.default.value && subtitle.default.manual);
}

#[test]
fn a_default_set_by_hand_moves_between_tracks_of_a_kind() {
    // As in the window: default on one audio track, then on the other.
    let dir = TempDir::new("library-edits-default");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files[..1]);
    let a = key(&files[0]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library
        .edit_track(&a, 1, TrackChange::Default(Some(true)))
        .unwrap();
    library
        .edit_track(&a, 3, TrackChange::Default(Some(true)))
        .unwrap();

    let proposal = proposal_of(&library, &files[0]);
    let default_audio: Vec<u32> = proposal
        .tracks
        .iter()
        .filter(|t| t.id == 1 || t.id == 3)
        .filter(|t| t.default.value)
        .map(|t| t.id)
        .collect();
    assert_eq!(default_audio, [3]);
    assert_eq!(proposal.edit_count, 1);
}

#[test]
fn language_and_name_by_hand_are_checked_saved_and_reverted() {
    // a.mkv: track 2 is the English audio track "English 5.1".
    let dir = TempDir::new("library-edits-text");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files[..1]);
    let a = key(&files[0]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    let invalid = |r: Result<(), AppError>| matches!(r, Err(AppError::InvalidInput(_)));

    let german_word = TrackChange::Language(LanguageTag::parse("German"));
    assert!(invalid(library.edit_track(&a, 2, german_word)));
    let two_lines = TrackChange::Name(Some("English\n5.1".to_owned()));
    assert!(invalid(library.edit_track(&a, 2, two_lines)));
    assert_eq!(edit_count(&library, &files[0]), 0);

    // Typed back to the proposal (the file's language, the template's name, D24): no change.
    library
        .edit_track(&a, 2, TrackChange::Language(LanguageTag::parse("eng")))
        .unwrap();
    library
        .edit_track(
            &a,
            2,
            TrackChange::Name(Some("  English AC3 5.1 ".to_owned())),
        )
        .unwrap();
    assert_eq!(edit_count(&library, &files[0]), 0);

    library
        .edit_track(&a, 2, TrackChange::Language(LanguageTag::parse("ger")))
        .unwrap();
    library
        .edit_track(&a, 2, TrackChange::Name(Some("Deutsch".to_owned())))
        .unwrap();
    drop(library);

    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    let proposal = proposal_of(&library, &files[0]);
    let track = proposal.tracks.iter().find(|t| t.id == 2).unwrap();
    assert_eq!(
        track.language.value.as_deref(),
        Some("de"),
        "stored canonical"
    );
    assert_eq!(track.language.in_file.as_deref(), Some("en"));
    assert_eq!(track.name.value.as_deref(), Some("Deutsch"));
    assert_eq!(proposal.edit_count, 2);

    library.revert_edits(&a, Some(2)).unwrap();
    let proposal = proposal_of(&library, &files[0]);
    let track = proposal.tracks.iter().find(|t| t.id == 2).unwrap();
    assert_eq!(track.name.value.as_deref(), Some("English AC3 5.1"));
    assert_eq!(proposal.edit_count, 0);
}

fn kept_ids(library: &Library, path: &Path) -> Vec<u32> {
    proposal_of(library, path)
        .tracks
        .iter()
        .filter(|t| t.keep)
        .map(|t| t.id)
        .collect()
}

#[test]
fn tracks_move_within_their_kind_and_back_to_the_rules() {
    // a.mkv, "Other original": German audio 1 (5.1) before 3 (2.0); subtitles German full (5)
    // before English full (6); the forced German subtitle (4) is removed.
    let dir = TempDir::new("library-move");
    let files = media(&dir.0);
    add_and_analyze_japanese(&dir.0, &files[..1]);
    let a = key(&files[0]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(kept_ids(&library, &files[0]), [0, 1, 3, 5, 6]);

    // At the edge nothing happens; the subtitles do not take part in an audio move.
    library.move_track(&a, 1, MoveDirection::Up).unwrap();
    library.move_track(&a, 3, MoveDirection::Down).unwrap();
    assert_eq!(edit_count(&library, &files[0]), 0);

    library.move_track(&a, 3, MoveDirection::Up).unwrap();
    assert_eq!(kept_ids(&library, &files[0]), [0, 3, 1, 5, 6]);
    assert_eq!(edit_count(&library, &files[0]), 1);
    let moved = proposal_of(&library, &files[0]);
    assert!(
        moved
            .tracks
            .iter()
            .find(|t| t.id == 3)
            .unwrap()
            .position_manual
    );
    drop(library);

    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(kept_ids(&library, &files[0]), [0, 3, 1, 5, 6], "saved");
    // Back to the rules' order: no change left.
    library.move_track(&a, 3, MoveDirection::Down).unwrap();
    assert_eq!(kept_ids(&library, &files[0]), [0, 1, 3, 5, 6]);
    assert_eq!(edit_count(&library, &files[0]), 0);

    // A removed track cannot move.
    let refused = library.move_track(&a, 4, MoveDirection::Up);
    assert!(
        matches!(refused, Err(AppError::InvalidState(_))),
        "{refused:?}"
    );
}

#[test]
fn reverting_takes_a_track_out_of_the_users_order() {
    let dir = TempDir::new("library-move-revert");
    let files = media(&dir.0);
    add_and_analyze_japanese(&dir.0, &files[..1]);
    let a = key(&files[0]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library.move_track(&a, 6, MoveDirection::Up).unwrap();
    assert_eq!(kept_ids(&library, &files[0]), [0, 1, 3, 6, 5]);

    library.revert_edits(&a, Some(6)).unwrap();
    assert_eq!(kept_ids(&library, &files[0]), [0, 1, 3, 5, 6]);
    assert_eq!(edit_count(&library, &files[0]), 0);

    library.move_track(&a, 6, MoveDirection::Up).unwrap();
    library.revert_edits(&a, None).unwrap();
    assert_eq!(edit_count(&library, &files[0]), 0);
}

#[test]
fn the_video_track_is_named_after_the_file_without_extension() {
    let dir = TempDir::new("library-video-title");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files[..1]);
    // After a restart too: the name is made again from the stored tracks.
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    let proposal = proposal_of(&library, &files[0]);
    let video = proposal.tracks.iter().find(|t| t.id == 0).unwrap();
    assert_eq!(video.name.value.as_deref(), Some("a"));
    assert_eq!(video.name.reason.as_deref(), Some("The file name"));
}

/// The rules with an English audio slot added to the profile that applies to `path`.
fn rules_keeping_english_audio(library: &Library, path: &Path) -> RuleSet {
    let name = proposal_of(library, path)
        .profile
        .expect("a profile applies");
    let mut rules = library.rules().clone();
    let profile = rules.profiles.iter_mut().find(|p| p.name == name).unwrap();
    profile.audio.push(AudioSlot {
        // Sent as the editor sends it, as a legacy code; saved in canonical form.
        language: serde_json::from_str(r#"{"code":"eng"}"#).unwrap(),
        default: false,
        conditions: Vec::new(),
        enabled: true,
        best_only: false,
    });
    rules
}

fn kept_by_rules(library: &Library, path: &Path, id: u32) -> bool {
    let proposal = proposal_of(library, path);
    let track = proposal.tracks.iter().find(|t| t.id == id).unwrap();
    assert!(!track.keep_manual, "track {id} is not changed by hand");
    track.keep
}

#[test]
fn saved_rules_apply_at_once_and_after_a_restart_and_keep_changes() {
    let dir = TempDir::new("library-rules");
    let files = media(&dir.0);
    add_and_analyze_japanese(&dir.0, &files[..1]);
    let a = key(&files[0]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(library.rules(), &RuleSet::default());
    library
        .edit_track(&a, 3, TrackChange::Default(Some(true)))
        .unwrap();
    // The English audio track is removed by the default rules.
    assert!(!kept_by_rules(&library, &files[0], 2));

    let rules = rules_keeping_english_audio(&library, &files[0]);
    library.set_rules(rules).unwrap();
    assert!(
        kept_by_rules(&library, &files[0], 2),
        "new rules apply at once"
    );
    assert_eq!(
        edit_count(&library, &files[0]),
        1,
        "the change by hand stays"
    );
    let saved = library.rules().clone();
    drop(library);

    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(library.rules(), &saved);
    assert_eq!(library.snapshot().rules_notice, None);
    assert!(
        kept_by_rules(&library, &files[0], 2),
        "the rules survive a restart"
    );
    assert_eq!(edit_count(&library, &files[0]), 1);
    let slot = saved.profiles.iter().flat_map(|p| &p.audio).last().unwrap();
    assert_eq!(slot.language, LanguageRef::Code(lang("en")));

    library.reset_rules().unwrap();
    assert!(!kept_by_rules(&library, &files[0], 2));
    drop(library);
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(library.rules(), &RuleSet::default());
    assert_eq!(edit_count(&library, &files[0]), 1);
}

#[test]
fn refused_rules_change_nothing() {
    let dir = TempDir::new("library-rules-refused");
    let files = media(&dir.0);
    add_and_analyze_japanese(&dir.0, &files[..1]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    let mut rules = rules_keeping_english_audio(&library, &files[0]);
    rules.profiles[0].name = String::new();
    assert!(matches!(
        library.set_rules(rules),
        Err(AppError::InvalidInput(_))
    ));
    assert_eq!(library.rules(), &RuleSet::default());
    assert!(!kept_by_rules(&library, &files[0], 2));
    drop(library);
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(library.rules(), &RuleSet::default());
}

#[test]
fn unreadable_saved_rules_give_the_defaults_and_are_kept_until_saved() {
    let dir = TempDir::new("library-rules-unreadable");
    let db = open(&dir.0);
    let stored = r#"{"profiles":"not a list"}"#;
    db.write(|t| t.execute("INSERT INTO rules (id, rule_set) VALUES (1, ?1)", [stored]))
        .unwrap();
    let read_back = |db: &Db| {
        db.read(|c| c.query_row("SELECT rule_set FROM rules", [], |r| r.get::<_, String>(0)))
            .unwrap()
    };

    let (mut library, _) = Library::load(Arc::clone(&db)).unwrap();
    assert_eq!(library.rules(), &RuleSet::default());
    let notice = library.snapshot().rules_notice.expect("the user is told");
    assert!(notice.contains("could not be read"), "{notice}");
    assert_eq!(read_back(&db), stored, "nothing is overwritten on start");

    library.set_rules(RuleSet::default()).unwrap();
    assert_eq!(library.snapshot().rules_notice, None);
    assert_ne!(read_back(&db), stored);
}

#[test]
fn saved_rules_from_before_one_format_list_keep_their_format_order() {
    let dir = TempDir::new("library-rules-formats");
    let db = open(&dir.0);
    // Saved with an old version: ranked format names apart from the codec → format pairs.
    let mut old = serde_json::to_value(RuleSet::default()).unwrap();
    let duplicates = old["subtitleDuplicates"].as_object_mut().unwrap();
    duplicates.insert(
        "formatPriority".to_owned(),
        serde_json::json!(["PGS", "SRT"]),
    );
    let stored = old.to_string();
    db.write(|t| t.execute("INSERT INTO rules (id, rule_set) VALUES (1, ?1)", [&stored]))
        .unwrap();

    let (library, _) = Library::load(db).unwrap();
    assert_eq!(
        library.snapshot().rules_notice,
        None,
        "old rules are read, not refused"
    );
    let codecs: Vec<&str> = library
        .rules()
        .subtitle_duplicates
        .formats
        .iter()
        .map(|(c, _)| c.as_str())
        .collect();
    assert_eq!(
        codecs,
        ["HDMV PGS", "SubRip/SRT", "SubStationAlpha", "VobSub"]
    );
}

#[test]
fn saved_rules_with_one_codec_list_are_read_with_two() {
    let dir = TempDir::new("library-rules-codecs");
    let db = open(&dir.0);
    // Saved before D92: one list of codec names for video and audio.
    let mut old = serde_json::to_value(RuleSet::default()).unwrap();
    let naming = old["naming"].as_object_mut().unwrap();
    naming.remove("videoCodecs");
    naming.remove("audioCodecs");
    naming.insert(
        "codecs".to_owned(),
        serde_json::json!([["AC-3", "DD"], ["HEVC/H.265/MPEG-H", "HEVC"]]),
    );
    let stored = old.to_string();
    db.write(|t| t.execute("INSERT INTO rules (id, rule_set) VALUES (1, ?1)", [&stored]))
        .unwrap();

    let (library, _) = Library::load(db).unwrap();
    assert_eq!(
        library.snapshot().rules_notice,
        None,
        "old rules are read, not refused"
    );
    let naming = &library.rules().naming;
    assert_eq!(
        naming.video_codecs,
        [("HEVC/H.265/MPEG-H".to_owned(), "HEVC".to_owned())]
    );
    assert_eq!(naming.audio_codecs, [("AC-3".to_owned(), "DD".to_owned())]);
}

#[test]
fn seen_values_without_a_name_are_noted_once_and_kept() {
    let dir = TempDir::new("library-seen");
    let files = media(&dir.0);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    // Rules without channel names and subtitle formats: everything the file has is unnamed.
    let mut rules = RuleSet::default();
    rules.naming.channels.clear();
    rules.subtitle_duplicates.formats.clear();
    library.set_rules(rules).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(files[..1].to_vec());
    analyze(&library, &added.to_analyze, Ok(mkvmerge_path()));

    let mut library = library.into_inner().unwrap();
    let new = library.snapshot().new_unnamed;
    assert!(!new.is_empty(), "the file has audio with channels");
    assert!(
        new.iter().all(|v| v.kind == SeenKind::Channels
            || (v.kind == SeenKind::Codec && v.track_kind == TrackKind::Subtitles)),
        "only channels and subtitle codecs are told: {new:?}"
    );
    let seen = library.seen_values().unwrap();
    assert!(
        seen.iter()
            .any(|v| v.kind == SeenKind::Codec && v.track_kind == TrackKind::Video)
    );
    assert!(seen.iter().all(|v| v.files == 1), "{seen:?}");
    // Rules that name the channel counts take them off the news; the subtitle codecs stay.
    let mut rules = library.rules().clone();
    for value in new.iter().filter(|v| v.kind == SeenKind::Channels) {
        rules
            .naming
            .channels
            .push((value.value.parse().unwrap(), "x".to_owned()));
    }
    library.set_rules(rules).unwrap();
    let left = library.snapshot().new_unnamed;
    assert!(left.iter().all(|v| v.kind == SeenKind::Codec), "{left:?}");
    library.dismiss_new_unnamed();
    assert!(library.snapshot().new_unnamed.is_empty());

    // A new analysis of the same file is no news; the values stay after a restart.
    let again = library.reanalyze(&[key(&files[0])]);
    let library = Mutex::new(library);
    analyze(&library, &again, Ok(mkvmerge_path()));
    assert!(library::lock(&library).snapshot().new_unnamed.is_empty());
    drop(library);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(library.seen_values().unwrap(), seen);
    library.forget_seen_values().unwrap();
    assert!(library.seen_values().unwrap().is_empty());
}

#[test]
fn without_a_database_rules_apply_in_memory() {
    let mut library = Library::in_memory();
    let rules = RuleSet {
        unlisted: muxo_core::rules::Unlisted::Keep,
        ..RuleSet::default()
    };
    library.set_rules(rules.clone()).unwrap();
    assert_eq!(library.rules(), &rules);
    library.reset_rules().unwrap();
    assert_eq!(library.rules(), &RuleSet::default());
}

fn remuxed_of(library: &Library, path: &Path) -> Option<String> {
    file_of(library, path).remuxed.map(|r| r.output)
}

fn outcome(output: &str) -> RemuxOutcome {
    RemuxOutcome {
        output: PathBuf::from(output),
        warnings: None,
        differences: Vec::new(),
    }
}

#[test]
fn a_remux_record_from_before_the_check_loads_without_differences() {
    // Saved before D131: no "differences" in the JSON.
    let old = r#"{"output":"out/a.mkv","atMs":1,"warnings":null,"inPlace":false}"#;
    let record: Remuxed = serde_json::from_str(old).unwrap();
    assert!(record.differences.is_empty());
    assert_eq!(record.output, "out/a.mkv");
}

#[test]
fn a_remux_result_survives_a_restart_and_ends_with_a_change_by_hand() {
    let dir = TempDir::new("library-remuxed");
    let files = media(&dir.0);
    add_and_analyze(&dir.0, &files[..1]);
    let a = key(&files[0]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert!(library.mark_remuxed(&a, &outcome("out/a.mkv")));
    assert!(!library.mark_remuxed("not/listed.mkv", &outcome("out/x.mkv")));
    drop(library);

    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(
        remuxed_of(&library, &files[0]).as_deref(),
        Some("out/a.mkv")
    );
    // A change by hand asks for a new remux, also after a restart.
    library
        .edit_track(&a, 2, TrackChange::Keep(Some(true)))
        .unwrap();
    assert_eq!(remuxed_of(&library, &files[0]), None);
    drop(library);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(remuxed_of(&library, &files[0]), None);

    // So do the original language and a new analysis; changed rules do not.
    library.mark_remuxed(&a, &outcome("out/a.mkv"));
    library.set_rules(RuleSet::default()).unwrap();
    assert!(remuxed_of(&library, &files[0]).is_some());
    library
        .set_original_language(std::slice::from_ref(&a), Some(lang("fr")))
        .unwrap();
    assert_eq!(remuxed_of(&library, &files[0]), None);

    library.mark_remuxed(&a, &outcome("out/a.mkv"));
    let to_analyze = library.reanalyze(std::slice::from_ref(&a));
    let library = Mutex::new(library);
    analyze(&library, &to_analyze, Ok(mkvmerge_path()));
    let library = library.into_inner().unwrap();
    assert_eq!(remuxed_of(&library, &files[0]), None);
}

#[test]
fn the_output_folder_is_checked_and_saved() {
    let dir = TempDir::new("settings-output");
    let target = dir.0.join("out");
    fs::create_dir_all(&target).unwrap();
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.output_dir(), None);

    for refused in ["", "  ", "relative/folder"] {
        assert!(
            matches!(
                settings.set_output_dir(refused),
                Err(AppError::InvalidInput(_))
            ),
            "{refused:?} should be refused"
        );
    }
    assert_eq!(settings.output_dir(), None, "refused input changes nothing");

    // The disk is not asked (D112): a folder on a server that is off is saved at once instead of
    // holding the window until the system gives up. 192.0.2.1 is a test address nobody answers.
    let unreachable = if cfg!(windows) {
        r"\\192.0.2.1\share\out".to_owned()
    } else {
        dir.0.join("missing").to_string_lossy().into_owned()
    };
    let started = std::time::Instant::now();
    let saved = settings.set_output_dir(&unreachable).unwrap();
    assert!(
        started.elapsed() < std::time::Duration::from_secs(1),
        "saving must not wait for the folder"
    );
    assert_eq!(saved, PathBuf::from(&unreachable));

    let set = settings
        .set_output_dir(&format!(" {} ", target.display()))
        .unwrap();
    assert_eq!(set, target);
    drop(settings);
    let settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.output_dir(), Some(target.as_path()));

    let mut memory = Settings::in_memory();
    memory.set_output_dir(&target.to_string_lossy()).unwrap();
    assert_eq!(memory.output_dir(), Some(target.as_path()));
}

#[test]
fn a_listed_file_is_found_without_copying_the_list() {
    let dir = TempDir::new("library-file");
    let files = media(&dir.0);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library.add_pending(files.to_vec());
    let found = library.file(&key(&files[1])).unwrap();
    assert_eq!(found.path, key(&files[1]));
    assert!(library.file("not listed.mkv").is_none());
    assert_eq!(library.files().len(), files.len());
}

#[test]
fn changes_apply_to_files_with_the_same_tracks_only() {
    // a.mkv and b.mkv: the same film twice; fr.mkv: other languages; late.mkv: not analysed.
    let dir = TempDir::new("library-apply-edits");
    let media = dir.0.join("media");
    fs::create_dir_all(&media).unwrap();
    let [a, b, fr, late] = ["a.mkv", "b.mkv", "fr.mkv", "late.mkv"].map(|name| media.join(name));
    fs::copy(fixture("movies/test-de-movie.mkv"), &a).unwrap();
    fs::copy(fixture("movies/test-de-movie.mkv"), &b).unwrap();
    fs::copy(fixture("movies/test-fr-movie.mkv"), &fr).unwrap();
    fs::copy(fixture("movies/test-de-movie.mkv"), &late).unwrap();
    add_and_analyze_japanese(&dir.0, &[a.clone(), b.clone(), fr.clone()]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library.add_pending(vec![late.clone()]);

    // Without changes there is nothing to apply.
    assert!(matches!(
        library.same_tracks(&key(&a)),
        Err(AppError::InvalidState(_))
    ));
    library
        .edit_track(&key(&a), 2, TrackChange::Keep(Some(true)))
        .unwrap();
    library
        .edit_track(&key(&a), 0, TrackChange::Name(Some("Film A".to_owned())))
        .unwrap();
    library
        .edit_track(&key(&a), 1, TrackChange::Name(Some("Deutsch".to_owned())))
        .unwrap();
    assert_eq!(edit_count(&library, &a), 3);
    // b has a change of its own, which the applied ones replace.
    library
        .edit_track(&key(&b), 5, TrackChange::Default(Some(false)))
        .unwrap();

    let checks = library.same_tracks(&key(&a)).unwrap();
    let difference = |path: &Path| {
        checks
            .iter()
            .find(|c| c.path == key(path))
            .unwrap()
            .difference
            .clone()
    };
    assert_eq!(checks.len(), 3, "every other file, not a itself");
    assert_eq!(difference(&b), None);
    assert!(difference(&fr).is_some_and(|d| d.contains("instead of")));
    assert_eq!(difference(&late).as_deref(), Some("Not analysed yet"));

    let outcome = library
        .apply_edits(&key(&a), &[key(&a), key(&b), key(&fr), key(&late)])
        .unwrap();
    assert_eq!(outcome.applied, 1);
    let skipped: Vec<&str> = outcome.skipped.iter().map(|s| s.path.as_str()).collect();
    assert_eq!(skipped, [key(&fr), key(&late)]);
    assert_eq!(edit_count(&library, &fr), 0);

    // The video track's name stays the file's own; keep and the audio name came over.
    let proposal = proposal_of(&library, &b);
    assert_eq!(proposal.edit_count, 2);
    let track = |id: u32| proposal.tracks.iter().find(|t| t.id == id).unwrap().clone();
    assert!(track(2).keep && track(2).keep_manual);
    assert!(!track(5).default.manual, "b's own change was replaced");
    assert_ne!(track(0).name.value.as_deref(), Some("Film A"));
    assert_eq!(track(1).name.value.as_deref(), Some("Deutsch"));
    drop(library);

    // Saved, and each file is reverted by itself.
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(edit_count(&library, &b), 2);
    library.revert_edits(&key(&b), None).unwrap();
    assert_eq!(edit_count(&library, &b), 0);
    assert_eq!(edit_count(&library, &a), 3);
}

#[test]
fn an_applied_change_the_rules_give_there_anyway_is_dropped() {
    let dir = TempDir::new("library-apply-given");
    let media = dir.0.join("media");
    fs::create_dir_all(&media).unwrap();
    let [a, b] = ["a.mkv", "b.mkv"].map(|name| media.join(name));
    fs::copy(fixture("movies/test-de-movie.mkv"), &a).unwrap();
    fs::copy(fixture("movies/test-de-movie.mkv"), &b).unwrap();
    add_and_analyze_japanese(&dir.0, &[a.clone(), b.clone()]);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    // In b English is the original, so the rules keep its English audio track (2) by themselves.
    library
        .set_original_language(&[key(&b)], Some(lang("en")))
        .unwrap();
    let kept_in_b = |library: &Library| {
        proposal_of(library, &b)
            .tracks
            .iter()
            .find(|t| t.id == 2)
            .unwrap()
            .keep
    };
    assert!(kept_in_b(&library));
    library
        .edit_track(&key(&a), 2, TrackChange::Keep(Some(true)))
        .unwrap();
    assert_eq!(edit_count(&library, &a), 1);

    let outcome = library.apply_edits(&key(&a), &[key(&b)]).unwrap();
    assert_eq!(outcome.applied, 1);
    assert!(kept_in_b(&library));
    assert_eq!(edit_count(&library, &b), 0, "no change of the user's in b");
}

// --- Bulk editor (D128) ---------------------------------------------------------------------------

use muxo_core::library::TrackEdit;

fn remove(path: &Path, id: u32) -> TrackEdit {
    TrackEdit {
        path: key(path),
        track_id: id,
        change: TrackChange::Keep(Some(false)),
    }
}

#[test]
fn bulk_changes_are_one_step_saved_together_and_skip_files_without_tracks() {
    let dir = TempDir::new("library-bulk");
    let (mut library, a, b) = two_films(&dir.0);
    let late = dir.0.join("media").join("late.mkv");
    fs::copy(fixture("movies/test-de-movie.mkv"), &late).unwrap();
    library.add_pending(vec![late.clone()]);
    // The rules keep the German audio track (1) in both films.
    let kept = |library: &Library, path: &Path| {
        let track = proposal_of(library, path)
            .tracks
            .into_iter()
            .find(|t| t.id == 1)
            .unwrap();
        (track.keep, track.keep_manual)
    };
    assert_eq!(kept(&library, &a), (true, false));

    let outcome = library
        .edit_tracks(&[remove(&a, 1), remove(&b, 1), remove(&late, 1)])
        .unwrap();
    assert_eq!(outcome.applied, 2);
    let skipped: Vec<&str> = outcome.skipped.iter().map(|s| s.path.as_str()).collect();
    assert_eq!(skipped, [key(&late)]);
    assert!(outcome.skipped[0].reason.contains("not analysed"));
    assert_eq!(kept(&library, &a), (false, true));
    assert_eq!(kept(&library, &b), (false, true));
    assert_eq!(
        library.history().undo.as_deref(),
        Some("Remove 2 tracks · 2 files")
    );

    // One undo takes back the change in both files, one redo makes it again.
    let stepped = library.step_history(Direction::Undo).unwrap();
    assert_eq!(stepped.paths.len(), 2);
    assert_eq!(edit_count(&library, &a), 0);
    assert_eq!(edit_count(&library, &b), 0);
    library.step_history(Direction::Redo).unwrap();
    assert_eq!(edit_count(&library, &a), 1);
    drop(library);

    // Saved like changes by hand.
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(kept(&library, &a), (false, true));
    assert_eq!(kept(&library, &b), (false, true));
}

#[test]
fn a_bulk_change_the_rules_give_anyway_is_dropped_and_no_step() {
    let dir = TempDir::new("library-bulk-given");
    let (mut library, a, b) = two_films(&dir.0);
    let keep = |path: &Path| TrackEdit {
        path: key(path),
        track_id: 1,
        change: TrackChange::Keep(Some(true)),
    };
    let outcome = library.edit_tracks(&[keep(&a), keep(&b)]).unwrap();
    assert_eq!(outcome.applied, 2);
    assert_eq!(edit_count(&library, &a), 0);
    assert_eq!(edit_count(&library, &b), 0);
    assert_eq!(library.history().undo, None);
}

// --- Undo and redo (D63) --------------------------------------------------------------------------

use muxo_core::library::{Direction, MAX_STEPS};

/// Two copies of the German film, analysed, in a library loaded from `dir`.
fn two_films(dir: &Path) -> (Library, PathBuf, PathBuf) {
    let media = dir.join("media");
    fs::create_dir_all(&media).unwrap();
    let [a, b] = ["a.mkv", "b.mkv"].map(|name| media.join(name));
    fs::copy(fixture("movies/test-de-movie.mkv"), &a).unwrap();
    fs::copy(fixture("movies/test-de-movie.mkv"), &b).unwrap();
    add_and_analyze_japanese(dir, &[a.clone(), b.clone()]);
    let (library, _) = Library::load(open(dir)).unwrap();
    (library, a, b)
}

#[test]
fn track_changes_are_undone_and_redone_across_files() {
    let dir = TempDir::new("history-tracks");
    let (mut library, a, b) = two_films(&dir.0);
    library
        .edit_track(&key(&a), 2, TrackChange::Keep(Some(true)))
        .unwrap();
    library
        .edit_track(&key(&b), 5, TrackChange::Default(Some(false)))
        .unwrap();
    assert_eq!(
        library.history().undo.as_deref(),
        Some("Change subtitle track 2 · b.mkv")
    );

    // One history across the files: the last change first, wherever it was.
    let stepped = library.step_history(Direction::Undo).unwrap();
    assert_eq!(stepped.paths, [key(&b)]);
    assert_eq!(edit_count(&library, &b), 0);
    assert_eq!(edit_count(&library, &a), 1);
    library.step_history(Direction::Undo).unwrap();
    assert_eq!(edit_count(&library, &a), 0);
    assert_eq!(library.history().undo, None);
    assert!(matches!(
        library.step_history(Direction::Undo),
        Err(AppError::InvalidState(_))
    ));

    library.step_history(Direction::Redo).unwrap();
    assert_eq!(edit_count(&library, &a), 1);
    assert_eq!(
        library.history().redo.as_deref(),
        Some("Change subtitle track 2 · b.mkv")
    );
    // A new change ends the steps forward.
    library.move_track(&key(&a), 3, MoveDirection::Up).unwrap();
    assert_eq!(library.history().redo, None);
    assert_eq!(
        library.history().undo.as_deref(),
        Some("Move audio track 3 · a.mkv")
    );
    drop(library);

    // Undone values are saved like changes by hand; the steps end with the app.
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(edit_count(&library, &a), 2);
    assert_eq!(edit_count(&library, &b), 0);
    assert_eq!(library.snapshot().history.undo, None);
}

#[test]
fn a_change_that_changes_nothing_is_no_step() {
    let dir = TempDir::new("history-nothing");
    let (mut library, a, _) = two_films(&dir.0);
    // The rules keep the German audio track already; the first kept audio track stays first.
    library
        .edit_track(&key(&a), 1, TrackChange::Keep(Some(true)))
        .unwrap();
    library.move_track(&key(&a), 1, MoveDirection::Up).unwrap();
    library.revert_edits(&key(&a), None).unwrap();
    assert_eq!(library.history().undo, None);
}

#[test]
fn applying_reverting_several_and_an_original_language_are_one_step_each() {
    let dir = TempDir::new("history-groups");
    let (mut library, a, b) = two_films(&dir.0);
    library
        .edit_track(&key(&a), 2, TrackChange::Keep(Some(true)))
        .unwrap();
    library
        .edit_track(&key(&b), 5, TrackChange::Default(Some(false)))
        .unwrap();
    library.apply_edits(&key(&a), &[key(&b)]).unwrap();
    assert_eq!(
        library.history().undo.as_deref(),
        Some("Apply 1 change to 1 file")
    );
    library.step_history(Direction::Undo).unwrap();
    // b has its own change again.
    let own = proposal_of(&library, &b);
    assert!(
        own.tracks
            .iter()
            .find(|t| t.id == 5)
            .unwrap()
            .default
            .manual
    );

    library.revert_all_edits(&[key(&a), key(&b)]).unwrap();
    assert_eq!(
        library.history().undo.as_deref(),
        Some("Revert all changes · 2 files")
    );
    assert_eq!(edit_count(&library, &a) + edit_count(&library, &b), 0);
    let stepped = library.step_history(Direction::Undo).unwrap();
    assert_eq!(stepped.paths.len(), 2);
    assert_eq!(edit_count(&library, &a), 1);
    assert_eq!(edit_count(&library, &b), 1);

    library
        .set_original_language(&[key(&a), key(&b)], Some(lang("en")))
        .unwrap();
    assert_eq!(
        library.history().undo.as_deref(),
        Some("Original language EN · 2 files")
    );
    library.step_history(Direction::Undo).unwrap();
    assert_eq!(file_of(&library, &a).original_language, Some(lang("ja")));
    assert_eq!(file_of(&library, &b).original_language, Some(lang("ja")));
}

#[test]
fn a_series_language_is_undone_without_touching_the_episodes_changes() {
    let dir = TempDir::new("history-series");
    let files = episodes(&dir.0);
    add_and_analyze(&dir.0, &files);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    let series = file_of(&library, &files[0]).series.unwrap().key;
    library
        .set_series_language(&series, Some(lang("ja")))
        .unwrap();
    assert!(
        library
            .history()
            .undo
            .is_some_and(|label| label.starts_with("Series language JA"))
    );
    library
        .edit_track(
            &key(&files[1]),
            1,
            TrackChange::Name(Some("Kept".to_owned())),
        )
        .unwrap();
    // The name is not undone here: undoing the series language must not take it.
    let name_step = library.step_history(Direction::Undo).unwrap();
    assert_eq!(name_step.paths, [key(&files[1])]);
    library.step_history(Direction::Redo).unwrap();
    // Now the series language is the second step back: skip over the name by redoing it later.
    library.step_history(Direction::Undo).unwrap();
    library.step_history(Direction::Undo).unwrap();
    assert_eq!(file_of(&library, &files[0]).series_language, None);
    library.step_history(Direction::Redo).unwrap();
    assert_eq!(
        file_of(&library, &files[1]).series_language,
        Some(lang("ja"))
    );
    library.step_history(Direction::Redo).unwrap();
    assert_eq!(edit_count(&library, &files[1]), 1);
    drop(library);
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(
        file_of(&library, &files[0]).series_language,
        Some(lang("ja"))
    );
    assert_eq!(edit_count(&library, &files[1]), 1);
}

#[test]
fn an_undo_leaves_out_files_gone_or_with_other_tracks() {
    let dir = TempDir::new("history-gone");
    let (mut library, a, b) = two_films(&dir.0);
    library
        .edit_track(&key(&a), 2, TrackChange::Keep(Some(true)))
        .unwrap();
    library.remove(&[key(&a)]);
    let stepped = library.step_history(Direction::Undo).unwrap();
    assert!(stepped.paths.is_empty());
    assert_eq!(stepped.skipped[0].reason, "No longer in the list");

    // b changes twice, then becomes another film with other tracks.
    library
        .edit_track(&key(&b), 2, TrackChange::Keep(Some(true)))
        .unwrap();
    library
        .edit_track(&key(&b), 5, TrackChange::Default(Some(false)))
        .unwrap();
    fs::copy(fixture("movies/test-fr-movie.mkv"), &b).unwrap();
    let to_analyze = library.reanalyze(&[key(&b)]);
    let library = Mutex::new(library);
    analyze(&library, &to_analyze, Ok(mkvmerge_path()));
    let mut library = library.into_inner().unwrap();
    let stepped = library.step_history(Direction::Undo).unwrap();
    assert_eq!(stepped.skipped[0].reason, "Its tracks changed since");
    assert_eq!(edit_count(&library, &b), 0);
}

#[test]
fn the_history_keeps_the_last_steps_only() {
    let dir = TempDir::new("history-limit");
    let (mut library, a, _) = two_films(&dir.0);
    for i in 0..=MAX_STEPS {
        library
            .edit_track(&key(&a), 1, TrackChange::Name(Some(format!("Name {i}"))))
            .unwrap();
    }
    for _ in 0..MAX_STEPS {
        library.step_history(Direction::Undo).unwrap();
    }
    assert_eq!(library.history().undo, None);
    // The first change is beyond the limit: its name stays.
    let proposal = proposal_of(&library, &a);
    let name = &proposal.tracks.iter().find(|t| t.id == 1).unwrap().name;
    assert_eq!(name.value.as_deref(), Some("Name 0"));
}
