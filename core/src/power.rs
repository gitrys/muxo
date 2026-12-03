//! The PC's power while jobs run (D133): keeps it awake while jobs wait or run.

use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use specta::Type;

use crate::AppError;
use crate::jobs::{Job, JobState};
use crate::platform;

/// Keeps the system awake while the value it returns lives; [`platform::keep_awake`] in the app,
/// a stand-in in tests.
pub type Awake = Box<dyn Fn() -> Result<Box<dyn Send>, AppError> + Send + Sync>;

/// Told the state after each change.
pub type Notify = Box<dyn Fn(PowerState) + Send + Sync>;

/// What the PC's power does now, for Settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PowerState {
    /// "Keep the PC awake while jobs run" is on.
    pub keep_awake: bool,
    /// The PC is kept awake right now.
    pub held: bool,
    /// Why the PC could not be kept awake, the last time Muxo tried; cleared when it works.
    pub error: Option<String>,
}

struct Inner {
    keep_awake: bool,
    /// A job waits or runs.
    active: bool,
    guard: Option<Box<dyn Send>>,
    error: Option<String>,
}

impl Inner {
    fn state(&self) -> PowerState {
        PowerState {
            keep_awake: self.keep_awake,
            held: self.guard.is_some(),
            error: self.error.clone(),
        }
    }
}

/// Holds the PC awake while jobs wait or run, if the setting is on.
pub struct Power {
    inner: Mutex<Inner>,
    awake: Awake,
    notify: Notify,
}

impl Power {
    /// Off until the setting is applied ([`Power::set_keep_awake`]), like every runtime setting.
    pub fn new(notify: Notify) -> Power {
        Power::with_awake(
            Box::new(|| {
                platform::keep_awake("Muxo jobs are running")
                    .map(|guard| Box::new(guard) as Box<dyn Send>)
            }),
            notify,
        )
    }

    pub fn with_awake(awake: Awake, notify: Notify) -> Power {
        Power {
            inner: Mutex::new(Inner {
                keep_awake: false,
                active: false,
                guard: None,
                error: None,
            }),
            awake,
            notify,
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        // A panic while the lock was held leaves plain data behind, so the lock is reused.
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn state(&self) -> PowerState {
        self.lock().state()
    }

    /// Takes the jobs after a change; cheap when nothing changes for the power (progress).
    pub fn jobs_changed(&self, jobs: &[Job]) {
        let active = jobs
            .iter()
            .any(|job| matches!(job.state, JobState::Queued | JobState::Running));
        let mut inner = self.lock();
        if inner.active == active {
            return;
        }
        inner.active = active;
        self.settle(inner);
    }

    pub fn set_keep_awake(&self, on: bool) -> PowerState {
        let mut inner = self.lock();
        inner.keep_awake = on;
        if !on {
            inner.error = None;
        }
        self.settle(inner)
    }

    /// Holds or lets go of the PC as the setting and the jobs say, then tells the state if it
    /// changed. Telling happens after the lock is let go.
    fn settle(&self, mut inner: MutexGuard<'_, Inner>) -> PowerState {
        let before = inner.state();
        let wanted = inner.keep_awake && inner.active;
        if wanted && inner.guard.is_none() {
            match (self.awake)() {
                Ok(guard) => {
                    inner.guard = Some(guard);
                    inner.error = None;
                }
                Err(e) => {
                    log::warn!("The PC could not be kept awake: {e}");
                    inner.error = Some(e.to_string());
                }
            }
        } else if !wanted && inner.guard.is_some() {
            inner.guard = None;
        }
        let after = inner.state();
        drop(inner);
        if after != before {
            (self.notify)(after.clone());
        }
        after
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Counts guards made and guards living.
    #[derive(Default)]
    struct Count {
        made: AtomicUsize,
        living: AtomicUsize,
    }

    struct Guard(Arc<Count>);

    impl Drop for Guard {
        fn drop(&mut self) {
            self.0.living.fetch_sub(1, Ordering::SeqCst);
        }
    }

    fn power(fail: bool) -> (Power, Arc<Count>, Arc<Mutex<Vec<PowerState>>>) {
        let count = Arc::new(Count::default());
        let told = Arc::new(Mutex::new(Vec::new()));
        let for_awake = Arc::clone(&count);
        let for_notify = Arc::clone(&told);
        let power = Power::with_awake(
            Box::new(move || {
                if fail {
                    return Err(AppError::ToolFailed("no logind".to_owned()));
                }
                for_awake.made.fetch_add(1, Ordering::SeqCst);
                for_awake.living.fetch_add(1, Ordering::SeqCst);
                Ok(Box::new(Guard(Arc::clone(&for_awake))) as Box<dyn Send>)
            }),
            Box::new(move |state| for_notify.lock().unwrap().push(state)),
        );
        (power, count, told)
    }

    fn job(state: JobState) -> Job {
        Job {
            id: 1,
            kind: "remux-file".to_owned(),
            title: "Remux".to_owned(),
            subject: None,
            track: None,
            state,
            progress: None,
            message: None,
            error: None,
            outcome: None,
            attempts: 1,
            created_at: 0.0,
            updated_at: 0.0,
        }
    }

    #[test]
    fn the_pc_is_kept_awake_while_a_job_waits_or_runs() {
        let (power, count, _) = power(false);
        power.set_keep_awake(true);
        assert_eq!(count.living.load(Ordering::SeqCst), 0, "no job, no hold");

        power.jobs_changed(&[job(JobState::Queued)]);
        assert!(power.state().held);
        power.jobs_changed(&[job(JobState::Running)]);
        power.jobs_changed(&[job(JobState::Running)]);
        assert_eq!(
            count.made.load(Ordering::SeqCst),
            1,
            "one hold for the whole run"
        );

        power.jobs_changed(&[job(JobState::Succeeded), job(JobState::Failed)]);
        assert!(!power.state().held);
        assert_eq!(count.living.load(Ordering::SeqCst), 0, "the hold ended");
    }

    #[test]
    fn switching_the_setting_holds_or_lets_go_at_once() {
        let (power, count, _) = power(false);
        power.jobs_changed(&[job(JobState::Running)]);
        assert!(!power.state().held, "off until the setting is applied");

        assert!(power.set_keep_awake(true).held);
        assert!(!power.set_keep_awake(false).held);
        assert_eq!(count.living.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_hold_that_fails_is_reported_until_switched_off() {
        let (power, _, told) = power(true);
        power.set_keep_awake(true);
        power.jobs_changed(&[job(JobState::Running)]);
        let state = power.state();
        assert!(!state.held);
        assert_eq!(state.error.as_deref(), Some("no logind"));
        assert_eq!(told.lock().unwrap().last(), Some(&state), "the UI was told");

        assert_eq!(power.set_keep_awake(false).error, None, "off clears it");
    }

    #[test]
    fn progress_alone_tells_nothing() {
        let (power, _, told) = power(false);
        power.set_keep_awake(true);
        power.jobs_changed(&[job(JobState::Running)]);
        let before = told.lock().unwrap().len();
        power.jobs_changed(&[job(JobState::Running)]);
        assert_eq!(told.lock().unwrap().len(), before);
    }
}
