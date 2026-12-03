//! The Subtitles tab's job (D74) for real, through the job system: remove HI from Muxo's copy of
//! an added subtitle, then sync it with alass. The film hums exactly during the cues (as in
//! `sync.rs`), every third cue starts with "[HUMMING]". Needs mkvmerge, ffmpeg and alass (Tools
//! view, tools/ or the MUXO_* variables).

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::db::Db;
use muxo_core::external::SubtitleStore;
use muxo_core::jobs::{Job, JobKind, JobManager, JobOutcome, JobState, JobsSnapshot};
use muxo_core::library::{self, FileStatus, Library, LibrarySnapshot};
use muxo_core::mkvmerge::Track;
use muxo_core::subtitle_process::{self, ProcessKind, ProcessParams, ProcessSync};
use muxo_core::subtitles::hi::HiRules;
use muxo_core::subtitles::{drift, srt};
use muxo_core::sync;
use muxo_core::tools::{self, ToolLocator};
use muxo_core::{AppError, mkvmerge, platform};

const WAIT: Duration = Duration::from_secs(120);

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

fn locator() -> ToolLocator {
    let locator = ToolLocator::new(vec![repo_root()]);
    locator.find(&tools::ALASS).unwrap_or_else(|e| {
        panic!(
            "{e} These tests need alass: install it in the Tools view, or put it into tools/alass/."
        )
    });
    locator
}

/// Where the 30 cues start, in ms: uneven gaps, so there is one best fit.
fn starts() -> Vec<i64> {
    (0..30).map(|i| 5000 + i * 7000 + (i % 3) * 900).collect()
}

fn ts(ms: i64) -> String {
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3_600_000,
        ms % 3_600_000 / 60_000,
        ms % 60_000 / 1000,
        ms % 1000
    )
}

/// The cues with `shift(i)` added to cue i; every third starts with an HI line.
fn subtitle(shift: impl Fn(usize) -> i64) -> String {
    starts()
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let s = s + shift(i);
            let hi = if i % 3 == 0 { "[HUMMING]\n" } else { "" };
            format!(
                "{}\n{} --> {}\n{hi}Line {} Grüße\n",
                i + 1,
                ts(s),
                ts(s + 2500),
                i + 1
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `media/Film.mkv`: only audio, humming during the cues at [`starts`].
fn film(dir: &Path) -> PathBuf {
    let media = dir.join("media");
    fs::create_dir_all(&media).unwrap();
    let film = media.join("Film.mkv");
    let hum: Vec<String> = starts()
        .iter()
        .map(|s| {
            let s = *s as f64 / 1000.0;
            format!("between(t,{s},{})", s + 2.5)
        })
        .collect();
    let expression = format!(
        "aevalsrc='0.6*sin(2*PI*300*t)*sin(2*PI*5*t)*({})':s=16000:d=215",
        hum.join("+")
    );
    let ffmpeg = platform::find_tool(&tools::FFMPEG, &[repo_root()]).unwrap();
    let out = platform::run(
        &ffmpeg,
        [
            "-nostdin".as_ref(),
            "-v".as_ref(),
            "error".as_ref(),
            "-f".as_ref(),
            "lavfi".as_ref(),
            "-i".as_ref(),
            expression.as_ref(),
            "-c:a".as_ref(),
            "flac".as_ref(),
            film.as_os_str(),
        ],
        Duration::from_secs(120),
    )
    .unwrap();
    assert_eq!(out.exit_code, Some(0), "{}", out.messages());
    film
}

/// The film with `subtitle` next to it, added as Muxo adds it, and a job system running the
/// processing job on the same library.
struct Setup {
    library: Arc<Mutex<Library>>,
    film: PathBuf,
    track_id: u32,
    copy: PathBuf,
    jobs: JobManager,
    snapshots: Receiver<JobsSnapshot>,
}

fn setup(dir: &Path, subtitle: &str) -> Setup {
    let film = film(dir);
    fs::write(film.with_file_name("Film.en.srt"), subtitle).unwrap();
    let store = SubtitleStore::new(dir.join("data/subtitles"), true);
    let db = Arc::new(Db::open_in(&dir.join("data")).unwrap());
    let (library, _) = Library::load(Arc::clone(&db)).unwrap();
    let library = Arc::new(Mutex::new(library));
    let added = library::lock(&library).add_pending(vec![film.clone()]);
    analysis::analyze_with_subtitles(
        &library,
        &added.to_analyze,
        &AnalysisTools {
            mkvmerge: platform::find_tool(&mkvmerge::TOOL, &[repo_root()]),
            ffprobe: None,
        },
        Some(&store),
        1,
        &AtomicBool::new(false),
        |_, _, _| {},
    );
    let (track_id, copy) = {
        let tracks = tracks_of(&library, &film);
        let track = tracks.iter().find(|t| t.external.is_some()).unwrap();
        (
            track.id,
            PathBuf::from(&track.external.as_ref().unwrap().path),
        )
    };
    let notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync> = Arc::new(|_| {});
    let tools = Arc::new(locator());
    let kinds: Vec<Arc<dyn JobKind>> = vec![
        Arc::new(ProcessKind::new(
            Arc::clone(&library),
            Arc::clone(&tools),
            dir.join("data/temp"),
            Arc::clone(&notify),
        )),
        // The single sync of the track table (D68), to check what it reports (D82).
        Arc::new(sync::SyncKind::new(
            Arc::clone(&library),
            tools,
            dir.join("data/temp"),
            notify,
        )),
    ];
    let (sender, snapshots) = mpsc::channel();
    let jobs = JobManager::start(db, kinds, move |snapshot| {
        let _ = sender.send(snapshot);
    })
    .unwrap();
    Setup {
        library,
        film,
        track_id,
        copy,
        jobs,
        snapshots,
    }
}

fn tracks_of(library: &Mutex<Library>, film: &Path) -> Vec<Track> {
    match &library::lock(library)
        .file(&film.to_string_lossy())
        .unwrap()
        .status
    {
        FileStatus::Ready { tracks, .. } => tracks.clone(),
        other => panic!("not analysed: {other:?}"),
    }
}

impl Setup {
    fn params(&self, hi: bool, sync: Option<bool>) -> ProcessParams {
        ProcessParams {
            path: self.film.to_string_lossy().into_owned(),
            track_id: self.track_id,
            remove_hi: hi.then(HiRules::default),
            sync: sync.map(|reject_implausible| {
                let engine = sync::engine("alass").unwrap();
                ProcessSync {
                    audio_track_id: 0,
                    engine: engine.id.to_owned(),
                    values: sync::resolved_values(engine, None),
                    reject_implausible,
                    keep_audio: sync::AudioKeeping::default(),
                }
            }),
        }
    }

    fn enqueue(&self, params: &ProcessParams) -> u32 {
        self.jobs
            .enqueue_for_track(
                subtitle_process::JOB_KIND,
                "Process",
                Some(&params.path),
                Some(params.track_id),
                params,
            )
            .unwrap()
    }

    /// Waits until job `id` has ended and returns it.
    fn ended(&self, id: u32) -> Job {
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

    fn track(&self) -> Track {
        tracks_of(&self.library, &self.film)
            .into_iter()
            .find(|t| t.id == self.track_id)
            .unwrap()
    }
}

/// How far each cue of `copy` is from where the audio hums.
fn misses(copy: &Path) -> Vec<i64> {
    srt::parse(&fs::read_to_string(copy).unwrap())
        .iter()
        .zip(starts())
        .map(|(cue, s)| (drift::timestamp_ms(&cue.start) - s).abs())
        .collect()
}

#[test]
fn hi_alone_is_removed_from_the_copy_and_the_original_stays() {
    let dir = TempDir::new("process-hi");
    let original = subtitle(|_| 0);
    let s = setup(&dir.0, &original);
    let job = s.ended(s.enqueue(&s.params(true, None)));

    assert_eq!(job.state, JobState::Succeeded, "{job:?}");
    assert_eq!(job.track, Some(s.track_id));
    assert_eq!(
        job.message.as_deref(),
        Some("Removed HI from Film.en.srt: 10 of 30 cues changed.")
    );
    // Without a sync there is nothing to tell beyond "succeeded" (D82).
    assert_eq!(job.outcome, None);
    let copy = fs::read_to_string(&s.copy).unwrap();
    assert!(!copy.contains("[HUMMING]"), "{copy}");
    assert!(copy.contains("Line 1 Grüße"));
    assert_eq!(srt::parse(&copy).len(), 30);
    let track = s.track();
    assert_eq!(track.cues, Some(30));
    assert_eq!(
        track.external.as_ref().unwrap().charset.as_deref(),
        Some("UTF-8")
    );
    assert_eq!(
        fs::read_to_string(s.film.with_file_name("Film.en.srt")).unwrap(),
        original,
        "the user's file stays"
    );
    s.jobs.shutdown();
}

#[test]
fn hi_and_sync_run_in_one_job() {
    let dir = TempDir::new("process-hi-sync");
    let s = setup(&dir.0, &subtitle(|_| 2000));
    let job = s.ended(s.enqueue(&s.params(true, Some(true))));

    assert_eq!(job.state, JobState::Succeeded, "{job:?}");
    assert_eq!(job.outcome, Some(JobOutcome::SyncEnded { applied: true }));
    let message = job.message.unwrap();
    assert!(
        message.starts_with("Removed HI from Film.en.srt: 10 of 30 cues changed. Synced"),
        "{message}"
    );
    assert!(message.contains("shifted by"), "{message}");
    assert!(!fs::read_to_string(&s.copy).unwrap().contains("[HUMMING]"));
    assert!(
        misses(&s.copy).iter().all(|m| *m <= 50),
        "{:?}",
        misses(&s.copy)
    );
    assert!(!dir.0.join("data/temp/subtitle-process").exists());
    s.jobs.shutdown();
}

#[test]
fn a_refused_sync_keeps_the_hi_step() {
    let dir = TempDir::new("process-refused");
    // The first half 2 s late, the second 12 s: alass fits both, the check refuses it.
    let original = subtitle(|i| if i < 15 { 2000 } else { 12_000 });
    let s = setup(&dir.0, &original);
    let job = s.ended(s.enqueue(&s.params(true, Some(true))));

    assert_eq!(job.state, JobState::Succeeded, "{job:?}");
    // The window learns of the refusal from the outcome, not from the words (D82).
    assert_eq!(job.outcome, Some(JobOutcome::SyncEnded { applied: false }));
    let message = job.message.unwrap();
    assert!(message.contains("Not applied"), "{message}");
    let copy = fs::read_to_string(&s.copy).unwrap();
    assert!(!copy.contains("[HUMMING]"), "HI stays removed");
    let timing =
        |text: &str| -> Vec<String> { srt::parse(text).into_iter().map(|c| c.start).collect() };
    assert_eq!(timing(&copy), timing(&original), "the timing stays");
    s.jobs.shutdown();
}

/// The single sync (D68) tells whether its result was taken as a field, like the batch (D82).
#[test]
fn a_single_sync_reports_whether_it_was_applied() {
    let dir = TempDir::new("process-single-sync");
    let s = setup(&dir.0, &subtitle(|_| 2000));
    let engine = sync::engine("alass").unwrap();
    let params = sync::SyncParams {
        path: s.film.to_string_lossy().into_owned(),
        track_id: s.track_id,
        audio_track_id: 0,
        engine: engine.id.to_owned(),
        values: sync::resolved_values(engine, None),
        reject_implausible: true,
        keep_audio: sync::AudioKeeping::default(),
    };
    let id = s
        .jobs
        .enqueue_for_track(
            sync::JOB_KIND,
            "Sync",
            Some(&params.path),
            Some(params.track_id),
            &params,
        )
        .unwrap();
    let job = s.ended(id);

    assert_eq!(job.state, JobState::Succeeded, "{job:?}");
    assert_eq!(job.outcome, Some(JobOutcome::SyncEnded { applied: true }));
    assert!(job.message.unwrap().contains("shifted by"));
    s.jobs.shutdown();
}

#[test]
fn a_stop_leaves_no_half_written_copy() {
    let dir = TempDir::new("process-stop");
    let s = setup(&dir.0, &subtitle(|_| 2000));
    let id = s.enqueue(&s.params(true, Some(true)));
    // Asked to stop at once: queued or running, it ends cancelled.
    assert_eq!(s.jobs.cancel_kind(subtitle_process::JOB_KIND).unwrap(), 1);
    let job = s.ended(id);
    assert_eq!(job.state, JobState::Cancelled, "{job:?}");
    // The copy is whole: the original cues, with or without the HI step.
    assert_eq!(srt::parse(&fs::read_to_string(&s.copy).unwrap()).len(), 30);
    assert!(!s.copy.with_extension("srt.muxo-part").exists());
    assert!(!dir.0.join("data/temp/subtitle-process").exists());
    s.jobs.shutdown();
}

/// "Add folder…" and dropping on the tab (D74): subtitles from folders and their subfolders, in
/// name order; given files that are no subtitles are counted, files in folders are not.
#[test]
fn subtitle_files_are_found_in_folders_and_others_counted() {
    let dir = TempDir::new("process-files");
    let season = dir.0.join("Season 1");
    fs::create_dir_all(season.join("extra")).unwrap();
    for name in ["b.E02.srt", "A.E01.SRT", "notes.txt", "extra/c.ass"] {
        fs::write(season.join(name), "").unwrap();
    }
    let loose = dir.0.join("loose.vtt");
    let video = dir.0.join("film.mkv");
    fs::write(&loose, "").unwrap();
    fs::write(&video, "").unwrap();

    let found = muxo_core::sidecar::subtitle_files(&[season.clone(), loose.clone(), video]);
    assert_eq!(
        found.files,
        vec![
            season.join("A.E01.SRT"),
            season.join("b.E02.srt"),
            season.join("extra").join("c.ass"),
            loose
        ]
    );
    assert_eq!(found.skipped, 1);
}

#[test]
fn only_added_srt_subtitles_with_something_to_do_are_taken() {
    let dir = TempDir::new("process-check");
    let s = setup(&dir.0, &subtitle(|_| 0));
    let tracks = tracks_of(&s.library, &s.film);
    let id = s.track_id;
    assert!(subtitle_process::check(&tracks, id, true, None).is_ok());
    assert!(subtitle_process::check(&tracks, id, false, Some(0)).is_ok());
    assert!(matches!(
        subtitle_process::check(&tracks, id, false, None),
        Err(AppError::InvalidInput(_))
    ));
    // The film's own audio track is no added subtitle.
    assert!(matches!(
        subtitle_process::check(&tracks, 0, true, None),
        Err(AppError::InvalidInput(_))
    ));

    // An added ASS subtitle: no HI removal or sync.
    let ass = dir.0.join("copy.ass");
    fs::write(&ass, "[Script Info]\n").unwrap();
    let mut as_ass = tracks.clone();
    let track = as_ass.iter_mut().find(|t| t.id == id).unwrap();
    track.external.as_mut().unwrap().path = ass.to_string_lossy().into_owned();
    let refused = subtitle_process::check(&as_ass, id, true, None).unwrap_err();
    assert!(refused.to_string().contains("SRT"), "{refused}");

    // Muxo's copy is gone.
    fs::remove_file(&s.copy).unwrap();
    assert!(matches!(
        subtitle_process::check(&tracks, id, true, None),
        Err(AppError::InvalidState(_))
    ));
    s.jobs.shutdown();
}
