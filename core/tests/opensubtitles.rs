//! The OpenSubtitles search (D187) with a stand-in OpenSubtitles and keyring and a real SQLite
//! cache: answers, pages, errors, the cache, the key, the hash and the search by name when an id
//! finds nothing.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use muxo_core::AppError;
use muxo_core::db::Db;
use muxo_core::online::OnlineService;
use muxo_core::opensubtitles::{CACHE_MAX_AGE_MS, OpenSubtitles, OpenSubtitlesTransport, Request};
use muxo_core::secrets::{KeyState, SecretStore, Secrets, StoreError};
use muxo_core::subdl::{
    ListedEpisode, OnlineSource, Reference, SeasonReference, SubdlQuery, SubdlType,
};
use muxo_core::tmdb::ApiKey;
use serde_json::json;

const KEY: &str = "secret-opensubtitles-key-123";
const NOW: i64 = 1_800_000_000_000;
const HASH: &str = "8e245d9679d31e12";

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

/// One request as OpenSubtitles got it: host, path, parameters in their order, body, the key
/// header and the token.
#[derive(Debug, Clone)]
struct Call {
    host: String,
    path: String,
    query: Vec<(String, String)>,
    body: Option<serde_json::Value>,
    key: String,
    token: Option<String>,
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
    answers: Mutex<VecDeque<Result<(u16, String), AppError>>>,
    calls: Mutex<Vec<Call>>,
    files: Mutex<VecDeque<(u16, Vec<u8>)>>,
    fetched: Mutex<Vec<String>>,
}

impl Fake {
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

    fn file(&self, status: u16, bytes: &[u8]) {
        self.files
            .lock()
            .unwrap()
            .push_back((status, bytes.to_vec()));
    }

    fn fetched(&self) -> Vec<String> {
        self.fetched.lock().unwrap().clone()
    }
}

impl OpenSubtitlesTransport for Fake {
    fn send(&self, request: &Request<'_>, key: &ApiKey) -> Result<(u16, String), AppError> {
        self.calls.lock().unwrap().push(Call {
            host: request.host.to_owned(),
            path: request.path.to_owned(),
            query: request
                .query
                .iter()
                .map(|(n, v)| ((*n).to_owned(), v.clone()))
                .collect(),
            body: request.body.cloned(),
            key: key.as_str().to_owned(),
            token: request.token.map(str::to_owned),
        });
        self.answers
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| panic!("no answer left for {}", request.path))
    }

    fn fetch(&self, url: &str) -> Result<(u16, Vec<u8>), AppError> {
        self.fetched.lock().unwrap().push(url.to_owned());
        Ok(self
            .files
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| panic!("no file left for {url}")))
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

fn client(dir: &TempDir, key: Option<&str>) -> (OpenSubtitles, Arc<Fake>) {
    let fake = Arc::new(Fake::default());
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    let secrets = Secrets::load_for(
        "OpenSubtitles",
        Box::new(Keyring(Mutex::new(key.map(str::to_owned)))),
    );
    let transport: Arc<dyn OpenSubtitlesTransport> = fake.clone();
    let account = Box::new(Keyring(Mutex::new(None)));
    (
        OpenSubtitles::new(transport, Some(db), secrets, account),
        fake,
    )
}

fn query(title: &str, languages: &[&str]) -> SubdlQuery {
    SubdlQuery {
        title: Some(title.to_owned()),
        languages: languages.iter().map(|l| (*l).to_owned()).collect(),
        ..SubdlQuery::default()
    }
}

/// The shape of an answer as the API documentation shows it, with fields Muxo does not read.
fn inception_page() -> serde_json::Value {
    json!({
        "total_pages": 1, "total_count": 3, "per_page": 60, "page": 1,
        "data": [
            { "id": "9000", "type": "subtitle", "attributes": {
                "subtitle_id": "9000", "language": "en", "download_count": 5000,
                "hearing_impaired": true, "hd": true, "fps": 23.976, "from_trusted": true,
                "foreign_parts_only": false, "ai_translated": false, "machine_translated": false,
                "release": "Inception.2010.1080p.BluRay.x264", "comments": "Synced",
                "moviehash_match": false,
                "uploader": { "uploader_id": 1, "name": "someone", "rank": "trusted" },
                "feature_details": { "feature_id": 1, "feature_type": "Movie", "year": 2010,
                    "title": "Inception", "imdb_id": 1375666, "tmdb_id": 27205 },
                "url": "https://www.opensubtitles.com/en/subtitles/legacy/9000",
                "files": [{ "file_id": 101, "cd_number": 1, "file_name": "inception.en.srt" }]
            }},
            { "id": "9001", "attributes": {
                "language": "de", "foreign_parts_only": true, "release": "Inception.2010.German.Forced",
                "files": [{ "file_id": 102, "file_name": "inception.de.forced.srt" }]
            }},
            { "id": "9002", "attributes": {
                "language": "de", "release": "Inception.2010.720p.WEB", "moviehash_match": true,
                "files": [{ "file_id": 103, "file_name": "x.srt" }]
            }}
        ]
    })
}

fn page_of(ids: &[u32], total_pages: u32) -> serde_json::Value {
    let data: Vec<serde_json::Value> = ids
        .iter()
        .map(|id| {
            json!({ "attributes": { "language": "en", "release": format!("R{id}"),
            "files": [{ "file_id": id, "file_name": format!("{id}.srt") }] } })
        })
        .collect();
    json!({ "total_pages": total_pages, "data": data })
}

#[test]
fn a_search_reads_opensubtitles_with_the_key_as_header() {
    let dir = TempDir::new("os-search");
    let (os, fake) = client(&dir, Some(KEY));
    fake.answer(200, inception_page());

    let result = os
        .search_for(&query("Inception", &["DE", "EN"]), None, false, NOW)
        .unwrap();

    assert_eq!(result.source, OnlineSource::OpenSubtitles);
    assert_eq!(result.count, 3);
    let groups: Vec<(&str, &str)> = result
        .groups
        .iter()
        .map(|g| (g.code.as_str(), g.name.as_str()))
        .collect();
    assert_eq!(groups, [("DE", "German"), ("EN", "English")]);
    let english = &result.groups[1].subtitles[0];
    assert_eq!(english.url, "opensubtitles:101");
    assert_eq!(english.file_id, Some(101));
    assert!(english.hearing_impaired && english.suggested.hearing_impaired);
    assert_eq!(english.download_count, Some(5000));
    // OpenSubtitles' own forced flag is the suggestion for a download.
    let forced = &result.groups[0].subtitles[0];
    assert!(forced.foreign_parts_only && forced.suggested.forced);
    // A hash match fits the file even without the file's name.
    assert!(result.groups[0].subtitles[1].fits);
    assert!(!serde_json::to_string(&result).unwrap().contains(KEY));

    let calls = fake.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].path, "/subtitles");
    assert_eq!(calls[0].key, KEY);
    assert_eq!(calls[0].get("query"), Some("inception"));
    assert_eq!(calls[0].get("languages"), Some("de,en"));
    assert_eq!(calls[0].get("page"), None);
    assert_eq!(calls[0].get("moviehash"), None);
    let names: Vec<&str> = calls[0].query.iter().map(|(n, _)| n.as_str()).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted, "parameters go in alphabetical order");
}

#[test]
fn the_hash_goes_only_when_given_and_counts_for_fits() {
    let dir = TempDir::new("os-hash");
    let (os, fake) = client(&dir, Some(KEY));
    fake.answer(200, inception_page());
    let reference = Reference {
        file_name: "Inception.2010.1080p.BluRay.x264.mkv".to_owned(),
        name_query: query("Inception", &[]),
        tmdb_id: None,
        moviehash: Some(HASH.to_owned()),
    };
    let result = os
        .search_for(&query("Inception", &["EN"]), Some(&reference), false, NOW)
        .unwrap();
    assert_eq!(fake.calls()[0].get("moviehash"), Some(HASH));
    let fits: Vec<&str> = result
        .groups
        .iter()
        .flat_map(|g| &g.subtitles)
        .filter(|s| s.fits)
        .map(|s| s.url.as_str())
        .collect();
    // 101 (English, chosen first) by its release name, 103 by the hash.
    assert_eq!(fits, ["opensubtitles:101", "opensubtitles:103"]);
    // Nothing of the path or file name went out.
    assert!(
        fake.calls()[0]
            .query
            .iter()
            .all(|(_, v)| !v.contains("BluRay") && !v.contains(".mkv"))
    );
}

#[test]
fn pages_up_to_three_and_a_failed_one_is_not_cached() {
    let dir = TempDir::new("os-pages");
    let (os, fake) = client(&dir, Some(KEY));
    fake.answer(200, page_of(&[1, 2], 9));
    fake.answer(200, page_of(&[3, 2], 9));
    fake.answer(200, page_of(&[4], 9));
    let result = os.search_for(&query("A", &[]), None, false, NOW).unwrap();
    assert_eq!(result.count, 4, "a file on two pages counts once");
    assert_eq!((result.pages_loaded, result.total_pages), (3, 9));
    let pages: Vec<Option<String>> = fake
        .calls()
        .iter()
        .map(|c| c.get("page").map(str::to_owned))
        .collect();
    assert_eq!(pages, [None, Some("2".to_owned()), Some("3".to_owned())]);

    fake.answer(200, page_of(&[5], 2));
    fake.fail(AppError::ToolFailed("down".to_owned()));
    let partial = os.search_for(&query("B", &[]), None, false, NOW).unwrap();
    assert_eq!(partial.count, 1);
    assert!(partial.partial.as_deref().unwrap().contains("Only 1 of 2"));
    // Not cached: the same search asks again.
    fake.answer(200, page_of(&[5], 1));
    os.search_for(&query("B", &[]), None, false, NOW).unwrap();
    assert_eq!(fake.calls().len(), 6);
}

#[test]
fn the_cache_answers_until_refresh_expiry_or_a_new_key() {
    let dir = TempDir::new("os-cache");
    let (os, fake) = client(&dir, Some(KEY));
    fake.answer(200, page_of(&[1], 1));
    let first = os
        .search_for(&query("A", &["DE", "EN"]), None, false, NOW)
        .unwrap();
    assert_eq!(first.cached_at_ms, None);
    assert_eq!(first.requests_used, 1);

    // Same search, languages in another order: from the cache.
    let cached = os
        .search_for(&query("A", &["EN", "DE"]), None, false, NOW + 1000)
        .unwrap();
    assert_eq!(cached.cached_at_ms, Some(NOW));
    assert_eq!(cached.requests_used, 0);
    assert_eq!(fake.calls().len(), 1);
    assert_eq!(os.cache_size(), 1);

    // With the hash it is another search.
    fake.answer(200, page_of(&[1], 1));
    let hashed = Reference {
        file_name: "A.mkv".to_owned(),
        name_query: SubdlQuery::default(),
        tmdb_id: None,
        moviehash: Some(HASH.to_owned()),
    };
    os.search_for(&query("A", &["DE", "EN"]), Some(&hashed), false, NOW)
        .unwrap();
    assert_eq!(fake.calls().len(), 2);

    // Refresh asks again; so does a search older than a day.
    fake.answer(200, page_of(&[2], 1));
    os.search_for(&query("A", &["DE", "EN"]), None, true, NOW)
        .unwrap();
    fake.answer(200, page_of(&[2], 1));
    os.search_for(
        &query("A", &["DE", "EN"]),
        None,
        false,
        NOW + CACHE_MAX_AGE_MS,
    )
    .unwrap();
    assert_eq!(fake.calls().len(), 4);

    // After a restart the cache is still there.
    drop(os);
    let (again, fake2) = client(&dir, Some(KEY));
    again
        .search_for(
            &query("A", &["DE", "EN"]),
            None,
            false,
            NOW + CACHE_MAX_AGE_MS,
        )
        .unwrap();
    assert!(fake2.calls().is_empty());

    // A new key empties it.
    fake2.answer(200, json!({ "data": [] }));
    again.set_key("another-key").unwrap();
    assert_eq!(again.cache_size(), 0);
}

#[test]
fn the_key_is_checked_kept_and_removed() {
    let dir = TempDir::new("os-key");
    let (os, fake) = client(&dir, None);
    assert_eq!(os.status().state, KeyState::None);
    let no_key = os
        .search_for(&query("A", &[]), None, false, NOW)
        .unwrap_err();
    assert!(no_key.to_string().contains("Settings › OpenSubtitles"));
    assert!(fake.calls().is_empty());

    fake.answer(403, json!({ "message": "You cannot consume this service" }));
    let refused = os.set_key(KEY).unwrap_err();
    assert!(refused.to_string().contains("does not accept"));
    assert_eq!(os.status().state, KeyState::None);
    assert!(os.set_key("with space").is_err());

    fake.answer(200, json!({ "data": { "output_formats": ["srt"] } }));
    assert_eq!(os.set_key(KEY).unwrap().state, KeyState::Saved);
    let calls = fake.calls();
    assert_eq!(calls.last().unwrap().path, "/infos/formats");
    assert_eq!(calls.last().unwrap().key, KEY);

    // A key the service stops accepting says where to fix it.
    fake.answer(401, json!({ "message": "Invalid API key" }));
    let error = os
        .search_for(&query("A", &[]), None, false, NOW)
        .unwrap_err();
    assert!(matches!(error, AppError::InvalidState(_)));
    assert!(!error.to_string().contains(KEY));

    assert_eq!(os.remove_key().unwrap().state, KeyState::None);
}

#[test]
fn a_tmdb_id_that_finds_nothing_falls_back_to_the_name() {
    let dir = TempDir::new("os-fallback");
    let (os, fake) = client(&dir, Some(KEY));
    let by_id = SubdlQuery {
        tmdb_id: Some(27205),
        kind: Some(SubdlType::Movie),
        languages: vec!["EN".to_owned()],
        ..SubdlQuery::default()
    };
    let reference = Reference {
        file_name: "Inception.2010.mkv".to_owned(),
        name_query: SubdlQuery {
            title: Some("Inception".to_owned()),
            year: Some(2010),
            kind: Some(SubdlType::Movie),
            ..SubdlQuery::default()
        },
        tmdb_id: Some(27205),
        moviehash: None,
    };
    fake.answer(200, json!({ "total_pages": 0, "data": [] }));
    fake.answer(200, page_of(&[1], 1));
    let result = os.search_for(&by_id, Some(&reference), false, NOW).unwrap();
    assert_eq!(result.count, 1);
    assert_eq!(
        result.note.as_deref(),
        Some("No results for TMDB 27205; searched by name.")
    );
    assert_eq!(result.requests_used, 2);
    let calls = fake.calls();
    assert_eq!(calls[0].get("tmdb_id"), Some("27205"));
    assert_eq!(calls[1].get("tmdb_id"), None);
    assert_eq!(calls[1].get("query"), Some("inception"));
    assert_eq!(calls[1].get("year"), Some("2010"));
    assert_eq!(calls[1].get("languages"), Some("en"));
}

#[test]
fn a_season_search_marks_the_episodes() {
    let dir = TempDir::new("os-season");
    let (os, fake) = client(&dir, Some(KEY));
    fake.answer(
        200,
        json!({ "data": [
            { "attributes": { "language": "en", "release": "Show.S01E01.WEB",
                "feature_details": { "season_number": 1, "episode_number": 1 },
                "files": [{ "file_id": 1, "file_name": "a.srt" }] } },
            { "attributes": { "language": "en", "release": "Show.S01E02.WEB",
                "feature_details": { "season_number": 1, "episode_number": 2 },
                "files": [{ "file_id": 2, "file_name": "b.srt" }] } }
        ] }),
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
        name_query: query("Show", &[]),
        tmdb_id: None,
    };
    let show = SubdlQuery {
        tmdb_id: Some(1399),
        kind: Some(SubdlType::Tv),
        season: Some(1),
        ..SubdlQuery::default()
    };
    let result = os.search_for_season(&show, &season, false, NOW).unwrap();
    let call = &fake.calls()[0];
    assert_eq!(call.get("parent_tmdb_id"), Some("1399"));
    assert_eq!(call.get("season_number"), Some("1"));
    assert_eq!(call.get("episode_number"), None);
    let subtitles = &result.groups[0].subtitles;
    assert_eq!(subtitles[0].covers, ["/v/Show.S01E01.WEB.mkv"]);
    assert_eq!(subtitles[0].fits_paths, ["/v/Show.S01E01.WEB.mkv"]);
    assert_eq!(subtitles[1].covers, ["/v/Show.S01E02.mkv"]);
    assert!(subtitles[1].fits_paths.is_empty());
}

// --- Part B: account, download, quota (D187) ------------------------------------------------

/// SubDL is not asked when an OpenSubtitles file goes into the store.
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

/// The store of downloads (SubDL's, D72) in `dir`.
fn store(dir: &TempDir) -> muxo_core::subdl::Subdl {
    let secrets = Secrets::load_for("SubDL", Box::new(Keyring(Mutex::new(None))));
    muxo_core::subdl::Subdl::new(Arc::new(NoSubdl), None, secrets)
        .with_archives(dir.0.join("archives"))
}

const SRT: &[u8] = b"1\n00:00:01,000 --> 00:00:02,000\nHello\n";
const LINK: &str = "https://www.opensubtitles.com/download/ABC/subfile/Inception.en.srt";

fn download_answer(remaining: u32) -> serde_json::Value {
    json!({
        "link": LINK, "file_name": "Inception.en.srt", "requests": 3, "remaining": remaining,
        "message": "Your quota will be renewed in 23 hours", "reset_time": "23 hours",
        "reset_time_utc": "2026-12-11T20:00:00.000Z"
    })
}

#[test]
fn a_download_without_an_account_goes_into_the_store_once_an_hour() {
    let dir = TempDir::new("os-download");
    let (os, fake) = client(&dir, Some(KEY));
    let subdl = store(&dir);
    let url = "opensubtitles:101";
    fake.answer(200, download_answer(4));
    fake.file(200, SRT);

    let downloaded = subdl
        .download_with(url, None, || os.fetch_file(url))
        .unwrap();
    assert!(downloaded.downloaded);
    assert_eq!(downloaded.entries.len(), 1);
    assert_eq!(downloaded.entries[0].name, "Inception.en.srt");
    assert_eq!(downloaded.suggested.as_deref(), Some("Inception.en.srt"));

    let call = &fake.calls()[0];
    assert_eq!(call.path, "/download");
    assert_eq!(call.host, "api.opensubtitles.com");
    assert_eq!(call.body, Some(json!({ "file_id": 101 })));
    assert_eq!(call.token, None);
    assert_eq!(fake.fetched(), [LINK]);
    let quota = os.quota().unwrap();
    assert_eq!(quota.remaining, Some(4));
    assert_eq!(quota.reset_at.as_deref(), Some("2026-12-11T20:00:00.000Z"));
    assert_eq!(quota.username, None);
    // Without an account the quota is the last download's.
    assert_eq!(os.account().unwrap(), Some(quota));

    // Within the hour the stored file is taken again: no second download.
    let again = subdl
        .download_with(url, None, || os.fetch_file(url))
        .unwrap();
    assert!(!again.downloaded);
    assert_eq!(fake.calls().len(), 1);

    // It is exported like a SubDL subtitle, with its language as `pt` for `PT-BR`.
    let request = muxo_core::subdl::download::TakeRequest {
        path: dir.0.join("Inception.mkv").to_string_lossy().into_owned(),
        url: url.to_owned(),
        entry: "Inception.en.srt".to_owned(),
        language: Some("PT-BR".to_owned()),
        forced: false,
        hearing_impaired: false,
        mode: muxo_core::subdl::download::TakeMode::SaveOnly,
        target: None,
    };
    let target = dir.0.join("out.srt");
    let saved = subdl.export(&request, &target).unwrap();
    assert_eq!(fs::read(&target).unwrap(), SRT);
    assert_eq!(saved.language.as_deref(), Some("pt"));
}

#[test]
fn a_link_elsewhere_and_the_daily_limit_stop_the_download() {
    let dir = TempDir::new("os-download-refused");
    let (os, fake) = client(&dir, Some(KEY));
    fake.answer(
        200,
        json!({ "link": "https://evil.example/Inception.en.srt", "remaining": 3 }),
    );
    assert!(os.fetch_file("opensubtitles:5").is_err());
    assert!(fake.fetched().is_empty(), "a foreign link is not followed");

    fake.answer(
        406,
        json!({ "requests": 6, "remaining": 0, "message": "You have downloaded your allowed 5 subtitles for 24h",
            "reset_time": "5 hours and 3 minutes", "reset_time_utc": "2026-12-11T02:00:00.000Z" }),
    );
    let limit = os.fetch_file("opensubtitles:5").unwrap_err().to_string();
    assert!(limit.contains("download limit"), "{limit}");
    assert!(limit.contains("5 hours and 3 minutes"), "{limit}");
    assert!(limit.contains("With an account"), "{limit}");
    assert_eq!(os.quota().unwrap().remaining, Some(0));

    fake.answer(404, json!({}));
    assert!(
        os.fetch_file("opensubtitles:5")
            .unwrap_err()
            .to_string()
            .contains("no longer has")
    );
    assert!(os.fetch_file("/subtitle/1.zip").is_err());
}

#[test]
fn an_account_logs_in_and_downloads_with_its_token_and_host() {
    let dir = TempDir::new("os-login");
    let (os, fake) = client(&dir, Some(KEY));
    assert_eq!(os.login_status().state, KeyState::None);

    fake.answer(
        401,
        json!({ "message": "Error, invalid username/password" }),
    );
    let refused = os.set_login("me", "wrong").unwrap_err();
    assert!(
        refused
            .to_string()
            .contains("does not accept this user name")
    );
    assert_eq!(os.login_status().state, KeyState::None);
    assert!(os.set_login("  ", "x").is_err());

    fake.answer(
        200,
        json!({ "user": { "allowed_downloads": 20, "remaining_downloads": 18, "level": "Sub leecher", "vip": false },
            "base_url": "vip-api.opensubtitles.com", "token": "tok-1", "status": 200 }),
    );
    let status = os.set_login(" me ", "secret pass").unwrap();
    assert_eq!(status.state, KeyState::Saved);
    assert_eq!(status.username.as_deref(), Some("me"));
    let login = fake.calls().last().unwrap().clone();
    assert_eq!(login.path, "/login");
    assert_eq!(
        login.body,
        Some(json!({ "username": "me", "password": "secret pass" }))
    );
    assert!(!serde_json::to_string(&status).unwrap().contains("secret"));
    let quota = os.quota().unwrap();
    assert_eq!((quota.remaining, quota.allowed), (Some(18), Some(20)));
    assert_eq!(quota.username.as_deref(), Some("me"));

    // The download goes to the host the login named, with its token.
    fake.answer(200, download_answer(17));
    fake.file(200, SRT);
    os.fetch_file("opensubtitles:9").unwrap();
    let download = fake.calls().last().unwrap().clone();
    assert_eq!(download.host, "vip-api.opensubtitles.com");
    assert_eq!(download.token.as_deref(), Some("tok-1"));
    assert_eq!(os.quota().unwrap().allowed, Some(20));

    // A token that ran out: one new login, then the download again.
    fake.answer(401, json!({ "message": "invalid token" }));
    fake.answer(
        200,
        json!({ "user": { "allowed_downloads": 20 }, "base_url": "evil.example", "token": "tok-2" }),
    );
    fake.answer(200, download_answer(16));
    fake.file(200, SRT);
    os.fetch_file("opensubtitles:10").unwrap();
    let calls = fake.calls();
    let last = &calls[calls.len() - 1];
    assert_eq!(calls[calls.len() - 2].path, "/login");
    assert_eq!(last.token.as_deref(), Some("tok-2"));
    assert_eq!(
        last.host, "api.opensubtitles.com",
        "a foreign host is not taken"
    );

    // With an account the quota comes from /infos/user.
    fake.answer(
        200,
        json!({ "data": { "allowed_downloads": 20, "remaining_downloads": 15, "vip": true } }),
    );
    let account = os.account().unwrap().unwrap();
    assert_eq!((account.remaining, account.vip), (Some(15), true));
    let info = fake.calls().last().unwrap().clone();
    assert_eq!(info.path, "/infos/user");
    assert_eq!(info.token.as_deref(), Some("tok-2"));

    assert_eq!(os.remove_login().unwrap().state, KeyState::None);
    assert_eq!(os.quota(), None);
}
