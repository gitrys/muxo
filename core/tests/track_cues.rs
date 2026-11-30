//! "View cues…" (D97): the cues of a subtitle track of the file are read out by a job into a
//! cache that a changed file or a new start of Muxo leaves behind; which tracks have no cues to
//! show, and why.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::db::Db;
use muxo_core::jobs::{Job, JobKind, JobManager, JobState};
use muxo_core::library::{self, FileStatus, Library};
use muxo_core::mkvmerge::{ExternalSource, Track, TrackKind};
use muxo_core::tools::ToolLocator;
use muxo_core::track_cues::{self, CuesKind, CuesParams};
use muxo_core::{extract, platform, tools};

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

fn tool(tool: &platform::Tool) -> PathBuf {
    platform::find_tool(tool, &[repo_root()])
        .unwrap_or_else(|e| panic!("{e} These tests need it, see tests/fixtures/README.md."))
}

/// A copy of the fixture in `dir`, with its tracks.
fn copy_of(dir: &Path, relative: &str) -> (PathBuf, Vec<Track>) {
    let video = dir.join(Path::new(relative).file_name().unwrap());
    fs::copy(repo_root().join("tests/fixtures").join(relative), &video).unwrap();
    let tools = AnalysisTools {
        mkvmerge: Ok(tool(&muxo_core::mkvmerge::TOOL)),
        ffprobe: Some(tool(&tools::FFPROBE)),
    };
    let tracks = analysis::analyze_file(&tools, &video, None).unwrap();
    (video, tracks)
}

fn first_srt(tracks: &[Track]) -> Track {
    tracks
        .iter()
        .find(|t| t.kind == TrackKind::Subtitles && t.codec == "SubRip/SRT")
        .unwrap()
        .clone()
}

/// Runs one `subtitle-cues` job on track `track_id` of `video`, with the cache in `cache`.
fn run_job(dir: &Path, video: &Path, track_id: u32, cache: &Path) -> Job {
    let db = Arc::new(Db::open_in(&dir.join("data")).unwrap());
    let (library, _) = Library::load(Arc::clone(&db)).unwrap();
    let library = Arc::new(Mutex::new(library));
    let added = library::lock(&library).add_pending(vec![video.to_path_buf()]);
    analysis::analyze_with_subtitles(
        &library,
        &added.to_analyze,
        &AnalysisTools {
            mkvmerge: Ok(tool(&muxo_core::mkvmerge::TOOL)),
            ffprobe: Some(tool(&tools::FFPROBE)),
        },
        None,
        1,
        &AtomicBool::new(false),
        |_, _, _| {},
    );
    assert!(matches!(
        library::lock(&library)
            .file(&video.to_string_lossy())
            .unwrap()
            .status,
        FileStatus::Ready { .. }
    ));
    let kinds: Vec<Arc<dyn JobKind>> = vec![Arc::new(CuesKind::new(
        Arc::clone(&library),
        Arc::new(ToolLocator::new(vec![repo_root()])),
        cache.to_path_buf(),
    ))];
    let (sender, snapshots) = mpsc::channel();
    let jobs = JobManager::start(db, kinds, move |snapshot| {
        let _ = sender.send(snapshot);
    })
    .unwrap();
    let params = CuesParams {
        path: video.to_string_lossy().into_owned(),
        track_id,
    };
    let id = jobs
        .enqueue_for_track(
            track_cues::JOB_KIND,
            "Read cues",
            Some(&params.path),
            Some(track_id),
            &params,
        )
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(120);
    let job = loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let snapshot = snapshots
            .recv_timeout(left)
            .unwrap_or_else(|_| panic!("job {id} did not end"));
        if let Some(job) = snapshot.jobs.into_iter().find(|j| j.id == id)
            && !matches!(job.state, JobState::Queued | JobState::Running)
        {
            break job;
        }
    };
    jobs.shutdown();
    job
}

#[test]
fn the_job_reads_a_track_into_the_cache_as_export_would() {
    let dir = TempDir::new("cues-job");
    let (video, tracks) = copy_of(&dir.0, "edge/real-world-titles.mkv");
    let track = first_srt(&tracks);
    let cache = dir.0.join("data/temp/subtitle-cues");
    assert!(
        track_cues::cached(&cache, &video, track.id)
            .unwrap()
            .is_none()
    );

    let job = run_job(&dir.0, &video, track.id, &cache);
    assert_eq!(job.state, JobState::Succeeded, "{job:?}");
    let rows = track_cues::cached(&cache, &video, track.id)
        .unwrap()
        .expect("the cues are in the cache");

    // The same cues as "Export as SRT" gives.
    let export = dir.0.join("export.srt");
    extract::extract(
        &extract::ExtractTools {
            ffmpeg: tool(&tools::FFMPEG),
            ffprobe: tool(&tools::FFPROBE),
        },
        &video,
        &tracks,
        track.id,
        &export,
        None,
        None,
    )
    .unwrap();
    let exported = fs::read_to_string(&export).unwrap();
    assert!(!rows.is_empty());
    assert_eq!(rows.len(), exported.matches(" --> ").count());
    assert_eq!(
        job.message.as_deref(),
        Some(format!("Read {} cues", rows.len()).as_str())
    );

    // Only the cache file; no temporary file is left there.
    let files: Vec<_> = fs::read_dir(&cache).unwrap().flatten().collect();
    assert_eq!(files.len(), 1, "{files:?}");

    // A new start of Muxo empties the cache.
    track_cues::clear(&cache);
    assert!(!cache.exists());
    assert!(
        track_cues::cached(&cache, &video, track.id)
            .unwrap()
            .is_none()
    );
    track_cues::clear(&cache); // nothing there: no error
}

#[test]
fn a_changed_file_or_another_track_is_read_again() {
    let dir = TempDir::new("cues-cache-path");
    let video = dir.0.join("film.mkv");
    fs::write(&video, b"first").unwrap();
    let cache = dir.0.join("cache");
    let before = track_cues::cache_path(&cache, &video, 3).unwrap();
    assert_eq!(track_cues::cache_path(&cache, &video, 3).unwrap(), before);
    assert_ne!(track_cues::cache_path(&cache, &video, 4).unwrap(), before);
    assert!(before.starts_with(&cache));

    // Another time of change, same size.
    let file = fs::File::options().write(true).open(&video).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(3600))
        .unwrap();
    drop(file);
    assert_ne!(track_cues::cache_path(&cache, &video, 3).unwrap(), before);

    // Another size.
    let moved = track_cues::cache_path(&cache, &video, 3).unwrap();
    fs::write(&video, b"second, longer").unwrap();
    assert_ne!(track_cues::cache_path(&cache, &video, 3).unwrap(), moved);

    // A file that is gone cannot be read.
    assert!(track_cues::cache_path(&cache, &dir.0.join("gone.mkv"), 3).is_err());
}

#[test]
fn image_and_missing_subtitles_have_no_cues_to_show() {
    let dir = TempDir::new("cues-blocked");
    let (_video, mut tracks) = copy_of(&dir.0, "edge/real-world-titles.mkv");
    let own = first_srt(&tracks);
    let added = |id: u32, path: &str, missing: bool| {
        let mut track = own.clone();
        track.id = id;
        track.external = Some(ExternalSource {
            path: path.to_owned(),
            file_name: "Film.de.srt".to_owned(),
            source_id: 0,
            charset: None,
            missing,
        });
        track
    };
    let mut image = own.clone();
    image.id = 900;
    image.codec = "HDMV PGS".to_owned();
    tracks.extend([
        image,
        added(1000, "copy.srt", false),
        added(1001, "copy.srt", true),
        added(1002, "copy.ass", false),
    ]);

    assert_eq!(track_cues::cues_blocked(&tracks, own.id), None);
    assert_eq!(track_cues::cues_blocked(&tracks, 1000), None);
    let reason = |id| track_cues::cues_blocked(&tracks, id).unwrap_or_default();
    assert!(reason(900).contains("image subtitle"), "{}", reason(900));
    assert!(reason(1001).contains("is missing"), "{}", reason(1001));
    assert!(
        reason(1002).contains("SRT subtitles only"),
        "{}",
        reason(1002)
    );
    let audio = tracks
        .iter()
        .find(|t| t.kind == TrackKind::Audio)
        .unwrap()
        .id;
    assert!(track_cues::cues_blocked(&tracks, audio).is_some());
}

#[test]
fn recovering_removes_what_an_interrupted_run_left() {
    let dir = TempDir::new("cues-recover");
    let cache = dir.0.join("cache");
    fs::create_dir_all(&cache).unwrap();
    fs::write(cache.join(".abc.srt.muxo-part"), "half").unwrap();
    fs::write(
        cache.join("abc.srt"),
        "1\n00:00:01,000 --> 00:00:02,000\nHi\n",
    )
    .unwrap();
    let db = Arc::new(Db::open_in(&dir.0.join("data")).unwrap());
    let (library, _) = Library::load(db).unwrap();
    let kind = CuesKind::new(
        Arc::new(Mutex::new(library)),
        Arc::new(ToolLocator::new(vec![repo_root()])),
        cache.clone(),
    );
    kind.recover(&serde_json::Value::Null).unwrap();
    let left: Vec<_> = fs::read_dir(&cache)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(left, ["abc.srt"]);
}
