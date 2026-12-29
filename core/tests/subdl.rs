//! The SubDL search (D71) with a stand-in SubDL and keyring and a real SQLite cache: answers,
//! pages, errors, the cache, the key and the search by name when an id finds nothing.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::db::Db;
use muxo_core::language::LanguageTag;
use muxo_core::library::{self, Library};
use muxo_core::online::OnlineService;
use muxo_core::secrets::{KeyState, SecretStore, Secrets, StoreError};
use muxo_core::subdl::download::{self, TakeMode, TakeRequest};
use muxo_core::subdl::{
    CACHE_MAX_AGE_MS, ListedEpisode, Reference, SeasonReference, Subdl, SubdlQuery, SubdlTransport,
    SubdlType, parse_account, parse_search,
};
use muxo_core::tmdb::{ApiKey, Target, TmdbFound, TmdbMatch, TmdbType};
use muxo_core::{AppError, mkvmerge, platform};
use serde_json::json;

const KEY: &str = "secret-subdl-key-123";
const NOW: i64 = 1_800_000_000_000;

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("muxo-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// One request as SubDL got it: path and every parameter, the key included.
#[derive(Debug, Clone)]
struct Call {
    path: String,
    query: Vec<(String, String)>,
}

impl Call {
    fn get(&self, name: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
}

/// What a download answers: HTTP status and bytes.
type DownloadAnswer = Result<(u16, Vec<u8>), AppError>;

/// Answers in order; records every call.
#[derive(Default)]
struct Fake {
    answers: Mutex<VecDeque<Result<(u16, String), AppError>>>,
    calls: Mutex<Vec<Call>>,
    downloads: Mutex<VecDeque<DownloadAnswer>>,
    /// Each download: the link and the key it went with.
    download_calls: Mutex<Vec<(String, Option<String>)>>,
}

impl Fake {
    fn archive(&self, status: u16, bytes: Vec<u8>) {
        self.downloads
            .lock()
            .unwrap()
            .push_back(Ok((status, bytes)));
    }

    fn download_calls(&self) -> Vec<(String, Option<String>)> {
        self.download_calls.lock().unwrap().clone()
    }

    fn answer(&self, status: u16, body: serde_json::Value) {
        self.answers
            .lock()
            .unwrap()
            .push_back(Ok((status, body.to_string())));
    }

    fn fail(&self, error: AppError) {
        self.answers.lock().unwrap().push_back(Err(error));
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }
}

impl SubdlTransport for Fake {
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        let mut all: Vec<(String, String)> = query
            .iter()
            .map(|(n, v)| ((*n).to_owned(), v.clone()))
            .collect();
        all.push(("api_key".to_owned(), key.as_str().to_owned()));
        self.calls.lock().unwrap().push(Call {
            path: path.to_owned(),
            query: all,
        });
        self.answers
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| panic!("no answer left for {path}"))
    }

    fn download(&self, path: &str, key: Option<&ApiKey>) -> Result<(u16, Vec<u8>), AppError> {
        self.download_calls
            .lock()
            .unwrap()
            .push((path.to_owned(), key.map(|k| k.as_str().to_owned())));
        self.downloads
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| panic!("no download left for {path}"))
    }
}

/// A keyring stand-in that holds one value.
struct Keyring(Mutex<Option<String>>);

impl SecretStore for Keyring {
    fn get(&self) -> Result<Option<String>, StoreError> {
        Ok(self.0.lock().unwrap().clone())
    }
    fn set(&self, value: &str) -> Result<(), StoreError> {
        *self.0.lock().unwrap() = Some(value.to_owned());
        Ok(())
    }
    fn delete(&self) -> Result<(), StoreError> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

fn client(dir: &TempDir, key: Option<&str>) -> (Subdl, Arc<Fake>) {
    let fake = Arc::new(Fake::default());
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    let secrets = Secrets::load_for(
        "SubDL",
        Box::new(Keyring(Mutex::new(key.map(str::to_owned)))),
    );
    let transport: Arc<dyn SubdlTransport> = fake.clone();
    let subdl = Subdl::new(transport, Some(db), secrets).with_archives(dir.0.join("archives"));
    (subdl, fake)
}

fn query(title: &str, languages: &[&str]) -> SubdlQuery {
    SubdlQuery {
        title: Some(title.to_owned()),
        languages: languages.iter().map(|l| (*l).to_owned()).collect(),
        ..SubdlQuery::default()
    }
}

/// The shape of a real answer (from the old app's tests): numbers as text, extra fields, the key
/// on the links.
fn inception_page() -> serde_json::Value {
    json!({
        "status": true,
        "results": [
            { "sd_id": 111, "name": "Inception", "year": 2010, "type": "movie", "imdb_id": "tt1375666", "tmdb_id": 27205 },
            { "sd_id": "222", "name": "Inception: The Cobol Job", "year": "2010", "type": "movie", "imdb_id": null, "tmdb_id": null }
        ],
        "subtitles": [
            {
                "release_name": "Inception.2010.1080p.BluRay.x264", "name": "SUBDL::inception.zip",
                "url": format!("/subtitle/1-2.zip?api_key={KEY}"), "language": "EN", "lang": "english",
                "hi": true, "full_season": false, "season": 0, "episode": 0, "fps": "23.976",
                "author": "someone", "extra_field": "ignored",
                "releases": ["Inception.2010.720p.BluRay", { "release_name": "Inception.2010.WEB" }],
                "comment": "Synced, SDH"
            },
            { "url": "/subtitle/3-4.zip", "name": "pack.zip", "lang": "german", "language": "DE", "full_season": true, "season": 1, "episode_from": 1, "episode_end": 10 },
            { "url": "/subtitle/5-6.zip", "release_name": "Inception.2010.FR", "language": "FR", "lang": "french" }
        ],
        "totalPages": 1
    })
}

fn page_of(urls: &[&str], total_pages: u32) -> serde_json::Value {
    let subtitles: Vec<serde_json::Value> = urls
        .iter()
        .map(|u| json!({ "url": u, "release_name": u, "language": "EN", "lang": "english" }))
        .collect();
    json!({ "status": true, "results": [], "subtitles": subtitles, "totalPages": total_pages })
}

#[test]
fn a_search_reads_subdl_and_never_shows_the_key() {
    let dir = TempDir::new("subdl-search");
    let (subdl, fake) = client(&dir, Some(KEY));
    fake.answer(200, inception_page());

    let result = subdl
        .search_for(&query("Inception", &["DE", "EN"]), None, false, NOW)
        .unwrap();

    assert_eq!(result.titles.len(), 2);
    assert_eq!(result.titles[1].sd_id, 222);
    assert_eq!(result.titles[1].year, Some(2010));
    assert_eq!(result.titles[0].kind, Some(SubdlType::Movie));
    assert_eq!(result.count, 3);
    // The chosen languages first in their order, the others after.
    let groups: Vec<(&str, &str)> = result
        .groups
        .iter()
        .map(|g| (g.code.as_str(), g.name.as_str()))
        .collect();
    assert_eq!(
        groups,
        [("DE", "German"), ("EN", "English"), ("FR", "French")]
    );
    let english = &result.groups[1].subtitles[0];
    assert_eq!(english.url, "/subtitle/1-2.zip");
    assert_eq!(english.archive_name, "SUBDL::inception.zip");
    assert!(english.hearing_impaired);
    assert_eq!(english.fps.as_deref(), Some("23.976"));
    assert_eq!(
        english.releases,
        ["Inception.2010.720p.BluRay", "Inception.2010.WEB"]
    );
    assert!(english.hints.hearing_impaired.is_some());
    // What the filter counts and a download starts with comes with the result (D89).
    assert!(english.suggested.hearing_impaired && !english.suggested.forced);
    let pack = &result.groups[0].subtitles[0];
    assert_eq!(pack.release_name, "pack.zip");
    assert!(pack.full_season);
    assert_eq!((pack.episode_from, pack.episode_end), (Some(1), Some(10)));
    assert!(!serde_json::to_string(&result).unwrap().contains(KEY));

    // Only the search went out: the title, the languages, no file name.
    let calls = fake.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].path, "/subtitles");
    assert_eq!(calls[0].get("film_name"), Some("Inception"));
    assert_eq!(calls[0].get("languages"), Some("DE,EN"));
    assert_eq!(calls[0].get("file_name"), None);
    assert_eq!(calls[0].get("page"), None);
}

#[test]
fn later_pages_one_after_the_other_up_to_five() {
    let dir = TempDir::new("subdl-pages");
    let (subdl, fake) = client(&dir, Some(KEY));
    fake.answer(200, page_of(&["/subtitle/1.zip"], 9));
    for page in 2..=5 {
        fake.answer(200, page_of(&[&format!("/subtitle/{page}.zip")], 9));
    }
    let result = subdl
        .search_for(&query("A", &[]), None, false, NOW)
        .unwrap();
    assert_eq!((result.pages_loaded, result.total_pages), (5, 9));
    assert_eq!(result.count, 5);
    assert_eq!(result.partial, None);
    let pages: Vec<Option<String>> = fake
        .calls()
        .iter()
        .map(|c| c.get("page").map(str::to_owned))
        .collect();
    assert_eq!(
        pages,
        [
            None,
            Some("2".into()),
            Some("3".into()),
            Some("4".into()),
            Some("5".into())
        ]
    );
}

#[test]
fn a_failing_later_page_keeps_what_was_found_and_is_not_cached() {
    let dir = TempDir::new("subdl-partial");
    let (subdl, fake) = client(&dir, Some(KEY));
    fake.answer(200, page_of(&["/subtitle/1.zip"], 3));
    fake.answer(200, page_of(&["/subtitle/2.zip"], 3));
    fake.answer(500, json!({}));
    let result = subdl
        .search_for(&query("A", &[]), None, false, NOW)
        .unwrap();
    assert_eq!(result.count, 2);
    assert_eq!(result.pages_loaded, 2);
    let partial = result.partial.unwrap();
    assert!(partial.contains("Only 2 of 3 pages"), "{partial}");
    assert_eq!(subdl.cache_size(), 0);
}

#[test]
fn answers_subdl_gives_instead_of_results() {
    // "Not found" is an empty result, not an error.
    let empty = parse_search(
        200,
        &json!({ "status": false, "error": "Can't find subtitles" }).to_string(),
    )
    .unwrap();
    assert!(empty.subtitles.is_empty());

    let message =
        |status: u16, body: serde_json::Value| match parse_search(status, &body.to_string()) {
            Err(e) => e.to_string(),
            Ok(_) => panic!("{body} was taken as an answer"),
        };
    assert!(message(401, json!({})).contains("rejected the API key"));
    assert!(
        message(200, json!({ "status": false, "error": "Invalid api_key" }))
            .contains("rejected the API key")
    );
    // A key that is not found is about the key, not an empty result.
    assert!(
        message(
            200,
            json!({ "status": false, "error": "API key not found" })
        )
        .contains("rejected the API key")
    );
    assert!(message(429, json!({})).contains("daily limit"));
    assert!(
        message(
            200,
            json!({ "status": false, "error": "Daily limit exceeded" })
        )
        .contains("daily limit")
    );
    assert!(
        message(200, json!({ "status": false, "error": "Something odd" }))
            .contains("Something odd")
    );
    assert!(message(503, json!({})).contains("HTTP 503"));
    assert!(parse_search(200, "<html>").is_err());
    assert!(
        parse_search(
            200,
            &json!({ "status": true, "subtitles": "x" }).to_string()
        )
        .is_ok_and(|p| p.subtitles.is_empty())
    );
}

#[test]
fn the_cache_answers_the_same_search_until_it_is_old_or_refreshed() {
    let dir = TempDir::new("subdl-cache");
    let (subdl, fake) = client(&dir, Some(KEY));
    fake.answer(200, page_of(&["/subtitle/1.zip"], 1));
    let first = subdl
        .search_for(&query("A", &["DE", "EN"]), None, false, NOW)
        .unwrap();
    assert_eq!(first.cached_at_ms, None);
    assert_eq!(subdl.cache_size(), 1);

    // The same search (other order of languages, other case of the title) costs no request.
    let again = subdl
        .search_for(&query("a", &["EN", "DE"]), None, false, NOW + 1000)
        .unwrap();
    assert_eq!(again.cached_at_ms, Some(NOW));
    assert_eq!(again.count, 1);
    assert_eq!(fake.calls().len(), 1);

    // Refresh asks again and replaces the entry.
    fake.answer(200, page_of(&["/subtitle/1.zip", "/subtitle/2.zip"], 1));
    let refreshed = subdl
        .search_for(&query("A", &["DE", "EN"]), None, true, NOW + 2000)
        .unwrap();
    assert_eq!((refreshed.count, refreshed.cached_at_ms), (2, None));
    assert_eq!(fake.calls().len(), 2);

    // After a day it is asked again.
    fake.answer(200, page_of(&["/subtitle/1.zip"], 1));
    subdl
        .search_for(
            &query("A", &["DE", "EN"]),
            None,
            false,
            NOW + 2000 + CACHE_MAX_AGE_MS,
        )
        .unwrap();
    assert_eq!(fake.calls().len(), 3);
}

#[test]
fn the_cache_survives_a_restart_and_goes_with_the_key() {
    let dir = TempDir::new("subdl-cache-key");
    {
        let (subdl, fake) = client(&dir, Some(KEY));
        fake.answer(200, page_of(&["/subtitle/1.zip"], 1));
        subdl
            .search_for(&query("A", &[]), None, false, NOW)
            .unwrap();
    }
    let (subdl, fake) = client(&dir, Some(KEY));
    assert_eq!(subdl.cache_size(), 1);
    let cached = subdl
        .search_for(&query("A", &[]), None, false, NOW + 1)
        .unwrap();
    assert_eq!(cached.cached_at_ms, Some(NOW));
    assert!(fake.calls().is_empty());

    // Another key can be another account: its answers do not show.
    fake.answer(200, json!({ "status": true, "apiAccount": {} }));
    subdl.set_key("another-key").unwrap();
    assert_eq!(subdl.cache_size(), 0);
    fake.answer(200, page_of(&["/subtitle/1.zip"], 1));
    subdl
        .search_for(&query("A", &[]), None, false, NOW + 2)
        .unwrap();
    assert_eq!(subdl.cache_size(), 1);
    assert_eq!(subdl.remove_key().unwrap().state, KeyState::None);
    assert_eq!(subdl.cache_size(), 0);
}

#[test]
fn a_key_is_checked_with_subdl_before_it_is_kept() {
    let dir = TempDir::new("subdl-key");
    let (subdl, fake) = client(&dir, None);
    assert_eq!(subdl.status().state, KeyState::None);

    // Without a key nothing is sent.
    let error = subdl
        .search_for(&query("A", &[]), None, false, NOW)
        .unwrap_err();
    assert!(error.to_string().contains("Settings › SubDL"));
    assert!(fake.calls().is_empty());

    assert!(subdl.set_key("with space").is_err());
    fake.answer(401, json!({ "status": false, "error": "Unauthorized" }));
    let refused = subdl.set_key("wrong-key").unwrap_err();
    assert!(refused.to_string().contains("does not accept this key"));
    assert_eq!(subdl.status().state, KeyState::None);

    fake.answer(
        200,
        json!({ "status": true, "user": { "name": "x" }, "apiAccount": {} }),
    );
    assert_eq!(
        subdl.set_key(&format!("  {KEY} ")).unwrap().state,
        KeyState::Saved
    );
    let me = &fake.calls()[1];
    assert_eq!(me.path, "/me");
    assert_eq!(me.get("api_key"), Some(KEY));
}

#[test]
fn an_id_without_results_searches_the_name_once() {
    let dir = TempDir::new("subdl-fallback");
    let (subdl, fake) = client(&dir, Some(KEY));
    let reference = Reference {
        file_name: "Inception.2010.1080p.BluRay.x264.mkv".to_owned(),
        name_query: SubdlQuery {
            title: Some("Inception".to_owned()),
            year: Some(2010),
            kind: Some(SubdlType::Movie),
            ..SubdlQuery::default()
        },
        tmdb_id: Some(27205),
        moviehash: None,
    };
    let by_id = SubdlQuery {
        tmdb_id: Some(27205),
        kind: Some(SubdlType::Movie),
        languages: vec!["EN".to_owned()],
        ..SubdlQuery::default()
    };
    fake.answer(
        200,
        json!({ "status": false, "error": "Can't find subtitles" }),
    );
    fake.answer(200, inception_page());
    let result = subdl
        .search_for(&by_id, Some(&reference), false, NOW)
        .unwrap();
    assert_eq!(
        result.note.as_deref(),
        Some("No results for TMDB 27205; searched by name.")
    );
    let calls = fake.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].get("tmdb_id"), Some("27205"));
    assert_eq!(calls[1].get("tmdb_id"), None);
    assert_eq!(calls[1].get("film_name"), Some("Inception"));
    assert_eq!(calls[1].get("year"), Some("2010"));
    // The languages of the search, not of the reference.
    assert_eq!(calls[1].get("languages"), Some("EN"));
    // "Fits" against the file's name, which never went to SubDL.
    let english = result.groups.iter().find(|g| g.code == "EN").unwrap();
    assert!(english.subtitles[0].fits);
    assert!(
        calls
            .iter()
            .all(|c| c.query.iter().all(|(_, v)| !v.contains(".mkv")))
    );

    // An id the user typed (not the file's) gets no second search.
    fake.answer(
        200,
        json!({ "status": false, "error": "Can't find subtitles" }),
    );
    let other = SubdlQuery {
        tmdb_id: Some(1),
        ..by_id
    };
    let result = subdl
        .search_for(&other, Some(&reference), false, NOW)
        .unwrap();
    assert_eq!((result.count, result.note), (0, None));
    assert_eq!(fake.calls().len(), 3);
}

fn listed_episode(episode: u32, last: Option<u32>) -> ListedEpisode {
    ListedEpisode {
        path: format!("/tv/Show.S01E{episode:02}.mkv"),
        file_name: format!("Show.S01E{episode:02}.1080p.WEB.x264-GRP.mkv"),
        episode,
        last_episode: last,
    }
}

/// P7a: one search for a season (SubDL gives single episodes and season packs, seen 2026-12-06
/// with "Gangs of London" S01); each result says which listed episodes it covers and fits, and the
/// search by name stands in when the show's TMDB id finds nothing.
#[test]
fn a_season_search_says_which_listed_episodes_each_result_covers_and_fits() {
    let dir = TempDir::new("subdl-season");
    let (subdl, fake) = client(&dir, Some(KEY));
    let season = SeasonReference {
        season: 1,
        episodes: vec![
            listed_episode(1, None),
            listed_episode(2, None),
            listed_episode(3, Some(4)),
        ],
        name_query: SubdlQuery {
            title: Some("Show".to_owned()),
            kind: Some(SubdlType::Tv),
            season: Some(1),
            ..SubdlQuery::default()
        },
        tmdb_id: Some(42),
    };
    let by_id = SubdlQuery {
        tmdb_id: Some(42),
        kind: Some(SubdlType::Tv),
        season: Some(1),
        languages: vec!["EN".to_owned()],
        ..SubdlQuery::default()
    };
    let sub = |url: &str, release: &str, extra: serde_json::Value| {
        let mut value =
            json!({ "url": url, "release_name": release, "language": "EN", "lang": "english" });
        for (k, v) in extra.as_object().unwrap() {
            value[k] = v.clone();
        }
        value
    };
    fake.answer(
        200,
        json!({ "status": false, "error": "Can't find subtitles" }),
    );
    fake.answer(
        200,
        json!({ "status": true, "results": [], "totalPages": 1, "subtitles": [
            sub("/s/e02.zip", "Show.S01E02.1080p.WEB.x264-GRP", json!({ "season": 1, "episode": 2 })),
            sub("/s/e05.zip", "Show.S01E05.1080p.WEB.x264-GRP", json!({ "season": 1, "episode": 5 })),
            sub("/s/range.zip", "Show.S01E01-E02", json!({ "season": 1, "episode_from": 1, "episode_end": 2 })),
            sub("/s/pack.zip", "Show.S01.1080p.BluRay", json!({ "season": 1, "full_season": true })),
            sub("/s/season.zip", "Show - Season 1", json!({ "season": 1, "episode": 0 })),
            sub("/s/e04.zip", "Show.S01E04", json!({ "season": 1, "episode": 4 })),
            sub("/s/other.zip", "Show.S02E01", json!({ "season": 2, "episode": 1 })),
            sub("/s/none.zip", "Show.Extras", json!({})),
        ] }),
    );
    let result = subdl
        .search_for_season(&by_id, &season, false, NOW)
        .unwrap();
    assert_eq!(
        result.note.as_deref(),
        Some("No results for TMDB 42; searched by name.")
    );
    let calls = fake.calls();
    assert_eq!(calls[1].get("film_name"), Some("Show"));
    assert_eq!(calls[1].get("season_number"), Some("1"));
    assert_eq!(calls[1].get("episode_number"), None, "the whole season");
    assert!(
        calls
            .iter()
            .all(|c| c.query.iter().all(|(_, v)| !v.contains(".mkv")))
    );

    let by_url = |url: &str| {
        result.groups[0]
            .subtitles
            .iter()
            .find(|s| s.url == url)
            .unwrap()
    };
    let paths = |episodes: &[u32]| {
        episodes
            .iter()
            .map(|e| format!("/tv/Show.S01E{e:02}.mkv"))
            .collect::<Vec<_>>()
    };
    let e02 = by_url("/s/e02.zip");
    assert_eq!(e02.covers, paths(&[2]));
    assert_eq!(e02.fits_paths, paths(&[2]), "made for that file");
    assert!(e02.fits);
    assert!(by_url("/s/e05.zip").covers.is_empty(), "not listed");
    assert_eq!(by_url("/s/range.zip").covers, paths(&[1, 2]));
    assert_eq!(by_url("/s/pack.zip").covers, paths(&[1, 2, 3]));
    assert_eq!(by_url("/s/season.zip").covers, paths(&[1, 2, 3]));
    // The file holds E03-E04: a subtitle for E04 is for it.
    assert_eq!(by_url("/s/e04.zip").covers, paths(&[3]));
    assert!(by_url("/s/other.zip").covers.is_empty(), "another season");
    assert!(by_url("/s/none.zip").covers.is_empty());
    assert!(!by_url("/s/pack.zip").fits && by_url("/s/pack.zip").fits_paths.is_empty());
}

#[test]
fn a_network_error_is_told_as_it_is() {
    let dir = TempDir::new("subdl-network");
    let (subdl, fake) = client(&dir, Some(KEY));
    fake.fail(AppError::ToolFailed(
        "SubDL is not reachable (/subtitles): timeout.".to_owned(),
    ));
    let error = subdl
        .search_for(&query("A", &[]), None, false, NOW)
        .unwrap_err();
    assert!(error.to_string().contains("not reachable"));
    assert_eq!(subdl.cache_size(), 0);
}

// --- The listed files (needs mkvmerge) ------------------------------------------------------

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fixture(relative: &str) -> PathBuf {
    repo_root().join("tests").join("fixtures").join(relative)
}

/// `Inception (2010).mkv` (the German test movie: subtitles German forced, German full, English
/// full) and an episode of "Test Show", analysed.
fn listed(dir: &Path) -> (Arc<Mutex<Library>>, String, String) {
    let media = dir.join("media").join("Season 01");
    fs::create_dir_all(&media).unwrap();
    let film = dir.join("media").join("Inception (2010).mkv");
    fs::copy(fixture("movies/test-de-movie.mkv"), &film).unwrap();
    let name = "Test Show - S01E01 - Pilot.mkv";
    let episode = media.join(name);
    fs::copy(
        fixture(&format!("edge/series/Test Show/Season 01/{name}")),
        &episode,
    )
    .unwrap();

    let (library, _) = Library::load(Arc::new(Db::open_in(&dir.join("data")).unwrap())).unwrap();
    let library = Arc::new(Mutex::new(library));
    let added = library::lock(&library).add_pending(vec![film.clone(), episode.clone()]);
    let tools = AnalysisTools {
        mkvmerge: Ok(platform::find_tool(&mkvmerge::TOOL, &[repo_root()]).unwrap()),
        ffprobe: None,
    };
    analysis::analyze(
        &library,
        &added.to_analyze,
        &tools,
        2,
        &AtomicBool::new(false),
        |_, _| {},
    );
    let key = |p: &Path| p.to_string_lossy().into_owned();
    (library, key(&film), key(&episode))
}

/// The reference of a season search is built from listed episodes of one season only (P7a).
#[test]
fn a_season_reference_takes_listed_episodes_of_one_season() {
    let dir = TempDir::new("subdl-season-reference");
    let (library, film, episode) = listed(&dir.0);
    let library = library::lock(&library);
    let season = library
        .subdl_season_reference(std::slice::from_ref(&episode))
        .unwrap();
    assert_eq!(season.season, 1);
    assert_eq!(season.episodes.len(), 1);
    assert_eq!(
        (season.episodes[0].path.as_str(), season.episodes[0].episode),
        (episode.as_str(), 1)
    );
    assert_eq!(season.name_query.title.as_deref(), Some("Test Show"));
    assert_eq!(
        (season.name_query.season, season.name_query.episode),
        (Some(1), None)
    );
    assert!(matches!(
        library.subdl_season_reference(std::slice::from_ref(&film)),
        Err(AppError::InvalidInput(_))
    ));
    assert!(matches!(
        library.subdl_season_reference(&[episode.clone(), film]),
        Err(AppError::InvalidInput(_))
    ));
    assert!(matches!(
        library.subdl_season_reference(&["/not/listed.mkv".to_owned()]),
        Err(AppError::InvalidState(_))
    ));
}

#[test]
fn a_listed_file_starts_with_its_search_and_what_it_lacks() {
    let dir = TempDir::new("subdl-files");
    let (library, film, episode) = listed(&dir.0);

    let files = library::lock(&library).subdl_files();
    let of = |path: &str| files.iter().find(|f| f.path == path).unwrap().clone();
    // Without a TMDB match: by name, from the file name.
    let movie = of(&film);
    assert_eq!(movie.label, "Movie");
    assert_eq!(movie.query.title.as_deref(), Some("Inception"));
    assert_eq!(movie.query.year, Some(2010));
    assert_eq!(movie.query.kind, Some(SubdlType::Movie));
    assert_eq!(movie.query.tmdb_id, None);
    assert_eq!(movie.search_text, "Inception");
    assert_eq!(movie.tmdb_label, None);
    assert!(
        movie
            .query
            .languages
            .iter()
            .all(|l| l.len() == 2 && l.chars().all(|c| c.is_ascii_uppercase())),
        "{:?}",
        movie.query.languages
    );
    let show = of(&episode);
    assert_eq!(show.label, "Test Show · S01E01");
    assert_eq!(show.query.title.as_deref(), Some("Test Show"));
    assert_eq!(show.query.kind, Some(SubdlType::Tv));
    assert_eq!((show.query.season, show.query.episode), (Some(1), Some(1)));

    // With a TMDB match (German original): by id, and the German profile's languages. It keeps
    // the German subtitles (forced and full) and drops the English one, so nothing is missing.
    library::lock(&library).set_tmdb(
        &Target::File(film.clone()),
        TmdbFound {
            found: Some(TmdbMatch {
                id: 27205,
                kind: TmdbType::Movie,
                title: "Inception".to_owned(),
                year: Some(2010),
                original_language: LanguageTag::parse("de"),
                uncertain: false,
                original_title: None,
                local_title: None,
            }),
            at_ms: 0,
            by_hand: true,
        },
    );
    let movie = library::lock(&library)
        .subdl_files()
        .into_iter()
        .find(|f| f.path == film)
        .unwrap();
    assert_eq!(movie.query.tmdb_id, Some(27205));
    assert_eq!(movie.query.title, None);
    assert_eq!(movie.search_text, "tmdb:27205");
    assert_eq!(movie.tmdb_label.as_deref(), Some("Inception (2010)"));
    assert_eq!(movie.query.languages, ["DE"]);
    let present: Vec<(&str, bool)> = movie
        .subtitle_languages
        .iter()
        .map(|l| (l.code.as_str(), l.forced))
        .collect();
    assert_eq!(present, [("DE", true), ("DE", false)]);
    assert!(movie.missing.is_empty(), "{:?}", movie.missing);

    // The reference of a search: the file name stays here, the name search is the fallback.
    let reference = library::lock(&library).subdl_reference(&film).unwrap();
    assert_eq!(reference.file_name, "Inception (2010).mkv");
    assert_eq!(reference.tmdb_id, Some(27205));
    assert_eq!(reference.name_query.title.as_deref(), Some("Inception"));
    assert!(
        library::lock(&library)
            .subdl_reference("not listed")
            .is_err()
    );
}

// --- Downloading (D72) -----------------------------------------------------------------------

const LINK: &str = "/subtitle/3197651-3213944.zip";
const SRT: &[u8] = b"1\r\n00:00:01,000 --> 00:00:02,500\r\nHallo Welt\r\n\r\n2\r\n00:00:03,000 --> 00:00:04,000\r\nZwei\r\n";

/// A ZIP with these files, as SubDL sends one.
fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write;
    let mut cursor = std::io::Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut cursor);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in files {
            zip.start_file(*name, options).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
    }
    cursor.into_inner()
}

fn take(path: &str, entry: &str, mode: TakeMode) -> TakeRequest {
    TakeRequest {
        path: path.to_owned(),
        url: LINK.to_owned(),
        entry: entry.to_owned(),
        language: Some("DE".to_owned()),
        forced: false,
        hearing_impaired: false,
        mode,
        target: None,
    }
}

fn archive_files(dir: &TempDir) -> Vec<String> {
    fs::read_dir(dir.0.join("archives"))
        .map(|entries| {
            entries
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_download_tries_the_key_then_without_and_is_used_again_for_an_hour() {
    let dir = TempDir::new("subdl-download");
    let (subdl, fake) = client(&dir, Some(KEY));
    fake.archive(403, Vec::new());
    fake.archive(200, zip_of(&[("Film.de.srt", SRT), ("readme.txt", b"hi")]));

    let first = subdl.download(LINK, None).unwrap();
    assert!(first.downloaded);
    // Only subtitles are offered; the only one is taken without asking.
    let names: Vec<&str> = first.entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["Film.de.srt"]);
    assert_eq!(first.suggested.as_deref(), Some("Film.de.srt"));
    assert_eq!(
        fake.download_calls(),
        [
            (LINK.to_owned(), Some(KEY.to_owned())),
            (LINK.to_owned(), None)
        ]
    );
    // The archive lies under a hash of the link: no name of SubDL's, no key.
    let kept = archive_files(&dir);
    assert_eq!(kept.len(), 1);
    assert!(kept[0].ends_with(".zip") && !kept[0].contains("3197651") && !kept[0].contains(KEY));

    // Again within the hour: no download.
    let again = subdl.download(LINK, None).unwrap();
    assert!(!again.downloaded);
    assert_eq!(fake.download_calls().len(), 2);

    // An hour later it is fetched anew.
    let path = dir.0.join("archives").join(&kept[0]);
    let old =
        std::time::SystemTime::now() - download::KEEP_ARCHIVE - std::time::Duration::from_secs(1);
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(old)
        .unwrap();
    fake.archive(200, zip_of(&[("Film.de.srt", SRT)]));
    assert!(subdl.download(LINK, None).unwrap().downloaded);
    assert_eq!(fake.download_calls().len(), 3);

    // On start nothing is kept.
    subdl.clean_archives(true);
    assert!(archive_files(&dir).is_empty());
}

#[test]
fn a_failed_download_says_why_and_keeps_nothing() {
    let dir = TempDir::new("subdl-download-errors");
    let (subdl, fake) = client(&dir, Some(KEY));
    let message = |subdl: &Subdl| subdl.download(LINK, None).unwrap_err().to_string();

    fake.archive(404, Vec::new());
    assert!(message(&subdl).contains("no longer has this subtitle"));
    fake.archive(429, Vec::new());
    assert!(message(&subdl).contains("download limit"));
    fake.archive(200, b"<html>not a zip</html>".to_vec());
    assert!(message(&subdl).contains("no ZIP"));
    fake.downloads
        .lock()
        .unwrap()
        .push_back(Err(download::too_large()));
    assert!(message(&subdl).contains("larger than 20 MB"));
    // Refused with the key and without: no third try.
    fake.archive(403, Vec::new());
    fake.archive(403, Vec::new());
    assert!(message(&subdl).contains("refused the download"));
    // A ZIP without subtitles.
    fake.archive(200, zip_of(&[("readme.txt", b"x"), ("Film.sub", b"x")]));
    assert!(message(&subdl).contains("no subtitle Muxo can add"));
    assert!(
        archive_files(&dir).iter().all(|n| !n.ends_with(".part")),
        "{:?}",
        archive_files(&dir)
    );
    // A link that is not SubDL's is not fetched at all.
    let calls = fake.download_calls().len();
    assert!(subdl.download("/subtitle/../x.zip", None).is_err());
    assert!(
        subdl
            .download("https://example.com/subtitle/1.zip", None)
            .is_err()
    );
    assert_eq!(fake.download_calls().len(), calls);
}

#[test]
fn a_season_pack_suggests_the_episode_and_lets_choose_otherwise() {
    let dir = TempDir::new("subdl-download-pack");
    let (subdl, fake) = client(&dir, Some(KEY));
    fake.archive(
        200,
        zip_of(&[
            ("Season 1/Show.S01E01.srt", SRT),
            ("Season 1/Show.S01E02.srt", SRT),
            ("Season 1/Show.S01E03.ass", SRT),
        ]),
    );
    let episode = Path::new("D:/Show/Season 01/Show - S01E02 - Title.mkv");
    let downloaded = subdl.download(LINK, Some(episode)).unwrap();
    assert_eq!(downloaded.entries.len(), 3);
    assert_eq!(
        downloaded.suggested.as_deref(),
        Some("Season 1/Show.S01E02.srt")
    );
    // A film gets no suggestion from a pack: the user chooses.
    let film = subdl
        .download(LINK, Some(Path::new("D:/Film (2010).mkv")))
        .unwrap();
    assert_eq!(film.suggested, None);
}

#[test]
fn an_export_is_named_by_the_video_and_goes_to_the_chosen_place() {
    let dir = TempDir::new("subdl-take");
    let (subdl, fake) = client(&dir, Some(KEY));
    fake.archive(
        200,
        zip_of(&[
            ("deu forced.srt", SRT),
            ("Film.en.sdh.ass", SRT),
            ("plain.srt", SRT),
        ]),
    );
    subdl.download(LINK, None).unwrap();
    let folder = dir.0.join("media");
    fs::create_dir_all(&folder).unwrap();
    let video = folder
        .join("Film (2010).mkv")
        .to_string_lossy()
        .into_owned();
    // What the save dialog offers, then exports there (D96).
    let export = |entry: &str| {
        let request = take(&video, entry, TakeMode::SaveOnly);
        let place = subdl.export_place(&request).unwrap();
        subdl.export(&request, Path::new(&place.path)).unwrap()
    };

    let first = export("plain.srt");
    assert_eq!(first.file_name, "Film (2010).de.srt");
    let first_path = first.path.clone().unwrap();
    assert_eq!(Path::new(&first_path), folder.join("Film (2010).de.srt"));
    assert_eq!(fs::read(&first_path).unwrap(), SRT);
    assert!(!first.by_file_name);
    // Offered again: a free name, the first file untouched.
    let second = export("plain.srt");
    assert_eq!(second.file_name, "Film (2010).de.2.srt");
    assert_eq!(fs::read(&first_path).unwrap(), SRT);
    // The name in the archive wins over the choice.
    let forced = export("deu forced.srt");
    assert_eq!(forced.file_name, "Film (2010).de.forced.srt");
    assert!(forced.forced && forced.by_file_name);
    // SubDL's language wins over the one in the entry's name; the extension stays.
    let request = take(&video, "Film.en.sdh.ass", TakeMode::SaveOnly);
    let place = subdl.export_place(&request).unwrap();
    assert_eq!(place.extension, "ass");
    let sdh = subdl.export(&request, Path::new(&place.path)).unwrap();
    assert_eq!(sdh.file_name, "Film (2010).de.sdh.ass");
    assert!(sdh.hearing_impaired);
    // Another place the user chose: exactly there, a file there replaced (the dialog asked).
    let chosen = dir.0.join("elsewhere").join("mine.ass");
    fs::create_dir_all(chosen.parent().unwrap()).unwrap();
    fs::write(&chosen, "old").unwrap();
    let mine = subdl.export(&request, &chosen).unwrap();
    assert_eq!(mine.path.as_deref().map(Path::new), Some(chosen.as_path()));
    assert_eq!(fs::read(&chosen).unwrap(), SRT);
    // The extension must stay; a folder that is not there is no place.
    assert!(subdl.export(&request, &folder.join("x.srt")).is_err());
    assert!(
        subdl
            .export(&request, &dir.0.join("missing/x.ass"))
            .is_err()
    );
    // No temporary files; only exports can be shown in the folder.
    let names: Vec<String> = fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names.iter().all(|n| !n.contains("muxo-part")), "{names:?}");
    assert!(subdl.was_saved(Path::new(&first_path)));
    assert!(!subdl.was_saved(&folder.join("other.srt")));
    // An entry that is not in the archive is refused.
    assert!(
        subdl
            .export_place(&take(&video, "../evil.srt", TakeMode::SaveOnly))
            .is_err()
    );
}

#[test]
fn add_to_file_adds_the_subtitle_as_a_track_and_leaves_no_file() {
    let dir = TempDir::new("subdl-add");
    let (library, film, _) = listed(&dir.0);
    let (subdl, fake) = client(&dir, Some(KEY));
    fake.archive(200, zip_of(&[("Film.forced.srt", SRT)]));
    subdl.download(LINK, Some(Path::new(&film))).unwrap();
    let film_folder = Path::new(&film).parent().unwrap().to_path_buf();
    let before: Vec<_> = fs::read_dir(&film_folder).unwrap().collect();
    let (saved, file) = subdl
        .take_for_adding(&take(&film, "Film.forced.srt", TakeMode::AddToFile))
        .unwrap();
    assert_eq!(saved.file_name, "Inception (2010).de.forced.srt");
    assert_eq!(saved.path, None, "nothing of the user's to show");
    assert!(
        !file.starts_with(&film_folder),
        "written in the work folder: {file:?}"
    );
    assert!(!subdl.was_saved(&file));

    let store = dir.0.join("data").join("subtitles");
    let mkvmerge = platform::find_tool(&mkvmerge::TOOL, &[repo_root()]).unwrap();
    download::add_saved(&library, &mkvmerge, &store, &film, &file).unwrap();
    let (added, _) = library::lock(&library).externals_of(&film).unwrap();
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].original, file.to_string_lossy());
    let track = added[0].current_track();
    let language = track.language_ietf.clone().or(track.language.clone());
    assert_eq!(
        language.as_deref().map(|l| &l[..2]),
        Some("de"),
        "{track:?}"
    );
    assert!(track.flags.forced, "{track:?}");
    // The same file again adds no second track, says so and leaves no second copy (D34 addendum).
    let copies = |store: &Path| {
        fs::read_dir(store)
            .unwrap()
            .flat_map(|dir| fs::read_dir(dir.unwrap().path()).unwrap())
            .count()
    };
    let before_again = copies(&store);
    let again = download::add_saved(&library, &mkvmerge, &store, &film, &file).unwrap_err();
    assert!(
        again.to_string().contains("is added to this file already"),
        "{again}"
    );
    assert_eq!(
        library::lock(&library).externals_of(&film).unwrap().0.len(),
        1
    );
    assert_eq!(copies(&store), before_again);
    // Nothing new next to the film; a work folder left (as after a crash) goes on the next start.
    assert_eq!(fs::read_dir(&film_folder).unwrap().count(), before.len());
    assert!(file.is_file());
    subdl.clean_archives(true);
    assert!(!file.exists(), "the work folder is gone");
}

#[test]
fn the_quota_comes_from_me_without_the_user_details() {
    // The shape of a real /me answer (from the old app's tests), names replaced.
    let me = json!({
        "status": true,
        "user": { "id": 1, "name": "fixture-user" },
        "apiKey": { "usage": { "today": 3, "limit": 2000 } },
        "apiAccount": {
            "resetAt": "2026-11-19T00:00:00Z",
            "requests": { "today": 3, "total": 9, "limit": 2000, "remaining": 1997 },
            "downloads": { "today": "1", "limit": 50 }
        }
    });
    let account = parse_account(200, &me.to_string()).unwrap();
    assert_eq!(account.reset_at.as_deref(), Some("2026-11-19T00:00:00Z"));
    assert_eq!(
        (account.requests.today, account.requests.remaining),
        (3, 1997)
    );
    let downloads = account.downloads.unwrap();
    assert_eq!(
        (downloads.today, downloads.limit, downloads.remaining),
        (1, 50, 49)
    );
    assert!(!format!("{account:?}").contains("fixture-user"));
    assert!(
        parse_account(401, "{}")
            .unwrap_err()
            .to_string()
            .contains("rejected")
    );
    assert!(parse_account(200, &json!({ "status": true }).to_string()).is_err());
}

#[test]
fn a_search_says_how_many_requests_it_cost() {
    let dir = TempDir::new("subdl-requests");
    let (subdl, fake) = client(&dir, Some(KEY));
    fake.answer(200, page_of(&["/subtitle/1.zip"], 3));
    fake.answer(200, page_of(&["/subtitle/2.zip"], 3));
    fake.answer(200, page_of(&["/subtitle/3.zip"], 3));
    let fetched = subdl
        .search_for(&query("A", &[]), None, false, NOW)
        .unwrap();
    assert_eq!(fetched.requests_used, 3);
    let cached = subdl
        .search_for(&query("A", &[]), None, false, NOW + 1)
        .unwrap();
    assert_eq!(cached.requests_used, 0);
}

/// D85 (the window's `withRequests` before): a search counts its requests on the quota last read
/// from `/me`, so the counter needs no new `/me`; a cached answer costs nothing.
#[test]
fn a_search_counts_its_requests_on_the_quota_last_read() {
    let dir = TempDir::new("subdl-quota");
    let (subdl, fake) = client(&dir, Some(KEY));
    fake.answer(200, inception_page());
    let before = subdl
        .search_for(&query("Inception", &["DE"]), None, false, NOW)
        .unwrap();
    assert_eq!(before.account, None, "no quota read yet");

    fake.answer(
        200,
        json!({ "status": true, "apiAccount": {
            "requests": { "today": 3, "limit": 2000, "remaining": 1997 },
            "downloads": { "today": 1, "limit": 50 } } }),
    );
    subdl.account().unwrap();
    fake.answer(200, inception_page());
    let searched = subdl
        .search_for(&query("Inception", &["DE"]), None, true, NOW)
        .unwrap();
    assert_eq!(searched.requests_used, 1);
    let account = searched.account.unwrap();
    assert_eq!(
        (account.requests.today, account.requests.remaining),
        (4, 1996)
    );
    assert_eq!(account.downloads.map(|d| d.today), Some(1));

    let cached = subdl
        .search_for(&query("Inception", &["DE"]), None, false, NOW)
        .unwrap();
    assert_eq!(cached.requests_used, 0);
    assert_eq!(cached.account.unwrap().requests.today, 4);

    let empty = muxo_core::subdl::with_requests(&account, 5000);
    assert_eq!(empty.requests.remaining, 0);
}
