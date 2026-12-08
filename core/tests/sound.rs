//! Hearing a pair of Audio sync (D154) with the files in tests/fixtures/align/: the tracks are
//! prepared with ffmpeg and mixed offline, without a sound card. Needs ffmpeg, ffprobe and
//! mkvmerge (tools/, PATH or MUXO_FFMPEG / MUXO_FFPROBE / MUXO_MKVMERGE).

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use muxo_core::audio_align::{self, AlignParams, TrackAt};
use muxo_core::audio_play::Hear;
use muxo_core::db::Db;
use muxo_core::jobs::{JobKind, JobManager, JobState};
use muxo_core::mkvmerge;
use muxo_core::sound::{self, FileTrack, Mix, Mixer, SoundKind, SoundParams};
use muxo_core::tools::{self, ToolLocator};

const RATE: u32 = 48_000;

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

fn fixture(name: &str) -> PathBuf {
    repo_root().join("tests/fixtures/align").join(name)
}

fn locator() -> ToolLocator {
    let locator = ToolLocator::new(vec![repo_root()]);
    for tool in [&tools::FFMPEG, &tools::FFPROBE, &mkvmerge::TOOL] {
        locator.find(tool).unwrap_or_else(|e| {
            panic!("{e} These tests need ffmpeg, ffprobe and mkvmerge in tools/ or on PATH.")
        });
    }
    locator
}

fn prepare(dir: &Path, video: &Path, limit: u64) -> PathBuf {
    let track = TrackAt {
        video,
        id: 1,
        rate: RATE,
    };
    sound::prepare_track(track, dir, limit, &locator(), None, &|_| {}).unwrap()
}

#[test]
fn a_track_is_prepared_mono_at_the_rate_asked_and_kept() {
    let temp = TempDir::new("sound-prepare");
    let video = fixture("reference.mkv");
    assert_eq!(
        sound::prepared_track(&video, 1, RATE, &temp.0).unwrap(),
        None
    );
    let pcm = prepare(&temp.0, &video, u64::MAX);
    // 45 s of mono 16-bit at 48 kHz.
    let len = fs::metadata(&pcm).unwrap().len();
    assert!((4_200_000..=4_380_000).contains(&len), "{len}");
    assert_eq!(
        sound::prepared_track(&video, 1, RATE, &temp.0).unwrap(),
        Some(pcm.clone())
    );
    // Asked again, the kept one is taken.
    let modified = fs::metadata(&pcm).unwrap().modified().unwrap();
    let again = Instant::now();
    assert_eq!(prepare(&temp.0, &video, u64::MAX), pcm);
    assert!(again.elapsed() < Duration::from_secs(1));
    assert!(fs::metadata(&pcm).unwrap().modified().unwrap() >= modified);
}

#[test]
fn tracks_for_hearing_share_the_limit_of_the_measured_ones() {
    let temp = TempDir::new("sound-limit");
    let first = prepare(&temp.0, &fixture("reference.mkv"), u64::MAX);
    // A limit below two tracks: the one prepared now stays, the older goes.
    let second = prepare(&temp.0, &fixture("dub-delayed.mkv"), 5_000_000);
    assert!(second.is_file());
    assert!(!first.is_file());
}

/// The correlation of `a` and `b` (b moved by `lag`) over `a[from..to]`.
fn correlation(a: &[f32], b: &[f32], lag: i64, from: usize, to: usize) -> f64 {
    (from..to)
        .filter_map(|i| {
            let j = usize::try_from(i as i64 + lag).ok()?;
            Some(f64::from(a[i]) * f64::from(*b.get(j)?))
        })
        .sum()
}

#[test]
fn mixed_with_the_measured_offset_both_tracks_lie_on_each_other() {
    let temp = TempDir::new("sound-mix");
    let (reference, other) = (fixture("reference.mkv"), fixture("dub-delayed.mkv"));
    let measured = audio_align::align(
        &AlignParams {
            reference: reference.to_string_lossy().into_owned(),
            reference_track: 1,
            other: other.to_string_lossy().into_owned(),
            other_track: 1,
            reference_speech: Vec::new(),
            other_speech: Vec::new(),
        },
        &temp.0,
        u64::MAX,
        None,
        &temp.0.join("cues"),
        &locator(),
        None,
        &|_, _| {},
    )
    .unwrap();
    let mut mixer = Mixer::new(
        FileTrack::open(&prepare(&temp.0, &reference, u64::MAX)).unwrap(),
        FileTrack::open(&prepare(&temp.0, &other, u64::MAX)).unwrap(),
        RATE,
    );
    // The reference on the left ear, the track to add on the right.
    mixer.set_mix(Mix {
        offset: i64::from(measured.offset_ms) * i64::from(RATE) / 1000,
        hear: Hear::Both,
        ears: 100,
        ..Mix::default()
    });
    mixer.play(0);
    let mut out = vec![0.0; 40 * RATE as usize * 2];
    mixer.render(&mut out).unwrap();
    let left: Vec<f32> = out.iter().step_by(2).copied().collect();
    let right: Vec<f32> = out.iter().skip(1).step_by(2).copied().collect();
    // Within ±20 ms the best fit is the measured offset, to the millisecond: the mixer moved the
    // track by exactly that much on the time line both were measured on.
    let window = 20 * RATE as i64 / 1000;
    let (from, to) = (5 * RATE as usize, 35 * RATE as usize);
    let best_of = |lags: &mut dyn Iterator<Item = i64>| {
        lags.max_by(|a, b| {
            correlation(&left, &right, *a, from, to)
                .total_cmp(&correlation(&left, &right, *b, from, to))
        })
        .unwrap()
    };
    let coarse = best_of(&mut (-window..=window).step_by(4));
    let best = best_of(&mut (coarse - 4..=coarse + 4));
    println!(
        "measured {} ms, best fit {best} samples",
        measured.offset_ms
    );
    assert!(
        best.abs() <= 1,
        "best fit {best} samples away from the measured offset {} ms",
        measured.offset_ms
    );
}

/// The lag (in samples, within ±`window` ms) at which `right` fits `left` best over `from_s..to_s`.
fn best_lag(left: &[f32], right: &[f32], from_s: usize, to_s: usize, window_ms: i64) -> i64 {
    let window = window_ms * RATE as i64 / 1000;
    let (from, to) = (from_s * RATE as usize, to_s * RATE as usize);
    let best_of = |lags: &mut dyn Iterator<Item = i64>| {
        lags.max_by(|a, b| {
            correlation(left, right, *a, from, to)
                .total_cmp(&correlation(left, right, *b, from, to))
        })
        .unwrap()
    };
    let coarse = best_of(&mut (-window..=window).step_by(4));
    best_of(&mut (coarse - 4..=coarse + 4))
}

/// The PAL dub (25 fps against the reference's 23.976) mixed with the measured offset, stretched by
/// `ratio` (`None`: the exact one for the measured factor, as written): (left, right) = (reference, dub).
fn pal_mixed(temp: &TempDir, ratio: Option<f64>) -> (Vec<f32>, Vec<f32>) {
    let (reference, other) = (fixture("reference.mkv"), fixture("dub-pal.mkv"));
    let measured = audio_align::align(
        &AlignParams {
            reference: reference.to_string_lossy().into_owned(),
            reference_track: 1,
            other: other.to_string_lossy().into_owned(),
            other_track: 1,
            reference_speech: Vec::new(),
            other_speech: Vec::new(),
        },
        &temp.0,
        u64::MAX,
        None,
        &temp.0.join("cues"),
        &locator(),
        None,
        &|_, _| {},
    )
    .unwrap();
    assert_eq!(measured.verdict, audio_align::AlignVerdict::Tempo);
    let ratio = ratio.unwrap_or_else(|| muxo_core::audio_merge::exact_ratio(measured.ratio));
    let mut mixer = Mixer::new(
        FileTrack::open(&prepare(&temp.0, &reference, u64::MAX)).unwrap(),
        FileTrack::open(&prepare(&temp.0, &other, u64::MAX)).unwrap(),
        RATE,
    );
    mixer.set_mix(Mix {
        offset: i64::from(measured.offset_ms) * i64::from(RATE) / 1000,
        hear: Hear::Both,
        ears: 100,
        ratio,
    });
    mixer.play(0);
    let mut out = vec![0.0; 44 * RATE as usize * 2];
    // In pieces, as the sound card asks for them.
    for piece in out.chunks_mut(2 * 1024) {
        mixer.render(piece).unwrap();
    }
    (
        out.iter().step_by(2).copied().collect(),
        out.iter().skip(1).step_by(2).copied().collect(),
    )
}

#[test]
fn a_pal_dub_played_stretched_lies_on_the_reference_at_the_start_and_the_end() {
    // D174: heard as it is written, the dub fits from start to end.
    let temp = TempDir::new("sound-pal");
    let (left, right) = pal_mixed(&temp, None);
    let start = best_lag(&left, &right, 3, 13, 20);
    let end = best_lag(&left, &right, 30, 40, 20);
    println!("stretched: best fit {start} samples at the start, {end} at the end");
    let ms = RATE as i64 / 1000;
    assert!(start.abs() <= 2 * ms, "start {start} samples off");
    assert!(end.abs() <= 2 * ms, "end {end} samples off");
    // No drift: the end lies where the start does, to a quarter of a millisecond.
    assert!(
        (end - start).abs() <= ms / 4,
        "drifted from {start} to {end} samples"
    );

    // Counter-check: moved alone, the end lies more than the ±20 ms looked at away, so the best
    // fit sticks to an edge of the window or anywhere but 0.
    let (left, right) = pal_mixed(&temp, Some(1.0));
    let end = best_lag(&left, &right, 30, 40, 20);
    println!("moved alone: best fit {end} samples at the end");
    assert!(
        end.abs() > 2 * ms,
        "moved alone the end fits too ({end} samples)"
    );
}

#[test]
fn the_job_prepares_both_tracks_of_a_pair() {
    let temp = TempDir::new("sound-job");
    let db = Arc::new(Db::open_in(&temp.0).unwrap());
    let kinds: Vec<Arc<dyn JobKind>> = vec![Arc::new(SoundKind::new(
        Arc::new(locator()),
        temp.0.join("temp"),
        Arc::new(AtomicU32::new(audio_align::DECODED_LIMIT_DEFAULT_GB)),
    ))];
    let (sender, snapshots) = mpsc::channel();
    let manager = JobManager::start(db, kinds, move |snapshot| {
        let _ = sender.send(snapshot);
    })
    .unwrap();
    let (reference, other) = (fixture("reference.mkv"), fixture("dub-delayed.mkv"));
    let id = manager
        .enqueue(
            sound::JOB_KIND,
            "Prepare sound",
            None,
            &SoundParams {
                reference: reference.to_string_lossy().into_owned(),
                reference_track: 1,
                other: other.to_string_lossy().into_owned(),
                other_track: 1,
                rate: RATE,
            },
        )
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(60);
    let job = loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let snapshot = snapshots.recv_timeout(left).expect("the job ends");
        let job = snapshot.jobs.into_iter().find(|j| j.id == id);
        if let Some(job) = job.filter(|j| !matches!(j.state, JobState::Queued | JobState::Running))
        {
            break job;
        }
    };
    assert_eq!(job.state, JobState::Succeeded, "{:?}", job.message);
    let dir = audio_align::cache_dir(&temp.0.join("temp"));
    for video in [&reference, &other] {
        assert!(
            sound::prepared_track(video, 1, RATE, &dir)
                .unwrap()
                .is_some()
        );
    }
}
