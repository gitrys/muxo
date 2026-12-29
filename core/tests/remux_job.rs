//! The `remux-file` job (MVP 4a, D27) through the job system: queue, run, mark as remuxed, lock
//! changes meanwhile, clean up after an interrupted run.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::db::Db;
use muxo_core::edits::{MoveDirection, TrackChange};
use muxo_core::jobs::{JobContext, JobKind, JobManager, JobState, JobsSnapshot};
use muxo_core::language::LanguageTag;
use muxo_core::library::{self, Direction, EditsApplied, FileStamp, Library, TrackEdit};
use muxo_core::output_name::FileNaming;
use muxo_core::remux::{self, RemuxKind, RemuxParams};
use muxo_core::tmdb::{LocalTitle, Target, TmdbFound, TmdbMatch, TmdbType};
use muxo_core::{AppError, mkvmerge, platform, work};
use serde_json::Value;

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

fn mkvmerge_path() -> PathBuf {
    platform::find_tool(&mkvmerge::TOOL, &[repo_root()])
        .unwrap_or_else(|e| panic!("{e} These tests need mkvmerge, see tests/fixtures/README.md."))
}

/// A library in `dir` with `dir/media/Film.mkv` added and analysed; returns it and the file's key.
fn library_with_film(dir: &Path) -> (Arc<Db>, Arc<Mutex<Library>>, String) {
    library_with(dir, "Film.mkv")
}

/// A library in `dir` with a film `dir/media/<name>` added and analysed.
fn library_with(dir: &Path, name: &str) -> (Arc<Db>, Arc<Mutex<Library>>, String) {
    let media = dir.join("media");
    fs::create_dir_all(&media).unwrap();
    let film = media.join(name);
    fs::copy(
        repo_root().join("tests/fixtures/movies/test-de-movie.mkv"),
        &film,
    )
    .unwrap();
    let db = Arc::new(Db::open_in(&dir.join("data")).unwrap());
    let (library, _) = Library::load(Arc::clone(&db)).unwrap();
    let library = Arc::new(Mutex::new(library));
    let added = library::lock(&library).add_pending(vec![film.clone()]);
    let tools = AnalysisTools {
        mkvmerge: Ok(mkvmerge_path()),
        ffprobe: None,
    };
    analysis::analyze(
        &library,
        &added.to_analyze,
        &tools,
        1,
        &AtomicBool::new(false),
        |_, _| {},
    );
    (db, library, film.to_string_lossy().into_owned())
}

/// A cut-out WAV of `video` in `dir` as a sync names it (D122), and one of another video.
fn audio_of(dir: &Path, video: &Path) -> (PathBuf, PathBuf) {
    fs::create_dir_all(dir).unwrap();
    let ours = dir.join(format!(
        "{}-track.wav",
        muxo_core::file_cache::video_key(video)
    ));
    let other = dir.join(format!(
        "{}-track.wav",
        muxo_core::file_cache::video_key(Path::new("/elsewhere/Other.mkv"))
    ));
    fs::write(&ours, b"RIFF").unwrap();
    fs::write(&other, b"RIFF").unwrap();
    (ours, other)
}

fn wait_for(jobs: &JobManager, done: impl Fn(&JobsSnapshot) -> bool) -> JobsSnapshot {
    let start = Instant::now();
    loop {
        let snapshot = jobs.snapshot().unwrap();
        if done(&snapshot) {
            return snapshot;
        }
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "timed out: {snapshot:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn all_ended(snapshot: &JobsSnapshot) -> bool {
    snapshot
        .jobs
        .iter()
        .all(|j| !matches!(j.state, JobState::Queued | JobState::Running))
}

/// A file replaced after its analysis (D219): the plan was made for other tracks, so the job
/// refuses before it writes; after a new analysis it runs.
#[test]
fn a_file_changed_since_its_analysis_is_not_remuxed() {
    let dir = TempDir::new("remux-job-changed");
    let (db, library, film) = library_with_film(&dir.0);
    let out = dir.0.join("out");
    fs::create_dir_all(&out).unwrap();
    // After a restart the list still knows what it analysed.
    let (loaded, _) = Library::load(Arc::clone(&db)).unwrap();
    assert!(loaded.analysed_stamp(&film).is_some());
    assert_eq!(
        loaded.analysed_stamp(&film),
        FileStamp::of(Path::new(&film))
    );
    let kind = RemuxKind::new(
        Arc::clone(&library),
        Arc::new(muxo_core::tools::ToolLocator::new(vec![repo_root()])),
        Arc::new(|| {}),
    );
    let jobs = JobManager::start(db, vec![Arc::new(kind)], |_| {}).unwrap();
    fs::copy(
        repo_root().join("tests/fixtures/movies/test-subtitle-types.mkv"),
        &film,
    )
    .unwrap();

    remux::enqueue_remux(
        &jobs,
        &library::lock(&library),
        &out,
        std::slice::from_ref(&film),
    )
    .unwrap();
    let snapshot = wait_for(&jobs, all_ended);
    let job = &snapshot.jobs[0];
    assert_eq!(job.state, JobState::Failed, "{job:?}");
    assert!(
        format!("{:?}", job.error).contains("changed since it was analysed"),
        "{job:?}"
    );
    assert_eq!(
        fs::read_dir(&out).unwrap().count(),
        0,
        "nothing was written"
    );

    let path = Path::new(&film);
    let tracks = mkvmerge::identify(&mkvmerge_path(), path).unwrap();
    library::lock(&library).set_result(path, Ok(tracks), FileStamp::of(path));
    jobs.retry(job.id).unwrap();
    let snapshot = wait_for(&jobs, all_ended);
    assert_eq!(
        snapshot.jobs[0].state,
        JobState::Succeeded,
        "{:?}",
        snapshot.jobs[0]
    );
    jobs.shutdown();
}

/// "Remux all ready" takes exactly the files the window counts as ready (D83): both use one rule.
fn assert_same_ready(jobs: &JobManager, library: &std::sync::Mutex<Library>) {
    let guard = library::lock(library);
    let view = work::work_view(&jobs.snapshot().unwrap().jobs, guard.files());
    assert_eq!(view.ready, remux::ready_to_remux(jobs, &guard).unwrap());
}

#[test]
fn a_remux_job_writes_the_file_and_marks_it_remuxed() {
    let dir = TempDir::new("remux-job");
    let (db, library, film) = library_with_film(&dir.0);
    let out = dir.0.join("out");
    fs::create_dir_all(&out).unwrap();
    let audio = dir.0.join("audio");
    let (ours, other) = audio_of(&audio, Path::new(&film));
    let kind = RemuxKind::new(
        Arc::clone(&library),
        Arc::new(muxo_core::tools::ToolLocator::new(vec![repo_root()])),
        Arc::new(|| {}),
    )
    .with_audio_cache(audio);
    let jobs = JobManager::start(db, vec![Arc::new(kind)], |_| {}).unwrap();

    assert_eq!(
        remux::ready_to_remux(&jobs, &library::lock(&library)).unwrap(),
        std::slice::from_ref(&film)
    );
    assert_same_ready(&jobs, &library);
    let started = remux::enqueue_remux(
        &jobs,
        &library::lock(&library),
        &out,
        &[film.clone(), "not/listed.mkv".to_owned()],
    )
    .unwrap();
    assert_eq!(started.queued, 1);
    assert_eq!(started.skipped.len(), 1);
    assert_eq!(started.skipped[0].reason, "not in the file list");

    let snapshot = wait_for(&jobs, all_ended);
    let job = &snapshot.jobs[0];
    assert_eq!(job.state, JobState::Succeeded, "{job:?}");
    assert_eq!(job.subject.as_deref(), Some(film.as_str()));
    let remuxed = library::lock(&library)
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == film)
        .unwrap()
        .remuxed
        .expect("marked as remuxed");
    assert_eq!(PathBuf::from(&remuxed.output), out.join("Film.mkv"));
    assert_eq!(
        remuxed.differences,
        Vec::<String>::new(),
        "checked as planned"
    );
    assert!(out.join("Film.mkv").is_file());
    let names: Vec<_> = fs::read_dir(&out)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names.len(), 1, "no partial file is left: {names:?}");
    // Done: the audio a sync cut out of it goes, that of another file stays (D122).
    assert!(!ours.exists() && other.exists());

    // A remuxed file is no longer "ready", but it can be remuxed again on purpose.
    assert!(
        remux::ready_to_remux(&jobs, &library::lock(&library))
            .unwrap()
            .is_empty()
    );
    assert_same_ready(&jobs, &library);
    remux::enqueue_remux(
        &jobs,
        &library::lock(&library),
        &out,
        std::slice::from_ref(&film),
    )
    .unwrap();
    wait_for(&jobs, all_ended);
    assert!(out.join("Film (2).mkv").is_file());
    jobs.shutdown();
}

/// A stand-in for the remux that runs until it is cancelled, to hold a file "in remux".
struct Blocking;

impl JobKind for Blocking {
    fn kind(&self) -> &'static str {
        remux::JOB_KIND
    }
    fn run(&self, _: &Value, context: &JobContext<'_>) -> Result<(), AppError> {
        while !context.is_cancelled() {
            std::thread::sleep(Duration::from_millis(10));
        }
        Err(AppError::Cancelled("Cancelled.".to_owned()))
    }
}

/// The original language of several files or of a series (D27): one change to all of them, so
/// one file in a remux refuses it as a whole.
#[test]
fn a_change_to_several_files_is_refused_while_one_of_them_is_remuxed() {
    let dir = TempDir::new("remux-lock-many");
    let (db, library, film) = library_with_film(&dir.0);
    let second = dir.0.join("media").join("Second.mkv");
    fs::copy(
        repo_root().join("tests/fixtures/movies/test-de-movie.mkv"),
        &second,
    )
    .unwrap();
    let added = library::lock(&library).add_pending(vec![second.clone()]);
    let tools = AnalysisTools {
        mkvmerge: Ok(mkvmerge_path()),
        ffprobe: None,
    };
    analysis::analyze(
        &library,
        &added.to_analyze,
        &tools,
        1,
        &AtomicBool::new(false),
        |_, _| {},
    );
    let second = second.to_string_lossy().into_owned();
    let both = vec![film.clone(), second.clone()];
    let jobs = JobManager::start(db, vec![Arc::new(Blocking)], |_| {}).unwrap();
    assert!(remux::ensure_none_remuxing(&jobs.active_jobs(), &both).is_ok());

    remux::enqueue_remux(
        &jobs,
        &library::lock(&library),
        &dir.0,
        std::slice::from_ref(&film),
    )
    .unwrap();
    // One of them: its own reason.
    let error = remux::ensure_none_remuxing(&jobs.active_jobs(), &both).unwrap_err();
    assert!(
        matches!(&error, AppError::InvalidState(m) if m.starts_with("Film.mkv is being remuxed")),
        "{error:?}"
    );
    assert!(
        remux::ensure_none_remuxing(&jobs.active_jobs(), std::slice::from_ref(&second)).is_ok()
    );

    // Both (the second waits behind the first): how many.
    remux::enqueue_remux(
        &jobs,
        &library::lock(&library),
        &dir.0,
        std::slice::from_ref(&second),
    )
    .unwrap();
    let error = remux::ensure_none_remuxing(&jobs.active_jobs(), &both).unwrap_err();
    assert!(
        matches!(&error, AppError::InvalidState(m) if m.starts_with("2 of these files wait for")),
        "{error:?}"
    );

    for job in jobs.snapshot().unwrap().jobs {
        jobs.cancel(job.id).unwrap();
    }
    wait_for(&jobs, all_ended);
    assert!(remux::ensure_none_remuxing(&jobs.active_jobs(), &both).is_ok());
    jobs.shutdown();
}

/// Every change by hand is refused by the library itself while its file waits for or is in a
/// remux (ta09 B2): no command has to remember the lock. Files left out of a change to several
/// are named with the reason; the file, its changes and the history stay as they were.
#[test]
fn every_change_by_hand_is_refused_while_the_file_is_remuxed() {
    let dir = TempDir::new("remux-lock-library");
    let (db, library, episode) = library_with(&dir.0, "Show - S01E01.mkv");
    let other = dir.0.join("media").join("Show - S01E02.mkv");
    fs::copy(
        repo_root().join("tests/fixtures/movies/test-de-movie.mkv"),
        &other,
    )
    .unwrap();
    let added = library::lock(&library).add_pending(vec![other.clone()]);
    analysis::analyze(
        &library,
        &added.to_analyze,
        &AnalysisTools {
            mkvmerge: Ok(mkvmerge_path()),
            ffprobe: None,
        },
        1,
        &AtomicBool::new(false),
        |_, _| {},
    );
    let other = other.to_string_lossy().into_owned();
    let series = {
        let lib = library::lock(&library);
        lib.file(&episode)
            .unwrap()
            .series
            .as_ref()
            .unwrap()
            .key
            .clone()
    };

    // Steps to take back and make again that change the episode, and changes on the other file
    // to apply to it.
    {
        let mut lib = library::lock(&library);
        let step = |lib: &mut Library, path: &str, id: u32, keep: bool| {
            let before = lib.history();
            lib.edit_track(path, id, TrackChange::Keep(Some(keep)))
                .unwrap();
            assert_ne!(
                lib.history(),
                before,
                "the change to track {id} made no step"
            );
        };
        step(&mut lib, &other, 6, false);
        step(&mut lib, &episode, 6, false);
        step(&mut lib, &episode, 2, false);
        lib.step_history(Direction::Undo).unwrap();
        assert!(lib.history().undo.is_some() && lib.history().redo.is_some());
    }

    let jobs = JobManager::start(db, vec![Arc::new(Blocking)], |_| {}).unwrap();
    remux::enqueue_remux(
        &jobs,
        &library::lock(&library),
        &dir.0,
        std::slice::from_ref(&episode),
    )
    .unwrap();
    // Without the job system's lock given, nothing is locked (no job system, no remux).
    assert!(library::lock(&library).ensure_free(&episode).is_ok());
    library::lock(&library).lock_during_jobs(jobs.active_jobs());

    let mut lib = library::lock(&library);
    let file_before = lib.file(&episode).cloned();
    let history_before = lib.history();
    let refused = |result: Result<(), AppError>, what: &str| match result {
        Err(AppError::InvalidState(m)) => assert!(
            m.starts_with("Show - S01E01.mkv is being remuxed"),
            "{what}: {m}"
        ),
        other => panic!("{what} was not refused: {other:?}"),
    };
    let left_out = |outcome: Result<EditsApplied, AppError>, what: &str| {
        let outcome = outcome.unwrap();
        assert_eq!(outcome.applied, 0, "{what}");
        assert_eq!(outcome.skipped.len(), 1, "{what}");
        assert_eq!(outcome.skipped[0].path, episode, "{what}");
        assert_eq!(
            outcome.skipped[0].reason, "Waits for or is in a remux, Quick-Edit or audio merge",
            "{what}"
        );
    };
    refused(
        lib.edit_track(&episode, 3, TrackChange::Keep(Some(false))),
        "edit_track",
    );
    refused(lib.move_track(&episode, 3, MoveDirection::Up), "move_track");
    refused(lib.revert_edits(&episode, None), "revert_edits");
    refused(
        lib.set_original_language(
            std::slice::from_ref(&episode),
            Some(LanguageTag::from_input("en").unwrap()),
        )
        .map(drop),
        "set_original_language",
    );
    refused(
        lib.set_series_language(&series, Some(LanguageTag::from_input("en").unwrap()))
            .map(drop),
        "set_series_language",
    );
    refused(lib.step_history(Direction::Undo).map(drop), "undo");
    refused(lib.step_history(Direction::Redo).map(drop), "redo");
    left_out(
        lib.edit_tracks(&[TrackEdit {
            path: episode.clone(),
            track_id: 3,
            change: TrackChange::Keep(Some(false)),
        }]),
        "edit_tracks",
    );
    left_out(
        lib.revert_all_edits(std::slice::from_ref(&episode)),
        "revert_all_edits",
    );
    left_out(
        lib.apply_edits(&other, std::slice::from_ref(&episode)),
        "apply_edits",
    );
    assert_eq!(lib.file(&episode).cloned(), file_before);
    assert_eq!(lib.history(), history_before);
    drop(lib);

    // Once the remux has ended, the same change goes through.
    let id = jobs.snapshot().unwrap().jobs[0].id;
    jobs.cancel(id).unwrap();
    wait_for(&jobs, all_ended);
    library::lock(&library)
        .edit_track(&episode, 3, TrackChange::Keep(Some(false)))
        .unwrap();
    jobs.shutdown();
}

#[test]
fn changes_are_locked_while_a_file_is_remuxed() {
    let dir = TempDir::new("remux-lock");
    let (db, library, film) = library_with_film(&dir.0);
    let jobs = JobManager::start(db, vec![Arc::new(Blocking)], |_| {}).unwrap();
    assert!(remux::ensure_not_remuxing(&jobs.active_jobs(), &film).is_ok());

    let started = remux::enqueue_remux(
        &jobs,
        &library::lock(&library),
        &dir.0,
        std::slice::from_ref(&film),
    )
    .unwrap();
    assert_eq!(started.queued, 1);
    let error = remux::ensure_not_remuxing(&jobs.active_jobs(), &film).unwrap_err();
    assert!(
        matches!(&error, AppError::InvalidState(m) if m.starts_with("Film.mkv is being remuxed")),
        "{error:?}"
    );
    // Queuing it again is skipped, not doubled.
    let again = remux::enqueue_remux(
        &jobs,
        &library::lock(&library),
        &dir.0,
        std::slice::from_ref(&film),
    )
    .unwrap();
    assert_eq!(again.queued, 0);
    assert_eq!(again.skipped[0].reason, "already being remuxed");
    // "Remux all ready" leaves it out quietly.
    assert!(
        remux::ready_to_remux(&jobs, &library::lock(&library))
            .unwrap()
            .is_empty()
    );
    assert_same_ready(&jobs, &library);

    let id = jobs.snapshot().unwrap().jobs[0].id;
    jobs.cancel(id).unwrap();
    wait_for(&jobs, all_ended);
    assert!(remux::ensure_not_remuxing(&jobs.active_jobs(), &film).is_ok());
    jobs.shutdown();
}

#[test]
fn an_interrupted_remux_leaves_no_partial_file() {
    let dir = TempDir::new("remux-recover");
    let params = RemuxParams {
        path: dir.0.join("Film.mkv").to_string_lossy().into_owned(),
        output_dir: dir.0.to_string_lossy().into_owned(),
        tag: "42".to_owned(),
    };
    let partial = remux::partial_path(&dir.0, Path::new(&params.path), "42");
    fs::write(&partial, b"half").unwrap();
    let kind = RemuxKind::new(
        Arc::new(Mutex::new(Library::in_memory())),
        Arc::default(),
        Arc::new(|| {}),
    );
    kind.recover(&serde_json::to_value(&params).unwrap())
        .unwrap();
    // Deleted on a thread of its own (D161).
    let start = Instant::now();
    while partial.exists() {
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "the partial file stayed"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A folder on a test address nobody answers (TEST-NET-1): Windows takes about 40 s to give up on
/// it (measured 42 s, D161). Only Windows reads the server from the path.
#[cfg(windows)]
const UNREACHABLE: &str = r"\\192.0.2.1\films";

/// Remuxes the film of `dir` into [`UNREACHABLE`]; returns the result and how long it took.
#[cfg(windows)]
fn remux_to_unreachable(
    dir: &Path,
    cancel: &AtomicBool,
) -> (Result<remux::RemuxOutcome, AppError>, Duration) {
    let (_db, library, film) = library_with_film(dir);
    let (_, tracks, proposal) = remux::remux_input(&library::lock(&library), &film).unwrap();
    let output_dir = Path::new(UNREACHABLE);
    let partial = remux::partial_path(output_dir, Path::new(&film), "1");
    let mkvmerge = mkvmerge_path();
    let started = Instant::now();
    let result = remux::remux_file(
        &remux::RemuxRequest {
            mkvmerge: &mkvmerge,
            source: Path::new(&film),
            tracks: &tracks,
            proposal: &proposal,
            output_dir,
            name: "Film",
            partial: &partial,
        },
        Some(cancel),
        |_| {},
    );
    (result, started.elapsed())
}

/// A remux into a folder on a server that is off fails within the time of the server check, not
/// after Windows gave up (D161).
#[cfg(windows)]
#[test]
fn a_remux_to_a_server_that_does_not_answer_fails_at_once() {
    let dir = TempDir::new("remux-unreachable");
    let (result, took) = remux_to_unreachable(&dir.0, &AtomicBool::new(false));
    assert!(took < Duration::from_secs(4), "it waited {took:?}");
    assert!(
        matches!(&result, Err(AppError::Io(m)) if m.contains("does not answer")),
        "{result:?}"
    );
}

/// Cancelling a remux that waits for a server that is off ends it at once (D161).
#[cfg(windows)]
#[test]
fn cancelling_a_remux_that_waits_for_a_server_ends_it_at_once() {
    let dir = TempDir::new("remux-unreachable-cancel");
    let cancel = AtomicBool::new(false);
    let (result, took) = std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(100));
            cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        });
        remux_to_unreachable(&dir.0, &cancel)
    });
    assert!(took < Duration::from_secs(1), "it waited {took:?}");
    assert!(matches!(result, Err(AppError::Cancelled(_))), "{result:?}");
}

/// Cleaning up after an interrupted remux into a folder on a server that is off does not hold up
/// Muxo's start (D161).
#[cfg(windows)]
#[test]
fn cleaning_up_on_a_server_that_is_off_does_not_wait() {
    let params = RemuxParams {
        path: r"C:\media\Film.mkv".to_owned(),
        output_dir: UNREACHABLE.to_owned(),
        tag: "42".to_owned(),
    };
    let kind = RemuxKind::new(
        Arc::new(Mutex::new(Library::in_memory())),
        Arc::default(),
        Arc::new(|| {}),
    );
    let started = Instant::now();
    kind.recover(&serde_json::to_value(&params).unwrap())
        .unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "it waited {:?}",
        started.elapsed()
    );
}

/// The dry run (D90): the command "Remux" would run, with the same checks as the job and the
/// free final name as its output; it runs nothing and writes nothing.
#[test]
fn the_dry_run_shows_the_command_the_remux_would_run() {
    let dir = TempDir::new("remux-dry-run");
    let (_db, library, film) = library_with_film(&dir.0);
    let out = dir.0.join("out");
    fs::create_dir_all(&out).unwrap();
    // "Film.mkv" is taken: the remux would write "Film (2).mkv".
    fs::write(out.join("Film.mkv"), b"taken").unwrap();

    let (name, tracks, proposal) = remux::remux_input(&library::lock(&library), &film).unwrap();
    assert_eq!(name, "Film.mkv");
    let mkvmerge = mkvmerge_path();
    let command = remux::command(
        &mkvmerge,
        Path::new(&film),
        &tracks,
        &proposal,
        &out,
        "Film",
    )
    .unwrap();
    let target = out.join("Film (2).mkv");
    assert_eq!(PathBuf::from(&command.output), target);
    let expected: Vec<String> = remux::arguments(&tracks, &proposal, Path::new(&film), &target)
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert_eq!(command.args, expected);
    assert_eq!(command.program, mkvmerge.to_string_lossy());
    assert_eq!(
        command.line,
        platform::command_line(&command.program, &command.args)
    );
    // Nothing was written.
    let names: Vec<_> = fs::read_dir(&out)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, ["Film.mkv"]);

    // The same refusals as the job.
    let missing_dir = remux::command(
        &mkvmerge,
        Path::new(&film),
        &tracks,
        &proposal,
        &dir.0.join("gone"),
        "Film",
    );
    assert!(matches!(missing_dir, Err(AppError::Io(m)) if m.contains("does not exist")));
    assert!(matches!(
        remux::remux_input(&library::lock(&library), "not/listed.mkv"),
        Err(AppError::InvalidState(m)) if m.contains("no longer in the file list")
    ));
    let pending = dir.0.join("media/Other.mkv");
    fs::copy(&film, &pending).unwrap();
    library::lock(&library).add_pending(vec![pending.clone()]);
    assert!(matches!(
        remux::remux_input(&library::lock(&library), &pending.to_string_lossy()),
        Err(AppError::InvalidState(m)) if m.contains("not analysed")
    ));
}

#[test]
fn a_remux_names_the_file_by_the_template_and_never_overwrites() {
    let dir = TempDir::new("remux-named");
    let (db, library, film) =
        library_with(&dir.0, "Das.Boot.1981.German.DL.1080p.BluRay.x264-GRP.mkv");
    let out = dir.0.join("out");
    fs::create_dir_all(&out).unwrap();

    // Without a TMDB match: title and year from the file name (the default).
    let planned = remux::planned_name(&library::lock(&library), &film).unwrap();
    assert_eq!(planned.stem, "Das Boot (1981)");
    assert!(planned.renamed);

    // With a match and its German title (D127).
    library::lock(&library).set_tmdb(
        &Target::File(film.clone()),
        TmdbFound {
            found: Some(TmdbMatch {
                id: 387,
                kind: TmdbType::Movie,
                title: "Das Boot".to_owned(),
                year: Some(1981),
                original_language: None,
                uncertain: false,
                original_title: Some("Das Boot".to_owned()),
                local_title: Some(LocalTitle {
                    language: "de-DE".to_owned(),
                    title: "Das Boot".to_owned(),
                }),
            }),
            at_ms: 0,
            by_hand: true,
        },
    );
    let planned = remux::planned_name(&library::lock(&library), &film).unwrap();
    assert_eq!(planned.stem, "Das Boot (1981)");
    assert!(
        planned
            .reasons
            .iter()
            .any(|r| r.contains("German title from TMDB")),
        "{:?}",
        planned.reasons
    );

    // The name is taken: the remux writes "(2)" and leaves the other file alone.
    fs::write(out.join("Das Boot (1981).mkv"), b"taken").unwrap();
    let free = remux::target_path(&out, &planned.stem);
    let saved = remux::saved_as(planned.clone(), Some(free));
    assert_eq!(saved.file_name, "Das Boot (1981) (2).mkv");
    assert!(saved.reasons.last().unwrap().contains("is taken"));
    let without_folder = remux::saved_as(planned, None);
    assert_eq!(without_folder.file_name, "Das Boot (1981).mkv");

    let kind = RemuxKind::new(
        Arc::clone(&library),
        Arc::new(muxo_core::tools::ToolLocator::new(vec![repo_root()])),
        Arc::new(|| {}),
    );
    let jobs = JobManager::start(db, vec![Arc::new(kind)], |_| {}).unwrap();
    remux::enqueue_remux(
        &jobs,
        &library::lock(&library),
        &out,
        std::slice::from_ref(&film),
    )
    .unwrap();
    let snapshot = wait_for(&jobs, all_ended);
    assert_eq!(
        snapshot.jobs[0].state,
        JobState::Succeeded,
        "{:?}",
        snapshot.jobs[0]
    );
    let written = out.join("Das Boot (1981) (2).mkv");
    assert!(written.is_file());
    assert_eq!(fs::read(out.join("Das Boot (1981).mkv")).unwrap(), b"taken");
    let mut names: Vec<String> = fs::read_dir(&out)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["Das Boot (1981) (2).mkv", "Das Boot (1981).mkv"],
        "no partial file is left"
    );
    let remuxed = library::lock(&library)
        .file(&film)
        .and_then(|f| f.remuxed.clone())
        .expect("marked as remuxed");
    assert_eq!(PathBuf::from(&remuxed.output), written);
    // The source is untouched.
    assert!(Path::new(&film).is_file());

    // Renaming off: the source name, as before D127.
    library::lock(&library).set_file_naming(FileNaming {
        rename: false,
        ..FileNaming::default()
    });
    let kept = remux::planned_name(&library::lock(&library), &film).unwrap();
    assert_eq!(kept.stem, "Das.Boot.1981.German.DL.1080p.BluRay.x264-GRP");
    assert!(!kept.renamed);
    jobs.shutdown();
}
