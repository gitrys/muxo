//! The original language from TMDB (MVP 6, D29): search TMDB for a film by title and year from
//! its file name, or for a series by its name, and take the match's original language. Only the
//! title and the year leave the computer, never a path (privacy in the brief). Answers are cached
//! in SQLite; the API key comes from `secrets`.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::db::{Db, TableMigrations};
use crate::jobs::{JobContext, JobKind, JobManager};
use crate::language::LanguageTag;
use crate::library::{self, Library};
use crate::secrets::Secrets;

const BASE_URL: &str = "https://api.themoviedb.org/3";
const NETWORK_TIMEOUT: Duration = Duration::from_secs(20);
/// Longest answer read; a search page is a few KB.
const MAX_ANSWER_BYTES: u64 = 2 * 1024 * 1024;
/// How many results of a search are compared with the title.
const COMPARED_RESULTS: usize = 10;
/// How far the year in a file's name may be from TMDB's: a festival and the cinemas, or two
/// countries, often lie a year apart.
const YEAR_SLACK: u32 = 1;
/// From this similarity on, a result counts as a sure match (as in the old app).
const SURE_SIMILARITY: f64 = 0.8;
const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// How long cached answers count and how fast Muxo asks TMDB (D29; set under Settings › TMDB,
/// D30). A cached "not found" counts shorter by default, so new titles turn up soon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbLimits {
    /// 1 to 365.
    pub match_days: u32,
    /// 0 to 30; 0 asks again every time.
    pub not_found_days: u32,
    /// 1 to 20; TMDB allows far more.
    pub requests_per_second: u32,
}

impl Default for TmdbLimits {
    fn default() -> Self {
        TmdbLimits {
            match_days: 30,
            not_found_days: 1,
            requests_per_second: 10,
        }
    }
}

impl TmdbLimits {
    /// Checks limits that come from the frontend or the database.
    pub fn check(&self) -> Result<(), AppError> {
        let fields = [
            ("Days a match is kept", self.match_days, 1, 365),
            ("Days a \"not found\" is kept", self.not_found_days, 0, 30),
            ("Requests per second", self.requests_per_second, 1, 20),
        ];
        for (name, value, low, high) in fields {
            if !(low..=high).contains(&value) {
                return Err(AppError::InvalidInput(format!(
                    "{name} must be from {low} to {high}, not {value}."
                )));
            }
        }
        Ok(())
    }

    fn max_age_ms(&self, found: bool) -> i64 {
        let days = if found {
            self.match_days
        } else {
            self.not_found_days
        };
        i64::from(days) * DAY_MS
    }

    fn request_gap(&self) -> Duration {
        Duration::from_millis(1000 / u64::from(self.requests_per_second.max(1)))
    }
}

pub const CACHE_MIGRATIONS: TableMigrations = TableMigrations {
    table: "tmdb_cache",
    steps: &[
        "CREATE TABLE tmdb_cache (
        kind TEXT NOT NULL,
        title TEXT NOT NULL,
        year INTEGER NOT NULL,
        result TEXT NOT NULL,
        fetched_at INTEGER NOT NULL,
        PRIMARY KEY (kind, title, year)
    );",
        // v2: a tie of equally similar titles now goes to TMDB's first (D29, addendum on ties);
        // the matches chosen before are searched again.
        "DELETE FROM tmdb_cache;",
    ],
};

/// The titles of films and series by id and language (D127), so a file name asks TMDB once per
/// film or series and language. `language` is empty for an answer without one (the original
/// title only).
pub const TITLES_MIGRATIONS: TableMigrations = TableMigrations {
    table: "tmdb_titles",
    steps: &["CREATE TABLE tmdb_titles (
        kind TEXT NOT NULL,
        id INTEGER NOT NULL,
        language TEXT NOT NULL,
        title TEXT NOT NULL,
        original_title TEXT NOT NULL,
        fetched_at INTEGER NOT NULL,
        PRIMARY KEY (kind, id, language)
    );"],
};

/// The titles of a film or series (D127): in the language asked for (TMDB's default without
/// one), and in its own language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Titles {
    pub title: String,
    pub original_title: String,
}

/// What TMDB knows a title as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TmdbType {
    Movie,
    Tv,
}

impl TmdbType {
    fn path(self) -> &'static str {
        match self {
            TmdbType::Movie => "/search/movie",
            TmdbType::Tv => "/search/tv",
        }
    }

    fn year_parameter(self) -> &'static str {
        match self {
            TmdbType::Movie => "year",
            TmdbType::Tv => "first_air_date_year",
        }
    }

    fn key(self) -> &'static str {
        match self {
            TmdbType::Movie => "movie",
            TmdbType::Tv => "tv",
        }
    }
}

/// The film or series a file was matched with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbMatch {
    pub id: u32,
    #[serde(rename = "type")]
    pub kind: TmdbType,
    pub title: String,
    pub year: Option<u32>,
    /// `None` when TMDB gives none (`xx`) or one Muxo cannot read.
    pub original_language: Option<LanguageTag>,
    /// Below the similarity of a sure match: TMDB's first result was taken (D29).
    pub uncertain: bool,
    /// The title in its own language (`original_title`, `original_name`), for the file name
    /// (D127). Missing in matches stored before; the lookup job fills it in.
    #[serde(default)]
    pub original_title: Option<String>,
    /// The title in the language of Settings › File names (D127), asked for separately: `title`
    /// is TMDB's default (English). `None` until the lookup job asked for it.
    #[serde(default)]
    pub local_title: Option<LocalTitle>,
}

/// A title of a film or series in one language (D127).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LocalTitle {
    /// TMDB's language code, e.g. `de-DE`.
    pub language: String,
    pub title: String,
}

impl TmdbMatch {
    /// "TMDB: Inception (2010)", or with "uncertain match", for the proposal's reason.
    pub fn reason(&self) -> String {
        let year = self.year.map(|y| format!(" ({y})")).unwrap_or_default();
        if self.uncertain {
            format!("TMDB, uncertain match: {}{year}", self.title)
        } else {
            format!("TMDB: {}{year}", self.title)
        }
    }
}

/// The answer TMDB gave for a file or series: a match, or `None` for "nothing found".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbFound {
    pub found: Option<TmdbMatch>,
    /// Milliseconds since 1970-01-01 UTC.
    #[specta(type = f64)]
    pub at_ms: i64,
    /// Chosen by the user (6b): the automatic lookup never replaces it. Missing in answers
    /// stored before 6b, which were all automatic.
    #[serde(default)]
    pub by_hand: bool,
}

/// One result of a search by the user (6b), for the list to choose from.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbOption {
    pub id: u32,
    #[serde(rename = "type")]
    pub kind: TmdbType,
    pub title: String,
    pub year: Option<u32>,
    pub original_language: Option<LanguageTag>,
    /// 0 to 1: how alike the title is to the searched one.
    pub similarity: f64,
    /// The poster on TMDB's image server, as a path like `/abc.jpg` (D40); checked with
    /// [`checked_poster`], `None` without one. The window puts the image server in front.
    pub poster: Option<String>,
}

/// A poster path from TMDB, only in the form `/name.jpg` (letters, digits, `._-`; jpg, png or
/// webp). Anything else is dropped, so an answer from TMDB can never put another address into
/// the window (D40).
pub fn checked_poster(raw: Option<&str>) -> Option<String> {
    let path = raw?;
    let name = path.strip_prefix('/')?;
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    let (stem, ext) = name.rsplit_once('.')?;
    let image = ["jpg", "jpeg", "png", "webp"]
        .iter()
        .any(|e| e.eq_ignore_ascii_case(ext));
    (name.len() <= 100
        && !stem.is_empty()
        && !name.contains("..")
        && name.chars().all(allowed)
        && image)
        .then(|| path.to_owned())
}

/// What a lookup is for: a film (by its path) or a whole series (by its series key, D18).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    File(String),
    Series(String),
}

/// The API key: a v3 key (sent as `api_key`) or a v4 read access token (sent as a bearer
/// header), told apart by their form. Never printed.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey(String);

impl ApiKey {
    pub fn new(key: &str) -> Result<ApiKey, AppError> {
        let key = key.trim();
        if key.is_empty() || key.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(AppError::InvalidInput(
                "Paste the TMDB API key or read access token without spaces.".to_owned(),
            ));
        }
        Ok(ApiKey(key.to_owned()))
    }

    /// A v4 read access token is a JWT (`eyJ…`); a v3 key is 32 hex digits.
    pub fn is_token(&self) -> bool {
        self.0.starts_with("eyJ")
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ApiKey(…)")
    }
}

/// Talks to TMDB. The app uses [`HttpTransport`]; tests answer without a network.
pub trait TmdbTransport: Send + Sync {
    /// GET `path` (below `/3`) with `query`, authenticated with `key`; returns the HTTP status
    /// and the body.
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError>;
}

pub struct HttpTransport {
    agent: ureq::Agent,
}

impl Default for HttpTransport {
    fn default() -> Self {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(NETWORK_TIMEOUT))
            .timeout_recv_response(Some(NETWORK_TIMEOUT))
            .timeout_per_read(Some(NETWORK_TIMEOUT))
            .user_agent(concat!("Muxo/", env!("CARGO_PKG_VERSION")))
            .build();
        HttpTransport {
            agent: ureq::Agent::new_with_config(config),
        }
    }
}

impl TmdbTransport for HttpTransport {
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        let mut request = self.agent.get(format!("{BASE_URL}{path}"));
        for (name, value) in query {
            request = request.query(*name, value);
        }
        request = if key.is_token() {
            request.header("Authorization", format!("Bearer {}", key.as_str()))
        } else {
            request.query("api_key", key.as_str())
        };
        // The URL holds the key: errors name the path only.
        let response = request
            .call()
            .map_err(|e| unreachable(path, &e.to_string()))?;
        let status = response.status().as_u16();
        let body = response
            .into_body()
            .with_config()
            .limit(MAX_ANSWER_BYTES)
            .read_to_string()
            .map_err(|e| unreachable(path, &e.to_string()))?;
        Ok((status, body))
    }
}

fn unreachable(path: &str, reason: &str) -> AppError {
    // The reason of ureq can hold the full URL with the key in its query: left out then.
    let reason = if reason.contains("api_key") {
        "the request failed"
    } else {
        reason
    };
    AppError::ToolFailed(format!("TMDB is not reachable ({path}): {reason}."))
}

fn rejected() -> AppError {
    AppError::InvalidState("TMDB rejected the API key. Check it under Settings › TMDB.".to_owned())
}

/// What to look for: a series by its name (TV only), or a film by title and year (as a film,
/// then as a series).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub title: String,
    pub year: Option<u32>,
    pub series: bool,
}

/// Searches TMDB with a cache and a gap between requests.
pub struct Tmdb {
    transport: Arc<dyn TmdbTransport>,
    db: Option<Arc<Db>>,
    last_request: Mutex<Option<Instant>>,
    limits: Mutex<TmdbLimits>,
}

impl Tmdb {
    /// A client with the default limits; the saved ones follow with [`Tmdb::set_limits`].
    pub fn new(transport: Arc<dyn TmdbTransport>, db: Option<Arc<Db>>) -> Tmdb {
        Tmdb {
            transport,
            db,
            last_request: Mutex::new(None),
            limits: Mutex::default(),
        }
    }

    pub fn limits(&self) -> TmdbLimits {
        *self
            .limits
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Applies from the next request and the next cache read on.
    pub fn set_limits(&self, limits: TmdbLimits) {
        *self
            .limits
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = limits;
    }

    /// Asks TMDB whether `key` works (`/configuration`).
    pub fn check_key(&self, key: &ApiKey) -> Result<(), AppError> {
        match self.request("/configuration", &[], key)? {
            (200, _) => Ok(()),
            (401, _) => Err(AppError::InvalidInput(
                "TMDB does not accept this key. Copy the API key or the read access token from your TMDB account settings.".to_owned(),
            )),
            (status, _) => Err(AppError::ToolFailed(format!(
                "TMDB answered HTTP {status} when checking the key; try again later."
            ))),
        }
    }

    /// The match for `query` (`None`: nothing found). `now_ms` is the time for the cache.
    pub fn lookup(
        &self,
        key: &ApiKey,
        query: &Query,
        now_ms: i64,
    ) -> Result<Option<TmdbMatch>, AppError> {
        if !query.series
            && let Some(found) =
                self.search(key, TmdbType::Movie, &query.title, query.year, now_ms)?
        {
            return Ok(Some(found));
        }
        self.search(key, TmdbType::Tv, &query.title, query.year, now_ms)
    }

    /// One search of one type, from the cache if it is fresh; with a year first, then without.
    fn search(
        &self,
        key: &ApiKey,
        kind: TmdbType,
        title: &str,
        year: Option<u32>,
        now_ms: i64,
    ) -> Result<Option<TmdbMatch>, AppError> {
        if let Some(cached) = self.cached(kind, title, year, now_ms)? {
            return Ok(cached);
        }
        let mut found = self.search_once(key, kind, title, year)?;
        if found.is_none() && year.is_some() {
            found = self.search_once(key, kind, title, None)?;
        }
        self.store(kind, title, year, &found, now_ms)?;
        Ok(found)
    }

    fn search_once(
        &self,
        key: &ApiKey,
        kind: TmdbType,
        title: &str,
        year: Option<u32>,
    ) -> Result<Option<TmdbMatch>, AppError> {
        let results = self.fetch_results(key, kind, title, year)?;
        Ok(best_match(kind, title, year, &results))
    }

    /// Films and series for `title` (and `year`, else without), for the user to choose from
    /// (6b): up to 10 of each type, most similar title first. Not cached: asked for on purpose.
    pub fn search_options(
        &self,
        key: &ApiKey,
        title: &str,
        year: Option<u32>,
    ) -> Result<Vec<TmdbOption>, AppError> {
        let mut options = Vec::new();
        for kind in [TmdbType::Movie, TmdbType::Tv] {
            let mut results = self.fetch_results(key, kind, title, year)?;
            if results.is_empty() && year.is_some() {
                results = self.fetch_results(key, kind, title, None)?;
            }
            for result in results.iter().take(COMPARED_RESULTS) {
                let found = to_match(kind, result, false);
                options.push(TmdbOption {
                    similarity: similarity(title, &found.title),
                    id: found.id,
                    kind,
                    title: found.title,
                    year: found.year,
                    original_language: found.original_language,
                    poster: checked_poster(result.poster_path.as_deref()),
                });
            }
        }
        // Stable: equal similarity keeps TMDB's order, films before series.
        options.sort_by(|a, b| {
            b.similarity
                .partial_cmp(&a.similarity)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        Ok(options)
    }

    /// The film or series with this id, as TMDB has it (`/movie/{id}`, `/tv/{id}`): what a
    /// choice of the user stores, so no value comes from the frontend.
    pub fn details(&self, key: &ApiKey, kind: TmdbType, id: u32) -> Result<TmdbMatch, AppError> {
        let result = self.fetch_details(key, kind, id, None)?;
        Ok(to_match(kind, &result, false))
    }

    /// The titles of the film or series `id` in `language` (TMDB's code, e.g. `de-DE`; `None`
    /// for TMDB's default) and in its own language, for the file name (D127). From the cache
    /// while it is fresh (as long as a match); only the id and the language are sent.
    pub fn titles(
        &self,
        key: &ApiKey,
        kind: TmdbType,
        id: u32,
        language: Option<&str>,
        now_ms: i64,
    ) -> Result<Titles, AppError> {
        let language_key = language.unwrap_or_default();
        if let Some(db) = &self.db {
            let row: Option<(String, String, i64)> = db.read(|c| {
                c.query_row(
                    "SELECT title, original_title, fetched_at FROM tmdb_titles
                     WHERE kind = ?1 AND id = ?2 AND language = ?3",
                    params![kind.key(), id, language_key],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()
            })?;
            if let Some((title, original_title, fetched_at)) = row
                && now_ms - fetched_at < self.limits().max_age_ms(true)
            {
                return Ok(Titles {
                    title,
                    original_title,
                });
            }
        }
        let result = self.fetch_details(key, kind, id, language)?;
        let found = to_match(kind, &result, false);
        let titles = Titles {
            original_title: found
                .original_title
                .clone()
                .unwrap_or_else(|| found.title.clone()),
            title: found.title,
        };
        if let Some(db) = &self.db {
            db.write(|t| {
                t.execute(
                    "INSERT INTO tmdb_titles (kind, id, language, title, original_title, fetched_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                     ON CONFLICT(kind, id, language) DO UPDATE SET title = excluded.title,
                     original_title = excluded.original_title, fetched_at = excluded.fetched_at",
                    params![
                        kind.key(),
                        id,
                        language_key,
                        titles.title,
                        titles.original_title,
                        now_ms
                    ],
                )
            })?;
        }
        Ok(titles)
    }

    /// `/movie/{id}` or `/tv/{id}`, in `language` if given.
    fn fetch_details(
        &self,
        key: &ApiKey,
        kind: TmdbType,
        id: u32,
        language: Option<&str>,
    ) -> Result<SearchResult, AppError> {
        let path = match kind {
            TmdbType::Movie => format!("/movie/{id}"),
            TmdbType::Tv => format!("/tv/{id}"),
        };
        let query: Vec<(&str, String)> = language
            .map(|l| vec![("language", l.to_owned())])
            .unwrap_or_default();
        let (status, body) = self.request(&path, &query, key)?;
        match status {
            200 => {}
            401 => return Err(rejected()),
            404 => {
                return Err(AppError::InvalidInput(format!(
                    "TMDB has no {} with the id {id}.",
                    match kind {
                        TmdbType::Movie => "film",
                        TmdbType::Tv => "series",
                    }
                )));
            }
            status => {
                return Err(AppError::ToolFailed(format!(
                    "TMDB answered HTTP {status}; try again later."
                )));
            }
        }
        serde_json::from_str(&body).map_err(|e| {
            AppError::ToolFailed(format!("TMDB sent an answer Muxo cannot read: {e}."))
        })
    }

    fn fetch_results(
        &self,
        key: &ApiKey,
        kind: TmdbType,
        title: &str,
        year: Option<u32>,
    ) -> Result<Vec<SearchResult>, AppError> {
        let mut query = vec![
            ("query", title.to_owned()),
            ("include_adult", "false".to_owned()),
        ];
        if let Some(year) = year {
            query.push((kind.year_parameter(), year.to_string()));
        }
        let (status, body) = self.request(kind.path(), &query, key)?;
        match status {
            200 => {}
            401 => return Err(rejected()),
            429 => {
                return Err(AppError::ToolFailed(
                    "TMDB asks to slow down (HTTP 429); try again in a moment.".to_owned(),
                ));
            }
            status => {
                return Err(AppError::ToolFailed(format!(
                    "TMDB answered HTTP {status} to a search; try again later."
                )));
            }
        }
        let page: SearchPage = serde_json::from_str(&body).map_err(|e| {
            AppError::ToolFailed(format!("TMDB sent an answer Muxo cannot read: {e}."))
        })?;
        Ok(page.results)
    }

    fn request(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        {
            let gap = self.limits().request_gap();
            let mut last = self
                .last_request
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(at) = *last {
                let since = at.elapsed();
                if since < gap {
                    std::thread::sleep(gap - since);
                }
            }
            *last = Some(Instant::now());
        }
        // Only the API path goes to the log: the query holds the title and, for a v3 key, the key.
        let answer = self.transport.get(path, query, key);
        match &answer {
            Ok((status, _)) => log::debug!("TMDB {path}: HTTP {status}"),
            Err(e) => log::warn!("TMDB {path}: {e}"),
        }
        answer
    }

    /// A fresh cached answer: `Some(Some(match))`, `Some(None)` for a cached "not found", `None`
    /// when there is none or it is too old.
    fn cached(
        &self,
        kind: TmdbType,
        title: &str,
        year: Option<u32>,
        now_ms: i64,
    ) -> Result<Option<Option<TmdbMatch>>, AppError> {
        let Some(db) = &self.db else {
            return Ok(None);
        };
        let row: Option<(String, i64)> = db.read(|c| {
            c.query_row(
                "SELECT result, fetched_at FROM tmdb_cache WHERE kind = ?1 AND title = ?2 AND year = ?3",
                params![kind.key(), cache_title(title), year.unwrap_or(0)],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
        })?;
        let Some((json, fetched_at)) = row else {
            return Ok(None);
        };
        // An answer that cannot be read is asked again.
        let Ok(result) = serde_json::from_str::<Option<TmdbMatch>>(&json) else {
            return Ok(None);
        };
        let max_age = self.limits().max_age_ms(result.is_some());
        Ok((now_ms - fetched_at < max_age).then_some(result))
    }

    /// Forgets what the cache holds for a title (films and series, with and without year), so
    /// "Look up again" asks TMDB itself (D29).
    pub fn forget(&self, title: &str) -> Result<(), AppError> {
        let Some(db) = &self.db else {
            return Ok(());
        };
        db.write(|t| {
            t.execute(
                "DELETE FROM tmdb_cache WHERE title = ?1",
                params![cache_title(title)],
            )
        })?;
        Ok(())
    }

    fn store(
        &self,
        kind: TmdbType,
        title: &str,
        year: Option<u32>,
        result: &Option<TmdbMatch>,
        now_ms: i64,
    ) -> Result<(), AppError> {
        let Some(db) = &self.db else {
            return Ok(());
        };
        let json = serde_json::to_string(result)
            .map_err(|e| AppError::Internal(format!("A TMDB answer could not be stored: {e}.")))?;
        db.write(|t| {
            t.execute(
                "INSERT INTO tmdb_cache (kind, title, year, result, fetched_at) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(kind, title, year) DO UPDATE SET result = excluded.result,
                 fetched_at = excluded.fetched_at",
                params![kind.key(), cache_title(title), year.unwrap_or(0), json, now_ms],
            )
        })?;
        Ok(())
    }
}

/// Titles are cached ignoring case and spacing, so "the matrix" and "The  Matrix" share one entry.
fn cache_title(title: &str) -> String {
    title
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[derive(Deserialize)]
struct SearchPage {
    #[serde(default)]
    results: Vec<SearchResult>,
}

#[derive(Deserialize)]
struct SearchResult {
    id: u32,
    /// Films have `title` and `release_date`, series `name` and `first_air_date`.
    title: Option<String>,
    name: Option<String>,
    /// The title in its own language: `original_title` for films, `original_name` for series.
    original_title: Option<String>,
    original_name: Option<String>,
    release_date: Option<String>,
    first_air_date: Option<String>,
    original_language: Option<String>,
    poster_path: Option<String>,
}

/// The sure match (most similar title, from 0.8 on), else TMDB's first result, marked uncertain.
///
/// Of equally similar titles the first in TMDB's order wins (its most relevant, as in the old
/// app). When one of them has another original language (a Korean "The Intern" of the same
/// year), the match is marked uncertain: the first is likely, but only the user can tell.
///
/// `year` is the one in the file's name: of equally similar titles one of that year wins, and a
/// match of another year is uncertain, however alike the title (D243).
fn best_match(
    kind: TmdbType,
    title: &str,
    year: Option<u32>,
    results: &[SearchResult],
) -> Option<TmdbMatch> {
    let fits_year = |r: &SearchResult| {
        year.is_none_or(|asked| year_of(r).is_some_and(|y| y.abs_diff(asked) <= YEAR_SLACK))
    };
    let compared = &results[..results.len().min(COMPARED_RESULTS)];
    let scored: Vec<(f64, &SearchResult)> = compared
        .iter()
        .map(|r| {
            let name = r.title.as_deref().or(r.name.as_deref()).unwrap_or_default();
            (similarity(title, name), r)
        })
        .collect();
    let mut best: Option<(f64, &SearchResult)> = None;
    for &(score, result) in &scored {
        // Only a higher score replaces the best, or the right year at the same score: any other tie
        // keeps the earlier result.
        if best.is_none_or(|(best_score, best_result)| {
            score > best_score
                || (score == best_score && fits_year(result) && !fits_year(best_result))
        }) {
            best = Some((score, result));
        }
    }
    let (chosen, uncertain) = match best {
        Some((score, result)) if score >= SURE_SIMILARITY => {
            let language = language_of(result);
            let tied_other_language = scored.iter().any(|&(other, r)| {
                other == score && language_of(r) != language && fits_year(r) == fits_year(result)
            });
            (result, tied_other_language || !fits_year(result))
        }
        _ => (results.first()?, true),
    };
    Some(to_match(kind, chosen, uncertain))
}

fn language_of(result: &SearchResult) -> Option<LanguageTag> {
    result.original_language.as_deref().and_then(tmdb_language)
}

/// The year it came out, if TMDB knows it.
fn year_of(result: &SearchResult) -> Option<u32> {
    let date = result
        .release_date
        .as_deref()
        .or(result.first_air_date.as_deref())?;
    date.get(..4)?.parse().ok()
}

/// A search result or a details answer as a match.
fn to_match(kind: TmdbType, result: &SearchResult, uncertain: bool) -> TmdbMatch {
    TmdbMatch {
        id: result.id,
        kind,
        title: result
            .title
            .clone()
            .or_else(|| result.name.clone())
            .unwrap_or_default(),
        year: year_of(result),
        original_language: language_of(result),
        uncertain,
        original_title: result
            .original_title
            .clone()
            .or_else(|| result.original_name.clone())
            .filter(|t| !t.trim().is_empty()),
        local_title: None,
    }
}

/// TMDB's language code as a tag. TMDB writes Cantonese as `cn` (not ISO 639-1) and "no
/// language" as `xx`.
fn tmdb_language(code: &str) -> Option<LanguageTag> {
    match code.trim().to_ascii_lowercase().as_str() {
        "" | "xx" => None,
        "cn" => LanguageTag::parse("yue"),
        other => LanguageTag::parse(other),
    }
}

/// How alike two titles are, 0 to 1 (the old app's measure): equal is 1; one inside the other is
/// the share of the shorter; else the share of letters they have in common.
fn similarity(a: &str, b: &str) -> f64 {
    let a = a.to_lowercase();
    let b = b.to_lowercase();
    if a == b {
        return 1.0;
    }
    let (longer, shorter) = if a.chars().count() >= b.chars().count() {
        (&a, &b)
    } else {
        (&b, &a)
    };
    let longer_len = longer.chars().count();
    if longer_len == 0 {
        return 1.0;
    }
    if longer.contains(shorter.as_str()) {
        return shorter.chars().count() as f64 / longer_len as f64;
    }
    let mut rest: Vec<char> = longer.chars().collect();
    let mut common = 0;
    for c in shorter.chars() {
        if let Some(i) = rest.iter().position(|r| *r == c) {
            rest.remove(i);
            common += 1;
        }
    }
    (common * 2) as f64 / (a.chars().count() + b.chars().count()) as f64
}

// --- The job --------------------------------------------------------------------------------

pub const JOB_KIND: &str = "tmdb-lookup";

/// The `tmdb-lookup` job kind: asks TMDB for every film and series that has no answer yet, one
/// after the other; each answer is taken at once, so a cancel or an error keeps what was found.
pub struct TmdbLookupKind {
    library: Arc<Mutex<Library>>,
    tmdb: Arc<Tmdb>,
    secrets: Arc<Secrets>,
    notify: Arc<dyn Fn() + Send + Sync>,
}

impl TmdbLookupKind {
    pub fn new(
        library: Arc<Mutex<Library>>,
        tmdb: Arc<Tmdb>,
        secrets: Arc<Secrets>,
        notify: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        TmdbLookupKind {
            library,
            tmdb,
            secrets,
            notify,
        }
    }
}

impl JobKind for TmdbLookupKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    fn run(&self, _params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let key = self.secrets.key().ok_or_else(|| {
            AppError::InvalidState(
                "No TMDB key: add it under Settings › TMDB, then try again.".to_owned(),
            )
        })?;
        let targets = library::lock(&self.library).tmdb_targets();
        // Matches found now may need their titles too, so that count is a guess until then.
        let expected_titles = library::lock(&self.library).title_targets().len();
        let total = targets.len() + expected_titles;
        let report = |done: usize, total: usize| {
            if let Err(e) = context.progress(
                Some(done as f64 / total.max(1) as f64),
                &format!("Looked up {done} of {total} on TMDB"),
            ) {
                log::warn!("Storing the progress of job {} failed: {e}", context.id());
            }
        };
        for (done, (target, query)) in targets.iter().enumerate() {
            context.check_cancelled()?;
            report(done, total);
            let now = now_ms();
            let found = self.tmdb.lookup(&key, query, now)?;
            {
                let mut library = library::lock(&self.library);
                library.set_tmdb(
                    target,
                    TmdbFound {
                        found,
                        at_ms: now,
                        by_hand: false,
                    },
                );
            }
            (self.notify)();
        }
        // Then the titles the file names need (D127), for the matches just found too.
        let (titles, language) = {
            let library = library::lock(&self.library);
            (
                library.title_targets(),
                library.file_naming().tmdb_language().map(str::to_owned),
            )
        };
        let total = targets.len() + titles.len();
        for (done, (target, kind, id)) in titles.iter().enumerate() {
            context.check_cancelled()?;
            report(targets.len() + done, total);
            let found = match self
                .tmdb
                .titles(&key, *kind, *id, language.as_deref(), now_ms())
            {
                Ok(found) => found,
                // TMDB no longer has it: the name takes the title from the file name.
                Err(AppError::InvalidInput(e)) => {
                    log::warn!("TMDB gave no titles for {} {id}: {e}", kind.key());
                    continue;
                }
                Err(e) => return Err(e),
            };
            let local = language.as_ref().map(|l| LocalTitle {
                language: l.clone(),
                title: found.title.clone(),
            });
            {
                let mut library = library::lock(&self.library);
                library.set_tmdb_titles(target, *id, found.original_title, local);
            }
            (self.notify)();
        }
        Ok(())
    }
}

/// Queues a lookup of everything without an answer, if a key is there. Returns the job's id, or
/// `None` without a key or without anything to look up.
pub fn enqueue_lookup(
    jobs: &JobManager,
    library: &Library,
    secrets: &Secrets,
) -> Result<Option<u32>, AppError> {
    if secrets.key().is_none() {
        return Ok(None);
    }
    let count = library.tmdb_targets().len() + library.title_targets().len();
    if count == 0 {
        return Ok(None);
    }
    let title = match count {
        1 => "Look up 1 title on TMDB".to_owned(),
        n => format!("Look up {n} titles on TMDB"),
    };
    jobs.enqueue(JOB_KIND, &title, None, &serde_json::json!({}))
        .map(Some)
}

/// Milliseconds since 1970-01-01 UTC, for the times of answers.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn similarity_as_in_the_old_app() {
        assert_eq!(similarity("Inception", "inception"), 1.0);
        assert!((similarity("Matrix", "The Matrix") - 0.6).abs() < 1e-9);
        assert!(similarity("Inception", "Interstellar") < SURE_SIMILARITY);
    }

    fn film(id: u32, title: &str, date: &str) -> serde_json::Value {
        serde_json::json!({ "id": id, "title": title, "release_date": date, "original_language": "en" })
    }

    fn best(year: Option<u32>, films: &[serde_json::Value]) -> (u32, bool) {
        let results: Vec<SearchResult> = films
            .iter()
            .map(|f| serde_json::from_value(f.clone()).unwrap())
            .collect();
        let found = best_match(TmdbType::Movie, "Crash", year, &results).unwrap();
        (found.id, found.uncertain)
    }

    /// D243: "Crash (1996)" took the film of 2004 as a sure match.
    #[test]
    fn a_film_of_another_year_is_no_sure_match() {
        let (new, old) = (
            film(1, "Crash", "2004-09-10"),
            film(2, "Crash", "1996-07-17"),
        );
        assert_eq!(best(Some(1996), &[new.clone(), old.clone()]), (2, false));
        assert_eq!(best(Some(1996), std::slice::from_ref(&new)), (1, true));
        // A year apart is the same film (festival and cinemas); no year in the name says nothing.
        assert_eq!(best(Some(2005), &[new.clone(), old.clone()]), (1, false));
        assert_eq!(best(None, &[new, old]), (1, false));
        // Without a date TMDB cannot confirm the year.
        assert_eq!(best(Some(1996), &[film(3, "Crash", "")]), (3, true));
    }

    #[test]
    fn tmdb_language_codes() {
        assert_eq!(
            tmdb_language("en").map(|l| l.to_string()),
            Some("en".into())
        );
        assert_eq!(
            tmdb_language("cn").map(|l| l.to_string()),
            Some("yue".into())
        );
        assert_eq!(tmdb_language("xx"), None);
        assert_eq!(tmdb_language(""), None);
    }

    #[test]
    fn keys_and_tokens() {
        assert!(
            !ApiKey::new("0123456789abcdef0123456789abcdef")
                .unwrap()
                .is_token()
        );
        assert!(
            ApiKey::new(" eyJhbGciOiJIUzI1NiJ9.e30.x ")
                .unwrap()
                .is_token()
        );
        assert!(ApiKey::new("with space").is_err());
        assert!(ApiKey::new("  ").is_err());
        assert_eq!(format!("{:?}", ApiKey::new("secret").unwrap()), "ApiKey(…)");
    }
}
