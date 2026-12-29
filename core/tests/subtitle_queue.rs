//! What the window asks for added subtitles becomes the jobs of `subtitle_queue` (D68, D74, D251):
//! what is refused, and what a job carries. The jobs themselves run in `subtitle_process.rs`; here
//! they only wait. Needs mkvmerge.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::db::Db;
use muxo_core::external::{self, SubtitleStore};
use muxo_core::jobs::{JobContext, JobKind, JobManager};
use muxo_core::library::{self, FileStatus, LOOSE_ID, Library};
use muxo_core::subtitle_process::{self, ProcessQueued, ProcessRequest, ProcessSyncRequest};
use muxo_core::subtitle_queue::SubtitleQueue;
use muxo_core::subtitles::hi::HiRules;
use muxo_core::sync::{self, SyncRequest, SyncSettings};
use muxo_core::tools::{self, ToolLocator};
use muxo_core::{AppError, mkvmerge, platform};

const SRT: &str = "1\n00:00:01,000 --> 00:00:02,000\n[HUMMING] Hello.\n";

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A job that notes its parameters and waits for its cancel.
struct Waiting(&'static str, Arc<Mutex<Vec<serde_json::Value>>>);

impl JobKind for Waiting {
    fn kind(&self) -> &'static str {
        self.0
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        self.1.lock().unwrap().push(params.clone());
        loop {
            context.check_cancelled()?;
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

struct Setup {
    library: Mutex<Library>,
    tools: ToolLocator,
    film: String,
    track_id: u32,
    loose: String,
    jobs: JobManager,
    ran: Arc<Mutex<Vec<serde_json::Value>>>,
    /// Removed with the setup.
    _dir: TempDir,
}

/// A film with an added subtitle, and a subtitle without a video.
fn setup(name: &str) -> Setup {
    let dir = TempDir(
        std::env::temp_dir().join(format!("muxo-test-queue-{name}-{}", std::process::id())),
    );
    let _ = fs::remove_dir_all(&dir.0);
    fs::create_dir_all(&dir.0).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let film = dir.0.join("Film.mkv");
    fs::copy(root.join("tests/fixtures/movies/test-en-movie.mkv"), &film).unwrap();
    fs::write(dir.0.join("Film.en.srt"), SRT).unwrap();
    let loose = dir.0.join("Other.srt");
    fs::write(&loose, SRT).unwrap();

    // Nothing runs alass here; the queue only looks whether it is there.
    let alass = dir
        .0
        .join("tools/alass")
        .join(platform::executable_name(tools::ALASS.name));
    fs::create_dir_all(alass.parent().unwrap()).unwrap();
    fs::write(&alass, "").unwrap();

    let store = SubtitleStore::new(dir.0.join("data/subtitles"), true);
    let db = Arc::new(Db::open_in(&dir.0.join("data")).unwrap());
    let (library, _) = Library::load(Arc::clone(&db)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(vec![film.clone()]);
    let mkvmerge = platform::find_tool(&mkvmerge::TOOL, &[root]);
    let copy = external::import(
        mkvmerge.as_ref().unwrap(),
        &store.loose_root(),
        &loose,
        &loose,
        LOOSE_ID,
        None,
    )
    .unwrap();
    library::lock(&library).add_loose(vec![copy]);
    analysis::analyze_with_subtitles(
        &library,
        &added.to_analyze,
        &AnalysisTools {
            mkvmerge: mkvmerge.clone(),
            ffprobe: None,
        },
        Some(&store),
        1,
        &AtomicBool::new(false),
        |_, _| {},
    );
    let film = film.to_string_lossy().into_owned();
    let track_id = match &library::lock(&library).file(&film).unwrap().status {
        FileStatus::Ready { tracks, .. } => {
            tracks.iter().find(|t| t.external.is_some()).unwrap().id
        }
        other => panic!("not analysed: {other:?}"),
    };
    let ran = Arc::new(Mutex::new(Vec::new()));
    let kinds: Vec<Arc<dyn JobKind>> = vec![
        Arc::new(Waiting(subtitle_process::JOB_KIND, Arc::clone(&ran))),
        Arc::new(Waiting(sync::JOB_KIND, Arc::clone(&ran))),
    ];
    let loose = loose.to_string_lossy().into_owned();
    Setup {
        library,
        tools: ToolLocator::new(vec![dir.0.clone()]),
        film,
        track_id,
        loose,
        jobs: JobManager::start(db, kinds, |_| {}).unwrap(),
        ran,
        _dir: dir,
    }
}

impl Setup {
    fn queue(&self) -> SubtitleQueue<'_> {
        SubtitleQueue {
            library: &self.library,
            jobs: &self.jobs,
            tools: &self.tools,
            settings: SyncSettings::default(),
            rules: HiRules::default(),
        }
    }

    fn row(&self, path: &str, track_id: u32, engine: Option<&str>) -> ProcessRequest {
        ProcessRequest {
            path: path.to_owned(),
            track_id,
            remove_hi: true,
            sync: engine.map(|engine| ProcessSyncRequest {
                audio_track_id: None,
                engine: engine.to_owned(),
            }),
        }
    }

    /// The parameters of the first job of a kind, once it runs.
    fn started(&self) -> serde_json::Value {
        for _ in 0..2000 {
            if let Some(params) = self.ran.lock().unwrap().first() {
                return params.clone();
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("no job started");
    }
}

fn reason(row: &ProcessQueued) -> &str {
    assert_eq!(row.job, None);
    row.error.as_deref().unwrap()
}

#[test]
fn rows_that_cannot_be_queued_say_why_and_the_others_go_on() {
    let s = setup("rows");
    let rows = s.queue().process(&[
        s.row("/nowhere/Film.mkv", 1, None),
        s.row(&s.film, s.track_id, Some("no-engine")),
        s.row(&s.loose, LOOSE_ID, Some("alass")),
        s.row(&s.film, s.track_id, Some("alass")),
        s.row(&s.film, s.track_id, None),
        s.row(&s.loose, LOOSE_ID, None),
    ]);
    assert!(reason(&rows[0]).contains("not in the file list"));
    assert!(reason(&rows[1]).contains("no-engine"), "{:?}", rows[1]);
    // Without a video there is nothing to sync to (D116).
    assert!(rows[2].error.is_some());
    assert!(rows[3].job.is_some(), "{:?}", rows[3]);
    // The same subtitle again: the first job already has it.
    assert!(reason(&rows[4]).contains("already waits"));
    assert!(rows[5].job.is_some(), "{:?}", rows[5]);

    // The job carries what was set: the rules, the default audio track and the engine's values.
    let params = s.started();
    let engine = sync::engine("alass").unwrap();
    assert_eq!(params["sync"]["engine"], "alass");
    assert_eq!(params["sync"]["audioTrackId"], 1);
    assert_eq!(
        params["sync"]["values"],
        serde_json::to_value(sync::resolved_values(engine, None)).unwrap()
    );
    assert!(params["removeHi"].is_object());
    assert!(
        s.jobs
            .snapshot()
            .unwrap()
            .jobs
            .iter()
            .any(|job| job.title == "Process Other.srt")
    );
    s.stop();
}

#[test]
fn a_single_sync_checks_and_carries_the_same() {
    let s = setup("single");
    let request = SyncRequest {
        path: s.film.clone(),
        track_id: s.track_id,
        audio_track_id: None,
        engine: "alass".to_owned(),
    };
    s.queue().sync(&request).unwrap();
    let params = s.started();
    assert_eq!(params["audioTrackId"], 1);
    assert_eq!(params["engine"], "alass");
    let again = s.queue().sync(&request).unwrap_err().to_string();
    assert!(again.contains("already waits"), "{again}");
    // A row of the Subtitles tab is refused by it too.
    let rows = s.queue().process(&[s.row(&s.film, s.track_id, None)]);
    assert!(reason(&rows[0]).contains("already waits"));
    s.stop();
}

#[test]
fn an_audio_track_that_is_none_is_refused() {
    let s = setup("audio");
    let refused = s
        .queue()
        .sync(&SyncRequest {
            path: s.film.clone(),
            track_id: s.track_id,
            audio_track_id: Some(0),
            engine: "alass".to_owned(),
        })
        .unwrap_err()
        .to_string();
    assert!(refused.contains("no audio track"), "{refused}");
    assert!(s.jobs.snapshot().unwrap().jobs.is_empty());
}

impl Setup {
    fn stop(&self) {
        self.jobs.cancel_kind(subtitle_process::JOB_KIND).unwrap();
        self.jobs.cancel_kind(sync::JOB_KIND).unwrap();
    }
}
