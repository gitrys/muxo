//! Subtitles in the Subtitles tab without a video (D116): copied into `loose-subtitles/`, kept
//! over a restart, the HI removal of the Subtitles tab's job saved next to the user's file as
//! `<name>.no-hi.srt` (never over another file), no sync. Needs mkvmerge (Tools view, tools/ or
//! MUXO_MKVMERGE).

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use muxo_core::db::{self, Db};
use muxo_core::external::{self, SubtitleStore};
use muxo_core::jobs::{Job, JobKind, JobManager, JobState, JobsSnapshot};
use muxo_core::library::{self, LOOSE_ID, Library, LibrarySnapshot};
use muxo_core::subtitle_process::{self, ProcessKind, ProcessParams, ProcessSync};
use muxo_core::subtitles::hi::HiRules;
use muxo_core::tools::ToolLocator;
use muxo_core::{AppError, mkvmerge, platform};

const WAIT: Duration = Duration::from_secs(60);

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

fn mkvmerge() -> PathBuf {
    platform::find_tool(&mkvmerge::TOOL, &[repo_root()]).unwrap_or_else(|e| {
        panic!("{e} These tests need mkvmerge: put MKVToolNix into tools/mkvtoolnix/.")
    })
}

/// Ten cues; every other one is an HI line only, every third has an HI part.
fn with_hi() -> String {
    (0..10)
        .map(|i| {
            let text = match i % 3 {
                0 => "[DOOR CREAKS]\nLine Grüße".to_owned(),
                1 => format!("Line {i}"),
                _ => "(sighs) Line".to_owned(),
            };
            format!(
                "{}\n00:00:{:02},000 --> 00:00:{:02},500\n{text}\n",
                i + 1,
                i * 3,
                i * 3 + 2
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn clean() -> String {
    "1\n00:00:01,000 --> 00:00:02,000\nHello\n\n2\n00:00:03,000 --> 00:00:04,000\nWorld\n"
        .to_owned()
}

struct Setup {
    library: Arc<Mutex<Library>>,
    store: SubtitleStore,
    original: PathBuf,
    jobs: JobManager,
    snapshots: Receiver<JobsSnapshot>,
}

/// `media/Film.en.srt` with `content`, added without a video, and the processing job running on
/// the same list.
fn setup(dir: &Path, content: &str) -> Setup {
    let media = dir.join("media");
    fs::create_dir_all(&media).unwrap();
    let original = media.join("Film.en.srt");
    fs::write(&original, content).unwrap();
    let store = SubtitleStore::new(dir.join("data/subtitles"), true);
    let db = Arc::new(Db::open_in(&dir.join("data")).unwrap());
    let (library, _) = Library::load(Arc::clone(&db)).unwrap();
    let library = Arc::new(Mutex::new(library));
    add(&library, &store, &original);
    let notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync> = Arc::new(|_| {});
    let kinds: Vec<Arc<dyn JobKind>> = vec![Arc::new(ProcessKind::new(
        Arc::clone(&library),
        Arc::new(ToolLocator::new(vec![repo_root()])),
        dir.join("data/temp"),
        notify,
    ))];
    let (sender, snapshots) = mpsc::channel();
    let jobs = JobManager::start(db, kinds, move |snapshot| {
        let _ = sender.send(snapshot);
    })
    .unwrap();
    Setup {
        library,
        store,
        original,
        jobs,
        snapshots,
    }
}

/// Adds `original` without a video, as `add_loose_subtitles` does; true if it was taken.
fn add(library: &Mutex<Library>, store: &SubtitleStore, original: &Path) -> bool {
    let subtitle = external::import(
        &mkvmerge(),
        &store.loose_root(),
        original,
        original,
        LOOSE_ID,
        None,
    )
    .unwrap();
    let taken = library::lock(library).add_loose(vec![subtitle.clone()]);
    if taken.is_empty() {
        external::remove_copy(&subtitle);
    }
    !taken.is_empty()
}

impl Setup {
    fn key(&self) -> String {
        self.original.to_string_lossy().into_owned()
    }

    fn params(&self, sync: bool) -> ProcessParams {
        ProcessParams {
            path: self.key(),
            track_id: LOOSE_ID,
            remove_hi: Some(HiRules::default()),
            sync: sync.then(|| {
                let engine = muxo_core::sync::engine("alass").unwrap();
                ProcessSync {
                    audio_track_id: 0,
                    engine: engine.id.to_owned(),
                    values: muxo_core::sync::resolved_values(engine, None),
                    reject_implausible: true,
                    keep_audio: muxo_core::sync::AudioKeeping::default(),
                }
            }),
        }
    }

    fn process(&self, sync: bool) -> Job {
        let params = self.params(sync);
        let id = self
            .jobs
            .enqueue_for_track(
                subtitle_process::JOB_KIND,
                "Process",
                Some(&params.path),
                Some(params.track_id),
                &params,
            )
            .unwrap();
        let deadline = Instant::now() + WAIT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let snapshot = self
                .snapshots
                .recv_timeout(left)
                .unwrap_or_else(|_| panic!("job {id} did not end"));
            if let Some(job) = snapshot.jobs.into_iter().find(|j| j.id == id)
                && !matches!(job.state, JobState::Queued | JobState::Running)
            {
                return job;
            }
        }
    }

    fn row(&self) -> library::LooseRow {
        library::lock(&self.library)
            .snapshot()
            .loose_subtitles
            .into_iter()
            .find(|r| r.path == self.key())
            .unwrap()
    }

    fn copy(&self) -> PathBuf {
        PathBuf::from(&self.row().track.external.unwrap().path)
    }
}

/// What "Add subtitles" in the Subtitles tab takes without a video (D116): SRT files not listed
/// yet, each once; the others are named with the reason.
#[test]
fn only_new_srt_files_are_taken_without_a_video() {
    let dir = TempDir::new("loose-import");
    let media = dir.0.join("media");
    fs::create_dir_all(&media).unwrap();
    let path = |name: &str| media.join(name).to_string_lossy().into_owned();
    fs::write(media.join("New.en.srt"), clean()).unwrap();
    fs::write(media.join("Listed.en.srt"), clean()).unwrap();
    fs::write(
        media.join("Styled.en.ass"),
        "[Script Info]
",
    )
    .unwrap();
    let store = SubtitleStore::new(dir.0.join("data/subtitles"), true);

    let (added, failed) = external::import_loose(
        &mkvmerge(),
        &store.loose_root(),
        vec![
            path("New.en.srt"),
            path("New.en.srt"),
            path("Styled.en.ass"),
            path("Listed.en.srt"),
        ],
        &[path("Listed.en.srt")],
        None,
    );

    assert_eq!(added.len(), 1);
    assert_eq!(added[0].original, path("New.en.srt"));
    let reasons: Vec<(String, &str)> = failed
        .iter()
        .map(|f| (f.path.clone(), f.reason.as_str()))
        .collect();
    assert_eq!(
        reasons,
        vec![
            (path("New.en.srt"), "in the list already"),
            (
                path("Styled.en.ass"),
                "only SRT subtitles can be worked on without a video (HI removal)"
            ),
            (path("Listed.en.srt"), "in the list already"),
        ]
    );
}

#[test]
fn the_table_of_loose_subtitles_is_made() {
    let dir = TempDir::new("loose-table");
    let db = Db::open_in(&dir.0).unwrap();
    assert_eq!(db::schema_version(&db, "loose_subtitles").unwrap(), 1);
}

#[test]
fn a_loose_subtitle_is_copied_kept_over_a_restart_and_removed_without_the_users_file() {
    let dir = TempDir::new("loose-keep");
    let s = setup(&dir.0, &with_hi());
    let row = s.row();
    assert_eq!(row.track.id, LOOSE_ID);
    assert_eq!(row.track.cues, Some(10));
    assert!(row.check.srt);
    assert_eq!(row.check.process_blocked, None);
    assert_eq!(row.check.cues_blocked, None);
    assert_eq!(
        row.check.restore_blocked.as_deref(),
        Some("Unchanged since it was added.")
    );
    assert_eq!(row.saved_to, None);
    let copy = s.copy();
    assert!(
        copy.starts_with(dir.0.join("data/loose-subtitles")),
        "{copy:?}"
    );
    assert!(external::backup_of(&copy).is_file());
    // The copy is what the cue list and the HI preview read.
    assert_eq!(
        library::lock(&s.library)
            .subtitle_copy(&s.key(), LOOSE_ID)
            .unwrap()
            .0,
        copy
    );
    assert!(
        library::lock(&s.library)
            .subtitle_copy(&s.key(), LOOSE_ID + 1)
            .is_err()
    );
    // Not twice.
    assert!(!add(&s.library, &s.store, &s.original));
    assert_eq!(
        library::lock(&s.library).snapshot().loose_subtitles.len(),
        1
    );
    s.jobs.shutdown();

    // Over a restart.
    let db = Arc::new(Db::open_in(&dir.0.join("data")).unwrap());
    let (mut library, _) = Library::load(db).unwrap();
    assert_eq!(library.loose_paths(), vec![s.original.clone()]);
    assert_eq!(library.snapshot().warning, None);

    let removed = library.remove_loose(&s.key()).unwrap();
    external::remove_copy(&removed);
    assert!(!copy.exists());
    assert!(s.original.is_file(), "the user's file stays");
    let db = Arc::new(Db::open_in(&dir.0.join("data")).unwrap());
    let (library, _) = Library::load(db).unwrap();
    assert!(library.loose_paths().is_empty());
}

/// A name next to the user's file that cannot be checked is not free (DS B8): `exists()` said
/// "not there" for any error, and the rename after it replaces what is there.
#[test]
fn a_name_for_the_result_that_cannot_be_checked_is_not_taken_as_free() {
    let original = PathBuf::from(format!("films{}out", char::from(0))).join("Film.en.srt");
    let refused = subtitle_process::loose_target(&original, None);
    assert!(
        matches!(&refused, Err(AppError::Io(m)) if m.contains("could not check whether")),
        "{refused:?}"
    );
}

/// The name is taken before saving; a save that fails gives it back, so no empty file stays next
/// to the user's (DS B8).
#[test]
fn a_failed_first_save_leaves_no_reserved_name_behind() {
    let dir = TempDir::new("loose-reserve");
    let original = dir.0.join("Film.en.srt");
    fs::write(&original, "x").unwrap();

    let target = subtitle_process::loose_target(&original, None).unwrap();
    assert!(target.reserved);
    assert_eq!(target.path, dir.0.join("Film.en.no-hi.srt"));
    assert!(target.path.is_file(), "the name is held at once");

    let missing_copy = dir.0.join("no such copy.srt");
    assert!(subtitle_process::save_loose(&original, &missing_copy, &target).is_err());
    assert!(!target.path.exists(), "the reserved name is given back");
    assert_eq!(fs::read_to_string(&original).unwrap(), "x");
}

#[test]
fn hi_removal_without_a_video_is_saved_next_to_the_file_never_over_another() {
    let dir = TempDir::new("loose-save");
    let s = setup(&dir.0, &with_hi());
    // A file of the user's with the name Muxo would take.
    let users = s.original.with_file_name("Film.en.no-hi.srt");
    fs::write(&users, "mine").unwrap();

    let job = s.process(false);
    assert_eq!(job.state, JobState::Succeeded, "{job:?}");
    assert_eq!(
        job.message.as_deref(),
        Some("Removed HI from Film.en.srt: 7 of 10 cues changed. Saved as Film.en.no-hi.2.srt.")
    );
    let saved = s.original.with_file_name("Film.en.no-hi.2.srt");
    let text = fs::read_to_string(&saved).unwrap();
    assert!(
        !text.contains("[DOOR CREAKS]") && !text.contains("(sighs)"),
        "{text}"
    );
    assert!(text.contains("Line Grüße"), "UTF-8: {text}");
    assert_eq!(fs::read_to_string(&users).unwrap(), "mine");
    assert_eq!(fs::read_to_string(&s.original).unwrap(), with_hi());
    let row = s.row();
    assert_eq!(
        row.saved_to.as_deref(),
        Some(saved.to_string_lossy().as_ref())
    );
    assert_eq!(row.check.restore_blocked, None);
    // Nothing half-written left.
    let leftovers: Vec<_> = fs::read_dir(s.original.parent().unwrap())
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(".muxo-part"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");

    // Again: Muxo's own file is replaced, no third one.
    fs::write(&saved, "old").unwrap();
    let job = s.process(false);
    assert_eq!(job.state, JobState::Succeeded, "{job:?}");
    assert_eq!(
        job.message.as_deref(),
        Some("No HI found in Film.en.srt. Saved as Film.en.no-hi.2.srt.")
    );
    assert_eq!(fs::read_to_string(&saved).unwrap(), text);
    assert!(!s.original.with_file_name("Film.en.no-hi.3.srt").exists());

    // "Restore original" puts the copy back; the saved file stays.
    let subtitle = library::lock(&s.library)
        .subtitle_of(&s.key(), LOOSE_ID)
        .unwrap();
    let restored = external::restore(&subtitle, None).unwrap();
    library::lock(&s.library)
        .external_restored(&s.key(), LOOSE_ID, restored)
        .unwrap();
    assert_eq!(fs::read_to_string(s.copy()).unwrap(), with_hi());
    assert_eq!(
        s.row().check.restore_blocked.as_deref(),
        Some("Unchanged since it was added.")
    );
    assert!(saved.is_file());
    s.jobs.shutdown();
}

#[test]
fn a_clean_subtitle_without_a_video_saves_nothing_also_the_second_time() {
    let dir = TempDir::new("loose-clean");
    let s = setup(&dir.0, &clean());
    for _ in 0..2 {
        let job = s.process(false);
        assert_eq!(job.state, JobState::Succeeded, "{job:?}");
        assert_eq!(
            job.message.as_deref(),
            Some("No HI found in Film.en.srt. Nothing to save: it is as it was added.")
        );
    }
    assert!(!s.original.with_file_name("Film.en.no-hi.srt").exists());
    assert_eq!(s.row().saved_to, None);
    s.jobs.shutdown();
}

#[test]
fn a_sync_without_a_video_is_refused() {
    let dir = TempDir::new("loose-sync");
    let s = setup(&dir.0, &with_hi());
    let job = s.process(true);
    assert_eq!(job.state, JobState::Failed, "{job:?}");
    let error = job.error.unwrap_or_default();
    assert!(error.contains("A sync needs a video"), "{error}");
    assert_eq!(fs::read_to_string(s.copy()).unwrap(), with_hi());
    assert!(!s.original.with_file_name("Film.en.no-hi.srt").exists());
    s.jobs.shutdown();
}

#[test]
fn the_tidy_up_on_start_keeps_the_copies_of_listed_loose_subtitles() {
    let dir = TempDir::new("loose-orphans");
    let s = setup(&dir.0, &with_hi());
    let kept = s.copy().parent().unwrap().to_path_buf();
    let orphan = s.store.loose_root().join("Gone_00000000");
    fs::create_dir_all(&orphan).unwrap();
    let listed = library::lock(&s.library).loose_paths();
    assert_eq!(external::remove_orphans(&s.store.loose_root(), &listed), 1);
    assert!(kept.is_dir());
    assert!(!orphan.exists());
    s.jobs.shutdown();
}

/// Cleaning up after HI removal of a loose subtitle on a server that is off does not hold up
/// Muxo's start (D161 addendum): its part file lies beside the subtitle, here on a test address
/// nobody answers (TEST-NET-1), where Windows waits about 40 s.
#[cfg(windows)]
#[test]
fn cleaning_up_beside_a_loose_subtitle_on_a_server_that_is_off_does_not_wait() {
    let dir = TempDir::new("loose-recover-unreachable");
    let local = dir.0.join("Film.en.srt");
    fs::write(&local, clean()).unwrap();
    let store = SubtitleStore::new(dir.0.join("data/subtitles"), true);
    let mut subtitle = external::import(
        &mkvmerge(),
        &store.loose_root(),
        &local,
        &local,
        LOOSE_ID,
        None,
    )
    .unwrap();
    let unreachable = r"\\192.0.2.1\films\Film.en.srt";
    subtitle.original = unreachable.to_owned();
    let library = Arc::new(Mutex::new(Library::in_memory()));
    assert_eq!(library::lock(&library).add_loose(vec![subtitle]).len(), 1);
    let kind = ProcessKind::new(
        library,
        Arc::default(),
        dir.0.join("data/temp"),
        Arc::new(|_| {}),
    );
    let params = ProcessParams {
        path: unreachable.to_owned(),
        track_id: LOOSE_ID,
        remove_hi: Some(HiRules::default()),
        sync: None,
    };
    let started = Instant::now();
    kind.recover(&serde_json::to_value(&params).unwrap())
        .unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "it waited {:?}",
        started.elapsed()
    );
}
