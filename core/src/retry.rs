//! "Retry" of a job (D230): refused for the same reasons as a new job of its kind. Without this a
//! retried sync ran beside a remux of the same file, and a retried remux wrote the film twice.

use std::path::Path;

use crate::AppError;
use crate::extract::{self, ExtractMode, ExtractParams};
use crate::jobs::{Job, JobManager, JobState};
use crate::{audio_merge, quick_edit, remux, subtitle_process, sync, tool_install};

/// Queues the failed, cancelled or interrupted job `id` again, unless its file is in another job
/// that shuts it out or the same work waits or runs already as another job.
pub fn retry(jobs: &JobManager, id: u32) -> Result<(), AppError> {
    let job = jobs.snapshot()?.jobs.into_iter().find(|job| job.id == id);
    if let Some(job) = &job
        && !matches!(
            job.state,
            JobState::Queued | JobState::Running | JobState::Succeeded
        )
    {
        ensure_free(jobs, job)?;
    }
    // Refuses a job that is gone or in another state, with the reason.
    jobs.retry(id)
}

fn ensure_free(jobs: &JobManager, job: &Job) -> Result<(), AppError> {
    if let Some(subject) = job.subject.as_deref() {
        match job.kind.as_str() {
            remux::JOB_KIND | quick_edit::JOB_KIND => {
                if let Some(reason) = remux::busy_reason(jobs, subject)? {
                    let name = Path::new(subject)
                        .file_name()
                        .map_or_else(|| subject.to_owned(), |n| n.to_string_lossy().into_owned());
                    return Err(AppError::InvalidState(format!("{name} is {reason}.")));
                }
            }
            audio_merge::JOB_KIND => remux::ensure_not_remuxing(&jobs.active_jobs(), subject)?,
            sync::JOB_KIND | subtitle_process::JOB_KIND => {
                remux::ensure_not_remuxing(&jobs.active_jobs(), subject)?;
                if let Some(track) = job.track {
                    subtitle_process::ensure_track_free(jobs, subject, track)?;
                }
            }
            extract::JOB_KIND if adds_a_track(jobs, job.id)? => {
                remux::ensure_not_remuxing(&jobs.active_jobs(), subject)?;
            }
            tool_install::JOB_KIND => {
                if let Some(id) = jobs.find_active(tool_install::JOB_KIND, subject)? {
                    return Err(AppError::InvalidState(format!(
                        "It is already being installed or updated (job {id})."
                    )));
                }
            }
            _ => {}
        }
    }
    if let Some(same) = jobs.find_same_active(job.id)? {
        return Err(AppError::InvalidState(format!(
            "\"{}\" already waits or runs (job {same}).",
            job.title
        )));
    }
    Ok(())
}

/// Whether the extraction adds its result to the file, which changes the proposal a remux takes.
/// Parameters that cannot be read add nothing: the job itself fails with the reason.
fn adds_a_track(jobs: &JobManager, id: u32) -> Result<bool, AppError> {
    let Some(params) = jobs.params(id)? else {
        return Ok(false);
    };
    Ok(serde_json::from_value::<ExtractParams>(params)
        .is_ok_and(|params| params.mode == ExtractMode::AddNoHi))
}
