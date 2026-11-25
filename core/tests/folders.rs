//! The folder sidebar (D37) against real folders and a real SQLite file in a temporary folder.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use muxo_core::AppError;
use muxo_core::db::Db;
use muxo_core::edits::MoveDirection;
use muxo_core::folders::listing::{self, MAX_ENTRIES, SubtitleTags};
use muxo_core::folders::{
    self, EntryKind, Favorites, FolderSidebar, FolderWatcher, Lister, Listing, MAX_WIDTH, SortMode,
};
use muxo_core::settings::Settings;

/// A fresh folder per test; removed when dropped (best effort: Windows keeps open files).
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("muxo-folders-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    fn file(&self, rel: &str, bytes: usize) {
        let path = self.0.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, vec![0u8; bytes]).unwrap();
    }

    fn dir(&self, rel: &str) {
        std::fs::create_dir_all(self.0.join(rel)).unwrap();
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn wait_until(what: &str, condition: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !condition() {
        assert!(Instant::now() < end, "timed out waiting until {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_folder_lists_folders_first_in_natural_order_without_hidden_files() {
    let tmp = TempDir::new("list");
    tmp.dir("Season 10");
    tmp.dir("Season 2");
    tmp.file("b.mkv", 1234);
    tmp.file("A.de.forced.srt", 10);
    tmp.file("x.zip", 10);
    tmp.file("notes.txt", 10);
    tmp.file(".hidden", 10);
    tmp.file("Thumbs.db", 10);
    tmp.file("desktop.ini", 10);

    let found = listing::list(&tmp.0, &tmp.0).unwrap();
    let names: Vec<(&str, EntryKind)> = found
        .entries
        .iter()
        .map(|e| (e.name.as_str(), e.kind))
        .collect();
    assert_eq!(
        names,
        [
            ("Season 2", EntryKind::Directory),
            ("Season 10", EntryKind::Directory),
            ("A.de.forced.srt", EntryKind::Subtitle),
            ("b.mkv", EntryKind::Video),
            ("notes.txt", EntryKind::Other),
            ("x.zip", EntryKind::Archive),
        ]
    );
    assert!(!found.truncated);
    let video = &found.entries[3];
    assert_eq!(video.size, 1234.0);
    assert!(video.modified_ms > 0.0);
    assert_eq!(video.rel_path, "b.mkv");
    assert_eq!(PathBuf::from(&video.path), tmp.0.join("b.mkv"));
    assert_eq!(found.entries[0].size, 0.0);
    // The folder's own path (to add all of it) and the tags of subtitles (D44).
    assert_eq!(PathBuf::from(&found.path), tmp.0);
    assert_eq!(
        found.entries[2].subtitle,
        Some(SubtitleTags {
            language: "de".to_owned(),
            forced: true,
            hearing_impaired: false,
            commentary: false,
        })
    );
    assert_eq!(video.subtitle, None);
}

#[test]
fn a_huge_folder_is_cut_at_the_limit() {
    let tmp = TempDir::new("huge");
    for i in 0..=MAX_ENTRIES {
        tmp.file(&format!("f{i}.txt"), 0);
    }
    let found = listing::list(&tmp.0, &tmp.0).unwrap();
    assert!(found.truncated);
    assert_eq!(found.entries.len(), MAX_ENTRIES);
}

#[test]
fn favorites_are_kept_with_their_order_name_and_open_folder() {
    let tmp = TempDir::new("favorites");
    let movies = tmp.0.join("Movies");
    let subs = tmp.0.join("Subs");
    tmp.dir("Movies/Season 1");
    tmp.dir("Subs");
    let db_dir = tmp.0.join("db");
    let db = Arc::new(Db::open_in(&db_dir).unwrap());

    let favorites = Mutex::new(Favorites::load(Arc::clone(&db)).unwrap());
    let (m, s) = {
        let mut f = favorites.lock().unwrap();
        let m = f.add(&movies.to_string_lossy()).unwrap();
        let s = f.add(&subs.to_string_lossy()).unwrap();
        assert_eq!(m.label, "Movies");
        f.rename(s.id, "  My subtitles ").unwrap();
        f.move_by(s.id, MoveDirection::Up).unwrap();
        // At the edge nothing happens.
        f.move_by(s.id, MoveDirection::Up).unwrap();
        (m, s)
    };
    let listed = folders::list_favorite(&favorites, &Lister::default(), m.id, "Season 1").unwrap();
    assert_eq!(listed.rel_path, "Season 1");
    assert_eq!(PathBuf::from(&listed.path), movies.join("Season 1"));
    drop(favorites);
    drop(db);

    let db = Arc::new(Db::open_in(&db_dir).unwrap());
    let reloaded = Favorites::load(db).unwrap();
    let list: Vec<(u32, &str, &str)> = reloaded
        .list()
        .iter()
        .map(|f| (f.id, f.label.as_str(), f.last_rel_path.as_str()))
        .collect();
    assert_eq!(
        list,
        [(s.id, "My subtitles", ""), (m.id, "Movies", "Season 1")]
    );

    let mut reloaded = reloaded;
    reloaded.remove(s.id).unwrap();
    assert_eq!(reloaded.list().len(), 1);
    assert!(matches!(reloaded.get(s.id), Err(AppError::InvalidState(_))));
}

#[test]
fn favorites_refuse_what_is_not_a_new_folder_or_a_name() {
    let tmp = TempDir::new("favorites-refuse");
    tmp.file("file.txt", 1);
    let mut favorites = Favorites::in_memory();
    let refused = |result: Result<_, AppError>| matches!(result, Err(AppError::InvalidInput(_)));

    assert!(refused(favorites.add("relative/folder")));
    assert!(refused(
        favorites.add(&tmp.0.join("missing").to_string_lossy())
    ));
    assert!(refused(
        favorites.add(&tmp.0.join("file.txt").to_string_lossy())
    ));
    let added = favorites.add(&tmp.0.to_string_lossy()).unwrap();
    let again = format!("{}{}", tmp.0.display(), std::path::MAIN_SEPARATOR);
    assert!(refused(favorites.add(&again)), "the same folder twice");
    assert!(refused(favorites.rename(added.id, "   ")));
    assert!(refused(favorites.rename(added.id, &"x".repeat(101))));
}

#[test]
fn a_path_leaving_the_favorite_or_an_unknown_favorite_is_refused() {
    let tmp = TempDir::new("escape");
    let mut favorites = Favorites::in_memory();
    let id = favorites.add(&tmp.0.to_string_lossy()).unwrap().id;
    let favorites = Mutex::new(favorites);
    let lister = Lister::default();
    for bad in ["..", "a/../../x", "/"] {
        assert!(
            matches!(
                folders::list_favorite(&favorites, &lister, id, bad),
                Err(AppError::InvalidInput(_))
            ),
            "{bad:?} was accepted"
        );
    }
    assert!(matches!(
        folders::list_favorite(&favorites, &lister, id + 1, ""),
        Err(AppError::InvalidState(_))
    ));
    assert!(matches!(
        folders::list_favorite(&favorites, &lister, id, "missing"),
        Err(AppError::Io(_))
    ));
}

#[test]
fn a_hanging_folder_times_out_gets_no_second_thread_and_blocks_nothing_else() {
    let tmp = TempDir::new("hang");
    tmp.dir("Asleep");
    tmp.file("Awake/a.mkv", 1);
    let mut favorites = Favorites::in_memory();
    let id = favorites.add(&tmp.0.to_string_lossy()).unwrap().id;
    let favorites = Arc::new(Mutex::new(favorites));
    let lister = Arc::new(Lister::default());
    let reads = Arc::new(AtomicUsize::new(0));
    let (wake, asleep) = mpsc::channel::<()>();
    let asleep = Arc::new(Mutex::new(asleep));

    // Like a sleeping network drive: the read hangs until it is woken.
    let hanging = |reads: &Arc<AtomicUsize>, asleep: &Arc<Mutex<mpsc::Receiver<()>>>| {
        let (reads, asleep) = (Arc::clone(reads), Arc::clone(asleep));
        move |_: &Path, _: &Path| -> Result<Listing, AppError> {
            reads.fetch_add(1, Ordering::SeqCst);
            asleep.lock().unwrap().recv().unwrap();
            Ok(Listing {
                path: String::new(),
                entries: Vec::new(),
                truncated: false,
                in_archive: false,
            })
        }
    };
    let short = Duration::from_millis(200);
    // The first request waits for the hanging read, on its own thread like a command.
    let waiting = {
        let (favorites, lister) = (Arc::clone(&favorites), Arc::clone(&lister));
        let read = hanging(&reads, &asleep);
        std::thread::spawn(move || {
            folders::list_favorite_with(
                &favorites,
                &lister,
                id,
                "Asleep",
                Duration::from_secs(3),
                read,
            )
        })
    };
    wait_until("the read hangs", || {
        lister.is_running(&tmp.0.join("Asleep"))
    });

    // Meanwhile the favorites are free and another folder lists at once.
    let started = Instant::now();
    let names: Vec<String> = folders::list_favorite(&favorites, &lister, id, "Awake")
        .unwrap()
        .entries
        .into_iter()
        .map(|e| e.name)
        .collect();
    assert_eq!(names, ["a.mkv"]);
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "waited {:?}",
        started.elapsed()
    );

    let first = waiting.join().unwrap();
    assert!(matches!(first, Err(AppError::Io(_))), "{first:?}");
    assert!(lister.is_running(&tmp.0.join("Asleep")));

    // Asking again joins the hanging read instead of starting another.
    let second = folders::list_favorite_with(
        &favorites,
        &lister,
        id,
        "Asleep",
        short,
        hanging(&reads, &asleep),
    );
    assert!(matches!(second, Err(AppError::Io(_))));
    assert_eq!(reads.load(Ordering::SeqCst), 1);

    // Once the drive answers, the next request reads afresh.
    wake.send(()).unwrap();
    wait_until("the hanging read ends", || {
        !lister.is_running(&tmp.0.join("Asleep"))
    });
    wake.send(()).unwrap();
    folders::list_favorite_with(
        &favorites,
        &lister,
        id,
        "Asleep",
        short,
        hanging(&reads, &asleep),
    )
    .unwrap();
    assert_eq!(reads.load(Ordering::SeqCst), 2);
}

#[test]
fn the_sidebar_settings_stay_within_bounds_and_are_kept() {
    let tmp = TempDir::new("sidebar-settings");
    let db = Arc::new(Db::open_in(&tmp.0).unwrap());
    let mut settings = Settings::load(Arc::clone(&db)).unwrap();
    assert_eq!(*settings.folder_sidebar(), FolderSidebar::default());

    let kept = settings
        .set_folder_sidebar(FolderSidebar {
            open: true,
            width: 9999,
            visible_kinds: vec![EntryKind::Directory],
            sort: SortMode::Newest,
            active_favorite: Some(3),
        })
        .unwrap();
    assert_eq!(kept.width, MAX_WIDTH);
    assert_eq!(kept.visible_kinds, folders::FILTERABLE_KINDS.to_vec());
    let kept = settings
        .set_folder_sidebar(FolderSidebar {
            visible_kinds: vec![EntryKind::Subtitle, EntryKind::Subtitle],
            ..kept
        })
        .unwrap();
    assert_eq!(kept.visible_kinds, [EntryKind::Subtitle]);
    drop(settings);

    let settings = Settings::load(db).unwrap();
    assert_eq!(*settings.folder_sidebar(), kept);
}

// --- New since the last visit (D56) ---------------------------------------------------------------

/// Sets a file's change time `offset` from now (a copy keeps an old one on Windows).
fn set_modified(path: &Path, offset: Duration, later: bool) {
    let now = std::time::SystemTime::now();
    let time = if later { now + offset } else { now - offset };
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(time)
        .unwrap();
}

fn new_names(favorites: &Mutex<Favorites>, id: u32, rel: &str) -> Vec<String> {
    folders::list_favorite(favorites, &Lister::default(), id, rel)
        .unwrap()
        .entries
        .into_iter()
        .filter(|e| e.is_new)
        .map(|e| e.name)
        .collect()
}

#[test]
fn files_are_new_since_the_folder_was_last_left() {
    let tmp = TempDir::new("visits");
    tmp.file("A/old.mkv", 1);
    tmp.dir("A/Season 1");
    tmp.dir("B");
    let db = Arc::new(Db::open_in(&tmp.0.join("db")).unwrap());
    let favorites = Mutex::new(Favorites::load(Arc::clone(&db)).unwrap());
    let id = favorites
        .lock()
        .unwrap()
        .add(&tmp.0.to_string_lossy())
        .unwrap()
        .id;

    // First visit: nothing is new.
    assert!(new_names(&favorites, id, "A").is_empty());
    // Leaving A for B makes A visited; a file arriving after that is new there, a folder never.
    assert!(new_names(&favorites, id, "B").is_empty());
    tmp.file("A/arrived.mkv", 1);
    set_modified(
        &tmp.0.join("A/arrived.mkv"),
        Duration::from_secs(3600),
        true,
    );
    tmp.dir("A/Season 2");
    assert_eq!(new_names(&favorites, id, "A"), ["arrived.mkv"]);
    // Refreshing the same folder keeps the mark until the user leaves.
    assert_eq!(new_names(&favorites, id, "A"), ["arrived.mkv"]);

    // The visit survives a restart; the window closing counts as leaving.
    favorites.lock().unwrap().leave(folders::now_ms()).unwrap();
    drop(favorites);
    let reloaded = Favorites::load(Arc::clone(&db)).unwrap();
    assert!(reloaded.last_visit(id, "A").is_some());
    assert!(reloaded.last_visit(id, "B").is_some());

    // Removing the favorite drops its visits.
    let mut reloaded = reloaded;
    reloaded.remove(id).unwrap();
    let reloaded = Favorites::load(db).unwrap();
    assert_eq!(reloaded.last_visit(id, "A"), None);
}

#[test]
fn a_copied_file_is_new_by_its_creation_time() {
    let tmp = TempDir::new("visits-copy");
    tmp.dir("A");
    tmp.dir("B");
    let favorites = Mutex::new(Favorites::in_memory());
    let id = favorites
        .lock()
        .unwrap()
        .add(&tmp.0.to_string_lossy())
        .unwrap()
        .id;
    new_names(&favorites, id, "A");
    new_names(&favorites, id, "B");
    std::thread::sleep(Duration::from_millis(20));
    // Copied in now, with the change time of a file from last year.
    tmp.file("A/copied.srt", 1);
    let copied = tmp.0.join("A/copied.srt");
    set_modified(&copied, Duration::from_secs(365 * 24 * 3600), false);
    let new = new_names(&favorites, id, "A");
    if std::fs::metadata(&copied).unwrap().created().is_ok() {
        assert_eq!(new, ["copied.srt"]);
    } else {
        // A file system without creation times knows only the old change time.
        assert!(new.is_empty());
    }
}

#[test]
fn only_the_newest_visits_are_kept() {
    let tmp = TempDir::new("visits-max");
    let mut favorites = Favorites::in_memory();
    let id = favorites.add(&tmp.0.to_string_lossy()).unwrap().id;
    let max = i64::try_from(muxo_core::folders::favorites::MAX_VISITS).unwrap();
    for i in 0..=max {
        favorites.visit(id, &format!("f{i}"), i).unwrap();
    }
    favorites.leave(max + 1).unwrap();
    // f0 was left first (at 1) and dropped; the rest stay.
    assert_eq!(favorites.last_visit(id, "f0"), None);
    assert_eq!(favorites.last_visit(id, "f1"), Some(2));
    assert_eq!(favorites.last_visit(id, &format!("f{max}")), Some(max + 1));
}

// --- Watching the open folder (D57) ------------------------------------------------------------

/// Waits for the next report of the watcher, or `None` after `wait`.
fn next_report(reports: &mpsc::Receiver<(u32, String)>, wait: Duration) -> Option<(u32, String)> {
    reports.recv_timeout(wait).ok()
}

/// Drops reports still on their way (a burst ends with one after the last change).
fn drain(reports: &mpsc::Receiver<(u32, String)>) {
    std::thread::sleep(Duration::from_millis(800));
    while reports.try_recv().is_ok() {}
}

#[test]
fn only_the_open_folder_reports_changes() {
    let tmp = TempDir::new("watch");
    tmp.dir("A");
    tmp.dir("B");
    let (send, reports) = mpsc::channel();
    let send = Mutex::new(send);
    let watcher = FolderWatcher::new(move |id, rel| {
        let _ = send.lock().unwrap().send((id, rel.to_owned()));
    });

    assert!(watcher.watch(1, "A", &tmp.0.join("A")));
    tmp.file("A/arrived.mkv", 1);
    assert_eq!(
        next_report(&reports, Duration::from_secs(5)),
        Some((1, "A".to_owned()))
    );

    // Another folder replaces it: A no longer reports, B does.
    assert!(watcher.watch(1, "B", &tmp.0.join("B")));
    assert_eq!(watcher.watched(), Some((1, "B".to_owned())));
    drain(&reports);
    tmp.file("A/later.mkv", 1);
    assert_eq!(next_report(&reports, Duration::from_millis(1500)), None);
    tmp.file("B/b.srt", 1);
    assert_eq!(
        next_report(&reports, Duration::from_secs(5)),
        Some((1, "B".to_owned()))
    );

    // Closing the window stops it; a folder that is gone is not watched, without an error.
    watcher.stop();
    assert_eq!(watcher.watched(), None);
    drain(&reports);
    tmp.file("B/after-close.srt", 1);
    assert_eq!(next_report(&reports, Duration::from_millis(1500)), None);
    assert!(!watcher.watch(1, "gone", &tmp.0.join("gone")));
    assert_eq!(watcher.watched(), None);
}

// --- Recycle Bin (D58) ------------------------------------------------------------------------

/// Moves to a "bin" folder of the test instead of the user's Recycle Bin, and records the paths.
fn fake_bin(bin: &Path, moved: &Mutex<Vec<PathBuf>>) -> impl Fn(&Path) -> Result<(), String> {
    move |path: &Path| {
        let target = bin.join(path.file_name().unwrap());
        std::fs::rename(path, &target).map_err(|e| e.to_string())?;
        moved.lock().unwrap().push(path.to_path_buf());
        Ok(())
    }
}

fn rel_paths(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| (*p).to_owned()).collect()
}

#[test]
fn entries_go_to_the_recycle_bin_and_the_rest_says_why() {
    let tmp = TempDir::new("trash");
    tmp.file("Films/a.mkv", 1);
    tmp.file("Films/Season 1/b.srt", 1);
    tmp.dir("bin");
    let favorites = Mutex::new(Favorites::in_memory());
    let id = favorites
        .lock()
        .unwrap()
        .add(&tmp.0.join("Films").to_string_lossy())
        .unwrap()
        .id;
    let moved = Mutex::new(Vec::new());
    let result = folders::trash_entries_with(
        &favorites,
        id,
        &rel_paths(&["a.mkv", "Season 1", "", "../bin", "gone.mkv"]),
        |_| false,
        fake_bin(&tmp.0.join("bin"), &moved),
    )
    .unwrap();

    // A file and a folder moved; the favorite itself, a path outside and a missing one did not.
    assert_eq!(result.trashed, ["a.mkv", "Season 1"]);
    assert!(!tmp.0.join("Films/a.mkv").exists());
    assert!(tmp.0.join("bin/Season 1/b.srt").exists());
    let failed: Vec<(&str, &str)> = result
        .failed
        .iter()
        .map(|f| (f.rel_path.as_str(), f.reason.as_str()))
        .collect();
    assert_eq!(
        failed[0],
        ("", "The favorite folder itself cannot be removed here")
    );
    assert_eq!(failed[1].0, "../bin");
    assert!(
        failed[1].1.contains("not a folder inside the favorite"),
        "{}",
        failed[1].1
    );
    assert_eq!(failed[2], ("gone.mkv", "It is no longer there"));
    assert_eq!(moved.lock().unwrap().len(), 2);
}

#[test]
fn a_network_drive_keeps_its_files() {
    let tmp = TempDir::new("trash-network");
    tmp.file("a.mkv", 1);
    let favorites = Mutex::new(Favorites::in_memory());
    let id = favorites
        .lock()
        .unwrap()
        .add(&tmp.0.to_string_lossy())
        .unwrap()
        .id;
    let result = folders::trash_entries_with(
        &favorites,
        id,
        &rel_paths(&["a.mkv"]),
        |_| true,
        |_| Err("must not be called".to_owned()),
    )
    .unwrap();
    assert!(result.trashed.is_empty());
    assert_eq!(result.failed[0].reason, folders::NO_RECYCLE_BIN);
    assert!(tmp.0.join("a.mkv").exists());
}

#[test]
fn the_recycle_bin_takes_between_one_and_the_most_entries() {
    let tmp = TempDir::new("trash-limits");
    let favorites = Mutex::new(Favorites::in_memory());
    let id = favorites
        .lock()
        .unwrap()
        .add(&tmp.0.to_string_lossy())
        .unwrap()
        .id;
    let too_many = vec!["a".to_owned(); folders::MAX_TRASH_ENTRIES + 1];
    for paths in [Vec::new(), too_many] {
        let result = folders::trash_entries_with(&favorites, id, &paths, |_| false, |_| Ok(()));
        assert!(matches!(result, Err(AppError::InvalidInput(_))));
    }
    // A removed favorite is refused as a whole.
    let result = folders::trash_entries_with(
        &favorites,
        id + 1,
        &rel_paths(&["a"]),
        |_| false,
        |_| Ok(()),
    );
    assert!(matches!(result, Err(AppError::InvalidState(_))));
}

// --- ZIP archives (D59) -------------------------------------------------------------------------

/// Writes a ZIP with `files` (name, bytes), deflated as subtitle archives are.
fn write_zip(path: &Path, files: &[(&str, &[u8])]) {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, bytes) in files {
        zip.start_file(*name, options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

fn names(listing: &folders::FavoriteListing) -> Vec<(String, EntryKind)> {
    listing
        .entries
        .iter()
        .map(|e| (e.name.clone(), e.kind))
        .collect()
}

#[test]
fn a_zip_opens_like_a_folder_read_only() {
    let tmp = TempDir::new("zip-list");
    tmp.dir("Subs");
    write_zip(
        &tmp.0.join("Subs/film.zip"),
        &[
            ("Film.en.srt", b"1\n00:00:01,000 --> 00:00:02,000\nHi\n"),
            ("English/Film.en.sdh.srt", b"sdh"),
            ("Deep/Er/notes.txt", b"x"),
            ("__MACOSX/._Film.en.srt", b"junk"),
            ("../evil.srt", b"outside"),
        ],
    );
    let favorites = Mutex::new(Favorites::in_memory());
    let id = favorites
        .lock()
        .unwrap()
        .add(&tmp.0.join("Subs").to_string_lossy())
        .unwrap()
        .id;
    let lister = Lister::default();

    // In the folder, the ZIP is an archive entry.
    let outside = folders::list_favorite(&favorites, &lister, id, "").unwrap();
    assert_eq!(
        names(&outside),
        [("film.zip".to_owned(), EntryKind::Archive)]
    );
    assert!(!outside.in_archive);

    // Opened: folders first, the macOS junk and the name pointing outside left out.
    let root = folders::list_favorite(&favorites, &lister, id, "film.zip").unwrap();
    assert!(root.in_archive);
    assert!(!root.can_trash);
    assert_eq!(
        names(&root),
        [
            ("Deep".to_owned(), EntryKind::Directory),
            ("English".to_owned(), EntryKind::Directory),
            ("Film.en.srt".to_owned(), EntryKind::Subtitle),
        ]
    );
    let srt = &root.entries[2];
    assert_eq!(
        PathBuf::from(&srt.path),
        tmp.0.join("Subs").join("film.zip").join("Film.en.srt")
    );
    assert_eq!(
        PathBuf::from(&srt.rel_path),
        Path::new("film.zip").join("Film.en.srt")
    );
    assert!(!srt.is_new, "nothing inside an archive is new");
    assert!(srt.modified_ms > 0.0);

    // A folder inside, also one that only shows in the paths below it.
    let english = folders::list_favorite(&favorites, &lister, id, "film.zip/English").unwrap();
    assert_eq!(
        names(&english),
        [("Film.en.sdh.srt".to_owned(), EntryKind::Subtitle)]
    );
    let deep = folders::list_favorite(&favorites, &lister, id, "film.zip/Deep").unwrap();
    assert_eq!(names(&deep), [("Er".to_owned(), EntryKind::Directory)]);
    assert!(folders::list_favorite(&favorites, &lister, id, "film.zip/Missing").is_err());

    // Read only: the Recycle Bin refuses entries inside, the archive itself may go.
    let refused = folders::trash_entries_with(
        &favorites,
        id,
        &["film.zip/Film.en.srt".to_owned()],
        |_| false,
        |_| Err("must not be called".to_owned()),
    )
    .unwrap();
    assert_eq!(
        refused.failed[0].reason,
        "Entries inside archives cannot be removed"
    );
    assert_eq!(
        folders::on_disk(&tmp.0.join("Subs/film.zip/English/Film.en.sdh.srt")),
        tmp.0.join("Subs/film.zip")
    );
}

#[test]
fn a_subtitle_is_read_out_of_the_zip_within_bounds() {
    let tmp = TempDir::new("zip-read");
    let big = vec![0u8; usize::try_from(folders::archive::MAX_ENTRY_BYTES).unwrap() + 1];
    write_zip(
        &tmp.0.join("subs.zip"),
        &[("a/Film.de.srt", b"Hallo"), ("huge.srt", &big)],
    );
    let zip = tmp.0.join("subs.zip");
    assert_eq!(
        folders::archive::read_entry(&zip, "a/Film.de.srt", None).unwrap(),
        b"Hallo"
    );
    assert!(matches!(
        folders::archive::read_entry(&zip, "huge.srt", None),
        Err(AppError::InvalidInput(_))
    ));
    assert!(matches!(
        folders::archive::read_entry(&zip, "missing.srt", None),
        Err(AppError::Io(_))
    ));
    // The path of an entry finds its archive; a folder named like an archive is no archive.
    let (found, inner) = folders::archive::locate(&zip.join("a").join("Film.de.srt")).unwrap();
    assert_eq!((found, inner.as_str()), (zip.clone(), "a/Film.de.srt"));
    tmp.dir("folder.zip");
    assert_eq!(
        folders::archive::locate(&tmp.0.join("folder.zip/x.srt")),
        None
    );
}

#[test]
fn a_broken_or_huge_zip_is_reported_or_cut() {
    let tmp = TempDir::new("zip-bounds");
    tmp.file("broken.zip", 64);
    let favorites = Mutex::new(Favorites::in_memory());
    let id = favorites
        .lock()
        .unwrap()
        .add(&tmp.0.to_string_lossy())
        .unwrap()
        .id;
    let lister = Lister::default();
    let broken = folders::list_favorite(&favorites, &lister, id, "broken.zip");
    assert!(matches!(broken, Err(AppError::Io(_))), "{broken:?}");

    let many: Vec<(String, Vec<u8>)> = (0..=folders::archive::MAX_ARCHIVE_ENTRIES)
        .map(|i| (format!("d{}/f{i}.srt", i % 3), Vec::new()))
        .collect();
    let refs: Vec<(&str, &[u8])> = many
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect();
    write_zip(&tmp.0.join("many.zip"), &refs);
    let listed = folders::list_favorite(&favorites, &lister, id, "many.zip").unwrap();
    assert!(listed.truncated);
    assert_eq!(listed.entries.len(), 3);
}

// --- RAR and 7z with 7-Zip (D61) ----------------------------------------------------------------

/// 7-Zip as Muxo finds it; these tests need it, as others need mkvmerge.
fn seven_zip() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    muxo_core::tools::ToolLocator::new(vec![root])
        .seven_zip()
        .map(|(path, _)| path)
        .unwrap_or_else(|| {
            panic!(
                "These tests need 7-Zip: install it (Windows: 7-zip.org; Debian/Ubuntu: apt install 7zip) \
                 or set MUXO_7ZIP."
            )
        })
}

/// Packs `dir` into `archive` with 7-Zip.
fn pack_7z(exe: &Path, dir: &Path, archive: &Path) {
    let out = muxo_core::platform::run(
        exe,
        [
            std::ffi::OsStr::new("a"),
            std::ffi::OsStr::new("-bso0"),
            std::ffi::OsStr::new("-bsp0"),
            archive.as_os_str(),
            dir.join("*").as_os_str(),
        ],
        Duration::from_secs(60),
    )
    .unwrap();
    assert_eq!(out.exit_code, Some(0), "{}", out.messages());
}

#[test]
fn the_7_zip_listing_keeps_names_inside_the_archive() {
    let text = "Path = English\r\nSize = 0\r\nModified = 2026-11-24 13:41:43.35\r\nAttributes = D\r\nEncrypted = -\r\n\r\n\
                Path = English\\Film.en.srt\r\nSize = 2\r\nModified = 2026-11-24 13:41:43.35\r\nAttributes = A\r\nEncrypted = -\r\n\r\n\
                Path = ..\\evil.srt\r\nSize = 1\r\n\r\n\
                Path = C:\\Windows\\evil.srt\r\nSize = 1\r\n\r\n\
                Path = /etc/evil.srt\r\nSize = 1\r\n\r\n\
                Path = Secret.srt\r\nSize = 9\r\nFolder = -\r\nEncrypted = +\r\n";
    let (entries, truncated) = folders::archive::parse_seven_zip_listing(text);
    assert!(!truncated);
    let names: Vec<(&str, bool, u64)> = entries
        .iter()
        .map(|e| (e.name.as_str(), e.is_dir, e.size))
        .collect();
    assert_eq!(
        names,
        [
            ("English", true, 0),
            ("English/Film.en.srt", false, 2),
            ("Secret.srt", false, 9)
        ]
    );
    assert!(entries[1].modified_ms > 0.0);
}

#[test]
fn a_7z_opens_like_a_folder_and_gives_its_subtitles() {
    let exe = seven_zip();
    let tmp = TempDir::new("seven-zip");
    tmp.file("src/Film.de.srt", 5);
    std::fs::write(tmp.0.join("src/Film.de.srt"), b"Hallo").unwrap();
    tmp.file("src/English/Film.en.srt", 2);
    tmp.dir("Subs");
    pack_7z(&exe, &tmp.0.join("src"), &tmp.0.join("Subs/film.7z"));

    let favorites = Mutex::new(Favorites::in_memory());
    let id = favorites
        .lock()
        .unwrap()
        .add(&tmp.0.join("Subs").to_string_lossy())
        .unwrap()
        .id;
    let lister = Lister::default();
    let root = folders::list_favorite_using(&favorites, &lister, id, "film.7z", Some(exe.clone()))
        .unwrap();
    assert!(root.in_archive);
    assert_eq!(
        names(&root),
        [
            ("English".to_owned(), EntryKind::Directory),
            ("Film.de.srt".to_owned(), EntryKind::Subtitle),
        ]
    );
    let english = folders::list_favorite_using(
        &favorites,
        &lister,
        id,
        "film.7z/English",
        Some(exe.clone()),
    )
    .unwrap();
    assert_eq!(
        names(&english),
        [("Film.en.srt".to_owned(), EntryKind::Subtitle)]
    );
    // Without 7-Zip it says what is missing.
    let without = folders::list_favorite_using(&favorites, &lister, id, "film.7z", None);
    assert!(
        matches!(without, Err(AppError::ToolNotFound(_))),
        "{without:?}"
    );

    let archive = tmp.0.join("Subs/film.7z");
    assert_eq!(
        folders::archive::read_entry(&archive, "Film.de.srt", Some(&exe)).unwrap(),
        b"Hallo"
    );
    assert!(matches!(
        folders::archive::read_entry(&archive, "missing.srt", Some(&exe)),
        Err(AppError::Io(_))
    ));
}

#[test]
fn a_7_zip_entry_is_cut_off_above_the_limit() {
    let exe = seven_zip();
    let tmp = TempDir::new("seven-zip-big");
    let big = usize::try_from(folders::archive::MAX_ENTRY_BYTES).unwrap() + 1;
    std::fs::create_dir_all(tmp.0.join("src")).unwrap();
    std::fs::write(tmp.0.join("src/huge.srt"), vec![0u8; big]).unwrap();
    pack_7z(&exe, &tmp.0.join("src"), &tmp.0.join("big.7z"));
    let archive = tmp.0.join("big.7z");
    // Refused by the size in the index...
    assert!(matches!(
        folders::archive::read_entry(&archive, "huge.srt", Some(&exe)),
        Err(AppError::InvalidInput(_))
    ));
    // ...and cut off while reading, should an index lie about it.
    let capped = muxo_core::platform::run_capped(
        &exe,
        [
            std::ffi::OsStr::new("e"),
            std::ffi::OsStr::new("-so"),
            archive.as_os_str(),
            std::ffi::OsStr::new("huge.srt"),
        ],
        Duration::from_secs(60),
        1024 * 1024,
    );
    assert!(
        matches!(capped, Err(AppError::InvalidInput(_))),
        "{capped:?}"
    );
}

/// The cases of the window's `folder-sidebar.test.ts` (opensLikeFolder, archiveHint) before D85:
/// folders and ZIP open, RAR and 7z only with 7-Zip, and an archive that does not says why.
#[test]
fn the_listing_says_which_entries_open_like_folders() {
    let dir = TempDir::new("openable");
    dir.dir("Season 1");
    dir.file("Subs.ZIP", 1);
    dir.file("subs.rar", 1);
    dir.file("subs.7Z", 1);
    dir.file("film.zip.mkv", 1);
    dir.file("a.srt", 1);
    let entry = |listing: &Listing, name: &str| {
        listing
            .entries
            .iter()
            .find(|e| e.name == name)
            .unwrap_or_else(|| panic!("{name} not listed"))
            .clone()
    };

    let without = folders::read_folder(&dir.0, &dir.0, None).unwrap();
    assert!(entry(&without, "Season 1").opens);
    assert!(entry(&without, "Subs.ZIP").opens);
    assert_eq!(entry(&without, "Subs.ZIP").closed_reason, None);
    let rar = entry(&without, "subs.rar");
    assert!(!rar.opens);
    assert_eq!(
        rar.closed_reason.as_deref(),
        Some("RAR and 7z open with 7-Zip, which was not found (Settings › Tools)")
    );
    assert!(!entry(&without, "film.zip.mkv").opens);
    assert_eq!(entry(&without, "a.srt").closed_reason, None);

    let seven_zip = dir.0.join("7z.exe");
    let with = folders::read_folder(&dir.0, &dir.0, Some(&seven_zip)).unwrap();
    assert!(entry(&with, "subs.rar").opens);
    assert!(entry(&with, "subs.7Z").opens);
    assert_eq!(entry(&with, "subs.7Z").closed_reason, None);
}
