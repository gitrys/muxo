//! Keeping the PC awake (D133), putting it to sleep or off (D134), and what it offers.

use super::*;

/// Keeps the system from sleeping while it lives (D133); the screen may still turn off. Dropping it
/// lets the system sleep again.
///
/// Windows: a thread of its own asks with `SetThreadExecutionState`, which holds only for the
/// thread that asked, and waits there until the guard drops. Linux: `systemd-inhibit` holds a
/// sleep lock while `cat` reads Muxo's pipe, so the lock also ends when Muxo ends unexpectedly.
#[derive(Debug)]
pub struct KeepAwake {
    #[cfg(windows)]
    stop: Option<std::sync::mpsc::Sender<()>>,
    #[cfg(windows)]
    thread: Option<thread::JoinHandle<()>>,
    #[cfg(not(windows))]
    child: std::process::Child,
}

/// The system's state for the calling thread (Windows); returns the state before, 0 on failure.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to keep the system awake; the call gets only flags (D133)"
)]
fn set_thread_execution_state(flags: u32) -> u32 {
    // SAFETY: the call takes a number and returns one; it reads or writes no memory of Muxo's.
    unsafe { windows_sys::Win32::System::Power::SetThreadExecutionState(flags) }
}

/// Keeps the system awake until the returned guard drops (D133). `why` is shown by the system
/// where it lists who keeps it awake (Linux: `systemd-inhibit --list`).
#[cfg(windows)]
pub fn keep_awake(_why: &str) -> Result<KeepAwake, AppError> {
    use std::sync::mpsc;
    use windows_sys::Win32::System::Power::{ES_CONTINUOUS, ES_SYSTEM_REQUIRED};
    let (stop, stopped) = mpsc::channel::<()>();
    let (ready, started) = mpsc::channel::<bool>();
    let thread = thread::Builder::new()
        .name("muxo-keep-awake".to_owned())
        .spawn(move || {
            let held = set_thread_execution_state(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) != 0;
            let _ = ready.send(held);
            if held {
                // Until the guard drops its sender.
                let _ = stopped.recv();
                set_thread_execution_state(ES_CONTINUOUS);
            }
        })
        .map_err(|e| AppError::Internal(format!("Keeping the PC awake failed: {e}.")))?;
    if started.recv().unwrap_or(false) {
        Ok(KeepAwake {
            stop: Some(stop),
            thread: Some(thread),
        })
    } else {
        let _ = thread.join();
        Err(AppError::Internal(
            "Windows did not take the request to keep the PC awake.".to_owned(),
        ))
    }
}

/// Keeps the system awake until the returned guard drops (D133). `why` is shown by the system
/// where it lists who keeps it awake (Linux: `systemd-inhibit --list`).
#[cfg(not(windows))]
pub fn keep_awake(why: &str) -> Result<KeepAwake, AppError> {
    let mut child = Command::new("systemd-inhibit")
        .args([
            "--what=sleep",
            "--mode=block",
            "--who=Muxo",
            &format!("--why={why}"),
            "cat",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        // Says why when it fails; nothing while the lock holds, so the pipe never fills.
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            AppError::ToolFailed(format!(
                "systemd-inhibit could not be started ({e}); the PC may sleep while jobs run."
            ))
        })?;
    // Without logind, or when polkit refuses (a session that is not the active one, as under
    // WSL), it ends at once; a lock that holds never ends by itself.
    let until = Instant::now() + Duration::from_millis(300);
    while Instant::now() < until {
        if let Ok(Some(status)) = child.try_wait() {
            let mut reason = String::new();
            if let Some(mut stderr) = child.stderr.take() {
                let _ = stderr.read_to_string(&mut reason);
            }
            let reason = reason.lines().next().unwrap_or("").trim();
            let reason = if reason.is_empty() {
                status.to_string()
            } else {
                reason.to_owned()
            };
            return Err(AppError::ToolFailed(format!(
                "systemd-inhibit refused ({reason}); the PC may sleep while jobs run."
            )));
        }
        thread::sleep(Duration::from_millis(30));
    }
    Ok(KeepAwake { child })
}

impl Drop for KeepAwake {
    #[cfg(windows)]
    fn drop(&mut self) {
        self.stop.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }

    #[cfg(not(windows))]
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What the PC does when all jobs are done (D134).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerOff {
    ShutDown,
    Hibernate,
    Sleep,
}

/// Puts Windows to sleep (`hibernate` false) or into hibernation; returns after the PC wakes.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to put the PC to sleep; the call gets only three booleans \
              (D134)"
)]
fn set_suspend_state(hibernate: bool) -> Result<(), AppError> {
    // SAFETY: the call takes three booleans and returns one; it reads or writes no memory of
    // Muxo's.
    let done =
        unsafe { windows_sys::Win32::System::Power::SetSuspendState(hibernate, false, false) };
    if done {
        Ok(())
    } else {
        Err(AppError::ToolFailed(format!(
            "Windows did not {}: {}.",
            if hibernate {
                "hibernate"
            } else {
                "go to sleep"
            },
            std::io::Error::last_os_error()
        )))
    }
}

/// Shuts the PC down, or puts it to sleep or into hibernation (D134). Sleep and hibernation
/// return once the PC is awake again.
#[cfg(windows)]
pub fn power_off(how: PowerOff) -> Result<(), AppError> {
    match how {
        PowerOff::Sleep => set_suspend_state(false),
        PowerOff::Hibernate => set_suspend_state(true),
        PowerOff::ShutDown => {
            // From System32, not from the PATH.
            let program = std::env::var_os("SystemRoot")
                .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
                .join("System32")
                .join("shutdown.exe");
            let output = run(&program, ["/s", "/t", "0"], Duration::from_secs(60))?;
            if output.exit_code == Some(0) {
                Ok(())
            } else {
                Err(AppError::ToolFailed(format!(
                    "Windows did not shut down: {}",
                    output.messages()
                )))
            }
        }
    }
}

/// Shuts the PC down, or puts it to sleep or into hibernation (D134), through logind
/// (`systemctl`); polkit decides whether the user may.
#[cfg(not(windows))]
pub fn power_off(how: PowerOff) -> Result<(), AppError> {
    let verb = match how {
        PowerOff::ShutDown => "poweroff",
        PowerOff::Hibernate => "hibernate",
        PowerOff::Sleep => "suspend",
    };
    let output = run(Path::new("systemctl"), [verb], Duration::from_secs(60))?;
    if output.exit_code == Some(0) {
        Ok(())
    } else {
        Err(AppError::ToolFailed(format!(
            "systemctl {verb} failed: {}",
            output.messages()
        )))
    }
}

/// Whether the system offers one of the actions after the jobs (D134 addendum 2). Says what the
/// system allows in principle; whether the call goes through shows only when it runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum Offer {
    Available,
    /// Linux: polkit asks for a password first, which nobody answers once the user has left.
    AskFirst,
    Unavailable {
        reason: String,
    },
    /// The system could not be asked; the action stays choosable.
    Unknown {
        reason: String,
    },
}

/// What the system offers of [`PowerOff`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PowerOffers {
    pub shut_down: Offer,
    pub hibernate: Offer,
    pub sleep: Offer,
}

impl PowerOffers {
    pub fn of(&self, how: PowerOff) -> &Offer {
        match how {
            PowerOff::ShutDown => &self.shut_down,
            PowerOff::Hibernate => &self.hibernate,
            PowerOff::Sleep => &self.sleep,
        }
    }
}

/// Whether Windows allows shutting down, hibernating and sleeping (S1 to S3).
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to ask which power states the PC offers; the calls take \
              nothing and return a boolean (D134)"
)]
fn power_allowed() -> (bool, bool, bool) {
    use windows_sys::Win32::System::Power::{
        IsPwrHibernateAllowed, IsPwrShutdownAllowed, IsPwrSuspendAllowed,
    };
    // SAFETY: the calls take no arguments and return a boolean; they read or write no memory of
    // Muxo's.
    unsafe {
        (
            IsPwrShutdownAllowed(),
            IsPwrHibernateAllowed(),
            IsPwrSuspendAllowed(),
        )
    }
}

/// What this PC offers of [`PowerOff`] now (D134 addendum 2); hibernation can be turned off while
/// Muxo runs, so ask again before it counts.
#[cfg(windows)]
pub fn power_offers() -> PowerOffers {
    let (shut_down, hibernate, sleep) = power_allowed();
    let offer = |allowed: bool, reason: &str| {
        if allowed {
            Offer::Available
        } else {
            Offer::Unavailable {
                reason: reason.to_owned(),
            }
        }
    };
    PowerOffers {
        shut_down: offer(shut_down, "Windows does not allow shutting down this PC."),
        hibernate: offer(
            hibernate,
            "Hibernation is turned off on this PC (an administrator can turn it on with \
             \"powercfg /h on\").",
        ),
        sleep: offer(
            sleep,
            "This PC has no sleep state Muxo can start (S1 to S3); Modern Standby is not started \
             this way.",
        ),
    }
}

/// What this system offers of [`PowerOff`] now (D134 addendum 2), as logind answers
/// (`busctl call … CanPowerOff`, `CanHibernate`, `CanSuspend`).
#[cfg(not(windows))]
pub fn power_offers() -> PowerOffers {
    let ask = |method: &str, what: &str| -> Offer {
        let output = run(
            Path::new("busctl"),
            [
                "call",
                "org.freedesktop.login1",
                "/org/freedesktop/login1",
                "org.freedesktop.login1.Manager",
                method,
            ],
            Duration::from_secs(5),
        );
        match output {
            Ok(output) if output.exit_code == Some(0) => {
                offer_from_logind(&String::from_utf8_lossy(&output.stdout), what)
            }
            Ok(output) => Offer::Unknown {
                reason: format!("logind gave no answer: {}", output.messages()),
            },
            Err(e) => Offer::Unknown {
                reason: format!("logind could not be asked: {e}"),
            },
        }
    };
    PowerOffers {
        shut_down: ask("CanPowerOff", "shut down"),
        hibernate: ask("CanHibernate", "hibernate"),
        sleep: ask("CanSuspend", "sleep"),
    }
}

/// logind's answer to `Can…` as busctl prints it (`s "yes"`): yes, challenge (polkit asks
/// first), no, na (the system cannot). `what` names the action for the reason, e.g. "sleep".
pub fn offer_from_logind(answer: &str, what: &str) -> Offer {
    let word = answer.split('"').nth(1).unwrap_or("").trim();
    match word {
        "yes" => Offer::Available,
        "challenge" => Offer::AskFirst,
        "no" => Offer::Unavailable {
            reason: format!("This user may not {what} the system (logind: no)."),
        },
        "na" => Offer::Unavailable {
            reason: format!("This system cannot {what} (logind: na)."),
        },
        _ => Offer::Unknown {
            reason: format!("logind answered \"{}\".", answer.trim()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logind_answers_become_offers() {
        assert_eq!(offer_from_logind("s \"yes\"\n", "sleep"), Offer::Available);
        assert_eq!(
            offer_from_logind("s \"challenge\"\n", "sleep"),
            Offer::AskFirst
        );
        assert_eq!(
            offer_from_logind("s \"na\"\n", "hibernate"),
            Offer::Unavailable {
                reason: "This system cannot hibernate (logind: na).".to_owned()
            }
        );
        assert!(matches!(
            offer_from_logind("s \"no\"", "shut down"),
            Offer::Unavailable { reason } if reason.contains("may not shut down")
        ));
        assert!(matches!(
            offer_from_logind("", "sleep"),
            Offer::Unknown { .. }
        ));
    }

    /// The system answers (D134 addendum 2). What it offers depends on the PC, so this checks
    /// only that it answers and prints it; shutting down is offered everywhere Muxo runs.
    #[cfg(windows)]
    #[test]
    fn windows_says_what_it_offers() {
        let offers = power_offers();
        eprintln!("{offers:?}");
        assert_eq!(offers.shut_down, Offer::Available);
    }

    /// logind answers for each action (D134 addendum 2); under WSL hibernation is "na".
    #[cfg(not(windows))]
    #[test]
    fn logind_says_what_it_offers() {
        let offers = power_offers();
        eprintln!("{offers:?}");
        for how in [PowerOff::ShutDown, PowerOff::Hibernate, PowerOff::Sleep] {
            assert!(
                !matches!(offers.of(how), Offer::Unknown { .. }),
                "{how:?}: {offers:?}"
            );
        }
    }

    /// Windows takes the request and the guard's thread ends when it drops (D133). Whether the
    /// system really stays awake only shows in `powercfg /requests`, which needs admin rights.
    #[cfg(windows)]
    #[test]
    fn keep_awake_is_taken_and_let_go() {
        let guard = keep_awake("test").unwrap();
        assert!(guard.thread.as_ref().is_some_and(|t| !t.is_finished()));
        drop(guard);
        let again = keep_awake("test").unwrap();
        drop(again);
    }

    /// Never a hold that is not one (D133): a guard means the lock shows in
    /// `systemd-inhibit --list` until it drops; a refusal (as under WSL, where polkit asks for a
    /// password) comes back as an error with the reason.
    #[cfg(not(windows))]
    #[test]
    fn keep_awake_holds_a_sleep_lock_or_says_why_not() {
        let listed = || {
            let out = Command::new("systemd-inhibit")
                .arg("--list")
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout).contains("muxo-test-keep-awake")
        };
        match keep_awake("muxo-test-keep-awake") {
            Ok(guard) => {
                assert!(listed(), "the lock is listed");
                drop(guard);
                assert!(!listed(), "the lock is gone");
            }
            Err(e) => {
                eprintln!("No sleep lock here: {e}");
                assert!(!listed());
                assert!(e.to_string().contains("refused"), "{e}");
            }
        }
    }
}
