//! Lining up two audio tracks and adding one to the other (D141) for real, with the files in
//! tests/fixtures/align/: a soundtrack of noise bursts shared by all of them, moved by a known
//! amount, under a "dialogue" of their own. Needs ffmpeg, ffprobe and mkvmerge (tools/, PATH or
//! MUXO_FFMPEG / MUXO_FFPROBE / MUXO_MKVMERGE).

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use muxo_core::AppError;
use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::audio_align::{self, AlignParams, AlignResult, AlignVerdict, TrackAt};
use muxo_core::audio_merge::{
    self, Merge, MergeParams, MergeRequest, MergeTarget, NewFileFolder, NotRecycled, PitchMode,
    SpeedChange, StretchFormat, Stretcher,
};
use muxo_core::db::Db;
use muxo_core::edits::TrackChange;
use muxo_core::extract::{self, ExtractTools};
use muxo_core::library::{FileStamp, FileStatus, Library};
use muxo_core::mkvmerge::{self, TrackKind};
use muxo_core::speech::{SpeechLane, SpeechSide, SpeechSource};
use muxo_core::subtitles::{drift, srt};
use muxo_core::sync::{self, AudioKeeping, SyncInput};
use muxo_core::tools::{self, ToolLocator};
use muxo_core::track_cues;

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

fn fixture(name: &str) -> String {
    repo_root()
        .join("tests/fixtures/align")
        .join(name)
        .to_string_lossy()
        .into_owned()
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

/// Lines up `other_track` of `other` with the English track (1) of the reference.
fn measure(
    cache: &Path,
    reference: &str,
    reference_track: u32,
    other: &str,
    other_track: u32,
) -> AlignResult {
    align(
        cache,
        &AlignParams {
            reference: reference.to_owned(),
            reference_track,
            other: other.to_owned(),
            other_track,
            reference_speech: Vec::new(),
            other_speech: Vec::new(),
        },
    )
    .unwrap()
}

/// Measures as asked, with the cues kept in `cache/cues`.
fn align(cache: &Path, params: &AlignParams) -> Result<AlignResult, AppError> {
    audio_align::align(
        params,
        cache,
        audio_align::limit_bytes(audio_align::DECODED_LIMIT_DEFAULT_GB),
        None,
        &cache.join("cues"),
        &locator(),
        None,
        &|_, _| {},
    )
}

fn assert_near(found: i32, expected: i32, tolerance: i32) {
    assert!(
        (found - expected).abs() <= tolerance,
        "found {found} ms, expected {expected} ± {tolerance} ms"
    );
}

#[test]
fn a_dub_that_starts_later_is_moved_earlier() {
    let temp = TempDir::new("align-delayed");
    let result = measure(
        &temp.0,
        &fixture("reference.mkv"),
        1,
        &fixture("dub-delayed.mkv"),
        1,
    );
    assert_eq!(result.verdict, AlignVerdict::Constant, "{result:?}");
    assert_near(result.offset_ms, -1250, 20);
    assert!(
        (44_000..=45_100).contains(&result.reference_ms),
        "{}",
        result.reference_ms
    );
    assert!(result.points.iter().filter(|p| p.used).count() >= 4);
}

#[test]
fn a_bare_audio_file_that_starts_earlier_is_delayed() {
    let temp = TempDir::new("align-early");
    let result = measure(
        &temp.0,
        &fixture("reference.mkv"),
        1,
        &fixture("dub-early.ac3"),
        0,
    );
    assert_eq!(result.verdict, AlignVerdict::Constant, "{result:?}");
    assert_near(result.offset_ms, 480, 20);
}

#[test]
fn a_pal_dub_runs_at_another_speed() {
    let temp = TempDir::new("align-pal");
    let result = measure(
        &temp.0,
        &fixture("reference.mkv"),
        1,
        &fixture("dub-pal.mkv"),
        1,
    );
    assert_eq!(result.verdict, AlignVerdict::Tempo, "{result:?}");
    assert_eq!(result.frame_rates, Some((25.0, 23.976)));
    // 0.8 s later at PAL speed: 0.834 s once stretched to the reference's speed.
    assert_near(result.offset_ms, -834, 25);
}

#[test]
fn unrelated_sound_is_unsure() {
    let temp = TempDir::new("align-unrelated");
    let result = measure(
        &temp.0,
        &fixture("reference.mkv"),
        1,
        &fixture("unrelated.mka"),
        0,
    );
    assert_eq!(result.verdict, AlignVerdict::Unsure, "{result:?}");
}

#[test]
fn decoded_tracks_are_kept_and_used_again() {
    let temp = TempDir::new("align-kept");
    let first = measure(
        &temp.0,
        &fixture("reference.mkv"),
        1,
        &fixture("dub-delayed.mkv"),
        1,
    );
    let kept: Vec<_> = fs::read_dir(&temp.0)
        .unwrap()
        .filter_map(Result::ok)
        .collect();
    assert_eq!(kept.len(), 2, "{kept:?}");
    // 45 s of mono 16-bit at 8 kHz.
    for entry in &kept {
        let len = entry.metadata().unwrap().len();
        assert!((700_000..=730_000).contains(&len), "{len}");
    }
    let second = measure(
        &temp.0,
        &fixture("reference.mkv"),
        1,
        &fixture("dub-delayed.mkv"),
        1,
    );
    assert_eq!(first, second);
}

/// The samples of a kept track (mono 16-bit).
fn samples(path: &Path) -> Vec<f32> {
    fs::read(path)
        .unwrap()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| f32::from(i16::from_le_bytes(*b)))
        .collect()
}

/// Decodes track 1 of `video` to measure it and, with `hear_rate`, to hear it (D155).
fn decode(dir: &Path, video: &Path, hear_rate: Option<u32>) -> Result<PathBuf, AppError> {
    let cancel = AtomicBool::new(false);
    audio_align::decoded_and_heard(
        video,
        1,
        dir,
        u64::MAX,
        hear_rate,
        &locator(),
        Some(&cancel),
        &|_| {},
    )
}

fn heard(dir: &Path, video: &Path) -> Option<PathBuf> {
    let track = TrackAt {
        video,
        id: 1,
        rate: 48_000,
    };
    audio_align::cached_at(track, dir).unwrap()
}

#[test]
fn one_run_keeps_the_track_to_measure_and_to_hear_on_one_time_line() {
    let temp = TempDir::new("align-heard");
    let video = PathBuf::from(fixture("dub-delayed.mkv"));
    let measured = samples(&decode(&temp.0, &video, Some(48_000)).unwrap());
    let to_hear = samples(&heard(&temp.0, &video).expect("kept to hear"));
    // Six samples to hear for each measured one, to a millisecond.
    let off = to_hear.len() as i64 - 6 * measured.len() as i64;
    assert!(
        off.abs() <= 48,
        "{} and {} samples",
        to_hear.len(),
        measured.len()
    );
    // Both lie on the same time line: measured sample i is sample 6 i to hear, ± 1.
    let correlation = |lag: i64| -> f64 {
        (5 * 8000..35 * 8000)
            .filter_map(|i: usize| {
                let j = usize::try_from(6 * i as i64 + lag).ok()?;
                Some(f64::from(measured[i]) * f64::from(*to_hear.get(j)?))
            })
            .sum()
    };
    let best = (-12..=12)
        .max_by(|a, b| correlation(*a).total_cmp(&correlation(*b)))
        .unwrap();
    assert!(best.abs() <= 1, "{best} samples apart");
}

#[test]
fn a_track_measured_before_gets_only_its_sound() {
    let temp = TempDir::new("align-heard-later");
    let video = PathBuf::from(fixture("reference.mkv"));
    let measured = decode(&temp.0, &video, None).unwrap();
    assert_eq!(heard(&temp.0, &video), None);
    // Marked, so a second decoding would show: the kept one is not written again.
    fs::write(&measured, [1, 2, 3, 4]).unwrap();
    assert_eq!(decode(&temp.0, &video, Some(48_000)).unwrap(), measured);
    assert_eq!(fs::read(&measured).unwrap(), [1, 2, 3, 4]);
    assert!(heard(&temp.0, &video).is_some());
}

#[test]
fn hearing_at_the_measured_rate_keeps_one_file() {
    let temp = TempDir::new("align-heard-same");
    let video = PathBuf::from(fixture("reference.mkv"));
    decode(&temp.0, &video, Some(8000)).unwrap();
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 1);
}

#[test]
fn a_cancelled_decoding_leaves_neither_track() {
    let temp = TempDir::new("align-heard-cancel");
    let video = PathBuf::from(fixture("reference.mkv"));
    let cancel = AtomicBool::new(true);
    let decoded = audio_align::decoded_and_heard(
        &video,
        1,
        &temp.0,
        u64::MAX,
        Some(48_000),
        &locator(),
        Some(&cancel),
        &|_| {},
    );
    assert!(decoded.is_err());
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 0);
}

#[test]
fn the_view_draws_the_tracks_a_measurement_decoded() {
    let temp = TempDir::new("align-peaks");
    let (reference, other) = (fixture("reference.mkv"), fixture("dub-delayed.mkv"));
    let reference_path = Path::new(&reference);
    assert_eq!(
        audio_align::cached_track(reference_path, 1, &temp.0).unwrap(),
        None
    );
    let result = measure(&temp.0, &reference, 1, &other, 1);
    let pcm = audio_align::cached_track(reference_path, 1, &temp.0)
        .unwrap()
        .expect("the reference is kept");
    assert!(
        audio_align::cached_track(Path::new(&other), 1, &temp.0)
            .unwrap()
            .is_some()
    );
    let whole = audio_align::peaks(&pcm, 0, i64::from(result.reference_ms), 450).unwrap();
    assert!(
        whole.duration_ms.abs_diff(result.reference_ms) <= 100,
        "{whole:?}"
    );
    let drawn = whole.max.iter().flatten().count();
    assert!(drawn >= 440, "{drawn} of 450 slices drawn");
    // The noise bursts reach well above silence.
    let loudest = whole.max.iter().flatten().fold(0.0f32, |a, b| a.max(*b));
    assert!(loudest > 0.1, "{loudest}");
    // Their loudness too, slice by slice where there are samples.
    assert_eq!(whole.mean_square.len(), 450);
    let loudness = whole
        .mean_square
        .iter()
        .flatten()
        .fold(0.0f32, |a, b| a.max(*b));
    assert!(loudness > 0.001, "{loudness}");
    // The bursts set in sharply: the onsets mark them.
    let onsets = audio_align::onsets(&pcm, 10_000, 30_000).unwrap();
    assert!(
        (1990..=2000).contains(&onsets.values.len()),
        "{}",
        onsets.values.len()
    );
    assert!(onsets.values.iter().any(|v| *v > 1.0), "{onsets:?}");
}

fn request(
    other: &str,
    other_track: u32,
    offset_ms: i32,
    reference: &str,
    target: MergeTarget,
) -> MergeRequest {
    MergeRequest {
        reference: reference.to_owned(),
        other: other.to_owned(),
        other_track,
        offset_ms,
        language: Some("ger".to_owned()),
        name: Some("Deutsch".to_owned()),
        target,
        folder: NewFileFolder::OutputFolder,
        speed: None,
    }
}

fn params(request: MergeRequest, output_dir: &Path) -> MergeParams {
    MergeParams {
        reference_stamp: FileStamp::of(Path::new(&request.reference)),
        request,
        output_dir: output_dir.to_string_lossy().into_owned(),
        tag: "test".to_owned(),
    }
}

fn no_trash(path: &Path) -> Result<(), NotRecycled> {
    panic!(
        "{} went to the Recycle Bin, but nothing should",
        path.display()
    )
}

/// D237: with room for less than the pair, neither track goes for the other, or preparing them to
/// hear would start over again and again.
#[test]
fn both_tracks_of_a_pair_stay_within_a_small_limit() {
    let temp = TempDir::new("align-small-limit");
    let params = AlignParams {
        reference: fixture("reference.mkv"),
        reference_track: 1,
        other: fixture("dub-delayed.mkv"),
        other_track: 1,
        reference_speech: Vec::new(),
        other_speech: Vec::new(),
    };
    let decoded = temp.0.join("decoded");
    audio_align::align(
        &params,
        &decoded,
        1,
        Some(48_000),
        &temp.0.join("cues"),
        &locator(),
        None,
        &|_, _| {},
    )
    .unwrap();
    for video in [&params.reference, &params.other] {
        for rate in [audio_align::SAMPLE_RATE, 48_000] {
            let track = TrackAt {
                video: Path::new(video),
                id: 1,
                rate,
            };
            assert!(
                audio_align::cached_at(track, &decoded).unwrap().is_some(),
                "{video} at {rate}"
            );
        }
    }
}

/// D238: "Sync to audio" hears a track that starts late where the film plays it.
#[test]
fn the_audio_for_a_sync_lies_on_the_time_of_the_film() {
    let temp = TempDir::new("sync-late-audio");
    let late = temp.0.join("late.mkv");
    let mkvmerge = locator().find(&mkvmerge::TOOL).unwrap();
    let status = std::process::Command::new(mkvmerge)
        .args(["-q", "-o"])
        .arg(&late)
        .args(["--sync", "1:1500"])
        .arg(fixture("reference.mkv"))
        .status()
        .unwrap();
    assert!(status.success());
    let cut = |video: &Path| {
        let wav = sync::cut_out_audio(
            &SyncInput {
                video,
                audio_id: 1,
                subtitle: Path::new("unused.srt"),
                charset: None,
                work_dir: &temp.0.join("work"),
                audio_cache: &temp.0.join("audio"),
                keep_audio: AudioKeeping::default(),
            },
            &locator(),
            None,
            &|_, _| {},
        )
        .unwrap();
        // Without the header, some 100 bytes; what is left of it is no matter here.
        samples(&wav)
    };
    let (on_time, delayed) = (cut(Path::new(&fixture("reference.mkv"))), cut(&late));
    let loud = |samples: &[f32]| samples.iter().skip(100).position(|s| s.abs() > 500.0);
    let shift = loud(&delayed).unwrap() - loud(&on_time).unwrap();
    let ms = shift / 16;
    assert!((1450..=1550).contains(&ms), "moved by {ms} ms");
}

/// Writes the merge, then checks it: the tracks and, lined up again, the added track against the
/// reference's: 0 when `--sync` moved it as measured.
fn merged_lines_up(other: &str, other_track: u32, offset_ms: i32, name: &str) {
    let temp = TempDir::new(name);
    let mkvmerge = locator().find(&mkvmerge::TOOL).unwrap();
    let params = params(
        request(
            other,
            other_track,
            offset_ms,
            &fixture("reference.mkv"),
            MergeTarget::NewFile,
        ),
        &temp.0,
    );
    let outcome = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &no_trash,
            stretch: None,
        },
        None,
        |_| {},
    )
    .unwrap();
    assert_eq!(outcome.output, temp.0.join("reference.mkv"));
    assert_eq!(outcome.kept_original, None);
    let written = mkvmerge::identify(&mkvmerge, &outcome.output).unwrap();
    assert_eq!(written.len(), 3);
    assert!(
        written[1].flags.default,
        "the reference's audio stays the default"
    );
    let added = &written[2];
    assert_eq!(added.kind, TrackKind::Audio);
    assert_eq!(added.language_ietf.as_deref(), Some("de"));
    assert_eq!(added.name.as_deref(), Some("Deutsch"));
    // Not the default, even where it was one in its own file (dub-delayed.mkv): the rules of
    // Main decide that (D142 addendum).
    assert!(!added.flags.default, "the added track is no default");
    // Only the partial file's name changed: nothing else is left in the folder.
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 1);

    let cache = TempDir::new(&format!("{name}-cache"));
    let output = outcome.output.to_string_lossy().into_owned();
    let again = measure(&cache.0, &output, 1, &output, 2);
    assert_eq!(again.verdict, AlignVerdict::Constant, "{again:?}");
    assert_near(again.offset_ms, 0, 20);
}

/// The PAL dub measured against the reference, and a request to add it stretched as measured
/// (D174) with `pitch` and `format`, as a new file in `dir`.
fn pal_request(dir: &Path, pitch: PitchMode, format: StretchFormat) -> MergeParams {
    let cache = TempDir::new(&format!(
        "{}-measure",
        dir.file_name().unwrap().to_string_lossy()
    ));
    let measured = measure(
        &cache.0,
        &fixture("reference.mkv"),
        1,
        &fixture("dub-pal.mkv"),
        1,
    );
    assert_eq!(measured.verdict, AlignVerdict::Tempo, "{measured:?}");
    let mut request = request(
        &fixture("dub-pal.mkv"),
        1,
        measured.offset_ms,
        &fixture("reference.mkv"),
        MergeTarget::NewFile,
    );
    request.speed = Some(SpeedChange {
        ratio: measured.ratio,
        pitch,
        format,
    });
    params(request, dir)
}

/// Writes the PAL dub stretched (D174), then checks the new file: the added track in `codec`
/// with its language and name, nothing left beside it, and, lined up again against the
/// reference's own track, at the same speed and in place.
fn stretched_lines_up(pitch: PitchMode, format: StretchFormat, codec: &str, name: &str) {
    let temp = TempDir::new(name);
    let locator = locator();
    let mkvmerge = locator.find(&mkvmerge::TOOL).unwrap();
    let stretcher = Stretcher::find(&locator).unwrap();
    let params = pal_request(&temp.0, pitch, format);
    let mut reported = Vec::new();
    let outcome = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &no_trash,
            stretch: Some(&stretcher),
        },
        None,
        |fraction| reported.push(fraction),
    )
    .unwrap();
    assert!(
        reported.windows(2).all(|w| w[0] <= w[1]),
        "the progress only grows: {reported:?}"
    );
    assert!(
        reported.iter().any(|f| *f > 0.0 && *f <= 0.8),
        "stretching reports its part: {reported:?}"
    );
    let words = outcome.stretched.clone().unwrap();
    assert!(words.starts_with("stretched 25 → 23.976 fps"), "{words}");
    let written = mkvmerge::identify(&mkvmerge, &outcome.output).unwrap();
    assert_eq!(written.len(), 3);
    let added = &written[2];
    assert_eq!(added.kind, TrackKind::Audio);
    assert!(
        added.codec.contains(codec),
        "{} is not {codec}",
        added.codec
    );
    assert_eq!(added.language_ietf.as_deref(), Some("de"));
    assert_eq!(added.name.as_deref(), Some("Deutsch"));
    assert!(!added.flags.default, "the added track is no default");
    // The stretched track and the partial file are gone: only the new file is left.
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 1);

    let cache = TempDir::new(&format!("{name}-cache"));
    let output = outcome.output.to_string_lossy().into_owned();
    let again = measure(&cache.0, &output, 1, &output, 2);
    assert_eq!(again.verdict, AlignVerdict::Constant, "{again:?}");
    assert_near(again.offset_ms, 0, 20);
}

#[test]
fn a_pal_dub_stretched_by_resampling_lines_up_in_the_new_file() {
    stretched_lines_up(
        PitchMode::Resample,
        StretchFormat::Flac,
        "FLAC",
        "stretch-resample-flac",
    );
}

#[test]
fn a_pal_dub_stretched_keeping_its_pitch_lines_up_in_the_new_file() {
    stretched_lines_up(
        PitchMode::KeepPitch,
        StretchFormat::Flac,
        "FLAC",
        "stretch-keep-flac",
    );
}

#[test]
fn a_stretched_track_can_be_ac3_or_opus() {
    stretched_lines_up(
        PitchMode::Resample,
        StretchFormat::Ac3,
        "AC-3",
        "stretch-resample-ac3",
    );
    stretched_lines_up(
        PitchMode::Resample,
        StretchFormat::Opus,
        "Opus",
        "stretch-resample-opus",
    );
}

/// The counter-check: moved alone, the PAL dub still runs at another speed in the new file.
#[test]
fn a_pal_dub_moved_alone_still_runs_at_another_speed() {
    let temp = TempDir::new("stretch-none");
    let mkvmerge = locator().find(&mkvmerge::TOOL).unwrap();
    let mut params = pal_request(&temp.0, PitchMode::Resample, StretchFormat::Flac);
    params.request.speed = None;
    let outcome = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &no_trash,
            stretch: None,
        },
        None,
        |_| {},
    )
    .unwrap();
    assert_eq!(outcome.stretched, None);
    let cache = TempDir::new("stretch-none-cache");
    let output = outcome.output.to_string_lossy().into_owned();
    let again = measure(&cache.0, &output, 1, &output, 2);
    assert_eq!(again.verdict, AlignVerdict::Tempo, "{again:?}");
}

#[test]
fn a_cancel_while_stretching_leaves_nothing_behind() {
    let temp = TempDir::new("stretch-cancel");
    let locator = locator();
    let mkvmerge = locator.find(&mkvmerge::TOOL).unwrap();
    let stretcher = Stretcher::find(&locator).unwrap();
    let params = pal_request(&temp.0, PitchMode::KeepPitch, StretchFormat::Flac);
    let cancel = AtomicBool::new(false);
    let result = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &no_trash,
            stretch: Some(&stretcher),
        },
        Some(&cancel),
        // Stopped at the first report of ffmpeg.
        |_| cancel.store(true, std::sync::atomic::Ordering::SeqCst),
    );
    assert!(matches!(result, Err(AppError::Cancelled(_))), "{result:?}");
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 0);
}

#[test]
fn a_request_to_stretch_without_ffmpeg_is_refused() {
    let temp = TempDir::new("stretch-no-ffmpeg");
    let mkvmerge = locator().find(&mkvmerge::TOOL).unwrap();
    let params = pal_request(&temp.0, PitchMode::Resample, StretchFormat::Flac);
    let result = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &no_trash,
            stretch: None,
        },
        None,
        |_| {},
    );
    assert!(matches!(result, Err(AppError::Internal(_))), "{result:?}");
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 0);
}

#[test]
fn a_track_moved_earlier_lines_up_in_the_new_file() {
    merged_lines_up(&fixture("dub-delayed.mkv"), 1, -1250, "merge-earlier");
}

#[test]
fn a_track_from_a_bare_file_moved_later_lines_up_in_the_new_file() {
    merged_lines_up(&fixture("dub-early.ac3"), 0, 480, "merge-later");
}

/// Writes `dub-early.ac3` into a copy of the reference in `dir` (so nothing lands in
/// tests/fixtures), as a new file in the folder `destination` picks for `folder`; returns the
/// new file and the message the window shows.
fn merged_into(dir: &Path, folder: NewFileFolder) -> (PathBuf, String) {
    let reference = dir.join("reference.mkv");
    fs::copy(fixture("reference.mkv"), &reference).unwrap();
    let request = MergeRequest {
        folder,
        ..request(
            &fixture("dub-early.ac3"),
            0,
            480,
            &reference.to_string_lossy(),
            MergeTarget::NewFile,
        )
    };
    let output_dir = audio_merge::destination(&request, None).unwrap();
    let params = params(request, &output_dir);
    let mkvmerge = locator().find(&mkvmerge::TOOL).unwrap();
    let outcome = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &no_trash,
            stretch: None,
        },
        None,
        |_| {},
    )
    .unwrap();
    let message = audio_merge::finished_message(MergeTarget::NewFile, &outcome);
    (outcome.output, message)
}

#[test]
fn a_new_file_beside_the_reference_is_named_merged() {
    let temp = TempDir::new("merge-beside");
    let (output, message) = merged_into(&temp.0, NewFileFolder::BesideReference);
    assert_eq!(output, temp.0.join("reference.merged.mkv"));
    assert!(
        temp.0.join("reference.mkv").is_file(),
        "the reference stays"
    );
    assert_eq!(
        message,
        format!("Saved as reference.merged.mkv in {}.", temp.0.display())
    );
    assert_eq!(
        mkvmerge::identify(&locator().find(&mkvmerge::TOOL).unwrap(), &output)
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn a_new_file_goes_into_the_chosen_folder() {
    let temp = TempDir::new("merge-chosen");
    let chosen = temp.0.join("chosen");
    fs::create_dir_all(&chosen).unwrap();
    let (output, _) = merged_into(
        &temp.0,
        NewFileFolder::Chosen {
            path: chosen.to_string_lossy().into_owned(),
        },
    );
    assert_eq!(output, chosen.join("reference.mkv"));
}

/// A reference with subtitles after its audio, as nearly every real file has: the new track goes
/// after the reference's audio tracks, before the subtitles, and the check of the written file
/// looks for it there (D142 addendum). Before, mkvmerge put it there on its own while the check
/// expected it last, and refused every such file.
#[test]
fn the_new_track_goes_after_the_audio_tracks_of_a_reference_with_subtitles() {
    let temp = TempDir::new("merge-subtitles");
    let mkvmerge = locator().find(&mkvmerge::TOOL).unwrap();
    let reference = repo_root()
        .join("tests/fixtures/edge/anime-ja.mkv")
        .to_string_lossy()
        .into_owned();
    let before = mkvmerge::identify(&mkvmerge, Path::new(&reference)).unwrap();
    let params = params(
        request(
            &fixture("dub-early.ac3"),
            0,
            480,
            &reference,
            MergeTarget::NewFile,
        ),
        &temp.0,
    );
    let outcome = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &no_trash,
            stretch: None,
        },
        None,
        |_| {},
    )
    .unwrap();
    let written = mkvmerge::identify(&mkvmerge, &outcome.output).unwrap();
    let kinds: Vec<TrackKind> = written.iter().map(|t| t.kind).collect();
    assert_eq!(
        kinds,
        [
            TrackKind::Video,
            TrackKind::Audio,
            TrackKind::Audio,
            TrackKind::Audio,
            TrackKind::Subtitles,
            TrackKind::Subtitles,
            TrackKind::Subtitles,
        ]
    );
    let added = &written[3];
    assert_eq!(added.codec, "AC-3");
    assert_eq!(added.language_ietf.as_deref(), Some("de"));
    assert_eq!(added.name.as_deref(), Some("Deutsch"));
    // The reference's tracks keep their order around it.
    let kept: Vec<&mkvmerge::Track> = written[..3].iter().chain(&written[4..]).collect();
    assert_eq!(kept.len(), before.len());
    for (was, now) in before.iter().zip(kept) {
        assert_eq!(
            (was.kind, &was.codec, &was.language),
            (now.kind, &now.codec, &now.language)
        );
    }
}

#[test]
fn replacing_the_source_puts_the_original_into_the_recycle_bin() {
    let temp = TempDir::new("merge-replace");
    let reference = temp.0.join("Film.mkv");
    fs::copy(fixture("reference.mkv"), &reference).unwrap();
    let bin = temp.0.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let trash = |path: &Path| -> Result<(), NotRecycled> {
        fs::rename(path, bin.join(path.file_name().unwrap()))
            .map_err(|e| NotRecycled::Failed(e.to_string()))
    };
    let mkvmerge = locator().find(&mkvmerge::TOOL).unwrap();
    let params = params(
        request(
            &fixture("dub-delayed.mkv"),
            1,
            -1250,
            &reference.to_string_lossy(),
            MergeTarget::ReplaceSource,
        ),
        &temp.0,
    );
    let outcome = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &trash,
            stretch: None,
        },
        None,
        |_| {},
    )
    .unwrap();
    assert_eq!(outcome.output, reference);
    assert_eq!(outcome.kept_original, None);
    assert_eq!(mkvmerge::identify(&mkvmerge, &reference).unwrap().len(), 3);
    let binned: Vec<String> = fs::read_dir(&bin)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(binned, ["Film.muxo-test.original.mkv"]);
    assert_eq!(
        fs::read(bin.join(&binned[0])).unwrap(),
        fs::read(fixture("reference.mkv")).unwrap()
    );
    // Only the file and the bin are left.
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 2);

    // Muxo stopped before the job ended, then "Retry" (D218): the file already has the dub, and
    // the original is in the bin, so only the stamp tells.
    let replaced = fs::read(&reference).unwrap();
    let error = retried(&mkvmerge, &params, &trash);
    assert!(
        error.contains("changed since this job was started"),
        "{error}"
    );
    assert_eq!(fs::read(&reference).unwrap(), replaced);
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 2);
}

/// Runs `params` once more, as "Retry" does with the job's saved parameters; the refusal.
fn retried(
    mkvmerge: &Path,
    params: &MergeParams,
    trash: &dyn Fn(&Path) -> Result<(), NotRecycled>,
) -> String {
    audio_merge::merge(
        &Merge {
            mkvmerge,
            params,
            trash,
            stretch: None,
        },
        None,
        |_| {},
    )
    .unwrap_err()
    .to_string()
}

/// The proposal for track `id` of the listed `key`: its name, whether the user set it, whether
/// it is kept and whether the user set that.
fn proposed(library: &Library, key: &str, id: u32) -> (Option<String>, bool, bool, bool) {
    let file = library.file(key).unwrap();
    let FileStatus::Ready { proposal, .. } = &file.status else {
        panic!("not analysed: {:?}", file.status);
    };
    let track = proposal.tracks.iter().find(|t| t.id == id).unwrap();
    (
        track.name.value.clone(),
        track.name.manual,
        track.keep,
        track.keep_manual,
    )
}

/// D141 addendum: the user's changes to a listed file move with its tracks when "Replace source"
/// adds an audio track before its subtitles, instead of being dropped.
#[test]
fn changes_to_a_replaced_source_stay_on_their_tracks() {
    let temp = TempDir::new("merge-replace-edits");
    let film = temp.0.join("Film.mkv");
    fs::copy(repo_root().join("tests/fixtures/edge/anime-ja.mkv"), &film).unwrap();
    let key = film.to_string_lossy().into_owned();
    let locator = locator();
    let tools = AnalysisTools::find(&locator);
    let db = Arc::new(Db::open_in(&temp.0.join("data")).unwrap());

    // Listed and analysed: video 0, audio 1 and 2, subtitles 3 to 5.
    let (mut library, _) = Library::load(db.clone()).unwrap();
    library.add_pending(vec![film.clone()]);
    let analysed = analysis::analyze_file(&tools, &film, None);
    assert!(library.set_result(&film, analysed, FileStamp::of(&film)));
    let edits = [
        (2, TrackChange::Name(Some("Commentary".to_owned()))),
        (3, TrackChange::Name(Some("Signs".to_owned()))),
        (5, TrackChange::Keep(Some(false))),
    ];
    for (id, change) in edits {
        library.edit_track(&key, id, change).unwrap();
    }

    let bin = temp.0.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let trash = |path: &Path| -> Result<(), NotRecycled> {
        fs::rename(path, bin.join(path.file_name().unwrap()))
            .map_err(|e| NotRecycled::Failed(e.to_string()))
    };
    let mkvmerge = locator.find(&mkvmerge::TOOL).unwrap();
    let params = params(
        request(
            &fixture("dub-early.ac3"),
            0,
            480,
            &key,
            MergeTarget::ReplaceSource,
        ),
        &temp.0,
    );
    let outcome = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &trash,
            stretch: None,
        },
        None,
        |_| {},
    )
    .unwrap();
    assert_eq!(outcome.added_at, 3);
    let analysed = analysis::analyze_file(&tools, &film, None);
    assert!(library.set_result_after_merge(&film, analysed, FileStamp::of(&film), 3));
    assert_eq!(library.file(&key).unwrap().notice, None, "nothing dropped");

    // As stored: read the list again.
    drop(library);
    let (library, _) = Library::load(db).unwrap();
    // Only what the user set is checked; whether the rules keep a track is theirs.
    let (name, manual, _, keep_manual) = proposed(&library, &key, 2);
    assert_eq!(
        (name.as_deref(), manual, keep_manual),
        (Some("Commentary"), true, false)
    );
    // The new track has none of the changes; the subtitles behind it moved up by one ID.
    let (_, manual, _, keep_manual) = proposed(&library, &key, 3);
    assert_eq!((manual, keep_manual), (false, false));
    let (name, manual, _, keep_manual) = proposed(&library, &key, 4);
    assert_eq!(
        (name.as_deref(), manual, keep_manual),
        (Some("Signs"), true, false)
    );
    let (_, _, kept, keep_manual) = proposed(&library, &key, 6);
    assert_eq!((kept, keep_manual), (false, true), "removed by hand");
}

#[test]
fn an_original_the_recycle_bin_refuses_stays_beside_the_file() {
    let temp = TempDir::new("merge-replace-kept");
    let reference = temp.0.join("Film.mkv");
    fs::copy(fixture("reference.mkv"), &reference).unwrap();
    let refuse = |_: &Path| -> Result<(), NotRecycled> {
        Err(NotRecycled::Failed("no Recycle Bin here".to_owned()))
    };
    let mkvmerge = locator().find(&mkvmerge::TOOL).unwrap();
    let params = params(
        request(
            &fixture("dub-early.ac3"),
            0,
            480,
            &reference.to_string_lossy(),
            MergeTarget::ReplaceSource,
        ),
        &temp.0,
    );
    let outcome = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &refuse,
            stretch: None,
        },
        None,
        |_| {},
    )
    .unwrap();
    let original = temp.0.join("Film.muxo-test.original.mkv");
    assert_eq!(
        outcome.kept_original.as_ref().map(|k| k.path.as_path()),
        Some(original.as_path())
    );
    assert_eq!(
        fs::read(&original).unwrap(),
        fs::read(fixture("reference.mkv")).unwrap()
    );
    assert_eq!(mkvmerge::identify(&mkvmerge, &reference).unwrap().len(), 3);

    // "Retry" after that (D218): the original stays the only copy of the user's file, also for a
    // job an older Muxo saved without a stamp.
    let replaced = fs::read(&reference).unwrap();
    let unstamped = MergeParams {
        reference_stamp: None,
        ..params.clone()
    };
    for params in [&params, &unstamped] {
        let error = retried(&mkvmerge, params, &refuse);
        assert!(error.contains("Film.muxo-test.original.mkv"), "{error}");
        assert_eq!(fs::read(&reference).unwrap(), replaced);
        assert_eq!(
            fs::read(&original).unwrap(),
            fs::read(fixture("reference.mkv")).unwrap()
        );
    }
}

#[test]
fn a_cancelled_merge_leaves_nothing_behind() {
    let temp = TempDir::new("merge-cancel");
    let reference = temp.0.join("Film.mkv");
    fs::copy(fixture("reference.mkv"), &reference).unwrap();
    let mkvmerge = locator().find(&mkvmerge::TOOL).unwrap();
    let params = params(
        request(
            &fixture("dub-delayed.mkv"),
            1,
            -1250,
            &reference.to_string_lossy(),
            MergeTarget::ReplaceSource,
        ),
        &temp.0,
    );
    let cancel = AtomicBool::new(true);
    let result = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &no_trash,
            stretch: None,
        },
        Some(&cancel),
        |_| {},
    );
    assert!(matches!(result, Err(AppError::Cancelled(_))), "{result:?}");
    assert_eq!(
        fs::read(&reference).unwrap(),
        fs::read(fixture("reference.mkv")).unwrap()
    );
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 1);
}

#[test]
fn a_video_track_is_not_taken_as_audio() {
    let temp = TempDir::new("merge-video-track");
    let mkvmerge = locator().find(&mkvmerge::TOOL).unwrap();
    let params = params(
        request(
            &fixture("dub-delayed.mkv"),
            0,
            0,
            &fixture("reference.mkv"),
            MergeTarget::NewFile,
        ),
        &temp.0,
    );
    let result = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &no_trash,
            stretch: None,
        },
        None,
        |_| {},
    );
    assert!(
        matches!(&result, Err(AppError::InvalidInput(m)) if m.contains("not an audio track")),
        "{result:?}"
    );
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 0);
}

/// D226: a film or a dub that is only partly there is refused before anything is written.
#[test]
fn an_incomplete_file_is_not_merged() {
    let mkvmerge = locator().find(&mkvmerge::TOOL).unwrap();
    for target in [MergeTarget::ReplaceSource, MergeTarget::NewFile] {
        for cut in ["Film.mkv", "Dub.mkv"] {
            let temp = TempDir::new(&format!("merge-incomplete-{target:?}-{cut}"));
            for (name, from) in [
                ("Film.mkv", "reference.mkv"),
                ("Dub.mkv", "dub-delayed.mkv"),
            ] {
                let mut bytes = fs::read(fixture(from)).unwrap();
                if name == cut {
                    bytes.truncate(bytes.len() / 2);
                }
                fs::write(temp.0.join(name), bytes).unwrap();
            }
            let before = fs::read(temp.0.join("Film.mkv")).unwrap();
            let params = params(
                request(
                    &temp.0.join("Dub.mkv").to_string_lossy(),
                    1,
                    -1250,
                    &temp.0.join("Film.mkv").to_string_lossy(),
                    target,
                ),
                &temp.0,
            );
            let result = audio_merge::merge(
                &Merge {
                    mkvmerge: &mkvmerge,
                    params: &params,
                    trash: &no_trash,
                    stretch: None,
                },
                None,
                |_| {},
            );
            let error = result
                .expect_err("half a file must not be merged")
                .to_string();
            assert!(
                error.contains(&format!("{cut} is incomplete")),
                "{target:?}: {error}"
            );
            assert_eq!(fs::read(temp.0.join("Film.mkv")).unwrap(), before);
            assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 2);
        }
    }
}

#[test]
fn only_an_mkv_is_replaced() {
    let temp = TempDir::new("merge-replace-mp4");
    let mp4 = temp.0.join("sample.mp4");
    fs::copy(
        repo_root().join("tests/fixtures/edge/formats/sample.mp4"),
        &mp4,
    )
    .unwrap();
    let mkvmerge = locator().find(&mkvmerge::TOOL).unwrap();
    let params = params(
        request(
            &fixture("dub-early.ac3"),
            0,
            0,
            &mp4.to_string_lossy(),
            MergeTarget::ReplaceSource,
        ),
        &temp.0,
    );
    let result = audio_merge::merge(
        &Merge {
            mkvmerge: &mkvmerge,
            params: &params,
            trash: &no_trash,
            stretch: None,
        },
        None,
        |_| {},
    );
    assert!(
        matches!(result, Err(AppError::InvalidInput(_))),
        "{result:?}"
    );
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 1);
}

/// The lines of subtitle track `id` of `video` as ffmpeg takes them out, in ms.
fn subtitle_lines(dir: &Path, video: &str, id: u32) -> Vec<(i64, i64)> {
    let locator = locator();
    let video = Path::new(video);
    let tracks = mkvmerge::identify(&locator.find(&mkvmerge::TOOL).unwrap(), video).unwrap();
    let tools = ExtractTools {
        ffmpeg: locator.find(&tools::FFMPEG).unwrap(),
        ffprobe: locator.find(&tools::FFPROBE).unwrap(),
    };
    let target = dir.join(format!("track-{id}.srt"));
    extract::extract(&tools, video, &tracks, id, &target, None, None).unwrap();
    srt::parse(&fs::read_to_string(&target).unwrap())
        .iter()
        .map(|cue| {
            (
                drift::timestamp_ms(&cue.start).unwrap(),
                drift::timestamp_ms(&cue.end).unwrap(),
            )
        })
        .collect()
}

/// A subtitle track taken out with ffmpeg lies on the time of the decoded audio track (D144):
/// the loud dialogue of the speech fixtures sets in where their lines start and stops where they
/// end, to 50 ms.
#[test]
fn subtitle_lines_lie_on_the_time_of_the_decoded_track() {
    let temp = TempDir::new("align-speech-time");
    for name in ["speech-reference.mkv", "speech-dub.mkv"] {
        let video = fixture(name);
        let lines = subtitle_lines(&temp.0, &video, 2);
        assert_eq!(lines.len(), 7, "{name}: {lines:?}");
        let pcm = audio_align::decoded_track(
            Path::new(&video),
            1,
            &temp.0,
            u64::MAX,
            &locator(),
            None,
            &|_| {},
        )
        .unwrap();
        // The loudness of every 10 ms, summed over 100 ms from `from` on.
        let loudness = audio_align::peaks(&pcm, 0, 45_000, 4500)
            .unwrap()
            .mean_square;
        let tenth = |from: i64| -> f64 {
            (from / 10..from / 10 + 10)
                .filter_map(|i| usize::try_from(i).ok().and_then(|i| loudness.get(i)))
                .flatten()
                .map(|v| f64::from(*v))
                .sum()
        };
        // How much louder it gets at the starts (or quieter at the ends), moved by `shift`.
        let rise = |shift: i64, starts: bool| -> f64 {
            lines
                .iter()
                .map(|(start, end)| {
                    if starts {
                        tenth(start + shift) - tenth(start + shift - 100)
                    } else {
                        tenth(end + shift - 100) - tenth(end + shift)
                    }
                })
                .sum()
        };
        for starts in [true, false] {
            let best = (-300..=300)
                .step_by(10)
                .max_by(|a, b| rise(*a, starts).total_cmp(&rise(*b, starts)))
                .unwrap();
            assert!(
                best.abs() <= 50,
                "{name}: the dialogue {} {best} ms off the lines",
                if starts { "starts" } else { "ends" }
            );
        }
    }
}

/// Where someone speaks comes with the measurement, per source on its own file's time (D144):
/// the reference's own track and the dub's SRT file. The measurement itself stays as it was.
#[test]
fn the_lines_of_each_source_come_with_the_measurement() {
    let temp = TempDir::new("align-speech");
    let params = |other_speech: Vec<SpeechSource>| AlignParams {
        reference: fixture("speech-reference.mkv"),
        reference_track: 1,
        other: fixture("speech-dub.mkv"),
        other_track: 1,
        reference_speech: vec![SpeechSource::Track { id: 2 }],
        other_speech,
    };
    let dub_srt = SpeechSource::File {
        path: fixture("speech-dub.srt"),
    };
    let result = align(&temp.0, &params(vec![dub_srt.clone()])).unwrap();
    assert_eq!(result.verdict, AlignVerdict::Constant, "{result:?}");
    assert_near(result.offset_ms, -900, 20);
    let scene = [
        (2_000, 5_500),
        (8_000, 11_000),
        (14_500, 18_000),
        (21_000, 23_500),
        (26_000, 30_000),
        (33_000, 35_500),
        (38_000, 41_500),
    ];
    assert_eq!(
        result.speech,
        vec![
            SpeechLane {
                side: SpeechSide::Reference,
                source: SpeechSource::Track { id: 2 },
                lines: scene.to_vec(),
            },
            SpeechLane {
                side: SpeechSide::Other,
                source: dub_srt,
                lines: scene.iter().map(|(a, b)| (a + 900, b + 900)).collect(),
            },
        ]
    );
    // The track read stays in the cache of cues, for "View cues…".
    let cached = track_cues::cache_path(
        &temp.0.join("cues"),
        Path::new(&fixture("speech-reference.mkv")),
        2,
    )
    .unwrap();
    assert!(cached.is_file(), "{}", cached.display());

    // The audio track is no subtitle.
    let refused = align(&temp.0, &params(vec![SpeechSource::Track { id: 1 }]));
    assert!(
        matches!(&refused, Err(AppError::InvalidInput(m)) if m.contains("no subtitle track")),
        "{refused:?}"
    );
}

/// Cleaning up after a "Replace source" merge interrupted on a server that is off does not hold up
/// Muxo's start (D161 addendum): a test address nobody answers (TEST-NET-1), where Windows waits
/// about 40 s. Only Windows reads the server from the path.
#[cfg(windows)]
#[test]
fn cleaning_up_after_a_merge_on_a_server_that_is_off_does_not_wait() {
    use muxo_core::jobs::JobKind;
    let params = params(
        request(
            r"C:\media\dub.mkv",
            1,
            0,
            r"\\192.0.2.1\films\Film.mkv",
            MergeTarget::ReplaceSource,
        ),
        Path::new(r"\\192.0.2.1\films"),
    );
    let trash: Arc<audio_merge::Trash> = Arc::new(no_trash);
    let kind = audio_merge::MergeKind::new(
        Arc::new(std::sync::Mutex::new(Library::in_memory())),
        Arc::default(),
        Arc::new(|| {}),
        trash,
        Vec::new(),
    );
    let started = std::time::Instant::now();
    kind.recover(&serde_json::to_value(&params).unwrap())
        .unwrap();
    assert!(
        started.elapsed() < std::time::Duration::from_secs(1),
        "it waited {:?}",
        started.elapsed()
    );
}
