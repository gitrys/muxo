//! Online subtitles from Jimaku (D195): Japanese subtitles for anime, found by TMDB id or title,
//! listed as files per entry; results cached in SQLite, the API key in the keyring (`secrets`).
//! API: <https://jimaku.cc/api/docs> (OpenAPI at `/api/openapi.json`).
//!
//! A search takes two steps: `/entries/search` finds the anime (by `tmdb_id=tv:N` or `movie:N`,
//! else by name), `/entries/<id>/files` lists its files, for one episode when one is asked for.
//! Jimaku has (almost) only Japanese subtitles and no hearing-impaired or forced marks: every
//! result counts as Japanese, and a search without Japanese among the chosen languages sends no
//! request. The results take the form of SubDL's (`SubdlResult`).
//!
//! Privacy (as TMDB, D29, SubDL, D71, SubSource, D194): the TMDB id, title, type and episode leave
//! the computer, never a path, a file name or the video's hash. The key goes as header
//! `Authorization`, never in a URL, and only to `jimaku.cc`.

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

pub const BASE_URL: &str = "https://jimaku.cc/api";
const NETWORK_TIMEOUT: Duration = Duration::from_secs(15);
/// Longest answer read; an entry's file list is far below.
const MAX_ANSWER_BYTES: u64 = 4 * 1024 * 1024;
/// How long a cached search counts (as SubDL's).
pub const CACHE_MAX_AGE_MS: i64 = crate::subdl::CACHE_MAX_AGE_MS;
/// Most searches kept; the oldest go first.
pub const CACHE_MAX_ENTRIES: u32 = crate::subdl::CACHE_MAX_ENTRIES;
/// Entries shown as other titles; the files are listed for the first only.
const MAX_TITLES: usize = 20;

pub const CACHE_MIGRATIONS: TableMigrations = TableMigrations {
    table: "jimaku_cache",
    steps: &["CREATE TABLE jimaku_cache (
        query TEXT PRIMARY KEY,
        result TEXT NOT NULL,
        fetched_at INTEGER NOT NULL
    );"],
};

/// The anime searched to check a key: any valid key finds it.
const CHECK_QUERY: &str = "frieren";

/// The only language Jimaku is searched for.
pub const LANGUAGE: &str = "JA";

/// The search Jimaku takes: how to find the entry, and which episode to list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    /// The parameters of `/entries/search`; `None` when the entry is known (`entry_id`).
    entry_search: Option<Vec<(&'static str, String)>>,
    /// Jimaku's id of an entry chosen in the window (`sd_id` of the query).
    entry_id: Option<u32>,
    season: Option<u32>,
    episode: Option<u32>,
    /// Japanese is not among the chosen languages: nothing is sent.
    pub without_japanese: bool,
    /// The checked query, for the languages the groups are ordered by.
    pub query: SubdlQuery,
}

fn invalid(message: &str) -> AppError {
    AppError::InvalidInput(message.to_owned())
}

impl Search {
    /// The search for `query` (checked as SubDL's), or why it cannot be sent. A TMDB id goes as
    /// `tv:N` or `movie:N`; without one the title (or `title`, the file's name) goes as text.
    pub fn new(query: &SubdlQuery, title: Option<&SubdlQuery>) -> Result<Search, AppError> {
        let query = query.checked()?;
        let series = query.kind != Some(SubdlType::Movie);
        let without_japanese = !query.languages.is_empty()
            && !query
                .languages
                .iter()
                .any(|l| l.eq_ignore_ascii_case(LANGUAGE));
        let entry_search = if query.sd_id.is_some() {
            None
        } else {
            let mut out: Vec<(&'static str, String)> = vec![("anime", "true".to_owned())];
            let text = query
                .title
                .clone()
                .or_else(|| title.and_then(|t| t.checked().ok()).and_then(|t| t.title));
            if let Some(tmdb) = query.tmdb_id {
                let kind = if series { "tv" } else { "movie" };
                out.push(("tmdb_id", format!("{kind}:{tmdb}")));
            } else if let Some(text) = text {
                out.push(("query", text));
            } else if query.imdb_id.is_some() {
                return Err(invalid(
                    "Jimaku cannot search by IMDb id: type the title or tmdb:ID.",
                ));
            } else {
                return Err(invalid("Search Jimaku by title or TMDB id."));
            }
            Some(out)
        };
        Ok(Search {
            entry_search,
            entry_id: query.sd_id,
            season: query.season.filter(|_| series),
            episode: query.episode.filter(|_| series),
            without_japanese,
            query,
        })
    }

    fn cache_key(&self) -> String {
        // 2: files say their season (D242); what was kept before that does not count.
        serde_json::json!([
            2,
            self.entry_search,
            self.entry_id,
            self.season,
            self.episode
        ])
        .to_string()
    }
}

// --- Talking to Jimaku ----------------------------------------------------------------------

/// Talks to Jimaku. The app uses [`HttpTransport`]; tests answer without a network.
pub trait JimakuTransport: Send + Sync {
    /// GET `path` (below `/api`) with `query` and the key as header `Authorization`; returns HTTP
    /// status and body.
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError>;

    /// GET a file `url` on `jimaku.cc` ([`download::is_jimaku_link`]): HTTP status and at most
    /// [`crate::subdl::download::MAX_DOWNLOAD_BYTES`] bytes, else
    /// [`crate::subdl::download::too_large`]. The key goes with it only when `key` is given.
    fn download(&self, url: &str, key: Option<&ApiKey>) -> Result<(u16, Vec<u8>), AppError>;
}

pub struct HttpTransport {
    agent: ureq::Agent,
    /// For a file: a longer time limit and no redirect, so the key header never goes to another
    /// host; [`HttpTransport::download`] follows one without the key.
    downloads: ureq::Agent,
    /// A redirect of a download without the key: `https` only, at most 3 more.
    files: ureq::Agent,
}

const USER_AGENT: &str = concat!("Muxo/", env!("CARGO_PKG_VERSION"));

impl Default for HttpTransport {
    fn default() -> Self {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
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
            .https_only(true)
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

impl JimakuTransport for HttpTransport {
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        let mut request = self
            .agent
            .get(format!("{BASE_URL}{path}"))
            .header("Authorization", key.as_str())
            .header("Accept", "application/json");
        for (name, value) in query {
            request = request.query(*name, value);
        }
        let response = request
            .call()
            .map_err(|e| unreachable(path, &e.to_string(), Some(key)))?;
        let status = response.status().as_u16();
        let body = response
            .into_body()
            .with_config()
            .limit(MAX_ANSWER_BYTES)
            .read_to_string()
            .map_err(|e| unreachable(path, &e.to_string(), Some(key)))?;
        Ok((status, body))
    }

    fn download(&self, url: &str, key: Option<&ApiKey>) -> Result<(u16, Vec<u8>), AppError> {
        if !download::is_jimaku_link(url) {
            return Err(AppError::InvalidInput("This is no Jimaku file.".to_owned()));
        }
        let mut request = self.downloads.get(url);
        if let Some(key) = key {
            request = request.header("Authorization", key.as_str());
        }
        let mut response = request
            .call()
            .map_err(|e| unreachable("download", &e.to_string(), key))?;
        let mut status = response.status().as_u16();
        if (300..400).contains(&status) {
            // A file elsewhere (a CDN) is fetched without the key, over https only.
            let location = response
                .headers()
                .get("location")
                .and_then(|l| l.to_str().ok())
                .map(str::to_owned);
            let Some(link) = location.filter(|l| key.is_none() && l.starts_with("https://")) else {
                return Err(AppError::ToolFailed(
                    "Jimaku sent the download elsewhere; Muxo does not follow it.".to_owned(),
                ));
            };
            response = self
                .files
                .get(link)
                .call()
                .map_err(|_| unreachable("download", "the redirected request failed", None))?;
            status = response.status().as_u16();
        }
        let bytes = match response
            .into_body()
            .with_config()
            .limit(crate::subdl::download::MAX_DOWNLOAD_BYTES)
            .read_to_vec()
        {
            Ok(bytes) => bytes,
            Err(ureq::Error::BodyExceedsLimit(_)) => {
                return Err(crate::subdl::download::too_large());
            }
            Err(e) => return Err(unreachable("download", &e.to_string(), key)),
        };
        Ok((status, bytes))
    }
}

/// The key goes in a header, not the URL; a reason that holds it all the same is left out.
fn unreachable(path: &str, reason: &str, key: Option<&ApiKey>) -> AppError {
    let reason = if key.is_some_and(|k| reason.contains(k.as_str())) {
        "the request failed"
    } else {
        reason
    };
    AppError::ToolFailed(format!(
        "Jimaku is not reachable ({path}): {reason}. Check the internet connection and try again."
    ))
}

fn rejected() -> AppError {
    AppError::InvalidState(
        "Jimaku rejected the API key. Check it under Settings › Jimaku.".to_owned(),
    )
}

fn too_many() -> AppError {
    AppError::ToolFailed(
        "Jimaku got too many requests from this connection. Wait a minute and try again."
            .to_owned(),
    )
}

fn unreadable() -> AppError {
    AppError::ToolFailed("Jimaku sent an answer Muxo cannot read. Try again later.".to_owned())
}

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

/// Maps an answer (any HTTP status) to its JSON, or an error for the window.
fn checked_answer(status: u16, body: &str, what: &str) -> Result<Value, AppError> {
    match status {
        401 | 403 => return Err(rejected()),
        429 => return Err(too_many()),
        200..=299 => {}
        500.. => {
            return Err(AppError::ToolFailed(format!(
                "Jimaku answered HTTP {status}. Try again later."
            )));
        }
        _ => {
            let message = serde_json::from_str::<Value>(body)
                .ok()
                .and_then(|j| text(j.get("error")));
            return Err(AppError::ToolFailed(match message {
                Some(message) => format!("The Jimaku {what} failed: {message}"),
                None => format!("The Jimaku {what} failed (HTTP {status})."),
            }));
        }
    }
    serde_json::from_str(body).map_err(|_| unreadable())
}

/// The TMDB id of `tv:123` or `movie:123`.
fn tmdb_of(value: Option<&Value>) -> Option<u32> {
    let value = text(value)?;
    value.rsplit(':').next()?.parse().ok()
}

/// The answer to `/entries/search`: one title per entry (anime only).
pub fn parse_entries(status: u16, body: &str) -> Result<Vec<SubdlTitle>, AppError> {
    let json = checked_answer(status, body, "search")?;
    let data = json.as_array().ok_or_else(unreadable)?;
    Ok(data
        .iter()
        .filter_map(|item| {
            let id = number(item.get("id"))?;
            let name = text(item.get("english_name")).or_else(|| text(item.get("name")))?;
            let movie = item
                .get("flags")
                .and_then(|f| f.get("movie"))
                .and_then(Value::as_bool)
                == Some(true);
            Some(SubdlTitle {
                sd_id: id,
                name,
                year: None,
                kind: Some(if movie {
                    SubdlType::Movie
                } else {
                    SubdlType::Tv
                }),
                imdb_id: None,
                tmdb_id: tmdb_of(item.get("tmdb_id")),
                source: OnlineSource::Jimaku,
            })
        })
        .collect())
}

/// The season a title or a file names: `S02E05`, "Season 2", "2nd Season", "S2" ("Part 2" is not
/// one).
fn season_of(name: &str) -> Option<u32> {
    let words: Vec<String> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let number = |word: &str| -> Option<u32> {
        (word.len() <= 2 && word.bytes().all(|b| b.is_ascii_digit()))
            .then(|| word.parse().ok())
            .flatten()
    };
    let ordinal = |word: &str| {
        ["st", "nd", "rd", "th"]
            .iter()
            .find_map(|end| word.strip_suffix(end))
            .and_then(number)
    };
    words.iter().enumerate().find_map(|(i, word)| {
        if word == "season" {
            let after = words.get(i + 1).and_then(|w| number(w));
            let before = i.checked_sub(1).and_then(|i| ordinal(&words[i]));
            return before.or(after);
        }
        let rest = word.strip_prefix('s')?;
        number(rest.split_once('e').map_or(rest, |(season, _)| season))
    })
}

/// The episode an anime file names: `SxxEyy` as Muxo reads series names, else the last number of
/// one to three digits standing alone (`[Group] Show - 05 [1080p].ass`, `Show 05v2.srt`), not a
/// year, a resolution or a hash.
pub fn episode_of(name: &str) -> Option<(u32, Option<u32>)> {
    if let Some(info) = crate::series::detect(Path::new(name))
        && let Some(episode) = info.episode
    {
        return Some((episode, info.last_episode));
    }
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    stem.split(|c: char| !c.is_ascii_alphanumeric())
        .rev()
        .filter_map(|token| {
            // A version (`05v2`) or an `E` (`E05`, `EP05`) around the number.
            let token = token.to_ascii_lowercase();
            let token = token
                .strip_prefix("ep")
                .or_else(|| token.strip_prefix('e'))
                .unwrap_or(&token);
            let token = match token.split_once('v') {
                Some((number, version))
                    if !version.is_empty() && version.bytes().all(|b| b.is_ascii_digit()) =>
                {
                    number
                }
                _ => token,
            };
            (!token.is_empty() && token.len() <= 3 && token.bytes().all(|b| b.is_ascii_digit()))
                .then(|| token.parse::<u32>().ok())
                .flatten()
        })
        .find(|n| *n > 0)
        .map(|episode| (episode, None))
}

/// One file; `season`: what a file of a series is for that names no season itself.
fn parse_file(item: &Value, season: Option<u32>, series: bool) -> Option<SubdlSubtitle> {
    let name = text(item.get("name"))?;
    let url = text(item.get("url")).filter(|u| download::is_jimaku_link(u))?;
    let release = name
        .rsplit_once('.')
        .map_or(name.as_str(), |(stem, _)| stem)
        .to_owned();
    let named = if series { episode_of(&name) } else { None };
    let named_season = season_of(&name);
    let (episode, last) = match named {
        Some((episode, last)) => (Some(episode), last),
        None => (None, None),
    };
    Some(SubdlSubtitle {
        release_name: release,
        archive_name: name,
        url,
        language: Some(LANGUAGE.to_owned()),
        language_name: Some("japanese".to_owned()),
        hearing_impaired: false,
        // A file without an episode in its name is for the whole season (an archive, mostly).
        full_season: series && episode.is_none(),
        season: if series {
            named_season.or(season)
        } else {
            None
        },
        episode,
        episode_from: last.and(episode),
        episode_end: last,
        fps: None,
        author: None,
        releases: Vec::new(),
        comment: None,
        hints: FlagHints::default(),
        fits: false,
        suggested: SuggestedFlags::default(),
        covers: Vec::new(),
        fits_paths: Vec::new(),
        source: OnlineSource::Jimaku,
        file_id: None,
        foreign_parts_only: false,
        moviehash_match: false,
        machine_translated: false,
        download_count: None,
    })
}

/// The answer to `/entries/<id>/files`; `season` is that of files that name none.
pub fn parse_files(
    status: u16,
    body: &str,
    season: Option<u32>,
    series: bool,
) -> Result<Vec<SubdlSubtitle>, AppError> {
    let json = checked_answer(status, body, "search")?;
    let data = json.as_array().ok_or_else(unreadable)?;
    Ok(data
        .iter()
        .filter_map(|item| parse_file(item, season, series))
        .collect())
}

/// Searches Jimaku with a cache in SQLite; holds the Jimaku key.
pub struct Jimaku {
    transport: Arc<dyn JimakuTransport>,
    db: Option<Arc<Db>>,
    secrets: Secrets,
}

impl Jimaku {
    pub fn new(
        transport: Arc<dyn JimakuTransport>,
        db: Option<Arc<Db>>,
        secrets: Secrets,
    ) -> Jimaku {
        Jimaku {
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
            AppError::InvalidState("No Jimaku key: add it under Settings › Jimaku.".to_owned())
        })
    }

    /// Checks `input` with Jimaku (a search by name), keeps it and empties the cache. The key
    /// never goes back to the window.
    pub fn set_key(&self, input: &str) -> Result<KeyStatus, AppError> {
        let input = input.trim();
        if input.is_empty() || input.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(invalid("Paste the Jimaku API key without spaces."));
        }
        let key = ApiKey::new(input)?;
        let query = [
            ("anime", "true".to_owned()),
            ("query", CHECK_QUERY.to_owned()),
        ];
        let (status, _) = self.get("/entries/search", &query, &key)?;
        match status {
            200..=299 => {}
            401 | 403 => {
                return Err(invalid(
                    "Jimaku does not accept this key. Copy the API key from your account page on jimaku.cc.",
                ));
            }
            429 => return Err(too_many()),
            status => {
                return Err(AppError::ToolFailed(format!(
                    "Jimaku answered HTTP {status} when checking the key. Try again later."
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

    /// One search, from the cache unless `refresh`: the entry (of the season when an entry names
    /// it), then its files, of the episode when one is asked for.
    pub fn search(&self, search: &Search, refresh: bool, now_ms: i64) -> Result<Fetched, AppError> {
        let mut fetched = Fetched {
            titles: Vec::new(),
            subtitles: Vec::new(),
            total_pages: 1,
            pages_loaded: 0,
            partial: None,
            cached_at_ms: None,
            requests: 0,
        };
        if search.without_japanese {
            return Ok(fetched);
        }
        let key = self.key()?;
        let cache_key = search.cache_key();
        if !refresh && let Some(cached) = self.cached(&cache_key, now_ms) {
            log::debug!(
                "Jimaku search from the cache ({} files)",
                cached.subtitles.len()
            );
            return Ok(cached);
        }
        let mut series = search.query.kind != Some(SubdlType::Movie);
        // The season of files that name none: what the search or the entry says. An entry that says
        // nothing is the first season; none is taken for a later one (D242).
        let mut assumed = Some(search.season.unwrap_or(1));
        let entry = match (&search.entry_search, search.entry_id) {
            (_, Some(id)) => Some(id),
            (Some(parameters), None) => {
                fetched.requests += 1;
                let (status, body) = self.get("/entries/search", parameters, &key)?;
                let mut found = parse_entries(status, &body)?;
                // The entry of the season searched first; Jimaku has one per season, mostly.
                if let Some(season) = search.season {
                    found.sort_by_key(|t| match season_of(&t.name) {
                        Some(named) => {
                            if named == season {
                                0
                            } else {
                                2
                            }
                        }
                        None => 1,
                    });
                }
                found.truncate(MAX_TITLES);
                let named = found.first().and_then(|t| season_of(&t.name));
                if let Some(season) = search.season
                    && named.unwrap_or(1) != season
                {
                    assumed = None;
                }
                let chosen = found
                    .first()
                    .filter(|_| {
                        search.season.is_none() || named.is_none() || named == search.season
                    })
                    .map(|t| t.sd_id);
                // The entry says whether it is a film, when the search did not.
                if search.query.kind.is_none()
                    && let Some(kind) = found.first().and_then(|t| t.kind)
                {
                    series = kind == SubdlType::Tv;
                }
                fetched.titles = found;
                chosen
            }
            (None, None) => None,
        };
        if let Some(entry) = entry {
            let mut query: Vec<(&str, String)> = Vec::new();
            if let Some(episode) = search.episode {
                query.push(("episode", episode.to_string()));
            }
            fetched.requests += 1;
            let (status, body) = self.get(&format!("/entries/{entry}/files"), &query, &key)?;
            fetched.subtitles = parse_files(status, &body, assumed, series)?;
            fetched.pages_loaded = 1;
            if let Some(season) = search.season.filter(|_| series) {
                fetched.subtitles.retain(|s| s.season == Some(season));
            }
        }
        // No title is known to be this season: nothing was listed, the window offers them all.
        if assumed.is_none() && fetched.subtitles.is_empty() {
            fetched.pages_loaded = 0;
            fetched.total_pages = 0;
        }
        // An episode: its files and those for the whole season (Jimaku filters by its own
        // reading of the names; Muxo keeps what it reads the same way).
        if let (Some(season), Some(episode)) = (search.season, search.episode) {
            let wanted = ListedEpisode {
                path: String::new(),
                file_name: String::new(),
                episode,
                last_episode: None,
            };
            for subtitle in &mut fetched.subtitles {
                // Jimaku chose the file for the episode: trust it where the name says nothing.
                if subtitle.episode.is_none() {
                    subtitle.episode = Some(episode);
                    subtitle.full_season = false;
                }
            }
            fetched.subtitles.retain(|s| covers(s, season, &wanted));
        }
        log::info!("Jimaku search: {} files", fetched.subtitles.len());
        self.store(&cache_key, &fetched, now_ms);
        Ok(fetched)
    }

    /// A search for the listed file of `reference` (or none): "fits" against its name.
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
        let note = if search.without_japanese {
            Some(
                "Jimaku has Japanese subtitles for anime only: choose Japanese among the languages to search it."
                    .to_owned(),
            )
        } else if search.entry_id.is_none() && fetched.titles.is_empty() {
            Some(
                "Jimaku found no anime for this search: try the Japanese or English title."
                    .to_owned(),
            )
        } else if let Some(season) = search.season
            && !fetched.titles.is_empty()
            && fetched.pages_loaded == 0
        {
            Some(format!(
                "Jimaku does not say which title is season {season}: choose it below to see its files."
            ))
        } else {
            None
        };
        let mut result = present(fetched, &search.query.languages, file_name, note);
        result.source = OnlineSource::Jimaku;
        Ok(result)
    }

    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        let answer = self.transport.get(path, query, key);
        match &answer {
            Ok((status, _)) => log::debug!("Jimaku {path}: HTTP {status}"),
            Err(e) => log::warn!("Jimaku {path}: {e}"),
        }
        answer
    }

    fn cached(&self, cache_key: &str, now_ms: i64) -> Option<Fetched> {
        let db = self.db.as_ref()?;
        let row: Option<(String, i64)> = db
            .read(|c| {
                c.query_row(
                    "SELECT result, fetched_at FROM jimaku_cache WHERE query = ?1",
                    params![cache_key],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
            })
            .unwrap_or_else(|e| {
                log::warn!("Reading the Jimaku cache failed: {e}");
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
                "INSERT INTO jimaku_cache (query, result, fetched_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(query) DO UPDATE SET result = excluded.result,
                 fetched_at = excluded.fetched_at",
                params![cache_key, json, now_ms],
            )?;
            t.execute(
                "DELETE FROM jimaku_cache WHERE fetched_at < ?1 OR query NOT IN
                 (SELECT query FROM jimaku_cache ORDER BY fetched_at DESC LIMIT ?2)",
                params![now_ms - CACHE_MAX_AGE_MS, CACHE_MAX_ENTRIES],
            )
        });
        if let Err(e) = written {
            log::warn!("Storing a Jimaku search failed: {e}");
        }
    }

    pub fn clear_cache(&self) {
        let Some(db) = &self.db else { return };
        if let Err(e) = db.write(|t| t.execute("DELETE FROM jimaku_cache", [])) {
            log::warn!("Emptying the Jimaku cache failed: {e}");
        }
    }

    pub fn cache_size(&self) -> u32 {
        self.db
            .as_ref()
            .and_then(|db| {
                db.read(|c| c.query_row("SELECT COUNT(*) FROM jimaku_cache", [], |r| r.get(0)))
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
            .entry_search
            .as_ref()?
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }

    #[test]
    fn a_tmdb_id_goes_with_its_kind() {
        let tv = Search::new(
            &SubdlQuery {
                tmdb_id: Some(209867),
                kind: Some(SubdlType::Tv),
                season: Some(1),
                episode: Some(3),
                languages: vec!["JA".to_owned()],
                ..SubdlQuery::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(get(&tv, "tmdb_id"), Some("tv:209867"));
        assert_eq!(get(&tv, "anime"), Some("true"));
        assert_eq!(get(&tv, "query"), None);
        assert_eq!(tv.episode, Some(3));
        let movie = Search::new(
            &SubdlQuery {
                tmdb_id: Some(372058),
                kind: Some(SubdlType::Movie),
                episode: Some(3),
                ..SubdlQuery::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(get(&movie, "tmdb_id"), Some("movie:372058"));
        assert_eq!(movie.episode, None);
    }

    #[test]
    fn a_title_goes_as_text_and_an_imdb_id_alone_is_refused() {
        let search = Search::new(
            &SubdlQuery {
                title: Some("Sousou no Frieren".to_owned()),
                ..SubdlQuery::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(get(&search, "query"), Some("Sousou no Frieren"));
        let imdb = SubdlQuery {
            imdb_id: Some("tt22248376".to_owned()),
            ..SubdlQuery::default()
        };
        let error = Search::new(&imdb, None).unwrap_err().to_string();
        assert!(error.contains("IMDb"), "{error}");
    }

    #[test]
    fn without_japanese_nothing_is_sent() {
        let search = Search::new(
            &SubdlQuery {
                title: Some("Frieren".to_owned()),
                languages: vec!["DE".to_owned(), "EN".to_owned()],
                ..SubdlQuery::default()
            },
            None,
        )
        .unwrap();
        assert!(search.without_japanese);
        let with = Search::new(
            &SubdlQuery {
                title: Some("Frieren".to_owned()),
                languages: vec!["EN".to_owned(), "JA".to_owned()],
                ..SubdlQuery::default()
            },
            None,
        )
        .unwrap();
        assert!(!with.without_japanese);
    }

    #[test]
    fn episodes_of_anime_file_names() {
        assert_eq!(
            episode_of("[SubsPlease] Sousou no Frieren - 05 (1080p) [ABCD1234].ass"),
            Some((5, None))
        );
        assert_eq!(episode_of("Frieren.S01E07.WEB.ja.srt"), Some((7, None)));
        assert_eq!(episode_of("Frieren 12v2.srt"), Some((12, None)));
        assert_eq!(episode_of("Frieren_EP03.srt"), Some((3, None)));
        assert_eq!(episode_of("Frieren - 101.ass"), Some((101, None)));
        assert_eq!(episode_of("Frieren 2023 1080p.zip"), None);
        assert_eq!(episode_of("Frieren complete.zip"), None);
    }

    #[test]
    fn a_season_is_named_in_several_ways() {
        assert_eq!(season_of("Frieren Season 2"), Some(2));
        assert_eq!(season_of("Shingeki no Kyojin 2nd Season"), Some(2));
        assert_eq!(season_of("Mushoku Tensei S2"), Some(2));
        assert_eq!(season_of("Frieren Season 21"), Some(21));
        assert_eq!(season_of("[Sub] Frieren S2 - 05 [1080p].ass"), Some(2));
        assert_eq!(season_of("Frieren.S01E05.WEB.srt"), Some(1));
        assert_eq!(season_of("Frieren"), None);
        assert_eq!(season_of("[Sub] Frieren - 05 [1080p].ass"), None);
        assert_eq!(season_of("Mob Psycho 100 III"), None);
    }

    #[test]
    fn entries_and_files_are_read() {
        let entries = serde_json::json!([
            { "id": 1, "name": "Sousou no Frieren", "english_name": "Frieren: Beyond Journey's End",
              "japanese_name": "葬送のフリーレン", "tmdb_id": "tv:209867",
              "flags": { "anime": true, "movie": false } },
            { "id": 2, "name": "Kimi no Na wa", "tmdb_id": "movie:372058",
              "flags": { "anime": true, "movie": true } },
            { "name": "no id" }
        ]);
        let titles = parse_entries(200, &entries.to_string()).unwrap();
        assert_eq!(titles.len(), 2);
        assert_eq!(titles[0].name, "Frieren: Beyond Journey's End");
        assert_eq!(titles[0].tmdb_id, Some(209867));
        assert_eq!(titles[0].kind, Some(SubdlType::Tv));
        assert_eq!(titles[1].kind, Some(SubdlType::Movie));
        assert_eq!(titles[1].source, OnlineSource::Jimaku);

        let files = serde_json::json!([
            { "name": "Frieren - 05.srt", "size": 1000, "last_modified": "2024-01-01T00:00:00Z",
              "url": "https://jimaku.cc/entry/1/download/Frieren%20-%2005.srt" },
            { "name": "Frieren BD.zip", "size": 9000, "last_modified": "2024-01-01T00:00:00Z",
              "url": "https://jimaku.cc/entry/1/download/Frieren%20BD.zip" },
            { "name": "elsewhere.srt", "url": "https://evil.example/x.srt" }
        ]);
        let found = parse_files(200, &files.to_string(), Some(1), true).unwrap();
        assert_eq!(found.len(), 2, "a file elsewhere is left out");
        assert_eq!(found[0].episode, Some(5));
        assert_eq!(found[0].season, Some(1));
        assert_eq!(found[0].language.as_deref(), Some("JA"));
        assert_eq!(found[0].release_name, "Frieren - 05");
        assert_eq!(found[0].archive_name, "Frieren - 05.srt");
        assert!(found[1].full_season);
    }

    #[test]
    fn errors_say_what_happened() {
        assert!(matches!(
            parse_entries(401, "{}"),
            Err(AppError::InvalidState(_))
        ));
        let limit = parse_entries(429, "{}").unwrap_err().to_string();
        assert!(limit.contains("too many"), "{limit}");
        let other = parse_entries(400, r#"{"error":"bad tmdb_id"}"#)
            .unwrap_err()
            .to_string();
        assert!(other.contains("bad tmdb_id"), "{other}");
        assert!(parse_entries(200, "not json").is_err());
    }
}
