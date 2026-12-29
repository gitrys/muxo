//! What runs and where the files stand, made once from the jobs and the file list (D83, D84): the
//! remux or Quick-Edit of each file, what each file allows now, the files "Remux N ready" takes,
//! the remux batch, the other work running or stopped, and the tool installations. The window
//! shows this and decides none of it.

use std::collections::HashMap;

use serde::Serialize;
use specta::Type;

use crate::jobs::{Job, JobState};
use crate::library::{FileStatus, LibraryFile, Remuxed};
use crate::proposal::QuickEditBlocker;
use crate::{
    analysis, audio_align, audio_merge, extract, python_env, quick_edit, remux, sound,
    subtitle_process, sync, tmdb, tool_install,
};

/// Which job writes a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum WriteKind {
    Remux,
    QuickEdit,
    /// An audio track added to the file, its reference (D141); locks it only while it waits or
    /// runs, as `remux::busy_reason` does.
    AudioMerge,
}

impl WriteKind {
    fn of(job: &Job) -> Option<WriteKind> {
        if job.kind == remux::JOB_KIND {
            Some(WriteKind::Remux)
        } else if job.kind == quick_edit::JOB_KIND {
            Some(WriteKind::QuickEdit)
        } else if job.kind == audio_merge::JOB_KIND {
            Some(WriteKind::AudioMerge)
        } else {
            None
        }
    }

    /// A finished job of this kind tells where the file stands (done, failed). An added audio
    /// track does not: the file is not "done" by it, and its failure shows in Audio sync.
    fn tells_the_end(self) -> bool {
        !matches!(self, WriteKind::AudioMerge)
    }
}

/// The jobs that write the user's files, asked about before a server is put to sleep (D51
/// addendum): remux and Quick-Edit, the audio merge (D141) and the subtitle export (D65).
const WRITING_KINDS: [&str; 4] = [
    remux::JOB_KIND,
    quick_edit::JOB_KIND,
    audio_merge::JOB_KIND,
    extract::JOB_KIND,
];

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
    /// Waits for or is in a remux, Quick-Edit or audio merge: its tracks cannot change now
    /// (Inventar 3.10).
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

/// The remux jobs that run now as one batch: those added since it began (see `remux_batch`).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RemuxBatch {
    /// Jobs of the batch that ended (succeeded, failed, cancelled).
    pub ended: u32,
    pub total: u32,
    /// 0.0 to 1.0: the ended jobs plus the share of the running one, each weighed by the size of
    /// its file (see `remux_batch`).
    pub progress: f64,
    /// The running job and what it does now.
    pub running: Option<u32>,
    pub running_message: Option<String>,
    /// The queued and running jobs, for "Cancel all"; newest first.
    pub active: Vec<u32>,
    /// Every job of the batch, to tell what it did once it ended (ta_01); newest first.
    pub ids: Vec<u32>,
}

/// Why Quick-Edit cannot write a file now (D28).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "reason", rename_all = "camelCase")]
pub enum QuickEditRefusal {
    /// It waits for or is in a remux, Quick-Edit or audio merge.
    Busy,
    NotAnalysed,
    /// The proposal needs a remux, or changes nothing.
    Blocked {
        blocker: QuickEditBlocker,
    },
}

/// What a listed file allows now (D52, D84): the entries of its context menu and its buttons.
/// The commands check again when they run.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FileActions {
    pub remux: bool,
    pub reanalyse: bool,
    /// Has changes by hand to take back.
    pub revert: bool,
    pub add_subtitle: bool,
    pub reveal: bool,
    /// `None`: Quick-Edit can write it now.
    pub quick_edit: Option<QuickEditRefusal>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PathActions {
    pub path: String,
    pub actions: FileActions,
}

/// A kind of work shown running in the bottom bar (D38), besides the remux batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ActivityKind {
    Analysis,
    Tmdb,
    /// Subtitles saved as SRT (D65), all as one part.
    Subtitles,
    /// Subtitles synced to the audio (D68), all as one part.
    Sync,
    /// Subtitles processed in the Subtitles tab (D74), all as one part.
    SubtitleProcess,
    Silero,
    /// Audio tracks lined up (D141).
    AudioAlign,
    /// Audio tracks added to files (D141).
    AudioMerge,
    /// The sound of a pair prepared for hearing in Audio sync (D155).
    AudioSound,
}

/// One kind of work running now.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    pub kind: ActivityKind,
    /// Jobs of it that wait or run.
    pub count: u32,
    /// The job shown: the running one, else the newest waiting one.
    pub job: u32,
    pub queued: bool,
    pub title: String,
    pub message: Option<String>,
    /// 0.0 to 1.0, when known and worth showing.
    pub progress: Option<f64>,
    /// The jobs "Cancel" stops; newest first.
    pub cancel: Vec<u32>,
}

/// The newest analysis or TMDB lookup that stopped before its end.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StoppedWork {
    pub job: u32,
    pub state: JobState,
    pub error: Option<String>,
}

/// The newest installation or update of a tool package (D15, D67).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolJob {
    pub package: String,
    pub job: u32,
    pub title: String,
    pub state: JobState,
    pub progress: Option<f64>,
    pub message: Option<String>,
    pub error: Option<String>,
}

/// Everything about running work the window shows (D83, D84).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WorkView {
    pub files: Vec<WorkFile>,
    /// What each listed file allows now, in list order.
    pub actions: Vec<PathActions>,
    /// The files "Remux N ready" takes, in list order ([`remux::ready_for_remux`]).
    pub ready: Vec<String>,
    pub batch: Option<RemuxBatch>,
    /// Jobs that write the user's files and wait or run ([`WRITING_KINDS`]): asked before a
    /// suspend (D51).
    pub writing: u32,
    /// The other work running now, in the order the bottom bar shows it.
    pub activities: Vec<Activity>,
    /// The newest analysis waits or runs: pending files are being analysed.
    pub analysing: bool,
    /// The newest analysis stopped (cancelled, failed, interrupted) while files are left
    /// unanalysed; `pending` says how many.
    pub analysis_stopped: Option<StoppedWork>,
    pub pending: u32,
    /// The newest TMDB lookup failed or was interrupted (D29).
    pub tmdb_stopped: Option<StoppedWork>,
    pub tool_jobs: Vec<ToolJob>,
}

fn is_active(job: &Job) -> bool {
    matches!(job.state, JobState::Queued | JobState::Running)
}

/// The view of `files` (the list) and `jobs` (any order).
pub fn work_view(jobs: &[Job], files: &[LibraryFile]) -> WorkView {
    // The newest remux or Quick-Edit job of each file, or an audio merge while it waits or runs:
    // they exclude each other, so the newest says where the file stands. Busy: any of them waits
    // or runs (as `remux::busy_reason`).
    let mut latest: HashMap<&str, (&Job, WriteKind)> = HashMap::new();
    let mut busy: HashMap<&str, bool> = HashMap::new();
    for job in jobs {
        let (Some(kind), Some(subject)) = (WriteKind::of(job), job.subject.as_deref()) else {
            continue;
        };
        if is_active(job) {
            busy.insert(subject, true);
        } else if !kind.tells_the_end() {
            continue;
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
        view.actions.push(PathActions {
            path: file.path.clone(),
            actions: file_actions(file, busy),
        });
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

    view.batch = remux_batch(jobs, files);
    view.writing = u32::try_from(
        jobs.iter()
            .filter(|job| WRITING_KINDS.contains(&job.kind.as_str()) && is_active(job))
            .count(),
    )
    .unwrap_or(u32::MAX);
    add_other_work(&mut view, jobs, files);
    view
}

/// The newest job of `kind`, if any.
fn newest<'a>(jobs: &'a [Job], kind: &str) -> Option<&'a Job> {
    jobs.iter()
        .filter(|job| job.kind == kind)
        .max_by_key(|job| job.id)
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// One activity for the single newest job of `kind`, while it waits or runs.
fn single(jobs: &[Job], kind: &str, activity: ActivityKind) -> Option<Activity> {
    let job = newest(jobs, kind).filter(|job| is_active(job))?;
    Some(Activity {
        kind: activity,
        count: 1,
        job: job.id,
        queued: job.state == JobState::Queued,
        title: job.title.clone(),
        message: job.message.clone(),
        progress: job.progress,
        cancel: vec![job.id],
    })
}

/// One activity for every waiting or running job of `kind`, shown by the running one.
fn grouped(jobs: &[Job], kind: &str, activity: ActivityKind, progress: bool) -> Option<Activity> {
    let mut active: Vec<&Job> = jobs
        .iter()
        .filter(|job| job.kind == kind && is_active(job))
        .collect();
    active.sort_by_key(|job| std::cmp::Reverse(job.id));
    let shown = active
        .iter()
        .find(|job| job.state == JobState::Running)
        .or_else(|| active.first())?;
    Some(Activity {
        kind: activity,
        count: count(active.len()),
        job: shown.id,
        queued: shown.state == JobState::Queued,
        title: shown.title.clone(),
        message: shown.message.clone(),
        progress: if progress { shown.progress } else { None },
        cancel: active.iter().map(|job| job.id).collect(),
    })
}

fn stopped(job: &Job) -> StoppedWork {
    StoppedWork {
        job: job.id,
        state: job.state,
        error: job.error.clone(),
    }
}

/// The work besides writing files: what runs (D38), what stopped, the tool installations.
fn add_other_work(view: &mut WorkView, jobs: &[Job], files: &[LibraryFile]) {
    view.activities = [
        single(jobs, analysis::JOB_KIND, ActivityKind::Analysis),
        single(jobs, tmdb::JOB_KIND, ActivityKind::Tmdb),
        // Saving has no progress of its own worth showing (D65).
        grouped(jobs, extract::JOB_KIND, ActivityKind::Subtitles, false),
        grouped(jobs, sync::JOB_KIND, ActivityKind::Sync, true),
        grouped(
            jobs,
            subtitle_process::JOB_KIND,
            ActivityKind::SubtitleProcess,
            true,
        ),
        single(jobs, python_env::SILERO_JOB_KIND, ActivityKind::Silero),
        grouped(jobs, audio_align::JOB_KIND, ActivityKind::AudioAlign, true),
        grouped(jobs, audio_merge::JOB_KIND, ActivityKind::AudioMerge, true),
        grouped(jobs, sound::JOB_KIND, ActivityKind::AudioSound, true),
    ]
    .into_iter()
    .flatten()
    .collect();

    let analysis = newest(jobs, analysis::JOB_KIND);
    view.analysing = analysis.is_some_and(is_active);
    view.pending = count(
        files
            .iter()
            .filter(|f| matches!(f.status, FileStatus::Pending))
            .count(),
    );
    view.analysis_stopped = analysis
        .filter(|job| {
            matches!(
                job.state,
                JobState::Cancelled | JobState::Failed | JobState::Interrupted
            )
        })
        .filter(|_| view.pending > 0)
        .map(stopped);
    view.tmdb_stopped = newest(jobs, tmdb::JOB_KIND)
        .filter(|job| matches!(job.state, JobState::Failed | JobState::Interrupted))
        .map(stopped);

    let mut tools: HashMap<&str, &Job> = HashMap::new();
    for job in jobs.iter().filter(|job| job.kind == tool_install::JOB_KIND) {
        let Some(package) = job.subject.as_deref() else {
            continue;
        };
        match tools.get(package) {
            Some(newer) if newer.id > job.id => {}
            _ => {
                tools.insert(package, job);
            }
        }
    }
    let mut tool_jobs: Vec<ToolJob> = tools
        .into_iter()
        .map(|(package, job)| ToolJob {
            package: package.to_owned(),
            job: job.id,
            title: job.title.clone(),
            state: job.state,
            progress: job.progress,
            message: job.message.clone(),
            error: job.error.clone(),
        })
        .collect();
    tool_jobs.sort_by(|a, b| a.package.cmp(&b.package));
    view.tool_jobs = tool_jobs;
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

/// What `file` allows now (D52): nothing that changes it while it is `busy` with a remux,
/// Quick-Edit or audio merge; remux and revert need the analysis, re-analysis a finished one, a
/// missing file neither takes subtitles nor shows in its folder.
fn file_actions(file: &LibraryFile, busy: bool) -> FileActions {
    let ready = matches!(file.status, FileStatus::Ready { .. });
    let missing = matches!(file.status, FileStatus::Missing);
    let quick_edit = match &file.status {
        _ if busy => Some(QuickEditRefusal::Busy),
        FileStatus::Ready { proposal, .. } => proposal
            .quick_edit
            .blocker
            .map(|blocker| QuickEditRefusal::Blocked { blocker }),
        _ => Some(QuickEditRefusal::NotAnalysed),
    };
    FileActions {
        remux: ready && !busy,
        reanalyse: !matches!(file.status, FileStatus::Pending) && !busy,
        revert: !busy
            && matches!(&file.status, FileStatus::Ready { proposal, .. } if proposal.edit_count > 0),
        add_subtitle: !missing && !busy,
        reveal: !missing,
        quick_edit,
    }
}

/// What the taskbar button shows of the remux batch (D90, Inventar 6.8): its progress in whole
/// percent while one waits or runs, `None` to hide it. Quick-Edit and analysis show nothing
/// there, as in the old app.
pub fn taskbar_percent(batch: Option<&RemuxBatch>) -> Option<u64> {
    batch.map(|batch| (batch.progress.clamp(0.0, 1.0) * 100.0).round() as u64)
}

/// The remux batch running now; `None` when no remux waits or runs. It begins with the oldest
/// queued or running remux and reaches back over each remux that ended after it began: that one
/// ran alongside, so the batch began with it. Jobs are added one by one with their own times, so
/// without this a batch of 24 dropped each file once it was done ("1 of 23", D125 addendum). A
/// batch that ended before is no part of it. An ended job is not changed any more, so its
/// `updated_at` is when it ended.
///
/// The progress weighs each job by the size of its file in `files` (D125 addendum), so a small
/// file added to a large batch hardly moves it. A file without a known size (taken out of the
/// list) counts as the mean of the known ones; with none known, each job counts the same.
fn remux_batch(jobs: &[Job], files: &[LibraryFile]) -> Option<RemuxBatch> {
    let mut remuxes: Vec<&Job> = jobs.iter().filter(|j| j.kind == remux::JOB_KIND).collect();
    remuxes.sort_by_key(|job| std::cmp::Reverse(job.id));
    let mut since = remuxes
        .iter()
        .filter(|job| is_active(job))
        .map(|job| job.created_at)
        .reduce(f64::min)?;
    // `since` only goes back, so this ends.
    while let Some(earlier) = remuxes
        .iter()
        .filter(|job| !is_active(job) && job.created_at < since && job.updated_at >= since)
        .map(|job| job.created_at)
        .reduce(f64::min)
    {
        since = earlier;
    }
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
    let sizes: HashMap<&str, f64> = files
        .iter()
        .filter_map(|file| Some((file.path.as_str(), file.size.filter(|s| *s > 0.0)?)))
        .collect();
    let known: Vec<f64> = batch
        .iter()
        .filter_map(|job| sizes.get(job.subject.as_deref()?).copied())
        .collect();
    let fallback = if known.is_empty() {
        1.0
    } else {
        known.iter().sum::<f64>() / known.len() as f64
    };
    let weight = |job: &Job| {
        job.subject
            .as_deref()
            .and_then(|path| sizes.get(path).copied())
            .unwrap_or(fallback)
    };
    let all: f64 = batch.iter().map(|job| weight(job)).sum();
    let done: f64 = batch
        .iter()
        .filter(|job| !is_active(job))
        .map(|job| weight(job))
        .sum::<f64>()
        + running.map_or(0.0, |job| share * weight(job));
    Some(RemuxBatch {
        ended: u32::try_from(ended).unwrap_or(u32::MAX),
        total: u32::try_from(total).unwrap_or(u32::MAX),
        progress: done / all,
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

    fn merge(id: u32, subject: &str, state: JobState) -> Job {
        Job {
            kind: audio_merge::JOB_KIND.to_owned(),
            ..job(id, subject, state)
        }
    }

    /// An audio track being added to a listed file locks it in Main (it showed as free, and a
    /// remux or a change was refused only when tried); once it ends, the file stands where its
    /// remux left it, never "done" or "failed" by the audio merge.
    #[test]
    fn an_audio_merge_locks_the_file_only_while_it_waits_or_runs() {
        let waiting = work_view(&[merge(2, "a", JobState::Queued)], &[ready("a", None)]);
        assert!(matches!(
            work_of(&waiting, "a"),
            Some(FileWork::Waiting {
                kind: WriteKind::AudioMerge,
                ..
            })
        ));
        assert!(waiting.ready.is_empty());
        assert_eq!(waiting.writing, 1);
        let actions = &waiting.actions[0].actions;
        assert!(!actions.remux && !actions.revert && !actions.reanalyse);
        assert_eq!(actions.quick_edit, Some(QuickEditRefusal::Busy));

        let running = state(&[merge(2, "a", JobState::Running)], ready("a", None));
        assert!(matches!(
            running,
            Some(FileWork::Running {
                kind: WriteKind::AudioMerge,
                ..
            })
        ));
        assert!(running.unwrap().is_locked());

        // Ended: free again, and a remux done before stays done.
        for end in [JobState::Succeeded, JobState::Failed, JobState::Interrupted] {
            let view = work_view(&[merge(2, "a", end)], &[ready("a", None)]);
            assert_eq!(work_of(&view, "a"), None);
            assert_eq!(view.ready, ["a"]);
            assert_eq!(view.writing, 0);
            assert!(matches!(
                state(
                    &[merge(2, "a", end), job(1, "a", JobState::Succeeded)],
                    file("a", Some(done()))
                ),
                Some(FileWork::Done { .. })
            ));
        }
        // A done file taken out of the list stays done; a merge on it adds nothing.
        let gone = work_view(&[merge(2, "a", JobState::Succeeded)], &[]);
        assert!(gone.files.is_empty());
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
            facts: crate::library::FileFacts::default(),
        }
    }

    fn ready(path: &str, blocker: Option<QuickEditBlocker>) -> LibraryFile {
        LibraryFile {
            status: FileStatus::Ready {
                tracks: Vec::new(),
                proposal: Box::new(Proposal {
                    profile: None,
                    profile_index: None,
                    profile_reason: String::new(),
                    original_language: None,
                    original_language_reason: String::new(),
                    edit_count: 0,
                    warnings: Vec::new(),
                    unknown_languages: Vec::new(),
                    maybe_original: Vec::new(),
                    quick_edit: QuickEdit {
                        changed: u32::from(blocker.is_none()),
                        blocker,
                    },
                    tracks: Vec::new(),
                }),
            },
            ..file(path, None)
        }
    }

    fn done() -> Remuxed {
        Remuxed {
            output: "out/a.mkv".to_owned(),
            at_ms: 1,
            warnings: None,
            differences: Vec::new(),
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
    fn the_taskbar_shows_the_remux_batch_only() {
        let mut running = job(2, "b", JobState::Running);
        running.progress = Some(0.5);
        // One of two remuxes half done: a quarter.
        let jobs = [job(3, "c", JobState::Queued), running];
        assert_eq!(
            taskbar_percent(work_view(&jobs, &[]).batch.as_ref()),
            Some(25)
        );
        // Waiting only: shown at 0, so the button says something runs.
        let waiting = [job(1, "a", JobState::Queued)];
        assert_eq!(
            taskbar_percent(work_view(&waiting, &[]).batch.as_ref()),
            Some(0)
        );
        // No remux, or only a Quick-Edit: hidden.
        assert_eq!(taskbar_percent(work_view(&[], &[]).batch.as_ref()), None);
        let quick_only = [quick(1, "a", JobState::Running)];
        assert_eq!(
            taskbar_percent(work_view(&quick_only, &[]).batch.as_ref()),
            None
        );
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
        // Jobs 3 and 1 ended (at 3 and 1) before the oldest active job (4) was added: an earlier
        // batch.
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
    fn the_batch_keeps_its_ended_jobs_although_each_was_added_at_its_own_time() {
        // One remux of three files, added at 1, 2 and 3 ms; the first ended at 10, the second runs.
        let mut first = job(1, "a", JobState::Succeeded);
        first.updated_at = 10.0;
        let mut second = job(2, "b", JobState::Running);
        second.progress = Some(0.5);
        let batch = work_view(&[job(3, "c", JobState::Queued), second, first.clone()], &[])
            .batch
            .unwrap();
        assert_eq!((batch.ended, batch.total), (1, 3));
        assert!((batch.progress - 0.5).abs() < 1e-9);
        assert_eq!(batch.ids, vec![3, 2, 1]);
        assert_eq!(batch.active, vec![3, 2]);

        // The second ends too: two of three, and the progress goes on instead of starting again.
        let mut second = job(2, "b", JobState::Failed);
        second.updated_at = 20.0;
        let mut third = job(3, "c", JobState::Running);
        third.progress = Some(0.0);
        let batch = work_view(&[third, second, first], &[]).batch.unwrap();
        assert_eq!((batch.ended, batch.total), (2, 3));
        assert!((batch.progress - 2.0 / 3.0).abs() < 1e-9);
    }

    /// A 160 MB film added to a batch of 15 GB dropped its progress from 15 % to 10 %: it was
    /// counted by files. Weighed by size, the small file hardly moves it.
    #[test]
    fn the_batch_progress_weighs_each_file_by_its_size() {
        const GB: f64 = 1e9;
        let sized = |path: &str, size: f64| LibraryFile {
            size: Some(size),
            ..ready(path, None)
        };
        let files = [
            sized("a", 5.0 * GB),
            sized("b", 5.0 * GB),
            sized("c", 5.0 * GB),
            sized("d", 0.16 * GB),
        ];
        let mut running = job(1, "a", JobState::Running);
        running.progress = Some(0.45);
        let three = [
            job(3, "c", JobState::Queued),
            job(2, "b", JobState::Queued),
            running.clone(),
        ];
        let before = work_view(&three, &files).batch.unwrap().progress;
        assert!((before - 0.15).abs() < 1e-9);
        let four = [
            job(4, "d", JobState::Queued),
            three[0].clone(),
            three[1].clone(),
            running,
        ];
        let after = work_view(&four, &files).batch.unwrap().progress;
        assert!((after - 2.25 / 15.16).abs() < 1e-9);
        assert!(before - after < 0.002);

        // A file taken out of the list counts as the mean of the others.
        let mut gone = job(1, "gone", JobState::Succeeded);
        gone.updated_at = 10.0;
        let mut b = job(2, "b", JobState::Running);
        b.progress = Some(0.0);
        let batch = work_view(&[job(3, "d", JobState::Queued), b, gone], &files)
            .batch
            .unwrap();
        // Mean of 5 GB and 0.16 GB for "gone": 2.58 of 7.74.
        assert!((batch.progress - 2.58 / 7.74).abs() < 1e-9);
    }

    #[test]
    fn the_batch_reaches_back_over_jobs_that_ran_alongside_but_not_further() {
        // "old" ended at 1.5, before "x" was added at 2; "x" ended at 7.5, after "b" was added at
        // 7; "b" ended at 9, after "c" (running) was added at 8.
        let mut old = job(1, "old", JobState::Succeeded);
        old.updated_at = 1.5;
        let mut x = job(2, "x", JobState::Cancelled);
        x.updated_at = 7.5;
        let mut b = job(7, "b", JobState::Succeeded);
        b.updated_at = 9.0;
        let batch = work_view(&[job(8, "c", JobState::Running), b, x, old], &[])
            .batch
            .unwrap();
        assert_eq!(batch.ids, vec![8, 7, 2]);
        assert_eq!((batch.ended, batch.total), (2, 3));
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
        let refusal = |path: &str| {
            view.actions
                .iter()
                .find(|a| a.path == path)
                .unwrap()
                .actions
                .quick_edit
        };
        assert_eq!(refusal("a"), None);
        assert_eq!(refusal("e"), None);
        assert_eq!(
            refusal("b"),
            Some(QuickEditRefusal::Blocked {
                blocker: QuickEditBlocker::Removed
            })
        );
        assert_eq!(refusal("c"), Some(QuickEditRefusal::Busy));
        assert_eq!(refusal("d"), Some(QuickEditRefusal::NotAnalysed));
    }

    /// The cases of the window's `file-menu.test.ts` before D84.
    #[test]
    fn each_action_needs_its_state_and_no_remux() {
        let mut edited = ready("a", None);
        if let FileStatus::Ready { proposal, .. } = &mut edited.status {
            proposal.edit_count = 2;
        }
        let missing = LibraryFile {
            status: FileStatus::Missing,
            ..file("m", None)
        };
        let files = [
            edited.clone(),
            ready("b", Some(QuickEditBlocker::Removed)),
            file("c", None),
            missing,
        ];
        let view = work_view(&[], &files);
        let of = |path: &str| {
            view.actions
                .iter()
                .find(|a| a.path == path)
                .unwrap()
                .actions
                .clone()
        };
        let a = of("a");
        assert!(a.remux && a.reanalyse && a.revert && a.add_subtitle && a.reveal);
        let b = of("b");
        assert!(b.remux && b.reanalyse && !b.revert);
        let c = of("c");
        // Not analysed yet: no remux, no re-analysis, but a subtitle can wait for the analysis.
        assert!(!c.remux && !c.reanalyse && !c.revert && c.add_subtitle && c.reveal);
        let m = of("m");
        assert!(!m.add_subtitle && !m.reveal && m.reanalyse);

        // While it is remuxed, nothing changes the file; it can still be shown in its folder.
        let busy = work_view(&[job(1, "a", JobState::Running)], &[edited]);
        let a = &busy.actions[0].actions;
        assert!(!a.remux && !a.reanalyse && !a.revert && !a.add_subtitle && a.reveal);
        assert_eq!(a.quick_edit, Some(QuickEditRefusal::Busy));
    }

    fn of_kind(id: u32, kind: &str, state: JobState) -> Job {
        Job {
            kind: kind.to_owned(),
            subject: None,
            title: kind.to_owned(),
            ..job(id, "", state)
        }
    }

    /// The cases of the window's `activity.test.ts` before D84.
    #[test]
    fn activities_list_what_runs_in_the_bars_order() {
        assert!(work_view(&[], &[]).activities.is_empty());
        let mut analysis = of_kind(8, crate::analysis::JOB_KIND, JobState::Running);
        analysis.progress = Some(0.25);
        analysis.message = Some("Analysed 1 of 4 files".to_owned());
        let jobs = [
            of_kind(9, tmdb::JOB_KIND, JobState::Queued),
            analysis,
            of_kind(5, extract::JOB_KIND, JobState::Queued),
            of_kind(4, extract::JOB_KIND, JobState::Running),
            of_kind(3, extract::JOB_KIND, JobState::Succeeded),
        ];
        let view = work_view(&jobs, &[]);
        let kinds: Vec<ActivityKind> = view.activities.iter().map(|a| a.kind).collect();
        assert_eq!(
            kinds,
            vec![
                ActivityKind::Analysis,
                ActivityKind::Tmdb,
                ActivityKind::Subtitles
            ]
        );
        assert_eq!(view.activities[0].progress, Some(0.25));
        assert_eq!(view.activities[0].cancel, vec![8]);
        assert!(view.activities[1].queued);
        let saving = &view.activities[2];
        assert_eq!((saving.count, saving.job, saving.progress), (2, 4, None));
        assert_eq!(saving.cancel, vec![5, 4]);
        assert!(view.analysing);

        // Only the newest analysis counts.
        let jobs = [
            of_kind(5, crate::analysis::JOB_KIND, JobState::Succeeded),
            of_kind(4, crate::analysis::JOB_KIND, JobState::Running),
        ];
        let view = work_view(&jobs, &[]);
        assert!(view.activities.is_empty() && !view.analysing);
        // silero while it waits; nothing once done.
        let silero = work_view(
            &[of_kind(6, python_env::SILERO_JOB_KIND, JobState::Queued)],
            &[],
        );
        assert_eq!(silero.activities[0].kind, ActivityKind::Silero);
        assert!(
            work_view(
                &[of_kind(7, python_env::SILERO_JOB_KIND, JobState::Succeeded)],
                &[]
            )
            .activities
            .is_empty()
        );

        // Processing in the Subtitles tab and preparing sound in Audio sync showed nowhere in the
        // bottom bar (UI audit C1, D125 addendum): now they do, in the bar's order.
        let mut processing = of_kind(12, subtitle_process::JOB_KIND, JobState::Running);
        processing.progress = Some(0.5);
        let jobs = [
            of_kind(14, sound::JOB_KIND, JobState::Running),
            of_kind(13, subtitle_process::JOB_KIND, JobState::Queued),
            processing,
            of_kind(11, subtitle_process::JOB_KIND, JobState::Succeeded),
            of_kind(10, audio_merge::JOB_KIND, JobState::Queued),
        ];
        let view = work_view(&jobs, &[]);
        let kinds: Vec<ActivityKind> = view.activities.iter().map(|a| a.kind).collect();
        assert_eq!(
            kinds,
            vec![
                ActivityKind::SubtitleProcess,
                ActivityKind::AudioMerge,
                ActivityKind::AudioSound
            ]
        );
        let process = &view.activities[0];
        assert_eq!((process.count, process.job), (2, 12));
        assert_eq!(process.progress, Some(0.5));
        assert_eq!(process.cancel, vec![13, 12]);
    }

    #[test]
    fn a_stopped_analysis_counts_only_while_files_are_left() {
        let mut failed = of_kind(3, crate::analysis::JOB_KIND, JobState::Failed);
        failed.error = Some("mkvmerge is missing.".to_owned());
        let left = work_view(std::slice::from_ref(&failed), &[file("p", None)]);
        let stopped = left.analysis_stopped.unwrap();
        assert_eq!((stopped.job, stopped.state), (3, JobState::Failed));
        assert_eq!(stopped.error.as_deref(), Some("mkvmerge is missing."));
        assert_eq!(left.pending, 1);
        // Nothing left to analyse: nothing to tell.
        assert_eq!(
            work_view(&[failed], &[ready("a", None)]).analysis_stopped,
            None
        );
        // A TMDB lookup counts when it failed or was interrupted, not when cancelled.
        let tmdb_failed = work_view(&[of_kind(4, tmdb::JOB_KIND, JobState::Interrupted)], &[]);
        assert_eq!(tmdb_failed.tmdb_stopped.unwrap().job, 4);
        let cancelled = work_view(&[of_kind(5, tmdb::JOB_KIND, JobState::Cancelled)], &[]);
        assert_eq!(cancelled.tmdb_stopped, None);
    }

    #[test]
    fn the_newest_installation_of_each_package_is_reported() {
        let install = |id: u32, package: &str, state: JobState| Job {
            subject: Some(package.to_owned()),
            title: format!("Install {package}"),
            ..of_kind(id, tool_install::JOB_KIND, state)
        };
        let view = work_view(
            &[
                install(3, "mkvtoolnix", JobState::Failed),
                install(2, "ffmpeg", JobState::Running),
                install(1, "mkvtoolnix", JobState::Succeeded),
            ],
            &[],
        );
        let packages: Vec<(&str, u32)> = view
            .tool_jobs
            .iter()
            .map(|t| (t.package.as_str(), t.job))
            .collect();
        assert_eq!(packages, vec![("ffmpeg", 2), ("mkvtoolnix", 3)]);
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

    /// ta01 B3 (D51 addendum): an audio merge and a subtitle export write files too.
    #[test]
    fn writing_counts_audio_merges_and_exports() {
        let merge = Job {
            kind: audio_merge::JOB_KIND.to_owned(),
            ..job(1, "/a.mkv", JobState::Running)
        };
        let export = Job {
            kind: extract::JOB_KIND.to_owned(),
            ..job(2, "/b.mkv", JobState::Queued)
        };
        let done = Job {
            kind: audio_merge::JOB_KIND.to_owned(),
            ..job(3, "/c.mkv", JobState::Succeeded)
        };
        assert_eq!(work_view(&[merge, export, done], &[]).writing, 2);
    }
}
