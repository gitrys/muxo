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
use muxo_core::secrets::{KeyState, SecretStore, Secrets, StoreError};
use muxo_core::subdl::{
    CACHE_MAX_AGE_MS, Reference, Subdl, SubdlQuery, SubdlTransport, SubdlType, parse_search,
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
    (Subdl::new(transport, Some(db), secrets), fake)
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
        |_, _, _| {},
    );
    let key = |p: &Path| p.to_string_lossy().into_owned();
    (library, key(&film), key(&episode))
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
