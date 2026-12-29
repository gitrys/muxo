//! The Jimaku search and download (D195) with a stand-in Jimaku and keyring and a real SQLite
//! cache: entry search by TMDB id or title, the season's entry, files of an episode, Japanese
//! only, errors, the cache, the key and single files as ZIPs in the store of downloads; a 7z
//! archive repacked with the real 7-Zip (D197).

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::VecDeque;
use std::fs;
use std::io::{Cursor, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use muxo_core::AppError;
use muxo_core::db::Db;
use muxo_core::jimaku::{CACHE_MAX_AGE_MS, Jimaku, JimakuTransport};
use muxo_core::online::OnlineService;
use muxo_core::secrets::{KeyState, SecretStore, Secrets, StoreError};
use muxo_core::subdl::{
    ListedEpisode, OnlineSource, Reference, SeasonReference, SubdlQuery, SubdlType,
};
use muxo_core::tmdb::ApiKey;
use muxo_core::tools::SevenZipForDownloads;
use serde_json::json;

const KEY: &str = "secret-jimaku-key-123";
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
    /// Each download: the link and the key sent with it.
    downloads: Mutex<Vec<(String, Option<String>)>>,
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

impl JimakuTransport for Fake {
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

    fn download(&self, url: &str, key: Option<&ApiKey>) -> Result<(u16, Vec<u8>), AppError> {
        self.downloads
            .lock()
            .unwrap()
            .push((url.to_owned(), key.map(|k| k.as_str().to_owned())));
        Ok(self
            .files
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| panic!("no file left for {url}")))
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

fn client(dir: &TempDir, key: Option<&str>) -> (Jimaku, Arc<Fake>) {
    let fake = Arc::new(Fake::default());
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    let secrets = Secrets::load_for(
        "Jimaku",
        Box::new(Keyring(Mutex::new(key.map(str::to_owned)))),
    );
    let transport: Arc<dyn JimakuTransport> = fake.clone();
    (Jimaku::new(transport, Some(db), secrets), fake)
}

const FRIEREN: u32 = 209_867;

fn entries(items: &[(u32, &str, bool)]) -> serde_json::Value {
    let data: Vec<serde_json::Value> = items
        .iter()
        .map(|(id, name, movie)| {
            json!({ "id": id, "name": name, "english_name": name, "japanese_name": "葬送のフリーレン",
                "anilist_id": 154587, "tmdb_id": format!("tv:{FRIEREN}"),
                "flags": { "anime": true, "movie": movie, "adult": false, "external": false,
                    "unverified": false },
                "last_modified": "2024-03-01T00:00:00Z", "creator_id": 1 })
        })
        .collect();
    json!(data)
}

fn files(names: &[&str]) -> serde_json::Value {
    let data: Vec<serde_json::Value> = names
        .iter()
        .map(|name| {
            json!({ "name": name, "size": 1000, "last_modified": "2024-03-01T00:00:00Z",
                "url": format!("https://jimaku.cc/entry/1/download/{}", name.replace(' ', "%20")) })
        })
        .collect();
    json!(data)
}

fn frieren(season: Option<u32>, episode: Option<u32>, languages: &[&str]) -> SubdlQuery {
    SubdlQuery {
        tmdb_id: Some(FRIEREN),
        kind: Some(SubdlType::Tv),
        season,
        episode,
        languages: languages.iter().map(|l| (*l).to_owned()).collect(),
        ..SubdlQuery::default()
    }
}

#[test]
fn an_episode_is_found_by_tmdb_id_with_the_key_as_header() {
    let dir = TempDir::new("jk-search");
    let (jk, fake) = client(&dir, Some(KEY));
    fake.answer(200, entries(&[(7, "Frieren", false)]));
    fake.answer(
        200,
        files(&["[Sub] Frieren - 03 [1080p].ass", "Frieren.S01E03.WEB.srt"]),
    );
    let result = jk
        .search_for(&frieren(Some(1), Some(3), &["JA"]), None, false, NOW)
        .unwrap();
    assert_eq!(result.source, OnlineSource::Jimaku);
    assert_eq!(result.count, 2);
    assert_eq!(result.groups[0].code, "JA");
    assert_eq!(result.groups[0].subtitles[0].episode, Some(3));
    assert_eq!(result.titles[0].sd_id, 7);
    assert_eq!(result.titles[0].source, OnlineSource::Jimaku);

    let calls = fake.calls();
    assert!(calls.iter().all(|c| c.key == KEY));
    assert!(
        calls
            .iter()
            .all(|c| c.query.iter().all(|(_, v)| !v.contains(KEY))),
        "the key is never a parameter"
    );
    assert_eq!(calls[0].path, "/entries/search");
    assert_eq!(calls[0].get("tmdb_id"), Some("tv:209867"));
    assert_eq!(calls[0].get("anime"), Some("true"));
    assert_eq!(calls[1].path, "/entries/7/files");
    assert_eq!(calls[1].get("episode"), Some("3"));
}

#[test]
fn without_japanese_nothing_is_asked_and_the_note_says_why() {
    let dir = TempDir::new("jk-no-ja");
    let (jk, fake) = client(&dir, None);
    let result = jk
        .search_for(&frieren(Some(1), None, &["DE", "EN"]), None, false, NOW)
        .unwrap();
    assert_eq!(result.count, 0);
    assert!(result.note.unwrap().contains("Japanese"));
    assert!(fake.calls().is_empty(), "not even without a key");
}

#[test]
fn a_title_finds_the_seasons_entry() {
    let dir = TempDir::new("jk-title");
    let (jk, fake) = client(&dir, Some(KEY));
    let query = SubdlQuery {
        title: Some("Frieren".to_owned()),
        kind: Some(SubdlType::Tv),
        season: Some(2),
        languages: vec!["JA".to_owned()],
        ..SubdlQuery::default()
    };
    let reference = Reference {
        file_name: "Frieren.S02E01.mkv".to_owned(),
        name_query: SubdlQuery {
            title: Some("Frieren".to_owned()),
            ..SubdlQuery::default()
        },
        tmdb_id: None,
        moviehash: None,
    };
    fake.answer(
        200,
        entries(&[(7, "Frieren", false), (8, "Frieren Season 2", false)]),
    );
    fake.answer(200, files(&["Frieren S2 - 01.srt"]));
    let result = jk.search_for(&query, Some(&reference), false, NOW).unwrap();
    let calls = fake.calls();
    assert_eq!(calls[0].get("query"), Some("Frieren"));
    assert_eq!(calls[1].path, "/entries/8/files", "the entry of season 2");
    assert_eq!(result.titles[0].name, "Frieren Season 2");
    assert_eq!(result.groups[0].subtitles[0].season, Some(2));
}

/// D242: files of season 1 came up as season 2, when the entry or the file said otherwise.
#[test]
fn files_of_another_season_do_not_come_up() {
    let dir = TempDir::new("jk-other-season");
    let (jk, fake) = client(&dir, Some(KEY));
    // One entry for all seasons: the files say which.
    fake.answer(200, entries(&[(7, "Frieren", false)]));
    fake.answer(
        200,
        files(&[
            "Frieren.S01E01.WEB.srt",
            "Frieren.S02E01.WEB.srt",
            "[Sub] Frieren - 01.ass",
        ]),
    );
    let result = jk
        .search_for(&frieren(Some(2), Some(1), &["JA"]), None, false, NOW)
        .unwrap();
    assert_eq!(result.count, 1);
    assert_eq!(
        result.groups[0].subtitles[0].release_name,
        "Frieren.S02E01.WEB"
    );

    // Nothing says season 2: no file is passed off as one, and the note says what to do.
    fake.answer(200, entries(&[(7, "Frieren", false)]));
    fake.answer(200, files(&["[Sub] Frieren - 01.ass"]));
    let result = jk
        .search_for(&frieren(Some(2), None, &["JA"]), None, false, NOW)
        .unwrap();
    assert_eq!(result.count, 0);
    assert!(result.note.unwrap().contains("which title is season 2"));
    assert_eq!((result.titles.len(), result.pages_loaded), (1, 0));

    // The user chose the entry: its files are the season's.
    fake.answer(200, files(&["[Sub] Frieren - 01.ass"]));
    let chosen = SubdlQuery {
        tmdb_id: None,
        sd_id: Some(7),
        ..frieren(Some(2), None, &["JA"])
    };
    let result = jk.search_for(&chosen, None, false, NOW).unwrap();
    assert_eq!(result.groups[0].subtitles[0].season, Some(2));
}

/// D242: the entry of season 2 listed first is not taken for season 1.
#[test]
fn season_1_takes_the_entry_that_names_no_other_season() {
    let dir = TempDir::new("jk-first-season");
    let (jk, fake) = client(&dir, Some(KEY));
    fake.answer(
        200,
        entries(&[(8, "Frieren 2nd Season", false), (7, "Frieren", false)]),
    );
    fake.answer(200, files(&["Frieren - 01.srt"]));
    let result = jk
        .search_for(&frieren(Some(1), None, &["JA"]), None, false, NOW)
        .unwrap();
    assert_eq!(fake.calls()[1].path, "/entries/7/files");
    assert_eq!(result.groups[0].subtitles[0].season, Some(1));
}

#[test]
fn a_chosen_entry_lists_its_files_directly() {
    let dir = TempDir::new("jk-chosen");
    let (jk, fake) = client(&dir, Some(KEY));
    fake.answer(200, files(&["Your Name.srt"]));
    let query = SubdlQuery {
        sd_id: Some(42),
        kind: Some(SubdlType::Movie),
        languages: vec!["JA".to_owned()],
        ..SubdlQuery::default()
    };
    let result = jk.search_for(&query, None, false, NOW).unwrap();
    assert_eq!(result.count, 1);
    let subtitle = &result.groups[0].subtitles[0];
    assert_eq!(subtitle.season, None);
    assert!(!subtitle.full_season);
    assert_eq!(fake.calls().len(), 1);
    assert_eq!(fake.calls()[0].path, "/entries/42/files");
}

#[test]
fn the_cache_answers_until_refresh_expiry_or_a_new_key() {
    let dir = TempDir::new("jk-cache");
    let (jk, fake) = client(&dir, Some(KEY));
    let query = frieren(Some(1), Some(3), &["JA"]);
    fake.answer(200, entries(&[(7, "Frieren", false)]));
    fake.answer(200, files(&["Frieren - 03.srt"]));
    jk.search_for(&query, None, false, NOW).unwrap();
    let cached = jk.search_for(&query, None, false, NOW + 1000).unwrap();
    assert_eq!(cached.cached_at_ms, Some(NOW));
    assert_eq!(fake.calls().len(), 2);

    fake.answer(200, entries(&[(7, "Frieren", false)]));
    fake.answer(200, files(&["Frieren - 03.srt"]));
    let fresh = jk.search_for(&query, None, true, NOW + 2000).unwrap();
    assert_eq!(fresh.cached_at_ms, None);
    fake.answer(200, entries(&[(7, "Frieren", false)]));
    fake.answer(200, files(&["Frieren - 03.srt"]));
    jk.search_for(&query, None, false, NOW + 2000 + CACHE_MAX_AGE_MS)
        .unwrap();
    assert_eq!(fake.calls().len(), 6);

    assert_eq!(jk.cache_size(), 1);
    jk.remove_key().unwrap();
    assert_eq!(jk.cache_size(), 0);
}

#[test]
fn the_key_is_checked_kept_and_removed() {
    let dir = TempDir::new("jk-key");
    let (jk, fake) = client(&dir, None);
    assert_eq!(jk.status().state, KeyState::None);
    assert!(
        jk.search_for(&frieren(None, None, &["JA"]), None, false, NOW)
            .is_err()
    );
    fake.answer(401, json!({ "error": "unauthorized" }));
    assert!(
        jk.set_key("wrong")
            .unwrap_err()
            .to_string()
            .contains("does not accept")
    );
    assert!(jk.set_key("with space").is_err());
    fake.answer(200, entries(&[(7, "Frieren", false)]));
    assert_eq!(
        jk.set_key(&format!(" {KEY} ")).unwrap().state,
        KeyState::Saved
    );
    let calls = fake.calls();
    assert_eq!(calls.last().unwrap().key, KEY);
    assert_eq!(calls.last().unwrap().get("query"), Some("frieren"));
    assert_eq!(jk.remove_key().unwrap().state, KeyState::None);
}

#[test]
fn a_rejected_key_and_the_rate_limit_say_so() {
    let dir = TempDir::new("jk-errors");
    let (jk, fake) = client(&dir, Some(KEY));
    fake.answer(401, json!({ "error": "unauthorized" }));
    let rejected = jk
        .search_for(&frieren(None, None, &["JA"]), None, false, NOW)
        .unwrap_err()
        .to_string();
    assert!(rejected.contains("Settings › Jimaku"), "{rejected}");
    fake.answer(429, json!({ "error": "rate limited" }));
    let limit = jk
        .search_for(&frieren(None, None, &["JA"]), None, true, NOW)
        .unwrap_err()
        .to_string();
    assert!(limit.contains("too many"), "{limit}");
}

#[test]
fn a_season_search_marks_the_episodes() {
    let dir = TempDir::new("jk-season");
    let (jk, fake) = client(&dir, Some(KEY));
    let season = SeasonReference {
        season: 1,
        episodes: vec![
            ListedEpisode {
                path: "/v/Frieren.S01E01.mkv".to_owned(),
                file_name: "Frieren.S01E01.mkv".to_owned(),
                episode: 1,
                last_episode: None,
            },
            ListedEpisode {
                path: "/v/Frieren.S01E02.mkv".to_owned(),
                file_name: "Frieren.S01E02.mkv".to_owned(),
                episode: 2,
                last_episode: None,
            },
        ],
        name_query: SubdlQuery {
            title: Some("Frieren".to_owned()),
            ..SubdlQuery::default()
        },
        tmdb_id: Some(FRIEREN),
    };
    fake.answer(200, entries(&[(7, "Frieren", false)]));
    fake.answer(
        200,
        files(&["Frieren - 01.ass", "Frieren - 02.ass", "Frieren BD.zip"]),
    );
    let result = jk
        .search_for_season(&frieren(Some(1), None, &["JA"]), &season, false, NOW)
        .unwrap();
    assert_eq!(fake.calls()[1].get("episode"), None, "the whole entry");
    let subtitles = &result.groups[0].subtitles;
    let covers: Vec<Vec<String>> = subtitles.iter().map(|s| s.covers.clone()).collect();
    assert!(covers.contains(&vec!["/v/Frieren.S01E01.mkv".to_owned()]));
    assert!(covers.contains(&vec!["/v/Frieren.S01E02.mkv".to_owned()]));
    assert!(
        covers.contains(&vec![
            "/v/Frieren.S01E01.mkv".to_owned(),
            "/v/Frieren.S01E02.mkv".to_owned()
        ]),
        "an archive covers the season"
    );
}

// --- Download --------------------------------------------------------------------------------

/// SubDL is not asked when a Jimaku file goes into the store.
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

const SRT: &[u8] = b"1\n00:00:01,000 --> 00:00:02,000\nKonnichiwa\n";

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
fn a_single_file_goes_into_the_store_as_a_zip_without_the_key() {
    let dir = TempDir::new("jk-download");
    let (jk, fake) = client(&dir, Some(KEY));
    let subdl = store(&dir);
    let url = "https://jimaku.cc/entry/1/download/Frieren%20-%2003.ja.srt";
    fake.file(200, SRT.to_vec());
    let downloaded = subdl
        .download_with(url, None, || {
            jk.fetch_file(url, &SevenZipForDownloads::Missing)
        })
        .unwrap();
    assert!(downloaded.downloaded);
    assert_eq!(downloaded.entries.len(), 1);
    assert_eq!(downloaded.entries[0].name, "Frieren - 03.ja.srt");
    assert_eq!(
        fake.downloads.lock().unwrap().clone(),
        [(url.to_owned(), None)],
        "a public file goes without the key"
    );
    let again = subdl
        .download_with(url, None, || {
            jk.fetch_file(url, &SevenZipForDownloads::Missing)
        })
        .unwrap();
    assert!(!again.downloaded);

    let request = muxo_core::subdl::download::TakeRequest {
        path: dir
            .0
            .join("Frieren.S01E03.mkv")
            .to_string_lossy()
            .into_owned(),
        url: url.to_owned(),
        entry: "Frieren - 03.ja.srt".to_owned(),
        language: Some("JA".to_owned()),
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
fn a_zip_is_taken_as_it_is_and_the_key_goes_only_when_asked_for() {
    let dir = TempDir::new("jk-download-zip");
    let (jk, fake) = client(&dir, Some(KEY));
    let url = "https://jimaku.cc/entry/1/download/Frieren%20BD.zip";
    let zip = zip_of(&[("Frieren - 01.ass", SRT), ("Frieren - 02.ass", SRT)]);
    fake.file(401, Vec::new());
    fake.file(200, zip.clone());
    assert_eq!(
        jk.fetch_file(url, &SevenZipForDownloads::Missing).unwrap(),
        zip
    );
    assert_eq!(
        fake.downloads.lock().unwrap().clone(),
        [
            (url.to_owned(), None),
            (url.to_owned(), Some(KEY.to_owned()))
        ]
    );
}

#[test]
fn a_failed_or_strange_download_says_why() {
    let dir = TempDir::new("jk-download-errors");
    let (jk, fake) = client(&dir, Some(KEY));
    let srt = "https://jimaku.cc/entry/1/download/a.srt";
    fake.file(404, Vec::new());
    assert!(
        jk.fetch_file(srt, &SevenZipForDownloads::Missing)
            .unwrap_err()
            .to_string()
            .contains("no longer has")
    );
    fake.file(200, b"<!DOCTYPE html><html></html>".to_vec());
    assert!(
        jk.fetch_file(srt, &SevenZipForDownloads::Missing)
            .unwrap_err()
            .to_string()
            .contains("a page")
    );
    fake.file(200, b"not a zip".to_vec());
    assert!(
        jk.fetch_file(
            "https://jimaku.cc/entry/1/download/a.zip",
            &SevenZipForDownloads::Missing
        )
        .unwrap_err()
        .to_string()
        .contains("no ZIP")
    );
    let rar = jk
        .fetch_file(
            "https://jimaku.cc/entry/1/download/a.rar",
            &SevenZipForDownloads::Missing,
        )
        .unwrap_err()
        .to_string();
    assert!(
        rar.contains("7-Zip") && rar.contains("Settings › Tools"),
        "{rar}"
    );
    assert!(
        jk.fetch_file("https://example.com/a.srt", &SevenZipForDownloads::Missing)
            .is_err()
    );
    assert!(
        jk.fetch_file(
            "https://jimaku.cc/entry/1/download/a.exe",
            &SevenZipForDownloads::Missing
        )
        .is_err()
    );
    assert_eq!(
        fake.downloads.lock().unwrap().len(),
        3,
        "nothing asked for the rest"
    );
}

/// 7-Zip as Muxo finds it; this test needs it, as the folder tests do (D61).
fn seven_zip() -> PathBuf {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    muxo_core::tools::ToolLocator::new(vec![root])
        .seven_zip()
        .map(|(path, _)| path)
        .unwrap_or_else(|| {
            panic!(
                "This test needs 7-Zip: install it (Windows: 7-zip.org; Debian/Ubuntu: apt install 7zip) \
                 or set MUXO_7ZIP."
            )
        })
}

#[test]
fn a_7z_archive_is_repacked_with_7_zip_into_a_zip_of_its_subtitles() {
    let exe = seven_zip();
    let ready = SevenZipForDownloads::Ready(exe.clone());
    let dir = TempDir::new("jk-7z");
    let src = dir.0.join("src");
    fs::create_dir_all(src.join("Season 1")).unwrap();
    fs::write(
        src.join("Season 1/Frieren - 01.ja.srt"),
        b"1\n00:00:01,000 --> 00:00:02,000\nA\n",
    )
    .unwrap();
    fs::write(src.join("Season 1/Frieren - 02.ja.ass"), b"[Script Info]\n").unwrap();
    fs::write(src.join("readme.txt"), b"not a subtitle").unwrap();
    let archive = dir.0.join("subs.7z");
    let out = muxo_core::platform::run(
        &exe,
        [
            std::ffi::OsStr::new("a"),
            std::ffi::OsStr::new("-bso0"),
            std::ffi::OsStr::new("-bsp0"),
            archive.as_os_str(),
            src.join("*").as_os_str(),
        ],
        std::time::Duration::from_secs(60),
    )
    .unwrap();
    assert_eq!(out.exit_code, Some(0), "{}", out.messages());
    let bytes = fs::read(&archive).unwrap();

    let (jk, fake) = client(&dir, None);
    let url = "https://jimaku.cc/entry/1/download/subs.7z";
    fake.file(200, bytes.clone());
    let zip = jk.fetch_file(url, &ready).unwrap();
    let mut read = zip::ZipArchive::new(Cursor::new(zip)).unwrap();
    let mut names: Vec<String> = (0..read.len())
        .map(|i| read.by_index(i).unwrap().name().unwrap().to_string())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "Season 1/Frieren - 01.ja.srt",
            "Season 1/Frieren - 02.ja.ass"
        ]
    );
    let mut text = String::new();
    std::io::Read::read_to_string(
        &mut read.by_name("Season 1/Frieren - 02.ja.ass").unwrap(),
        &mut text,
    )
    .unwrap();
    assert_eq!(text, "[Script Info]\n");

    // An archive with no subtitle says so; a broken one fails, not an empty ZIP.
    let only_text = dir.0.join("text.7z");
    let out = muxo_core::platform::run(
        &exe,
        [
            std::ffi::OsStr::new("a"),
            std::ffi::OsStr::new("-bso0"),
            std::ffi::OsStr::new("-bsp0"),
            only_text.as_os_str(),
            src.join("readme.txt").as_os_str(),
        ],
        std::time::Duration::from_secs(60),
    )
    .unwrap();
    assert_eq!(out.exit_code, Some(0), "{}", out.messages());
    fake.file(200, fs::read(&only_text).unwrap());
    let none = jk.fetch_file(url, &ready).unwrap_err().to_string();
    assert!(none.contains("no subtitle"), "{none}");
    fake.file(200, b"not an archive".to_vec());
    assert!(jk.fetch_file(url, &ready).is_err());

    // More subtitles than Muxo takes from one archive: refused before any is read (D204).
    let many = dir.0.join("many");
    fs::create_dir_all(&many).unwrap();
    for i in 0..=muxo_core::jimaku::download::MAX_ARCHIVE_SUBTITLES {
        fs::write(many.join(format!("{i:04}.srt")), b"1\n").unwrap();
    }
    let crowded = dir.0.join("many.7z");
    let out = muxo_core::platform::run(
        &exe,
        [
            std::ffi::OsStr::new("a"),
            std::ffi::OsStr::new("-bso0"),
            std::ffi::OsStr::new("-bsp0"),
            crowded.as_os_str(),
            many.join("*").as_os_str(),
        ],
        std::time::Duration::from_secs(60),
    )
    .unwrap();
    assert_eq!(out.exit_code, Some(0), "{}", out.messages());
    fake.file(200, fs::read(&crowded).unwrap());
    let started = std::time::Instant::now();
    let refused = jk.fetch_file(url, &ready).unwrap_err().to_string();
    assert!(
        refused.contains("501 subtitles") && refused.contains("jimaku.cc"),
        "{refused}"
    );
    assert!(started.elapsed() < std::time::Duration::from_secs(20));

    // A 7-Zip too old for archives from others is not started at all (D204).
    fake.file(200, bytes);
    let old = jk
        .fetch_file(url, &SevenZipForDownloads::TooOld(Some("16.02".into())))
        .unwrap_err()
        .to_string();
    assert!(
        old.contains("too old") && old.contains("Settings › Tools"),
        "{old}"
    );
}
