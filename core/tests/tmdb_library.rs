//! TMDB in the file list (MVP 6a, D29): what is looked up, which original language wins, the
//! answers across a restart, and the `tmdb-lookup` job with a stand-in TMDB and keyring.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::db::Db;
use muxo_core::jobs::{JobManager, JobState};
use muxo_core::language::LanguageTag;
use muxo_core::library::{self, FileStatus, Library};
use muxo_core::secrets::{SecretStore, Secrets, StoreError};
use muxo_core::tmdb::{
    self, ApiKey, Query, Target, Tmdb, TmdbFound, TmdbLookupKind, TmdbMatch, TmdbTransport,
    TmdbType,
};
use muxo_core::{AppError, mkvmerge, platform};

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

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fixture(relative: &str) -> PathBuf {
    repo_root().join("tests").join("fixtures").join(relative)
}

/// `dir/media/Inception (2010).mkv` (the German test movie) and two episodes of "Test Show".
fn media(dir: &Path) -> (PathBuf, [PathBuf; 2]) {
    let folder = dir.join("media");
    let season = folder.join("Season 01");
    fs::create_dir_all(&season).unwrap();
    let film = folder.join("Inception (2010).mkv");
    fs::copy(fixture("movies/test-de-movie.mkv"), &film).unwrap();
    let episodes = [
        "Test Show - S01E01 - Pilot.mkv",
        "Test Show - S01E02 - Second Episode.mkv",
    ]
    .map(|name| {
        let target = season.join(name);
        fs::copy(
            fixture(&format!("edge/series/Test Show/Season 01/{name}")),
            &target,
        )
        .unwrap();
        target
    });
    (film, episodes)
}

fn key(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn open(dir: &Path) -> Arc<Db> {
    Arc::new(Db::open_in(&dir.join("data")).unwrap())
}

fn analysed_library(dir: &Path, files: &[PathBuf]) -> Arc<Mutex<Library>> {
    let (library, _) = Library::load(open(dir)).unwrap();
    let library = Arc::new(Mutex::new(library));
    let added = library::lock(&library).add_pending(files.to_vec());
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
    library
}

fn found(language: &str) -> TmdbFound {
    TmdbFound {
        found: Some(TmdbMatch {
            id: 1,
            kind: TmdbType::Movie,
            title: "Inception".to_owned(),
            year: Some(2010),
            original_language: LanguageTag::parse(language),
            uncertain: false,
            original_title: None,
            local_title: None,
        }),
        at_ms: 0,
        by_hand: false,
    }
}

fn original_of(library: &Library, path: &Path) -> (Option<String>, String) {
    let file = library
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == key(path))
        .unwrap();
    let FileStatus::Ready { proposal, .. } = file.status else {
        panic!("not analysed: {:?}", file.status);
    };
    (
        proposal.original_language.map(|l| l.to_string()),
        proposal.original_language_reason,
    )
}

#[test]
fn films_and_series_are_looked_up_once_unless_set_by_hand() {
    let dir = TempDir::new("tmdb-targets");
    let (film, episodes) = media(&dir.0);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library.add_pending(vec![film.clone(), episodes[0].clone(), episodes[1].clone()]);

    let targets = library.tmdb_targets();
    assert_eq!(
        targets,
        [
            (
                Target::File(key(&film)),
                Query {
                    title: "Inception".to_owned(),
                    year: Some(2010),
                    series: false
                }
            ),
            (
                Target::Series("test show".to_owned()),
                Query {
                    title: "Test Show".to_owned(),
                    year: None,
                    series: true
                }
            ),
        ]
    );

    // Set by hand: nothing to look up for it.
    library
        .set_original_language(&[key(&film)], LanguageTag::parse("en"))
        .unwrap();
    library
        .set_series_language("test show", LanguageTag::parse("en"))
        .unwrap();
    assert!(library.tmdb_targets().is_empty());
}

#[test]
fn tmdb_wins_over_the_file_flag_and_loses_to_a_language_set_by_hand() {
    let dir = TempDir::new("tmdb-precedence");
    let (film, episodes) = media(&dir.0);
    let library = analysed_library(&dir.0, &[film.clone(), episodes[0].clone()]);
    let mut library = Arc::try_unwrap(library).ok().unwrap().into_inner().unwrap();
    let flag = original_of(&library, &film);

    assert!(library.set_tmdb(&Target::File(key(&film)), found("fr")));
    assert_eq!(
        original_of(&library, &film),
        (Some("fr".to_owned()), "TMDB: Inception (2010)".to_owned())
    );
    assert_ne!(
        original_of(&library, &film),
        flag,
        "TMDB wins over the flag"
    );

    library
        .set_original_language(&[key(&film)], LanguageTag::parse("ja"))
        .unwrap();
    assert_eq!(original_of(&library, &film).0.as_deref(), Some("ja"));

    // A series answer applies to its episodes.
    assert!(library.set_tmdb(&Target::Series("test show".to_owned()), found("ko")));
    assert_eq!(original_of(&library, &episodes[0]).0.as_deref(), Some("ko"));
    // "Nothing found" leaves the file's flag in charge.
    let none = TmdbFound {
        found: None,
        at_ms: 0,
        by_hand: false,
    };
    library.set_original_language(&[key(&film)], None).unwrap();
    library.set_tmdb(&Target::File(key(&film)), none);
    assert_eq!(original_of(&library, &film), flag);
}

#[test]
fn tmdb_answers_survive_a_restart() {
    let dir = TempDir::new("tmdb-restart");
    let (film, episodes) = media(&dir.0);
    let library = analysed_library(&dir.0, &[film.clone(), episodes[0].clone()]);
    {
        let mut library = library::lock(&library);
        library.set_tmdb(&Target::File(key(&film)), found("fr"));
        library.set_tmdb(&Target::Series("test show".to_owned()), found("ko"));
    }
    drop(library);

    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert!(library.tmdb_targets().is_empty(), "nothing to ask again");
    assert_eq!(original_of(&library, &film).0.as_deref(), Some("fr"));
    assert_eq!(original_of(&library, &episodes[0]).0.as_deref(), Some("ko"));
    // A later episode of the series gets the series' answer at once.
    library.add_pending(vec![episodes[1].clone()]);
    let later = library
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == key(&episodes[1]))
        .unwrap();
    assert_eq!(later.series_tmdb, Some(found("ko")));
}

fn uncertain(language: &str) -> TmdbFound {
    let mut answer = found(language);
    if let Some(m) = answer.found.as_mut() {
        m.uncertain = true;
    }
    answer
}

fn tmdb_uncertain(library: &Library, path: &Path) -> bool {
    library
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == key(path))
        .unwrap()
        .facts
        .tmdb_uncertain
}

#[test]
fn a_confirmed_match_is_no_longer_uncertain_until_looked_up_again() {
    let dir = TempDir::new("tmdb-confirm");
    let (film, episodes) = media(&dir.0);
    let library = analysed_library(
        &dir.0,
        &[film.clone(), episodes[0].clone(), episodes[1].clone()],
    );
    {
        let mut library = library::lock(&library);
        library.set_tmdb(&Target::File(key(&film)), uncertain("fr"));
        library.set_tmdb(&Target::Series("test show".to_owned()), uncertain("ko"));
        assert!(tmdb_uncertain(&library, &film));
        assert!(tmdb_uncertain(&library, &episodes[1]));
        assert_eq!(
            original_of(&library, &film).1,
            "TMDB, uncertain match: Inception (2010)"
        );

        // An unknown path changes nothing.
        assert!(
            library
                .confirm_tmdb(&[key(&film), "not listed".to_owned()])
                .is_err()
        );
        assert!(tmdb_uncertain(&library, &film));

        // One episode confirms the series, for all its episodes.
        library
            .confirm_tmdb(&[key(&film), key(&episodes[0])])
            .unwrap();
        assert!(!tmdb_uncertain(&library, &film));
        assert!(!tmdb_uncertain(&library, &episodes[1]));
        assert_eq!(
            original_of(&library, &film),
            (Some("fr".to_owned()), "TMDB: Inception (2010)".to_owned())
        );
        // A later automatic answer does not replace the confirmed match.
        assert!(!library.set_tmdb(&Target::File(key(&film)), uncertain("de")));
    }
    drop(library);

    // The confirmation survives a restart.
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert!(!tmdb_uncertain(&library, &film));
    assert!(!tmdb_uncertain(&library, &episodes[0]));

    // "Look up again" drops it: the next automatic answer counts again.
    library.clear_tmdb(&Target::File(key(&film)));
    assert!(library.set_tmdb(&Target::File(key(&film)), uncertain("fr")));
    assert!(tmdb_uncertain(&library, &film));
}

/// Answers TMDB requests from a list; remembers the paths and queries.
#[derive(Default)]
struct Fake {
    answers: Mutex<VecDeque<String>>,
    paths: Mutex<Vec<String>>,
    asked: Mutex<Vec<Vec<(String, String)>>>,
}

impl TmdbTransport for Fake {
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        _: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        self.paths.lock().unwrap().push(path.to_owned());
        self.asked.lock().unwrap().push(
            query
                .iter()
                .map(|(k, v)| ((*k).to_owned(), v.clone()))
                .collect(),
        );
        let answer = self.answers.lock().unwrap().pop_front().unwrap_or_default();
        Ok((200, answer))
    }
}

struct Keyring(Option<String>);

impl SecretStore for Keyring {
    fn get(&self) -> Result<Option<String>, StoreError> {
        Ok(self.0.clone())
    }
    fn set(&self, _: &str) -> Result<(), StoreError> {
        Ok(())
    }
    fn delete(&self) -> Result<(), StoreError> {
        Ok(())
    }
}

#[test]
fn the_job_looks_up_films_and_series_and_sends_no_paths() {
    let dir = TempDir::new("tmdb-job");
    let (film, episodes) = media(&dir.0);
    let db = open(&dir.0);
    let (library, _) = Library::load(Arc::clone(&db)).unwrap();
    let library = Arc::new(Mutex::new(library));
    library::lock(&library).add_pending(vec![
        film.clone(),
        episodes[0].clone(),
        episodes[1].clone(),
    ]);

    let fake = Arc::new(Fake::default());
    fake.answers.lock().unwrap().extend([
        r#"{"results":[{"id":27205,"title":"Inception","release_date":"2010-07-15","original_language":"en"}]}"#.to_owned(),
        r#"{"results":[{"id":9,"name":"Test Show","first_air_date":"2020-01-01","original_language":"ja"}]}"#.to_owned(),
        // The titles for the file names (D127), in German as Settings › File names says.
        r#"{"id":27205,"title":"Inception","original_title":"Inception","release_date":"2010-07-15","original_language":"en"}"#.to_owned(),
        r#"{"id":9,"name":"Die Testserie","original_name":"Tesuto","first_air_date":"2020-01-01","original_language":"ja"}"#.to_owned(),
    ]);
    let tmdb_client = Arc::new(Tmdb::new(fake.clone(), Some(Arc::clone(&db))));

    // Without a key nothing is queued.
    let no_key = Secrets::load(Box::new(Keyring(None)));
    let kind = TmdbLookupKind::new(
        Arc::clone(&library),
        Arc::clone(&tmdb_client),
        Arc::new(Secrets::load(Box::new(Keyring(Some(
            "0123456789abcdef".to_owned(),
        ))))),
        Arc::new(|_| {}),
    );
    let jobs = JobManager::start(db, vec![Arc::new(kind)], |_| {}).unwrap();
    assert_eq!(
        tmdb::enqueue_lookup(&jobs, &library::lock(&library), &no_key).unwrap(),
        None
    );

    let with_key = Secrets::load(Box::new(Keyring(Some("0123456789abcdef".to_owned()))));
    let id = tmdb::enqueue_lookup(&jobs, &library::lock(&library), &with_key)
        .unwrap()
        .unwrap();
    let start = Instant::now();
    let job = loop {
        let job = jobs
            .snapshot()
            .unwrap()
            .jobs
            .into_iter()
            .find(|j| j.id == id)
            .unwrap();
        if !matches!(job.state, JobState::Queued | JobState::Running) {
            break job;
        }
        assert!(start.elapsed() < Duration::from_secs(30));
        std::thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(job.state, JobState::Succeeded, "{job:?}");

    let files = library::lock(&library).snapshot().files;
    let film_file = files.iter().find(|f| f.path == key(&film)).unwrap();
    assert_eq!(
        film_file.tmdb.as_ref().unwrap().found.as_ref().unwrap().id,
        27205
    );
    for episode in &episodes {
        let file = files.iter().find(|f| f.path == key(episode)).unwrap();
        assert_eq!(
            file.series_tmdb
                .as_ref()
                .unwrap()
                .found
                .as_ref()
                .unwrap()
                .id,
            9
        );
    }

    // The German titles were asked for and kept on the matches (D127).
    let series_match = files
        .iter()
        .find(|f| f.path == key(&episodes[0]))
        .and_then(|f| f.series_tmdb.as_ref()?.found.clone())
        .unwrap();
    assert_eq!(series_match.original_title.as_deref(), Some("Tesuto"));
    let local = series_match.local_title.unwrap();
    assert_eq!(
        (local.language.as_str(), local.title.as_str()),
        ("de-DE", "Die Testserie")
    );
    let film_match = film_file.tmdb.as_ref().unwrap().found.clone().unwrap();
    assert_eq!(film_match.original_title.as_deref(), Some("Inception"));
    assert_eq!(
        film_match.local_title.map(|l| l.title),
        Some("Inception".to_owned())
    );

    // Two searches, one per film and one for the series, then one title request each; only
    // titles, years and the language were sent.
    let paths = fake.paths.lock().unwrap().clone();
    assert_eq!(paths[2..], ["/movie/27205", "/tv/9"]);
    let asked = fake.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 4);
    for query in &asked[2..] {
        assert_eq!(query, &[("language".to_owned(), "de-DE".to_owned())]);
    }
    // A second time the titles come from the cache.
    let key_value = ApiKey::new("0123456789abcdef").unwrap();
    let cached = tmdb_client
        .titles(&key_value, TmdbType::Tv, 9, Some("de-DE"), tmdb::now_ms())
        .unwrap();
    assert_eq!(cached.title, "Die Testserie");
    assert_eq!(fake.asked.lock().unwrap().len(), 4);
    let folder = dir.0.file_name().unwrap().to_string_lossy().into_owned();
    for query in &asked {
        for (_, value) in query {
            assert!(!value.contains('/') && !value.contains('\\'), "{value}");
            assert!(
                !value.contains(&folder) && !value.contains("media"),
                "{value}"
            );
        }
    }
    jobs.shutdown();
}

fn chosen(language: &str) -> TmdbFound {
    TmdbFound {
        by_hand: true,
        ..found(language)
    }
}

#[test]
fn the_target_and_the_search_come_from_the_listed_file() {
    let dir = TempDir::new("tmdb-target-of");
    let (film, episodes) = media(&dir.0);
    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    library.add_pending(vec![film.clone(), episodes[0].clone()]);

    assert_eq!(
        library.tmdb_target_of(&key(&film)).unwrap(),
        Target::File(key(&film))
    );
    assert_eq!(
        library.tmdb_target_of(&key(&episodes[0])).unwrap(),
        Target::Series("test show".to_owned())
    );
    assert!(matches!(
        library.tmdb_target_of("not/listed.mkv"),
        Err(AppError::InvalidState(_))
    ));
    assert_eq!(
        library.tmdb_query_of(&key(&film)).unwrap(),
        Query {
            title: "Inception".to_owned(),
            year: Some(2010),
            series: false
        }
    );
    assert!(library.tmdb_query_of(&key(&episodes[0])).unwrap().series);
}

#[test]
fn a_choice_by_hand_stays_until_looked_up_again() {
    let dir = TempDir::new("tmdb-by-hand");
    let (film, episodes) = media(&dir.0);
    let library = analysed_library(
        &dir.0,
        &[film.clone(), episodes[0].clone(), episodes[1].clone()],
    );
    {
        let mut library = library::lock(&library);
        let series = Target::Series("test show".to_owned());
        assert!(library.set_tmdb(&series, chosen("ko")));
        // An automatic answer that arrives later leaves the choice alone.
        assert!(!library.set_tmdb(&series, found("en")));
        for episode in &episodes {
            assert_eq!(original_of(&library, episode).0.as_deref(), Some("ko"));
        }
        // "Not on TMDB", chosen by hand, is a choice too.
        let none = TmdbFound {
            found: None,
            at_ms: 0,
            by_hand: true,
        };
        assert!(library.set_tmdb(&Target::File(key(&film)), none));
        assert!(library.tmdb_targets().is_empty());
    }
    drop(library);

    let (mut library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(original_of(&library, &episodes[0]).0.as_deref(), Some("ko"));
    let series = library
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == key(&episodes[0]))
        .unwrap()
        .series_tmdb
        .unwrap();
    assert!(series.by_hand, "the choice survives a restart");

    // "Look up again" drops the answer: the series is a target again.
    library.clear_tmdb(&Target::Series("test show".to_owned()));
    assert_eq!(library.tmdb_targets().len(), 1);
    let episode = library
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == key(&episodes[0]))
        .unwrap();
    assert_eq!(episode.series_tmdb, None);
    drop(library);
    let (library, _) = Library::load(open(&dir.0)).unwrap();
    assert_eq!(
        library.tmdb_targets().len(),
        1,
        "dropped in the database too"
    );
}

// --- Ties go to TMDB's first: older answers are looked up again (D29, addendum on ties) ----------

fn tmdb_of(library: &Library, path: &Path) -> Option<TmdbFound> {
    let file = library
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == key(path))
        .unwrap();
    if file.series.is_some() {
        file.series_tmdb
    } else {
        file.tmdb
    }
}

#[test]
fn automatic_answers_and_the_cache_are_dropped_by_the_migration_choices_stay() {
    let dir = TempDir::new("tmdb-tie-migration");
    let (film, episodes) = media(&dir.0);
    let other = film.with_file_name("Heat (1995).mkv");
    fs::copy(&film, &other).unwrap();
    let library = analysed_library(&dir.0, &[film.clone(), other.clone(), episodes[0].clone()]);
    {
        let mut library = library::lock(&library);
        assert!(library.set_tmdb(&Target::File(key(&film)), found("ko")));
        assert!(library.set_tmdb(&Target::File(key(&other)), chosen("en")));
        assert!(library.set_tmdb(&Target::Series("test show".to_owned()), chosen("de")));
    }
    drop(library);

    // As saved before: an automatic series answer, one from before 6b (no "byHand"), a cached
    // match, and the schema versions of 6b (whose file table had no added subtitles yet, D34).
    let connection =
        rusqlite::Connection::open(dir.0.join("data").join(muxo_core::db::FILE_NAME)).unwrap();
    connection
        .execute_batch(
            r#"INSERT INTO series_tmdb VALUES ('other show', '{"found":null,"atMs":0,"byHand":false}');
               INSERT INTO series_tmdb VALUES ('old show', '{"found":null,"atMs":0}');
               INSERT INTO tmdb_cache VALUES ('movie', 'the intern', 2015, '{}', 0);
               ALTER TABLE library_files DROP COLUMN external_subtitles;
               UPDATE schema_versions SET version = 5 WHERE table_name = 'library_files';
               UPDATE schema_versions SET version = 1 WHERE table_name IN ('series_tmdb', 'tmdb_cache');"#,
        )
        .unwrap();
    drop(connection);

    let db = open(&dir.0);
    assert_eq!(
        muxo_core::db::schema_version(&db, "library_files").unwrap(),
        8
    );
    assert_eq!(
        muxo_core::db::schema_version(&db, "series_tmdb").unwrap(),
        2
    );
    assert_eq!(muxo_core::db::schema_version(&db, "tmdb_cache").unwrap(), 2);
    let (library, _) = Library::load(Arc::clone(&db)).unwrap();
    assert_eq!(
        tmdb_of(&library, &film),
        None,
        "the automatic answer is looked up again"
    );
    assert!(tmdb_of(&library, &other).unwrap().by_hand);
    assert!(tmdb_of(&library, &episodes[0]).unwrap().by_hand);
    // The film is a target again; the choices by hand are not.
    assert_eq!(library.tmdb_targets().len(), 1);
    drop(library);
    drop(db);

    let connection =
        rusqlite::Connection::open(dir.0.join("data").join(muxo_core::db::FILE_NAME)).unwrap();
    let count = |sql: &str| -> i64 { connection.query_row(sql, [], |r| r.get(0)).unwrap() };
    assert_eq!(
        count("SELECT COUNT(*) FROM series_tmdb"),
        1,
        "only the choice by hand stays"
    );
    assert_eq!(count("SELECT COUNT(*) FROM tmdb_cache"), 0);
}
