//! The SubSource search and download (D194) with a stand-in SubSource and keyring and a real
//! SQLite cache: title search, choice by TMDB id and season, languages, pages, episodes, errors,
//! the cache, the key and the ZIP in the store of downloads.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::VecDeque;
use std::fs;
use std::io::{Cursor, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use muxo_core::AppError;
use muxo_core::db::Db;
use muxo_core::online::OnlineService;
use muxo_core::secrets::{KeyState, SecretStore, Secrets, StoreError};
use muxo_core::subdl::{
    ListedEpisode, OnlineSource, Reference, SeasonReference, SubdlQuery, SubdlType,
};
use muxo_core::subsource::{CACHE_MAX_AGE_MS, SubSource, SubSourceTransport};
use muxo_core::tmdb::ApiKey;
use serde_json::json;

const KEY: &str = "secret-subsource-key-123";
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

#[derive(Debug, Clone)]
struct Call {
    path: String,
    query: Vec<(String, String)>,
    key: String,
}

impl Call {
    fn get(&self, name: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
}

/// Answers in order; records every call.
#[derive(Default)]
struct Fake {
    answers: Mutex<VecDeque<(u16, String)>>,
    calls: Mutex<Vec<Call>>,
    files: Mutex<VecDeque<(u16, Vec<u8>)>>,
    downloads: Mutex<Vec<(u32, String)>>,
}

impl Fake {
    fn answer(&self, status: u16, body: serde_json::Value) {
        self.answers
            .lock()
            .unwrap()
            .push_back((status, body.to_string()));
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }

    fn file(&self, status: u16, bytes: Vec<u8>) {
        self.files.lock().unwrap().push_back((status, bytes));
    }
}

impl SubSourceTransport for Fake {
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        key: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        self.calls.lock().unwrap().push(Call {
            path: path.to_owned(),
            query: query
                .iter()
                .map(|(n, v)| ((*n).to_owned(), v.clone()))
                .collect(),
            key: key.as_str().to_owned(),
        });
        Ok(self
            .answers
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| panic!("no answer left for {path}")))
    }

    fn download(&self, id: u32, key: &ApiKey) -> Result<(u16, Vec<u8>), AppError> {
        self.downloads
            .lock()
            .unwrap()
            .push((id, key.as_str().to_owned()));
        Ok(self
            .files
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| panic!("no file left for {id}")))
    }
}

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

fn client(dir: &TempDir, key: Option<&str>) -> (SubSource, Arc<Fake>) {
    let fake = Arc::new(Fake::default());
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    let secrets = Secrets::load_for(
        "SubSource",
        Box::new(Keyring(Mutex::new(key.map(str::to_owned)))),
    );
    let transport: Arc<dyn SubSourceTransport> = fake.clone();
    (SubSource::new(transport, Some(db), secrets), fake)
}

fn titles(entries: &[(u32, &str, u32, Option<u32>)]) -> serde_json::Value {
    let data: Vec<serde_json::Value> = entries
        .iter()
        .map(|(id, title, tmdb, season)| {
            json!({ "movieId": id, "title": title, "type": if season.is_some() { "tvseries" } else { "movie" },
                "releaseYear": 2010, "imdbId": "tt1375666", "tmdbId": tmdb.to_string(),
                "season": season, "subtitleCount": 3,
                "posters": { "small": "https://example.com/p.jpg" } })
        })
        .collect();
    json!({ "success": true, "data": data })
}

fn subtitles(items: &[(u32, &str, &str)], pages: u32) -> serde_json::Value {
    let data: Vec<serde_json::Value> = items
        .iter()
        .map(|(id, language, release)| {
            json!({ "subtitleId": id, "movieId": 1, "language": language,
                "releaseInfo": [release], "files": 1, "size": 1000, "hearingImpaired": false,
                "foreignParts": false, "rating": { "good": 1, "bad": 0, "total": 1 },
                "uploaderId": 5, "createdAt": "2023-01-15T10:30:00Z",
                "contributors": [{ "id": 5, "displayname": "someone" }] })
        })
        .collect();
    json!({ "success": true, "data": data,
        "pagination": { "page": 1, "limit": 100, "total": items.len(), "pages": pages } })
}

fn inception(languages: &[&str]) -> SubdlQuery {
    SubdlQuery {
        title: Some("Inception".to_owned()),
        kind: Some(SubdlType::Movie),
        languages: languages.iter().map(|l| (*l).to_owned()).collect(),
        ..SubdlQuery::default()
    }
}

#[test]
fn a_search_finds_the_title_then_lists_each_language_with_the_key_as_header() {
    let dir = TempDir::new("ss-search");
    let (ss, fake) = client(&dir, Some(KEY));
    fake.answer(200, titles(&[(10, "Inception", 27205, None)]));
    fake.answer(
        200,
        subtitles(&[(1, "english", "Inception.2010.1080p.BluRay")], 1),
    );
    fake.answer(
        200,
        subtitles(&[(2, "german", "Inception.2010.German.DL")], 1),
    );
    let result = ss
        .search_for(&inception(&["DE", "EN"]), None, false, NOW)
        .unwrap();
    assert_eq!(result.source, OnlineSource::SubSource);
    assert_eq!(result.count, 2);
    assert_eq!(result.requests_used, 3);
    let codes: Vec<&str> = result.groups.iter().map(|g| g.code.as_str()).collect();
    assert_eq!(codes, ["DE", "EN"]);
    assert_eq!(result.groups[0].subtitles[0].url, "subsource:2");
    assert_eq!(result.titles[0].source, OnlineSource::SubSource);

    let calls = fake.calls();
    assert!(calls.iter().all(|c| c.key == KEY));
    assert!(
        calls
            .iter()
            .all(|c| c.query.iter().all(|(_, v)| !v.contains(KEY))),
        "the key is never a parameter"
    );
    assert_eq!(calls[0].path, "/movies/search");
    assert_eq!(calls[0].get("searchType"), Some("text"));
    assert_eq!(calls[0].get("q"), Some("inception"));
    assert_eq!(calls[0].get("type"), Some("movie"));
    assert_eq!(calls[1].path, "/subtitles");
    assert_eq!(calls[1].get("movieId"), Some("10"));
    assert_eq!(calls[1].get("language"), Some("english"));
    assert_eq!(calls[1].get("limit"), Some("100"));
    assert_eq!(calls[2].get("language"), Some("german"));
}

#[test]
fn a_tmdb_id_searches_the_files_name_and_takes_the_title_with_it() {
    let dir = TempDir::new("ss-tmdb");
    let (ss, fake) = client(&dir, Some(KEY));
    let by_id = SubdlQuery {
        tmdb_id: Some(27205),
        kind: Some(SubdlType::Movie),
        languages: vec!["EN".to_owned()],
        ..SubdlQuery::default()
    };
    let reference = Reference {
        file_name: "Inception.2010.1080p.BluRay.mkv".to_owned(),
        name_query: SubdlQuery {
            title: Some("Inception".to_owned()),
            year: Some(2010),
            kind: Some(SubdlType::Movie),
            ..SubdlQuery::default()
        },
        tmdb_id: Some(27205),
        moviehash: None,
    };
    fake.answer(
        200,
        titles(&[
            (9, "Inception: The Cobol Job", 64956, None),
            (10, "Inception", 27205, None),
        ]),
    );
    fake.answer(
        200,
        subtitles(&[(1, "english", "Inception.2010.1080p.BluRay")], 1),
    );
    let result = ss.search_for(&by_id, Some(&reference), false, NOW).unwrap();
    let calls = fake.calls();
    assert_eq!(calls[0].get("q"), Some("inception"));
    assert_eq!(calls[0].get("year"), Some("2010"));
    assert_eq!(
        calls[1].get("movieId"),
        Some("10"),
        "the title with the TMDB id"
    );
    assert_eq!(result.titles.len(), 1);
    assert!(result.groups[0].subtitles[0].fits, "fits the file's name");

    // No title has the id: no subtitles, and a note says why.
    fake.answer(200, titles(&[(9, "Something else", 1, None)]));
    let none = ss.search_for(&by_id, Some(&reference), true, NOW).unwrap();
    assert_eq!(none.count, 0);
    assert!(none.note.unwrap().contains("TMDB id 27205"));
    assert_eq!(fake.calls().len(), 3, "no subtitles asked for");

    // Without the file's name SubSource cannot search by the id.
    assert!(ss.search_for(&by_id, None, false, NOW).is_err());
}

#[test]
fn a_chosen_title_lists_it_directly() {
    let dir = TempDir::new("ss-chosen");
    let (ss, fake) = client(&dir, Some(KEY));
    fake.answer(200, subtitles(&[(1, "english", "R")], 1));
    let chosen = SubdlQuery {
        sd_id: Some(77),
        languages: vec!["EN".to_owned()],
        ..SubdlQuery::default()
    };
    ss.search_for(&chosen, None, false, NOW).unwrap();
    let calls = fake.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].get("movieId"), Some("77"));
}

#[test]
fn pages_up_to_three_and_a_failed_one_is_not_cached() {
    let dir = TempDir::new("ss-pages");
    let (ss, fake) = client(&dir, Some(KEY));
    fake.answer(200, titles(&[(10, "Inception", 27205, None)]));
    fake.answer(200, subtitles(&[(1, "english", "A")], 5));
    fake.answer(200, subtitles(&[(2, "english", "B")], 5));
    fake.answer(
        200,
        subtitles(&[(3, "english", "C"), (1, "english", "A")], 5),
    );
    let result = ss
        .search_for(&inception(&["EN"]), None, false, NOW)
        .unwrap();
    assert_eq!(
        result.count, 3,
        "the same subtitle on two pages counts once"
    );
    assert_eq!(result.pages_loaded, 3);
    assert_eq!(fake.calls()[3].get("page"), Some("3"));

    fake.answer(200, titles(&[(10, "Inception", 27205, None)]));
    fake.answer(200, subtitles(&[(1, "english", "A")], 2));
    fake.answer(503, json!({}));
    let partial = ss.search_for(&inception(&["EN"]), None, true, NOW).unwrap();
    assert!(partial.partial.is_some());
    assert_eq!(partial.count, 1);
    // Not cached: the cache still holds the whole result from before.
    let again = ss
        .search_for(&inception(&["EN"]), None, false, NOW)
        .unwrap();
    assert_eq!(again.cached_at_ms, Some(NOW));
    assert_eq!(again.count, 3);
}

#[test]
fn the_cache_answers_until_refresh_expiry_or_a_new_key() {
    let dir = TempDir::new("ss-cache");
    let (ss, fake) = client(&dir, Some(KEY));
    let first = || {
        fake.answer(200, titles(&[(10, "Inception", 27205, None)]));
        fake.answer(200, subtitles(&[(1, "english", "A")], 1));
    };
    first();
    ss.search_for(&inception(&["EN"]), None, false, NOW)
        .unwrap();
    let cached = ss
        .search_for(&inception(&["EN"]), None, false, NOW + 1000)
        .unwrap();
    assert_eq!(cached.cached_at_ms, Some(NOW));
    assert_eq!(cached.requests_used, 0);
    assert_eq!(fake.calls().len(), 2);
    assert_eq!(ss.cache_size(), 1);

    first();
    ss.search_for(&inception(&["EN"]), None, true, NOW).unwrap();
    assert_eq!(fake.calls().len(), 4, "refresh asks again");

    first();
    let late = ss
        .search_for(&inception(&["EN"]), None, false, NOW + CACHE_MAX_AGE_MS)
        .unwrap();
    assert_eq!(late.cached_at_ms, None, "expired");

    ss.remove_key().unwrap();
    assert_eq!(ss.cache_size(), 0, "a removed key empties the cache");
}

#[test]
fn the_key_is_checked_kept_and_removed() {
    let dir = TempDir::new("ss-key");
    let (ss, fake) = client(&dir, None);
    assert_eq!(ss.status().state, KeyState::None);
    assert!(
        ss.search_for(&inception(&["EN"]), None, false, NOW)
            .is_err()
    );
    assert!(ss.set_key("with space").is_err());

    fake.answer(401, json!({ "message": "Invalid API key" }));
    let refused = ss.set_key("wrong").unwrap_err().to_string();
    assert!(refused.contains("does not accept"), "{refused}");
    assert_eq!(ss.status().state, KeyState::None);

    fake.answer(200, json!({ "success": true, "data": [] }));
    assert_eq!(ss.set_key(KEY).unwrap().state, KeyState::Saved);
    let check = &fake.calls()[1];
    assert_eq!(check.path, "/movies/search");
    assert_eq!(check.get("searchType"), Some("imdb"));
    assert_eq!(check.key, KEY);

    assert_eq!(ss.remove_key().unwrap().state, KeyState::None);
}

#[test]
fn a_rejected_key_and_the_rate_limit_say_so() {
    let dir = TempDir::new("ss-errors");
    let (ss, fake) = client(&dir, Some(KEY));
    fake.answer(403, json!({}));
    let rejected = ss
        .search_for(&inception(&["EN"]), None, false, NOW)
        .unwrap_err()
        .to_string();
    assert!(rejected.contains("rejected the API key"), "{rejected}");
    fake.answer(429, json!({ "retryAfter": 30 }));
    let limit = ss
        .search_for(&inception(&["EN"]), None, false, NOW)
        .unwrap_err()
        .to_string();
    assert!(limit.contains("too many requests"), "{limit}");
}

#[test]
fn an_episode_keeps_its_results_and_packs() {
    let dir = TempDir::new("ss-episode");
    let (ss, fake) = client(&dir, Some(KEY));
    fake.answer(
        200,
        titles(&[(20, "Show", 1399, Some(1)), (21, "Show", 1399, Some(2))]),
    );
    fake.answer(
        200,
        subtitles(
            &[
                (1, "english", "Show.S02E01.WEB"),
                (2, "english", "Show.S02E02.WEB"),
                (3, "english", "Show.Season.2.Complete"),
            ],
            1,
        ),
    );
    let episode = SubdlQuery {
        title: Some("Show".to_owned()),
        kind: Some(SubdlType::Tv),
        season: Some(2),
        episode: Some(2),
        languages: vec!["EN".to_owned()],
        ..SubdlQuery::default()
    };
    let result = ss.search_for(&episode, None, false, NOW).unwrap();
    let calls = fake.calls();
    assert_eq!(calls[0].get("type"), Some("series"));
    assert_eq!(calls[0].get("season"), Some("2"));
    assert_eq!(calls[1].get("movieId"), Some("21"), "the entry of season 2");
    let urls: Vec<&str> = result.groups[0]
        .subtitles
        .iter()
        .map(|s| s.url.as_str())
        .collect();
    assert_eq!(urls, ["subsource:2", "subsource:3"]);
}

#[test]
fn a_season_search_marks_the_episodes() {
    let dir = TempDir::new("ss-season");
    let (ss, fake) = client(&dir, Some(KEY));
    fake.answer(200, titles(&[(20, "Show", 1399, Some(1))]));
    fake.answer(
        200,
        subtitles(
            &[
                (1, "english", "Show.S01E01.WEB"),
                (2, "english", "Show.S01E02.WEB"),
                (3, "english", "Show.S01.Complete"),
            ],
            1,
        ),
    );
    let season = SeasonReference {
        season: 1,
        episodes: vec![
            ListedEpisode {
                path: "/v/Show.S01E01.WEB.mkv".to_owned(),
                file_name: "Show.S01E01.WEB.mkv".to_owned(),
                episode: 1,
                last_episode: None,
            },
            ListedEpisode {
                path: "/v/Show.S01E02.mkv".to_owned(),
                file_name: "Show.S01E02.mkv".to_owned(),
                episode: 2,
                last_episode: None,
            },
        ],
        name_query: SubdlQuery {
            title: Some("Show".to_owned()),
            kind: Some(SubdlType::Tv),
            ..SubdlQuery::default()
        },
        tmdb_id: Some(1399),
    };
    let show = SubdlQuery {
        tmdb_id: Some(1399),
        kind: Some(SubdlType::Tv),
        season: Some(1),
        ..SubdlQuery::default()
    };
    let result = ss.search_for_season(&show, &season, false, NOW).unwrap();
    assert_eq!(fake.calls()[0].get("q"), Some("show"));
    let subtitles = &result.groups[0].subtitles;
    assert_eq!(subtitles[0].covers, ["/v/Show.S01E01.WEB.mkv"]);
    assert_eq!(subtitles[0].fits_paths, ["/v/Show.S01E01.WEB.mkv"]);
    assert_eq!(subtitles[1].covers, ["/v/Show.S01E02.mkv"]);
    assert_eq!(
        subtitles[2].covers,
        ["/v/Show.S01E01.WEB.mkv", "/v/Show.S01E02.mkv"],
        "a pack covers the season"
    );
}

// --- Download --------------------------------------------------------------------------------

/// SubDL is not asked when a SubSource ZIP goes into the store.
struct NoSubdl;

impl muxo_core::subdl::SubdlTransport for NoSubdl {
    fn get(
        &self,
        path: &str,
        _query: &[(&str, String)],
        _key: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        panic!("SubDL was asked for {path}")
    }

    fn download(&self, path: &str, _key: Option<&ApiKey>) -> Result<(u16, Vec<u8>), AppError> {
        panic!("SubDL was asked to download {path}")
    }
}

fn store(dir: &TempDir) -> muxo_core::subdl::Subdl {
    let secrets = Secrets::load_for("SubDL", Box::new(Keyring(Mutex::new(None))));
    muxo_core::subdl::Subdl::new(Arc::new(NoSubdl), None, secrets)
        .with_archives(dir.0.join("archives"))
}

const SRT: &[u8] = b"1\n00:00:01,000 --> 00:00:02,000\nHello\n";

fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut out);
        for (name, bytes) in entries {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
    }
    out.into_inner()
}

#[test]
fn a_download_goes_into_the_store_once_an_hour() {
    let dir = TempDir::new("ss-download");
    let (ss, fake) = client(&dir, Some(KEY));
    let subdl = store(&dir);
    let url = "subsource:12345";
    fake.file(
        200,
        zip_of(&[("Inception.2010.en.srt", SRT), ("readme.txt", b"hi")]),
    );
    let downloaded = subdl
        .download_with(url, None, || ss.fetch_file(url))
        .unwrap();
    assert!(downloaded.downloaded);
    assert_eq!(downloaded.entries.len(), 1, "only subtitles are listed");
    assert_eq!(downloaded.entries[0].name, "Inception.2010.en.srt");
    assert_eq!(
        fake.downloads.lock().unwrap().clone(),
        [(12345, KEY.to_owned())]
    );

    let again = subdl
        .download_with(url, None, || ss.fetch_file(url))
        .unwrap();
    assert!(!again.downloaded);
    assert_eq!(fake.downloads.lock().unwrap().len(), 1);

    let request = muxo_core::subdl::download::TakeRequest {
        path: dir.0.join("Inception.mkv").to_string_lossy().into_owned(),
        url: url.to_owned(),
        entry: "Inception.2010.en.srt".to_owned(),
        language: Some("EN".to_owned()),
        forced: false,
        hearing_impaired: false,
        mode: muxo_core::subdl::download::TakeMode::SaveOnly,
        target: None,
    };
    let target = dir.0.join("out.srt");
    subdl.export(&request, &target).unwrap();
    assert_eq!(fs::read(&target).unwrap(), SRT);
}

#[test]
fn a_failed_or_strange_download_says_why() {
    let dir = TempDir::new("ss-download-errors");
    let (ss, fake) = client(&dir, Some(KEY));
    fake.file(404, Vec::new());
    assert!(
        ss.fetch_file("subsource:5")
            .unwrap_err()
            .to_string()
            .contains("no longer has")
    );
    fake.file(200, b"<html>not a zip</html>".to_vec());
    assert!(
        ss.fetch_file("subsource:5")
            .unwrap_err()
            .to_string()
            .contains("no ZIP")
    );
    fake.file(429, Vec::new());
    assert!(
        ss.fetch_file("subsource:5")
            .unwrap_err()
            .to_string()
            .contains("too many")
    );
    assert!(ss.fetch_file("opensubtitles:5").is_err());
    assert_eq!(fake.downloads.lock().unwrap().len(), 3);
}
