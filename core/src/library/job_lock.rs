//! The lock on files in a remux, Quick-Edit or audio merge (Inventar 3.10, D27): such a job takes
//! the proposal when it starts, so a change by hand meanwhile would be lost or half applied. The
//! lock sits here, under the library's own lock, so no command can forget it (ta09 B2), and a job
//! cannot take the proposal between the check and the change.

use super::*;
use crate::remux;
use crate::scan::SkippedPath;

impl Library {
    /// From now on, changes by hand to a file in one of `jobs` are refused.
    pub fn lock_during_jobs(&mut self, jobs: ActiveJobs) {
        self.job_lock = Some(jobs);
    }

    /// Refuses a change by hand to `path` while it waits for or is in a remux, Quick-Edit or audio
    /// merge.
    pub fn ensure_free(&self, path: &str) -> Result<(), AppError> {
        match &self.job_lock {
            Some(jobs) => remux::ensure_not_remuxing(jobs, path),
            None => Ok(()),
        }
    }

    /// Like [`Self::ensure_free`], for one change to all of `paths` at once: refused as a whole.
    pub fn ensure_all_free(&self, paths: &[String]) -> Result<(), AppError> {
        match &self.job_lock {
            Some(jobs) => remux::ensure_none_remuxing(jobs, paths),
            None => Ok(()),
        }
    }

    /// The paths a change by hand may touch, and those it leaves out, with the reason.
    pub fn split_free(&self, paths: Vec<String>) -> (Vec<String>, Vec<SkippedPath>) {
        let mut free = Vec::new();
        let mut locked = Vec::new();
        for path in paths {
            match self.ensure_free(&path) {
                Ok(()) => free.push(path),
                Err(e) => locked.push(SkippedPath {
                    path,
                    reason: match e {
                        AppError::InvalidState(_) => {
                            "Waits for or is in a remux, Quick-Edit or audio merge".to_owned()
                        }
                        other => other.to_string(),
                    },
                }),
            }
        }
        (free, locked)
    }
}
