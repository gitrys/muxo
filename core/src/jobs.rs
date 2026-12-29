//! Long-running actions as jobs in the backend (AGENTS.md): state, progress, cancel, retry, and
//! nothing is lost when the app restarts.
//!
//! Jobs live in the `jobs` table. Two worker threads run the queued jobs (D132): one the jobs that
//! write the user's files, one everything else, each one after the other, so an analysis does not
//! wait for a season's remux. Jobs of one file keep their order across the two, and a tool install
//! runs alone. A job that was running when the app stopped is marked `interrupted` on the next
//! start (its kind may clean up first); queued jobs simply run then.

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::types::Type as SqlType;
use rusqlite::{OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::db::{Db, TableMigrations};

/// The names of the job kinds, given to the window as a constant of the bindings (ta_06 B2), so
/// the window finds its jobs by the same names the kinds have here.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobKinds {
    pub analysis: &'static str,
    pub remux: &'static str,
    pub quick_edit: &'static str,
    pub tmdb_lookup: &'static str,
    pub tool_install: &'static str,
    pub subtitle_extract: &'static str,
    pub subtitle_sync: &'static str,
    pub silero_install: &'static str,
    pub subtitle_process: &'static str,
    pub audio_align: &'static str,
    pub audio_merge: &'static str,
}

pub const JOB_KINDS: JobKinds = JobKinds {
    analysis: crate::analysis::JOB_KIND,
    remux: crate::remux::JOB_KIND,
    quick_edit: crate::quick_edit::JOB_KIND,
    tmdb_lookup: crate::tmdb::JOB_KIND,
    tool_install: crate::tool_install::JOB_KIND,
    subtitle_extract: crate::extract::JOB_KIND,
    subtitle_sync: crate::sync::JOB_KIND,
    silero_install: crate::python_env::SILERO_JOB_KIND,
    subtitle_process: crate::subtitle_process::JOB_KIND,
    audio_align: crate::audio_align::JOB_KIND,
    audio_merge: crate::audio_merge::JOB_KIND,
};

// A panicking job must fail on its own instead of ending the app, which needs unwinding:
// `catch_unwind` catches nothing when panics abort. Tests cannot see this because Cargo always
// builds tests with unwinding, so the build checks it instead (D20).
#[cfg(panic = "abort")]
compile_error!(
    "Muxo needs panic = \"unwind\": the job worker catches job panics with catch_unwind (D20)."
);

/// How many of the newest jobs the start keeps in any case (D36). Older ended jobs are removed:
/// every progress step reads and sends all jobs, so the table must not grow without end.
pub const KEEP_JOBS: usize = 200;

pub const MIGRATIONS: TableMigrations = TableMigrations {
    table: "jobs",
    steps: &[
        "CREATE TABLE jobs (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        kind TEXT NOT NULL,
        title TEXT NOT NULL,
        params TEXT NOT NULL,
        state TEXT NOT NULL,
        progress REAL,
        message TEXT,
        error TEXT,
        attempts INTEGER NOT NULL DEFAULT 0,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    );",
        // What the job works on, e.g. the tool package; lets the UI and duplicate checks find it.
        "ALTER TABLE jobs ADD COLUMN subject TEXT;",
        // The track of the subject a job works on, e.g. an added subtitle (D74).
        "ALTER TABLE jobs ADD COLUMN track INTEGER;",
        // What a succeeded job did, as `JobOutcome` in JSON (D82). Jobs that ended before have
        // it filled in once from their texts, the last time those texts are read for it; the
        // kind names are those of `sync`, `subtitle_process` and `extract`.
        "ALTER TABLE jobs ADD COLUMN outcome TEXT;
         UPDATE jobs SET outcome = json_object('kind', 'syncEnded', 'applied',
                json(CASE WHEN message LIKE '%not applied%' THEN 'false' ELSE 'true' END))
          WHERE state = 'succeeded'
            AND (kind = 'subtitle-sync'
                 OR (kind = 'subtitle-process' AND json_extract(params, '$.sync') IS NOT NULL));
         UPDATE jobs SET outcome = json_object('kind', 'subtitleSaved', 'path', message, 'added',
                json(CASE WHEN title LIKE 'Add %' THEN 'true' ELSE 'false' END))
          WHERE state = 'succeeded' AND kind = 'subtitle-extract' AND message IS NOT NULL;",
    ],
};

/// What a succeeded job did, for the window to act on (D82): a field instead of words to look
/// for in its message, which stays the text to show. `None` for kinds with nothing to tell
/// beyond "succeeded".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum JobOutcome {
    /// A subtitle track saved as SRT (D65); `added` when it also became a track of the file (D66).
    SubtitleSaved { path: String, added: bool },
    /// A sync ran, alone (D68) or after removing HI (D74); `applied` is false when its result was
    /// refused as implausible and the subtitle stayed as it was.
    SyncEnded { applied: bool },
    /// Two audio tracks were lined up (D141): the offset, the speed, and where each window was
    /// found.
    AudioAligned {
        result: crate::audio_align::AlignResult,
    },
    /// An audio track was added to a file (D141); `path` is the file written.
    AudioMerged { path: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum JobState {
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    /// The app stopped while the job was running; it can be retried.
    Interrupted,
}

impl JobState {
    fn as_str(self) -> &'static str {
        match self {
            JobState::Queued => "queued",
            JobState::Running => "running",
            JobState::Succeeded => "succeeded",
            JobState::Failed => "failed",
            JobState::Cancelled => "cancelled",
            JobState::Interrupted => "interrupted",
        }
    }

    fn parse(text: &str) -> Option<JobState> {
        [
            JobState::Queued,
            JobState::Running,
            JobState::Succeeded,
            JobState::Failed,
            JobState::Cancelled,
            JobState::Interrupted,
        ]
        .into_iter()
        .find(|state| state.as_str() == text)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: u32,
    /// Which [`JobKind`] runs it, e.g. `tool-install`.
    pub kind: String,
    /// Shown to the user, e.g. "Install MKVToolNix".
    pub title: String,
    /// What the job works on, e.g. `mkvtoolnix` for a tool installation.
    pub subject: Option<String>,
    /// The track of the subject, for jobs on one track (a subtitle's processing, D74).
    pub track: Option<u32>,
    pub state: JobState,
    /// 0.0 to 1.0 while running, when the kind knows it.
    pub progress: Option<f64>,
    /// What the job is doing right now, or why it ended.
    pub message: Option<String>,
    /// Set when the job failed.
    pub error: Option<String>,
    /// What the job did; only for a succeeded job, and only from kinds that report one.
    pub outcome: Option<JobOutcome>,
    /// How often the job was started.
    pub attempts: u32,
    /// Milliseconds since 1970-01-01 UTC.
    pub created_at: f64,
    pub updated_at: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct JobsSnapshot {
    /// Newest first.
    pub jobs: Vec<Job>,
}

/// Which worker runs a kind of job (D132). Jobs of one lane run one after the other; the write
/// lane and the other lane run side by side, so an analysis does not wait for a season's remux.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
    /// Jobs that write the user's files (remux, Quick-Edit).
    Write,
    /// Everything else: analysis, TMDB, subtitles.
    Other,
    /// Jobs that replace the tools the others run (tool installs): only while nothing else runs,
    /// and what was added after one waits for it.
    Exclusive,
}

/// A kind of job, e.g. installing a tool. Registered once when the job system starts.
pub trait JobKind: Send + Sync {
    /// Stored with each job; must stay the same across versions of the app.
    fn kind(&self) -> &'static str;

    /// The worker that runs it (D132); most kinds run beside the remuxes.
    fn lane(&self) -> Lane {
        Lane::Other
    }

    /// Does the work. Reports progress through `context` and checks `context.is_cancelled()`
    /// between steps; returning an error after a cancel counts as cancelled, not failed.
    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError>;

    /// Called on start for a job of this kind that was running when the app stopped, before it
    /// is marked interrupted: undo half-done work here. Work on the user's files goes through
    /// [`clean_up_in_background`]: they may be on a server that is off.
    fn recover(&self, _params: &serde_json::Value) -> Result<(), AppError> {
        Ok(())
    }
}

/// Runs the clean-up after an interrupted job on a thread named `name`, without waiting (D161):
/// `recover` runs while Muxo starts, and Windows waits about 40 s for a server that is off. Only
/// for the user's files; Muxo's own work folders are cleaned at once, as a queued job may use
/// them right after the start.
pub fn clean_up_in_background(name: &str, work: impl FnOnce() + Send + 'static) {
    if let Err(e) = std::thread::Builder::new()
        .name(name.to_owned())
        .spawn(work)
    {
        log::warn!("Cleaning up after an interrupted job ({name}) did not start: {e}");
    }
}

/// Handed to a running job.
pub struct JobContext<'a> {
    id: u32,
    cancel: &'a AtomicBool,
    inner: &'a Inner,
    /// Set by [`JobContext::finish`]: the message and outcome the job keeps when it succeeds.
    result: Mutex<Option<(String, Option<JobOutcome>)>>,
}

impl JobContext<'_> {
    pub fn id(&self) -> u32 {
        self.id
    }

    /// For `platform::run_cancellable`, so an external program stops on cancel.
    pub fn cancel_flag(&self) -> &AtomicBool {
        self.cancel
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    /// `Err(Cancelled)` once the user cancelled; use it with `?` between steps.
    pub fn check_cancelled(&self) -> Result<(), AppError> {
        if self.is_cancelled() {
            Err(AppError::Cancelled("The job was cancelled.".to_owned()))
        } else {
            Ok(())
        }
    }

    /// Stores and announces the progress (`0.0` to `1.0`, `None` when unknown) and what the job
    /// is doing. Call it at a sensible rate (e.g. per percent), every call writes the database.
    pub fn progress(&self, fraction: Option<f64>, message: &str) -> Result<(), AppError> {
        let fraction = fraction.map(|f| f.clamp(0.0, 1.0));
        self.inner.db.write(|t| {
            t.execute(
                "UPDATE jobs SET progress = ?2, message = ?3, updated_at = ?4 WHERE id = ?1",
                params![self.id, fraction, message, now_ms()],
            )
        })?;
        self.inner.publish();
        Ok(())
    }

    /// Reports the job's result: `message` is shown now at full progress and kept as its message
    /// when it succeeds (e.g. the saved file, how far a sync moved the cues); `outcome` is kept
    /// with it for the window to act on (D82). Without it a successful job says "Done.".
    pub fn finish(&self, message: &str, outcome: Option<JobOutcome>) -> Result<(), AppError> {
        *self.result.lock().unwrap_or_else(PoisonError::into_inner) =
            Some((message.to_owned(), outcome));
        self.progress(Some(1.0), message)
    }
}

/// The job system: two worker threads (D132) and the `jobs` table.
pub struct JobManager {
    inner: Arc<Inner>,
    workers: Mutex<Vec<JoinHandle<()>>>,
}

/// The two workers: each runs its lane, and either runs an exclusive job (see [`Lane`]).
const WORKERS: [Lane; 2] = [Lane::Write, Lane::Other];

struct Inner {
    db: Arc<Db>,
    kinds: HashMap<&'static str, Arc<dyn JobKind>>,
    notify: Box<dyn Fn(JobsSnapshot) + Send + Sync>,
    wake: Condvar,
    worker: Mutex<WorkerState>,
}

struct WorkerState {
    /// Per worker (as in [`WORKERS`]): set when there may be new work for it; it clears its own
    /// before looking.
    pending: [bool; 2],
    shutdown: bool,
    /// Per worker: its running job.
    running: [Option<Running>; 2],
}

struct Running {
    id: u32,
    kind: String,
    lane: Lane,
    cancel: Arc<AtomicBool>,
}

struct Claimed {
    id: u32,
    kind: String,
    params: String,
    lane: Lane,
    cancel: Arc<AtomicBool>,
}

impl JobManager {
    /// Marks jobs that were running when the app stopped as interrupted (after their kind's
    /// `recover`), removes old ended jobs (see [`KEEP_JOBS`]), starts the worker for queued jobs
    /// and announces the first snapshot.
    pub fn start(
        db: Arc<Db>,
        kinds: Vec<Arc<dyn JobKind>>,
        notify: impl Fn(JobsSnapshot) + Send + Sync + 'static,
    ) -> Result<JobManager, AppError> {
        let inner = Arc::new(Inner {
            db,
            kinds: kinds.into_iter().map(|k| (k.kind(), k)).collect(),
            notify: Box::new(notify),
            wake: Condvar::new(),
            worker: Mutex::new(WorkerState {
                pending: [true; 2],
                shutdown: false,
                running: [None, None],
            }),
        });
        inner.recover_interrupted()?;
        match inner.remove_old_jobs() {
            Ok(0) => {}
            Ok(removed) => log::info!("Removed {removed} old jobs from the job list."),
            // Only the list stays longer; the jobs themselves are not affected.
            Err(e) => log::warn!("Removing old jobs failed, the job list keeps them: {e}"),
        }

        let mut workers = Vec::new();
        for (index, lane) in WORKERS.into_iter().enumerate() {
            let name = match lane {
                Lane::Write => "muxo-jobs-write",
                _ => "muxo-jobs",
            };
            let spawned = thread::Builder::new().name(name.to_owned()).spawn({
                let inner = Arc::clone(&inner);
                move || inner.work(index)
            });
            match spawned {
                Ok(handle) => workers.push(handle),
                Err(e) => {
                    // Stop the worker already running before giving up.
                    inner.lock_worker().shutdown = true;
                    inner.wake.notify_all();
                    for handle in workers {
                        let _ = handle.join();
                    }
                    return Err(AppError::Internal(format!(
                        "The job worker could not start: {e}."
                    )));
                }
            }
        }
        inner.publish();
        Ok(JobManager {
            inner,
            workers: Mutex::new(workers),
        })
    }

    /// Queues a job and returns its id. `kind` must be registered.
    pub fn enqueue(
        &self,
        kind: &str,
        title: &str,
        subject: Option<&str>,
        params: &impl Serialize,
    ) -> Result<u32, AppError> {
        self.enqueue_for_track(kind, title, subject, None, params)
    }

    /// As [`JobManager::enqueue`], for a job on one track of `subject` (D74).
    pub fn enqueue_for_track(
        &self,
        kind: &str,
        title: &str,
        subject: Option<&str>,
        track: Option<u32>,
        params: &impl Serialize,
    ) -> Result<u32, AppError> {
        if !self.inner.kinds.contains_key(kind) {
            return Err(AppError::Internal(format!("Unknown job kind {kind}.")));
        }
        let params = serde_json::to_string(params)
            .map_err(|e| AppError::Internal(format!("The job parameters are invalid: {e}.")))?;
        let now = now_ms();
        let id = self.inner.db.write(|t| {
            t.execute(
                "INSERT INTO jobs (kind, title, subject, track, params, state, created_at,
                                   updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
                params![
                    kind,
                    title,
                    subject,
                    track,
                    params,
                    JobState::Queued.as_str(),
                    now
                ],
            )?;
            Ok(t.last_insert_rowid())
        })?;
        self.inner.wake_worker();
        self.inner.publish();
        u32::try_from(id).map_err(|_| AppError::Internal(format!("Job id {id} is too large.")))
    }

    /// Cancels a queued job at once; a running job is asked to stop and ends as cancelled.
    pub fn cancel(&self, id: u32) -> Result<(), AppError> {
        // Same lock order as the worker (worker state, then database), so a job cannot switch
        // from queued to running between the two checks below.
        let worker = self.inner.lock_worker();
        let now = now_ms();
        let cancelled_queued = self.inner.db.write(|t| {
            t.execute(
                "UPDATE jobs SET state = ?2, message = ?3, updated_at = ?4
                 WHERE id = ?1 AND state = ?5",
                params![
                    id,
                    JobState::Cancelled.as_str(),
                    "Cancelled before it started.",
                    now,
                    JobState::Queued.as_str()
                ],
            )
        })?;
        if cancelled_queued == 0 {
            match worker.running.iter().flatten().find(|r| r.id == id) {
                Some(running) => {
                    running.cancel.store(true, Ordering::Relaxed);
                    self.inner.db.write(|t| {
                        t.execute(
                            "UPDATE jobs SET message = ?2, updated_at = ?3 WHERE id = ?1",
                            params![id, "Cancelling…", now],
                        )
                    })?;
                }
                _ => return Err(self.inner.not_in_state(id, "cancelled")),
            }
        }
        drop(worker);
        self.inner.publish();
        Ok(())
    }

    /// Cancels every queued job of `kind` and asks the running one of it to stop ("Stop" of the
    /// Subtitles tab, D74); returns how many. Jobs of other kinds go on.
    pub fn cancel_kind(&self, kind: &str) -> Result<usize, AppError> {
        // Same lock order as `cancel`.
        let worker = self.inner.lock_worker();
        let now = now_ms();
        let queued = self.inner.db.write(|t| {
            t.execute(
                "UPDATE jobs SET state = ?2, message = ?3, updated_at = ?4
                 WHERE kind = ?1 AND state = ?5",
                params![
                    kind,
                    JobState::Cancelled.as_str(),
                    "Cancelled before it started.",
                    now,
                    JobState::Queued.as_str()
                ],
            )
        })?;
        let mut running = 0;
        for job in worker.running.iter().flatten().filter(|r| r.kind == kind) {
            self.inner.db.write(|t| {
                t.execute(
                    "UPDATE jobs SET message = ?2, updated_at = ?3 WHERE id = ?1",
                    params![job.id, "Cancelling…", now],
                )
            })?;
            job.cancel.store(true, Ordering::Relaxed);
            running += 1;
        }
        drop(worker);
        self.inner.publish();
        Ok(queued + running)
    }

    /// Queues a failed, cancelled or interrupted job again. For the user's "Retry" use
    /// [`crate::retry::retry`], which also refuses what a new job would be refused for.
    pub fn retry(&self, id: u32) -> Result<(), AppError> {
        let changed = self.inner.db.write(|t| {
            t.execute(
                "UPDATE jobs SET state = ?2, progress = NULL, message = NULL, error = NULL,
                 outcome = NULL, updated_at = ?3 WHERE id = ?1 AND state IN (?4, ?5, ?6)",
                params![
                    id,
                    JobState::Queued.as_str(),
                    now_ms(),
                    JobState::Failed.as_str(),
                    JobState::Cancelled.as_str(),
                    JobState::Interrupted.as_str()
                ],
            )
        })?;
        if changed == 0 {
            return Err(self.inner.not_in_state(id, "retried"));
        }
        self.inner.wake_worker();
        self.inner.publish();
        Ok(())
    }

    pub fn snapshot(&self) -> Result<JobsSnapshot, AppError> {
        self.inner.snapshot()
    }

    /// The id of a queued or running job of `kind` for `subject`, if there is one.
    pub fn find_active(&self, kind: &str, subject: &str) -> Result<Option<u32>, AppError> {
        self.active_jobs().find_active(kind, subject)
    }

    /// A handle that looks up queued and running jobs, for the library's lock on files in a job
    /// (ta09 B2). It holds only the database: the job kinds hold the library, so the manager
    /// itself in the library would make a cycle.
    pub fn active_jobs(&self) -> ActiveJobs {
        ActiveJobs {
            db: Arc::clone(&self.inner.db),
        }
    }

    /// The id of a queued or running job of one of `kinds` on `track` of `subject`, if there is
    /// one (D74: a subtitle is not processed twice at the same time).
    pub fn find_active_on_track(
        &self,
        kinds: &[&str],
        subject: &str,
        track: u32,
    ) -> Result<Option<u32>, AppError> {
        let snapshot = self.inner.snapshot()?;
        Ok(snapshot
            .jobs
            .iter()
            .find(|job| {
                kinds.contains(&job.kind.as_str())
                    && job.subject.as_deref() == Some(subject)
                    && job.track == Some(track)
                    && matches!(job.state, JobState::Queued | JobState::Running)
            })
            .map(|job| job.id))
    }

    /// The stored parameters of job `id`; `None` when there is no such job.
    pub fn params(&self, id: u32) -> Result<Option<serde_json::Value>, AppError> {
        let stored: Option<String> = self.inner.db.read(|c| {
            c.query_row("SELECT params FROM jobs WHERE id = ?1", [id], |r| r.get(0))
                .optional()
        })?;
        stored.as_deref().map(parse_params).transpose()
    }

    /// Another queued or running job that does the same as job `id`: the same kind, subject, track
    /// and parameters.
    pub fn find_same_active(&self, id: u32) -> Result<Option<u32>, AppError> {
        self.inner.db.read(|c| {
            c.query_row(
                "SELECT same.id FROM jobs AS same JOIN jobs AS job ON job.id = ?1
                 WHERE same.id != job.id AND same.kind = job.kind AND same.params = job.params
                   AND same.subject IS job.subject AND same.track IS job.track
                   AND same.state IN (?2, ?3)
                 ORDER BY same.id LIMIT 1",
                params![id, JobState::Queued.as_str(), JobState::Running.as_str()],
                |r| r.get(0),
            )
            .optional()
        })
    }

    /// Stops the workers after their running jobs (if any) have ended, and waits for them.
    pub fn shutdown(&self) {
        {
            let mut worker = self.inner.lock_worker();
            worker.shutdown = true;
        }
        self.inner.wake.notify_all();
        let handles =
            std::mem::take(&mut *self.workers.lock().unwrap_or_else(PoisonError::into_inner));
        for handle in handles {
            // The worker catches panics of jobs; a panic here would be a bug in the loop itself.
            let _ = handle.join();
        }
    }
}

/// Looks up queued and running jobs (see [`JobManager::active_jobs`]).
#[derive(Clone)]
pub struct ActiveJobs {
    db: Arc<Db>,
}

impl std::fmt::Debug for ActiveJobs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ActiveJobs")
    }
}

impl ActiveJobs {
    /// The id of a queued or running job of `kind` for `subject`, if there is one.
    pub fn find_active(&self, kind: &str, subject: &str) -> Result<Option<u32>, AppError> {
        self.db.read(|c| {
            c.query_row(
                "SELECT id FROM jobs WHERE kind = ?1 AND subject = ?2 AND state IN (?3, ?4)
                 ORDER BY id LIMIT 1",
                params![
                    kind,
                    subject,
                    JobState::Queued.as_str(),
                    JobState::Running.as_str()
                ],
                |r| r.get(0),
            )
            .optional()
        })
    }
}

impl Inner {
    fn lock_worker(&self) -> MutexGuard<'_, WorkerState> {
        self.worker.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Tells both workers to look again: after a new or retried job, and after a job ended,
    /// since that may let the other worker go on (same file, exclusive job).
    fn wake_worker(&self) {
        self.lock_worker().pending = [true; 2];
        self.wake.notify_all();
    }

    fn snapshot(&self) -> Result<JobsSnapshot, AppError> {
        let jobs = self.db.read(|c| {
            let mut statement = c.prepare(
                "SELECT id, kind, title, state, progress, message, error, attempts, created_at,
                        updated_at, subject, track, outcome
                 FROM jobs ORDER BY id DESC",
            )?;
            statement
                .query_map([], job_from_row)?
                .collect::<rusqlite::Result<Vec<_>>>()
        })?;
        Ok(JobsSnapshot { jobs })
    }

    /// Sends the current snapshot. A failed read is only printed: the next change sends again.
    fn publish(&self) {
        match self.snapshot() {
            Ok(snapshot) => (self.notify)(snapshot),
            // No log file yet (comes with the logging setting); stderr shows it in development.
            Err(e) => log::error!("Reading the jobs failed: {e}"),
        }
    }

    fn not_in_state(&self, id: u32, action: &str) -> AppError {
        let state: Result<Option<String>, AppError> = self.db.read(|c| {
            c.query_row("SELECT state FROM jobs WHERE id = ?1", [id], |r| r.get(0))
                .optional()
        });
        match state {
            Ok(None) => AppError::InvalidState(format!("Job {id} does not exist.")),
            Ok(Some(state)) => {
                AppError::InvalidState(format!("Job {id} cannot be {action}: it is {state}."))
            }
            Err(e) => e,
        }
    }

    fn recover_interrupted(&self) -> Result<(), AppError> {
        let running: Vec<(u32, String, String)> = self.db.read(|c| {
            let mut statement =
                c.prepare("SELECT id, kind, params FROM jobs WHERE state = ?1 ORDER BY id")?;
            statement
                .query_map([JobState::Running.as_str()], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                })?
                .collect()
        })?;

        for (id, kind, params) in running {
            let recovered = match (self.kinds.get(kind.as_str()), parse_params(&params)) {
                (Some(kind), Ok(params)) => {
                    catch_unwind(AssertUnwindSafe(|| kind.recover(&params))).unwrap_or_else(|_| {
                        Err(AppError::Internal(
                            "Cleaning up after the interruption stopped unexpectedly.".to_owned(),
                        ))
                    })
                }
                (Some(_), Err(e)) => Err(e),
                // Unknown kind (e.g. from a newer app): nothing to clean up here.
                (None, _) => Ok(()),
            };
            let error = recovered.err().map(|e| e.to_string());
            self.db.write(|t| {
                t.execute(
                    "UPDATE jobs SET state = ?2, message = ?3, error = ?4, updated_at = ?5
                     WHERE id = ?1",
                    params![
                        id,
                        JobState::Interrupted.as_str(),
                        "Muxo was closed while this job was running.",
                        error,
                        now_ms()
                    ],
                )
            })?;
        }
        Ok(())
    }

    /// Removes the ended jobs older than the newest [`KEEP_JOBS`]; returns how many. Queued jobs
    /// stay. So does a failed or interrupted job that is the newest of its subject: the window
    /// shows it with the file or tool, with "Retry" (D36).
    ///
    /// Only old jobs go, never a newer one while an older job of the same subject stays: the
    /// window takes the newest job of a subject as its state.
    fn remove_old_jobs(&self) -> Result<usize, AppError> {
        let keep = i64::try_from(KEEP_JOBS).unwrap_or(i64::MAX);
        self.db.write(|t| {
            t.execute(
                // A failed job followed by an old success goes with it; the test of the start
                // checks that no stale "failed" stays behind.
                "DELETE FROM jobs
                 WHERE id < (SELECT id FROM jobs ORDER BY id DESC LIMIT 1 OFFSET ?1)
                   AND state IN (?2, ?3, ?4, ?5)
                   AND NOT (
                       state IN (?3, ?5)
                       AND subject IS NOT NULL
                       AND NOT EXISTS (
                           SELECT 1 FROM jobs AS newer
                           WHERE newer.subject = jobs.subject AND newer.track IS jobs.track
                             AND newer.id > jobs.id
                       )
                   )",
                params![
                    keep - 1,
                    JobState::Succeeded.as_str(),
                    JobState::Failed.as_str(),
                    JobState::Cancelled.as_str(),
                    JobState::Interrupted.as_str()
                ],
            )
        })
    }

    /// The loop of worker `index` (see [`WORKERS`]).
    fn work(&self, index: usize) {
        loop {
            {
                let mut worker = self.lock_worker();
                while !worker.pending[index] && !worker.shutdown {
                    worker = self
                        .wake
                        .wait(worker)
                        .unwrap_or_else(PoisonError::into_inner);
                }
                if worker.shutdown {
                    return;
                }
                worker.pending[index] = false;
            }
            loop {
                match self.claim_next(index) {
                    Ok(Some(job)) => self.run(job, index),
                    Ok(None) => break,
                    Err(e) => {
                        // Retried on the next wake (new job, retry); the job stays queued.
                        log::error!("Starting the next job failed: {e}");
                        break;
                    }
                }
                if self.lock_worker().shutdown {
                    return;
                }
            }
        }
    }

    /// The lane of a stored kind; an unknown kind (e.g. from a newer app) runs in the other lane,
    /// where it fails with its reason.
    fn lane_of(&self, kind: &str) -> Lane {
        self.kinds.get(kind).map_or(Lane::Other, |k| k.lane())
    }

    /// Switches the job worker `index` may run next to running and registers it there: the
    /// oldest queued job of its lane, unless an older job of the same file waits or any job of it
    /// runs in the other lane (the order of a file's jobs stays as it was added; a retried job keeps
    /// its old number, so a younger one may run already, D230), or an exclusive job comes first. An exclusive job starts only while nothing runs and nothing older waits, and what
    /// was added after it waits for it. The worker lock is held, so the two never claim at once.
    fn claim_next(&self, index: usize) -> Result<Option<Claimed>, AppError> {
        let mut worker = self.lock_worker();
        let own = WORKERS[index];
        let anything_running = worker.running.iter().any(Option::is_some);
        if worker
            .running
            .iter()
            .flatten()
            .any(|r| r.lane == Lane::Exclusive)
        {
            return Ok(None);
        }
        let claimed = self.db.write(|t| {
            let active: Vec<(u32, String, Option<String>, String, String)> = {
                let mut statement = t.prepare(
                    "SELECT id, kind, subject, state, params FROM jobs
                     WHERE state IN (?1, ?2) ORDER BY id",
                )?;
                statement
                    .query_map(
                        [JobState::Queued.as_str(), JobState::Running.as_str()],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                    )?
                    .collect::<rusqlite::Result<_>>()?
            };
            let queued = JobState::Queued.as_str();
            let mut next = None;
            for (position, (id, kind, subject, state, params)) in active.iter().enumerate() {
                if state != queued {
                    continue;
                }
                let lane = self.lane_of(kind);
                if lane == Lane::Exclusive {
                    let older_waits = active[..position].iter().any(|job| job.3 == queued);
                    if !anything_running && !older_waits {
                        next = Some((*id, kind.clone(), params.clone(), lane));
                    }
                    // Either way nothing after it may start before it.
                    break;
                }
                if lane != own {
                    continue;
                }
                let file_waits = subject.as_ref().is_some_and(|subject| {
                    active.iter().enumerate().any(|(other, job)| {
                        job.2.as_ref() == Some(subject)
                            && self.lane_of(&job.1) != lane
                            && (other < position || job.3 != queued)
                    })
                });
                if file_waits {
                    continue;
                }
                next = Some((*id, kind.clone(), params.clone(), lane));
                break;
            }
            if let Some((id, _, _, _)) = &next {
                t.execute(
                    "UPDATE jobs SET state = ?2, attempts = attempts + 1, progress = NULL,
                     message = NULL, error = NULL, outcome = NULL, updated_at = ?3 WHERE id = ?1",
                    params![id, JobState::Running.as_str(), now_ms()],
                )?;
            }
            Ok(next)
        })?;
        let claimed = claimed.map(|(id, kind, params, lane)| Claimed {
            id,
            kind,
            params,
            lane,
            cancel: Arc::new(AtomicBool::new(false)),
        });
        worker.running[index] = claimed.as_ref().map(|c| Running {
            id: c.id,
            kind: c.kind.clone(),
            lane: c.lane,
            cancel: Arc::clone(&c.cancel),
        });
        drop(worker);
        if claimed.is_some() {
            self.publish();
        }
        Ok(claimed)
    }

    fn run(&self, job: Claimed, index: usize) {
        log::info!("Job {} ({}) started", job.id, job.kind);
        let context = JobContext {
            id: job.id,
            cancel: &job.cancel,
            inner: self,
            result: Mutex::new(None),
        };
        let result = match (self.kinds.get(job.kind.as_str()), parse_params(&job.params)) {
            (None, _) => Err(AppError::Internal(format!(
                "Unknown job kind {}; it may come from a newer Muxo.",
                job.kind
            ))),
            (Some(_), Err(e)) => Err(e),
            (Some(kind), Ok(params)) => {
                catch_unwind(AssertUnwindSafe(|| kind.run(&params, &context))).unwrap_or_else(
                    |_| {
                        Err(AppError::Internal(
                            "The job stopped unexpectedly.".to_owned(),
                        ))
                    },
                )
            }
        };

        let cancelled = job.cancel.load(Ordering::Relaxed);
        let finished = context
            .result
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        let (state, progress, message, error, outcome) = match result {
            Ok(()) => {
                let (message, outcome) = finished.unwrap_or_else(|| ("Done.".to_owned(), None));
                (
                    JobState::Succeeded,
                    Some(1.0),
                    Some(message),
                    None,
                    outcome.as_ref().and_then(|o| outcome_json(job.id, o)),
                )
            }
            Err(_) if cancelled => (
                JobState::Cancelled,
                None,
                Some("Cancelled.".to_owned()),
                None,
                None,
            ),
            Err(AppError::Cancelled(_)) => (
                JobState::Cancelled,
                None,
                Some("Cancelled.".to_owned()),
                None,
                None,
            ),
            Err(e) => (JobState::Failed, None, None, Some(e.to_string()), None),
        };
        match &error {
            Some(error) => log::warn!("Job {} ({}) failed: {error}", job.id, job.kind),
            None => log::info!("Job {} ({}) {}", job.id, job.kind, state.as_str()),
        }

        let mut worker = self.lock_worker();
        let stored = self.db.write(|t| {
            // Keep the last progress when the job did not succeed.
            t.execute(
                "UPDATE jobs SET state = ?2, progress = COALESCE(?3, progress), message = ?4,
                 error = ?5, outcome = ?6, updated_at = ?7 WHERE id = ?1",
                params![
                    job.id,
                    state.as_str(),
                    progress,
                    message,
                    error,
                    outcome,
                    now_ms()
                ],
            )
        });
        worker.running[index] = None;
        drop(worker);
        if let Err(e) = stored {
            // The job stays "running" in the database and becomes "interrupted" on the next start.
            log::error!("Storing the result of job {} failed: {e}", job.id);
        }
        // The other worker may wait for this job (same file, exclusive job).
        self.wake_worker();
        self.publish();
    }
}

fn parse_params(params: &str) -> Result<serde_json::Value, AppError> {
    serde_json::from_str(params)
        .map_err(|e| AppError::Internal(format!("The stored job parameters are invalid: {e}.")))
}

/// The outcome as stored; `None` (logged) in the unlikely case it cannot be written as JSON, so
/// the job still ends as succeeded with its message.
fn outcome_json(id: u32, outcome: &JobOutcome) -> Option<String> {
    serde_json::to_string(outcome)
        .inspect_err(|e| log::error!("Storing the outcome of job {id} failed: {e}"))
        .ok()
}

/// The stored outcome; one that cannot be read (e.g. written by a newer Muxo) is logged and
/// left out, so the job list still loads.
fn outcome_from(id: u32, stored: Option<String>) -> Option<JobOutcome> {
    let stored = stored?;
    serde_json::from_str(&stored)
        .inspect_err(|e| log::warn!("The outcome of job {id} cannot be read ({e}): {stored}"))
        .ok()
}

fn job_from_row(row: &Row<'_>) -> rusqlite::Result<Job> {
    let state: String = row.get(3)?;
    let state = JobState::parse(&state).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            3,
            SqlType::Text,
            format!("unknown job state {state}").into(),
        )
    })?;
    let created_at: i64 = row.get(8)?;
    let updated_at: i64 = row.get(9)?;
    let id: u32 = row.get(0)?;
    Ok(Job {
        id,
        kind: row.get(1)?,
        title: row.get(2)?,
        subject: row.get(10)?,
        track: row.get(11)?,
        state,
        progress: row.get(4)?,
        message: row.get(5)?,
        error: row.get(6)?,
        outcome: outcome_from(id, row.get(12)?),
        attempts: row.get(7)?,
        created_at: created_at as f64,
        updated_at: updated_at as f64,
    })
}

/// Milliseconds since 1970-01-01 UTC.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_state_round_trips_through_its_stored_name() {
        for state in [
            JobState::Queued,
            JobState::Running,
            JobState::Succeeded,
            JobState::Failed,
            JobState::Cancelled,
            JobState::Interrupted,
        ] {
            assert_eq!(JobState::parse(state.as_str()), Some(state));
        }
        assert_eq!(JobState::parse("paused"), None);
    }
}
