//! Online subtitles from SubDL (D71, Issue #12): search by title or TMDB/IMDb id, results cached
//! in SQLite, the API key in the keyring (`secrets`). API v1 (<https://subdl.com/api-doc>), as
//! the old app used it (`electron/subdl/client.ts`).
//!
//! Privacy (as TMDB, D29): only title, year, type, season/episode, languages or an id leave the
//! computer, never a path or a file name. The key goes as query parameter `api_key`, so no URL is
//! ever logged and every error is checked for it.

pub mod download;
mod hints;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;

use crate::AppError;
use crate::db::{Db, TableMigrations};
use crate::language::LanguageTag;
use crate::online::http::{FileRequest, Http};
use crate::online::{Keyed, OnlineService, Service, cache_migrations, flag, invalid, number, text};
use crate::secrets::{KeyStatus, Secrets};
use crate::tmdb::ApiKey;

pub use hints::{
    FlagHints, HintSource, SuggestedFlags, fits_file, flag_hints, normalize_release,
    strip_key_from_link,
};

const BASE_URL: &str = "https://api.subdl.com/api/v1";
const SUBS_PER_PAGE: u32 = 30;
/// A search loads its result pages up to this many, one request each (as in the old app).
pub const MAX_PAGES: u32 = 5;
pub const MAX_LANGUAGES: usize = 10;
const MAX_TITLE_CHARS: usize = 300;
/// How long a cached search counts.
pub const CACHE_MAX_AGE_MS: i64 = 24 * 60 * 60 * 1000;
/// Most searches kept; the oldest go first.
pub const CACHE_MAX_ENTRIES: u32 = 500;

pub const CACHE_MIGRATIONS: TableMigrations = cache_migrations!("subdl_cache");

pub(crate) static SERVICE: Service = Service {
    name: "SubDL",
    table: "subdl_cache",
    key_from: "Copy the API key from your account on subdl.com.",
    too_many: "SubDL's daily limit is reached. Try again tomorrow.",
};

/// Film or series, as SubDL's `type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SubdlType {
    Movie,
    Tv,
}

impl SubdlType {
    fn key(self) -> &'static str {
        match self {
            SubdlType::Movie => "movie",
            SubdlType::Tv => "tv",
        }
    }
}

/// Where an online subtitle comes from: the same table shows both (OpenSubtitles, D187).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum OnlineSource {
    #[default]
    Subdl,
    OpenSubtitles,
    /// SubSource, Subscene's successor (D194).
    SubSource,
    /// Jimaku, Japanese subtitles for anime (D195).
    Jimaku,
}

/// One search, as the window sends it; [`SubdlQuery::checked`] before any request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubdlQuery {
    /// Film or show name.
    pub title: Option<String>,
    /// The service's own id of a title it matched (to open one of several matches): SubDL's
    /// `sd_id`, SubSource's `movieId` (D194), Jimaku's entry id (D195).
    pub sd_id: Option<u32>,
    pub tmdb_id: Option<u32>,
    /// `tt` and digits.
    pub imdb_id: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<SubdlType>,
    pub year: Option<u32>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    /// SubDL language codes, two upper-case letters (`EN`, `DE`), in the order chosen.
    pub languages: Vec<String>,
}

impl SubdlQuery {
    /// The query with trimmed texts, upper-case languages once each, or why it cannot be sent.
    pub fn checked(&self) -> Result<SubdlQuery, AppError> {
        let title = self
            .title
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned);
        if title
            .as_ref()
            .is_some_and(|t| t.chars().count() > MAX_TITLE_CHARS)
        {
            return Err(invalid("The title is too long."));
        }
        let imdb_id = match self.imdb_id.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(id) => {
                let digits = id
                    .strip_prefix("tt")
                    .or_else(|| id.strip_prefix("TT"))
                    .unwrap_or_default();
                if !(1..=10).contains(&digits.len()) || !digits.chars().all(|c| c.is_ascii_digit())
                {
                    return Err(invalid(
                        "An IMDb id is \"tt\" and digits, such as tt1375666.",
                    ));
                }
                Some(format!("tt{digits}"))
            }
        };
        let sd_id = self.sd_id.filter(|id| *id > 0);
        let tmdb_id = self.tmdb_id.filter(|id| *id > 0);
        if title.is_none() && sd_id.is_none() && tmdb_id.is_none() && imdb_id.is_none() {
            return Err(invalid("Enter a title to search for."));
        }
        if self.year.is_some_and(|y| !(1900..=2100).contains(&y)) {
            return Err(invalid("The year must be from 1900 to 2100."));
        }
        if self.season.is_some_and(|s| s > 999) || self.episode.is_some_and(|e| e > 9999) {
            return Err(invalid("Season or episode is out of range."));
        }
        let mut languages: Vec<String> = Vec::new();
        for code in &self.languages {
            let code = code.trim().to_ascii_uppercase();
            if code.len() != 2 || !code.chars().all(|c| c.is_ascii_uppercase()) {
                return Err(invalid(
                    "SubDL languages are two-letter codes such as EN or DE.",
                ));
            }
            if !languages.contains(&code) {
                languages.push(code);
            }
        }
        if languages.len() > MAX_LANGUAGES {
            return Err(invalid("Choose at most 10 languages."));
        }
        Ok(SubdlQuery {
            title,
            sd_id,
            tmdb_id,
            imdb_id,
            kind: self.kind,
            year: self.year,
            season: self.season,
            episode: self.episode,
            languages,
        })
    }

    /// The query parameters (without key and page).
    fn parameters(&self) -> Vec<(&'static str, String)> {
        let mut out = vec![
            ("subs_per_page", SUBS_PER_PAGE.to_string()),
            ("releases", "1".to_owned()),
            ("comment", "1".to_owned()),
        ];
        let mut push = |name: &'static str, value: Option<String>| {
            if let Some(value) = value {
                out.push((name, value));
            }
        };
        push("sd_id", self.sd_id.map(|v| v.to_string()));
        push("tmdb_id", self.tmdb_id.map(|v| v.to_string()));
        push("imdb_id", self.imdb_id.clone());
        push("film_name", self.title.clone());
        push("type", self.kind.map(|k| k.key().to_owned()));
        push("year", self.year.map(|v| v.to_string()));
        push("season_number", self.season.map(|v| v.to_string()));
        push("episode_number", self.episode.map(|v| v.to_string()));
        push(
            "languages",
            (!self.languages.is_empty()).then(|| self.languages.join(",")),
        );
        out
    }

    /// Every parameter in a fixed order, languages sorted: DE,EN and EN,DE are one search.
    fn cache_key(&self) -> String {
        let mut languages = self.languages.clone();
        languages.sort();
        serde_json::json!([
            self.sd_id,
            self.tmdb_id,
            self.imdb_id,
            self.title.as_deref().map(str::to_lowercase),
            self.kind.map(SubdlType::key),
            self.year,
            self.season,
            self.episode,
            languages,
        ])
        .to_string()
    }
}

/// A film or show SubDL matched; the subtitles of a search belong to the first one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubdlTitle {
    pub sd_id: u32,
    pub name: String,
    pub year: Option<u32>,
    #[serde(rename = "type")]
    pub kind: Option<SubdlType>,
    pub imdb_id: Option<String>,
    pub tmdb_id: Option<u32>,
    /// Whose title it is, so choosing it searches there again (D194); missing in SubDL titles
    /// cached before: SubDL.
    #[serde(default)]
    pub source: OnlineSource,
}

/// One subtitle of a search.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubdlSubtitle {
    pub release_name: String,
    /// SubDL's archive name, e.g. `SUBDL::inception.zip`.
    pub archive_name: String,
    /// Path below `https://dl.subdl.com`, without the key; unique per subtitle.
    pub url: String,
    /// SubDL language code in upper case (`EN`), `None` when SubDL sends none.
    pub language: Option<String>,
    /// The language as SubDL names it ("english"), `None` when missing.
    pub language_name: Option<String>,
    /// SubDL's own HI flag.
    pub hearing_impaired: bool,
    pub full_season: bool,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub episode_from: Option<u32>,
    pub episode_end: Option<u32>,
    pub fps: Option<String>,
    pub author: Option<String>,
    /// Releases the uploader says it fits.
    pub releases: Vec<String>,
    pub comment: Option<String>,
    /// Forced / HI guessed from note, release and archive name; set by [`present`].
    #[serde(default)]
    pub hints: FlagHints,
    /// The release name or a listed release is the video's file name; set by [`present`].
    #[serde(default)]
    pub fits: bool,
    /// Forced and HI from SubDL's flag and the hints (D89): what the filter counts and what a
    /// download starts with; set by [`present`].
    #[serde(default)]
    pub suggested: SuggestedFlags,
    /// A search for a season: the listed episodes it covers, by path, in episode order; set by
    /// [`mark_episodes`], empty for a search for one file.
    #[serde(default)]
    pub covers: Vec<String>,
    /// Of those, the ones whose file name it was made for.
    #[serde(default)]
    pub fits_paths: Vec<String>,
    /// SubDL or OpenSubtitles (D187); missing in SubDL results cached before: SubDL.
    #[serde(default)]
    pub source: OnlineSource,
    /// OpenSubtitles: the id of its file, which a download asks for; `None` for SubDL.
    #[serde(default)]
    pub file_id: Option<u32>,
    /// OpenSubtitles marks it as forced ("foreign parts only"); SubDL marks none.
    #[serde(default)]
    pub foreign_parts_only: bool,
    /// OpenSubtitles found it by the video's hash: made for exactly this file.
    #[serde(default)]
    pub moviehash_match: bool,
    /// OpenSubtitles says a machine or an AI translated it.
    #[serde(default)]
    pub machine_translated: bool,
    /// How often it was downloaded, when the source says (OpenSubtitles).
    #[serde(default)]
    pub download_count: Option<u32>,
}

/// What a search found, as it is cached.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fetched {
    pub titles: Vec<SubdlTitle>,
    pub subtitles: Vec<SubdlSubtitle>,
    /// Pages SubDL has for the search (1 when it does not say).
    pub total_pages: u32,
    pub pages_loaded: u32,
    /// A later page failed: why the rest is missing. Such results are not cached.
    pub partial: Option<String>,
    /// From the cache: when it was fetched; `None` = fetched just now.
    #[serde(default)]
    pub cached_at_ms: Option<i64>,
    /// Requests this search sent to SubDL (one per page tried); 0 from the cache (D72).
    #[serde(skip)]
    pub requests: u32,
}

/// The results of one language.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubdlLanguageGroup {
    /// SubDL code (`EN`), or "" for results without one.
    pub code: String,
    pub name: String,
    pub subtitles: Vec<SubdlSubtitle>,
}

/// A search for the window.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubdlResult {
    /// Who answered the search (D187).
    pub source: OnlineSource,
    pub titles: Vec<SubdlTitle>,
    /// The chosen languages first in their order, others after in SubDL's order.
    pub groups: Vec<SubdlLanguageGroup>,
    pub count: u32,
    pub total_pages: u32,
    pub pages_loaded: u32,
    pub partial: Option<String>,
    /// Milliseconds since 1970 when the result came from the cache.
    #[specta(type = Option<f64>)]
    pub cached_at_ms: Option<i64>,
    /// How the search went, e.g. that the id found nothing and the name was searched.
    pub note: Option<String>,
    /// Requests it cost of the daily quota, for the counter in the tab (D72).
    pub requests_used: u32,
    /// The account with this search counted (D85): the quota last read from `/me` plus the
    /// requests since; `None` while it was never read.
    pub account: Option<SubdlAccount>,
}

/// A subtitle language a listed file has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleLanguage {
    /// Upper case (`DE`, `PT-BR`).
    pub code: String,
    pub name: String,
    pub forced: bool,
}

/// A language the rules want a full subtitle in, which the file lacks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MissingLanguage {
    pub code: String,
    pub name: String,
    /// The file has this language only as forced subtitles, which are no full subtitle.
    pub only_forced: bool,
    /// Only an SDH slot wants it, no Full one: a subtitle for the hearing impaired is the one to
    /// take (D169 addendum, best result per episode).
    pub sdh: bool,
}

/// A listed file as the SubDL tab shows it (D71).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubdlFile {
    pub path: String,
    pub name: String,
    /// "Movie", or the show with season and episode ("Show · S01E02").
    pub label: String,
    /// The search to start with: by TMDB id when the file has a TMDB match, else by name; the
    /// languages are those the rules want subtitles in.
    pub query: SubdlQuery,
    /// What the search field shows for it: `tmdb:27205` or the title.
    pub search_text: String,
    /// The TMDB match the id stands for, "Inception (2010)".
    pub tmdb_label: Option<String>,
    /// Kept subtitle tracks by language, in track order; empty before the analysis.
    pub subtitle_languages: Vec<SubtitleLanguage>,
    pub missing: Vec<MissingLanguage>,
}

/// The listed file a search is for: its name for "fits", and the search by name to fall back to
/// when its TMDB id finds nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub file_name: String,
    pub name_query: SubdlQuery,
    pub tmdb_id: Option<u32>,
    /// The video's hash, when the setting lets Muxo send it (OpenSubtitles, D187).
    pub moviehash: Option<String>,
}

/// A listed episode of a season search: what its subtitles are matched against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedEpisode {
    pub path: String,
    pub file_name: String,
    pub episode: u32,
    /// Last episode of a file with several (`S02E02-E03` → 3).
    pub last_episode: Option<u32>,
}

/// The listed episodes of one season a search is for: what each result covers and fits, and the
/// search by name to fall back to when the TMDB id finds nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeasonReference {
    pub season: u32,
    /// In episode order.
    pub episodes: Vec<ListedEpisode>,
    pub name_query: SubdlQuery,
    pub tmdb_id: Option<u32>,
}

/// Whether `subtitle` (a result of a search for season `season`) is for `episode`: a season pack
/// or a result without an episode covers every episode of its season, a range the episodes in it,
/// a single episode only that one. A result of another season covers none; one without a season
/// only when SubDL marks it as a full season.
pub fn covers(subtitle: &SubdlSubtitle, season: u32, episode: &ListedEpisode) -> bool {
    let first = episode.episode;
    let last = episode.last_episode.unwrap_or(first).max(first);
    match subtitle.season.filter(|s| *s > 0) {
        None => return subtitle.full_season,
        Some(other) if other != season => return false,
        Some(_) => {}
    }
    if subtitle.full_season {
        return true;
    }
    let from = subtitle.episode_from.filter(|e| *e > 0);
    let end = subtitle.episode_end.filter(|e| *e > 0);
    if let (Some(from), Some(end)) = (from, end)
        && from != end
    {
        return from <= first && last <= end.max(from);
    }
    match subtitle.episode.filter(|e| *e > 0).or(from) {
        None => true,
        Some(only) => first <= only && only <= last,
    }
}

/// Marks what each result of a search for a season covers and fits (P7a): `covers`,
/// `fits_paths`, and `fits` when it was made for one of the episodes, so the filter "fits" works
/// as for one file.
pub fn mark_episodes(result: &mut SubdlResult, season: &SeasonReference) {
    for subtitle in result
        .groups
        .iter_mut()
        .flat_map(|g| g.subtitles.iter_mut())
    {
        let covered: Vec<&ListedEpisode> = season
            .episodes
            .iter()
            .filter(|e| covers(subtitle, season.season, e))
            .collect();
        subtitle.fits_paths = covered
            .iter()
            .filter(|e| fits_file(&subtitle.release_name, &subtitle.releases, &e.file_name))
            .map(|e| e.path.clone())
            .collect();
        subtitle.covers = covered.iter().map(|e| e.path.clone()).collect();
        subtitle.fits = !subtitle.fits_paths.is_empty();
    }
}

/// SubDL's code for a language: the primary language when it has two letters (`de-CH` → `DE`).
/// SubDL's codes for other languages are not documented, so those are not searched for.
pub fn subdl_code(tag: &LanguageTag) -> Option<String> {
    let primary = tag.primary();
    (primary.len() == 2).then(|| primary.to_ascii_uppercase())
}

/// The name of a group: the language's English name for a two-letter code, else SubDL's name.
fn group_name(code: &str, subdl_name: Option<&str>) -> String {
    if code.len() == 2
        && let Some(tag) = LanguageTag::parse(&code.to_ascii_lowercase())
    {
        let name = tag.display_name();
        if !name.eq_ignore_ascii_case(code) {
            return name;
        }
    }
    match subdl_name.map(str::trim).filter(|n| !n.is_empty()) {
        Some(name) => {
            let mut chars = name.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        }
        None if !code.is_empty() => code.to_owned(),
        None => "Unknown language".to_owned(),
    }
}

/// The search for the window: hints and "fits" for every subtitle (against `file_name`, the
/// video's name), grouped by language in the order of `languages`.
pub fn present(
    fetched: Fetched,
    languages: &[String],
    file_name: Option<&str>,
    note: Option<String>,
) -> SubdlResult {
    let count = u32::try_from(fetched.subtitles.len()).unwrap_or(u32::MAX);
    let mut groups: Vec<SubdlLanguageGroup> = Vec::new();
    for mut subtitle in fetched.subtitles {
        subtitle.hints = flag_hints(
            &subtitle.release_name,
            subtitle.comment.as_deref(),
            &subtitle.archive_name,
        );
        subtitle.fits = subtitle.moviehash_match
            || file_name
                .is_some_and(|name| fits_file(&subtitle.release_name, &subtitle.releases, name));
        // SubDL marks no forced subtitles, OpenSubtitles does ("foreign parts only", D187).
        subtitle.suggested = subtitle
            .hints
            .take(subtitle.foreign_parts_only, subtitle.hearing_impaired);
        let code = subtitle
            .language
            .as_deref()
            .unwrap_or_default()
            .trim()
            .to_ascii_uppercase();
        match groups.iter_mut().find(|g| g.code == code) {
            Some(group) => group.subtitles.push(subtitle),
            None => groups.push(SubdlLanguageGroup {
                name: group_name(&code, subtitle.language_name.as_deref()),
                code,
                subtitles: vec![subtitle],
            }),
        }
    }
    // OpenSubtitles answers `PT-BR` for the chosen `PT` (D187): ranked by the language before `-`.
    let rank = |code: &str| {
        let primary = code.split('-').next().unwrap_or(code);
        languages
            .iter()
            .position(|l| l.eq_ignore_ascii_case(code) || l.eq_ignore_ascii_case(primary))
            .unwrap_or(languages.len())
    };
    // Stable: groups outside the chosen languages keep SubDL's order.
    groups.sort_by_key(|g| rank(&g.code));
    SubdlResult {
        source: OnlineSource::Subdl,
        titles: fetched.titles,
        groups,
        count,
        total_pages: fetched.total_pages,
        pages_loaded: fetched.pages_loaded,
        partial: fetched.partial,
        cached_at_ms: fetched.cached_at_ms,
        note,
        requests_used: fetched.requests,
        account: None,
    }
}

// --- Talking to SubDL -----------------------------------------------------------------------

/// Talks to SubDL. The app uses [`HttpTransport`]; tests answer without a network.
pub trait SubdlTransport: Send + Sync {
    /// GET `path` (below `/api/v1`) with `query` and the key; returns HTTP status and body.
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError>;

    /// GET `path` (a checked result link, below [`download::DOWNLOAD_HOST`]), with the key as
    /// `api_key` when given; returns HTTP status and at most [`download::MAX_DOWNLOAD_BYTES`]
    /// bytes, else [`download::too_large`] (D72).
    fn download(&self, path: &str, key: Option<&ApiKey>) -> Result<(u16, Vec<u8>), AppError>;
}

pub struct HttpTransport(Http);

impl Default for HttpTransport {
    fn default() -> Self {
        let user_agent = concat!("Muxo/", env!("CARGO_PKG_VERSION"));
        HttpTransport(Http::new(&SERVICE, user_agent))
    }
}

impl SubdlTransport for HttpTransport {
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        let mut query: Vec<(&str, &str)> = query.iter().map(|(n, v)| (*n, v.as_str())).collect();
        query.push(("api_key", key.as_str()));
        let url = format!("{BASE_URL}{path}");
        self.0.get(path, &url, &query, &[], &[key.as_str()])
    }

    fn download(&self, path: &str, key: Option<&ApiKey>) -> Result<(u16, Vec<u8>), AppError> {
        let secrets: Vec<&str> = key.map(ApiKey::as_str).into_iter().collect();
        let query: Vec<(&str, &str)> = secrets.iter().map(|key| ("api_key", *key)).collect();
        self.0.file(&FileRequest {
            what: path,
            url: &format!("{}{path}", download::DOWNLOAD_HOST),
            query: &query,
            key: None,
            secrets: &secrets,
            max_bytes: download::MAX_DOWNLOAD_BYTES,
            too_large: download::too_large,
            elsewhere: &|_| true,
        })
    }
}

fn says_key(message: &str) -> bool {
    let m = message.to_lowercase();
    [
        "api_key",
        "api key",
        "apikey",
        "unauthorized",
        "unauthorised",
        "forbidden",
    ]
    .iter()
    .any(|w| m.contains(w))
}

fn says_limit(message: &str) -> bool {
    let m = message.to_lowercase();
    ["limit", "quota", "too many"].iter().any(|w| m.contains(w))
}

/// SubDL answers "not found" with `status: false`: an empty result, not an error.
fn says_not_found(message: &str) -> bool {
    let m = message.to_lowercase().replace('\u{2019}', "'");
    [
        "can't find",
        "cant find",
        "not found",
        "no subtitle",
        "no result",
    ]
    .iter()
    .any(|w| m.contains(w))
}

/// Release names from `releases`: texts, or objects with a `release_name` / `name` / `release` /
/// `title` text (the form is not documented). At most 100.
fn release_names(value: Option<&Value>) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for item in value.and_then(Value::as_array).into_iter().flatten() {
        let name = match item {
            Value::String(s) => Some(s.as_str()),
            Value::Object(o) => ["release_name", "name", "release", "title"]
                .iter()
                .find_map(|k| o.get(*k).and_then(Value::as_str)),
            _ => None,
        };
        if let Some(name) = name.map(str::trim).filter(|n| !n.is_empty())
            && !names.iter().any(|n| n == name)
        {
            names.push(name.to_owned());
        }
        if names.len() == 100 {
            break;
        }
    }
    names
}

fn parse_title(value: &Value) -> Option<SubdlTitle> {
    Some(SubdlTitle {
        sd_id: number(value.get("sd_id"))?,
        name: text(value.get("name"))?,
        year: number(value.get("year")),
        kind: match value.get("type").and_then(Value::as_str) {
            Some("movie") => Some(SubdlType::Movie),
            Some("tv") => Some(SubdlType::Tv),
            _ => None,
        },
        imdb_id: text(value.get("imdb_id")),
        tmdb_id: number(value.get("tmdb_id")),
        source: OnlineSource::Subdl,
    })
}

fn parse_subtitle(value: &Value) -> Option<SubdlSubtitle> {
    let url = strip_key_from_link(&text(value.get("url"))?);
    let name = text(value.get("name"));
    let language_name = text(value.get("lang"));
    Some(SubdlSubtitle {
        release_name: text(value.get("release_name"))
            .or_else(|| name.clone())
            .unwrap_or_default(),
        archive_name: name.unwrap_or_default(),
        url,
        language: text(value.get("language"))
            .or_else(|| language_name.clone())
            .map(|l| l.to_ascii_uppercase()),
        language_name,
        hearing_impaired: flag(value.get("hi")),
        full_season: flag(value.get("full_season")),
        season: number(value.get("season")),
        episode: number(value.get("episode")),
        episode_from: number(value.get("episode_from")),
        episode_end: number(value.get("episode_end")),
        fps: match value.get("fps") {
            Some(Value::Number(n)) => Some(n.to_string()),
            other => text(other),
        },
        author: text(value.get("author")),
        releases: release_names(value.get("releases")),
        comment: text(value.get("comment")),
        hints: FlagHints::default(),
        fits: false,
        suggested: SuggestedFlags::default(),
        covers: Vec::new(),
        fits_paths: Vec::new(),
        source: OnlineSource::Subdl,
        file_id: None,
        foreign_parts_only: false,
        moviehash_match: false,
        machine_translated: false,
        download_count: None,
    })
}

/// One answered page.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub titles: Vec<SubdlTitle>,
    pub subtitles: Vec<SubdlSubtitle>,
    pub total_pages: u32,
}

/// Maps an answer to a search (any HTTP status) to a page or an error for the window.
pub fn parse_search(status: u16, body: &str) -> Result<Page, AppError> {
    match status {
        401 | 403 => return Err(SERVICE.rejected()),
        429 => return Err(SERVICE.too_many()),
        _ => {}
    }
    let json: Option<Value> = serde_json::from_str(body).ok();
    let state = json
        .as_ref()
        .and_then(|j| j.get("status"))
        .and_then(Value::as_bool);
    match (json.as_ref(), state) {
        (Some(json), Some(true)) if (200..300).contains(&status) => {
            let list = |name: &str| {
                json.get(name)
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default()
            };
            Ok(Page {
                titles: list("results").iter().filter_map(parse_title).collect(),
                subtitles: list("subtitles")
                    .iter()
                    .filter_map(parse_subtitle)
                    .collect(),
                total_pages: number(json.get("totalPages")).unwrap_or(1).max(1),
            })
        }
        (Some(json), Some(false)) => {
            let message = text(json.get("error")).unwrap_or_default();
            if says_key(&message) {
                Err(SERVICE.rejected())
            } else if says_not_found(&message) {
                Ok(Page {
                    titles: Vec::new(),
                    subtitles: Vec::new(),
                    total_pages: 1,
                })
            } else if says_limit(&message) {
                Err(SERVICE.too_many())
            } else if message.is_empty() {
                Err(AppError::ToolFailed(format!(
                    "The SubDL search failed (HTTP {status}). Try again later."
                )))
            } else {
                Err(AppError::ToolFailed(format!(
                    "The SubDL search failed: {message}"
                )))
            }
        }
        _ if status >= 500 => Err(SERVICE.failing(status)),
        _ => Err(SERVICE.unreadable()),
    }
}

/// One daily quota of the SubDL account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubdlQuota {
    pub today: u32,
    pub limit: u32,
    pub remaining: u32,
}

/// The account's daily quotas (D72).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubdlAccount {
    /// When the counters start again (ISO time as SubDL sends it), `None` when it sends none.
    pub reset_at: Option<String>,
    pub requests: SubdlQuota,
    pub downloads: Option<SubdlQuota>,
}

fn quota(value: Option<&Value>) -> Option<SubdlQuota> {
    let value = value?;
    let today = number(value.get("today"))?;
    let limit = number(value.get("limit"))?;
    Some(SubdlQuota {
        today,
        limit,
        remaining: number(value.get("remaining")).unwrap_or(limit.saturating_sub(today)),
    })
}

/// Maps an answer of `/me` to the quotas.
pub fn parse_account(status: u16, body: &str) -> Result<SubdlAccount, AppError> {
    match status {
        401 | 403 => return Err(SERVICE.rejected()),
        429 => return Err(SERVICE.too_many()),
        _ => {}
    }
    let json: Value = serde_json::from_str(body).map_err(|_| SERVICE.unreadable())?;
    if json.get("status").and_then(Value::as_bool) == Some(false) {
        let message = text(json.get("error")).unwrap_or_default();
        return Err(if says_key(&message) {
            SERVICE.rejected()
        } else {
            AppError::ToolFailed(format!("SubDL did not give the quota: {message}"))
        });
    }
    let account = json.get("apiAccount").ok_or_else(|| SERVICE.unreadable())?;
    Ok(SubdlAccount {
        reset_at: text(account.get("resetAt")),
        requests: quota(account.get("requests")).ok_or_else(|| SERVICE.unreadable())?,
        downloads: quota(account.get("downloads")),
    })
}

/// Searches SubDL with a cache in SQLite; holds the SubDL key.
pub struct Subdl {
    transport: Arc<dyn SubdlTransport>,
    keyed: Keyed,
    /// Where downloaded archives wait for a choice (D72); `None` without a data folder.
    archives: Option<PathBuf>,
    /// Subtitles saved from SubDL in this session, the only ones "Show in folder" shows (D72).
    saved: Mutex<Vec<PathBuf>>,
    /// The quotas last read from `/me`, with the search requests counted since (D85).
    account: Mutex<Option<SubdlAccount>>,
}

/// `account` after a search that sent `requests` requests: no new `/me` is needed for that (D85).
pub fn with_requests(account: &SubdlAccount, requests: u32) -> SubdlAccount {
    let mut counted = account.clone();
    counted.requests.today = counted.requests.today.saturating_add(requests);
    counted.requests.remaining = counted.requests.remaining.saturating_sub(requests);
    counted
}

impl Subdl {
    pub fn new(transport: Arc<dyn SubdlTransport>, db: Option<Arc<Db>>, secrets: Secrets) -> Subdl {
        Subdl {
            transport,
            keyed: Keyed::new(&SERVICE, db, secrets),
            archives: None,
            saved: Mutex::new(Vec::new()),
            account: Mutex::new(None),
        }
    }

    /// Keeps downloaded archives in `dir` (made when needed), e.g. `<data>/temp/subdl` (D72).
    pub fn with_archives(mut self, dir: PathBuf) -> Subdl {
        self.archives = Some(dir);
        self
    }

    /// The daily quotas of the key's account (`/me`, D72). Only `apiAccount` is read; the user
    /// and plan details SubDL sends along are neither kept nor logged.
    pub fn account(&self) -> Result<SubdlAccount, AppError> {
        let key = self.keyed.key()?;
        let (status, body) = self.request("/me", &[], &key)?;
        let account = parse_account(status, &body)?;
        *self.account.lock().unwrap_or_else(PoisonError::into_inner) = Some(account.clone());
        Ok(account)
    }

    /// Searches SubDL: the cached answer while it is fresh (unless `refresh`), else up to
    /// [`MAX_PAGES`] pages one after the other. A later page that fails keeps what was found,
    /// with the reason in `partial`; such results are not cached.
    pub fn search(
        &self,
        query: &SubdlQuery,
        refresh: bool,
        now_ms: i64,
    ) -> Result<Fetched, AppError> {
        let query = query.checked()?;
        let key = self.keyed.key()?;
        let cache_key = query.cache_key();
        if !refresh && let Some(cached) = self.keyed.cache.get(&cache_key, now_ms) {
            return Ok(cached);
        }
        let parameters = query.parameters();
        let first = self.page(&parameters, 1, &key)?;
        let mut fetched = Fetched {
            titles: first.titles,
            subtitles: first.subtitles,
            total_pages: first.total_pages,
            pages_loaded: 1,
            partial: None,
            cached_at_ms: None,
            requests: 1,
        };
        // Languages are mixed across pages, so a wanted one may only come later.
        for page in 2..=first.total_pages.min(MAX_PAGES) {
            fetched.requests += 1;
            match self.page(&parameters, page, &key) {
                Ok(next) => {
                    fetched.subtitles.extend(next.subtitles);
                    fetched.pages_loaded = page;
                }
                Err(e) => {
                    log::warn!("SubDL search: page {page} failed: {e}");
                    fetched.partial = Some(format!(
                        "Only {} of {} pages could be loaded: {e}",
                        page - 1,
                        first.total_pages.min(MAX_PAGES)
                    ));
                    break;
                }
            }
        }
        // A link that still holds the key after `strip_key_from_link` is dropped, never shown.
        fetched.subtitles.retain(|s| {
            let clean = !s.url.contains(key.as_str());
            if !clean {
                log::warn!("SubDL search: a result link held the key and was dropped");
            }
            clean
        });
        log::info!(
            "SubDL search: {} titles, {} subtitles, pages {}/{}",
            fetched.titles.len(),
            fetched.subtitles.len(),
            fetched.pages_loaded,
            fetched.total_pages
        );
        if fetched.partial.is_none() {
            self.keyed.cache.put(&cache_key, &fetched, now_ms);
        }
        Ok(fetched)
    }

    /// The search, with the search by name to fall back to (`fallback`: the TMDB id it is for
    /// and the query by name) and the file name "fits" is checked against.
    fn search_with(
        &self,
        query: &SubdlQuery,
        fallback: Option<(Option<u32>, &SubdlQuery)>,
        file_name: Option<&str>,
        refresh: bool,
        now_ms: i64,
    ) -> Result<SubdlResult, AppError> {
        let query = query.checked()?;
        let fetched = self.search(&query, refresh, now_ms)?;
        let mut note = None;
        let fetched = match (fallback, query.tmdb_id) {
            (Some((tmdb_id, name_query)), Some(id))
                if fetched.subtitles.is_empty() && tmdb_id == Some(id) =>
            {
                let by_name = SubdlQuery {
                    languages: query.languages.clone(),
                    ..name_query.clone()
                };
                note = Some(format!("No results for TMDB {id}; searched by name."));
                let mut second = self.search(&by_name, refresh, now_ms)?;
                second.requests += fetched.requests;
                second
            }
            _ => fetched,
        };
        let mut result = present(fetched, &query.languages, file_name, note);
        let mut account = self.account.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(known) = account.as_mut()
            && result.requests_used > 0
        {
            *known = with_requests(known, result.requests_used);
        }
        result.account = account.clone();
        Ok(result)
    }

    fn page(
        &self,
        parameters: &[(&'static str, String)],
        page: u32,
        key: &ApiKey,
    ) -> Result<Page, AppError> {
        let mut query: Vec<(&str, String)> = parameters.to_vec();
        if page > 1 {
            query.push(("page", page.to_string()));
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
        // Only the API path goes to the log: the query holds the key. /me also holds the
        // account's details, so no body is ever logged.
        SERVICE.logged(path, self.transport.get(path, query, key))
    }
}

impl OnlineService for Subdl {
    fn keyed(&self) -> &Keyed {
        &self.keyed
    }

    /// Checks `input` with SubDL (`/me`), keeps it and empties the cache: another key can be
    /// another account. The key never goes back to the window.
    fn set_key(&self, input: &str) -> Result<KeyStatus, AppError> {
        let key = SERVICE.typed_key(input)?;
        let (status, body) = self.request("/me", &[], &key)?;
        let accepted = serde_json::from_str::<Value>(&body)
            .ok()
            .and_then(|j| j.get("status").and_then(Value::as_bool));
        match (status, accepted) {
            (200..=299, Some(true)) => {}
            (401 | 403, _) | (_, Some(false)) => {
                return Err(invalid(
                    "SubDL does not accept this key. Copy the API key from your account on subdl.com.",
                ));
            }
            (429, _) => return Err(SERVICE.too_many()),
            (status, _) => {
                return Err(AppError::ToolFailed(format!(
                    "SubDL answered HTTP {status} when checking the key. Try again later."
                )));
            }
        }
        self.keyed.keep(key)
    }

    /// A search for the window. With a `reference` (the listed file): "fits" against its name,
    /// and when the search by its TMDB id finds nothing, the search by name once, with a note.
    fn search_for(
        &self,
        query: &SubdlQuery,
        reference: Option<&Reference>,
        refresh: bool,
        now_ms: i64,
    ) -> Result<SubdlResult, AppError> {
        self.search_with(
            query,
            reference.map(|r| (r.tmdb_id, &r.name_query)),
            reference.map(|r| r.file_name.as_str()),
            refresh,
            now_ms,
        )
    }

    /// A search for the listed episodes of one season (P7a): what each result covers and fits
    /// ([`mark_episodes`]); when the search by the show's TMDB id finds nothing, the search by
    /// name once, as for one file.
    fn search_for_season(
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
            refresh,
            now_ms,
        )?;
        mark_episodes(&mut result, season);
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_query_is_checked_and_tidied() {
        let query = SubdlQuery {
            title: Some("  Inception ".to_owned()),
            imdb_id: Some("TT1375666".to_owned()),
            languages: vec!["de".to_owned(), "EN".to_owned(), "DE".to_owned()],
            ..SubdlQuery::default()
        }
        .checked()
        .unwrap();
        assert_eq!(query.title.as_deref(), Some("Inception"));
        assert_eq!(query.imdb_id.as_deref(), Some("tt1375666"));
        assert_eq!(query.languages, ["DE", "EN"]);

        let refused = |q: SubdlQuery| q.checked().is_err();
        assert!(refused(SubdlQuery::default()));
        assert!(refused(SubdlQuery {
            title: Some("   ".to_owned()),
            ..SubdlQuery::default()
        }));
        assert!(refused(SubdlQuery {
            imdb_id: Some("1375666".to_owned()),
            ..SubdlQuery::default()
        }));
        assert!(refused(SubdlQuery {
            title: Some("A".to_owned()),
            year: Some(1800),
            ..SubdlQuery::default()
        }));
        assert!(refused(SubdlQuery {
            title: Some("A".to_owned()),
            languages: vec!["deu".to_owned()],
            ..SubdlQuery::default()
        }));
        assert!(refused(SubdlQuery {
            title: Some("A".to_owned()),
            languages: (b'A'..=b'K').map(|c| format!("{}A", c as char)).collect(),
            ..SubdlQuery::default()
        }));
        // An id alone is a search.
        assert!(
            SubdlQuery {
                tmdb_id: Some(27205),
                ..SubdlQuery::default()
            }
            .checked()
            .is_ok()
        );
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
        assert_eq!(a.cache_key(), b.cache_key());
        let other = SubdlQuery {
            year: Some(2010),
            ..a.clone()
        };
        assert_ne!(a.cache_key(), other.cache_key());
    }

    #[test]
    fn only_the_search_goes_to_subdl() {
        let query = SubdlQuery {
            title: Some("Show".to_owned()),
            kind: Some(SubdlType::Tv),
            season: Some(1),
            episode: Some(2),
            languages: vec!["DE".to_owned(), "EN".to_owned()],
            ..SubdlQuery::default()
        };
        let parameters = query.parameters();
        let get = |name: &str| {
            parameters
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| v.as_str())
        };
        assert_eq!(get("film_name"), Some("Show"));
        assert_eq!(get("type"), Some("tv"));
        assert_eq!(get("season_number"), Some("1"));
        assert_eq!(get("episode_number"), Some("2"));
        assert_eq!(get("languages"), Some("DE,EN"));
        assert_eq!(get("file_name"), None);
        assert_eq!(get("api_key"), None);
    }

    #[test]
    fn group_names() {
        assert_eq!(group_name("EN", Some("english")), "English");
        assert_eq!(
            group_name("BR_PT", Some("brazillian portuguese")),
            "Brazillian portuguese"
        );
        assert_eq!(group_name("", None), "Unknown language");
    }
}
