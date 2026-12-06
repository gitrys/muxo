//! The PC's power around jobs: keeps it awake while jobs wait or run (D133), and shuts it down,
//! hibernates or puts it to sleep once they are done (D134); before that it can put a server to
//! sleep (D162).

use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::jobs::{Job, JobState};
use crate::platform::{self, Offer, PowerOff, PowerOffers};
use crate::{audio_merge, quick_edit, remux};

/// Keeps the system awake while the value it returns lives; [`platform::keep_awake`] in the app,
/// a stand-in in tests.
pub type Awake = Box<dyn Fn() -> Result<Box<dyn Send>, AppError> + Send + Sync>;

/// Does what [`AfterJobs`] says; [`platform::power_off`] in the app, a stand-in in tests.
pub type Act = Box<dyn Fn(PowerOff) -> Result<(), AppError> + Send + Sync>;

/// What the system offers of the actions; [`platform::power_offers`] in the app, a stand-in in
/// tests.
pub type Offers = Box<dyn Fn() -> PowerOffers + Send + Sync>;

/// Puts server `id` to sleep by SSH; [`crate::servers::ssh::suspend`] in the app, a stand-in in
/// tests (D162).
pub type SuspendServer = Box<dyn Fn(u32) -> Result<(), AppError> + Send + Sync>;

/// Told the state after each change.
pub type Notify = Box<dyn Fn(PowerState) + Send + Sync>;

/// How long Muxo waits before the action, so the user can still stop it (D134).
pub const COUNTDOWN: Duration = Duration::from_secs(60);

/// The jobs that write the user's files: only after these does the action come (D134), not after
/// an analysis alone. Audio sync's added track writes the file too (D167); a subtitle export
/// writes only an SRT and brings no action (D134 addendum).
const WRITE_KINDS: [&str; 3] = [remux::JOB_KIND, quick_edit::JOB_KIND, audio_merge::JOB_KIND];

/// What the PC does when all jobs are done after a remux, Quick-Edit or added audio track (D134).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum AfterJobs {
    #[default]
    Nothing,
    ShutDown,
    Hibernate,
    Sleep,
}

impl AfterJobs {
    fn power_off(self) -> Option<PowerOff> {
        match self {
            AfterJobs::Nothing => None,
            AfterJobs::ShutDown => Some(PowerOff::ShutDown),
            AfterJobs::Hibernate => Some(PowerOff::Hibernate),
            AfterJobs::Sleep => Some(PowerOff::Sleep),
        }
    }
}

/// The action that comes once the countdown ends.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Countdown {
    pub action: AfterJobs,
    /// The server put to sleep first (D162).
    pub server: Option<u32>,
    /// When it comes, in milliseconds since 1970-01-01 UTC.
    pub at_ms: f64,
}

/// What the PC's power does now, for Settings and the countdown dialog.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PowerState {
    /// "Keep the PC awake while jobs run" is on.
    pub keep_awake: bool,
    /// The PC is kept awake right now.
    pub held: bool,
    /// Why the PC could not be kept awake, the last time Muxo tried; cleared when it works.
    pub error: Option<String>,
    /// What comes when all jobs are done.
    pub after_jobs: AfterJobs,
    /// The server put to sleep when all jobs are done, before the action (D162).
    pub after_jobs_server: Option<u32>,
    /// The action waiting to come; `None` when none waits.
    pub countdown: Option<Countdown>,
    /// Why the last action failed or could not start; cleared when the next countdown starts.
    pub after_error: Option<String>,
}

struct Pending {
    action: AfterJobs,
    server: Option<u32>,
    until: Instant,
    at_ms: f64,
}

struct Inner {
    keep_awake: bool,
    /// A job waits or runs.
    active: bool,
    guard: Option<Box<dyn Send>>,
    error: Option<String>,
    after_jobs: AfterJobs,
    server: Option<u32>,
    /// A remux, Quick-Edit or audio merge waited or ran since the jobs last ended.
    wrote: bool,
    countdown: Option<Pending>,
    /// Counts countdowns started and stopped, so a countdown's thread knows when it is not the
    /// current one any more.
    generation: u64,
    /// The action runs now (a sleep lasts until the PC wakes).
    acting: bool,
    after_error: Option<String>,
}

impl Inner {
    fn state(&self) -> PowerState {
        PowerState {
            keep_awake: self.keep_awake,
            held: self.guard.is_some(),
            error: self.error.clone(),
            after_jobs: self.after_jobs,
            after_jobs_server: self.server,
            countdown: self.countdown.as_ref().map(|pending| Countdown {
                action: pending.action,
                server: pending.server,
                at_ms: pending.at_ms,
            }),
            after_error: self.after_error.clone(),
        }
    }

    /// Something is chosen for the end of the jobs: an action or a server.
    fn wants_end(&self) -> bool {
        self.after_jobs != AfterJobs::Nothing || self.server.is_some()
    }

    /// Stops a waiting countdown; its thread ends.
    fn stop_countdown(&mut self) -> bool {
        let stopped = self.countdown.take().is_some();
        if stopped {
            self.generation += 1;
        }
        stopped
    }
}

struct Shared {
    inner: Mutex<Inner>,
    /// Wakes a countdown's thread when it is stopped.
    tick: Condvar,
    awake: Awake,
    act: Act,
    offers: Offers,
    suspend: SuspendServer,
    notify: Notify,
    wait: Duration,
}

/// Holds the PC awake while jobs wait or run, if the setting is on, and does the chosen action
/// after a countdown once they are done.
pub struct Power {
    shared: Arc<Shared>,
}

impl Power {
    /// Off until the settings are applied ([`Power::set_keep_awake`], [`Power::set_after_jobs`]),
    /// like every runtime setting.
    pub fn new(notify: Notify, suspend: SuspendServer) -> Power {
        Power::with_parts(
            Box::new(|| {
                platform::keep_awake("Muxo jobs are running")
                    .map(|guard| Box::new(guard) as Box<dyn Send>)
            }),
            Box::new(platform::power_off),
            Box::new(platform::power_offers),
            suspend,
            COUNTDOWN,
            notify,
        )
    }

    pub fn with_parts(
        awake: Awake,
        act: Act,
        offers: Offers,
        suspend: SuspendServer,
        wait: Duration,
        notify: Notify,
    ) -> Power {
        Power {
            shared: Arc::new(Shared {
                inner: Mutex::new(Inner {
                    keep_awake: false,
                    active: false,
                    guard: None,
                    error: None,
                    after_jobs: AfterJobs::Nothing,
                    server: None,
                    wrote: false,
                    countdown: None,
                    generation: 0,
                    acting: false,
                    after_error: None,
                }),
                tick: Condvar::new(),
                awake,
                act,
                offers,
                suspend,
                notify,
                wait,
            }),
        }
    }

    pub fn state(&self) -> PowerState {
        self.shared.lock().state()
    }

    /// What the system offers of the actions now (D134 addendum 2).
    pub fn offers(&self) -> PowerOffers {
        (self.shared.offers)()
    }

    /// Takes the jobs after a change; cheap when nothing changes for the power (progress).
    pub fn jobs_changed(&self, jobs: &[Job]) {
        let is_active = |job: &&Job| matches!(job.state, JobState::Queued | JobState::Running);
        let active = jobs.iter().any(|job| is_active(&job));
        let writing = jobs
            .iter()
            .filter(is_active)
            .any(|job| WRITE_KINDS.contains(&job.kind.as_str()));
        let mut inner = self.shared.lock();
        if inner.active == active && (!writing || inner.wrote) {
            return;
        }
        inner.wrote |= writing;
        inner.active = active;
        if active {
            if inner.stop_countdown() {
                log::info!("New jobs: the action after the jobs waits for them");
                self.shared.tick.notify_all();
            }
        } else if std::mem::take(&mut inner.wrote) && inner.wants_end() {
            self.start_countdown(&mut inner);
        }
        self.shared.settle(inner);
    }

    pub fn set_keep_awake(&self, on: bool) -> PowerState {
        let mut inner = self.shared.lock();
        inner.keep_awake = on;
        if !on {
            inner.error = None;
        }
        self.shared.settle(inner)
    }

    /// A waiting countdown takes the new action; "Nothing" stops it unless a server is chosen.
    pub fn set_after_jobs(&self, action: AfterJobs) -> PowerState {
        let mut inner = self.shared.lock();
        inner.after_jobs = action;
        if let Some(pending) = inner.countdown.as_mut() {
            pending.action = action;
        }
        self.stop_if_nothing_left(&mut inner);
        self.shared.settle(inner)
    }

    /// The server put to sleep when all jobs are done (D162); a waiting countdown takes it, and
    /// `None` stops it unless an action is chosen.
    pub fn set_after_jobs_server(&self, server: Option<u32>) -> PowerState {
        let mut inner = self.shared.lock();
        inner.server = server;
        if let Some(pending) = inner.countdown.as_mut() {
            pending.server = server;
        }
        self.stop_if_nothing_left(&mut inner);
        self.shared.settle(inner)
    }

    fn stop_if_nothing_left(&self, inner: &mut Inner) {
        if !inner.wants_end() && inner.stop_countdown() {
            self.shared.tick.notify_all();
        }
    }

    /// Stops the waiting countdown; the next remux starts a new one.
    pub fn cancel(&self) -> PowerState {
        let mut inner = self.shared.lock();
        if inner.stop_countdown() {
            log::info!("The action after the jobs was cancelled");
            self.shared.tick.notify_all();
        }
        self.shared.settle(inner)
    }

    /// Does the waiting action at once, without the rest of the countdown. Returns after it (a
    /// sleep: after the PC wakes).
    pub fn act_now(&self) -> Result<PowerState, AppError> {
        let inner = self.shared.lock();
        let Some((action, server)) = inner
            .countdown
            .as_ref()
            .map(|pending| (pending.action, pending.server))
        else {
            return Err(AppError::InvalidState(
                "No action waits for the end of the jobs.".to_owned(),
            ));
        };
        Ok(self.shared.fire(inner, action, server))
    }

    fn start_countdown(&self, inner: &mut Inner) {
        let mut action = inner.after_jobs;
        let mut unavailable = None;
        // An action the system does not offer is reported now, not after the countdown, when
        // the user has likely left (D134 addendum 2). A chosen server still goes to sleep.
        if let Some(how) = action.power_off()
            && let Offer::Unavailable { reason } = (self.shared.offers)().of(how)
        {
            let name = match how {
                PowerOff::ShutDown => "Shutting down",
                PowerOff::Hibernate => "Hibernation",
                PowerOff::Sleep => "Sleep",
            };
            log::warn!("All jobs are done, but {name} is not available: {reason}");
            unavailable = Some(format!("{name} is not available: {reason}"));
            action = AfterJobs::Nothing;
        }
        if action == AfterJobs::Nothing && inner.server.is_none() {
            inner.after_error = unavailable;
            return;
        }
        inner.generation += 1;
        let generation = inner.generation;
        let at_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |since| since.as_secs_f64() * 1000.0)
            + self.shared.wait.as_secs_f64() * 1000.0;
        inner.countdown = Some(Pending {
            action,
            server: inner.server,
            until: Instant::now() + self.shared.wait,
            at_ms,
        });
        inner.after_error = unavailable;
        log::info!(
            "All jobs are done: {action:?} (server {:?}) in {} s unless cancelled",
            inner.server,
            self.shared.wait.as_secs()
        );
        let shared = Arc::clone(&self.shared);
        let started = thread::Builder::new()
            .name("muxo-after-jobs".to_owned())
            .spawn(move || shared.count_down(generation));
        if let Err(e) = started {
            inner.countdown = None;
            inner.after_error = Some(format!("The countdown could not start: {e}."));
            log::warn!("The countdown after the jobs could not start: {e}");
        }
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        // A panic while the lock was held leaves plain data behind, so the lock is reused.
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The thread of one countdown: waits until it ends, unless it is stopped first.
    fn count_down(&self, generation: u64) {
        let mut inner = self.lock();
        loop {
            if inner.generation != generation {
                return;
            }
            let Some((until, action, server)) = inner
                .countdown
                .as_ref()
                .map(|pending| (pending.until, pending.action, pending.server))
            else {
                return;
            };
            let now = Instant::now();
            if now >= until {
                self.fire(inner, action, server);
                return;
            }
            inner = self
                .tick
                .wait_timeout(inner, until - now)
                .map_or_else(|e| e.into_inner().0, |(guard, _)| guard);
        }
    }

    /// Ends the countdown, puts `server` to sleep and then does `action`, holding the PC awake
    /// until both return; a failure stays in the state for the UI. A server that does not go to
    /// sleep does not stop the action: the user chose it for the PC (D162).
    fn fire(
        &self,
        mut inner: MutexGuard<'_, Inner>,
        action: AfterJobs,
        server: Option<u32>,
    ) -> PowerState {
        inner.stop_countdown();
        self.tick.notify_all();
        let how = action.power_off();
        if how.is_none() && server.is_none() {
            return self.settle(inner);
        }
        inner.acting = true;
        self.settle(inner);
        if let Some(id) = server {
            log::info!("All jobs are done: putting server {id} to sleep");
            if let Err(e) = (self.suspend)(id) {
                log::warn!("The server could not be put to sleep after the jobs: {e}");
                let mut inner = self.lock();
                inner.after_error = Some(format!("The server did not go to sleep: {e}"));
                self.settle(inner);
            }
        }
        let mut errors = Vec::new();
        if let Some(how) = how {
            log::info!("All jobs are done: {how:?}");
            if let Err(e) = (self.act)(how) {
                log::warn!("The action after the jobs failed: {e}");
                errors.push(e.to_string());
            }
        }
        let mut inner = self.lock();
        inner.acting = false;
        if !errors.is_empty() {
            let before = inner.after_error.take();
            errors.splice(0..0, before);
            inner.after_error = Some(errors.join(" "));
        }
        self.settle(inner)
    }

    /// Holds or lets go of the PC as the setting, the jobs and the action say, then tells the
    /// state if it changed. Telling happens after the lock is let go. A waiting or running action
    /// holds the PC even with the setting off: the PC must not fall asleep before it.
    fn settle(&self, mut inner: MutexGuard<'_, Inner>) -> PowerState {
        let before = inner.state();
        let wanted =
            (inner.keep_awake && inner.active) || inner.countdown.is_some() || inner.acting;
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
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;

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

    struct Setup {
        power: Power,
        count: Arc<Count>,
        told: Arc<Mutex<Vec<PowerState>>>,
        /// Each action done, with whether the PC was held awake while it ran.
        acted: mpsc::Receiver<(PowerOff, bool)>,
        /// Servers put to sleep and actions done, in their order, e.g. `server 3`, `ShutDown`.
        events: Arc<Mutex<Vec<String>>>,
    }

    fn setup(fail_awake: bool, fail_act: bool, wait: Duration) -> Setup {
        setup_offering(fail_awake, fail_act, wait, Offer::Available)
    }

    fn setup_offering(fail_awake: bool, fail_act: bool, wait: Duration, offer: Offer) -> Setup {
        build(fail_awake, fail_act, false, wait, offer)
    }

    fn build(
        fail_awake: bool,
        fail_act: bool,
        fail_suspend: bool,
        wait: Duration,
        offer: Offer,
    ) -> Setup {
        let count = Arc::new(Count::default());
        let told = Arc::new(Mutex::new(Vec::new()));
        let events = Arc::new(Mutex::new(Vec::new()));
        let (sent, acted) = mpsc::channel();
        let sent = Mutex::new(sent);
        let for_awake = Arc::clone(&count);
        let for_act = Arc::clone(&count);
        let for_suspend = Arc::clone(&count);
        let act_events = Arc::clone(&events);
        let suspend_events = Arc::clone(&events);
        let for_notify = Arc::clone(&told);
        let power = Power::with_parts(
            Box::new(move || {
                if fail_awake {
                    return Err(AppError::ToolFailed("no logind".to_owned()));
                }
                for_awake.made.fetch_add(1, Ordering::SeqCst);
                for_awake.living.fetch_add(1, Ordering::SeqCst);
                Ok(Box::new(Guard(Arc::clone(&for_awake))) as Box<dyn Send>)
            }),
            Box::new(move |how| {
                let held = for_act.living.load(Ordering::SeqCst) > 0;
                act_events.lock().unwrap().push(format!("{how:?}"));
                sent.lock().unwrap().send((how, held)).unwrap();
                if fail_act {
                    Err(AppError::ToolFailed("hibernation is off".to_owned()))
                } else {
                    Ok(())
                }
            }),
            Box::new(move || PowerOffers {
                shut_down: offer.clone(),
                hibernate: offer.clone(),
                sleep: offer.clone(),
            }),
            Box::new(move |id| {
                let held = for_suspend.living.load(Ordering::SeqCst) > 0;
                suspend_events.lock().unwrap().push(format!(
                    "server {id}{}",
                    if held { "" } else { " (not held)" }
                ));
                if fail_suspend {
                    Err(AppError::ToolFailed("NAS is offline".to_owned()))
                } else {
                    Ok(())
                }
            }),
            wait,
            Box::new(move |state| for_notify.lock().unwrap().push(state)),
        );
        Setup {
            power,
            count,
            told,
            acted,
            events,
        }
    }

    fn power(fail: bool) -> (Power, Arc<Count>, Arc<Mutex<Vec<PowerState>>>) {
        let s = setup(fail, false, COUNTDOWN);
        (s.power, s.count, s.told)
    }

    fn job(kind: &str, state: JobState) -> Job {
        Job {
            id: 1,
            kind: kind.to_owned(),
            title: "Job".to_owned(),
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

    fn remux(state: JobState) -> Job {
        job(remux::JOB_KIND, state)
    }

    fn analysis(state: JobState) -> Job {
        job("analyze-files", state)
    }

    const SHORT: Duration = Duration::from_millis(50);
    const LONG_ENOUGH: Duration = Duration::from_secs(5);
    const NOT_IN: Duration = Duration::from_millis(300);

    #[test]
    fn the_pc_is_kept_awake_while_a_job_waits_or_runs() {
        let (power, count, _) = power(false);
        power.set_keep_awake(true);
        assert_eq!(count.living.load(Ordering::SeqCst), 0, "no job, no hold");

        power.jobs_changed(&[remux(JobState::Queued)]);
        assert!(power.state().held);
        power.jobs_changed(&[remux(JobState::Running)]);
        power.jobs_changed(&[remux(JobState::Running)]);
        assert_eq!(
            count.made.load(Ordering::SeqCst),
            1,
            "one hold for the whole run"
        );

        power.jobs_changed(&[remux(JobState::Succeeded), remux(JobState::Failed)]);
        assert!(!power.state().held);
        assert_eq!(count.living.load(Ordering::SeqCst), 0, "the hold ended");
    }

    #[test]
    fn switching_the_setting_holds_or_lets_go_at_once() {
        let (power, count, _) = power(false);
        power.jobs_changed(&[remux(JobState::Running)]);
        assert!(!power.state().held, "off until the setting is applied");

        assert!(power.set_keep_awake(true).held);
        assert!(!power.set_keep_awake(false).held);
        assert_eq!(count.living.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_hold_that_fails_is_reported_until_switched_off() {
        let (power, _, told) = power(true);
        power.set_keep_awake(true);
        power.jobs_changed(&[remux(JobState::Running)]);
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
        power.jobs_changed(&[remux(JobState::Running)]);
        let before = told.lock().unwrap().len();
        power.jobs_changed(&[remux(JobState::Running)]);
        assert_eq!(told.lock().unwrap().len(), before);
    }

    #[test]
    fn the_action_comes_once_after_the_last_remux_and_holds_the_pc_until_then() {
        let s = setup(false, false, SHORT);
        s.power.set_after_jobs(AfterJobs::ShutDown);
        s.power
            .jobs_changed(&[remux(JobState::Running), remux(JobState::Queued)]);
        s.power
            .jobs_changed(&[remux(JobState::Succeeded), remux(JobState::Running)]);
        assert!(s.power.state().countdown.is_none(), "not while one is left");

        s.power
            .jobs_changed(&[remux(JobState::Succeeded), remux(JobState::Failed)]);
        let countdown = s.power.state().countdown.unwrap();
        assert_eq!(countdown.action, AfterJobs::ShutDown);
        assert!(
            s.power.state().held,
            "held during the countdown, setting off"
        );

        let (how, held) = s.acted.recv_timeout(LONG_ENOUGH).unwrap();
        assert_eq!(how, PowerOff::ShutDown);
        assert!(held, "held while the action runs");
        assert!(s.acted.recv_timeout(NOT_IN).is_err(), "only once");
        let state = s.power.state();
        assert!(state.countdown.is_none());
        assert!(!state.held);
        assert_eq!(s.count.living.load(Ordering::SeqCst), 0);
    }

    /// "Add track" in Audio sync ran unseen by "After jobs": the PC stayed on after it (D167).
    #[test]
    fn an_added_audio_track_brings_the_action_too() {
        let s = setup(false, false, SHORT);
        s.power.set_after_jobs(AfterJobs::Sleep);
        s.power
            .jobs_changed(&[job(audio_merge::JOB_KIND, JobState::Running)]);
        assert!(s.power.state().countdown.is_none());
        s.power
            .jobs_changed(&[job(audio_merge::JOB_KIND, JobState::Succeeded)]);
        let (how, _) = s.acted.recv_timeout(LONG_ENOUGH).unwrap();
        assert_eq!(how, PowerOff::Sleep);
    }

    #[test]
    fn an_analysis_alone_brings_no_action() {
        let s = setup(false, false, SHORT);
        s.power.set_after_jobs(AfterJobs::Sleep);
        s.power.jobs_changed(&[analysis(JobState::Running)]);
        s.power.jobs_changed(&[analysis(JobState::Succeeded)]);
        assert!(s.power.state().countdown.is_none());
        assert!(s.acted.recv_timeout(NOT_IN).is_err());
    }

    /// D134 addendum: a subtitle export writes only an SRT and brings no action.
    #[test]
    fn an_export_alone_brings_no_action() {
        let s = setup(false, false, SHORT);
        s.power.set_after_jobs(AfterJobs::Sleep);
        s.power
            .jobs_changed(&[job(crate::extract::JOB_KIND, JobState::Running)]);
        s.power
            .jobs_changed(&[job(crate::extract::JOB_KIND, JobState::Succeeded)]);
        assert!(s.power.state().countdown.is_none());
        assert!(s.acted.recv_timeout(NOT_IN).is_err());
    }

    #[test]
    fn the_action_waits_for_an_analysis_beside_the_remux() {
        let s = setup(false, false, SHORT);
        s.power.set_after_jobs(AfterJobs::Sleep);
        s.power
            .jobs_changed(&[remux(JobState::Running), analysis(JobState::Running)]);
        s.power
            .jobs_changed(&[remux(JobState::Succeeded), analysis(JobState::Running)]);
        assert!(s.power.state().countdown.is_none());
        s.power
            .jobs_changed(&[remux(JobState::Succeeded), analysis(JobState::Succeeded)]);
        assert_eq!(
            s.acted.recv_timeout(LONG_ENOUGH).unwrap().0,
            PowerOff::Sleep
        );
    }

    #[test]
    fn a_new_job_cancel_or_nothing_stop_the_countdown() {
        let s = setup(false, false, Duration::from_millis(200));
        s.power.set_after_jobs(AfterJobs::Hibernate);
        let run = |s: &Setup| {
            s.power.jobs_changed(&[remux(JobState::Running)]);
            s.power.jobs_changed(&[remux(JobState::Succeeded)]);
            assert!(s.power.state().countdown.is_some());
        };

        run(&s);
        s.power.jobs_changed(&[analysis(JobState::Queued)]);
        assert!(s.power.state().countdown.is_none(), "a new job");
        s.power.jobs_changed(&[analysis(JobState::Succeeded)]);
        assert!(s.power.state().countdown.is_none(), "no remux since");

        run(&s);
        assert!(s.power.cancel().countdown.is_none(), "Cancel");

        run(&s);
        assert!(
            s.power
                .set_after_jobs(AfterJobs::Nothing)
                .countdown
                .is_none(),
            "Nothing"
        );

        assert!(s.acted.recv_timeout(Duration::from_millis(500)).is_err());
        assert!(!s.power.state().held);
    }

    #[test]
    fn act_now_skips_the_rest_and_a_failure_is_kept() {
        let s = setup(false, true, Duration::from_secs(60));
        s.power.set_after_jobs(AfterJobs::Hibernate);
        assert!(s.power.act_now().is_err(), "nothing waits");
        s.power.jobs_changed(&[remux(JobState::Running)]);
        s.power.jobs_changed(&[remux(JobState::Succeeded)]);

        let state = s.power.act_now().unwrap();
        assert_eq!(s.acted.try_recv().unwrap().0, PowerOff::Hibernate);
        assert!(state.countdown.is_none());
        assert_eq!(state.after_error.as_deref(), Some("hibernation is off"));
        assert!(
            s.acted.recv_timeout(NOT_IN).is_err(),
            "the countdown's thread ended"
        );

        s.power.jobs_changed(&[remux(JobState::Running)]);
        s.power.jobs_changed(&[remux(JobState::Succeeded)]);
        assert_eq!(
            s.power.state().after_error,
            None,
            "a new countdown clears it"
        );
    }

    #[test]
    fn a_waiting_countdown_takes_a_changed_action() {
        let s = setup(false, false, Duration::from_millis(100));
        s.power.set_after_jobs(AfterJobs::ShutDown);
        s.power.jobs_changed(&[remux(JobState::Running)]);
        s.power.jobs_changed(&[remux(JobState::Succeeded)]);
        s.power.set_after_jobs(AfterJobs::Sleep);
        assert_eq!(
            s.acted.recv_timeout(LONG_ENOUGH).unwrap().0,
            PowerOff::Sleep
        );
    }

    #[test]
    fn an_action_the_system_does_not_offer_starts_no_countdown_and_says_why() {
        let s = setup_offering(
            false,
            false,
            SHORT,
            Offer::Unavailable {
                reason: "Hibernation is turned off".to_owned(),
            },
        );
        s.power.set_after_jobs(AfterJobs::Hibernate);
        s.power.jobs_changed(&[remux(JobState::Running)]);
        s.power.jobs_changed(&[remux(JobState::Succeeded)]);
        let state = s.power.state();
        assert!(state.countdown.is_none());
        assert_eq!(
            state.after_error.as_deref(),
            Some("Hibernation is not available: Hibernation is turned off")
        );
        assert!(!state.held);
        assert!(s.acted.recv_timeout(NOT_IN).is_err());
    }

    #[test]
    fn an_action_that_asks_first_still_counts_down() {
        let s = setup_offering(false, false, SHORT, Offer::AskFirst);
        s.power.set_after_jobs(AfterJobs::Sleep);
        s.power.jobs_changed(&[remux(JobState::Running)]);
        s.power.jobs_changed(&[remux(JobState::Succeeded)]);
        assert_eq!(
            s.acted.recv_timeout(LONG_ENOUGH).unwrap().0,
            PowerOff::Sleep
        );
    }

    /// Waits until `n` events were logged, or a while.
    fn events_after(s: &Setup, n: usize) -> Vec<String> {
        let until = Instant::now() + LONG_ENOUGH;
        while s.events.lock().unwrap().len() < n && Instant::now() < until {
            thread::sleep(Duration::from_millis(10));
        }
        s.events.lock().unwrap().clone()
    }

    #[test]
    fn the_server_sleeps_once_after_the_last_remux_before_the_pc_action() {
        let s = setup(false, false, SHORT);
        s.power.set_after_jobs(AfterJobs::ShutDown);
        s.power.set_after_jobs_server(Some(3));
        s.power.jobs_changed(&[remux(JobState::Running)]);
        s.power.jobs_changed(&[remux(JobState::Succeeded)]);
        let countdown = s.power.state().countdown.unwrap();
        assert_eq!(countdown.server, Some(3));
        assert_eq!(countdown.action, AfterJobs::ShutDown);

        assert_eq!(events_after(&s, 2), ["server 3", "ShutDown"]);
        thread::sleep(NOT_IN);
        assert_eq!(s.events.lock().unwrap().len(), 2, "only once");
        assert!(!s.power.state().held);
    }

    #[test]
    fn a_server_alone_counts_down_and_sleeps() {
        let s = setup(false, false, SHORT);
        assert_eq!(
            s.power.set_after_jobs_server(Some(7)).after_jobs_server,
            Some(7)
        );
        s.power.jobs_changed(&[remux(JobState::Running)]);
        s.power.jobs_changed(&[remux(JobState::Succeeded)]);
        let countdown = s.power.state().countdown.unwrap();
        assert_eq!(countdown.action, AfterJobs::Nothing);
        assert!(s.power.state().held, "held during the countdown");
        assert_eq!(events_after(&s, 1), ["server 7"], "held while it sleeps");
        assert!(s.acted.recv_timeout(NOT_IN).is_err(), "no PC action");
    }

    #[test]
    fn a_server_that_does_not_sleep_is_reported_and_the_pc_action_still_comes() {
        let s = build(false, false, true, SHORT, Offer::Available);
        s.power.set_after_jobs(AfterJobs::Sleep);
        s.power.set_after_jobs_server(Some(3));
        s.power.jobs_changed(&[remux(JobState::Running)]);
        s.power.jobs_changed(&[remux(JobState::Succeeded)]);
        assert_eq!(
            s.acted.recv_timeout(LONG_ENOUGH).unwrap().0,
            PowerOff::Sleep
        );
        assert_eq!(events_after(&s, 2), ["server 3", "Sleep"]);
        let until = Instant::now() + LONG_ENOUGH;
        while s.power.state().countdown.is_some() || s.power.state().held {
            assert!(Instant::now() < until, "the action ends");
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(
            s.power.state().after_error.as_deref(),
            Some("The server did not go to sleep: NAS is offline")
        );
    }

    #[test]
    fn keep_on_stops_a_countdown_only_when_nothing_else_is_chosen() {
        let s = setup(false, false, Duration::from_millis(200));
        s.power.set_after_jobs_server(Some(3));
        s.power.jobs_changed(&[remux(JobState::Running)]);
        s.power.jobs_changed(&[remux(JobState::Succeeded)]);
        assert!(
            s.power.set_after_jobs_server(None).countdown.is_none(),
            "nothing left"
        );

        s.power.set_after_jobs(AfterJobs::Hibernate);
        s.power.set_after_jobs_server(Some(3));
        s.power.jobs_changed(&[remux(JobState::Running)]);
        s.power.jobs_changed(&[remux(JobState::Succeeded)]);
        let state = s.power.set_after_jobs_server(None);
        assert_eq!(state.countdown.unwrap().server, None, "the action stays");
        assert_eq!(
            s.acted.recv_timeout(LONG_ENOUGH).unwrap().0,
            PowerOff::Hibernate
        );
        assert_eq!(events_after(&s, 1), ["Hibernate"]);
    }

    #[test]
    fn a_pc_action_the_system_does_not_offer_still_lets_the_server_sleep() {
        let s = setup_offering(
            false,
            false,
            SHORT,
            Offer::Unavailable {
                reason: "Hibernation is turned off".to_owned(),
            },
        );
        s.power.set_after_jobs(AfterJobs::Hibernate);
        s.power.set_after_jobs_server(Some(3));
        s.power.jobs_changed(&[remux(JobState::Running)]);
        s.power.jobs_changed(&[remux(JobState::Succeeded)]);
        let state = s.power.state();
        assert_eq!(state.countdown.unwrap().action, AfterJobs::Nothing);
        assert_eq!(
            state.after_error.as_deref(),
            Some("Hibernation is not available: Hibernation is turned off")
        );
        assert_eq!(events_after(&s, 1), ["server 3"]);
        assert!(s.acted.recv_timeout(NOT_IN).is_err());
    }
}
