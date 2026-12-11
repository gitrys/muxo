//! Online subtitles from SubSource (D194), the successor of Subscene: search by title or IMDb id,
//! the film or show chosen by its TMDB id when Muxo knows it; results cached in SQLite, the API key
//! in the keyring (`secrets`). REST API v1 (<https://subsource.net/api-docs>).
//!
//! A search takes two steps: `/movies/search` finds the title (a show has one entry per season),
//! `/subtitles?movieId=…` lists its subtitles, one language per request. SubSource names
//! languages ("english") instead of codes and has no episode filter: the episode of a result is
//! read from its release names. The results take the form of SubDL's (`SubdlResult`), so the tab
//! shows all services in one table.
//!
//! Privacy (as TMDB, D29, SubDL, D71, and OpenSubtitles, D187): title, year, type, season,
//! languages or an IMDb id leave the computer, never a path, a file name or the video's hash. The
//! key goes as header `X-API-Key`, never in a URL.

pub mod download;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use rusqlite::{OptionalExtension, params};
use serde_json::Value;

use crate::AppError;
use crate::db::{Db, TableMigrations};
use crate::secrets::{KeyStatus, Secrets};
use crate::subdl::{
    Fetched, FlagHints, ListedEpisode, OnlineSource, Reference, SeasonReference, SubdlQuery,
    SubdlResult, SubdlSubtitle, SubdlTitle, SubdlType, SuggestedFlags, covers, mark_episodes,
    present,
};
use crate::tmdb::ApiKey;

pub const BASE_URL: &str = "https://api.subsource.net/api/v1";
const NETWORK_TIMEOUT: Duration = Duration::from_secs(15);
/// Longest answer read; a page of 100 results is far below.
const MAX_ANSWER_BYTES: u64 = 4 * 1024 * 1024;
/// Results per page, SubSource's most.
const PER_PAGE: u32 = 100;
/// Pages loaded per language, one request each. A free key allows 60 requests a minute.
pub const MAX_PAGES: u32 = 3;
/// How long a cached search counts (as SubDL's).
pub const CACHE_MAX_AGE_MS: i64 = crate::subdl::CACHE_MAX_AGE_MS;
/// Most searches kept; the oldest go first.
pub const CACHE_MAX_ENTRIES: u32 = crate::subdl::CACHE_MAX_ENTRIES;

pub const CACHE_MIGRATIONS: TableMigrations = TableMigrations {
    table: "subsource_cache",
    steps: &["CREATE TABLE subsource_cache (
        query TEXT PRIMARY KEY,
        result TEXT NOT NULL,
        fetched_at INTEGER NOT NULL
    );"],
};

/// The film searched to check a key: any valid key finds it.
const CHECK_IMDB: &str = "tt0133093";

/// SubSource's language names (as its API takes and gives them, in lower case) for Muxo's codes.
/// SubSource keeps Brazilian Portuguese apart; Chinese is uploaded under one name. Names from
/// SubSource's site and the Bazarr provider; languages without a two-letter code are left out.
const LANGUAGES: &[(&str, &str)] = &[
    ("AB", "abkhazian"),
    ("AF", "afrikaans"),
    ("AM", "amharic"),
    ("AN", "aragonese"),
    ("AR", "arabic"),
    ("AS", "assamese"),
    ("AZ", "azerbaijani"),
    ("BE", "belarusian"),
    ("BG", "bulgarian"),
    ("BN", "bengali"),
    ("BR", "breton"),
    ("BS", "bosnian"),
    ("CA", "catalan"),
    ("CS", "czech"),
    ("CY", "welsh"),
    ("DA", "danish"),
    ("DE", "german"),
    ("EL", "greek"),
    ("EN", "english"),
    ("EO", "espranto"),
    ("ES", "spanish"),
    ("ET", "estonian"),
    ("EU", "basque"),
    ("FA", "farsi_persian"),
    ("FI", "finnish"),
    ("FR", "french"),
    ("GA", "irish"),
    ("GD", "gaelic"),
    ("HE", "hebrew"),
    ("HI", "hindi"),
    ("HR", "croatian"),
    ("HU", "hungarian"),
    ("HY", "armenian"),
    ("IA", "interlingua"),
    ("ID", "indonesian"),
    ("IG", "igbo"),
    ("IS", "icelandic"),
    ("IT", "italian"),
    ("JA", "japanese"),
    ("KA", "georgian"),
    ("KK", "kazakh"),
    ("KM", "khmer"),
    ("KN", "kannada"),
    ("KO", "korean"),
    ("KU", "kurdish"),
    ("LB", "luxembourgish"),
    ("LT", "lithuanian"),
    ("LV", "latvian"),
    ("MK", "macedonian"),
    ("ML", "malayalam"),
    ("MN", "mongolian"),
    ("MR", "marathi"),
    ("MS", "malay"),
    ("MY", "burmese"),
    ("NE", "nepali"),
    ("NL", "dutch"),
    ("NO", "norwegian"),
    ("NV", "navajo"),
    ("OC", "occitan"),
    ("PL", "polish"),
    ("PS", "pushto"),
    ("PT", "portuguese"),
    ("PT-BR", "brazilian_portuguese"),
    ("RO", "romanian"),
    ("RU", "russian"),
    ("SD", "sindhi"),
    ("SE", "northen sami"),
    ("SI", "sinhala"),
    ("SK", "slovak"),
    ("SL", "slovenian"),
    ("SO", "somali"),
    ("SQ", "albanian"),
    ("SR", "serbian"),
    ("SV", "swedish"),
    ("SW", "swahili"),
    ("TA", "tamil"),
    ("TE", "telugu"),
    ("TH", "thai"),
    ("TK", "turkmen"),
    ("TL", "tagalog"),
    ("TR", "turkish"),
    ("TT", "tatar"),
    ("UK", "ukrainian"),
    ("UR", "urdu"),
    ("UZ", "uzbek"),
    ("VI", "vietnamese"),
    ("ZH", "chinese_bg_code"),
];

/// SubSource's names for a chosen code (`PT` gives both Portuguese names, as OpenSubtitles').
pub fn language_names(code: &str) -> Vec<&'static str> {
    let code = code.to_ascii_uppercase();
    LANGUAGES
        .iter()
        .filter(|(c, _)| *c == code || (code == "PT" && *c == "PT-BR"))
        .map(|(_, name)| *name)
        .collect()
}

/// Muxo's code for a language name SubSource gave (any case), `None` for one it does not know.
pub fn language_code(name: &str) -> Option<&'static str> {
    let name = name.trim().to_lowercase();
    LANGUAGES.iter().find(|(_, n)| *n == name).map(|(c, _)| *c)
}

/// The search SubSource takes: how to find the title, and what to list of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    /// The parameters of `/movies/search`; `None` when the title is known (`movie_id`).
    title_search: Option<Vec<(&'static str, String)>>,
    /// SubSource's id of a title chosen in the window (`sd_id` of the query).
    movie_id: Option<u32>,
    /// The TMDB id the title must have, when Muxo knows it.
    tmdb_id: Option<u32>,
    season: Option<u32>,
    episode: Option<u32>,
    /// The language names to list, sorted; empty = all.
    names: Vec<&'static str>,
    /// Chosen codes SubSource has no name for.
    pub unknown_languages: Vec<String>,
    /// The checked query, for the languages the groups are ordered by.
    pub query: SubdlQuery,
}

fn invalid(message: &str) -> AppError {
    AppError::InvalidInput(message.to_owned())
}

impl Search {
    /// The search for `query` (checked as SubDL's), or why it cannot be sent. SubSource finds a
    /// title by IMDb id or text, not by TMDB id: a query with only a TMDB id needs `title` (the
    /// file's name, from its reference), whose results are then chosen by that id.
    pub fn new(query: &SubdlQuery, title: Option<&SubdlQuery>) -> Result<Search, AppError> {
        let query = query.checked()?;
        let series = query.kind == Some(SubdlType::Tv);
        let mut names: Vec<&'static str> = Vec::new();
        let mut unknown_languages = Vec::new();
        for code in &query.languages {
            let found = language_names(code);
            if found.is_empty() {
                unknown_languages.push(code.clone());
            }
            names.extend(found);
        }
        names.sort_unstable();
        names.dedup();
        if !query.languages.is_empty() && names.is_empty() {
            return Err(invalid(&format!(
                "SubSource has none of the chosen languages ({}).",
                query.languages.join(", ")
            )));
        }
        let title_search = if query.sd_id.is_some() {
            None
        } else {
            let mut out: Vec<(&'static str, String)> = Vec::new();
            let text = query
                .title
                .clone()
                .or_else(|| title.and_then(|t| t.checked().ok()).and_then(|t| t.title));
            if let Some(imdb) = &query.imdb_id {
                out.push(("searchType", "imdb".to_owned()));
                out.push(("imdb", imdb.clone()));
            } else if let Some(text) = text {
                out.push(("searchType", "text".to_owned()));
                out.push(("q", text.to_lowercase()));
                if let Some(year) = query.year.or_else(|| title.and_then(|t| t.year)) {
                    out.push(("year", year.to_string()));
                }
            } else if query.tmdb_id.is_some() {
                return Err(invalid(
                    "SubSource cannot search by TMDB id: type the title or an IMDb id (tt…).",
                ));
            } else {
                return Err(invalid("Search SubSource by title or IMDb id."));
            }
            match query.kind {
                Some(SubdlType::Movie) => out.push(("type", "movie".to_owned())),
                Some(SubdlType::Tv) => out.push(("type", "series".to_owned())),
                None => {}
            }
            if series && let Some(season) = query.season {
                out.push(("season", season.to_string()));
            }
            Some(out)
        };
        Ok(Search {
            title_search,
            movie_id: query.sd_id,
            tmdb_id: query.tmdb_id,
            season: query.season.filter(|_| series),
            episode: query.episode.filter(|_| series),
            names,
            unknown_languages,
            query,
        })
    }

    fn cache_key(&self) -> String {
        serde_json::json!([
            self.title_search,
            self.movie_id,
            self.tmdb_id,
            self.season,
            self.episode,
            self.names,
        ])
        .to_string()
    }
}

// --- Talking to SubSource -------------------------------------------------------------------

/// Talks to SubSource. The app uses [`HttpTransport`]; tests answer without a network.
pub trait SubSourceTransport: Send + Sync {
    /// GET `path` (below `/api/v1`) with `query` and the key as header `X-API-Key`; returns HTTP
    /// status and body.
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError>;

    /// GET the ZIP of subtitle `id` (`/subtitles/<id>/download`) with the key: HTTP status and at
    /// most [`crate::subdl::download::MAX_DOWNLOAD_BYTES`] bytes, else
    /// [`crate::subdl::download::too_large`].
    fn download(&self, id: u32, key: &ApiKey) -> Result<(u16, Vec<u8>), AppError>;
}

pub struct HttpTransport {
    agent: ureq::Agent,
    /// For a subtitle's ZIP: a longer time limit and no redirect, so the key header never goes
    /// to another host; [`HttpTransport::download`] follows one to SubSource itself, without it.
    downloads: ureq::Agent,
    /// A redirect of a download: no key, at most 3 more.
    files: ureq::Agent,
}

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
        let downloads = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(crate::subdl::download::DOWNLOAD_TIMEOUT))
            .user_agent(USER_AGENT)
            .build();
        let files = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(3)
            .timeout_global(Some(crate::subdl::download::DOWNLOAD_TIMEOUT))
            .user_agent(USER_AGENT)
            .build();
        HttpTransport {
            agent: ureq::Agent::new_with_config(config),
            downloads: ureq::Agent::new_with_config(downloads),
            files: ureq::Agent::new_with_config(files),
        }
    }
}

/// Reads a body of at most [`crate::subdl::download::MAX_DOWNLOAD_BYTES`].
fn read_file(
    response: ureq::http::Response<ureq::Body>,
    path: &str,
    key: &ApiKey,
) -> Result<Vec<u8>, AppError> {
    match response
        .into_body()
        .with_config()
        .limit(crate::subdl::download::MAX_DOWNLOAD_BYTES)
        .read_to_vec()
    {
        Ok(bytes) => Ok(bytes),
        Err(ureq::Error::BodyExceedsLimit(_)) => Err(crate::subdl::download::too_large()),
        Err(e) => Err(unreachable(path, &e.to_string(), key)),
    }
}

impl SubSourceTransport for HttpTransport {
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        let mut request = self
            .agent
            .get(format!("{BASE_URL}{path}"))
            .header("X-API-Key", key.as_str())
            .header("Accept", "application/json");
        for (name, value) in query {
            request = request.query(*name, value);
        }
        let response = request
            .call()
            .map_err(|e| unreachable(path, &e.to_string(), key))?;
        let status = response.status().as_u16();
        let body = response
            .into_body()
            .with_config()
            .limit(MAX_ANSWER_BYTES)
            .read_to_string()
            .map_err(|e| unreachable(path, &e.to_string(), key))?;
        Ok((status, body))
    }

    fn download(&self, id: u32, key: &ApiKey) -> Result<(u16, Vec<u8>), AppError> {
        let path = format!("/subtitles/{id}/download");
        let response = self
            .downloads
            .get(format!("{BASE_URL}{path}"))
            .header("X-API-Key", key.as_str())
            .call()
            .map_err(|e| unreachable(&path, &e.to_string(), key))?;
        let status = response.status().as_u16();
        if (300..400).contains(&status) {
            let location = response
                .headers()
                .get("location")
                .and_then(|l| l.to_str().ok())
                .map(str::to_owned);
            let Some(link) = location.filter(|l| download::is_subsource_link(l)) else {
                return Err(AppError::ToolFailed(
                    "SubSource sent the download elsewhere; Muxo does not follow it.".to_owned(),
                ));
            };
            let response = self
                .files
                .get(link)
                .call()
                .map_err(|_| unreachable(&path, "the redirected request failed", key))?;
            let status = response.status().as_u16();
            return Ok((status, read_file(response, &path, key)?));
        }
        Ok((status, read_file(response, &path, key)?))
    }
}

/// The key goes in a header, not the URL; a reason that holds it all the same is left out.
fn unreachable(path: &str, reason: &str, key: &ApiKey) -> AppError {
    let reason = if reason.contains(key.as_str()) {
        "the request failed"
    } else {
        reason
    };
    AppError::ToolFailed(format!(
        "SubSource is not reachable ({path}): {reason}. Check the internet connection and try again."
    ))
}

fn rejected() -> AppError {
    AppError::InvalidState(
        "SubSource rejected the API key. Check it under Settings › SubSource.".to_owned(),
    )
}

fn too_many() -> AppError {
    AppError::ToolFailed(
        "SubSource got too many requests (a free key allows 60 a minute and 7,200 a day). Wait a moment and try again."
            .to_owned(),
    )
}

fn unreadable() -> AppError {
    AppError::ToolFailed("SubSource sent an answer Muxo cannot read. Try again later.".to_owned())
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

/// The message of an error answer (`message` or `error`).
fn message_of(body: &str) -> Option<String> {
    let json: Value = serde_json::from_str(body).ok()?;
    text(json.get("message")).or_else(|| text(json.get("error")))
}

/// Maps an answer (any HTTP status) to its JSON, or an error for the window.
fn checked_answer(status: u16, body: &str, what: &str) -> Result<Value, AppError> {
    match status {
        401 | 403 => return Err(rejected()),
        429 => return Err(too_many()),
        200..=299 => {}
        500.. => {
            return Err(AppError::ToolFailed(format!(
                "SubSource answered HTTP {status}. Try again later."
            )));
        }
        _ => {
            return Err(AppError::ToolFailed(match message_of(body) {
                Some(message) => format!("The SubSource {what} failed: {message}"),
                None => format!("The SubSource {what} failed (HTTP {status})."),
            }));
        }
    }
    let json: Value = serde_json::from_str(body).map_err(|_| unreadable())?;
    if json.get("success").and_then(Value::as_bool) == Some(false) {
        return Err(AppError::ToolFailed(match message_of(body) {
            Some(message) => format!("The SubSource {what} failed: {message}"),
            None => format!("The SubSource {what} failed."),
        }));
    }
    Ok(json)
}

/// A title SubSource found, with the season of a show's entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundTitle {
    pub title: SubdlTitle,
    pub season: Option<u32>,
}

/// The answer to `/movies/search`.
pub fn parse_titles(status: u16, body: &str) -> Result<Vec<FoundTitle>, AppError> {
    let json = checked_answer(status, body, "search")?;
    let data = json
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(unreadable)?;
    Ok(data
        .iter()
        .filter_map(|item| {
            let id = number(item.get("movieId"))?;
            let name = text(item.get("title"))?;
            let kind = match text(item.get("type")).as_deref() {
                Some("movie") => Some(SubdlType::Movie),
                Some(t) if t.contains("series") || t == "tv" => Some(SubdlType::Tv),
                _ => None,
            };
            let season = number(item.get("season")).filter(|s| *s > 0);
            let name = match (kind, season) {
                (Some(SubdlType::Tv), Some(season)) => format!("{name} · Season {season}"),
                _ => name,
            };
            Some(FoundTitle {
                title: SubdlTitle {
                    sd_id: id,
                    name,
                    year: number(item.get("releaseYear")).filter(|y| *y > 0),
                    kind,
                    imdb_id: text(item.get("imdbId")),
                    tmdb_id: number(item.get("tmdbId")),
                    source: OnlineSource::SubSource,
                },
                season,
            })
        })
        .collect())
}

/// Season, episode and last episode a release name names (`Show.S01E02.1080p`, `S02E02-E03`).
fn episode_of(release: &str) -> Option<(u32, u32, Option<u32>)> {
    // `detect` reads a file name with the show in front; any name stands in for it.
    let info = crate::series::detect(Path::new(&format!("x.{release}.srt")))?;
    Some((info.season, info.episode?, info.last_episode))
}

/// One result; `season`: the season of the show's entry, for results that name no episode.
fn parse_subtitle(item: &Value, season: Option<u32>) -> Option<SubdlSubtitle> {
    let id = number(item.get("subtitleId"))?;
    let releases: Vec<String> = item
        .get("releaseInfo")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(|r| text(Some(r))).collect())
        .unwrap_or_default();
    let name = text(item.get("language"));
    let code = name.as_deref().and_then(language_code);
    let named = releases.iter().find_map(|r| episode_of(r));
    let release_name = releases.first().cloned().unwrap_or_default();
    let (season, episode, last) = match named {
        Some((s, e, last)) => (Some(s), Some(e), last),
        None => (season, None, None),
    };
    let fps = match item.get("framerate") {
        Some(Value::Number(n)) if n.as_f64().is_some_and(|f| f > 0.0) => Some(n.to_string()),
        other => text(other),
    };
    Some(SubdlSubtitle {
        release_name,
        archive_name: String::new(),
        url: format!("subsource:{id}"),
        language: code.map(str::to_owned),
        language_name: name.map(|n| n.replace('_', " ")),
        hearing_impaired: flag(item.get("hearingImpaired")),
        full_season: false,
        season,
        episode,
        episode_from: last.and(episode),
        episode_end: last,
        fps,
        author: item
            .get("contributors")
            .and_then(Value::as_array)
            .and_then(|c| c.first())
            .and_then(|c| text(c.get("displayname"))),
        releases,
        comment: text(item.get("commentary")),
        hints: FlagHints::default(),
        fits: false,
        suggested: SuggestedFlags::default(),
        covers: Vec::new(),
        fits_paths: Vec::new(),
        source: OnlineSource::SubSource,
        file_id: None,
        foreign_parts_only: flag(item.get("foreignParts")),
        moviehash_match: false,
        machine_translated: false,
        download_count: number(item.get("downloads")),
    })
}

/// One answered page of `/subtitles`.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub subtitles: Vec<SubdlSubtitle>,
    pub total_pages: u32,
}

/// The answer to `/subtitles`; `season`: the season of the show's entry.
pub fn parse_subtitles(status: u16, body: &str, season: Option<u32>) -> Result<Page, AppError> {
    let json = checked_answer(status, body, "search")?;
    let data = json
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(unreadable)?;
    Ok(Page {
        subtitles: data
            .iter()
            .filter_map(|item| parse_subtitle(item, season))
            .collect(),
        total_pages: json
            .get("pagination")
            .and_then(|p| number(p.get("pages")))
            .unwrap_or(1)
            .max(1),
    })
}

/// Searches SubSource with a cache in SQLite; holds the SubSource key.
pub struct SubSource {
    transport: Arc<dyn SubSourceTransport>,
    db: Option<Arc<Db>>,
    secrets: Secrets,
}

impl SubSource {
    pub fn new(
        transport: Arc<dyn SubSourceTransport>,
        db: Option<Arc<Db>>,
        secrets: Secrets,
    ) -> SubSource {
        SubSource {
            transport,
            db,
            secrets,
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
                "No SubSource key: add it under Settings › SubSource.".to_owned(),
            )
        })
    }

    /// Checks `input` with SubSource (a search by a known IMDb id), keeps it and empties the
    /// cache. The key never goes back to the window.
    pub fn set_key(&self, input: &str) -> Result<KeyStatus, AppError> {
        let input = input.trim();
        if input.is_empty() || input.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(invalid("Paste the SubSource API key without spaces."));
        }
        let key = ApiKey::new(input)?;
        let query = [
            ("searchType", "imdb".to_owned()),
            ("imdb", CHECK_IMDB.to_owned()),
        ];
        let (status, _) = self.get("/movies/search", &query, &key)?;
        match status {
            200..=299 => {}
            401 | 403 => {
                return Err(invalid(
                    "SubSource does not accept this key. Copy the API key from the API tab of your account on subsource.net.",
                ));
            }
            429 => return Err(too_many()),
            status => {
                return Err(AppError::ToolFailed(format!(
                    "SubSource answered HTTP {status} when checking the key. Try again later."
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

    /// One search, from the cache unless `refresh`: the title (the first with the TMDB id when
    /// given, of the season when given), then its subtitles in each language, up to
    /// [`MAX_PAGES`] each. A result with a failed later page is not cached.
    pub fn search(&self, search: &Search, refresh: bool, now_ms: i64) -> Result<Fetched, AppError> {
        let key = self.key()?;
        let cache_key = search.cache_key();
        if !refresh && let Some(cached) = self.cached(&cache_key, now_ms) {
            log::debug!(
                "SubSource search from the cache ({} subtitles)",
                cached.subtitles.len()
            );
            return Ok(cached);
        }
        let mut fetched = Fetched {
            titles: Vec::new(),
            subtitles: Vec::new(),
            total_pages: 0,
            pages_loaded: 0,
            partial: None,
            cached_at_ms: None,
            requests: 0,
        };
        let (movie_id, season) = match (&search.title_search, search.movie_id) {
            (_, Some(id)) => (Some(id), search.season),
            (Some(parameters), None) => {
                fetched.requests += 1;
                let (status, body) = self.get("/movies/search", parameters, &key)?;
                let mut found = parse_titles(status, &body)?;
                // The entry for the TMDB id, of the season searched, first.
                if let Some(tmdb) = search.tmdb_id {
                    found.retain(|f| f.title.tmdb_id == Some(tmdb));
                }
                if let Some(season) = search.season {
                    found.sort_by_key(|f| f.season != Some(season));
                }
                let chosen = found.first().map(|f| (f.title.sd_id, f.season));
                fetched.titles = found.into_iter().map(|f| f.title).collect();
                match chosen {
                    Some((id, season)) => (Some(id), season.or(search.season)),
                    None => (None, search.season),
                }
            }
            (None, None) => (None, search.season),
        };
        if let Some(movie_id) = movie_id {
            let languages: Vec<Option<&str>> = if search.names.is_empty() {
                vec![None]
            } else {
                search.names.iter().map(|n| Some(*n)).collect()
            };
            'languages: for language in languages {
                let mut page = 1;
                loop {
                    fetched.requests += 1;
                    match self.page(movie_id, language, page, season, &key) {
                        Ok(next) => {
                            fetched.subtitles.extend(next.subtitles);
                            fetched.pages_loaded += 1;
                            if page == 1 {
                                fetched.total_pages += next.total_pages.min(MAX_PAGES);
                            }
                            if page >= next.total_pages.min(MAX_PAGES) {
                                break;
                            }
                            page += 1;
                        }
                        // The first page of the first language: the search failed.
                        Err(e) if fetched.pages_loaded == 0 => return Err(e),
                        Err(e) => {
                            log::warn!("SubSource search: a page failed: {e}");
                            fetched.partial = Some(format!(
                                "Only {} pages could be loaded: {e}",
                                fetched.pages_loaded
                            ));
                            break 'languages;
                        }
                    }
                }
            }
        }
        fetched.total_pages = fetched.total_pages.max(1);
        // An episode: its results and those that name none (packs, or a name without a code).
        if let (Some(season), Some(episode)) = (season, search.episode) {
            let wanted = ListedEpisode {
                path: String::new(),
                file_name: String::new(),
                episode,
                last_episode: None,
            };
            fetched.subtitles.retain(|s| covers(s, season, &wanted));
        }
        let mut seen: Vec<String> = Vec::new();
        fetched.subtitles.retain(|s| {
            let new = !seen.contains(&s.url);
            seen.push(s.url.clone());
            new
        });
        log::info!(
            "SubSource search: {} subtitles, {} pages",
            fetched.subtitles.len(),
            fetched.pages_loaded
        );
        if fetched.partial.is_none() {
            self.store(&cache_key, &fetched, now_ms);
        }
        Ok(fetched)
    }

    /// A search for the listed file of `reference` (or none): "fits" against its name; a TMDB id
    /// alone searches the file's name and takes the title with that id.
    pub fn search_for(
        &self,
        query: &SubdlQuery,
        reference: Option<&Reference>,
        refresh: bool,
        now_ms: i64,
    ) -> Result<SubdlResult, AppError> {
        self.search_with(
            query,
            reference.map(|r| &r.name_query),
            reference.map(|r| r.file_name.as_str()),
            refresh,
            now_ms,
        )
    }

    /// A search for the listed episodes of one season (as SubDL, P7a).
    pub fn search_for_season(
        &self,
        query: &SubdlQuery,
        season: &SeasonReference,
        refresh: bool,
        now_ms: i64,
    ) -> Result<SubdlResult, AppError> {
        let mut result =
            self.search_with(query, Some(&season.name_query), None, refresh, now_ms)?;
        mark_episodes(&mut result, season);
        Ok(result)
    }

    fn search_with(
        &self,
        query: &SubdlQuery,
        name_query: Option<&SubdlQuery>,
        file_name: Option<&str>,
        refresh: bool,
        now_ms: i64,
    ) -> Result<SubdlResult, AppError> {
        let search = Search::new(query, name_query)?;
        let fetched = self.search(&search, refresh, now_ms)?;
        let mut notes = Vec::new();
        if !search.unknown_languages.is_empty() {
            notes.push(format!(
                "SubSource has no {}.",
                search.unknown_languages.join(", ")
            ));
        }
        if let Some(id) = search.tmdb_id
            && search.movie_id.is_none()
            && fetched.titles.is_empty()
        {
            notes.push(format!(
                "SubSource found no title with TMDB id {id} by the name; search by title or IMDb id."
            ));
        }
        let note = (!notes.is_empty()).then(|| notes.join(" "));
        let mut result = present(fetched, &search.query.languages, file_name, note);
        result.source = OnlineSource::SubSource;
        Ok(result)
    }

    fn page(
        &self,
        movie_id: u32,
        language: Option<&str>,
        page: u32,
        season: Option<u32>,
        key: &ApiKey,
    ) -> Result<Page, AppError> {
        let mut query: Vec<(&str, String)> = vec![
            ("movieId", movie_id.to_string()),
            ("limit", PER_PAGE.to_string()),
        ];
        if let Some(language) = language {
            query.push(("language", language.to_owned()));
        }
        if page > 1 {
            query.push(("page", page.to_string()));
        }
        let (status, body) = self.get("/subtitles", &query, key)?;
        parse_subtitles(status, &body, season)
    }

    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        let answer = self.transport.get(path, query, key);
        match &answer {
            Ok((status, _)) => log::debug!("SubSource {path}: HTTP {status}"),
            Err(e) => log::warn!("SubSource {path}: {e}"),
        }
        answer
    }

    fn cached(&self, cache_key: &str, now_ms: i64) -> Option<Fetched> {
        let db = self.db.as_ref()?;
        let row: Option<(String, i64)> = db
            .read(|c| {
                c.query_row(
                    "SELECT result, fetched_at FROM subsource_cache WHERE query = ?1",
                    params![cache_key],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
            })
            .unwrap_or_else(|e| {
                log::warn!("Reading the SubSource cache failed: {e}");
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
                "INSERT INTO subsource_cache (query, result, fetched_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(query) DO UPDATE SET result = excluded.result,
                 fetched_at = excluded.fetched_at",
                params![cache_key, json, now_ms],
            )?;
            t.execute(
                "DELETE FROM subsource_cache WHERE fetched_at < ?1 OR query NOT IN
                 (SELECT query FROM subsource_cache ORDER BY fetched_at DESC LIMIT ?2)",
                params![now_ms - CACHE_MAX_AGE_MS, CACHE_MAX_ENTRIES],
            )
        });
        if let Err(e) = written {
            log::warn!("Storing a SubSource search failed: {e}");
        }
    }

    pub fn clear_cache(&self) {
        let Some(db) = &self.db else { return };
        if let Err(e) = db.write(|t| t.execute("DELETE FROM subsource_cache", [])) {
            log::warn!("Emptying the SubSource cache failed: {e}");
        }
    }

    pub fn cache_size(&self) -> u32 {
        self.db
            .as_ref()
            .and_then(|db| {
                db.read(|c| c.query_row("SELECT COUNT(*) FROM subsource_cache", [], |r| r.get(0)))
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
            .title_search
            .as_ref()?
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }

    #[test]
    fn languages_map_both_ways() {
        assert_eq!(language_names("en"), ["english"]);
        assert_eq!(language_names("PT"), ["portuguese", "brazilian_portuguese"]);
        assert!(language_names("XX").is_empty());
        assert_eq!(language_code("English"), Some("EN"));
        assert_eq!(language_code("Brazilian_Portuguese"), Some("PT-BR"));
        assert_eq!(language_code("klingon"), None);
    }

    #[test]
    fn a_title_goes_as_text_with_year_type_and_season() {
        let search = Search::new(
            &SubdlQuery {
                title: Some("Breaking Bad".to_owned()),
                kind: Some(SubdlType::Tv),
                year: Some(2008),
                season: Some(2),
                episode: Some(3),
                languages: vec!["DE".to_owned(), "EN".to_owned()],
                ..SubdlQuery::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(get(&search, "searchType"), Some("text"));
        assert_eq!(get(&search, "q"), Some("breaking bad"));
        assert_eq!(get(&search, "year"), Some("2008"));
        assert_eq!(get(&search, "type"), Some("series"));
        assert_eq!(get(&search, "season"), Some("2"));
        assert_eq!(search.names, ["english", "german"]);
        assert_eq!(search.episode, Some(3));
    }

    #[test]
    fn an_imdb_id_wins_over_the_title() {
        let search = Search::new(
            &SubdlQuery {
                title: Some("Inception".to_owned()),
                imdb_id: Some("tt1375666".to_owned()),
                kind: Some(SubdlType::Movie),
                ..SubdlQuery::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(get(&search, "searchType"), Some("imdb"));
        assert_eq!(get(&search, "imdb"), Some("tt1375666"));
        assert_eq!(get(&search, "q"), None);
        assert_eq!(get(&search, "type"), Some("movie"));
    }

    #[test]
    fn a_tmdb_id_needs_the_name_of_the_file() {
        let by_id = SubdlQuery {
            tmdb_id: Some(27205),
            kind: Some(SubdlType::Movie),
            ..SubdlQuery::default()
        };
        let error = Search::new(&by_id, None).unwrap_err().to_string();
        assert!(error.contains("cannot search by TMDB id"), "{error}");
        let name = SubdlQuery {
            title: Some("Inception".to_owned()),
            year: Some(2010),
            ..SubdlQuery::default()
        };
        let search = Search::new(&by_id, Some(&name)).unwrap();
        assert_eq!(get(&search, "q"), Some("inception"));
        assert_eq!(get(&search, "year"), Some("2010"));
        assert_eq!(search.tmdb_id, Some(27205));
    }

    #[test]
    fn a_chosen_title_skips_the_title_search() {
        let search = Search::new(
            &SubdlQuery {
                sd_id: Some(42),
                ..SubdlQuery::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(search.title_search, None);
        assert_eq!(search.movie_id, Some(42));
    }

    #[test]
    fn unknown_languages_are_named_and_only_unknown_ones_refused() {
        let mut query = SubdlQuery {
            title: Some("A".to_owned()),
            languages: vec!["EN".to_owned(), "XX".to_owned()],
            ..SubdlQuery::default()
        };
        let search = Search::new(&query, None).unwrap();
        assert_eq!(search.unknown_languages, ["XX"]);
        query.languages = vec!["XX".to_owned()];
        assert!(Search::new(&query, None).is_err());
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
    }

    #[test]
    fn titles_are_read_with_their_season() {
        let body = serde_json::json!({"success": true, "data": [
            {"movieId": 7, "title": "Show", "type": "tvseries", "releaseYear": 2020,
             "imdbId": "tt1", "tmdbId": "1399", "season": 2},
            {"movieId": 8, "title": "Film", "type": "movie", "releaseYear": 2010},
            {"title": "no id"}
        ]})
        .to_string();
        let titles = parse_titles(200, &body).unwrap();
        assert_eq!(titles.len(), 2);
        assert_eq!(titles[0].title.name, "Show · Season 2");
        assert_eq!(titles[0].title.tmdb_id, Some(1399));
        assert_eq!(titles[0].title.kind, Some(SubdlType::Tv));
        assert_eq!(titles[0].season, Some(2));
        assert_eq!(titles[0].title.source, OnlineSource::SubSource);
        assert_eq!(titles[1].title.kind, Some(SubdlType::Movie));
    }

    #[test]
    fn a_result_is_read_as_the_table_shows_it() {
        let body = serde_json::json!({"success": true, "data": [
            {"subtitleId": 12345, "language": "english",
             "releaseInfo": ["Show.S01E02.1080p.WEB", "Show.S01E02.720p"],
             "commentary": "synced", "hearingImpaired": true, "foreignParts": true,
             "framerate": "23.976", "downloads": 150,
             "contributors": [{"id": 1, "displayname": "someone"}]},
            {"subtitleId": 9, "language": "Brazilian_Portuguese", "releaseInfo": ["Show.Season.1"]},
            {"language": "english"}
        ], "pagination": {"page": 1, "pages": 3}})
        .to_string();
        let page = parse_subtitles(200, &body, Some(1)).unwrap();
        assert_eq!(page.total_pages, 3);
        assert_eq!(page.subtitles.len(), 2);
        let first = &page.subtitles[0];
        assert_eq!(first.url, "subsource:12345");
        assert_eq!(first.language.as_deref(), Some("EN"));
        assert_eq!(first.release_name, "Show.S01E02.1080p.WEB");
        assert_eq!(
            first.releases,
            ["Show.S01E02.1080p.WEB", "Show.S01E02.720p"]
        );
        assert_eq!((first.season, first.episode), (Some(1), Some(2)));
        assert!(first.hearing_impaired && first.foreign_parts_only);
        assert_eq!(first.fps.as_deref(), Some("23.976"));
        assert_eq!(first.download_count, Some(150));
        assert_eq!(first.author.as_deref(), Some("someone"));
        assert_eq!(first.comment.as_deref(), Some("synced"));
        assert_eq!(first.source, OnlineSource::SubSource);
        let second = &page.subtitles[1];
        assert_eq!(second.language.as_deref(), Some("PT-BR"));
        assert_eq!((second.season, second.episode), (Some(1), None));
        assert_eq!(
            second.language_name.as_deref(),
            Some("Brazilian Portuguese")
        );
    }

    #[test]
    fn a_double_episode_is_a_range() {
        let body = serde_json::json!({"data": [
            {"subtitleId": 1, "language": "english", "releaseInfo": ["Show.S02E02-E03.WEB"]}
        ]})
        .to_string();
        let page = parse_subtitles(200, &body, Some(2)).unwrap();
        let s = &page.subtitles[0];
        assert_eq!(
            (s.season, s.episode_from, s.episode_end),
            (Some(2), Some(2), Some(3))
        );
    }

    #[test]
    fn error_answers() {
        assert!(matches!(
            parse_titles(401, ""),
            Err(AppError::InvalidState(_))
        ));
        assert!(
            parse_titles(429, "")
                .unwrap_err()
                .to_string()
                .contains("too many")
        );
        assert!(
            parse_titles(503, "")
                .unwrap_err()
                .to_string()
                .contains("503")
        );
        let bad = parse_titles(400, r#"{"message":"q is required"}"#).unwrap_err();
        assert!(bad.to_string().contains("q is required"));
        let refused = parse_titles(200, r#"{"success":false,"message":"nope"}"#).unwrap_err();
        assert!(refused.to_string().contains("nope"));
        assert!(parse_titles(200, "<html>").is_err());
        assert!(parse_subtitles(200, "{}", None).is_err());
    }

    #[test]
    fn a_network_error_never_holds_the_key() {
        let key = ApiKey::new("abc123secret").unwrap();
        assert!(
            !unreachable("/subtitles", "bad abc123secret", &key)
                .to_string()
                .contains("abc123secret")
        );
    }
}
