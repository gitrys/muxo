//! Downloading an OpenSubtitles result (D187 part B): `POST /download` with the file's id (and
//! the token of a login when there is an account) gives a one-time link to the subtitle file. The
//! file goes into the same store as SubDL's archives (D72), as a ZIP with this one entry, so
//! taking, exporting and "Add to file" work as for SubDL and a second take within the hour is no
//! second download (OpenSubtitles counts each one).

use std::io::Write;

use serde::Serialize;
use serde_json::{Value, json};
use specta::Type;

use super::login::{Credentials, LoginStatus, Token};
use super::{API_HOST, OpenSubtitles, Request, SERVICE};
use crate::AppError;
use crate::online::{number, text};
use crate::tmdb::ApiKey;

/// Largest subtitle file taken; real ones are far below.
pub const MAX_FILE_BYTES: u64 = 5 * 1024 * 1024;
/// Subtitle formats Muxo adds (as D34); OpenSubtitles sends SRT unless asked for another.
const EXTENSIONS: &[&str] = &["srt", "ass", "ssa", "vtt"];

pub fn too_large() -> AppError {
    AppError::ToolFailed("The subtitle file is larger than 5 MB; Muxo does not take it.".to_owned())
}

/// The file id of a result link as the search gives it: `opensubtitles:<digits>`.
pub fn file_id_of(url: &str) -> Result<u32, AppError> {
    url.strip_prefix("opensubtitles:")
        .filter(|id| (1..=10).contains(&id.len()) && id.chars().all(|c| c.is_ascii_digit()))
        .and_then(|id| id.parse().ok())
        .ok_or_else(|| AppError::InvalidInput("This is no OpenSubtitles result.".to_owned()))
}

/// A host of OpenSubtitles: `opensubtitles.com`/`.org` or one below them.
fn is_opensubtitles_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    ["opensubtitles.com", "opensubtitles.org"]
        .iter()
        .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")))
}

/// The link of a download, only when it is `https` on a host of OpenSubtitles (no user, no port).
pub fn checked_file_link(link: &str) -> Result<&str, AppError> {
    let host = link
        .strip_prefix("https://")
        .and_then(|rest| rest.split(['/', '?', '#']).next());
    match host {
        Some(host) if !host.contains(['@', ':']) && is_opensubtitles_host(host) => Ok(link),
        _ => Err(AppError::ToolFailed(
            "OpenSubtitles sent a download link Muxo does not follow.".to_owned(),
        )),
    }
}

/// The name of the entry in the stored ZIP: OpenSubtitles' file name when it is a plain one with
/// a subtitle extension, else `<file id>.srt`.
pub fn entry_name(file_name: Option<&str>, file_id: u32) -> String {
    let base = file_name
        .map(|n| n.rsplit(['/', '\\']).next().unwrap_or(n).trim())
        .filter(|n| {
            !n.is_empty()
                && n.chars().count() <= 200
                && !n.starts_with('.')
                && !n.chars().any(|c| c.is_control() || "<>:\"|?*".contains(c))
        });
    match base {
        Some(name)
            if name
                .rsplit_once('.')
                .is_some_and(|(_, ext)| EXTENSIONS.iter().any(|e| e.eq_ignore_ascii_case(ext))) =>
        {
            name.to_owned()
        }
        _ => format!("{file_id}.srt"),
    }
}

/// `bytes` as a ZIP with the one entry `name`, the form the store keeps downloads in.
pub fn as_zip(name: &str, bytes: &[u8]) -> Result<Vec<u8>, AppError> {
    let failed = |e: &dyn std::fmt::Display| {
        AppError::Internal(format!("The downloaded subtitle could not be kept: {e}"))
    };
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file(name, zip::write::SimpleFileOptions::default())
        .map_err(|e| failed(&e))?;
    zip.write_all(bytes).map_err(|e| failed(&e))?;
    Ok(zip.finish().map_err(|e| failed(&e))?.into_inner())
}

/// The downloads of the day, as OpenSubtitles last said (login, `/infos/user` or a download).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OpenSubtitlesQuota {
    /// Downloads left; `None` before OpenSubtitles said.
    pub remaining: Option<u32>,
    /// Downloads a day; `None` when it did not say.
    pub allowed: Option<u32>,
    /// When the count starts again, as OpenSubtitles writes it.
    pub reset_at: Option<String>,
    /// The account's name; `None`: downloads without an account (counted per address).
    pub username: Option<String>,
    pub vip: bool,
}

/// A request with the account's token, to the host its login named.
fn user_request<'a>(
    path: &'a str,
    body: Option<&'a Value>,
    token: Option<&'a Token>,
) -> Request<'a> {
    Request {
        host: token.map_or(API_HOST, |t| t.host.as_str()),
        path,
        query: &[],
        body,
        token: token.map(|t| t.token.as_str()),
    }
}

impl OpenSubtitles {
    fn set_quota(&self, quota: OpenSubtitlesQuota) {
        *self
            .quota
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(quota);
    }

    /// The quota last read, `None` before any.
    pub fn quota(&self) -> Option<OpenSubtitlesQuota> {
        self.quota
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    pub fn login_status(&self) -> LoginStatus {
        self.login.status()
    }

    /// The account kept, as the keyring holds it (JSON), for a backup with keys (D201).
    pub fn saved_account(&self) -> Result<Option<String>, AppError> {
        self.login
            .credentials()
            .map(|account| {
                serde_json::to_string(&account).map_err(|e| {
                    AppError::Internal(format!("The account could not be written: {e}."))
                })
            })
            .transpose()
    }

    /// Keeps the account from a backup (`saved_account`'s form, D201), without logging in: the
    /// next download does.
    pub fn adopt_account(&self, account: &str) -> Result<LoginStatus, AppError> {
        let credentials: Credentials = serde_json::from_str(account).map_err(|_| {
            AppError::InvalidInput(
                "The OpenSubtitles account in the backup cannot be read.".to_owned(),
            )
        })?;
        self.login.adopt(credentials)
    }

    /// Logs in with OpenSubtitles (`POST /login`); the account's daily downloads come along.
    fn log_in(&self, credentials: &Credentials, key: &ApiKey) -> Result<Token, AppError> {
        let body = json!({ "username": credentials.username, "password": credentials.password });
        let (status, answer) = self.send(
            &Request {
                host: API_HOST,
                path: "/login",
                query: &[],
                body: Some(&body),
                token: None,
            },
            key,
        )?;
        match status {
            200..=299 => {}
            401 => {
                return Err(AppError::InvalidInput(
                    "OpenSubtitles does not accept this user name and password.".to_owned(),
                ));
            }
            403 => return Err(SERVICE.rejected()),
            429 => return Err(SERVICE.too_many()),
            status => {
                return Err(AppError::ToolFailed(format!(
                    "OpenSubtitles answered HTTP {status} to the login. Try again later."
                )));
            }
        }
        let json: Value = serde_json::from_str(&answer).map_err(|_| SERVICE.unreadable())?;
        let token = text(json.get("token")).ok_or_else(|| SERVICE.unreadable())?;
        // A login may name another host for this account; only one of OpenSubtitles counts.
        let host = text(json.get("base_url"))
            .map(|h| {
                h.trim_start_matches("https://")
                    .trim_end_matches('/')
                    .to_owned()
            })
            .filter(|h| !h.contains(['/', '@', ':']) && is_opensubtitles_host(h))
            .unwrap_or_else(|| API_HOST.to_owned());
        let user = json.get("user");
        self.set_quota(OpenSubtitlesQuota {
            remaining: user.and_then(|u| number(u.get("remaining_downloads"))),
            allowed: user.and_then(|u| number(u.get("allowed_downloads"))),
            reset_at: None,
            username: Some(credentials.username.clone()),
            vip: user.and_then(|u| u.get("vip")).and_then(Value::as_bool) == Some(true),
        });
        log::info!("OpenSubtitles: logged in");
        Ok(Token { token, host })
    }

    /// Checks the account with a login and keeps it (keyring, else this session).
    pub fn set_login(&self, username: &str, password: &str) -> Result<LoginStatus, AppError> {
        let credentials = Credentials::new(username, password)?;
        let key = self.keyed.key()?;
        let token = self.log_in(&credentials, &key)?;
        self.login.set(credentials, token)
    }

    /// Forgets the account; downloads go without one again.
    pub fn remove_login(&self) -> Result<LoginStatus, AppError> {
        let status = self.login.remove()?;
        *self
            .quota
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        Ok(status)
    }

    /// The token of the account, logging in when there is none yet; `None` without an account.
    fn token(&self, key: &ApiKey, fresh: bool) -> Result<Option<Token>, AppError> {
        let Some(credentials) = self.login.credentials() else {
            return Ok(None);
        };
        if !fresh && let Some(token) = self.login.token() {
            return Ok(Some(token));
        }
        let token = self.log_in(&credentials, key)?;
        self.login.set_token(Some(token.clone()));
        Ok(Some(token))
    }

    /// Sends `path` with the account's token, once more with a new login when the token is no
    /// longer taken (it lasts a day).
    fn send_as_user(
        &self,
        path: &str,
        body: Option<&Value>,
        key: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        let token = self.token(key, false)?;
        let answer = self.send(&user_request(path, body, token.as_ref()), key)?;
        if answer.0 == 401 && token.is_some() {
            log::info!("OpenSubtitles: the login ran out, logging in again");
            self.login.set_token(None);
            let token = self.token(key, true)?;
            return self.send(&user_request(path, body, token.as_ref()), key);
        }
        Ok(answer)
    }

    /// The day's downloads: with an account from `/infos/user`, without one the count the last
    /// download gave (`None` before any).
    pub fn account(&self) -> Result<Option<OpenSubtitlesQuota>, AppError> {
        let key = self.keyed.key()?;
        let Some(credentials) = self.login.credentials() else {
            return Ok(self.quota());
        };
        let (status, body) = self.send_as_user("/infos/user", None, &key)?;
        match status {
            200..=299 => {}
            403 => return Err(SERVICE.rejected()),
            429 => return Err(SERVICE.too_many()),
            status => {
                return Err(AppError::ToolFailed(format!(
                    "OpenSubtitles did not give the downloads left (HTTP {status})."
                )));
            }
        }
        let json: Value = serde_json::from_str(&body).map_err(|_| SERVICE.unreadable())?;
        let data = json.get("data").ok_or_else(|| SERVICE.unreadable())?;
        let before = self.quota();
        let quota = OpenSubtitlesQuota {
            remaining: number(data.get("remaining_downloads")),
            allowed: number(data.get("allowed_downloads")),
            reset_at: before.and_then(|q| q.reset_at),
            username: Some(credentials.username),
            vip: data.get("vip").and_then(Value::as_bool) == Some(true),
        };
        self.set_quota(quota.clone());
        Ok(Some(quota))
    }

    /// Downloads the subtitle of the result `url` and gives it as a ZIP with one entry, for the
    /// store of downloads ([`crate::subdl::Subdl::download_with`]). Counts as one download.
    pub fn fetch_file(&self, url: &str) -> Result<Vec<u8>, AppError> {
        let file_id = file_id_of(url)?;
        let key = self.keyed.key()?;
        let body = json!({ "file_id": file_id });
        let (status, answer) = self.send_as_user("/download", Some(&body), &key)?;
        let json: Option<Value> = serde_json::from_str(&answer).ok();
        let field = |name: &str| json.as_ref().and_then(|j| text(j.get(name)));
        let reset_at = field("reset_time_utc").or_else(|| field("reset_time"));
        match status {
            200..=299 => {}
            406 => {
                let before = self.quota();
                self.set_quota(OpenSubtitlesQuota {
                    remaining: Some(0),
                    reset_at: reset_at.clone(),
                    ..before.unwrap_or(OpenSubtitlesQuota {
                        remaining: None,
                        allowed: None,
                        reset_at: None,
                        username: self.login.credentials().map(|c| c.username),
                        vip: false,
                    })
                });
                let when = field("reset_time")
                    .map(|r| format!(" It starts again in {r}."))
                    .unwrap_or_default();
                return Err(AppError::ToolFailed(format!(
                    "OpenSubtitles' download limit for today is reached.{when}{}",
                    if self.login.credentials().is_none() {
                        " With an account (Settings › OpenSubtitles) you get more."
                    } else {
                        ""
                    }
                )));
            }
            401 => {
                return Err(AppError::InvalidInput(
                    "OpenSubtitles does not accept the account. Check it under Settings › OpenSubtitles."
                        .to_owned(),
                ));
            }
            403 => return Err(SERVICE.rejected()),
            404 | 410 => {
                return Err(AppError::InvalidInput(
                    "OpenSubtitles no longer has this subtitle.".to_owned(),
                ));
            }
            429 => return Err(SERVICE.too_many()),
            status => {
                return Err(AppError::ToolFailed(format!(
                    "OpenSubtitles answered HTTP {status} to the download. Try again later."
                )));
            }
        }
        let link = field("link").ok_or_else(|| SERVICE.unreadable())?;
        let link = checked_file_link(&link)?;
        let before = self.quota();
        self.set_quota(OpenSubtitlesQuota {
            remaining: json.as_ref().and_then(|j| number(j.get("remaining"))),
            allowed: before.as_ref().and_then(|q| q.allowed),
            reset_at,
            username: self.login.credentials().map(|c| c.username),
            vip: before.is_some_and(|q| q.vip),
        });
        let (status, bytes) = self.transport.fetch(link)?;
        if !(200..300).contains(&status) {
            return Err(AppError::ToolFailed(format!(
                "OpenSubtitles answered HTTP {status} for the subtitle file. Try again later."
            )));
        }
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_FILE_BYTES {
            return Err(too_large());
        }
        if bytes.is_empty() {
            return Err(AppError::ToolFailed(
                "OpenSubtitles sent an empty subtitle file. Try again later.".to_owned(),
            ));
        }
        log::info!("OpenSubtitles download: {} KB", bytes.len().div_ceil(1024));
        as_zip(&entry_name(field("file_name").as_deref(), file_id), &bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_opensubtitles_results_and_links() {
        assert_eq!(file_id_of("opensubtitles:123").unwrap(), 123);
        for bad in [
            "opensubtitles:",
            "opensubtitles:12a",
            "/subtitle/1.zip",
            "opensubtitles:12345678901",
        ] {
            assert!(file_id_of(bad).is_err(), "{bad}");
        }
        assert!(
            checked_file_link("https://www.opensubtitles.com/download/AB/subfile/x.srt").is_ok()
        );
        assert!(checked_file_link("https://dl.opensubtitles.org/x").is_ok());
        for bad in [
            "http://www.opensubtitles.com/x",
            "https://opensubtitles.com.evil.example/x",
            "https://evil.example/opensubtitles.com",
            "https://user@www.opensubtitles.com/x",
            "https://www.opensubtitles.com:8443/x",
            "https://notopensubtitles.com/x",
        ] {
            assert!(checked_file_link(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_entry_keeps_a_plain_subtitle_name() {
        assert_eq!(entry_name(Some("Inception.en.srt"), 5), "Inception.en.srt");
        assert_eq!(entry_name(Some("dir/Film.ASS"), 5), "Film.ASS");
        assert_eq!(entry_name(Some("Film.txt"), 5), "5.srt");
        assert_eq!(entry_name(Some("a?b.srt"), 5), "5.srt");
        assert_eq!(entry_name(Some(".srt"), 5), "5.srt");
        assert_eq!(entry_name(None, 7), "7.srt");
    }

    #[test]
    fn the_file_is_kept_as_a_zip_of_one_entry() {
        let bytes = as_zip("Film.en.srt", b"1\n00:00:01,000 --> 00:00:02,000\nHi\n").unwrap();
        assert!(bytes.starts_with(b"PK"));
        let dir = std::env::temp_dir().join(format!("muxo-test-oszip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.zip");
        std::fs::write(&path, &bytes).unwrap();
        let entries = crate::folders::archive::zip_files(&path).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "Film.en.srt");
        let _ = std::fs::remove_dir_all(dir);
    }
}
