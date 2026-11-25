//! Where the files stand with being written, made once from the jobs and the file list (D83): the
//! remux or Quick-Edit of each file, the files "Remux N ready" and Quick-Edit take, the remux
//! batch running now and how many jobs write files. The window shows this and decides none of it.

use std::collections::HashMap;

use serde::Serialize;
use specta::Type;

use crate::jobs::{Job, JobState};
use crate::library::{FileStatus, LibraryFile, Remuxed};
use crate::{quick_edit, remux};

/// Which job writes a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum WriteKind {
    Remux,
    QuickEdit,
}

impl WriteKind {
    fn of(job: &Job) -> Option<WriteKind> {
        if job.kind == remux::JOB_KIND {
            Some(WriteKind::Remux)
        } else if job.kind == quick_edit::JOB_KIND {
            Some(WriteKind::QuickEdit)
        } else {
            None
        }
    }
}

/// Where one file stands with its remux or Quick-Edit (D27, D28).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(
    tag = "state",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum FileWork {
    /// Queued: its tracks are locked.
    Waiting { job: u32, kind: WriteKind },
    /// Being written: its tracks are locked.
    Running {
        job: u32,
        kind: WriteKind,
        /// 0.0 to 1.0, when known.
        progress: Option<f64>,
        message: Option<String>,
    },
    /// The last try failed or was interrupted, and the file is not done.
    Failed {
        job: u32,
        kind: WriteKind,
        interrupted: bool,
        error: Option<String>,
    },
    /// Written and not changed since. `record` is the file list's (D27); `None` for a file no
    /// longer listed, which counts as done while its last successful job is kept (D55).
    Done {
        in_place: bool,
        record: Option<Remuxed>,
    },
}

impl FileWork {
    /// Waits for or is in a remux or Quick-Edit: its tracks cannot change now (Inventar 3.10).
    pub fn is_locked(&self) -> bool {
        matches!(self, FileWork::Waiting { .. } | FileWork::Running { .. })
    }
}

/// One file with where it stands; files with nothing to tell are left out.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WorkFile {
    pub path: String,
    pub work: FileWork,
}

/// The remux jobs that run now as one batch: those added since the oldest queued or running one.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RemuxBatch {
    /// Jobs of the batch that ended (succeeded, failed, cancelled).
    pub ended: u32,
    pub total: u32,
    /// 0.0 to 1.0: the ended jobs plus the share of the running one.
    pub progress: f64,
    /// The running job and what it does now.
    pub running: Option<u32>,
    pub running_message: Option<String>,
    /// The queued and running jobs, for "Cancel all"; newest first.
    pub active: Vec<u32>,
    /// Every job of the batch, to tell what it did once it ended (ta_01); newest first.
    pub ids: Vec<u32>,
}

/// Everything about writing files the window shows (D83).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WorkView {
    pub files: Vec<WorkFile>,
    /// The files "Remux N ready" takes, in list order ([`remux::ready_for_remux`]).
    pub ready: Vec<String>,
    /// The files Quick-Edit can write now, in list order.
    pub quick_editable: Vec<String>,
    pub batch: Option<RemuxBatch>,
    /// Remux and Quick-Edit jobs that wait or run: they write files (asked before a suspend, D51).
    pub writing: u32,
}

fn is_active(job: &Job) -> bool {
    matches!(job.state, JobState::Queued | JobState::Running)
}

/// The view of `files` (the list) and `jobs` (any order).
pub fn work_view(jobs: &[Job], files: &[LibraryFile]) -> WorkView {
    // The newest remux or Quick-Edit job of each file: the two exclude each other, so the newest
    // says where the file stands. Busy: any of them waits or runs (as `remux::busy_reason`).
    let mut latest: HashMap<&str, (&Job, WriteKind)> = HashMap::new();
    let mut busy: HashMap<&str, bool> = HashMap::new();
    for job in jobs {
        let (Some(kind), Some(subject)) = (WriteKind::of(job), job.subject.as_deref()) else {
            continue;
        };
        if is_active(job) {
            busy.insert(subject, true);
        }
        match latest.get(subject) {
            Some((newer, _)) if newer.id > job.id => {}
            _ => {
                latest.insert(subject, (job, kind));
            }
        }
    }
    let is_busy = |path: &str| busy.get(path).copied().unwrap_or(false);

    let mut view = WorkView::default();
    for file in files {
        if let Some(work) = file_work(
            latest.get(file.path.as_str()).copied(),
            file.remuxed.as_ref(),
        ) {
            view.files.push(WorkFile {
                path: file.path.clone(),
                work,
            });
        }
        let busy = is_busy(&file.path);
        if remux::ready_for_remux(file, busy) {
            view.ready.push(file.path.clone());
        }
        if quick_editable(file, busy) {
            view.quick_editable.push(file.path.clone());
        }
    }
    // Files taken out of the list ("Clear done") stay done while their last job is kept.
    let listed: std::collections::HashSet<&str> = files.iter().map(|f| f.path.as_str()).collect();
    let mut gone: Vec<(&str, &Job, WriteKind)> = latest
        .iter()
        .filter(|(path, (job, _))| !listed.contains(*path) && job.state == JobState::Succeeded)
        .map(|(path, (job, kind))| (*path, *job, *kind))
        .collect();
    gone.sort_by_key(|(_, job, _)| std::cmp::Reverse(job.id));
    for (path, _, kind) in gone {
        view.files.push(WorkFile {
            path: path.to_owned(),
            work: FileWork::Done {
                in_place: kind == WriteKind::QuickEdit,
                record: None,
            },
        });
    }

    view.batch = remux_batch(jobs);
    view.writing = u32::try_from(
        jobs.iter()
            .filter(|job| WriteKind::of(job).is_some() && is_active(job))
            .count(),
    )
    .unwrap_or(u32::MAX);
    view
}

/// A queued or running job wins; then the record of a finished remux; then a failed or
/// interrupted last try. A cancelled try, or a success followed by a change by hand (the record
/// is gone), tells nothing.
fn file_work(latest: Option<(&Job, WriteKind)>, record: Option<&Remuxed>) -> Option<FileWork> {
    if let Some((job, kind)) = latest {
        match job.state {
            JobState::Queued => return Some(FileWork::Waiting { job: job.id, kind }),
            JobState::Running => {
                return Some(FileWork::Running {
                    job: job.id,
                    kind,
                    progress: job.progress,
                    message: job.message.clone(),
                });
            }
            _ => {}
        }
    }
    if let Some(record) = record {
        return Some(FileWork::Done {
            in_place: record.in_place,
            record: Some(record.clone()),
        });
    }
    let (job, kind) = latest?;
    matches!(job.state, JobState::Failed | JobState::Interrupted).then(|| FileWork::Failed {
        job: job.id,
        kind,
        interrupted: job.state == JobState::Interrupted,
        error: job.error.clone(),
    })
}

/// Quick-Edit can write the file now: analysed, the proposal allows it (D28), not busy.
fn quick_editable(file: &LibraryFile, busy: bool) -> bool {
    !busy
        && matches!(&file.status, FileStatus::Ready { proposal, .. } if proposal.quick_edit.blocker.is_none())
}

/// The remux batch running now; `None` when no remux waits or runs.
fn remux_batch(jobs: &[Job]) -> Option<RemuxBatch> {
    let mut remuxes: Vec<&Job> = jobs.iter().filter(|j| j.kind == remux::JOB_KIND).collect();
    remuxes.sort_by_key(|job| std::cmp::Reverse(job.id));
    let since = remuxes
        .iter()
        .filter(|job| is_active(job))
        .map(|job| job.created_at)
        .reduce(f64::min)?;
    let batch: Vec<&Job> = remuxes
        .into_iter()
        .filter(|job| job.created_at >= since)
        .collect();
    let active: Vec<u32> = batch
        .iter()
        .filter(|job| is_active(job))
        .map(|job| job.id)
        .collect();
    let running = batch.iter().find(|job| job.state == JobState::Running);
    let total = batch.len();
    let ended = total - active.len();
    let share = running.and_then(|job| job.progress).unwrap_or(0.0);
    Some(RemuxBatch {
        ended: u32::try_from(ended).unwrap_or(u32::MAX),
        total: u32::try_from(total).unwrap_or(u32::MAX),
        progress: (ended as f64 + share) / total as f64,
        running: running.map(|job| job.id),
        running_message: running.and_then(|job| job.message.clone()),
        active,
        ids: batch.iter().map(|job| job.id).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edits::FileEdits;
    use crate::proposal::{Proposal, QuickEdit, QuickEditBlocker};

    fn job(id: u32, subject: &str, state: JobState) -> Job {
        Job {
            id,
            kind: remux::JOB_KIND.to_owned(),
            title: format!("Remux {subject}"),
            subject: Some(subject.to_owned()),
            track: None,
            state,
            progress: None,
            message: None,
            error: None,
            outcome: None,
            attempts: 1,
            created_at: f64::from(id),
            updated_at: f64::from(id),
        }
    }

    fn quick(id: u32, subject: &str, state: JobState) -> Job {
        Job {
            kind: quick_edit::JOB_KIND.to_owned(),
            ..job(id, subject, state)
        }
    }

    fn file(path: &str, remuxed: Option<Remuxed>) -> LibraryFile {
        LibraryFile {
            path: path.to_owned(),
            name: path.to_owned(),
            status: FileStatus::Pending,
            series: None,
            original_language: None,
            series_language: None,
            edits: FileEdits::default(),
            notice: None,
            remuxed,
            tmdb: None,
            series_tmdb: None,
            title: crate::title::TitleYear {
                title: path.to_owned(),
                year: None,
            },
            size: None,
            external: Vec::new(),
        }
    }

    fn ready(path: &str, blocker: Option<QuickEditBlocker>) -> LibraryFile {
        LibraryFile {
            status: FileStatus::Ready {
                tracks: Vec::new(),
                proposal: Proposal {
                    profile: None,
                    profile_index: None,
                    profile_reason: String::new(),
                    original_language: None,
                    original_language_reason: String::new(),
                    edit_count: 0,
                    warnings: Vec::new(),
                    unknown_languages: Vec::new(),
                    quick_edit: QuickEdit {
                        changed: u32::from(blocker.is_none()),
                        blocker,
                    },
                    tracks: Vec::new(),
                },
            },
            ..file(path, None)
        }
    }

    fn done() -> Remuxed {
        Remuxed {
            output: "out/a.mkv".to_owned(),
            at_ms: 1,
            warnings: None,
            in_place: false,
        }
    }

    fn work_of(view: &WorkView, path: &str) -> Option<FileWork> {
        view.files
            .iter()
            .find(|f| f.path == path)
            .map(|f| f.work.clone())
    }

    fn state(jobs: &[Job], file: LibraryFile) -> Option<FileWork> {
        let path = file.path.clone();
        work_of(&work_view(jobs, &[file]), &path)
    }

    #[test]
    fn the_newest_write_job_of_a_file_counts() {
        let mut analysis = job(9, "a", JobState::Running);
        analysis.kind = crate::analysis::JOB_KIND.to_owned();
        let jobs = [
            analysis,
            job(3, "a", JobState::Running),
            job(2, "b", JobState::Failed),
            job(1, "a", JobState::Succeeded),
        ];
        let view = work_view(&jobs, &[file("a", None), file("b", None)]);
        assert!(matches!(
            work_of(&view, "a"),
            Some(FileWork::Running { job: 3, .. })
        ));
        assert!(matches!(
            work_of(&view, "b"),
            Some(FileWork::Failed { job: 2, .. })
        ));
        // A Quick-Edit is a write too, and the newer one wins.
        let jobs = [
            quick(2, "a", JobState::Running),
            job(1, "a", JobState::Succeeded),
        ];
        assert!(matches!(
            state(&jobs, file("a", None)),
            Some(FileWork::Running {
                kind: WriteKind::QuickEdit,
                ..
            })
        ));
    }

    #[test]
    fn an_active_job_comes_first_then_the_record_then_a_failure() {
        let waiting = state(&[job(1, "a", JobState::Queued)], file("a", Some(done())));
        assert!(matches!(waiting, Some(FileWork::Waiting { .. })));
        assert!(waiting.unwrap().is_locked());
        let running = state(&[job(1, "a", JobState::Running)], file("a", Some(done())));
        assert!(matches!(running, Some(FileWork::Running { .. })));
        assert!(matches!(
            state(&[job(1, "a", JobState::Succeeded)], file("a", Some(done()))),
            Some(FileWork::Done {
                in_place: false,
                record: Some(_)
            })
        ));
        assert!(matches!(
            state(&[job(1, "a", JobState::Failed)], file("a", None)),
            Some(FileWork::Failed {
                interrupted: false,
                ..
            })
        ));
        assert!(matches!(
            state(&[job(1, "a", JobState::Interrupted)], file("a", None)),
            Some(FileWork::Failed {
                interrupted: true,
                ..
            })
        ));
        assert_eq!(
            state(&[job(1, "a", JobState::Cancelled)], file("a", None)),
            None
        );
        // Remuxed, then changed by hand: the record is gone and the old job no longer counts.
        assert_eq!(
            state(&[job(1, "a", JobState::Succeeded)], file("a", None)),
            None
        );
        // Done stays done without a job (kept records after the jobs were tidied, D36).
        let kept = state(&[], file("a", Some(done()))).unwrap();
        assert!(!kept.is_locked());
    }

    #[test]
    fn a_file_out_of_the_list_stays_done_by_its_last_job() {
        let jobs = [
            quick(3, "gone-quick", JobState::Succeeded),
            job(2, "gone", JobState::Succeeded),
            job(1, "gone-failed", JobState::Failed),
        ];
        let view = work_view(&jobs, &[]);
        assert_eq!(
            work_of(&view, "gone"),
            Some(FileWork::Done {
                in_place: false,
                record: None
            })
        );
        assert_eq!(
            work_of(&view, "gone-quick"),
            Some(FileWork::Done {
                in_place: true,
                record: None
            })
        );
        assert_eq!(work_of(&view, "gone-failed"), None);
    }

    #[test]
    fn the_batch_counts_the_jobs_since_the_oldest_active_one() {
        let mut running = job(4, "b", JobState::Running);
        running.progress = Some(0.5);
        running.message = Some("Remuxing b… 50 %".to_owned());
        let jobs = [
            job(5, "c", JobState::Queued),
            running,
            job(3, "a", JobState::Succeeded),
            job(1, "old", JobState::Succeeded),
        ];
        // Job 3 ended inside the batch only if it was added after the oldest active job (4).
        let batch = work_view(&jobs, &[]).batch.unwrap();
        assert_eq!(batch.total, 2);
        assert_eq!(batch.ended, 0);
        assert!((batch.progress - 0.25).abs() < 1e-9);
        assert_eq!(batch.running, Some(4));
        assert_eq!(batch.running_message.as_deref(), Some("Remuxing b… 50 %"));
        assert_eq!(batch.active, vec![5, 4]);
        assert_eq!(batch.ids, vec![5, 4]);

        let mut earlier = job(5, "c", JobState::Succeeded);
        earlier.created_at = 6.0;
        let mut now = job(6, "d", JobState::Running);
        now.progress = Some(0.0);
        let later = work_view(&[now, earlier], &[]).batch.unwrap();
        assert_eq!(later.total, 2);
        assert_eq!(later.ended, 1);
        assert_eq!(
            work_view(&[job(1, "a", JobState::Succeeded)], &[]).batch,
            None
        );
        // A Quick-Edit is no part of a remux batch.
        assert_eq!(
            work_view(&[quick(1, "a", JobState::Running)], &[]).batch,
            None
        );
    }

    #[test]
    fn ready_and_quick_editable_leave_out_busy_and_done_files() {
        let files = [
            ready("a", None),
            ready("b", Some(QuickEditBlocker::Removed)),
            ready("c", None),
            file("d", None),
            LibraryFile {
                remuxed: Some(done()),
                ..ready("e", None)
            },
        ];
        let jobs = [quick(3, "c", JobState::Queued)];
        let view = work_view(&jobs, &files);
        // Not "c" (busy), "d" (not analysed) or "e" (done).
        assert_eq!(view.ready, vec!["a", "b"]);
        // Not "b" (the proposal removes tracks) or "c"; a done file can still be edited in place.
        assert_eq!(view.quick_editable, vec!["a", "e"]);
    }

    #[test]
    fn writing_counts_queued_and_running_writes_only() {
        let mut analysis = job(4, "/d.mkv", JobState::Running);
        analysis.kind = crate::analysis::JOB_KIND.to_owned();
        let jobs = [
            job(1, "/a.mkv", JobState::Running),
            quick(2, "/b.mkv", JobState::Queued),
            job(3, "/c.mkv", JobState::Succeeded),
            analysis,
        ];
        assert_eq!(work_view(&jobs, &[]).writing, 2);
        assert_eq!(work_view(&[], &[]).writing, 0);
    }
}
