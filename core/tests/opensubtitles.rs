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
use muxo_core::opensubtitles::{CACHE_MAX_AGE_MS, OpenSubtitles, OpenSubtitlesTransport};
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

/// One request as OpenSubtitles got it: path, parameters in their order, and the key header.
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
    answers: Mutex<VecDeque<Result<(u16, String), AppError>>>,
    calls: Mutex<Vec<Call>>,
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
}

impl OpenSubtitlesTransport for Fake {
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
        self.answers
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| panic!("no answer left for {path}"))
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
    (OpenSubtitles::new(transport, Some(db), secrets), fake)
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
        .search_for(&query("Inception", &["DE", "EN"]), None, None, false, NOW)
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
    };
    let result = os
        .search_for(
            &query("Inception", &["EN"]),
            Some(&reference),
            Some(HASH),
            false,
            NOW,
        )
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
    let result = os
        .search_for(&query("A", &[]), None, None, false, NOW)
        .unwrap();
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
    let partial = os
        .search_for(&query("B", &[]), None, None, false, NOW)
        .unwrap();
    assert_eq!(partial.count, 1);
    assert!(partial.partial.as_deref().unwrap().contains("Only 1 of 2"));
    // Not cached: the same search asks again.
    fake.answer(200, page_of(&[5], 1));
    os.search_for(&query("B", &[]), None, None, false, NOW)
        .unwrap();
    assert_eq!(fake.calls().len(), 6);
}

#[test]
fn the_cache_answers_until_refresh_expiry_or_a_new_key() {
    let dir = TempDir::new("os-cache");
    let (os, fake) = client(&dir, Some(KEY));
    fake.answer(200, page_of(&[1], 1));
    let first = os
        .search_for(&query("A", &["DE", "EN"]), None, None, false, NOW)
        .unwrap();
    assert_eq!(first.cached_at_ms, None);
    assert_eq!(first.requests_used, 1);

    // Same search, languages in another order: from the cache.
    let cached = os
        .search_for(&query("A", &["EN", "DE"]), None, None, false, NOW + 1000)
        .unwrap();
    assert_eq!(cached.cached_at_ms, Some(NOW));
    assert_eq!(cached.requests_used, 0);
    assert_eq!(fake.calls().len(), 1);
    assert_eq!(os.cache_size(), 1);

    // With the hash it is another search.
    fake.answer(200, page_of(&[1], 1));
    os.search_for(&query("A", &["DE", "EN"]), None, Some(HASH), false, NOW)
        .unwrap();
    assert_eq!(fake.calls().len(), 2);

    // Refresh asks again; so does a search older than a day.
    fake.answer(200, page_of(&[2], 1));
    os.search_for(&query("A", &["DE", "EN"]), None, None, true, NOW)
        .unwrap();
    fake.answer(200, page_of(&[2], 1));
    os.search_for(
        &query("A", &["DE", "EN"]),
        None,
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
        .search_for(&query("A", &[]), None, None, false, NOW)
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
        .search_for(&query("A", &[]), None, None, false, NOW)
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
    };
    fake.answer(200, json!({ "total_pages": 0, "data": [] }));
    fake.answer(200, page_of(&[1], 1));
    let result = os
        .search_for(&by_id, Some(&reference), None, false, NOW)
        .unwrap();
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
