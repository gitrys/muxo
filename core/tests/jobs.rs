//! Database and job system against a real SQLite file in a temporary folder. The job kinds here
//! exist only for the tests; the app registers its real kinds (tool installation, later remux).

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use muxo_core::AppError;
use muxo_core::db::{self, Db};
use muxo_core::jobs::{JobContext, JobKind, JobManager, JobOutcome, JobState, JobsSnapshot, Lane};
use muxo_core::platform;
use muxo_core::{extract, quick_edit, remux, retry, subtitle_process, sync, tool_install};
use rusqlite::params;
use serde_json::{Value, json};

const WAIT: Duration = Duration::from_secs(10);

/// A fresh folder per test; removed when dropped (best effort: Windows keeps open files).
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("muxo-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Succeed;
impl JobKind for Succeed {
    fn kind(&self) -> &'static str {
        "succeed"
    }
    fn run(&self, _: &Value, context: &JobContext<'_>) -> Result<(), AppError> {
        context.progress(Some(0.5), "Half")
    }
}

/// Reports its result like the subtitle jobs do (the saved file, the sync's shift).
struct Finish;
impl JobKind for Finish {
    fn kind(&self) -> &'static str {
        "finish"
    }
    fn run(&self, _: &Value, context: &JobContext<'_>) -> Result<(), AppError> {
        context.progress(Some(0.5), "Saving…")?;
        context.finish(
            "Saved a.srt",
            Some(JobOutcome::SubtitleSaved {
                path: "a.srt".to_owned(),
                added: false,
            }),
        )
    }
}

struct Fail;
impl JobKind for Fail {
    fn kind(&self) -> &'static str {
        "fail"
    }
    fn run(&self, _: &Value, _: &JobContext<'_>) -> Result<(), AppError> {
        Err(AppError::ToolFailed("boom".to_owned()))
    }
}

/// Runs until cancelled (at most WAIT, so a broken cancel fails the test instead of hanging).
struct WaitForCancel;
impl JobKind for WaitForCancel {
    fn kind(&self) -> &'static str {
        "wait"
    }
    fn run(&self, _: &Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let start = Instant::now();
        while start.elapsed() < WAIT {
            context.check_cancelled()?;
            std::thread::sleep(Duration::from_millis(10));
        }
        Err(AppError::Internal("never cancelled".to_owned()))
    }
}

struct Panics;
impl JobKind for Panics {
    fn kind(&self) -> &'static str {
        "panic"
    }
    fn run(&self, _: &Value, _: &JobContext<'_>) -> Result<(), AppError> {
        panic!("job panicked on purpose");
    }
}

/// Remembers the parameters `recover` was called with.
struct Recoverable(Arc<Mutex<Vec<Value>>>);
impl JobKind for Recoverable {
    fn kind(&self) -> &'static str {
        "recoverable"
    }
    fn run(&self, _: &Value, _: &JobContext<'_>) -> Result<(), AppError> {
        Ok(())
    }
    fn recover(&self, params: &Value) -> Result<(), AppError> {
        self.0.lock().unwrap().push(params.clone());
        Ok(())
    }
}

/// A job of `lane` that runs until its gate opens (at most WAIT) or it is cancelled, and notes
/// its kind in `log` when it starts: the two lanes (D132) are tested with it.
struct Gate {
    kind: &'static str,
    lane: Lane,
    open: Arc<AtomicBool>,
    log: Arc<Mutex<Vec<&'static str>>>,
}
impl JobKind for Gate {
    fn kind(&self) -> &'static str {
        self.kind
    }
    fn lane(&self) -> Lane {
        self.lane
    }
    fn run(&self, _: &Value, context: &JobContext<'_>) -> Result<(), AppError> {
        self.log.lock().unwrap().push(self.kind);
        let start = Instant::now();
        while !self.open.load(Ordering::Relaxed) {
            context.check_cancelled()?;
            if start.elapsed() > WAIT {
                return Err(AppError::Internal("the gate never opened".to_owned()));
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Ok(())
    }
}

/// The gates of the lane tests: "write-held" and "other-held" wait for their gate; "write",
/// "other" and "install" (exclusive) pass at once.
struct Lanes {
    jobs: Started,
    write_open: Arc<AtomicBool>,
    other_open: Arc<AtomicBool>,
    log: Arc<Mutex<Vec<&'static str>>>,
}

fn start_lanes(name: &str, dir: &mut Option<TempDir>) -> Lanes {
    let folder = TempDir::new(name);
    let db = Arc::new(Db::open_in(&folder.0).unwrap());
    *dir = Some(folder);
    let write_open = Arc::new(AtomicBool::new(false));
    let other_open = Arc::new(AtomicBool::new(false));
    let always = Arc::new(AtomicBool::new(true));
    let log = Arc::new(Mutex::new(Vec::new()));
    let gate = |kind, lane, open: &Arc<AtomicBool>| -> Arc<dyn JobKind> {
        Arc::new(Gate {
            kind,
            lane,
            open: Arc::clone(open),
            log: Arc::clone(&log),
        })
    };
    let kinds = vec![
        gate("write-held", Lane::Write, &write_open),
        gate("other-held", Lane::Other, &other_open),
        gate("write", Lane::Write, &always),
        gate("other", Lane::Other, &always),
        gate("install", Lane::Exclusive, &always),
    ];
    Lanes {
        jobs: start_with(db, kinds),
        write_open,
        other_open,
        log,
    }
}

impl Lanes {
    fn add(&self, kind: &str, subject: Option<&str>) -> u32 {
        self.jobs
            .manager
            .enqueue(kind, kind, subject, &json!({}))
            .unwrap()
    }

    fn wait_until(&self, id: u32, state: JobState) {
        wait_for(&self.jobs.snapshots, |s| state_of(s, id) == Some(state));
    }

    fn state(&self, id: u32) -> JobState {
        state_of(&self.jobs.manager.snapshot().unwrap(), id).unwrap()
    }
}

/// Time for a worker to start a job it may start; used only to check that one did not.
const SETTLE: Duration = Duration::from_millis(300);

struct Started {
    manager: JobManager,
    snapshots: Receiver<JobsSnapshot>,
    recovered: Arc<Mutex<Vec<Value>>>,
}

fn start(db: Arc<Db>) -> Started {
    start_with(db, Vec::new())
}

/// The test kinds and `extra`.
fn start_with(db: Arc<Db>, extra: Vec<Arc<dyn JobKind>>) -> Started {
    let recovered = Arc::new(Mutex::new(Vec::new()));
    let mut kinds: Vec<Arc<dyn JobKind>> = vec![
        Arc::new(Succeed),
        Arc::new(Finish),
        Arc::new(Fail),
        Arc::new(WaitForCancel),
        Arc::new(Panics),
        Arc::new(Recoverable(Arc::clone(&recovered))),
    ];
    kinds.extend(extra);
    let (sender, snapshots) = mpsc::channel();
    let manager = JobManager::start(db, kinds, move |snapshot| {
        let _ = sender.send(snapshot);
    })
    .unwrap();
    Started {
        manager,
        snapshots,
        recovered,
    }
}

/// Waits for a snapshot that matches; returns it and every snapshot seen on the way.
fn wait_for(
    snapshots: &Receiver<JobsSnapshot>,
    matches: impl Fn(&JobsSnapshot) -> bool,
) -> (JobsSnapshot, Vec<JobsSnapshot>) {
    let deadline = Instant::now() + WAIT;
    let mut seen = Vec::new();
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let snapshot = snapshots
            .recv_timeout(left)
            .unwrap_or_else(|_| panic!("no matching snapshot; last: {:?}", seen.last()));
        if matches(&snapshot) {
            return (snapshot, seen);
        }
        seen.push(snapshot);
    }
}

fn state_of(snapshot: &JobsSnapshot, id: u32) -> Option<JobState> {
    snapshot.jobs.iter().find(|j| j.id == id).map(|j| j.state)
}

#[test]
fn database_is_created_migrated_and_reopened() {
    let dir = TempDir::new("db-open");
    let db = Db::open_in(&dir.0).unwrap();
    assert!(dir.0.join(db::FILE_NAME).is_file());
    assert_eq!(db::schema_version(&db, "jobs").unwrap(), 4);
    drop(db);

    let db = Db::open_in(&dir.0).unwrap();
    assert_eq!(db::schema_version(&db, "jobs").unwrap(), 4);
}

#[test]
fn database_from_stage_2a_is_migrated_and_keeps_its_jobs() {
    let dir = TempDir::new("db-migrate");
    // Exactly what stage 2a created: jobs at version 1, with one finished job.
    {
        let c = rusqlite::Connection::open(dir.0.join(db::FILE_NAME)).unwrap();
        c.execute_batch(
            "CREATE TABLE schema_versions (table_name TEXT PRIMARY KEY NOT NULL, version INTEGER NOT NULL);
             INSERT INTO schema_versions VALUES ('jobs', 1);",
        )
        .unwrap();
        c.execute_batch(muxo_core::jobs::MIGRATIONS.steps[0])
            .unwrap();
        c.execute(
            "INSERT INTO jobs (kind, title, params, state, attempts, created_at, updated_at)
             VALUES ('succeed', 'Old job', '{}', 'succeeded', 1, 5, 6)",
            [],
        )
        .unwrap();
    }

    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    assert_eq!(db::schema_version(&db, "jobs").unwrap(), 4);
    let jobs = start(Arc::clone(&db));
    let snapshot = jobs.manager.snapshot().unwrap();
    assert_eq!(snapshot.jobs.len(), 1);
    assert_eq!(snapshot.jobs[0].title, "Old job");
    assert_eq!(snapshot.jobs[0].subject, None);
    assert_eq!(snapshot.jobs[0].track, None);
    jobs.manager.shutdown();
}

/// D82: jobs that ended before the `outcome` column get it once from their texts, as the window
/// read them until then; nothing else is touched.
#[test]
fn database_from_before_outcomes_gets_them_from_the_texts() {
    let dir = TempDir::new("db-migrate-outcome");
    {
        let c = rusqlite::Connection::open(dir.0.join(db::FILE_NAME)).unwrap();
        c.execute_batch(
            "CREATE TABLE schema_versions (table_name TEXT PRIMARY KEY NOT NULL, version INTEGER NOT NULL);
             INSERT INTO schema_versions VALUES ('jobs', 3);",
        )
        .unwrap();
        for step in &muxo_core::jobs::MIGRATIONS.steps[..3] {
            c.execute_batch(step).unwrap();
        }
        let rows: [(&str, &str, &str, &str, &str); 8] = [
            (
                "subtitle-sync",
                "Sync",
                "{}",
                "succeeded",
                "Synced a.srt with alass: shifted by +2.0 s.",
            ),
            (
                "subtitle-sync",
                "Sync",
                "{}",
                "succeeded",
                "Not applied: alass moved the cues unevenly.",
            ),
            (
                "subtitle-process",
                "Process",
                r#"{"sync":{"engine":"alass"}}"#,
                "succeeded",
                "Removed HI from a.srt: 3 of 30 cues changed. Not applied: alass found no good fit.",
            ),
            (
                "subtitle-process",
                "Process",
                r#"{"sync":null}"#,
                "succeeded",
                "Removed HI from a.srt.",
            ),
            (
                "subtitle-extract",
                "Save subtitle track 3 of Film.mkv",
                "{}",
                "succeeded",
                "D:\\Film.de.srt",
            ),
            (
                "subtitle-extract",
                "Add subtitle track 3 of Film.mkv without HI",
                "{}",
                "succeeded",
                "D:\\Film.en.no-hi.srt",
            ),
            (
                "subtitle-sync",
                "Sync",
                "{}",
                "failed",
                "Not applied: never mind",
            ),
            ("remux-file", "Remux", "{}", "succeeded", "Done."),
        ];
        for (kind, title, params, state, message) in rows {
            c.execute(
                "INSERT INTO jobs (kind, title, params, state, message, attempts, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1, 5, 6)",
                params![kind, title, params, state, message],
            )
            .unwrap();
        }
    }

    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    assert_eq!(db::schema_version(&db, "jobs").unwrap(), 4);
    let jobs = start(Arc::clone(&db));
    let snapshot = jobs.manager.snapshot().unwrap();
    // Newest first: the rows above in reverse.
    let outcomes: Vec<Option<JobOutcome>> = snapshot
        .jobs
        .iter()
        .rev()
        .map(|j| j.outcome.clone())
        .collect();
    let synced = |applied| Some(JobOutcome::SyncEnded { applied });
    let saved = |path: &str, added| {
        Some(JobOutcome::SubtitleSaved {
            path: path.to_owned(),
            added,
        })
    };
    assert_eq!(
        outcomes,
        vec![
            synced(true),
            synced(false),
            synced(false),
            None,
            saved("D:\\Film.de.srt", false),
            saved("D:\\Film.en.no-hi.srt", true),
            None,
            None,
        ]
    );
    // The texts stay what they were.
    assert_eq!(
        snapshot.jobs.last().unwrap().message.as_deref(),
        Some("Synced a.srt with alass: shifted by +2.0 s.")
    );
    jobs.manager.shutdown();
}

/// A job that runs again starts without the outcome of before; a failed run stores none.
#[test]
fn a_retried_job_loses_its_old_outcome() {
    let dir = TempDir::new("job-outcome-retry");
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    // A failed job that carries an outcome, which the app never writes itself.
    db.write(|t| {
        t.execute(
            "INSERT INTO jobs (kind, title, params, state, outcome, attempts, created_at, updated_at)
             VALUES ('fail', 'Old', '{}', 'failed', '{\"kind\":\"syncEnded\",\"applied\":true}', 1, 5, 6)",
            [],
        )
    })
    .unwrap();
    let jobs = start(Arc::clone(&db));
    let id = jobs.manager.snapshot().unwrap().jobs[0].id;
    assert!(jobs.manager.snapshot().unwrap().jobs[0].outcome.is_some());

    jobs.manager.retry(id).unwrap();
    let (failed, seen) = wait_for(&jobs.snapshots, |s| {
        s.jobs
            .iter()
            .any(|j| j.id == id && j.state == JobState::Failed && j.attempts == 2)
    });
    // Every snapshot from the retry on: queued, running, then failed in the second attempt.
    let after_retry: Vec<&JobsSnapshot> = seen
        .iter()
        .chain([&failed])
        .filter(|s| s.jobs[0].state != JobState::Failed || s.jobs[0].attempts == 2)
        .collect();
    assert!(after_retry.len() >= 2, "{after_retry:?}");
    assert!(after_retry.iter().all(|s| s.jobs[0].outcome.is_none()));
    jobs.manager.shutdown();
}

/// An outcome this app cannot read (e.g. from a newer Muxo) is left out; the jobs still load.
#[test]
fn an_unreadable_outcome_does_not_stop_the_job_list() {
    let dir = TempDir::new("job-outcome-unknown");
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    db.write(|t| {
        t.execute(
            "INSERT INTO jobs (kind, title, params, state, outcome, attempts, created_at, updated_at)
             VALUES ('succeed', 'New', '{}', 'succeeded', '{\"kind\":\"somethingNew\"}', 1, 5, 6)",
            [],
        )
    })
    .unwrap();
    let jobs = start(db);
    let snapshot = jobs.manager.snapshot().unwrap();
    assert_eq!(snapshot.jobs.len(), 1);
    assert_eq!(snapshot.jobs[0].outcome, None);
    jobs.manager.shutdown();
}

#[test]
fn find_active_finds_queued_and_running_jobs_by_subject() {
    let dir = TempDir::new("job-find-active");
    let jobs = start(Arc::new(Db::open_in(&dir.0).unwrap()));
    let running = jobs
        .manager
        .enqueue("wait", "Long job", Some("a"), &json!({}))
        .unwrap();
    let queued = jobs
        .manager
        .enqueue("succeed", "Next job", Some("b"), &json!({}))
        .unwrap();
    wait_for(&jobs.snapshots, |s| {
        state_of(s, running) == Some(JobState::Running)
    });

    assert_eq!(
        jobs.manager.find_active("wait", "a").unwrap(),
        Some(running)
    );
    assert_eq!(
        jobs.manager.find_active("succeed", "b").unwrap(),
        Some(queued)
    );
    assert_eq!(jobs.manager.find_active("wait", "b").unwrap(), None);

    jobs.manager.cancel(running).unwrap();
    wait_for(&jobs.snapshots, |s| {
        state_of(s, running) == Some(JobState::Cancelled)
    });
    assert_eq!(jobs.manager.find_active("wait", "a").unwrap(), None);
    jobs.manager.shutdown();
}

#[test]
fn a_job_on_a_track_keeps_its_track() {
    let dir = TempDir::new("job-track");
    let jobs = start(Arc::new(Db::open_in(&dir.0).unwrap()));
    let on_track = jobs
        .manager
        .enqueue_for_track(
            "succeed",
            "Track job",
            Some("a.mkv"),
            Some(1001),
            &json!({}),
        )
        .unwrap();
    let plain = jobs
        .manager
        .enqueue("succeed", "File job", Some("a.mkv"), &json!({}))
        .unwrap();
    let (done, _) = wait_for(&jobs.snapshots, |s| {
        state_of(s, plain) == Some(JobState::Succeeded)
    });
    let track_of = |id: u32| done.jobs.iter().find(|j| j.id == id).unwrap().track;
    assert_eq!(track_of(on_track), Some(1001));
    assert_eq!(track_of(plain), None);
    jobs.manager.shutdown();
}

/// A job of a real kind's name that runs until it is cancelled.
struct WaitAs(&'static str);
impl JobKind for WaitAs {
    fn kind(&self) -> &'static str {
        self.0
    }
    fn run(&self, params: &Value, context: &JobContext<'_>) -> Result<(), AppError> {
        WaitForCancel.run(params, context)
    }
}

/// Main's "Sync to audio…" queued a second sync on a track that already waited for or was in a
/// sync or processing (only the Subtitles tab checked); now both refuse it, for that track only.
#[test]
fn a_subtitle_track_takes_no_second_sync_or_processing() {
    let dir = TempDir::new("job-track-free");
    let jobs = start_with(
        Arc::new(Db::open_in(&dir.0).unwrap()),
        vec![
            Arc::new(WaitAs(muxo_core::sync::JOB_KIND)),
            Arc::new(WaitAs(subtitle_process::JOB_KIND)),
        ],
    );
    assert!(subtitle_process::ensure_track_free(&jobs.manager, "a.mkv", 1001).is_ok());
    let syncing = jobs
        .manager
        .enqueue_for_track(
            muxo_core::sync::JOB_KIND,
            "Sync",
            Some("a.mkv"),
            Some(1001),
            &json!({}),
        )
        .unwrap();
    let refused = subtitle_process::ensure_track_free(&jobs.manager, "a.mkv", 1001);
    assert!(
        matches!(refused, Err(AppError::InvalidState(_))),
        "{refused:?}"
    );
    // Another track, another file: free.
    assert!(subtitle_process::ensure_track_free(&jobs.manager, "a.mkv", 1002).is_ok());
    assert!(subtitle_process::ensure_track_free(&jobs.manager, "b.mkv", 1001).is_ok());

    jobs.manager.cancel(syncing).unwrap();
    wait_for(&jobs.snapshots, |s| {
        state_of(s, syncing) == Some(JobState::Cancelled)
    });
    assert!(subtitle_process::ensure_track_free(&jobs.manager, "a.mkv", 1001).is_ok());

    // A processing job from the Subtitles tab blocks a sync the same way.
    let processing = jobs
        .manager
        .enqueue_for_track(
            subtitle_process::JOB_KIND,
            "Process",
            Some("a.mkv"),
            Some(1001),
            &json!({}),
        )
        .unwrap();
    assert!(subtitle_process::ensure_track_free(&jobs.manager, "a.mkv", 1001).is_err());
    jobs.manager.cancel(processing).unwrap();
    wait_for(&jobs.snapshots, |s| {
        state_of(s, processing) == Some(JobState::Cancelled)
    });
    jobs.manager.shutdown();
}

/// DS B5 (D68 addendum): an added subtitle is not changed or removed while a sync of it waits or
/// runs; another track or file is free, and the lock goes with the job.
#[test]
fn a_subtitle_being_synced_is_locked_until_the_job_ends() {
    let dir = TempDir::new("job-subtitle-lock");
    let jobs = start_with(
        Arc::new(Db::open_in(&dir.0).unwrap()),
        vec![Arc::new(WaitAs(sync::JOB_KIND))],
    );
    let lock = |path: &str, track: u32| {
        subtitle_process::ensure_no_subtitle_job(&jobs.manager, path, track)
    };
    assert!(lock("a.mkv", 1000).is_ok());
    let sync = jobs
        .manager
        .enqueue_for_track(
            sync::JOB_KIND,
            "Sync",
            Some("a.mkv"),
            Some(1000),
            &json!({}),
        )
        .unwrap();
    wait_for(&jobs.snapshots, |s| {
        state_of(s, sync) == Some(JobState::Running)
    });

    let refused = lock("a.mkv", 1000).unwrap_err().to_string();
    assert!(refused.contains("being synced or processed"), "{refused}");
    assert!(lock("a.mkv", 1001).is_ok());
    assert!(lock("b.mkv", 1000).is_ok());

    jobs.manager.cancel(sync).unwrap();
    wait_for(&jobs.snapshots, |s| {
        state_of(s, sync) == Some(JobState::Cancelled)
    });
    assert!(lock("a.mkv", 1000).is_ok());
    jobs.manager.shutdown();
}

/// "Stop" of the Subtitles tab (D74): the running job of the kind and all its waiting ones end;
/// a waiting job of another kind still runs.
#[test]
fn cancel_kind_stops_only_jobs_of_that_kind() {
    let dir = TempDir::new("job-cancel-kind");
    let jobs = start(Arc::new(Db::open_in(&dir.0).unwrap()));
    let running = jobs
        .manager
        .enqueue("wait", "Long job", None, &json!({}))
        .unwrap();
    let waiting = jobs
        .manager
        .enqueue("wait", "Next long job", None, &json!({}))
        .unwrap();
    let other = jobs
        .manager
        .enqueue("succeed", "Other kind", None, &json!({}))
        .unwrap();
    wait_for(&jobs.snapshots, |s| {
        state_of(s, running) == Some(JobState::Running)
    });

    assert_eq!(jobs.manager.cancel_kind("wait").unwrap(), 2);
    wait_for(&jobs.snapshots, |s| {
        state_of(s, running) == Some(JobState::Cancelled)
            && state_of(s, waiting) == Some(JobState::Cancelled)
            && state_of(s, other) == Some(JobState::Succeeded)
    });
    assert_eq!(jobs.manager.cancel_kind("wait").unwrap(), 0);
    jobs.manager.shutdown();
}

#[test]
fn database_written_by_a_newer_app_is_rejected_unchanged() {
    let dir = TempDir::new("db-newer");
    let db = Db::open_in(&dir.0).unwrap();
    db.write(|t| {
        t.execute(
            "UPDATE schema_versions SET version = 99 WHERE table_name = 'jobs'",
            [],
        )
    })
    .unwrap();
    drop(db);

    let error = Db::open_in(&dir.0).expect_err("a newer database must be rejected");
    assert!(
        matches!(&error, AppError::Database(m) if m.contains("newer Muxo")),
        "{error:?}"
    );

    // Nothing was changed: the version is still 99.
    let connection = rusqlite::Connection::open(dir.0.join(db::FILE_NAME)).unwrap();
    let version: i64 = connection
        .query_row(
            "SELECT version FROM schema_versions WHERE table_name = 'jobs'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(version, 99);
}

#[test]
fn job_runs_to_success_and_reports_progress() {
    let dir = TempDir::new("job-success");
    let jobs = start(Arc::new(Db::open_in(&dir.0).unwrap()));
    let id = jobs
        .manager
        .enqueue("succeed", "Test job", None, &json!({ "file": "a.mkv" }))
        .unwrap();

    let (done, seen) = wait_for(&jobs.snapshots, |s| {
        state_of(s, id) == Some(JobState::Succeeded)
    });
    let job = done.jobs.iter().find(|j| j.id == id).unwrap();
    assert_eq!(job.title, "Test job");
    assert_eq!(job.progress, Some(1.0));
    assert_eq!(job.attempts, 1);
    assert!(job.error.is_none());
    assert!(seen.iter().any(|s| s.jobs.iter().any(|j| j.id == id
        && j.state == JobState::Running
        && j.progress == Some(0.5)
        && j.message.as_deref() == Some("Half"))));
    jobs.manager.shutdown();
}

/// Regression: the worker replaced every success message with "Done.", so "Save as SRT" lost the
/// saved path ("Show in folder") and a refused sync was announced as synced.
#[test]
fn a_finished_job_keeps_its_result_message() {
    let dir = TempDir::new("job-finish");
    let jobs = start(Arc::new(Db::open_in(&dir.0).unwrap()));
    let finish = jobs
        .manager
        .enqueue("finish", "Finish", None, &json!({}))
        .unwrap();
    let plain = jobs
        .manager
        .enqueue("succeed", "Plain", None, &json!({}))
        .unwrap();

    let (done, _) = wait_for(&jobs.snapshots, |s| {
        state_of(s, finish) == Some(JobState::Succeeded)
            && state_of(s, plain) == Some(JobState::Succeeded)
    });
    let message = |id: u32| {
        done.jobs
            .iter()
            .find(|j| j.id == id)
            .and_then(|j| j.message.clone())
    };
    assert_eq!(message(finish).as_deref(), Some("Saved a.srt"));
    assert_eq!(message(plain).as_deref(), Some("Done."));
    let outcome = |snapshot: &JobsSnapshot, id: u32| {
        snapshot
            .jobs
            .iter()
            .find(|j| j.id == id)
            .and_then(|j| j.outcome.clone())
    };
    let saved = Some(JobOutcome::SubtitleSaved {
        path: "a.srt".to_owned(),
        added: false,
    });
    // D82: the outcome comes with the message; a kind without one has none.
    assert_eq!(outcome(&done, finish), saved);
    assert_eq!(outcome(&done, plain), None);
    assert_eq!(outcome(&jobs.manager.snapshot().unwrap(), finish), saved);
    // Stored, not only sent: a restart reads the same.
    assert_eq!(
        jobs.manager
            .snapshot()
            .unwrap()
            .jobs
            .iter()
            .find(|j| j.id == finish)
            .and_then(|j| j.message.clone())
            .as_deref(),
        Some("Saved a.srt")
    );
    jobs.manager.shutdown();
}

#[test]
fn failed_job_keeps_its_error_and_can_be_retried() {
    let dir = TempDir::new("job-fail");
    let jobs = start(Arc::new(Db::open_in(&dir.0).unwrap()));
    let id = jobs
        .manager
        .enqueue("fail", "Failing job", None, &json!({}))
        .unwrap();

    let (failed, _) = wait_for(&jobs.snapshots, |s| {
        state_of(s, id) == Some(JobState::Failed)
    });
    let job = failed.jobs.iter().find(|j| j.id == id).unwrap();
    assert_eq!(job.error.as_deref(), Some("boom"));

    jobs.manager.retry(id).unwrap();
    let (failed, _) = wait_for(&jobs.snapshots, |s| {
        s.jobs
            .iter()
            .any(|j| j.id == id && j.state == JobState::Failed && j.attempts == 2)
    });
    assert_eq!(state_of(&failed, id), Some(JobState::Failed));

    // A finished job cannot be cancelled; an unknown one neither.
    assert!(matches!(
        jobs.manager.cancel(id),
        Err(AppError::InvalidState(_))
    ));
    assert!(matches!(
        jobs.manager.cancel(9999),
        Err(AppError::InvalidState(m)) if m.contains("does not exist")
    ));
    jobs.manager.shutdown();
}

#[test]
fn running_and_queued_jobs_can_be_cancelled() {
    let dir = TempDir::new("job-cancel");
    let jobs = start(Arc::new(Db::open_in(&dir.0).unwrap()));
    let running = jobs
        .manager
        .enqueue("wait", "Long job", None, &json!({}))
        .unwrap();
    let queued = jobs
        .manager
        .enqueue("succeed", "Next job", None, &json!({}))
        .unwrap();
    wait_for(&jobs.snapshots, |s| {
        state_of(s, running) == Some(JobState::Running)
    });

    // The queued job is cancelled at once, without running.
    jobs.manager.cancel(queued).unwrap();
    let snapshot = jobs.manager.snapshot().unwrap();
    let job = snapshot.jobs.iter().find(|j| j.id == queued).unwrap();
    assert_eq!(job.state, JobState::Cancelled);
    assert_eq!(job.attempts, 0);

    jobs.manager.cancel(running).unwrap();
    wait_for(&jobs.snapshots, |s| {
        state_of(s, running) == Some(JobState::Cancelled)
    });

    // Retrying the cancelled queued job runs it.
    jobs.manager.retry(queued).unwrap();
    wait_for(&jobs.snapshots, |s| {
        state_of(s, queued) == Some(JobState::Succeeded)
    });
    jobs.manager.shutdown();
}

#[test]
fn a_panicking_job_fails_and_the_worker_goes_on() {
    let dir = TempDir::new("job-panic");
    let jobs = start(Arc::new(Db::open_in(&dir.0).unwrap()));
    let panics = jobs
        .manager
        .enqueue("panic", "Panicking job", None, &json!({}))
        .unwrap();
    let next = jobs
        .manager
        .enqueue("succeed", "Next job", None, &json!({}))
        .unwrap();

    let (done, _) = wait_for(&jobs.snapshots, |s| {
        state_of(s, next) == Some(JobState::Succeeded)
    });
    let job = done.jobs.iter().find(|j| j.id == panics).unwrap();
    assert_eq!(job.state, JobState::Failed);
    assert!(
        job.error
            .as_deref()
            .unwrap()
            .contains("stopped unexpectedly"),
        "{job:?}"
    );
    jobs.manager.shutdown();
}

#[test]
fn unknown_job_kind_is_refused() {
    let dir = TempDir::new("job-unknown");
    let jobs = start(Arc::new(Db::open_in(&dir.0).unwrap()));
    assert!(matches!(
        jobs.manager.enqueue("no-such-kind", "x", None, &json!({})),
        Err(AppError::Internal(_))
    ));
    jobs.manager.shutdown();
}

#[test]
fn after_a_restart_running_jobs_are_interrupted_and_queued_jobs_run() {
    let dir = TempDir::new("job-restart");
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    // The state a crash leaves behind: one job running, one waiting.
    let (running, queued) = db
        .write(|t| {
            let insert =
                "INSERT INTO jobs (kind, title, params, state, attempts, created_at, updated_at)
                          VALUES (?1, ?2, ?3, ?4, ?5, 0, 0)";
            t.execute(
                insert,
                params!["recoverable", "Was running", r#"{"n":1}"#, "running", 1],
            )?;
            let running = t.last_insert_rowid();
            t.execute(insert, params!["succeed", "Was waiting", "{}", "queued", 0])?;
            Ok((running as u32, t.last_insert_rowid() as u32))
        })
        .unwrap();

    let jobs = start(Arc::clone(&db));
    let (done, _) = wait_for(&jobs.snapshots, |s| {
        state_of(s, queued) == Some(JobState::Succeeded)
    });
    let interrupted = done.jobs.iter().find(|j| j.id == running).unwrap();
    assert_eq!(interrupted.state, JobState::Interrupted);
    assert!(interrupted.message.as_deref().unwrap().contains("closed"));
    assert_eq!(*jobs.recovered.lock().unwrap(), vec![json!({ "n": 1 })]);

    jobs.manager.retry(running).unwrap();
    let (done, _) = wait_for(&jobs.snapshots, |s| {
        state_of(s, running) == Some(JobState::Succeeded)
    });
    assert_eq!(
        done.jobs.iter().find(|j| j.id == running).unwrap().attempts,
        2
    );
    jobs.manager.shutdown();
}

#[test]
fn the_start_removes_old_ended_jobs_but_keeps_what_the_window_shows() {
    let dir = TempDir::new("job-prune");
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    let insert = |t: &rusqlite::Transaction<'_>,
                  state: &str,
                  subject: Option<&str>|
     -> rusqlite::Result<u32> {
        t.execute(
            "INSERT INTO jobs (kind, title, subject, params, state, attempts, created_at, updated_at)
             VALUES ('succeed', 'Old', ?1, '{}', ?2, 1, 0, 0)",
            params![subject, state],
        )?;
        Ok(t.last_insert_rowid() as u32)
    };
    let old = db
        .write(|t| {
            let old = [
                // The newest job of its file: the window shows "failed" with "Retry".
                insert(t, "failed", Some("a.mkv"))?,
                // Followed by a success, also old: both go, so no stale "failed" comes back.
                insert(t, "failed", Some("b.mkv"))?,
                insert(t, "succeeded", Some("b.mkv"))?,
                // Followed by a newer job that stays: the older one goes.
                insert(t, "interrupted", Some("c.mkv"))?,
                // Without a subject nothing shows it; it goes like a success.
                insert(t, "failed", None)?,
                insert(t, "cancelled", None)?,
                insert(t, "succeeded", None)?,
                // Waiting jobs always stay (this one runs after the start).
                insert(t, "queued", None)?,
            ];
            insert(t, "succeeded", Some("c.mkv"))?;
            for _ in 1..muxo_core::jobs::KEEP_JOBS {
                insert(t, "succeeded", None)?;
            }
            Ok(old)
        })
        .unwrap();
    let [
        a_failed,
        b_failed,
        b_succeeded,
        c_interrupted,
        failed,
        cancelled,
        succeeded,
        queued,
    ] = old;

    let jobs = start(Arc::clone(&db));
    let ids: Vec<u32> = jobs
        .manager
        .snapshot()
        .unwrap()
        .jobs
        .iter()
        .map(|j| j.id)
        .collect();
    for kept in [a_failed, queued] {
        assert!(ids.contains(&kept), "job {kept} was removed");
    }
    for removed in [
        b_failed,
        b_succeeded,
        c_interrupted,
        failed,
        cancelled,
        succeeded,
    ] {
        assert!(!ids.contains(&removed), "job {removed} was kept");
    }
    assert_eq!(ids.len(), muxo_core::jobs::KEEP_JOBS + 2);
    wait_for(&jobs.snapshots, |s| {
        state_of(s, queued) == Some(JobState::Succeeded)
    });
    jobs.manager.shutdown();

    // The next start: the waiting job has ended meanwhile and is old now, so it goes too.
    let jobs = start(Arc::clone(&db));
    let ids: Vec<u32> = jobs
        .manager
        .snapshot()
        .unwrap()
        .jobs
        .iter()
        .map(|j| j.id)
        .collect();
    assert!(ids.contains(&a_failed) && !ids.contains(&queued));
    assert_eq!(ids.len(), muxo_core::jobs::KEEP_JOBS + 1);
    jobs.manager.shutdown();
}

#[test]
fn run_cancellable_stops_a_running_program() {
    // A program that runs for about 30 seconds on each system.
    let (program, args): (PathBuf, Vec<&str>) = if cfg!(windows) {
        (
            PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()))
                .join("System32")
                .join("PING.EXE"),
            vec!["-n", "30", "127.0.0.1"],
        )
    } else {
        (PathBuf::from("sleep"), vec!["30"])
    };
    let cancel = Arc::new(AtomicBool::new(false));
    let canceller = {
        let cancel = Arc::clone(&cancel);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            cancel.store(true, Ordering::Relaxed);
        })
    };

    let start = Instant::now();
    let result = platform::run_cancellable(&program, &args, Duration::from_secs(60), Some(&cancel));
    canceller.join().unwrap();

    assert!(matches!(result, Err(AppError::Cancelled(_))), "{result:?}");
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn a_job_of_the_other_lane_runs_while_a_write_job_runs() {
    let mut dir = None;
    let lanes = start_lanes("lanes-side-by-side", &mut dir);
    let remux = lanes.add("write-held", Some("a.mkv"));
    lanes.wait_until(remux, JobState::Running);
    // An analysis of another file does not wait for the remux.
    let analysis = lanes.add("other", None);
    lanes.wait_until(analysis, JobState::Succeeded);
    assert_eq!(lanes.state(remux), JobState::Running);
    lanes.write_open.store(true, Ordering::Relaxed);
    lanes.wait_until(remux, JobState::Succeeded);
    lanes.jobs.manager.shutdown();
}

#[test]
fn write_jobs_still_run_one_after_the_other() {
    let mut dir = None;
    let lanes = start_lanes("lanes-write-order", &mut dir);
    let first = lanes.add("write-held", Some("a.mkv"));
    lanes.wait_until(first, JobState::Running);
    let second = lanes.add("write", Some("b.mkv"));
    // A job of the other lane passes; the second remux still waits for the first.
    let other = lanes.add("other", None);
    lanes.wait_until(other, JobState::Succeeded);
    std::thread::sleep(SETTLE);
    assert_eq!(lanes.state(second), JobState::Queued);
    lanes.write_open.store(true, Ordering::Relaxed);
    lanes.wait_until(second, JobState::Succeeded);
    lanes.jobs.manager.shutdown();
}

#[test]
fn jobs_of_one_file_keep_their_order_across_the_lanes() {
    let mut dir = None;
    let lanes = start_lanes("lanes-same-file", &mut dir);
    // A subtitle of a.mkv is extracted; then a.mkv and b.mkv are edited in place.
    let extract = lanes.add("other-held", Some("a.mkv"));
    lanes.wait_until(extract, JobState::Running);
    let edit_a = lanes.add("write", Some("a.mkv"));
    let edit_b = lanes.add("write", Some("b.mkv"));
    // b.mkv may go ahead, a.mkv waits for its extraction.
    lanes.wait_until(edit_b, JobState::Succeeded);
    assert_eq!(lanes.state(edit_a), JobState::Queued);
    lanes.other_open.store(true, Ordering::Relaxed);
    lanes.wait_until(edit_a, JobState::Succeeded);
    lanes.jobs.manager.shutdown();
}

/// D230: a retried job keeps its number, so the job in its way may be a younger one.
#[test]
fn a_retried_job_waits_for_a_younger_one_of_its_file() {
    let mut dir = None;
    let lanes = start_lanes("lanes-retry", &mut dir);
    let sync = lanes.add("other-held", Some("a.mkv"));
    lanes.wait_until(sync, JobState::Running);
    lanes.jobs.manager.cancel(sync).unwrap();
    lanes.wait_until(sync, JobState::Cancelled);
    let remux = lanes.add("write-held", Some("a.mkv"));
    lanes.wait_until(remux, JobState::Running);
    lanes.jobs.manager.retry(sync).unwrap();
    std::thread::sleep(SETTLE);
    assert_eq!(lanes.state(sync), JobState::Queued);
    // Neither blocks the other: a third job of the file waits for both, and all of them end.
    let after = lanes.add("write", Some("a.mkv"));
    lanes.write_open.store(true, Ordering::Relaxed);
    lanes.wait_until(remux, JobState::Succeeded);
    lanes.wait_until(sync, JobState::Running);
    std::thread::sleep(SETTLE);
    assert_eq!(lanes.state(after), JobState::Queued);
    lanes.other_open.store(true, Ordering::Relaxed);
    lanes.wait_until(sync, JobState::Succeeded);
    lanes.wait_until(after, JobState::Succeeded);
    lanes.jobs.manager.shutdown();
}

/// D230: "Retry" is refused for what a new job would be refused for.
#[test]
fn a_retry_is_refused_like_a_new_job() {
    let dir = TempDir::new("retry-refused");
    let kinds = [
        remux::JOB_KIND,
        quick_edit::JOB_KIND,
        sync::JOB_KIND,
        subtitle_process::JOB_KIND,
        extract::JOB_KIND,
        tool_install::JOB_KIND,
        "analysis-like",
    ];
    let jobs = start_with(
        Arc::new(Db::open_in(&dir.0).unwrap()),
        kinds
            .iter()
            .map(|kind| Arc::new(WaitAs(kind)) as Arc<dyn JobKind>)
            .collect(),
    );
    let manager = &jobs.manager;
    let add = |kind: &str, subject: Option<&str>, track: Option<u32>, params: &Value| {
        manager
            .enqueue_for_track(kind, kind, subject, track, params)
            .unwrap()
    };
    let end = |id: u32| {
        manager.cancel(id).unwrap();
        // The state itself, not the next snapshot sent: a retried job was cancelled before, and
        // that snapshot may still wait to be read while it runs again.
        let deadline = Instant::now() + WAIT;
        while state_of(&manager.snapshot().unwrap(), id) != Some(JobState::Cancelled) {
            assert!(Instant::now() < deadline, "job {id} was not cancelled");
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    let extraction = |mode: &str| {
        json!({"path": "/a.mkv", "trackId": 3, "mode": mode, "target": null,
               "rules": muxo_core::subtitles::hi::HiRules::default()})
    };
    let a = Some("/a.mkv");
    // (the old job, the one in its way, whether "Retry" is refused)
    let cases = [
        ((remux::JOB_KIND, a, None), (remux::JOB_KIND, a, None), true),
        (
            (remux::JOB_KIND, a, None),
            (quick_edit::JOB_KIND, a, None),
            true,
        ),
        (
            (remux::JOB_KIND, a, None),
            (remux::JOB_KIND, Some("/b.mkv"), None),
            false,
        ),
        // It waits for the sync instead, as a new remux does.
        (
            (remux::JOB_KIND, a, None),
            (sync::JOB_KIND, a, Some(5)),
            false,
        ),
        (
            (sync::JOB_KIND, a, Some(5)),
            (remux::JOB_KIND, a, None),
            true,
        ),
        (
            (subtitle_process::JOB_KIND, a, Some(5)),
            (sync::JOB_KIND, a, Some(5)),
            true,
        ),
        (
            (sync::JOB_KIND, a, Some(5)),
            (sync::JOB_KIND, a, Some(6)),
            false,
        ),
        (
            (tool_install::JOB_KIND, Some("mpv"), None),
            (tool_install::JOB_KIND, Some("mpv"), None),
            true,
        ),
        (
            ("analysis-like", None, None),
            ("analysis-like", None, None),
            true,
        ),
    ];
    for ((kind, subject, track), (other, other_subject, other_track), refused) in cases {
        let old = add(kind, subject, track, &json!({}));
        end(old);
        // Other parameters where only the file or tool counts.
        let params = if subject.is_none() {
            json!({})
        } else {
            json!({"n": 1})
        };
        let other = add(other, other_subject, other_track, &params);
        let answer = retry::retry(manager, old);
        assert_eq!(
            matches!(answer, Err(AppError::InvalidState(_))),
            refused,
            "{kind} {subject:?} {track:?} beside {other_subject:?} {other_track:?}: {answer:?}"
        );
        if !refused {
            end(old);
        }
        end(other);
    }

    // An export only reads the file and waits; adding its result as a track is refused.
    for (mode, refused) in [("srt", false), ("addNoHi", true)] {
        let old = add(extract::JOB_KIND, a, None, &extraction(mode));
        end(old);
        let remuxing = add(remux::JOB_KIND, a, None, &json!({}));
        assert_eq!(retry::retry(manager, old).is_err(), refused, "{mode}");
        if !refused {
            end(old);
        }
        end(remuxing);
    }

    // Nothing in its way: queued again; running already, or unknown: refused by its state.
    let old = add(remux::JOB_KIND, a, None, &json!({}));
    end(old);
    retry::retry(manager, old).unwrap();
    assert!(retry::retry(manager, old).is_err());
    assert!(retry::retry(manager, 9_999).is_err());
    end(old);
    jobs.manager.shutdown();
}

#[test]
fn an_exclusive_job_runs_alone_and_holds_up_what_came_after() {
    let mut dir = None;
    let lanes = start_lanes("lanes-exclusive", &mut dir);
    let remux = lanes.add("write-held", Some("a.mkv"));
    lanes.wait_until(remux, JobState::Running);
    let install = lanes.add("install", Some("mkvtoolnix"));
    let analysis = lanes.add("other", None);
    // Neither the install (a remux runs) nor the analysis after it (the install comes first)
    // starts.
    std::thread::sleep(SETTLE);
    assert_eq!(lanes.state(install), JobState::Queued);
    assert_eq!(lanes.state(analysis), JobState::Queued);
    lanes.write_open.store(true, Ordering::Relaxed);
    lanes.wait_until(analysis, JobState::Succeeded);
    assert_eq!(lanes.state(install), JobState::Succeeded);
    assert_eq!(
        *lanes.log.lock().unwrap(),
        ["write-held", "install", "other"]
    );
    lanes.jobs.manager.shutdown();
}

#[test]
fn an_exclusive_job_waits_for_the_other_lane_too() {
    let mut dir = None;
    let lanes = start_lanes("lanes-exclusive-other", &mut dir);
    let analysis = lanes.add("other-held", None);
    lanes.wait_until(analysis, JobState::Running);
    let install = lanes.add("install", Some("ffmpeg"));
    std::thread::sleep(SETTLE);
    assert_eq!(lanes.state(install), JobState::Queued);
    lanes.other_open.store(true, Ordering::Relaxed);
    lanes.wait_until(install, JobState::Succeeded);
    lanes.jobs.manager.shutdown();
}

#[test]
fn cancel_finds_the_running_job_of_either_lane() {
    let mut dir = None;
    let lanes = start_lanes("lanes-cancel", &mut dir);
    let remux = lanes.add("write-held", Some("a.mkv"));
    let analysis = lanes.add("other-held", None);
    lanes.wait_until(remux, JobState::Running);
    lanes.wait_until(analysis, JobState::Running);
    lanes.jobs.manager.cancel(analysis).unwrap();
    lanes.wait_until(analysis, JobState::Cancelled);
    assert_eq!(lanes.state(remux), JobState::Running);
    assert_eq!(lanes.jobs.manager.cancel_kind("write-held").unwrap(), 1);
    lanes.wait_until(remux, JobState::Cancelled);
    lanes.jobs.manager.shutdown();
}

#[test]
fn shutdown_waits_for_the_jobs_of_both_lanes() {
    let mut dir = None;
    let lanes = start_lanes("lanes-shutdown", &mut dir);
    let remux = lanes.add("write-held", Some("a.mkv"));
    let analysis = lanes.add("other-held", None);
    lanes.wait_until(remux, JobState::Running);
    lanes.wait_until(analysis, JobState::Running);
    let (write_open, other_open) = (Arc::clone(&lanes.write_open), Arc::clone(&lanes.other_open));
    let opener = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        write_open.store(true, Ordering::Relaxed);
        other_open.store(true, Ordering::Relaxed);
    });
    lanes.jobs.manager.shutdown();
    opener.join().unwrap();
    assert_eq!(lanes.state(remux), JobState::Succeeded);
    assert_eq!(lanes.state(analysis), JobState::Succeeded);
}
