//! Analysis (D19) against the real fixtures: subtitle counts from statistics tags, the index and
//! ffprobe; several files at a time; cancel; the job. Needs mkvmerge and ffprobe.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use muxo_core::analysis::{self, AnalysisTools, AnalyzeKind};
use muxo_core::db::Db;
use muxo_core::jobs::{JobKind, JobManager, JobState};
use muxo_core::library::{self, FileStatus, Library};
use muxo_core::mkvmerge::{Track, TrackKind};
use muxo_core::{platform, scan, tools};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fixture(relative: &str) -> PathBuf {
    repo_root().join("tests").join("fixtures").join(relative)
}

fn all_tools() -> AnalysisTools {
    let roots = [repo_root()];
    AnalysisTools {
        mkvmerge: Ok(
            platform::find_tool(&muxo_core::mkvmerge::TOOL, &roots).unwrap_or_else(|e| {
                panic!("{e} These tests need mkvmerge, see tests/fixtures/README.md.")
            }),
        ),
        ffprobe: Some(
            platform::find_tool(&tools::FFPROBE, &roots).unwrap_or_else(|e| {
                panic!("{e} These tests need ffprobe, see tests/fixtures/README.md.")
            }),
        ),
    }
}

fn without_ffprobe() -> AnalysisTools {
    AnalysisTools {
        ffprobe: None,
        ..all_tools()
    }
}

fn subtitle_cues(tracks: &[Track]) -> Vec<(Option<u32>, bool)> {
    tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Subtitles)
        .map(|t| (t.cues, t.cues_estimated))
        .collect()
}

#[test]
fn cues_come_from_the_statistics_tags() {
    let tracks =
        analysis::analyze_file(&all_tools(), &fixture("movies/test-en-movie.mkv"), None).unwrap();
    // Four subtitle tracks with one line each, counted by mkvmerge when muxing.
    assert_eq!(subtitle_cues(&tracks), vec![(Some(1), false); 4]);
    assert!(
        tracks
            .iter()
            .filter(|t| t.kind != TrackKind::Subtitles)
            .all(|t| t.cues.is_none())
    );
}

#[test]
fn without_statistics_tags_the_index_gives_an_estimate() {
    let tracks = analysis::analyze_file(
        &all_tools(),
        &fixture("edge/formats/no-statistics.mkv"),
        None,
    )
    .unwrap();
    assert_eq!(
        subtitle_cues(&tracks),
        vec![(Some(1), true), (Some(5), true)]
    );
}

#[test]
fn without_tags_and_index_ffprobe_counts() {
    let file = fixture("edge/formats/no-statistics-no-cues.mkv");
    let tracks = analysis::analyze_file(&all_tools(), &file, None).unwrap();
    assert_eq!(
        subtitle_cues(&tracks),
        vec![(Some(1), false), (Some(5), false)]
    );

    // Without ffprobe the counts stay unknown, the analysis still succeeds.
    let tracks = analysis::analyze_file(&without_ffprobe(), &file, None).unwrap();
    assert_eq!(subtitle_cues(&tracks), vec![(None, false), (None, false)]);
}

#[test]
fn ffprobe_gives_the_audio_profiles_without_changing_the_codec() {
    // DTS, TrueHD, E-AC-3, FLAC, AAC, AC-3, AAC, AC-3, none of them Atmos or DTS:X (D178).
    let file = fixture("edge/audio-codecs.mkv");
    let audio = |tools: &AnalysisTools| {
        analysis::analyze_file(tools, &file, None)
            .unwrap()
            .into_iter()
            .filter(|t| t.kind == TrackKind::Audio)
            .map(|t| (t.codec.clone(), t.audio_profile.clone(), t.format()))
            .collect::<Vec<_>>()
    };
    let with = audio(&all_tools());
    let of = |codec: &str| with.iter().find(|(c, _, _)| c == codec).unwrap().clone();
    assert_eq!(of("DTS"), ("DTS".into(), Some("DTS".into()), "DTS".into()));
    // ffprobe names no profile for an E-AC-3 without Atmos.
    assert_eq!(of("E-AC-3"), ("E-AC-3".into(), None, "E-AC-3".into()));
    assert_eq!(of("AAC").1.as_deref(), Some("LC"));
    assert!(with.iter().all(|(codec, _, format)| codec == format));

    // Without ffprobe nothing is read and the analysis still succeeds.
    let without = audio(&without_ffprobe());
    assert_eq!(without.len(), with.len());
    assert!(without.iter().all(|(_, profile, _)| profile.is_none()));
}

fn pending_library(files: &[PathBuf]) -> Mutex<Library> {
    let library = Mutex::new(Library::in_memory());
    library::lock(&library).add_pending(files.to_vec());
    library
}

fn all_fixture_files() -> Vec<PathBuf> {
    scan::collect_video_files(&[fixture("")]).files
}

#[test]
fn several_files_at_a_time_give_the_same_results_as_one_after_the_other() {
    let files = all_fixture_files();
    let tools = all_tools();
    let mut results = Vec::new();
    for workers in [1, 4] {
        let library = pending_library(&files);
        let started = Instant::now();
        let calls = Mutex::new(Vec::new());
        let cancelled = analysis::analyze(
            &library,
            &files,
            &tools,
            workers,
            &AtomicBool::new(false),
            |_, done, total| calls.lock().unwrap().push((done, total)),
        );
        let elapsed = started.elapsed();
        assert!(!cancelled);
        let calls = calls.into_inner().unwrap();
        assert_eq!(calls.len(), files.len());
        assert!(calls.iter().all(|&(_, total)| total == files.len()));
        assert_eq!(calls.iter().map(|c| c.0).max(), Some(files.len()));
        // A measurement, not a check: the time depends on the machine.
        eprintln!(
            "analysis of {} fixture files with {workers} worker(s): {} ms",
            files.len(),
            elapsed.as_millis()
        );
        let snapshot = library::lock(&library).snapshot();
        assert!(
            snapshot
                .files
                .iter()
                .all(|f| f.status != FileStatus::Pending)
        );
        results.push(snapshot.files);
    }
    assert_eq!(
        results[0], results[1],
        "parallel analysis changes no result"
    );
}

#[test]
fn cancelling_leaves_the_rest_pending() {
    let files = all_fixture_files();
    let library = pending_library(&files);
    let cancel = AtomicBool::new(false);
    // One worker, cancelled after the first file.
    let cancelled = analysis::analyze(&library, &files, &all_tools(), 1, &cancel, |_, _, _| {
        cancel.store(true, Ordering::Relaxed)
    });
    assert!(cancelled);
    let snapshot = library::lock(&library).snapshot();
    let pending = snapshot
        .files
        .iter()
        .filter(|f| f.status == FileStatus::Pending)
        .count();
    assert_eq!(pending, files.len() - 1);
}

#[test]
fn removed_and_finished_files_are_skipped() {
    let files = vec![
        fixture("movies/test-en-movie.mkv"),
        fixture("movies/test-de-movie.mkv"),
    ];
    let library = pending_library(&files);
    library::lock(&library).remove(&[files[0].to_string_lossy().into_owned()]);
    let count = Mutex::new(0);
    analysis::analyze(
        &library,
        &files,
        &all_tools(),
        2,
        &AtomicBool::new(false),
        |_, _, total| {
            assert_eq!(total, 1);
            *count.lock().unwrap() += 1;
        },
    );
    assert_eq!(*count.lock().unwrap(), 1);

    // A second run finds nothing left to do.
    let again = Mutex::new(0);
    analysis::analyze(
        &library,
        &files,
        &all_tools(),
        2,
        &AtomicBool::new(false),
        |_, _, _| *again.lock().unwrap() += 1,
    );
    assert_eq!(*again.lock().unwrap(), 0);
}

#[test]
fn the_analysis_runs_as_a_job_and_reports_progress() {
    let dir = std::env::temp_dir().join(format!("muxo-test-analysis-job-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let files = vec![
        fixture("movies/test-en-movie.mkv"),
        fixture("edge/formats/sample.mp4"),
        fixture("edge/formats/no-statistics-no-cues.mkv"),
    ];
    let library = Arc::new(pending_library(&files));
    let notified = Arc::new(Mutex::new(0));
    let kind = AnalyzeKind::new(
        Arc::clone(&library),
        Arc::new(muxo_core::tools::ToolLocator::new(vec![repo_root()])),
        {
            let notified = Arc::clone(&notified);
            Arc::new(move |_| *notified.lock().unwrap() += 1)
        },
        2,
    );
    let (sender, snapshots) = mpsc::channel();
    let jobs = JobManager::start(
        Arc::new(Db::open_in(&dir).unwrap()),
        vec![Arc::new(kind) as Arc<dyn JobKind>],
        move |s| {
            let _ = sender.send(s);
        },
    )
    .unwrap();

    let id = analysis::enqueue_analysis(&jobs, &files).unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut saw_progress = false;
    loop {
        let snapshot = snapshots.recv_timeout(Duration::from_secs(30)).unwrap();
        // The job system sends a first snapshot on start, before the job exists.
        let Some(job) = snapshot.jobs.into_iter().find(|j| j.id == id) else {
            continue;
        };
        saw_progress |= job.message.as_deref() == Some("Analysed 3 of 3 files");
        if job.state == JobState::Succeeded {
            assert_eq!(job.title, "Analyse 3 files");
            break;
        }
        assert!(
            !matches!(job.state, JobState::Failed | JobState::Cancelled),
            "{job:?}"
        );
        assert!(Instant::now() < deadline, "the analysis job did not finish");
    }
    jobs.shutdown();
    assert!(saw_progress);
    assert_eq!(*notified.lock().unwrap(), 3);
    let snapshot = library::lock(&library).snapshot();
    assert!(
        snapshot
            .files
            .iter()
            .all(|f| matches!(f.status, FileStatus::Ready { .. }))
    );
    let _ = std::fs::remove_dir_all(&dir);
}
