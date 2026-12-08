//! Whether a newer Muxo is out (D177): at start at most once a day unless switched off, and on
//! "Check now" in Settings › About. Muxo asks GitHub for the newest published release of
//! `gitrys/muxo` over the transport of the tool installer (HTTPS to fixed hosts, D15) and only
//! points to its page; nothing is downloaded or replaced.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::tool_install::Transport;
use crate::tools::is_newer;

/// GitHub's newest published release; drafts and pre-releases are left out by GitHub.
pub const LATEST_URL: &str = "https://api.github.com/repos/gitrys/muxo/releases/latest";

/// The page of one release, with its notes and the ZIP; the version is added after the `v`.
const RELEASE_PAGE: &str = "https://github.com/gitrys/muxo/releases/tag/v";

/// At start Muxo asks at most this often.
pub const CHECK_EVERY_SECS: f64 = 24.0 * 60.0 * 60.0;

/// What Muxo keeps about the search for a newer version (saved in the settings).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase", default)]
pub struct AppUpdateState {
    /// Look at start, at most once a day; on unless switched off.
    pub check_at_start: bool,
    /// When Muxo last asked, in seconds since 1970; `None` before the first time.
    pub checked_at: Option<f64>,
    /// The newest version found, without the `v`.
    pub latest: Option<String>,
    /// Why the last search failed; `None` when it worked.
    pub error: Option<String>,
}

impl Default for AppUpdateState {
    fn default() -> Self {
        AppUpdateState {
            check_at_start: true,
            checked_at: None,
            latest: None,
            error: None,
        }
    }
}

/// The search as the window shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdate {
    pub state: AppUpdateState,
    /// The version of this build.
    pub current: String,
    /// The newest version found is newer than this build.
    pub newer: bool,
    /// Muxo asked just now; false when the search was switched off or done within a day.
    pub checked_now: bool,
}

impl AppUpdate {
    pub fn of(state: AppUpdateState, current: &str, checked_now: bool) -> AppUpdate {
        let newer = state
            .latest
            .as_deref()
            .is_some_and(|latest| is_newer(latest, current));
        AppUpdate {
            state,
            current: current.to_owned(),
            newer,
            checked_now,
        }
    }

    /// The page of the newer release, when there is one.
    pub fn release_page(&self) -> Option<String> {
        if !self.newer {
            return None;
        }
        self.state.latest.as_deref().and_then(release_page)
    }
}

/// The version in a tag like `v0.8.0`: only numbers with dots, so nothing else is offered.
pub fn version_of_tag(tag: &str) -> Option<String> {
    let version = tag.strip_prefix('v')?;
    let numbers = version
        .split('.')
        .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
    numbers.then(|| version.to_owned())
}

/// The page of a release, built by Muxo from a checked version, never taken from an answer.
pub fn release_page(version: &str) -> Option<String> {
    version_of_tag(&format!("v{version}")).map(|version| format!("{RELEASE_PAGE}{version}"))
}

/// Asks GitHub for the newest published version.
pub fn latest_release(transport: &dyn Transport) -> Result<String, AppError> {
    #[derive(Deserialize)]
    struct Release {
        tag_name: String,
    }
    let json = transport.text(LATEST_URL)?;
    let release: Release = serde_json::from_str(&json).map_err(|_| {
        AppError::ToolFailed("GitHub's answer about the newest Muxo could not be read.".to_owned())
    })?;
    version_of_tag(&release.tag_name).ok_or_else(|| {
        AppError::ToolFailed(format!(
            "The newest Muxo on GitHub has the tag \"{}\", which is not a version.",
            release.tag_name
        ))
    })
}

/// Whether Muxo asks now: always when the user asks (`forced`); at start only when switched on
/// and the last search is a day old (or the clock went back since).
pub fn due(state: &AppUpdateState, now: f64, forced: bool) -> bool {
    forced
        || (state.check_at_start
            && state
                .checked_at
                .is_none_or(|at| now < at || now - at >= CHECK_EVERY_SECS))
}

/// Asks when it is due. Returns the state to keep and whether Muxo asked. A failed search keeps
/// the version found before and says why it failed.
pub fn check(
    state: AppUpdateState,
    transport: &dyn Transport,
    now: f64,
    forced: bool,
) -> (AppUpdateState, bool) {
    if !due(&state, now, forced) {
        return (state, false);
    }
    let mut next = state;
    next.checked_at = Some(now);
    match latest_release(transport) {
        Ok(version) => {
            next.latest = Some(version);
            next.error = None;
        }
        Err(e) => next.error = Some(e.to_string()),
    }
    (next, true)
}

/// Seconds since 1970, as `checked_at` keeps them.
pub fn now_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Mutex;
    use std::sync::atomic::AtomicBool;

    use super::*;
    use crate::tool_install;

    /// Answers the release list with `answer` and counts the questions.
    struct Fake {
        answer: Result<String, String>,
        asked: Mutex<u32>,
    }

    impl Fake {
        fn tag(tag: &str) -> Fake {
            Fake {
                answer: Ok(format!(
                    r#"{{"tag_name":"{tag}","html_url":"https://example.org/"}}"#
                )),
                asked: Mutex::new(0),
            }
        }

        fn failing(message: &str) -> Fake {
            Fake {
                answer: Err(message.to_owned()),
                asked: Mutex::new(0),
            }
        }

        fn asked(&self) -> u32 {
            *self.asked.lock().unwrap()
        }
    }

    impl Transport for Fake {
        fn text(&self, url: &str) -> Result<String, AppError> {
            tool_install::check_url(url)?;
            assert_eq!(url, LATEST_URL);
            *self.asked.lock().unwrap() += 1;
            self.answer.clone().map_err(AppError::ToolFailed)
        }

        fn download(
            &self,
            url: &str,
            _: &Path,
            _: &AtomicBool,
            _: &mut dyn FnMut(u64, Option<u64>),
        ) -> Result<(), AppError> {
            panic!("the update search downloads nothing, asked for {url}");
        }
    }

    const DAY: f64 = CHECK_EVERY_SECS;
    const HOUR: f64 = 60.0 * 60.0;

    #[test]
    fn reads_the_version_of_the_newest_release() {
        assert_eq!(latest_release(&Fake::tag("v0.8.0")).unwrap(), "0.8.0");
        assert_eq!(latest_release(&Fake::tag("v1.10.2")).unwrap(), "1.10.2");
    }

    #[test]
    fn refuses_a_tag_that_is_not_a_version() {
        for tag in ["nightly", "0.8.0", "v0.8.0-beta", "v", "v1..2"] {
            let error = latest_release(&Fake::tag(tag)).unwrap_err().to_string();
            assert!(error.contains("not a version"), "{tag}: {error}");
        }
        let unreadable = Fake {
            answer: Ok("<html>rate limited</html>".to_owned()),
            asked: Mutex::new(0),
        };
        assert!(
            latest_release(&unreadable)
                .unwrap_err()
                .to_string()
                .contains("could not be read")
        );
    }

    #[test]
    fn only_a_higher_version_is_newer() {
        let found = |latest: &str| AppUpdateState {
            latest: Some(latest.to_owned()),
            ..AppUpdateState::default()
        };
        assert!(AppUpdate::of(found("0.8.0"), "0.7.0", true).newer);
        assert!(AppUpdate::of(found("0.7.1"), "0.7.0", true).newer);
        assert!(!AppUpdate::of(found("0.7.0"), "0.7.0", true).newer);
        assert!(!AppUpdate::of(found("0.6.9"), "0.7.0", true).newer);
        assert!(!AppUpdate::of(AppUpdateState::default(), "0.7.0", true).newer);
    }

    #[test]
    fn the_release_page_is_built_from_the_version() {
        let found = AppUpdateState {
            latest: Some("0.8.0".to_owned()),
            ..AppUpdateState::default()
        };
        assert_eq!(
            AppUpdate::of(found.clone(), "0.7.0", false)
                .release_page()
                .as_deref(),
            Some("https://github.com/gitrys/muxo/releases/tag/v0.8.0")
        );
        assert_eq!(AppUpdate::of(found, "0.8.0", false).release_page(), None);
        assert_eq!(release_page("0.8.0/../../evil"), None);
    }

    #[test]
    fn asks_at_start_at_most_once_a_day_and_always_when_asked() {
        let now = 1_000_000_000.0;
        let checked = |ago: f64| AppUpdateState {
            checked_at: Some(now - ago),
            ..AppUpdateState::default()
        };
        assert!(due(&AppUpdateState::default(), now, false));
        assert!(!due(&checked(23.0 * HOUR), now, false));
        assert!(due(&checked(25.0 * HOUR), now, false));
        assert!(due(&checked(DAY), now, false));
        // The clock went back: ask again rather than wait for a day that never comes.
        assert!(due(&checked(-HOUR), now, false));
        let off = AppUpdateState {
            check_at_start: false,
            ..AppUpdateState::default()
        };
        assert!(!due(&off, now, false));
        assert!(due(&off, now, true));
        assert!(due(&checked(HOUR), now, true));
    }

    #[test]
    fn a_search_keeps_the_version_and_the_time() {
        let fake = Fake::tag("v0.8.0");
        let (state, asked) = check(AppUpdateState::default(), &fake, 500.0, false);
        assert!(asked);
        assert_eq!(fake.asked(), 1);
        assert_eq!(state.latest.as_deref(), Some("0.8.0"));
        assert_eq!(state.checked_at, Some(500.0));
        assert_eq!(state.error, None);

        // Within the day the start does not ask again.
        let (again, asked) = check(state.clone(), &fake, 500.0 + HOUR, false);
        assert!(!asked);
        assert_eq!(fake.asked(), 1);
        assert_eq!(again, state);
    }

    #[test]
    fn a_failed_search_says_why_and_keeps_what_was_found() {
        let before = AppUpdateState {
            latest: Some("0.7.0".to_owned()),
            checked_at: Some(0.0),
            ..AppUpdateState::default()
        };
        let fake = Fake::failing("api.github.com does not answer.");
        let (state, asked) = check(before, &fake, 2.0 * DAY, false);
        assert!(asked);
        assert_eq!(state.latest.as_deref(), Some("0.7.0"));
        assert_eq!(state.checked_at, Some(2.0 * DAY));
        assert_eq!(
            state.error.as_deref(),
            Some("api.github.com does not answer.")
        );

        // A later search that works clears the error.
        let (state, _) = check(state, &Fake::tag("v0.8.0"), 0.0, true);
        assert_eq!(state.error, None);
        assert_eq!(state.latest.as_deref(), Some("0.8.0"));
    }

    #[test]
    fn a_state_saved_without_some_fields_reads_with_defaults() {
        let state: AppUpdateState = serde_json::from_str(r#"{"latest":"0.8.0"}"#).unwrap();
        assert!(state.check_at_start);
        assert_eq!(state.latest.as_deref(), Some("0.8.0"));
    }
}
