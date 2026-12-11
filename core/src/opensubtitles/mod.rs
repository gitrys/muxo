//! Online subtitles from OpenSubtitles (D187): search by title, TMDB/IMDb id and, when switched
//! on, the video's hash; results cached in SQLite, the API key in the keyring (`secrets`). REST
//! API v1 (<https://opensubtitles.stoplight.io/docs/opensubtitles-api>).
//!
//! The results take the form of SubDL's (`SubdlResult`), so the tab shows both in one table, with
//! the same hints, "fits" and episode marks. The search form is SubDL's too (`SubdlQuery`).
//!
//! Privacy (as TMDB, D29, and SubDL, D71): title, year, type, season/episode, languages or an id
//! leave the computer, never a path or a file name; the video's hash only when the setting says
//! so (D187). The key goes as header `Api-Key`, never in a URL.

pub mod download;
pub mod hash;
mod login;

pub use login::LoginStatus;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use rusqlite::{OptionalExtension, params};
use serde_json::Value;

use crate::AppError;
use crate::db::{Db, TableMigrations};
use crate::language::LanguageTag;
use crate::secrets::{KeyStatus, SecretStore, Secrets};
use crate::subdl::{
    Fetched, FlagHints, OnlineSource, Reference, SeasonReference, SubdlQuery, SubdlResult,
    SubdlSubtitle, SubdlType, SuggestedFlags, mark_episodes, present,
};
use crate::tmdb::ApiKey;

/// The API's host; after a login OpenSubtitles may name another one (`base_url`, e.g. for VIPs).
pub const API_HOST: &str = "api.opensubtitles.com";
const NETWORK_TIMEOUT: Duration = Duration::from_secs(15);
/// Longest answer read; a page of results is far below.
const MAX_ANSWER_BYTES: u64 = 4 * 1024 * 1024;
/// A search loads its result pages up to this many, one request each. Fewer than SubDL's 5:
/// OpenSubtitles sends more per page and allows few requests per second.
pub const MAX_PAGES: u32 = 3;
/// How long a cached search counts (as SubDL's).
pub const CACHE_MAX_AGE_MS: i64 = crate::subdl::CACHE_MAX_AGE_MS;
/// Most searches kept; the oldest go first.
pub const CACHE_MAX_ENTRIES: u32 = crate::subdl::CACHE_MAX_ENTRIES;

pub const CACHE_MIGRATIONS: TableMigrations = TableMigrations {
    table: "opensubtitles_cache",
    steps: &["CREATE TABLE opensubtitles_cache (
        query TEXT PRIMARY KEY,
        result TEXT NOT NULL,
        fetched_at INTEGER NOT NULL
    );"],
};

/// A search as OpenSubtitles takes it: the parameters, sorted by name, without the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    parameters: Vec<(&'static str, String)>,
    /// The checked query, for the languages the groups are ordered by.
    pub query: SubdlQuery,
}

fn invalid(message: &str) -> AppError {
    AppError::InvalidInput(message.to_owned())
}

/// OpenSubtitles' codes for a language of the form (two letters, `DE`): lower case; Portuguese
/// and Chinese, which it keeps apart by region, both.
fn language_codes(code: &str) -> Vec<String> {
    match code.to_ascii_lowercase().as_str() {
        "pt" => vec!["pt-br".to_owned(), "pt-pt".to_owned()],
        "zh" => vec!["zh-cn".to_owned(), "zh-tw".to_owned()],
        other => vec![other.to_owned()],
    }
}

impl Search {
    /// The search for `query` (checked as SubDL's) and the video's hash, or why it cannot be
    /// sent. A film's TMDB/IMDb id goes as `tmdb_id`/`imdb_id`, a show's as `parent_…`, with
    /// season and episode; a title goes in lower case.
    pub fn new(query: &SubdlQuery, moviehash: Option<&str>) -> Result<Search, AppError> {
        let query = query.checked()?;
        if query.title.is_none() && query.tmdb_id.is_none() && query.imdb_id.is_none() {
            return Err(invalid(
                "Search OpenSubtitles by title, TMDB id or IMDb id.",
            ));
        }
        let mut out: Vec<(&'static str, String)> = Vec::new();
        let series = query.kind == Some(SubdlType::Tv);
        let imdb = query.imdb_id.as_deref().map(|id| {
            let digits = id.trim_start_matches("tt").trim_start_matches('0');
            if digits.is_empty() { "0" } else { digits }.to_owned()
        });
        if series {
            out.push(("type", "episode".to_owned()));
            if let Some(id) = query.tmdb_id {
                out.push(("parent_tmdb_id", id.to_string()));
            }
            if let Some(id) = imdb {
                out.push(("parent_imdb_id", id));
            }
            if let Some(season) = query.season {
                out.push(("season_number", season.to_string()));
            }
            if let Some(episode) = query.episode {
                out.push(("episode_number", episode.to_string()));
            }
        } else {
            if query.kind == Some(SubdlType::Movie) {
                out.push(("type", "movie".to_owned()));
            }
            if let Some(id) = query.tmdb_id {
                out.push(("tmdb_id", id.to_string()));
            }
            if let Some(id) = imdb {
                out.push(("imdb_id", id));
            }
        }
        if let Some(title) = &query.title {
            out.push(("query", title.to_lowercase()));
        }
        if let Some(year) = query.year {
            out.push(("year", year.to_string()));
        }
        let mut languages: Vec<String> = query
            .languages
            .iter()
            .flat_map(|l| language_codes(l))
            .collect();
        languages.sort();
        languages.dedup();
        if !languages.is_empty() {
            out.push(("languages", languages.join(",")));
        }
        if let Some(hash) = moviehash {
            if hash.len() != 16 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(invalid("The video's hash is not 16 hex digits."));
            }
            out.push(("moviehash", hash.to_ascii_lowercase()));
        }
        // OpenSubtitles asks for the parameters in alphabetical order (else it redirects).
        out.sort_by(|a, b| a.0.cmp(b.0));
        Ok(Search {
            parameters: out,
            query,
        })
    }

    pub fn parameters(&self) -> &[(&'static str, String)] {
        &self.parameters
    }

    fn cache_key(&self) -> String {
        serde_json::json!(self.parameters).to_string()
    }
}

/// Encodes a query value as OpenSubtitles wants it: space as `+`, else percent-encoded.
fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b',' => {
                out.push(char::from(byte));
            }
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// The query string of `query`, in its order.
pub fn query_string(query: &[(&str, String)]) -> String {
    query
        .iter()
        .map(|(name, value)| format!("{name}={}", encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

// --- Talking to OpenSubtitles ---------------------------------------------------------------

/// One request to the API: GET without `body`, else POST with it as JSON.
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    /// [`API_HOST`] or the one a login named.
    pub host: &'a str,
    /// Below `/api/v1`.
    pub path: &'a str,
    /// In this order.
    pub query: &'a [(&'a str, String)],
    pub body: Option<&'a Value>,
    /// The token of a login, sent as `Authorization: Bearer`.
    pub token: Option<&'a str>,
}

/// Talks to OpenSubtitles. The app uses [`HttpTransport`]; tests answer without a network.
pub trait OpenSubtitlesTransport: Send + Sync {
    /// Sends `request` with the key as header `Api-Key`; returns HTTP status and body.
    fn send(&self, request: &Request<'_>, key: &ApiKey) -> Result<(u16, String), AppError>;

    /// GETs a download link (checked by [`download::checked_file_link`]): HTTP status and at
    /// most [`download::MAX_FILE_BYTES`] bytes, else [`download::too_large`].
    fn fetch(&self, url: &str) -> Result<(u16, Vec<u8>), AppError>;
}

pub struct HttpTransport {
    agent: ureq::Agent,
    /// For the subtitle file of a download: no key goes there, at most 3 redirects.
    files: ureq::Agent,
}

/// OpenSubtitles wants an app name and version as user agent.
const USER_AGENT: &str = concat!("Muxo v", env!("CARGO_PKG_VERSION"));

impl Default for HttpTransport {
    fn default() -> Self {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(NETWORK_TIMEOUT))
            .timeout_recv_response(Some(NETWORK_TIMEOUT))
            .timeout_per_read(Some(NETWORK_TIMEOUT))
            .user_agent(USER_AGENT)
            .build();
        let files = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(3)
            .timeout_global(Some(download::FILE_TIMEOUT))
            .user_agent(USER_AGENT)
            .build();
        HttpTransport {
            agent: ureq::Agent::new_with_config(config),
            files: ureq::Agent::new_with_config(files),
        }
    }
}

impl OpenSubtitlesTransport for HttpTransport {
    fn send(&self, request: &Request<'_>, key: &ApiKey) -> Result<(u16, String), AppError> {
        let Request {
            host,
            path,
            query,
            body,
            token,
        } = *request;
        let url = if query.is_empty() {
            format!("https://{host}/api/v1{path}")
        } else {
            format!("https://{host}/api/v1{path}?{}", query_string(query))
        };
        let bearer = token.map(|t| format!("Bearer {t}"));
        let mask = |e: ureq::Error| unreachable(path, &e.to_string(), key, token);
        let response = match body {
            None => {
                let mut call = self
                    .agent
                    .get(url)
                    .header("Api-Key", key.as_str())
                    .header("Accept", "application/json");
                if let Some(bearer) = &bearer {
                    call = call.header("Authorization", bearer);
                }
                call.call().map_err(mask)?
            }
            Some(body) => {
                let mut call = self
                    .agent
                    .post(url)
                    .header("Api-Key", key.as_str())
                    .header("Accept", "application/json");
                if let Some(bearer) = &bearer {
                    call = call.header("Authorization", bearer);
                }
                call.header("Content-Type", "application/json")
                    .send(body.to_string())
                    .map_err(mask)?
            }
        };
        let status = response.status().as_u16();
        let body = response
            .into_body()
            .with_config()
            .limit(MAX_ANSWER_BYTES)
            .read_to_string()
            .map_err(|e| unreachable(path, &e.to_string(), key, token))?;
        Ok((status, body))
    }

    fn fetch(&self, url: &str) -> Result<(u16, Vec<u8>), AppError> {
        // The link holds a one-time ticket: never in a message or the log.
        let failed = |reason: &str| {
            AppError::ToolFailed(format!(
                "The subtitle file from OpenSubtitles could not be fetched: {reason}. Try again."
            ))
        };
        let response = self
            .files
            .get(url)
            .call()
            .map_err(|_| failed("the request failed"))?;
        let status = response.status().as_u16();
        match response
            .into_body()
            .with_config()
            .limit(download::MAX_FILE_BYTES)
            .read_to_vec()
        {
            Ok(bytes) => Ok((status, bytes)),
            Err(ureq::Error::BodyExceedsLimit(_)) => Err(download::too_large()),
            Err(_) => Err(failed("the answer broke off")),
        }
    }
}

/// Key and token go in headers, not the URL; a reason that holds one all the same is left out.
fn unreachable(path: &str, reason: &str, key: &ApiKey, token: Option<&str>) -> AppError {
    let reason = if reason.contains(key.as_str()) || token.is_some_and(|t| reason.contains(t)) {
        "the request failed"
    } else {
        reason
    };
    AppError::ToolFailed(format!(
        "OpenSubtitles is not reachable ({path}): {reason}. Check the internet connection and try again."
    ))
}

fn rejected() -> AppError {
    AppError::InvalidState(
        "OpenSubtitles rejected the API key. Check it under Settings › OpenSubtitles.".to_owned(),
    )
}

fn too_many() -> AppError {
    AppError::ToolFailed(
        "OpenSubtitles got too many requests. Wait a moment and try again.".to_owned(),
    )
}

fn unreadable() -> AppError {
    AppError::ToolFailed(
        "OpenSubtitles sent an answer Muxo cannot read. Try again later.".to_owned(),
    )
}

/// A number sent as number or text.
fn number(value: Option<&Value>) -> Option<u32> {
    match value? {
        Value::Number(n) => n.as_u64().and_then(|n| u32::try_from(n).ok()),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn text(value: Option<&Value>) -> Option<String> {
    value?
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn flag(value: Option<&Value>) -> bool {
    value.and_then(Value::as_bool) == Some(true)
}

/// The id of a file: `file_id`, or `id` as some answers name it.
fn file_id(file: &Value) -> Option<u32> {
    number(file.get("file_id")).or_else(|| number(file.get("id")))
}

/// One result. Subtitles in several files (one per CD) are left out: a download takes one file,
/// and such old uploads do not fit a single video.
fn parse_subtitle(item: &Value) -> Option<SubdlSubtitle> {
    let attributes = item.get("attributes")?;
    let files = attributes.get("files").and_then(Value::as_array)?;
    let [file] = files.as_slice() else {
        return None;
    };
    let file_id = file_id(file)?;
    let file_name = text(file.get("file_name")).unwrap_or_default();
    let language = text(attributes.get("language"));
    let language_name = language
        .as_deref()
        .and_then(LanguageTag::parse)
        .map(|tag| tag.display_name());
    let details = attributes.get("feature_details");
    let detail = |name: &str| details.and_then(|d| number(d.get(name))).filter(|n| *n > 0);
    let fps = match attributes.get("fps") {
        Some(Value::Number(n)) if n.as_f64().is_some_and(|f| f > 0.0) => Some(n.to_string()),
        other => text(other),
    };
    Some(SubdlSubtitle {
        release_name: text(attributes.get("release")).unwrap_or_else(|| file_name.clone()),
        archive_name: file_name,
        url: format!("opensubtitles:{file_id}"),
        language: language.map(|l| l.to_ascii_uppercase()),
        language_name,
        hearing_impaired: flag(attributes.get("hearing_impaired")),
        full_season: false,
        season: detail("season_number"),
        episode: detail("episode_number"),
        episode_from: None,
        episode_end: None,
        fps,
        author: attributes.get("uploader").and_then(|u| text(u.get("name"))),
        releases: Vec::new(),
        comment: text(attributes.get("comments")),
        hints: FlagHints::default(),
        fits: false,
        suggested: SuggestedFlags::default(),
        covers: Vec::new(),
        fits_paths: Vec::new(),
        source: OnlineSource::OpenSubtitles,
        file_id: Some(file_id),
        foreign_parts_only: flag(attributes.get("foreign_parts_only")),
        moviehash_match: flag(attributes.get("moviehash_match")),
        machine_translated: flag(attributes.get("machine_translated"))
            || flag(attributes.get("ai_translated")),
        download_count: number(attributes.get("download_count")),
    })
}

/// One answered page.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub subtitles: Vec<SubdlSubtitle>,
    pub total_pages: u32,
}

/// The message of an error answer (`message`, or the first of `errors`).
fn message_of(body: &str) -> Option<String> {
    let json: Value = serde_json::from_str(body).ok()?;
    text(json.get("message")).or_else(|| {
        json.get("errors")
            .and_then(Value::as_array)
            .and_then(|e| e.first())
            .and_then(|e| text(Some(e)))
    })
}

/// Maps an answer to a search (any HTTP status) to a page or an error for the window.
pub fn parse_search(status: u16, body: &str) -> Result<Page, AppError> {
    match status {
        401 | 403 => return Err(rejected()),
        429 => return Err(too_many()),
        200..=299 => {}
        500.. => {
            return Err(AppError::ToolFailed(format!(
                "OpenSubtitles answered HTTP {status}. Try again later."
            )));
        }
        _ => {
            return Err(AppError::ToolFailed(match message_of(body) {
                Some(message) => format!("The OpenSubtitles search failed: {message}"),
                None => format!("The OpenSubtitles search failed (HTTP {status})."),
            }));
        }
    }
    let json: Value = serde_json::from_str(body).map_err(|_| unreadable())?;
    let data = json
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(unreadable)?;
    Ok(Page {
        subtitles: data.iter().filter_map(parse_subtitle).collect(),
        total_pages: number(json.get("total_pages")).unwrap_or(1).max(1),
    })
}

/// Searches OpenSubtitles with a cache in SQLite; holds the OpenSubtitles key.
pub struct OpenSubtitles {
    transport: Arc<dyn OpenSubtitlesTransport>,
    db: Option<Arc<Db>>,
    secrets: Secrets,
    /// The optional account (D187 part B): name and password, and the token of a login.
    login: login::Login,
    /// The downloads left, as the last login, `/infos/user` or download said.
    quota: Mutex<Option<download::OpenSubtitlesQuota>>,
}

impl OpenSubtitles {
    pub fn new(
        transport: Arc<dyn OpenSubtitlesTransport>,
        db: Option<Arc<Db>>,
        secrets: Secrets,
        credentials: Box<dyn SecretStore>,
    ) -> OpenSubtitles {
        OpenSubtitles {
            transport,
            db,
            secrets,
            login: login::Login::load(credentials),
            quota: Mutex::new(None),
        }
    }

    pub fn status(&self) -> KeyStatus {
        self.secrets.status()
    }

    /// The key itself, for a backup with keys and for taking one from it (D201).
    pub fn secrets(&self) -> &Secrets {
        &self.secrets
    }

    fn key(&self) -> Result<ApiKey, AppError> {
        self.secrets.key().ok_or_else(|| {
            AppError::InvalidState(
                "No OpenSubtitles key: add it under Settings › OpenSubtitles.".to_owned(),
            )
        })
    }

    /// Checks `input` with OpenSubtitles (`/infos/formats`, which needs a valid key and tells
    /// nothing of an account), keeps it and empties the cache. The key never goes back to the
    /// window.
    pub fn set_key(&self, input: &str) -> Result<KeyStatus, AppError> {
        let input = input.trim();
        if input.is_empty() || input.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(invalid("Paste the OpenSubtitles API key without spaces."));
        }
        let key = ApiKey::new(input)?;
        let (status, _) = self.request("/infos/formats", &[], &key)?;
        match status {
            200..=299 => {}
            401 | 403 => {
                return Err(invalid(
                    "OpenSubtitles does not accept this key. Copy the API key of your consumer on opensubtitles.com.",
                ));
            }
            429 => return Err(too_many()),
            status => {
                return Err(AppError::ToolFailed(format!(
                    "OpenSubtitles answered HTTP {status} when checking the key. Try again later."
                )));
            }
        }
        let status = self.secrets.set_key(key)?;
        self.clear_cache();
        Ok(status)
    }

    /// Forgets the key (keyring and session) and empties the cache.
    pub fn remove_key(&self) -> Result<KeyStatus, AppError> {
        let status = self.secrets.remove_key()?;
        self.clear_cache();
        Ok(status)
    }

    /// One search, from the cache unless `refresh`; pages up to [`MAX_PAGES`]. A result with a
    /// failed later page is not cached.
    pub fn search(&self, search: &Search, refresh: bool, now_ms: i64) -> Result<Fetched, AppError> {
        let key = self.key()?;
        let cache_key = search.cache_key();
        if !refresh && let Some(cached) = self.cached(&cache_key, now_ms) {
            log::debug!(
                "OpenSubtitles search from the cache ({} subtitles)",
                cached.subtitles.len()
            );
            return Ok(cached);
        }
        let first = self.page(search, 1, &key)?;
        let last = first.total_pages.min(MAX_PAGES);
        let mut fetched = Fetched {
            titles: Vec::new(),
            subtitles: first.subtitles,
            total_pages: first.total_pages,
            pages_loaded: 1,
            partial: None,
            cached_at_ms: None,
            requests: 1,
        };
        for page in 2..=last {
            fetched.requests += 1;
            match self.page(search, page, &key) {
                Ok(next) => {
                    fetched.subtitles.extend(next.subtitles);
                    fetched.pages_loaded = page;
                }
                Err(e) => {
                    log::warn!("OpenSubtitles search: page {page} failed: {e}");
                    fetched.partial = Some(format!(
                        "Only {} of {last} pages could be loaded: {e}",
                        page - 1
                    ));
                    break;
                }
            }
        }
        // The same file can be on two pages when the list changes in between.
        let mut seen: Vec<String> = Vec::new();
        fetched.subtitles.retain(|s| {
            let new = !seen.contains(&s.url);
            seen.push(s.url.clone());
            new
        });
        log::info!(
            "OpenSubtitles search: {} subtitles, pages {}/{}",
            fetched.subtitles.len(),
            fetched.pages_loaded,
            fetched.total_pages
        );
        if fetched.partial.is_none() {
            self.store(&cache_key, &fetched, now_ms);
        }
        Ok(fetched)
    }

    /// A search for the listed file of `reference` (or none), with the video's hash when given:
    /// "fits" against its name or the hash; nothing for a TMDB id that is the file's: once more by
    /// name (as SubDL, D71).
    pub fn search_for(
        &self,
        query: &SubdlQuery,
        reference: Option<&Reference>,
        moviehash: Option<&str>,
        refresh: bool,
        now_ms: i64,
    ) -> Result<SubdlResult, AppError> {
        self.search_with(
            query,
            reference.map(|r| (r.tmdb_id, &r.name_query)),
            reference.map(|r| r.file_name.as_str()),
            moviehash,
            refresh,
            now_ms,
        )
    }

    /// A search for the listed episodes of one season (as SubDL, P7a); no hash, it is one per
    /// file.
    pub fn search_for_season(
        &self,
        query: &SubdlQuery,
        season: &SeasonReference,
        refresh: bool,
        now_ms: i64,
    ) -> Result<SubdlResult, AppError> {
        let mut result = self.search_with(
            query,
            Some((season.tmdb_id, &season.name_query)),
            None,
            None,
            refresh,
            now_ms,
        )?;
        mark_episodes(&mut result, season);
        Ok(result)
    }

    fn search_with(
        &self,
        query: &SubdlQuery,
        fallback: Option<(Option<u32>, &SubdlQuery)>,
        file_name: Option<&str>,
        moviehash: Option<&str>,
        refresh: bool,
        now_ms: i64,
    ) -> Result<SubdlResult, AppError> {
        let search = Search::new(query, moviehash)?;
        let fetched = self.search(&search, refresh, now_ms)?;
        let mut note = None;
        let fetched = match (fallback, search.query.tmdb_id) {
            (Some((tmdb_id, name_query)), Some(id))
                if fetched.subtitles.is_empty() && tmdb_id == Some(id) =>
            {
                let by_name = SubdlQuery {
                    languages: search.query.languages.clone(),
                    ..name_query.clone()
                };
                note = Some(format!("No results for TMDB {id}; searched by name."));
                let mut second =
                    self.search(&Search::new(&by_name, moviehash)?, refresh, now_ms)?;
                second.requests += fetched.requests;
                second
            }
            _ => fetched,
        };
        let mut result = present(fetched, &search.query.languages, file_name, note);
        result.source = OnlineSource::OpenSubtitles;
        Ok(result)
    }

    fn page(&self, search: &Search, page: u32, key: &ApiKey) -> Result<Page, AppError> {
        let mut query: Vec<(&str, String)> = search.parameters.clone();
        if page > 1 {
            query.push(("page", page.to_string()));
            query.sort_by(|a, b| a.0.cmp(b.0));
        }
        let (status, body) = self.request("/subtitles", &query, key)?;
        parse_search(status, &body)
    }

    fn request(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        self.send(
            &Request {
                host: API_HOST,
                path,
                query,
                body: None,
                token: None,
            },
            key,
        )
    }

    fn send(&self, request: &Request<'_>, key: &ApiKey) -> Result<(u16, String), AppError> {
        let path = request.path;
        let answer = self.transport.send(request, key);
        match &answer {
            Ok((status, _)) => log::debug!("OpenSubtitles {path}: HTTP {status}"),
            Err(e) => log::warn!("OpenSubtitles {path}: {e}"),
        }
        answer
    }

    fn cached(&self, cache_key: &str, now_ms: i64) -> Option<Fetched> {
        let db = self.db.as_ref()?;
        let row: Option<(String, i64)> = db
            .read(|c| {
                c.query_row(
                    "SELECT result, fetched_at FROM opensubtitles_cache WHERE query = ?1",
                    params![cache_key],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
            })
            .unwrap_or_else(|e| {
                log::warn!("Reading the OpenSubtitles cache failed: {e}");
                None
            });
        let (json, fetched_at) = row?;
        if now_ms - fetched_at >= CACHE_MAX_AGE_MS {
            return None;
        }
        let mut fetched: Fetched = serde_json::from_str(&json).ok()?;
        fetched.cached_at_ms = Some(fetched_at);
        Some(fetched)
    }

    fn store(&self, cache_key: &str, fetched: &Fetched, now_ms: i64) {
        let Some(db) = &self.db else { return };
        let Ok(json) = serde_json::to_string(fetched) else {
            return;
        };
        let written = db.write(|t| {
            t.execute(
                "INSERT INTO opensubtitles_cache (query, result, fetched_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(query) DO UPDATE SET result = excluded.result,
                 fetched_at = excluded.fetched_at",
                params![cache_key, json, now_ms],
            )?;
            t.execute(
                "DELETE FROM opensubtitles_cache WHERE fetched_at < ?1 OR query NOT IN
                 (SELECT query FROM opensubtitles_cache ORDER BY fetched_at DESC LIMIT ?2)",
                params![now_ms - CACHE_MAX_AGE_MS, CACHE_MAX_ENTRIES],
            )
        });
        if let Err(e) = written {
            log::warn!("Storing an OpenSubtitles search failed: {e}");
        }
    }

    pub fn clear_cache(&self) {
        let Some(db) = &self.db else { return };
        if let Err(e) = db.write(|t| t.execute("DELETE FROM opensubtitles_cache", [])) {
            log::warn!("Emptying the OpenSubtitles cache failed: {e}");
        }
    }

    pub fn cache_size(&self) -> u32 {
        self.db
            .as_ref()
            .and_then(|db| {
                db.read(|c| {
                    c.query_row("SELECT COUNT(*) FROM opensubtitles_cache", [], |r| r.get(0))
                })
                .ok()
            })
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get<'a>(search: &'a Search, name: &str) -> Option<&'a str> {
        search
            .parameters()
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }

    #[test]
    fn a_film_goes_by_its_ids_and_title_in_order() {
        let search = Search::new(
            &SubdlQuery {
                title: Some("Inception".to_owned()),
                tmdb_id: Some(27205),
                imdb_id: Some("tt01375666".to_owned()),
                kind: Some(SubdlType::Movie),
                year: Some(2010),
                languages: vec!["EN".to_owned(), "DE".to_owned(), "PT".to_owned()],
                ..SubdlQuery::default()
            },
            Some("8E245D9679D31E12"),
        )
        .unwrap();
        let names: Vec<&str> = search.parameters().iter().map(|(n, _)| *n).collect();
        assert_eq!(
            names,
            [
                "imdb_id",
                "languages",
                "moviehash",
                "query",
                "tmdb_id",
                "type",
                "year"
            ]
        );
        assert_eq!(get(&search, "imdb_id"), Some("1375666"));
        assert_eq!(get(&search, "languages"), Some("de,en,pt-br,pt-pt"));
        assert_eq!(get(&search, "moviehash"), Some("8e245d9679d31e12"));
        assert_eq!(get(&search, "query"), Some("inception"));
        assert_eq!(get(&search, "type"), Some("movie"));
    }

    #[test]
    fn an_episode_goes_by_the_show() {
        let search = Search::new(
            &SubdlQuery {
                tmdb_id: Some(1399),
                kind: Some(SubdlType::Tv),
                season: Some(1),
                episode: Some(2),
                ..SubdlQuery::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(get(&search, "parent_tmdb_id"), Some("1399"));
        assert_eq!(get(&search, "tmdb_id"), None);
        assert_eq!(get(&search, "season_number"), Some("1"));
        assert_eq!(get(&search, "episode_number"), Some("2"));
        assert_eq!(get(&search, "type"), Some("episode"));
        assert_eq!(get(&search, "moviehash"), None);
    }

    #[test]
    fn what_cannot_be_sent_is_refused() {
        assert!(
            Search::new(
                &SubdlQuery {
                    sd_id: Some(5),
                    ..SubdlQuery::default()
                },
                None
            )
            .is_err()
        );
        let title = SubdlQuery {
            title: Some("A".to_owned()),
            ..SubdlQuery::default()
        };
        assert!(Search::new(&title, Some("not a hash")).is_err());
        assert!(Search::new(&title, None).is_ok());
    }

    #[test]
    fn the_order_of_languages_is_one_search() {
        let a = SubdlQuery {
            title: Some("A".to_owned()),
            languages: vec!["DE".to_owned(), "EN".to_owned()],
            ..SubdlQuery::default()
        };
        let b = SubdlQuery {
            languages: vec!["EN".to_owned(), "DE".to_owned()],
            ..a.clone()
        };
        assert_eq!(
            Search::new(&a, None).unwrap().cache_key(),
            Search::new(&b, None).unwrap().cache_key()
        );
        assert_ne!(
            Search::new(&a, None).unwrap().cache_key(),
            Search::new(&a, Some("0123456789abcdef"))
                .unwrap()
                .cache_key()
        );
    }

    #[test]
    fn values_are_encoded_with_plus_for_spaces() {
        let query = [
            ("query", "the matrix: reloaded".to_owned()),
            ("languages", "de,en".to_owned()),
        ];
        assert_eq!(
            query_string(&query),
            "query=the+matrix%3A+reloaded&languages=de,en"
        );
        assert_eq!(encode("é&="), "%C3%A9%26%3D");
    }

    #[test]
    fn a_result_is_read_as_the_table_shows_it() {
        let body = serde_json::json!({
            "total_pages": 2,
            "total_count": 3,
            "page": 1,
            "data": [
                {"id": "1", "type": "subtitle", "attributes": {
                    "language": "pt-br", "release": "Show.S01E02.1080p.WEB",
                    "hearing_impaired": true, "foreign_parts_only": true,
                    "moviehash_match": true, "ai_translated": true, "fps": 23.976,
                    "download_count": 1200, "comments": "Synced",
                    "uploader": {"name": "someone"},
                    "feature_details": {"season_number": 1, "episode_number": 2},
                    "files": [{"file_id": 555, "file_name": "Show.S01E02.srt"}]
                }},
                {"id": "2", "attributes": {"language": "en", "fps": 0,
                    "files": [{"id": 7, "file_name": "a.srt"}]}},
                {"id": "3", "attributes": {"language": "en",
                    "files": [{"file_id": 8}, {"file_id": 9}]}},
                {"id": "4", "attributes": {"language": "en", "files": []}}
            ]
        })
        .to_string();
        let page = parse_search(200, &body).unwrap();
        assert_eq!(page.total_pages, 2);
        assert_eq!(
            page.subtitles.len(),
            2,
            "several files or none are left out"
        );
        let first = &page.subtitles[0];
        assert_eq!(first.url, "opensubtitles:555");
        assert_eq!(first.file_id, Some(555));
        assert_eq!(first.language.as_deref(), Some("PT-BR"));
        assert_eq!(first.release_name, "Show.S01E02.1080p.WEB");
        assert_eq!(first.archive_name, "Show.S01E02.srt");
        assert!(first.hearing_impaired && first.foreign_parts_only);
        assert!(first.moviehash_match && first.machine_translated);
        assert_eq!(first.fps.as_deref(), Some("23.976"));
        assert_eq!(first.download_count, Some(1200));
        assert_eq!(first.author.as_deref(), Some("someone"));
        assert_eq!((first.season, first.episode), (Some(1), Some(2)));
        assert_eq!(first.source, OnlineSource::OpenSubtitles);
        let second = &page.subtitles[1];
        assert_eq!(second.file_id, Some(7));
        assert_eq!(second.release_name, "a.srt");
        assert_eq!(second.fps, None);
    }

    #[test]
    fn error_answers() {
        assert!(matches!(
            parse_search(401, ""),
            Err(AppError::InvalidState(_))
        ));
        assert!(
            parse_search(429, "")
                .unwrap_err()
                .to_string()
                .contains("too many")
        );
        assert!(
            parse_search(503, "")
                .unwrap_err()
                .to_string()
                .contains("503")
        );
        let bad = parse_search(400, r#"{"errors":["languages is invalid"]}"#).unwrap_err();
        assert!(bad.to_string().contains("languages is invalid"));
        assert!(parse_search(200, "<html>").is_err());
        assert!(parse_search(200, "{}").is_err());
        assert!(
            parse_search(200, r#"{"data":[]}"#)
                .unwrap()
                .subtitles
                .is_empty()
        );
    }

    #[test]
    fn a_network_error_never_holds_the_key() {
        let key = ApiKey::new("abc123secret").unwrap();
        assert!(
            !unreachable("/subtitles", "bad abc123secret", &key, None)
                .to_string()
                .contains("abc123secret")
        );
        assert!(
            !unreachable("/download", "bad tok.en", &key, Some("tok.en"))
                .to_string()
                .contains("tok.en")
        );
        assert!(
            unreachable("/subtitles", "connection refused", &key, None)
                .to_string()
                .contains("connection refused")
        );
    }

    #[test]
    fn a_chosen_language_ranks_its_regions() {
        let page = parse_search(
            200,
            &serde_json::json!({"data": [
                {"attributes": {"language": "en", "files": [{"file_id": 1}]}},
                {"attributes": {"language": "pt-br", "files": [{"file_id": 2}]}}
            ]})
            .to_string(),
        )
        .unwrap();
        let fetched = Fetched {
            titles: Vec::new(),
            subtitles: page.subtitles,
            total_pages: 1,
            pages_loaded: 1,
            partial: None,
            cached_at_ms: None,
            requests: 1,
        };
        let result = present(fetched, &["PT".to_owned(), "EN".to_owned()], None, None);
        let codes: Vec<&str> = result.groups.iter().map(|g| g.code.as_str()).collect();
        assert_eq!(codes, ["PT-BR", "EN"]);
    }
}
