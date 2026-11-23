//! TMDB search and cache (MVP 6a, D29) without a network: a stand-in transport answers in turn
//! and remembers what was asked.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use muxo_core::AppError;
use muxo_core::db::Db;
use muxo_core::tmdb::{ApiKey, Query, Tmdb, TmdbLimits, TmdbTransport, TmdbType, checked_poster};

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

/// One request as the stand-in saw it: the path and the query.
type Asked = (String, Vec<(String, String)>);

/// Answers in turn; remembers each request as path and query.
#[derive(Default)]
struct Fake {
    answers: Mutex<VecDeque<(u16, String)>>,
    asked: Mutex<Vec<Asked>>,
}

impl Fake {
    fn answering(answers: &[(u16, &str)]) -> Arc<Fake> {
        Arc::new(Fake {
            answers: Mutex::new(answers.iter().map(|(s, b)| (*s, (*b).to_owned())).collect()),
            asked: Mutex::default(),
        })
    }

    fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap().clone()
    }

    fn paths(&self) -> Vec<String> {
        self.asked().into_iter().map(|(p, _)| p).collect()
    }
}

impl TmdbTransport for Fake {
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        _: &ApiKey,
    ) -> Result<(u16, String), AppError> {
        self.asked.lock().unwrap().push((
            path.to_owned(),
            query
                .iter()
                .map(|(k, v)| ((*k).to_owned(), v.clone()))
                .collect(),
        ));
        self.answers
            .lock()
            .unwrap()
            .pop_front()
            .ok_or_else(|| AppError::ToolFailed("no answer left".to_owned()))
    }
}

const NONE: &str = r#"{"results":[]}"#;
const INCEPTION: &str = r#"{"results":[{"id":27205,"title":"Inception","release_date":"2010-07-15","original_language":"en"}]}"#;
const DARK: &str = r#"{"results":[{"id":70523,"name":"Dark","first_air_date":"2017-12-01","original_language":"de"}]}"#;

fn key() -> ApiKey {
    ApiKey::new("0123456789abcdef0123456789abcdef").unwrap()
}

fn film(title: &str, year: Option<u32>) -> Query {
    Query {
        title: title.to_owned(),
        year,
        series: false,
    }
}

fn value<'a>(query: &'a [(String, String)], name: &str) -> Option<&'a str> {
    query
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

#[test]
fn a_film_is_found_as_a_movie_with_title_and_year() {
    let fake = Fake::answering(&[(200, INCEPTION)]);
    let tmdb = Tmdb::new(fake.clone(), None);
    let found = tmdb
        .lookup(&key(), &film("Inception", Some(2010)), 0)
        .unwrap()
        .unwrap();
    assert_eq!(found.id, 27205);
    assert_eq!(found.kind, TmdbType::Movie);
    assert_eq!(found.year, Some(2010));
    assert_eq!(found.original_language.as_ref().unwrap().as_str(), "en");
    assert!(!found.uncertain);
    assert_eq!(found.reason(), "TMDB: Inception (2010)");

    let asked = fake.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0, "/search/movie");
    assert_eq!(value(&asked[0].1, "query"), Some("Inception"));
    assert_eq!(value(&asked[0].1, "year"), Some("2010"));
    assert_eq!(value(&asked[0].1, "include_adult"), Some("false"));
    // Only the title and the year leave the computer.
    assert_eq!(asked[0].1.len(), 3);
}

#[test]
fn without_a_film_the_year_goes_then_series_are_tried() {
    let fake = Fake::answering(&[(200, NONE), (200, NONE), (200, DARK)]);
    let tmdb = Tmdb::new(fake.clone(), None);
    let found = tmdb
        .lookup(&key(), &film("Dark", Some(2017)), 0)
        .unwrap()
        .unwrap();
    assert_eq!(found.kind, TmdbType::Tv);
    assert_eq!(found.original_language.as_ref().unwrap().as_str(), "de");
    let asked = fake.asked();
    assert_eq!(
        fake.paths(),
        ["/search/movie", "/search/movie", "/search/tv"]
    );
    assert_eq!(value(&asked[0].1, "year"), Some("2017"));
    assert_eq!(
        value(&asked[1].1, "year"),
        None,
        "the second try is without the year"
    );
    assert_eq!(value(&asked[2].1, "first_air_date_year"), Some("2017"));
}

#[test]
fn a_series_is_searched_as_a_series_only() {
    let fake = Fake::answering(&[(200, DARK)]);
    let tmdb = Tmdb::new(fake.clone(), None);
    let query = Query {
        title: "Dark".to_owned(),
        year: None,
        series: true,
    };
    let found = tmdb.lookup(&key(), &query, 0).unwrap().unwrap();
    assert_eq!(found.kind, TmdbType::Tv);
    assert_eq!(fake.paths(), ["/search/tv"]);
}

#[test]
fn a_poor_title_match_is_taken_but_marked_uncertain() {
    let other = r#"{"results":[
        {"id":1,"title":"Completely Different","release_date":"2001-01-01","original_language":"fr"},
        {"id":2,"title":"Also Different","original_language":"cn"}]}"#;
    let tmdb = Tmdb::new(Fake::answering(&[(200, other)]), None);
    let found = tmdb
        .lookup(&key(), &film("Inception", None), 0)
        .unwrap()
        .unwrap();
    assert_eq!(found.id, 1, "TMDB's first result");
    assert!(found.uncertain);
    assert_eq!(
        found.reason(),
        "TMDB, uncertain match: Completely Different (2001)"
    );

    // The most similar title wins over TMDB's order once it is a sure match.
    let order = r#"{"results":[
        {"id":1,"title":"Inception: The Cobol Job"},
        {"id":2,"title":"Inception","original_language":"en"}]}"#;
    let tmdb = Tmdb::new(Fake::answering(&[(200, order)]), None);
    let found = tmdb
        .lookup(&key(), &film("Inception", None), 0)
        .unwrap()
        .unwrap();
    assert_eq!(found.id, 2);
    assert!(!found.uncertain);
}

#[test]
fn errors_say_what_went_wrong() {
    let tmdb = Tmdb::new(Fake::answering(&[(401, "{}")]), None);
    let error = tmdb
        .lookup(&key(), &film("Inception", None), 0)
        .unwrap_err();
    assert!(
        matches!(&error, AppError::InvalidState(m) if m.contains("rejected the API key")),
        "{error:?}"
    );

    let tmdb = Tmdb::new(Fake::answering(&[(429, "{}")]), None);
    let error = tmdb
        .lookup(&key(), &film("Inception", None), 0)
        .unwrap_err();
    assert!(
        matches!(&error, AppError::ToolFailed(m) if m.contains("429")),
        "{error:?}"
    );

    let tmdb = Tmdb::new(Fake::answering(&[(200, "not json")]), None);
    assert!(tmdb.lookup(&key(), &film("Inception", None), 0).is_err());

    let tmdb = Tmdb::new(Fake::answering(&[(200, "{}"), (401, "{}")]), None);
    assert!(tmdb.check_key(&key()).is_ok());
    assert!(matches!(
        tmdb.check_key(&key()),
        Err(AppError::InvalidInput(_))
    ));
}

#[test]
fn answers_are_cached_matches_for_30_days_not_found_for_a_day() {
    let dir = TempDir::new("tmdb-cache");
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    const DAY: i64 = 24 * 60 * 60 * 1000;

    let fake = Fake::answering(&[(200, INCEPTION), (200, INCEPTION)]);
    let tmdb = Tmdb::new(fake.clone(), Some(Arc::clone(&db)));
    let first = tmdb
        .lookup(&key(), &film("Inception", Some(2010)), 0)
        .unwrap();
    // Same title in another spelling, a day later: from the cache.
    let again = tmdb
        .lookup(&key(), &film("inception ", Some(2010)), DAY)
        .unwrap();
    assert_eq!(first, again);
    assert_eq!(fake.asked().len(), 1);
    // After 30 days it is asked again.
    tmdb.lookup(&key(), &film("Inception", Some(2010)), 31 * DAY)
        .unwrap();
    assert_eq!(fake.asked().len(), 2);

    // "Not found" (film and series, each with and without year) counts for a day only.
    let fake = Fake::answering(&[(200, NONE); 8]);
    let tmdb = Tmdb::new(fake.clone(), Some(Arc::clone(&db)));
    assert_eq!(
        tmdb.lookup(&key(), &film("Nothing", Some(2020)), 0)
            .unwrap(),
        None
    );
    assert_eq!(fake.asked().len(), 4);
    assert_eq!(
        tmdb.lookup(&key(), &film("Nothing", Some(2020)), DAY / 2)
            .unwrap(),
        None
    );
    assert_eq!(fake.asked().len(), 4, "from the cache");
    tmdb.lookup(&key(), &film("Nothing", Some(2020)), 2 * DAY)
        .unwrap();
    assert_eq!(fake.asked().len(), 8, "asked again after a day");
}

#[test]
fn the_user_search_lists_films_and_series_by_similarity() {
    let films = r#"{"results":[
        {"id":1,"title":"Inception: The Cobol Job","release_date":"2010-12-07","original_language":"en","poster_path":"https://example.com/x.jpg"},
        {"id":27205,"title":"Inception","release_date":"2010-07-15","original_language":"en"}]}"#;
    let series = r#"{"results":[{"id":5,"name":"Inception","first_air_date":"2020-01-01","original_language":"ko","poster_path":"/qJ2tW6WMUDux911r6m7haRef0WH.jpg"}]}"#;
    // Films with the year find nothing, so they are asked without it.
    let fake = Fake::answering(&[(200, NONE), (200, films), (200, series)]);
    let tmdb = Tmdb::new(fake.clone(), None);
    let options = tmdb
        .search_options(&key(), "Inception", Some(2010))
        .unwrap();
    let order: Vec<(u32, TmdbType)> = options.iter().map(|o| (o.id, o.kind)).collect();
    assert_eq!(
        order,
        [
            (27205, TmdbType::Movie),
            (5, TmdbType::Tv),
            (1, TmdbType::Movie)
        ],
        "most similar first; with the same similarity films before series"
    );
    assert_eq!(options[0].similarity, 1.0);
    // Posters come as checked paths; an address instead of a path is dropped (D40).
    assert_eq!(options[0].poster, None);
    assert_eq!(
        options[1].poster.as_deref(),
        Some("/qJ2tW6WMUDux911r6m7haRef0WH.jpg")
    );
    assert_eq!(options[2].poster, None);
    assert_eq!(
        options[1].original_language.as_ref().unwrap().as_str(),
        "ko"
    );
    assert_eq!(
        fake.paths(),
        ["/search/movie", "/search/movie", "/search/tv"]
    );
    assert_eq!(
        value(&fake.asked()[2].1, "first_air_date_year"),
        Some("2010")
    );
}

#[test]
fn details_come_from_tmdb_by_id() {
    let film = r#"{"id":11,"title":"Chungking Express","release_date":"1994-07-14","original_language":"cn"}"#;
    let fake = Fake::answering(&[(200, film), (404, "{}"), (401, "{}")]);
    let tmdb = Tmdb::new(fake.clone(), None);
    let found = tmdb.details(&key(), TmdbType::Movie, 11).unwrap();
    assert_eq!(found.title, "Chungking Express");
    assert_eq!(found.year, Some(1994));
    assert_eq!(found.original_language.unwrap().as_str(), "yue");
    assert!(!found.uncertain);
    assert!(matches!(
        tmdb.details(&key(), TmdbType::Tv, 99),
        Err(AppError::InvalidInput(m)) if m.contains("no series with the id 99")
    ));
    assert!(matches!(
        tmdb.details(&key(), TmdbType::Movie, 11),
        Err(AppError::InvalidState(_))
    ));
    assert_eq!(fake.paths(), ["/movie/11", "/tv/99", "/movie/11"]);
}

// --- Equally similar titles (D29, addendum on ties) ------------------------------------------------

/// "The Intern" (2015) twice: Nancy Meyers' film first, as TMDB lists it, then a Korean film.
const THE_INTERN: &str = r#"{"results":[
    {"id":257211,"title":"The Intern","release_date":"2015-09-24","original_language":"en"},
    {"id":350312,"title":"The Intern","release_date":"2015-03-01","original_language":"ko"}]}"#;

#[test]
fn a_tie_goes_to_tmdbs_first_and_is_uncertain_in_another_language() {
    let fake = Fake::answering(&[(200, THE_INTERN)]);
    let tmdb = Tmdb::new(fake, None);
    let found = tmdb
        .lookup(&key(), &film("The Intern", Some(2015)), 0)
        .unwrap()
        .unwrap();
    assert_eq!(found.id, 257211);
    assert_eq!(found.original_language.as_ref().unwrap().as_str(), "en");
    // The Korean film fits as well: only the user can tell.
    assert!(found.uncertain);
}

#[test]
fn a_tie_in_the_same_language_is_sure() {
    let fake = Fake::answering(&[(
        200,
        r#"{"results":[
            {"id":1,"title":"Solaris","release_date":"2002-11-27","original_language":"en"},
            {"id":2,"title":"Solaris","release_date":"2002-01-01","original_language":"en"}]}"#,
    )]);
    let tmdb = Tmdb::new(fake, None);
    let found = tmdb
        .lookup(&key(), &film("Solaris", Some(2002)), 0)
        .unwrap()
        .unwrap();
    assert_eq!(found.id, 1);
    assert!(!found.uncertain);
}

#[test]
fn look_up_again_forgets_the_cached_answer_of_the_title() {
    let dir = TempDir::new("tmdb-forget");
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    let fake = Fake::answering(&[(200, INCEPTION), (200, INCEPTION)]);
    let tmdb = Tmdb::new(fake.clone(), Some(db));
    let query = film("Inception", Some(2010));
    tmdb.lookup(&key(), &query, 0).unwrap();
    tmdb.lookup(&key(), &query, 1).unwrap();
    assert_eq!(
        fake.paths().len(),
        1,
        "the second lookup comes from the cache"
    );

    // Spelled otherwise, the title is the same cache entry.
    tmdb.forget("  inception ").unwrap();
    tmdb.lookup(&key(), &query, 2).unwrap();
    assert_eq!(
        fake.paths().len(),
        2,
        "after forgetting, TMDB is asked again"
    );
}

#[test]
fn the_limits_set_how_long_answers_are_kept() {
    let dir = TempDir::new("tmdb-limits");
    let db = Arc::new(Db::open_in(&dir.0).unwrap());
    const DAY: i64 = 24 * 60 * 60 * 1000;
    let fake = Fake::answering(&[
        (200, INCEPTION),
        (200, INCEPTION),
        (200, NONE),
        (200, NONE),
        (200, NONE),
        (200, NONE),
    ]);
    let tmdb = Tmdb::new(fake.clone(), Some(db));
    tmdb.set_limits(TmdbLimits {
        match_days: 2,
        not_found_days: 0,
        requests_per_second: 20,
    });

    let query = film("Inception", Some(2010));
    tmdb.lookup(&key(), &query, 0).unwrap();
    tmdb.lookup(&key(), &query, DAY).unwrap();
    assert_eq!(fake.paths().len(), 1, "a day later: from the cache");
    tmdb.lookup(&key(), &query, 2 * DAY).unwrap();
    assert_eq!(fake.paths().len(), 2, "two days later: asked again");

    // With 0 days, "not found" is asked every time (film, then series: 2 requests each).
    let nothing = film("Nothing", None);
    assert_eq!(tmdb.lookup(&key(), &nothing, 0).unwrap(), None);
    assert_eq!(tmdb.lookup(&key(), &nothing, 1).unwrap(), None);
    assert_eq!(fake.paths().len(), 6);
}

/// Every log message of this test process, for checking that the key never shows (D33).
static LOGGED: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Capture;

impl log::Log for Capture {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        LOGGED
            .lock()
            .unwrap()
            .push(format!("{} {}", record.target(), record.args()));
    }

    fn flush(&self) {}
}

#[test]
fn the_key_never_goes_to_the_log() {
    static CAPTURE: Capture = Capture;
    // Only this test installs a logger in this process.
    log::set_logger(&CAPTURE).unwrap();
    log::set_max_level(log::LevelFilter::Debug);

    let fake = Fake::answering(&[(200, INCEPTION), (401, "{}")]);
    let tmdb = Tmdb::new(fake, None);
    tmdb.lookup(&key(), &film("Inception", Some(2010)), 0)
        .unwrap();
    assert!(tmdb.lookup(&key(), &film("Heat", Some(1995)), 0).is_err());

    let logged = LOGGED.lock().unwrap().clone();
    assert!(
        logged.iter().any(|line| line.contains("/search/movie")),
        "the requests are logged: {logged:?}"
    );
    for line in &logged {
        assert!(!line.contains("0123456789abcdef"), "{line}");
        assert!(!line.contains("Inception"), "titles stay out too: {line}");
    }
}

#[test]
fn only_plain_poster_paths_are_taken() {
    for good in [
        "/abc.jpg",
        "/qJ2tW6WMUDux911r6m7haRef0WH.jpg",
        "/a-b_c.PNG",
        "/x.webp",
    ] {
        assert_eq!(checked_poster(Some(good)).as_deref(), Some(good), "{good}");
    }
    for bad in [
        "abc.jpg",
        "https://example.com/abc.jpg",
        "//example.com/abc.jpg",
        "/../abc.jpg",
        "/a b.jpg",
        "/abc.svg",
        "/.jpg",
        "/abc",
        "/a/b.jpg",
        "/a\"b.jpg",
    ] {
        assert_eq!(checked_poster(Some(bad)), None, "{bad}");
    }
    assert_eq!(checked_poster(None), None);
}
