//! Sends a changing state at a bounded rate (audit ta_07 P1-a, D36).
//!
//! Background work reports a change with [`Coalescer::soon`]; a sender thread then sends at once
//! after a quiet time, else at most once per interval, and always once after the last change.
//! A command calls [`Coalescer::now`], which sends before it returns, as before.
//!
//! The send function reads the current state itself, while the send lock is held. So sends never
//! overlap, and a newer state is never followed by an older one.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crate::AppError;

pub struct Coalescer {
    inner: Arc<Inner>,
}

struct Inner {
    send: Box<dyn Fn() + Send + Sync>,
    interval: Duration,
    /// Held while sending; the time of the last send.
    sending: Mutex<Option<Instant>>,
    flags: Mutex<Flags>,
    wake: Condvar,
}

struct Flags {
    /// A change since the last send.
    pending: bool,
    closed: bool,
}

impl Coalescer {
    /// Starts the sender thread. `send` reads the current state and sends it; it must not call
    /// back into this coalescer.
    pub fn start(
        name: &str,
        interval: Duration,
        send: impl Fn() + Send + Sync + 'static,
    ) -> Result<Coalescer, AppError> {
        let inner = Arc::new(Inner {
            send: Box::new(send),
            interval,
            sending: Mutex::new(None),
            flags: Mutex::new(Flags {
                pending: false,
                closed: false,
            }),
            wake: Condvar::new(),
        });
        thread::Builder::new()
            .name(format!("muxo-send-{name}"))
            .spawn({
                let inner = Arc::clone(&inner);
                move || inner.run()
            })
            .map_err(|e| AppError::Internal(format!("The sender thread could not start: {e}.")))?;
        Ok(Coalescer { inner })
    }

    /// Reports a change; the sender thread sends it soon. Takes no lock but its own, so it may be
    /// called while holding the lock of the state.
    pub fn soon(&self) {
        self.inner.lock_flags().pending = true;
        self.inner.wake.notify_all();
    }

    /// Sends the current state before it returns. Must not be called while holding the lock of
    /// the state, because sending takes it.
    pub fn now(&self) {
        self.inner.send(false);
    }
}

impl Drop for Coalescer {
    fn drop(&mut self) {
        self.inner.lock_flags().closed = true;
        self.inner.wake.notify_all();
    }
}

impl Inner {
    fn lock_flags(&self) -> MutexGuard<'_, Flags> {
        self.flags.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Sends the current state. With `only_pending`, only when a change is still unsent (a
    /// `now` in between may have sent it).
    fn send(&self, only_pending: bool) {
        let mut last = self.sending.lock().unwrap_or_else(PoisonError::into_inner);
        {
            let mut flags = self.lock_flags();
            if only_pending && !flags.pending {
                return;
            }
            // Cleared before reading: a change after this point sets it again and is sent later.
            flags.pending = false;
        }
        if catch_unwind(AssertUnwindSafe(|| (self.send)())).is_err() {
            log::error!("Sending a state stopped unexpectedly; the next change sends again.");
        }
        *last = Some(Instant::now());
    }

    fn run(&self) {
        loop {
            {
                let mut flags = self.lock_flags();
                while !flags.pending && !flags.closed {
                    flags = self
                        .wake
                        .wait(flags)
                        .unwrap_or_else(PoisonError::into_inner);
                }
                if flags.closed {
                    return;
                }
            }
            let last = *self.sending.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(last) = last {
                let wait = (last + self.interval).saturating_duration_since(Instant::now());
                if !wait.is_zero() {
                    thread::sleep(wait);
                }
            }
            self.send(true);
        }
    }
}

/// Sends the newest of a stream of values at a bounded rate (audit 2026-12-11 ta07 P1-a, D203):
/// for a state that is handed over whole each time instead of read when sending, such as the
/// job list. [`Latest::put`] keeps only the newest value; the sender thread sends it as
/// [`Coalescer`] does, and a value that was replaced before it went out is never sent.
pub struct Latest<T> {
    value: Arc<Mutex<Option<T>>>,
    coalescer: Coalescer,
}

impl<T: Send + 'static> Latest<T> {
    /// Starts the sender thread; `send` gets each value that goes out.
    pub fn start(
        name: &str,
        interval: Duration,
        send: impl Fn(T) + Send + Sync + 'static,
    ) -> Result<Latest<T>, AppError> {
        let value: Arc<Mutex<Option<T>>> = Arc::new(Mutex::new(None));
        let coalescer = Coalescer::start(name, interval, {
            let value = Arc::clone(&value);
            move || {
                let next = value.lock().unwrap_or_else(PoisonError::into_inner).take();
                if let Some(next) = next {
                    send(next);
                }
            }
        })?;
        Ok(Latest { value, coalescer })
    }

    /// Keeps `value` as the newest and lets the sender thread send it soon.
    pub fn put(&self, value: T) {
        *self.value.lock().unwrap_or_else(PoisonError::into_inner) = Some(value);
        self.coalescer.soon();
    }

    /// Sends the newest value before it returns, if it has not gone out yet.
    pub fn now(&self) {
        self.coalescer.now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A state, and a coalescer that records each value it sends from it.
    #[derive(Default)]
    struct Recorder {
        state: Arc<Mutex<u32>>,
        sent: Arc<Mutex<Vec<u32>>>,
    }

    impl Recorder {
        fn start(&self, interval: Duration) -> Coalescer {
            let state = Arc::clone(&self.state);
            let sent = Arc::clone(&self.sent);
            Coalescer::start("test", interval, move || {
                let value = *state.lock().unwrap();
                sent.lock().unwrap().push(value);
            })
            .unwrap()
        }

        fn set(&self, value: u32) {
            *self.state.lock().unwrap() = value;
        }

        fn sent(&self) -> Vec<u32> {
            self.sent.lock().unwrap().clone()
        }
    }

    fn wait_until(what: &str, condition: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(5);
        while !condition() {
            assert!(Instant::now() < end, "timed out waiting until {what}");
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn soon_after_a_quiet_time_sends_at_once() {
        let recorder = Recorder::default();
        let coalescer = recorder.start(Duration::from_secs(60));
        recorder.set(1);
        coalescer.soon();
        // Well below the interval: only the immediate send can arrive in time.
        wait_until("the first change is sent", || recorder.sent() == [1]);
    }

    #[test]
    fn many_changes_end_in_few_sends_and_the_last_state_always_arrives() {
        let recorder = Recorder::default();
        let coalescer = recorder.start(Duration::from_millis(300));
        recorder.set(1);
        coalescer.soon();
        wait_until("the first change is sent", || recorder.sent().len() == 1);

        // These all fall into the interval after that send: only the late send carries them.
        for value in 2..=50 {
            recorder.set(value);
            coalescer.soon();
        }
        wait_until("the last state is sent", || {
            recorder.sent().last() == Some(&50)
        });
        // One at once, one after the interval; a slow machine may split the burst once more.
        let sent = recorder.sent();
        assert!(sent.len() <= 3, "sent {sent:?}");
        assert!(
            sent.is_sorted(),
            "an older state followed a newer one: {sent:?}"
        );
    }

    #[test]
    fn now_sends_before_it_returns_and_restarts_the_interval() {
        let recorder = Recorder::default();
        let coalescer = recorder.start(Duration::from_secs(60));
        recorder.set(7);
        coalescer.now();
        assert_eq!(recorder.sent(), [7]);

        // Within the interval after `now`, a change waits instead of going out at once.
        recorder.set(8);
        coalescer.soon();
        thread::sleep(Duration::from_millis(200));
        assert_eq!(recorder.sent(), [7]);
    }

    #[test]
    fn latest_sends_only_the_newest_value_of_a_burst() {
        let sent = Arc::new(Mutex::new(Vec::new()));
        let latest = Latest::start("test-latest", Duration::from_millis(300), {
            let sent = Arc::clone(&sent);
            move |value: u32| sent.lock().unwrap().push(value)
        })
        .unwrap();
        latest.put(1);
        wait_until("the first value is sent", || {
            sent.lock().unwrap().len() == 1
        });
        // 1000 values within the interval, as one per analysed file: few sends, the last one last.
        for value in 2..=1000 {
            latest.put(value);
        }
        wait_until("the last value is sent", || {
            sent.lock().unwrap().last() == Some(&1000)
        });
        let sent = sent.lock().unwrap().clone();
        assert!(sent.len() <= 3, "sent {sent:?}");
        assert!(
            sent.is_sorted(),
            "an older value followed a newer one: {sent:?}"
        );
    }

    #[test]
    fn latest_now_sends_at_once_and_never_twice() {
        let sent = Arc::new(Mutex::new(Vec::new()));
        let latest = Latest::start("test-latest-now", Duration::from_secs(60), {
            let sent = Arc::clone(&sent);
            move |value: u32| sent.lock().unwrap().push(value)
        })
        .unwrap();
        latest.put(1);
        wait_until("the first value is sent", || {
            sent.lock().unwrap().len() == 1
        });
        // Within the interval a new value waits, until a command asks for it.
        latest.put(2);
        thread::sleep(Duration::from_millis(100));
        assert_eq!(*sent.lock().unwrap(), [1]);
        latest.now();
        assert_eq!(*sent.lock().unwrap(), [1, 2]);
        // Nothing new: `now` sends nothing, the waiting send finds nothing either.
        latest.now();
        assert_eq!(*sent.lock().unwrap(), [1, 2]);
    }
}
