//! Quick-Edit with mkvpropedit (MVP 5, D28) on copies of the real fixtures: what it writes is
//! read back with `mkvmerge -J`; a changed or blocked file stays untouched; the job analyses the
//! file again and marks it "edited in place".

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::db::Db;
use muxo_core::edits::{FileEdits, TrackChange};
use muxo_core::jobs::{JobContext, JobKind, JobManager, JobState, JobsSnapshot};
use muxo_core::language::{self, LanguageTag};
use muxo_core::library::{self, FileStatus, Library};
use muxo_core::mkvmerge::{self, Track, TrackKind};
use muxo_core::proposal::{self, Proposal, QuickEditBlocker, TrackFlag};
use muxo_core::quick_edit::{self, QuickEditKind};
use muxo_core::remux;
use muxo_core::rules::RuleSet;
use muxo_core::{AppError, platform, tools};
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

fn fixture(relative: &str) -> PathBuf {
    repo_root().join("tests").join("fixtures").join(relative)
}

fn mkvmerge_path() -> PathBuf {
    platform::find_tool(&mkvmerge::TOOL, &[repo_root()]).unwrap_or_else(|e| {
        panic!("{e} These tests need MKVToolNix, see tests/fixtures/README.md.")
    })
}

fn mkvpropedit_path() -> PathBuf {
    platform::find_tool(&tools::MKVPROPEDIT, &[repo_root()]).unwrap_or_else(|e| {
        panic!("{e} These tests need MKVToolNix, see tests/fixtures/README.md.")
    })
}

/// Rules that keep every track in its place, so only names, languages and flags change.
fn keep_all() -> RuleSet {
    RuleSet {
        profiles: Vec::new(),
        ..RuleSet::default()
    }
}

fn copy_of(dir: &Path, relative: &str) -> PathBuf {
    let file = dir.join("Film.mkv");
    fs::copy(fixture(relative), &file).unwrap();
    file
}

/// Changes by hand that Quick-Edit can write: a name, a language, flags, a removed name. (A
/// commentary flag on audio would sort the track last: a move, which needs a remux.)
fn some_changes(tracks: &[Track]) -> FileEdits {
    let mut edits = FileEdits::default();
    edits.change(tracks, 1, TrackChange::Name(Some("Neu".to_owned())));
    edits.change(tracks, 1, TrackChange::Original(Some(true)));
    edits.change(
        tracks,
        2,
        TrackChange::Language(Some(LanguageTag::parse("en-GB").unwrap())),
    );
    edits.change(tracks, 3, TrackChange::Name(Some(String::new())));
    edits.change(tracks, 4, TrackChange::Forced(Some(true)));
    edits
}

fn propose(tracks: &[Track], edits: &FileEdits) -> Proposal {
    proposal::propose_with(tracks, &keep_all(), None, edits, "Film")
}

/// A file that is not all there (D226) is left alone: it may still be being copied.
#[test]
fn an_incomplete_file_is_not_edited() {
    let dir = TempDir::new("quick-edit-incomplete");
    let file = copy_of(&dir.0, "movies/test-de-movie.mkv");
    let whole = fs::read(&file).unwrap();
    fs::write(&file, &whole[..whole.len() / 2]).unwrap();
    let mkvmerge = mkvmerge_path();
    let tracks = mkvmerge::identify(&mkvmerge, &file).unwrap();
    let proposal = propose(&tracks, &some_changes(&tracks));
    let error =
        quick_edit::edit_in_place(&mkvpropedit_path(), &mkvmerge, &file, &tracks, &proposal)
            .unwrap_err();
    assert!(error.to_string().contains("is incomplete"), "{error:?}");
    assert_eq!(fs::read(&file).unwrap(), whole[..whole.len() / 2]);
}

#[test]
fn quick_edit_writes_the_proposal_into_the_file() {
    let dir = TempDir::new("quick-edit");
    let file = copy_of(&dir.0, "movies/test-de-movie.mkv");
    let mkvmerge = mkvmerge_path();
    let tracks = mkvmerge::identify(&mkvmerge, &file).unwrap();
    let proposal = propose(&tracks, &some_changes(&tracks));
    assert_eq!(proposal.quick_edit.blocker, None);

    let warnings =
        quick_edit::edit_in_place(&mkvpropedit_path(), &mkvmerge, &file, &tracks, &proposal)
            .unwrap();
    assert_eq!(warnings, None);

    let after = mkvmerge::identify(&mkvmerge, &file).unwrap();
    assert_eq!(after.len(), tracks.len(), "no track is added or removed");
    for p in &proposal.tracks {
        let out = after.iter().find(|t| t.id == p.id).unwrap();
        let at = format!("track {}", p.id);
        assert_eq!(
            language::of_track(out).map(|l| l.to_string()),
            p.language.value,
            "{at}: language"
        );
        assert_eq!(out.name, p.name.value, "{at}: name");
        assert_eq!(out.flags.default, p.default.value, "{at}: default");
        assert_eq!(out.flags.original, p.original.value, "{at}: original");
        if out.kind == TrackKind::Subtitles {
            assert_eq!(out.flags.forced, p.forced.value, "{at}: forced");
        }
        if matches!(out.kind, TrackKind::Audio | TrackKind::Subtitles) {
            assert_eq!(out.flags.commentary, p.commentary.value, "{at}: commentary");
        }
    }
    let one = after.iter().find(|t| t.id == 1).unwrap();
    assert_eq!(one.name.as_deref(), Some("Neu"));
    assert!(one.flags.original);
    assert_eq!(
        after
            .iter()
            .find(|t| t.id == 2)
            .unwrap()
            .language_ietf
            .as_deref(),
        Some("en-GB")
    );
    assert_eq!(after.iter().find(|t| t.id == 3).unwrap().name, None);

    // Read again, the file has what the proposal said: nothing left to write.
    let again = propose(&after, &some_changes(&after));
    assert_eq!(again.quick_edit.blocker, Some(QuickEditBlocker::Nothing));
}

#[test]
fn quick_edit_switches_off_forced_on_video_and_audio() {
    // Blu-ray remuxes carry forced on the video and the main audio (D182). mkvpropedit sets it
    // on a copy; the proposal switches it off and Quick-Edit must write that.
    let dir = TempDir::new("quick-edit-forced");
    let file = copy_of(&dir.0, "movies/test-de-movie.mkv");
    let mkvmerge = mkvmerge_path();
    let mkvpropedit = mkvpropedit_path();
    let status = std::process::Command::new(&mkvpropedit)
        .arg(&file)
        .args(["--edit", "track:v1", "--set", "flag-forced=1"])
        .args(["--edit", "track:a1", "--set", "flag-forced=1"])
        .status()
        .unwrap();
    assert!(status.success(), "mkvpropedit sets forced");
    let tracks = mkvmerge::identify(&mkvmerge, &file).unwrap();
    let forced: Vec<u32> = tracks
        .iter()
        .filter(|t| t.flags.forced && t.kind != TrackKind::Subtitles)
        .map(|t| t.id)
        .collect();
    assert_eq!(forced.len(), 2, "video and audio carry forced: {tracks:?}");
    let mut edits = FileEdits::default();
    for id in &forced {
        edits.change(&tracks, *id, TrackChange::Forced(Some(false)));
    }
    let proposal = propose(&tracks, &edits);
    assert_eq!(proposal.quick_edit.blocker, None);
    for id in &forced {
        let p = proposal.tracks.iter().find(|p| p.id == *id).unwrap();
        assert!(
            p.changes.flags.contains(&TrackFlag::Forced),
            "track {id}: {:?}",
            p.changes
        );
    }

    let warnings =
        quick_edit::edit_in_place(&mkvpropedit, &mkvmerge, &file, &tracks, &proposal).unwrap();
    assert_eq!(warnings, None);
    let after = mkvmerge::identify(&mkvmerge, &file).unwrap();
    for id in &forced {
        let out = after.iter().find(|t| t.id == *id).unwrap();
        assert!(!out.flags.forced, "track {id} is still forced");
    }
    // Read again, nothing is left to write.
    let again = propose(&after, &FileEdits::default());
    assert_eq!(again.quick_edit.blocker, Some(QuickEditBlocker::Nothing));
}

#[test]
fn a_changed_or_blocked_file_is_left_untouched() {
    let dir = TempDir::new("quick-edit-refused");
    let file = copy_of(&dir.0, "movies/test-de-movie.mkv");
    let before = fs::read(&file).unwrap();
    let mkvmerge = mkvmerge_path();
    let mkvpropedit = mkvpropedit_path();

    // The analysis is of another file: the tracks no longer match.
    let other = mkvmerge::identify(&mkvmerge, &fixture("movies/test-subtitle-types.mkv")).unwrap();
    let proposal = propose(&other, &FileEdits::default());
    assert_eq!(proposal.quick_edit.blocker, None);
    let error =
        quick_edit::edit_in_place(&mkvpropedit, &mkvmerge, &file, &other, &proposal).unwrap_err();
    assert!(
        matches!(&error, AppError::InvalidState(m) if m.contains("changed since it was analysed")),
        "{error:?}"
    );

    // The default rules remove tracks: that needs a remux.
    let tracks = mkvmerge::identify(&mkvmerge, &file).unwrap();
    let removing = proposal::propose(&tracks, &RuleSet::default());
    assert_eq!(removing.quick_edit.blocker, Some(QuickEditBlocker::Removed));
    let error =
        quick_edit::edit_in_place(&mkvpropedit, &mkvmerge, &file, &tracks, &removing).unwrap_err();
    assert!(
        matches!(&error, AppError::InvalidState(m) if m.contains("needs a remux")),
        "{error:?}"
    );
    assert_eq!(fs::read(&file).unwrap(), before, "nothing was written");
}

#[test]
fn an_error_of_mkvpropedit_is_reported() {
    let dir = TempDir::new("quick-edit-error");
    let file = copy_of(&dir.0, "movies/test-de-movie.mkv");
    let mkvmerge = mkvmerge_path();
    let tracks = mkvmerge::identify(&mkvmerge, &file).unwrap();
    let proposal = propose(&tracks, &some_changes(&tracks));
    let mut permissions = fs::metadata(&file).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&file, permissions.clone()).unwrap();

    let result =
        quick_edit::edit_in_place(&mkvpropedit_path(), &mkvmerge, &file, &tracks, &proposal);
    #[expect(
        clippy::permissions_set_readonly_false,
        reason = "the test file is deleted again"
    )]
    permissions.set_readonly(false);
    fs::set_permissions(&file, permissions).unwrap();
    let error = result.unwrap_err();
    assert!(
        matches!(&error, AppError::ToolFailed(m) if m.starts_with("mkvpropedit could not edit Film.mkv")),
        "{error:?}"
    );
}

/// A library in `dir` with `Film.mkv` analysed, rules that keep every track, and a name changed
/// by hand, so Quick-Edit can write it.
fn library_ready_for_quick_edit(dir: &Path) -> (Arc<Db>, Arc<Mutex<Library>>, String) {
    let film = copy_of(dir, "movies/test-de-movie.mkv");
    let db = Arc::new(Db::open_in(&dir.join("data")).unwrap());
    let (mut library, _) = Library::load(Arc::clone(&db)).unwrap();
    library.set_rules(keep_all()).unwrap();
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
    let path = film.to_string_lossy().into_owned();
    library::lock(&library)
        .edit_track(&path, 1, TrackChange::Name(Some("Neu".to_owned())))
        .unwrap();
    (db, library, path)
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

fn all_ended(snapshot: &JobsSnapshot) -> bool {
    snapshot
        .jobs
        .iter()
        .all(|j| !matches!(j.state, JobState::Queued | JobState::Running))
}

#[test]
fn the_job_edits_analyses_again_and_marks_the_file() {
    let dir = TempDir::new("quick-edit-job");
    let (db, library, path) = library_ready_for_quick_edit(&dir.0);
    let audio = dir.0.join("audio");
    let (ours, other) = audio_of(&audio, Path::new(&path));
    let kind = QuickEditKind::new(
        Arc::clone(&library),
        Arc::new(muxo_core::tools::ToolLocator::new(vec![repo_root()])),
        Arc::new(|| {}),
    )
    .with_audio_cache(audio);
    let jobs = JobManager::start(db, vec![Arc::new(kind)], |_| {}).unwrap();

    let started = quick_edit::enqueue_quick_edit(
        &jobs,
        &library::lock(&library),
        &[path.clone(), "not/listed.mkv".to_owned()],
    )
    .unwrap();
    assert_eq!(started.queued, 1);
    assert_eq!(started.skipped[0].reason, "not in the file list");
    let snapshot = wait_for(&jobs, all_ended);
    assert_eq!(
        snapshot.jobs[0].state,
        JobState::Succeeded,
        "{:?}",
        snapshot.jobs[0]
    );

    let file = library::lock(&library)
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == path)
        .unwrap();
    let done = file.remuxed.expect("marked as done");
    assert!(done.in_place);
    // Done: the audio a sync cut out of it goes, that of another file stays (D122).
    assert!(!ours.exists() && other.exists());
    assert_eq!(done.output, path);
    let FileStatus::Ready { tracks, proposal } = file.status else {
        panic!("analysed again: {:?}", file.status);
    };
    assert_eq!(
        tracks.iter().find(|t| t.id == 1).unwrap().name.as_deref(),
        Some("Neu")
    );
    assert_eq!(proposal.quick_edit.blocker, Some(QuickEditBlocker::Nothing));
    jobs.shutdown();
}

/// The film replaced by one with the same tracks in another language (D219): numbers, kinds and
/// codecs still fit, so only the stamp tells. Nothing is written.
#[test]
fn a_file_changed_since_its_analysis_is_not_edited() {
    let dir = TempDir::new("quick-edit-changed");
    let (db, library, path) = library_ready_for_quick_edit(&dir.0);
    let kind = QuickEditKind::new(
        Arc::clone(&library),
        Arc::new(muxo_core::tools::ToolLocator::new(vec![repo_root()])),
        Arc::new(|| {}),
    );
    let jobs = JobManager::start(db, vec![Arc::new(kind)], |_| {}).unwrap();
    let edited = std::process::Command::new(mkvpropedit_path())
        .args([&path, "--edit", "track:2", "--set", "language=fre"])
        .status()
        .unwrap();
    assert!(edited.success());
    let before = fs::read(&path).unwrap();

    quick_edit::enqueue_quick_edit(&jobs, &library::lock(&library), std::slice::from_ref(&path))
        .unwrap();
    let snapshot = wait_for(&jobs, all_ended);
    let job = &snapshot.jobs[0];
    assert_eq!(job.state, JobState::Failed, "{job:?}");
    assert!(
        format!("{:?}", job.error).contains("changed since it was analysed"),
        "{job:?}"
    );
    assert_eq!(fs::read(&path).unwrap(), before, "nothing was written");
    jobs.shutdown();
}

/// Stands in for a Quick-Edit that runs until it is cancelled.
struct Blocking;

impl JobKind for Blocking {
    fn kind(&self) -> &'static str {
        quick_edit::JOB_KIND
    }
    fn run(&self, _: &Value, context: &JobContext<'_>) -> Result<(), AppError> {
        while !context.is_cancelled() {
            std::thread::sleep(Duration::from_millis(10));
        }
        Err(AppError::Cancelled("Cancelled.".to_owned()))
    }
}

#[test]
fn quick_edit_and_remux_exclude_each_other() {
    let dir = TempDir::new("quick-edit-lock");
    let (db, library, path) = library_ready_for_quick_edit(&dir.0);
    let jobs = JobManager::start(db, vec![Arc::new(Blocking)], |_| {}).unwrap();
    let started = quick_edit::enqueue_quick_edit(
        &jobs,
        &library::lock(&library),
        std::slice::from_ref(&path),
    )
    .unwrap();
    assert_eq!(started.queued, 1);

    let error = remux::ensure_not_remuxing(&jobs.active_jobs(), &path).unwrap_err();
    assert!(
        matches!(&error, AppError::InvalidState(m) if m.starts_with("Film.mkv is being edited in place")),
        "{error:?}"
    );
    let remuxed = remux::enqueue_remux(
        &jobs,
        &library::lock(&library),
        &dir.0,
        std::slice::from_ref(&path),
    )
    .unwrap();
    assert_eq!(remuxed.queued, 0);
    assert_eq!(remuxed.skipped[0].reason, "already being edited in place");
    assert!(
        remux::ready_to_remux(&jobs, &library::lock(&library))
            .unwrap()
            .is_empty()
    );

    let id = jobs.snapshot().unwrap().jobs[0].id;
    jobs.cancel(id).unwrap();
    wait_for(&jobs, all_ended);
    assert!(remux::ensure_not_remuxing(&jobs.active_jobs(), &path).is_ok());
    jobs.shutdown();
}
