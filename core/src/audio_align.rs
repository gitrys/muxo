//! Lining up a second audio track with a reference track (D141): how far it has to move, and
//! whether it runs at another speed (PAL speed-up). Both tracks are decoded to mono 8 kHz with
//! ffmpeg; an onset curve (spectral flux, one value per 10 ms) marks bangs, hits and music cues,
//! which a dub shares with the original while the dialogue differs. Windows of the reference are
//! found in the second track by cross-correlation, and a line through what they found gives the
//! offset and the speed.
//!
//! Offsets are what `mkvmerge --sync` takes: a positive one delays the second track.

use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::SystemTime;

use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::extract::ExtractTools;
use crate::file_cache;
use crate::jobs::{JobContext, JobKind, JobOutcome};
use crate::mkvmerge;
use crate::speech::{self, SpeechLane, SpeechSide, SpeechSource};
use crate::subtitles::drift;
use crate::sync::{AudioDecode, decode_audio};
use crate::tools::{self, ToolLocator};
use crate::track_cues;

pub const JOB_KIND: &str = "audio-align";

/// The folder of decoded tracks in Muxo's temp folder; plan 3 draws its waveform from them.
const CACHE: &str = "align-audio";
const EXTENSION: &str = "pcm";

/// How many GB of decoded tracks are kept at most, the last used ones (D153; set in Settings ›
/// Audio sync): from [`DECODED_LIMIT_MIN_GB`] to [`DECODED_LIMIT_MAX_GB`].
pub const DECODED_LIMIT_DEFAULT_GB: u32 = 20;
pub const DECODED_LIMIT_MIN_GB: u32 = 1;
pub const DECODED_LIMIT_MAX_GB: u32 = 500;

/// `gb` in bytes, the way the limit is counted.
pub fn limit_bytes(gb: u32) -> u64 {
    u64::from(gb) * 1_000_000_000
}

/// Samples per second of the decoded tracks: enough for onsets, small for long films.
pub const SAMPLE_RATE: u32 = 8000;
/// 32 ms of samples per spectrum, one spectrum every 10 ms.
const FRAME: usize = 256;
const HOP: usize = 80;
const HOP_MS: f64 = 10.0;
/// Half the width of the running mean taken off the onset curve: 0.5 s.
const SMOOTH: usize = 50;

/// How many windows of the reference are looked for, about one a minute.
const MIN_WINDOWS: usize = 8;
const MAX_WINDOWS: usize = 40;
const WINDOW_SPACING: usize = 6000;
/// How long a window is: a tenth of the reference, 5 to 30 s.
const MIN_WINDOW: usize = 500;
const MAX_WINDOW: usize = 3000;
/// How many windows decide the speed before all are looked for.
const PROBE_WINDOWS: usize = 8;
/// The runner-up of a window's match is at least 0.5 s away from the best one.
const PEAK_EXCLUSION: usize = 50;
/// A window counts when its best match is this many times as good as the runner-up.
const MIN_CONFIDENCE: f64 = 1.3;
/// How far (in frames, 60 ms) a window may lie off the line and still belong to it.
const INLIER_FRAMES: f64 = 6.0;
/// At least this many windows, and this share of the counted ones, have to lie on the line.
const MIN_INLIERS: usize = 4;
const INLIER_SHARE: f64 = 0.6;
/// A line flatter than this is a constant offset: the nearest ratios of frame rates are 0.001
/// apart (as in `drift`).
const CONSTANT_SLOPE: f64 = 0.0002;
/// The speeds the second track is tried at before the line finds the exact one: the same, and
/// PAL speed-up either way (25/24 lies between 25/24 and 25/23.976, which the line tells apart).
const SPEEDS: [f64; 3] = [1.0, 25.0 / 24.0, 24.0 / 25.0];

/// What the measurement found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum AlignVerdict {
    /// The second track is moved by the same amount all along.
    Constant,
    /// It runs at another speed: moving alone fits only one place (plan 5 stretches it).
    Tempo,
    /// Too few windows agree: other sound, another cut, or too little to go by.
    Unsure,
}

/// One window of the reference and where it was found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AlignPoint {
    /// The middle of the window in the reference.
    pub at_ms: u32,
    /// How far the second track has to be delayed there (before any stretching).
    pub offset_ms: i32,
    /// How much better the best match is than the runner-up (1 = no better).
    pub confidence: f64,
    /// It lies on the line the result comes from.
    pub used: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AlignResult {
    pub verdict: AlignVerdict,
    /// The delay for `mkvmerge --sync`; with [`AlignVerdict::Tempo`] the one after stretching the
    /// second track by `ratio`. With [`AlignVerdict::Unsure`] the best guess, or 0.
    pub offset_ms: i32,
    /// How much longer the second track has to become to run at the reference's speed
    /// (25/23.976 = 1.0427 for PAL speed-up); 1 for a constant offset.
    pub ratio: f64,
    /// The frame rates (the second track's, the reference's) whose ratio `ratio` is, if any.
    pub frame_rates: Option<(f64, f64)>,
    pub points: Vec<AlignPoint>,
    pub reference_ms: u32,
    pub other_ms: u32,
    /// Where someone speaks by the subtitles chosen, per source, for the waveform dock (D144);
    /// the measurement does not use it. Missing in results saved before.
    #[serde(default)]
    pub speech: Vec<SpeechLane>,
}

// --- Onset curve ---

/// Builds the onset curve of samples pushed in pieces: per frame the rise of the log spectrum
/// over the frame before (spectral flux), less its running mean.
struct Onsets {
    fft: Arc<dyn Fft<f64>>,
    window: Vec<f64>,
    buffer: Vec<f64>,
    previous: Vec<f64>,
    scratch: Vec<Complex<f64>>,
    flux: Vec<f64>,
}

impl Onsets {
    fn new() -> Self {
        let window = (0..FRAME)
            .map(|i| 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / FRAME as f64).cos())
            .collect();
        Onsets {
            fft: FftPlanner::new().plan_fft_forward(FRAME),
            window,
            buffer: Vec::new(),
            previous: Vec::new(),
            scratch: vec![Complex::default(); FRAME],
            flux: Vec::new(),
        }
    }

    fn push(&mut self, samples: &[f64]) {
        self.buffer.extend_from_slice(samples);
        let mut start = 0;
        while start + FRAME <= self.buffer.len() {
            for (k, slot) in self.scratch.iter_mut().enumerate() {
                *slot = Complex::new(self.buffer[start + k] * self.window[k], 0.0);
            }
            self.fft.process(&mut self.scratch);
            let spectrum: Vec<f64> = self.scratch[1..=FRAME / 2]
                .iter()
                .map(|bin| (1.0 + 1000.0 * bin.norm()).ln())
                .collect();
            // The first frame has nothing to rise from.
            let rise = if self.previous.is_empty() {
                0.0
            } else {
                spectrum
                    .iter()
                    .zip(&self.previous)
                    .map(|(now, before)| (now - before).max(0.0))
                    .sum()
            };
            self.flux.push(rise);
            self.previous = spectrum;
            start += HOP;
        }
        self.buffer.drain(..start);
    }

    fn finish(self) -> Vec<f64> {
        above_running_mean(&self.flux)
    }
}

/// `values` less their mean over [`SMOOTH`] frames either side, at least 0: what stands out.
fn above_running_mean(values: &[f64]) -> Vec<f64> {
    let mut sums = Vec::with_capacity(values.len() + 1);
    sums.push(0.0);
    for value in values {
        sums.push(sums[sums.len() - 1] + value);
    }
    (0..values.len())
        .map(|i| {
            let from = i.saturating_sub(SMOOTH);
            let to = (i + SMOOTH + 1).min(values.len());
            let mean = (sums[to] - sums[from]) / (to - from) as f64;
            (values[i] - mean).max(0.0)
        })
        .collect()
}

/// The onset curve of samples (-1 to 1) at [`SAMPLE_RATE`].
pub fn onset_curve(samples: &[f64]) -> Vec<f64> {
    let mut onsets = Onsets::new();
    onsets.push(samples);
    onsets.finish()
}

/// The onset curve of a decoded track (mono 16-bit little-endian at [`SAMPLE_RATE`]), read in
/// pieces, so only the curve is held. A cancel stops it between pieces.
pub fn onset_curve_of(pcm: &Path, cancel: Option<&AtomicBool>) -> Result<Vec<f64>, AppError> {
    let io = |e: std::io::Error| AppError::Io(format!("{}: {e}.", pcm.display()));
    let mut file = fs::File::open(pcm).map_err(io)?;
    let mut onsets = Onsets::new();
    let mut bytes = vec![0u8; 1 << 16];
    let mut carry: Option<u8> = None;
    let mut samples = Vec::with_capacity(bytes.len() / 2 + 1);
    loop {
        check(cancel)?;
        let read = file.read(&mut bytes).map_err(io)?;
        if read == 0 {
            break;
        }
        samples.clear();
        let mut piece = &bytes[..read];
        if let Some(low) = carry.take() {
            samples.push(f64::from(i16::from_le_bytes([low, piece[0]])) / 32768.0);
            piece = &piece[1..];
        }
        let (pairs, rest) = piece.as_chunks::<2>();
        carry = rest.first().copied();
        samples.extend(
            pairs
                .iter()
                .map(|pair| f64::from(i16::from_le_bytes(*pair)) / 32768.0),
        );
        onsets.push(&samples);
    }
    Ok(onsets.finish())
}

fn check(cancel: Option<&AtomicBool>) -> Result<(), AppError> {
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        return Err(AppError::Cancelled("The job was cancelled.".to_owned()));
    }
    Ok(())
}

// --- Finding windows ---

/// Where a window was found in the other curve.
struct Found {
    /// The frame the window starts at there, to a fraction.
    position: f64,
    confidence: f64,
}

/// The other curve prepared for finding many windows in it: its spectrum, and running sums for
/// the normalized cross-correlation.
struct Matcher {
    len: usize,
    size: usize,
    spectrum: Vec<Complex<f64>>,
    sums: Vec<f64>,
    squares: Vec<f64>,
    forward: Arc<dyn Fft<f64>>,
    inverse: Arc<dyn Fft<f64>>,
}

impl Matcher {
    fn new(planner: &mut FftPlanner<f64>, other: &[f64], window: usize) -> Self {
        let size = (other.len() + window).next_power_of_two();
        let forward = planner.plan_fft_forward(size);
        let inverse = planner.plan_fft_inverse(size);
        let mut spectrum: Vec<Complex<f64>> = other.iter().map(|v| Complex::new(*v, 0.0)).collect();
        spectrum.resize(size, Complex::default());
        forward.process(&mut spectrum);
        let mut sums = Vec::with_capacity(other.len() + 1);
        let mut squares = Vec::with_capacity(other.len() + 1);
        sums.push(0.0);
        squares.push(0.0);
        for value in other {
            sums.push(sums[sums.len() - 1] + value);
            squares.push(squares[squares.len() - 1] + value * value);
        }
        Matcher {
            len: other.len(),
            size,
            spectrum,
            sums,
            squares,
            forward,
            inverse,
        }
    }

    /// Where `window` fits best, if it has anything to find and fits into the other curve.
    fn find(&self, window: &[f64]) -> Option<Found> {
        let m = window.len();
        if m == 0 || m > self.len {
            return None;
        }
        let mean = window.iter().sum::<f64>() / m as f64;
        let centred: Vec<f64> = window.iter().map(|v| v - mean).collect();
        let norm = centred.iter().map(|v| v * v).sum::<f64>().sqrt();
        if norm < 1e-9 {
            return None;
        }
        let mut product: Vec<Complex<f64>> =
            centred.iter().map(|v| Complex::new(*v, 0.0)).collect();
        product.resize(self.size, Complex::default());
        self.forward.process(&mut product);
        for (p, x) in product.iter_mut().zip(&self.spectrum) {
            *p = x * p.conj();
        }
        self.inverse.process(&mut product);
        let scale = self.size as f64;
        let scores: Vec<f64> = (0..=self.len - m)
            .map(|p| {
                let sum = self.sums[p + m] - self.sums[p];
                let square = self.squares[p + m] - self.squares[p];
                let spread = (square - sum * sum / m as f64).max(0.0).sqrt();
                if spread < 1e-9 {
                    0.0
                } else {
                    product[p].re / scale / (spread * norm)
                }
            })
            .collect();
        let (best, &top) = scores
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))?;
        if top <= 0.0 {
            return None;
        }
        let runner_up = scores
            .iter()
            .enumerate()
            .filter(|(p, _)| p.abs_diff(best) > PEAK_EXCLUSION)
            .map(|(_, score)| *score)
            .fold(0.0_f64, f64::max);
        let fraction = if best > 0 && best + 1 < scores.len() {
            let (a, b, c) = (scores[best - 1], top, scores[best + 1]);
            let bend = a - 2.0 * b + c;
            if bend.abs() > 1e-12 {
                (0.5 * (a - c) / bend).clamp(-0.5, 0.5)
            } else {
                0.0
            }
        } else {
            0.0
        };
        Some(Found {
            position: best as f64 + fraction,
            confidence: top / runner_up.max(1e-3),
        })
    }
}

/// `curve` played `speed` times as slow: what lies at frame `c` lies at `c * speed` after.
fn slowed(curve: &[f64], speed: f64) -> Vec<f64> {
    if (speed - 1.0).abs() < f64::EPSILON {
        return curve.to_vec();
    }
    let len = (curve.len() as f64 * speed).floor() as usize;
    (0..len)
        .map(|j| {
            let at = j as f64 / speed;
            let i = at.floor() as usize;
            let next = curve.get(i + 1).copied().unwrap_or(0.0);
            let here = curve.get(i).copied().unwrap_or(0.0);
            here + (next - here) * (at - i as f64)
        })
        .collect()
}

/// Where the windows of a reference `len` frames long start, and how long they are.
fn windows(len: usize) -> (Vec<usize>, usize) {
    let size = (len / 10).clamp(MIN_WINDOW, MAX_WINDOW).min(len);
    let count = (len / WINDOW_SPACING).clamp(MIN_WINDOWS, MAX_WINDOWS);
    let room = len - size;
    let mut starts: Vec<usize> = (0..count).map(|i| room * i / (count - 1)).collect();
    starts.dedup();
    (starts, size)
}

/// One window's match: the middle of the window in the reference, how far it moved in the
/// slowed curve (frames), and how sure it is.
#[derive(Debug, Clone, Copy)]
struct Shift {
    at: f64,
    lag: f64,
    confidence: f64,
}

fn shifts(
    reference: &[f64],
    matcher: &Matcher,
    starts: &[usize],
    size: usize,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<Shift>, AppError> {
    let mut found = Vec::with_capacity(starts.len());
    for &start in starts {
        check(cancel)?;
        if let Some(hit) = matcher.find(&reference[start..start + size]) {
            found.push(Shift {
                at: start as f64 + size as f64 / 2.0,
                lag: hit.position - start as f64,
                confidence: hit.confidence,
            });
        }
    }
    Ok(found)
}

/// A line `lag = intercept + slope * at` through most of `shifts`: the pair (or single shift)
/// with the most shifts near it wins, the flatter on a tie; then fitted to those by least
/// squares. Returns the line and which shifts lie on it.
fn line_through(shifts: &[Shift]) -> Option<(f64, f64, Vec<bool>)> {
    let near = |intercept: f64, slope: f64| -> Vec<bool> {
        shifts
            .iter()
            .map(|s| (s.lag - (intercept + slope * s.at)).abs() <= INLIER_FRAMES)
            .collect()
    };
    let mut best: Option<(usize, f64, f64, f64)> = None;
    let mut consider = |intercept: f64, slope: f64| {
        let count = near(intercept, slope).iter().filter(|n| **n).count();
        let better = match best {
            None => true,
            Some((most, _, _, flattest)) => {
                count > most || (count == most && slope.abs() < flattest)
            }
        };
        if better {
            best = Some((count, intercept, slope, slope.abs()));
        }
    };
    for (i, a) in shifts.iter().enumerate() {
        consider(a.lag, 0.0);
        for b in &shifts[i + 1..] {
            if (b.at - a.at).abs() > f64::EPSILON {
                let slope = (b.lag - a.lag) / (b.at - a.at);
                consider(a.lag - slope * a.at, slope);
            }
        }
    }
    let (_, intercept, slope, _) = best?;
    let on = near(intercept, slope);
    let chosen: Vec<&Shift> = shifts
        .iter()
        .zip(&on)
        .filter(|(_, n)| **n)
        .map(|(s, _)| s)
        .collect();
    let n = chosen.len() as f64;
    let mean_at = chosen.iter().map(|s| s.at).sum::<f64>() / n;
    let mean_lag = chosen.iter().map(|s| s.lag).sum::<f64>() / n;
    let spread: f64 = chosen.iter().map(|s| (s.at - mean_at).powi(2)).sum();
    let (intercept, slope) = if spread > f64::EPSILON && chosen.len() > 1 {
        let slope = chosen
            .iter()
            .map(|s| (s.at - mean_at) * (s.lag - mean_lag))
            .sum::<f64>()
            / spread;
        (mean_lag - slope * mean_at, slope)
    } else {
        (mean_lag, 0.0)
    };
    Some((intercept, slope, near(intercept, slope)))
}

/// Lines up the onset curve `other` with `reference` (both one value per 10 ms).
pub fn measure(
    reference: &[f64],
    other: &[f64],
    cancel: Option<&AtomicBool>,
) -> Result<AlignResult, AppError> {
    if reference.len() < MIN_WINDOW || other.len() < MIN_WINDOW {
        return Err(AppError::InvalidInput(
            "Both tracks have to be at least 5 seconds long to be lined up.".to_owned(),
        ));
    }
    let reference_ms = (reference.len() as f64 * HOP_MS) as u32;
    let other_ms = (other.len() as f64 * HOP_MS) as u32;
    let (starts, size) = windows(reference.len());
    let step = starts.len().div_ceil(PROBE_WINDOWS).max(1);
    let probes: Vec<usize> = starts.iter().step_by(step).copied().collect();

    // The speed most windows are found at, sure enough; the same speed on a tie.
    let mut planner = FftPlanner::new();
    let mut chosen: Option<(f64, f64, Matcher)> = None;
    for speed in SPEEDS {
        check(cancel)?;
        let matcher = Matcher::new(&mut planner, &slowed(other, speed), size);
        let score: f64 = shifts(reference, &matcher, &probes, size, cancel)?
            .iter()
            .filter(|s| s.confidence >= MIN_CONFIDENCE)
            .map(|s| s.confidence)
            .sum();
        if chosen.as_ref().is_none_or(|(best, _, _)| score > *best) {
            chosen = Some((score, speed, matcher));
        }
    }
    let Some((_, speed, matcher)) = chosen else {
        return Err(AppError::Internal("No speed was tried.".to_owned()));
    };
    let all = shifts(reference, &matcher, &starts, size, cancel)?;
    let sure: Vec<Shift> = all
        .iter()
        .copied()
        .filter(|s| s.confidence >= MIN_CONFIDENCE)
        .collect();
    let line = line_through(&sure);

    let point = |shift: &Shift, used: bool| AlignPoint {
        at_ms: (shift.at * HOP_MS).round() as u32,
        // The other track has the window's middle at (at + lag) / speed.
        offset_ms: ((shift.at - (shift.at + shift.lag) / speed) * HOP_MS).round() as i32,
        confidence: shift.confidence,
        used,
    };
    let Some((intercept, slope, on)) = line else {
        return Ok(AlignResult {
            verdict: AlignVerdict::Unsure,
            offset_ms: 0,
            ratio: 1.0,
            frame_rates: None,
            points: all.iter().map(|s| point(s, false)).collect(),
            reference_ms,
            other_ms,
            speech: Vec::new(),
        });
    };
    let used = on.iter().filter(|n| **n).count();
    let agreed = used >= MIN_INLIERS && used as f64 >= INLIER_SHARE * sure.len() as f64;
    let constant = (speed - 1.0).abs() < f64::EPSILON && slope.abs() < CONSTANT_SLOPE;
    let (intercept, slope) = if constant {
        let lags: Vec<f64> = sure
            .iter()
            .zip(&on)
            .filter(|(_, n)| **n)
            .map(|(s, _)| s.lag)
            .collect();
        (lags.iter().sum::<f64>() / lags.len().max(1) as f64, 0.0)
    } else {
        (intercept, slope)
    };
    // The slowed curve runs (1 + slope) times as slow as the reference, the other curve speed
    // times as slow as that; stretched by `ratio`, its start lies `intercept / (1 + slope)` late.
    let ratio = speed / (1.0 + slope);
    let offset_ms = (-intercept / (1.0 + slope) * HOP_MS).round() as i32;
    let verdict = if !agreed {
        AlignVerdict::Unsure
    } else if constant {
        AlignVerdict::Constant
    } else {
        AlignVerdict::Tempo
    };
    let mut on_line = on.iter();
    let points = all
        .iter()
        .map(|s| {
            let used = s.confidence >= MIN_CONFIDENCE && on_line.next().copied().unwrap_or(false);
            point(s, used && agreed)
        })
        .collect();
    Ok(AlignResult {
        verdict,
        offset_ms,
        ratio: if verdict == AlignVerdict::Constant {
            1.0
        } else {
            ratio
        },
        frame_rates: (verdict == AlignVerdict::Tempo)
            .then(|| drift::frame_rates_for(ratio))
            .flatten(),
        points,
        reference_ms,
        other_ms,
        speech: Vec::new(),
    })
}

// --- Decoded tracks, kept ---

/// The folder of decoded tracks in Muxo's temp folder `temp_dir`.
pub fn cache_dir(temp_dir: &Path) -> PathBuf {
    temp_dir.join(CACHE)
}

/// How much room decoded tracks may take: `limit` bytes (D153), and the tracks of the pair being
/// measured or heard, which stay even beyond it (D237): a pair larger than the limit would
/// otherwise lose one track to the other again and again.
#[derive(Debug, Clone, Copy)]
pub struct Room<'a> {
    pub limit: u64,
    pub pair: &'a [(&'a Path, u32)],
}

impl From<u64> for Room<'_> {
    fn from(limit: u64) -> Self {
        Room { limit, pair: &[] }
    }
}

/// Track `id` of `video` decoded to mono 16-bit PCM at [`SAMPLE_RATE`]: the one decoded before if
/// the file has not changed since, else decoded now. Written under another name and renamed when
/// whole; when the kept tracks grow beyond `limit` bytes, the least recently used go (D153).
pub fn decoded_track<'r>(
    video: &Path,
    id: u32,
    dir: &Path,
    room: impl Into<Room<'r>>,
    locator: &ToolLocator,
    cancel: Option<&AtomicBool>,
    done: &dyn Fn(f64),
) -> Result<PathBuf, AppError> {
    decoded_and_heard(video, id, dir, room, None, locator, cancel, done)
}

/// [`decoded_track`], and with `hear_rate` the same track for hearing at that rate (D155): both
/// from one ffmpeg run, as the measurement decodes the track anyway. Only what is not kept yet is
/// decoded (a track measured before D155 gets its sound alone). Returns the measured one.
#[expect(
    clippy::too_many_arguments,
    reason = "the track, its folder and limit, the rate to hear it at, and the run's tools, cancel and progress"
)]
pub fn decoded_and_heard<'r>(
    video: &Path,
    id: u32,
    dir: &Path,
    room: impl Into<Room<'r>>,
    hear_rate: Option<u32>,
    locator: &ToolLocator,
    cancel: Option<&AtomicBool>,
    done: &dyn Fn(f64),
) -> Result<PathBuf, AppError> {
    let measured = TrackAt {
        video,
        id,
        rate: SAMPLE_RATE,
    };
    let heard = hear_rate
        .filter(|rate| *rate != SAMPLE_RATE)
        .map(|rate| TrackAt { video, id, rate });
    let paths = decode_kept(measured, heard, dir, room.into(), locator, cancel, done)?;
    Ok(paths.0)
}

/// A track of a file decoded at a rate: [`SAMPLE_RATE`] for measuring, the sound card's for
/// hearing it (D154).
#[derive(Debug, Clone, Copy)]
pub struct TrackAt<'a> {
    pub video: &'a Path,
    /// mkvmerge's track ID; 0 for a bare audio file.
    pub id: u32,
    pub rate: u32,
}

/// [`decoded_track`] at any rate, kept in the same folder under the same limit: mono 16-bit PCM
/// on the file's time line, so a track heard lies where it was measured.
pub fn decoded_at<'r>(
    track: TrackAt<'_>,
    dir: &Path,
    room: impl Into<Room<'r>>,
    locator: &ToolLocator,
    cancel: Option<&AtomicBool>,
    done: &dyn Fn(f64),
) -> Result<PathBuf, AppError> {
    Ok(decode_kept(track, None, dir, room.into(), locator, cancel, done)?.0)
}

/// Track `first` and, with `second`, the same track of the same file at another rate: the kept
/// ones are taken (and marked as used), the missing ones decoded in one run, each written under
/// another name and renamed when whole. Then the folder is pruned to `limit`, keeping both.
fn decode_kept(
    first: TrackAt<'_>,
    second: Option<TrackAt<'_>>,
    dir: &Path,
    room: Room<'_>,
    locator: &ToolLocator,
    cancel: Option<&AtomicBool>,
    done: &dyn Fn(f64),
) -> Result<(PathBuf, Option<PathBuf>), AppError> {
    let io = |path: &Path, e: std::io::Error| AppError::Io(format!("{}: {e}.", path.display()));
    let tracks: Vec<TrackAt<'_>> = std::iter::once(first).chain(second).collect();
    if tracks.iter().any(|t| t.rate == 0) {
        return Err(AppError::InvalidInput(
            "A track cannot be decoded at 0 samples per second.".to_owned(),
        ));
    }
    // (rate, kept file, file while it is written)
    let mut files = Vec::new();
    for track in &tracks {
        let key = decoded_name(*track)?;
        files.push((
            track.rate,
            dir.join(format!("{key}.{EXTENSION}")),
            dir.join(format!("{key}.{EXTENSION}.muxo-part")),
        ));
    }
    let missing: Vec<&(u32, PathBuf, PathBuf)> =
        files.iter().filter(|(_, pcm, _)| !pcm.is_file()).collect();
    for (_, pcm, _) in files.iter().filter(|(_, pcm, _)| pcm.is_file()) {
        mark_used(pcm);
    }
    if let Some((rate, _, part)) = missing.first() {
        fs::create_dir_all(dir).map_err(|e| io(dir, e))?;
        decode_audio(
            &AudioDecode {
                video: first.video,
                audio_id: first.id,
                sample_rate: *rate,
                format: "s16le",
                output: part,
                on_timeline: true,
                also: missing
                    .get(1)
                    .map(|(rate, _, part)| (*rate, part.as_path())),
            },
            locator,
            cancel,
            done,
        )?;
        for (index, (_, pcm, part)) in missing.iter().enumerate() {
            if let Err(e) = fs::rename(part, pcm) {
                for (_, _, left) in &missing[index..] {
                    let _ = fs::remove_file(left);
                }
                return Err(io(pcm, e));
            }
        }
    } else {
        done(1.0);
    }
    let kept: Vec<&Path> = files.iter().map(|(_, pcm, _)| pcm.as_path()).collect();
    let pair = files_of(dir, room.pair)?;
    let kept: Vec<&Path> = kept
        .into_iter()
        .chain(pair.iter().map(PathBuf::as_path))
        .collect();
    prune(dir, &kept, room.limit);
    let mut paths = files.into_iter().map(|(_, pcm, _)| pcm);
    let measured = paths
        .next()
        .ok_or_else(|| AppError::Internal("A decoded track has no file name.".to_owned()))?;
    Ok((measured, paths.next()))
}

/// The name of track `id` of `video` in the folder of decoded tracks: it changes with the file.
fn cache_key(video: &Path, id: u32) -> Result<String, AppError> {
    Ok(format!(
        "{}-{}",
        file_cache::video_key(video),
        file_cache::key(video, id)?
    ))
}

/// The name of a decoded track without its extension: the measured ones keep the names they had
/// before D154, the others carry their rate. All start with the video's key, so [`forget`] finds
/// them.
fn decoded_name(track: TrackAt<'_>) -> Result<String, AppError> {
    let key = cache_key(track.video, track.id)?;
    Ok(if track.rate == SAMPLE_RATE {
        key
    } else {
        format!("{key}-{}", track.rate)
    })
}

/// Track `id` of `video` as decoded before, if it is still kept and the file has not changed
/// since; decodes nothing (the view of D143 draws only what a measurement decoded).
pub fn cached_track(video: &Path, id: u32, dir: &Path) -> Result<Option<PathBuf>, AppError> {
    let track = TrackAt {
        video,
        id,
        rate: SAMPLE_RATE,
    };
    cached_at(track, dir)
}

/// [`cached_track`] at any rate.
pub fn cached_at(track: TrackAt<'_>, dir: &Path) -> Result<Option<PathBuf>, AppError> {
    let pcm = dir.join(format!("{}.{EXTENSION}", decoded_name(track)?));
    Ok(pcm.is_file().then_some(pcm))
}

/// Removes tracks left half decoded by a crash from `dir`; the whole ones are renamed in one step.
pub fn remove_parts(dir: &Path) {
    if let Ok(entries) = fs::read_dir(dir) {
        for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
            if path.to_string_lossy().ends_with(".muxo-part") {
                let _ = fs::remove_file(&path);
            }
        }
    }
}

fn is_decoded(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == EXTENSION)
}

fn mark_used(path: &Path) {
    let touched = fs::OpenOptions::new()
        .write(true)
        .open(path)
        .and_then(|file| file.set_modified(SystemTime::now()));
    if let Err(e) = touched {
        log::warn!("{} could not be marked as used: {e}", path.display());
    }
}

/// What is decoded in `dir` of each of `tracks` (file and track), at any rate.
fn files_of(dir: &Path, tracks: &[(&Path, u32)]) -> Result<Vec<PathBuf>, AppError> {
    let keys = tracks
        .iter()
        .map(|(video, id)| cache_key(video, *id))
        .collect::<Result<Vec<String>, AppError>>()?;
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(Vec::new());
    };
    Ok(entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            let stem = path.file_stem().map(|s| s.to_string_lossy());
            is_decoded(path)
                && stem.is_some_and(|stem| {
                    keys.iter().any(|key| {
                        stem.strip_prefix(key.as_str())
                            .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
                    })
                })
        })
        .collect())
}

/// Removes decoded tracks in `dir` beyond `limit` bytes, the least recently used first (D153);
/// `current`, which the measurement uses now (the track measured and the one to hear, D155), always
/// stays, even when it alone is larger. A track still being decoded is not counted.
fn prune(dir: &Path, current: &[&Path], limit: u64) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    // Newest first, with their sizes.
    let mut others: Vec<(SystemTime, u64, PathBuf)> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| !current.contains(&path.as_path()) && is_decoded(path))
        .map(|path| {
            let meta = fs::metadata(&path).ok();
            let used = meta
                .as_ref()
                .and_then(|m| m.modified().ok())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            (used, meta.map_or(0, |m| m.len()), path)
        })
        .collect();
    others.sort_by_key(|(used, _, _)| std::cmp::Reverse(*used));
    let mut total = current
        .iter()
        .map(|path| fs::metadata(path).map_or(0, |m| m.len()))
        .fold(0u64, u64::saturating_add);
    for (_, size, path) in others {
        total = total.saturating_add(size);
        if total > limit
            && let Err(e) = fs::remove_file(&path)
        {
            log::warn!("{} could not be removed: {e}", path.display());
        }
    }
}

/// Removes the decoded tracks of `video` (it was replaced); returns how many.
pub fn forget(dir: &Path, video: &Path) -> usize {
    let prefix = format!("{}-", file_cache::video_key(video));
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0;
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        let ours = path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(&prefix));
        if ours && is_decoded(&path) && fs::remove_file(&path).is_ok() {
            removed += 1;
        }
    }
    removed
}

// --- Peaks for the view (D143) ---

/// The most buckets one call of [`peaks`] returns: three widths of a wide window, as the view
/// loads a width on each side of what it shows.
pub const MAX_BUCKETS: u32 = 12_000;
const SAMPLES_PER_MS: i64 = SAMPLE_RATE as i64 / 1000;

/// The lowest and highest sample (-1 to 1) of each slice of a stretch of a decoded track, and the
/// mean of their squares (loudness: the view averages it over neighbouring slices for the
/// envelope, then takes the root); `None` where the slice lies before its start or after its end.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Peaks {
    pub min: Vec<Option<f32>>,
    pub max: Vec<Option<f32>>,
    pub mean_square: Vec<Option<f32>>,
    /// How long the whole track is.
    pub duration_ms: u32,
}

/// The peaks of `from_ms`..`to_ms` of the decoded track `pcm`, in `buckets` equal slices. Only
/// that stretch is read. Each slice holds at least one sample, so the stretch has to be at least
/// `buckets` samples long.
pub fn peaks(pcm: &Path, from_ms: i64, to_ms: i64, buckets: u32) -> Result<Peaks, AppError> {
    if buckets == 0 || buckets > MAX_BUCKETS {
        return Err(AppError::InvalidInput(format!(
            "The view asks for {buckets} slices; 1 to {MAX_BUCKETS} are possible."
        )));
    }
    let length = to_ms.saturating_sub(from_ms).saturating_mul(SAMPLES_PER_MS);
    if length < i64::from(buckets) {
        return Err(AppError::InvalidInput(format!(
            "The view from {from_ms} to {to_ms} ms is too short for {buckets} slices."
        )));
    }
    let io = |e: std::io::Error| AppError::Io(format!("{}: {e}.", pcm.display()));
    let file = fs::File::open(pcm).map_err(io)?;
    let total = i64::try_from(file.metadata().map_err(io)?.len() / 2).unwrap_or(i64::MAX);
    let duration_ms = u32::try_from(total / SAMPLES_PER_MS).unwrap_or(u32::MAX);
    let count = buckets as usize;
    let mut low: Vec<Option<i16>> = vec![None; count];
    let mut high: Vec<Option<i16>> = vec![None; count];
    let mut squares = vec![0f64; count];
    let mut samples = vec![0u32; count];

    let start = from_ms.saturating_mul(SAMPLES_PER_MS);
    let first = start.max(0);
    let last = start.saturating_add(length).min(total);
    if first < last {
        let mut reader = std::io::BufReader::with_capacity(1 << 16, file);
        reader
            .seek(SeekFrom::Start(first.unsigned_abs() * 2))
            .map_err(io)?;
        let mut bytes = vec![0u8; 1 << 16];
        let mut at = first;
        while at < last {
            let want = usize::try_from((last - at) * 2)
                .unwrap_or(usize::MAX)
                .min(bytes.len());
            reader.read_exact(&mut bytes[..want]).map_err(io)?;
            for pair in bytes[..want].as_chunks::<2>().0 {
                let sample = i16::from_le_bytes(*pair);
                // The slice of sample `at`: whole numbers, so every sample lands in exactly one.
                let slot = usize::try_from((at - start) * i64::from(buckets) / length)
                    .unwrap_or(0)
                    .min(count - 1);
                low[slot] = Some(low[slot].map_or(sample, |l| l.min(sample)));
                high[slot] = Some(high[slot].map_or(sample, |h| h.max(sample)));
                let value = f64::from(sample) / 32768.0;
                squares[slot] += value * value;
                samples[slot] += 1;
                at += 1;
            }
        }
    }
    let scale = |values: Vec<Option<i16>>| {
        values
            .into_iter()
            .map(|v| v.map(|s| f32::from(s) / 32768.0))
            .collect()
    };
    Ok(Peaks {
        min: scale(low),
        max: scale(high),
        mean_square: squares
            .iter()
            .zip(&samples)
            .map(|(sum, n)| (*n > 0).then(|| (sum / f64::from(*n)) as f32))
            .collect(),
        duration_ms,
    })
}

/// The longest stretch [`onsets`] reads: closer views only (up to 2 min, with as much again on
/// each side), the whole film would be a carpet.
pub const MAX_ONSET_SPAN_MS: i64 = 360_000;
/// Read around the stretch, so the running mean of the curve has its context there too.
const ONSET_MARGIN_MS: i64 = 600;

/// The onset curve of a stretch of a decoded track: one value every `step_ms`, the first at
/// `start_ms` (the middle of its frame); how strongly sound sets in there (bangs, hits, clicks).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OnsetCurve {
    pub start_ms: i32,
    pub step_ms: u32,
    pub values: Vec<f32>,
}

/// The onsets in `from_ms`..`to_ms` of the decoded track `pcm` (D143 addendum), for marking what
/// sets in sharply in the waveforms: the curve the measurement lines up (D141), read with a
/// margin and cut to the stretch. Empty where the stretch lies outside the track.
pub fn onsets(pcm: &Path, from_ms: i64, to_ms: i64) -> Result<OnsetCurve, AppError> {
    if to_ms <= from_ms || to_ms - from_ms > MAX_ONSET_SPAN_MS {
        return Err(AppError::InvalidInput(format!(
            "Onsets are read for up to {} minutes, not from {from_ms} to {to_ms} ms.",
            MAX_ONSET_SPAN_MS / 60_000
        )));
    }
    let io = |e: std::io::Error| AppError::Io(format!("{}: {e}.", pcm.display()));
    let file = fs::File::open(pcm).map_err(io)?;
    let total = i64::try_from(file.metadata().map_err(io)?.len() / 2).unwrap_or(i64::MAX);
    let first = from_ms
        .saturating_sub(ONSET_MARGIN_MS)
        .saturating_mul(SAMPLES_PER_MS)
        .max(0);
    let last = to_ms
        .saturating_add(ONSET_MARGIN_MS)
        .saturating_mul(SAMPLES_PER_MS)
        .min(total);
    let empty = OnsetCurve {
        start_ms: i32::try_from(from_ms).unwrap_or(0),
        step_ms: HOP_MS as u32,
        values: Vec::new(),
    };
    if first >= last {
        return Ok(empty);
    }
    let mut reader = std::io::BufReader::new(file);
    reader
        .seek(SeekFrom::Start(first.unsigned_abs() * 2))
        .map_err(io)?;
    let mut bytes = vec![0u8; usize::try_from((last - first) * 2).unwrap_or(0)];
    reader.read_exact(&mut bytes).map_err(io)?;
    let samples: Vec<f64> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| f64::from(i16::from_le_bytes(*pair)) / 32768.0)
        .collect();
    let curve = onset_curve(&samples);
    // Frame `k` covers samples `first + k * HOP` on, its middle half a frame later.
    let time = |k: usize| (first + (k * HOP + FRAME / 2) as i64) / SAMPLES_PER_MS;
    let kept: Vec<(i64, f32)> = curve
        .iter()
        .enumerate()
        .map(|(k, v)| (time(k), *v as f32))
        .filter(|(at, _)| *at >= from_ms && *at < to_ms)
        .collect();
    let Some((start, _)) = kept.first() else {
        return Ok(empty);
    };
    Ok(OnsetCurve {
        start_ms: i32::try_from(*start).unwrap_or(0),
        step_ms: HOP_MS as u32,
        values: kept.into_iter().map(|(_, v)| v).collect(),
    })
}

// --- The job ---

/// What one measurement lines up: also what "Measure offset" asks for.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AlignParams {
    pub reference: String,
    pub reference_track: u32,
    pub other: String,
    pub other_track: u32,
    /// Subtitles that tell where someone speaks in the reference, to show (D144); none in jobs
    /// saved before.
    #[serde(default)]
    pub reference_speech: Vec<SpeechSource>,
    /// The same for the other file, on its own time.
    #[serde(default)]
    pub other_speech: Vec<SpeechSource>,
}

/// The lines of `sources` for `video`, one lane each.
fn lanes_of(
    video: &Path,
    side: SpeechSide,
    sources: &[SpeechSource],
    cue_cache: &Path,
    locator: &ToolLocator,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<SpeechLane>, AppError> {
    if sources.is_empty() {
        return Ok(Vec::new());
    }
    let tracks = mkvmerge::identify_cancellable(&locator.find(&mkvmerge::TOOL)?, video, cancel)?;
    let tools = ExtractTools {
        ffmpeg: locator.find(&tools::FFMPEG)?,
        ffprobe: locator.find(&tools::FFPROBE)?,
    };
    speech::lanes(video, side, &tracks, sources, &tools, cue_cache, cancel)
}

/// Decodes both tracks and lines them up (D141); reads where someone speaks by the subtitles
/// chosen (D144), those of a track kept in `cue_cache` (D97). With `hear_rate` (the sound card's)
/// the same run also keeps both tracks to hear them (D155).
#[expect(
    clippy::too_many_arguments,
    reason = "the pair, where decoded tracks are kept and how much, the rate to hear them at, the cues, and the run's tools, cancel and progress"
)]
pub fn align(
    params: &AlignParams,
    dir: &Path,
    limit: u64,
    hear_rate: Option<u32>,
    cue_cache: &Path,
    locator: &ToolLocator,
    cancel: Option<&AtomicBool>,
    progress: &dyn Fn(Option<f64>, &str),
) -> Result<AlignResult, AppError> {
    let pair = [
        (Path::new(&params.reference), params.reference_track),
        (Path::new(&params.other), params.other_track),
    ];
    let room = Room { limit, pair: &pair };
    progress(Some(0.0), "Decoding the reference track…");
    let reference = decoded_and_heard(
        Path::new(&params.reference),
        params.reference_track,
        dir,
        room,
        hear_rate,
        locator,
        cancel,
        &|done| {
            progress(
                Some(0.4 * done),
                &format!("Decoding the reference track… {:.0} %", done * 100.0),
            );
        },
    )?;
    progress(Some(0.4), "Decoding the other track…");
    let other = decoded_and_heard(
        Path::new(&params.other),
        params.other_track,
        dir,
        room,
        hear_rate,
        locator,
        cancel,
        &|done| {
            progress(
                Some(0.4 + 0.4 * done),
                &format!("Decoding the other track… {:.0} %", done * 100.0),
            );
        },
    )?;
    let reading = !params.reference_speech.is_empty() || !params.other_speech.is_empty();
    if reading {
        progress(Some(0.8), "Reading subtitles…");
    }
    let mut speech = lanes_of(
        Path::new(&params.reference),
        SpeechSide::Reference,
        &params.reference_speech,
        cue_cache,
        locator,
        cancel,
    )?;
    speech.extend(lanes_of(
        Path::new(&params.other),
        SpeechSide::Other,
        &params.other_speech,
        cue_cache,
        locator,
        cancel,
    )?);
    // Neither may be removed by the other's pruning while it is read: both were just used.
    progress(
        Some(if reading { 0.85 } else { 0.8 }),
        "Comparing the tracks…",
    );
    let reference = onset_curve_of(&reference, cancel)?;
    let other = onset_curve_of(&other, cancel)?;
    Ok(AlignResult {
        speech,
        ..measure(&reference, &other, cancel)?
    })
}

/// A line for the job list: what was found, in the words of the result.
pub fn message(result: &AlignResult) -> String {
    let seconds = |ms: i32| format!("{:+.3} s", f64::from(ms) / 1000.0);
    match result.verdict {
        AlignVerdict::Constant => format!(
            "The other track needs a delay of {}.",
            seconds(result.offset_ms)
        ),
        AlignVerdict::Tempo => match result.frame_rates {
            Some((from, to)) => format!(
                "The other track runs at another speed ({from} → {to} fps); stretched, it needs a delay of {}.",
                seconds(result.offset_ms)
            ),
            None => format!(
                "The other track runs at another speed (factor {:.5}, no known frame rate pair); stretched, it needs a delay of {}.",
                result.ratio,
                seconds(result.offset_ms)
            ),
        },
        AlignVerdict::Unsure => {
            "No reliable offset found: the tracks may not match, or differ in cut.".to_owned()
        }
    }
}

pub struct AlignKind {
    tools: Arc<ToolLocator>,
    /// Decoded tracks go to `<temp_dir>/align-audio/`.
    temp_dir: PathBuf,
    /// How many GB of them are kept (D153), shared with the setting: a waiting measurement takes
    /// the value when it starts.
    limit_gb: Arc<AtomicU32>,
}

impl AlignKind {
    pub fn new(tools: Arc<ToolLocator>, temp_dir: PathBuf, limit_gb: Arc<AtomicU32>) -> Self {
        AlignKind {
            tools,
            temp_dir,
            limit_gb,
        }
    }
}

impl JobKind for AlignKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let params: AlignParams = serde_json::from_value(params.clone())
            .map_err(|e| AppError::Internal(format!("Invalid align parameters: {e}.")))?;
        context.check_cancelled()?;
        let progress = |fraction: Option<f64>, message: &str| {
            if let Err(e) = context.progress(fraction, message) {
                log::warn!("Storing the progress of job {} failed: {e}", context.id());
            }
        };
        // Without a sound card the measurement goes on; Audio sync prepares the sound when the
        // episode is opened (D155).
        let hear_rate = crate::sound::output_rate()
            .inspect_err(|e| log::info!("Measuring without keeping the sound to hear: {e}"))
            .ok();
        let result = align(
            &params,
            &cache_dir(&self.temp_dir),
            limit_bytes(self.limit_gb.load(Ordering::Relaxed)),
            hear_rate,
            &track_cues::cache_dir(&self.temp_dir),
            &self.tools,
            Some(context.cancel_flag()),
            &progress,
        )?;
        context.finish(&message(&result), Some(JobOutcome::AudioAligned { result }))
    }

    /// A track half decoded by a crash goes; the whole ones are renamed in one step.
    fn recover(&self, _params: &serde_json::Value) -> Result<(), AppError> {
        remove_parts(&cache_dir(&self.temp_dir));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A deterministic pseudo-random number generator (no dependency for tests).
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    /// Times (in frames, to a fraction) of events at random, about `per_second` a second.
    fn events(seed: u64, frames: usize, per_second: f64) -> Vec<f64> {
        let mut random = Lcg(seed);
        let mut events = Vec::new();
        for frame in 0..frames {
            if random.next() < per_second / 100.0 {
                events.push(frame as f64 + random.next());
            }
        }
        events
    }

    /// An onset curve with a small bump at every event, mapped by `map` (frames → frames).
    fn curve(events: &[f64], frames: usize, map: impl Fn(f64) -> f64) -> Vec<f64> {
        let mut curve = vec![0.0; frames];
        for &event in events {
            let at = map(event);
            for (i, value) in curve.iter_mut().enumerate() {
                let d = i as f64 - at;
                if d.abs() < 4.0 {
                    *value += (-d * d / 2.0).exp();
                }
            }
        }
        curve
    }

    /// The reference: a soundtrack plus its own dialogue.
    fn reference(frames: usize) -> (Vec<f64>, Vec<f64>) {
        let soundtrack = events(1, frames, 3.0);
        let mut all = soundtrack.clone();
        all.extend(events(2, frames, 2.0));
        (soundtrack, curve(&all, frames, |t| t))
    }

    /// A dub of `soundtrack`: the reference's event at `t` lies at `map(t)`, plus other dialogue.
    fn dub(soundtrack: &[f64], frames: usize, map: impl Fn(f64) -> f64 + Copy) -> Vec<f64> {
        let mut dub = curve(soundtrack, frames, map);
        for (value, extra) in dub
            .iter_mut()
            .zip(curve(&events(3, frames, 2.0), frames, |t| t))
        {
            *value += extra;
        }
        dub
    }

    #[test]
    fn a_later_dub_is_moved_earlier() {
        let (soundtrack, reference) = reference(12_000);
        // Everything 1.25 s later in the dub.
        let other = dub(&soundtrack, 12_000, |t| t + 125.0);
        let result = measure(&reference, &other, None).unwrap();
        assert_eq!(result.verdict, AlignVerdict::Constant);
        assert!(
            (result.offset_ms + 1250).abs() <= 10,
            "{}",
            result.offset_ms
        );
        assert!((result.ratio - 1.0).abs() < 1e-9);
        assert!(result.points.iter().filter(|p| p.used).count() >= MIN_INLIERS);
    }

    #[test]
    fn an_earlier_dub_is_delayed() {
        let (soundtrack, reference) = reference(12_000);
        let other = dub(&soundtrack, 12_000, |t| t - 48.0);
        let result = measure(&reference, &other, None).unwrap();
        assert_eq!(result.verdict, AlignVerdict::Constant);
        assert!((result.offset_ms - 480).abs() <= 10, "{}", result.offset_ms);
    }

    #[test]
    fn pal_speed_up_is_a_tempo_with_its_frame_rates() {
        let (soundtrack, reference) = reference(30_000);
        let speed = 25.0 / 23.976;
        // Played faster, then 0.8 s later.
        let other = dub(&soundtrack, 30_000, |t| t / speed + 80.0);
        let result = measure(&reference, &other, None).unwrap();
        assert_eq!(result.verdict, AlignVerdict::Tempo);
        assert!((result.ratio - speed).abs() < 0.0002, "{}", result.ratio);
        assert_eq!(result.frame_rates, Some((25.0, 23.976)));
        // Stretched by `speed`, the 0.8 s become 0.834 s.
        assert!((result.offset_ms + 834).abs() <= 15, "{}", result.offset_ms);
    }

    #[test]
    fn a_slowed_down_dub_is_a_tempo_too() {
        let (soundtrack, reference) = reference(30_000);
        let speed = 23.976 / 25.0;
        let other = dub(&soundtrack, 30_000, |t| t / speed - 30.0);
        let result = measure(&reference, &other, None).unwrap();
        assert_eq!(result.verdict, AlignVerdict::Tempo);
        assert_eq!(result.frame_rates, Some((23.976, 25.0)));
    }

    #[test]
    fn a_tenth_of_a_percent_is_found_by_the_line() {
        // 24 → 23.976 fps over 5 minutes: 0.3 s apart at the end.
        let (soundtrack, reference) = reference(30_000);
        let speed = 24.0 / 23.976;
        let other = dub(&soundtrack, 30_000, |t| t / speed + 20.0);
        let result = measure(&reference, &other, None).unwrap();
        assert_eq!(result.verdict, AlignVerdict::Tempo);
        assert_eq!(result.frame_rates, Some((24.0, 23.976)));
    }

    #[test]
    fn unrelated_sound_is_unsure() {
        let (_, reference) = reference(12_000);
        let unrelated = curve(&events(9, 12_000, 4.0), 12_000, |t| t);
        let result = measure(&reference, &unrelated, None).unwrap();
        assert_eq!(result.verdict, AlignVerdict::Unsure);
    }

    #[test]
    fn another_cut_is_unsure() {
        // From the middle on, the dub is 4 s further behind: a scene more.
        let (soundtrack, reference) = reference(20_000);
        let other = dub(&soundtrack, 20_000, |t| {
            if t < 10_000.0 { t + 50.0 } else { t + 450.0 }
        });
        let result = measure(&reference, &other, None).unwrap();
        assert_eq!(result.verdict, AlignVerdict::Unsure);
    }

    #[test]
    fn short_tracks_are_refused() {
        assert!(matches!(
            measure(&[0.0; 100], &[0.0; 1000], None),
            Err(AppError::InvalidInput(_))
        ));
    }

    #[test]
    fn a_cancel_stops_the_measurement() {
        let (soundtrack, reference) = reference(12_000);
        let other = dub(&soundtrack, 12_000, |t| t);
        let cancel = AtomicBool::new(true);
        assert!(matches!(
            measure(&reference, &other, Some(&cancel)),
            Err(AppError::Cancelled(_))
        ));
    }

    #[test]
    fn the_onset_curve_rises_where_a_burst_starts() {
        // 2 s of silence with a burst of noise from 1 s on.
        let mut random = Lcg(5);
        let samples: Vec<f64> = (0..16_000)
            .map(|i| if i >= 8000 { random.next() - 0.5 } else { 0.0 })
            .collect();
        let curve = onset_curve(&samples);
        let peak = curve
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i)
            .unwrap();
        // The frame that first reaches into the burst starts at 1 s less one frame.
        assert!((95..=100).contains(&peak), "{peak}");
    }

    #[test]
    fn the_onset_curve_of_a_file_reads_odd_pieces() {
        let dir = std::env::temp_dir().join(format!("muxo-test-onsets-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut random = Lcg(6);
        let samples: Vec<i16> = (0..80_001)
            .map(|i| {
                if (i / 4000) % 3 == 0 {
                    ((random.next() - 0.5) * 20_000.0) as i16
                } else {
                    0
                }
            })
            .collect();
        let path = dir.join("track.pcm");
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        fs::write(&path, &bytes).unwrap();
        let from_file = onset_curve_of(&path, None).unwrap();
        let direct = onset_curve(
            &samples
                .iter()
                .map(|s| f64::from(*s) / 32768.0)
                .collect::<Vec<_>>(),
        );
        assert_eq!(from_file.len(), direct.len());
        assert!(
            from_file
                .iter()
                .zip(&direct)
                .all(|(a, b)| (a - b).abs() < 1e-9)
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn windows_cover_the_reference() {
        let (starts, size) = windows(720_000);
        assert_eq!(size, MAX_WINDOW);
        assert_eq!(starts.len(), MAX_WINDOWS);
        assert_eq!(starts[0], 0);
        assert_eq!(starts[starts.len() - 1] + size, 720_000);
        let (starts, size) = windows(4500);
        assert_eq!(size, MIN_WINDOW);
        assert_eq!(starts.len(), MIN_WINDOWS);
    }

    #[test]
    fn messages_say_what_to_do() {
        let result = AlignResult {
            verdict: AlignVerdict::Constant,
            offset_ms: -1250,
            ratio: 1.0,
            frame_rates: None,
            points: Vec::new(),
            reference_ms: 0,
            other_ms: 0,
            speech: Vec::new(),
        };
        assert_eq!(
            message(&result),
            "The other track needs a delay of -1.250 s."
        );
    }

    /// A folder of its own for test `name`, emptied.
    fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("muxo-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_pcm(path: &Path, samples: &[i16]) {
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        fs::write(path, bytes).unwrap();
    }

    fn scaled(values: &[i16]) -> Vec<Option<f32>> {
        values
            .iter()
            .map(|v| Some(f32::from(*v) / 32768.0))
            .collect()
    }

    #[test]
    fn peaks_are_the_lowest_and_highest_sample_of_each_slice() {
        let dir = test_dir("peaks-slices");
        let path = dir.join("track.pcm");
        let samples: Vec<i16> = (0..16_000).map(|i| i as i16).collect();
        write_pcm(&path, &samples);
        let peaks = peaks(&path, 0, 2000, 4).unwrap();
        assert_eq!(peaks.min, scaled(&[0, 4000, 8000, 12_000]));
        assert_eq!(peaks.max, scaled(&[3999, 7999, 11_999, 15_999]));
        assert_eq!(peaks.duration_ms, 2000);
        assert_eq!(peaks.mean_square.len(), 4);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn mean_squares_are_the_loudness_of_each_slice() {
        let dir = test_dir("peaks-mean-square");
        let path = dir.join("track.pcm");
        // A square wave at half scale, then silence: 2000 samples of each.
        let mut samples: Vec<i16> = (0..2000)
            .map(|i| if i % 2 == 0 { 16_384 } else { -16_384 })
            .collect();
        samples.extend([0i16; 2000]);
        write_pcm(&path, &samples);
        let halves = peaks(&path, 0, 500, 2).unwrap();
        assert_eq!(halves.mean_square, vec![Some(0.25), Some(0.0)]);
        // 4000 samples in 3 slices (1334, 1333, 1333): the middle one is 666 loud ones of 1333.
        let uneven = peaks(&path, 0, 500, 3).unwrap();
        let middle = uneven.mean_square[1].unwrap();
        assert!((middle - 0.25 * 666.0 / 1333.0).abs() < 1e-6, "{middle}");
        // Outside the track nothing, as for min and max.
        let partly = peaks(&path, -500, 500, 4).unwrap();
        assert_eq!(partly.mean_square[0], None);
        assert_eq!(partly.mean_square[1], None);
        assert_eq!(partly.mean_square[2], Some(0.25));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn peaks_of_uneven_slices_take_every_sample_once() {
        let dir = test_dir("peaks-uneven");
        let path = dir.join("track.pcm");
        let mut samples = vec![0i16; 8000];
        // 8000 samples in 3 slices: the second one starts at sample 2667.
        samples[2666] = -30_000;
        samples[2667] = 30_000;
        write_pcm(&path, &samples);
        let peaks = peaks(&path, 0, 1000, 3).unwrap();
        assert_eq!(peaks.min, scaled(&[-30_000, 0, 0]));
        assert_eq!(peaks.max, scaled(&[0, 30_000, 0]));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn peaks_before_the_start_and_after_the_end_are_empty() {
        let dir = test_dir("peaks-outside");
        let path = dir.join("track.pcm");
        write_pcm(&path, &[100; 8000]);
        let partly = peaks(&path, -500, 1500, 4).unwrap();
        let some = Some(100.0 / 32768.0);
        assert_eq!(partly.min, vec![None, some, some, None]);
        assert_eq!(partly.max, vec![None, some, some, None]);
        assert_eq!(partly.duration_ms, 1000);
        let beyond = peaks(&path, 5000, 6000, 10).unwrap();
        assert!(beyond.min.iter().chain(&beyond.max).all(Option::is_none));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn peaks_refuse_impossible_slices() {
        let dir = test_dir("peaks-refused");
        let path = dir.join("track.pcm");
        write_pcm(&path, &[0; 8000]);
        for (from, to, buckets) in [
            (0, 1000, 0),
            (0, 1000, MAX_BUCKETS + 1),
            (500, 500, 1),
            (500, 400, 1),
            // 1 ms holds 8 samples, not 9 slices.
            (0, 1, 9),
        ] {
            assert!(
                matches!(
                    peaks(&path, from, to, buckets),
                    Err(AppError::InvalidInput(_))
                ),
                "{from}..{to} in {buckets}"
            );
        }
        assert!(matches!(
            peaks(&dir.join("gone.pcm"), 0, 1000, 1),
            Err(AppError::Io(_))
        ));
        fs::remove_dir_all(&dir).unwrap();
    }

    /// 3 s of silence with a burst of noise from 1.0 to 1.3 s.
    fn burst_track(path: &Path) {
        let mut random = Lcg(3);
        let samples: Vec<i16> = (0..24_000)
            .map(|i| {
                if (8000..10_400).contains(&i) {
                    ((random.next() - 0.5) * 20_000.0) as i16
                } else {
                    0
                }
            })
            .collect();
        write_pcm(path, &samples);
    }

    #[test]
    fn onsets_are_strongest_where_a_burst_sets_in() {
        let dir = test_dir("onsets-burst");
        let path = dir.join("track.pcm");
        burst_track(&path);
        let curve = onsets(&path, 0, 3000).unwrap();
        assert_eq!(curve.step_ms, 10);
        // The first frame's middle lies half a frame (16 ms) in.
        assert_eq!(curve.start_ms, 16);
        let strongest = curve
            .values
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| curve.start_ms + 10 * i as i32)
            .unwrap();
        assert!((980..=1020).contains(&strongest), "{strongest}");
        // The same, read as a stretch around it: the margin gives the same values there.
        let close = onsets(&path, 900, 1100).unwrap();
        let at = |c: &OnsetCurve, ms: i32| c.values[((ms - c.start_ms) / 10) as usize];
        assert!((at(&close, strongest) - at(&curve, strongest)).abs() < 1e-6);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn onsets_outside_the_track_are_empty_and_impossible_stretches_refused() {
        let dir = test_dir("onsets-outside");
        let path = dir.join("track.pcm");
        burst_track(&path);
        let partly = onsets(&path, -2000, 500).unwrap();
        assert_eq!(partly.start_ms, 16);
        let last = partly.start_ms + 10 * (partly.values.len() as i32 - 1);
        assert!((490..500).contains(&last), "{last}");
        assert!(onsets(&path, 5000, 6000).unwrap().values.is_empty());
        for (from, to) in [(1000, 1000), (1000, 900), (0, MAX_ONSET_SPAN_MS + 1)] {
            assert!(
                matches!(onsets(&path, from, to), Err(AppError::InvalidInput(_))),
                "{from}..{to}"
            );
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    /// `name` in `dir` with `size` bytes, last used `hours_ago`.
    fn kept(dir: &Path, name: &str, size: usize, hours_ago: u64) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, vec![0u8; size]).unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(SystemTime::now() - std::time::Duration::from_secs(hours_ago * 3600))
            .unwrap();
        path
    }

    fn names_in(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn decoded_tracks_of_a_whole_season_stay_within_the_limit() {
        // A season of 8 episodes: 16 tracks, more than the 6 kept before D153.
        let dir = test_dir("decoded-limit");
        for i in 0..15 {
            kept(&dir, &format!("t{i:02}.pcm"), 10, 20 - i);
        }
        let current = kept(&dir, "t15.pcm", 10, 0);
        prune(&dir, &[current.as_path()], 1000);
        assert_eq!(names_in(&dir).len(), 16);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_least_recently_used_decoded_tracks_go_first() {
        let dir = test_dir("decoded-oldest");
        kept(&dir, "a.pcm", 40, 4);
        kept(&dir, "b.pcm", 40, 3);
        kept(&dir, "c.pcm", 40, 2);
        kept(&dir, "d.pcm.muxo-part", 500, 0);
        let current = kept(&dir, "e.pcm", 30, 5);
        // 30 + 40 (c) + 40 (b) = 110 fit into 120; a would make 150.
        prune(&dir, &[current.as_path()], 120);
        assert_eq!(
            names_in(&dir),
            ["b.pcm", "c.pcm", "d.pcm.muxo-part", "e.pcm"]
        );
        // The one in use stays, even alone above the limit; a part being decoded is not counted.
        prune(&dir, &[current.as_path()], 10);
        assert_eq!(names_in(&dir), ["d.pcm.muxo-part", "e.pcm"]);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_track_measured_and_the_one_to_hear_both_stay() {
        // D155: one measurement keeps a track at two rates; neither goes for the other.
        let dir = test_dir("decoded-both");
        kept(&dir, "a.pcm", 40, 3);
        let measured = kept(&dir, "b.pcm", 10, 1);
        let heard = kept(&dir, "b-48000.pcm", 60, 2);
        prune(&dir, &[measured.as_path(), heard.as_path()], 20);
        assert_eq!(names_in(&dir), ["b-48000.pcm", "b.pcm"]);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// D237: with a limit smaller than the pair, neither track goes for the other.
    #[test]
    fn both_tracks_of_a_pair_stay() {
        let dir = test_dir("decoded-pair");
        let (film, dub) = (dir.join("film.mkv"), dir.join("dub.mkv"));
        fs::write(&film, b"film").unwrap();
        fs::write(&dub, b"dub").unwrap();
        let name = |video: &Path, id, rate: &str| {
            format!("{}{rate}.{EXTENSION}", cache_key(video, id).unwrap())
        };
        kept(&dir, &name(&film, 1, ""), 10, 5);
        kept(&dir, &name(&film, 1, "-48000"), 60, 5);
        kept(&dir, &name(&film, 2, ""), 10, 1);
        kept(&dir, "old.pcm", 10, 1);
        let current = kept(&dir, &name(&dub, 1, "-48000"), 60, 0);
        let pair = files_of(&dir, &[(&film, 1), (&dub, 1)]).unwrap();
        let mut keep: Vec<&Path> = pair.iter().map(PathBuf::as_path).collect();
        keep.push(&current);
        prune(&dir, &keep, 20);
        let mut expected = vec![
            "dub.mkv".to_owned(),
            "film.mkv".to_owned(),
            name(&film, 1, ""),
            name(&film, 1, "-48000"),
            name(&dub, 1, "-48000"),
        ];
        expected.sort();
        assert_eq!(names_in(&dir), expected);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_track_for_hearing_is_kept_beside_the_measured_one_and_forgotten_with_it() {
        let dir = test_dir("decoded-rates");
        let video = dir.join("film.mkv");
        fs::write(&video, b"video").unwrap();
        let at = |rate| TrackAt {
            video: &video,
            id: 1,
            rate,
        };
        let measured = dir.join(format!("{}.{EXTENSION}", cache_key(&video, 1).unwrap()));
        let heard = dir.join(format!(
            "{}-48000.{EXTENSION}",
            cache_key(&video, 1).unwrap()
        ));
        write_pcm(&measured, &[0; 8]);
        assert_eq!(cached_at(at(48_000), &dir).unwrap(), None);
        write_pcm(&heard, &[0; 8]);
        assert_eq!(cached_at(at(48_000), &dir).unwrap(), Some(heard));
        assert_eq!(cached_track(&video, 1, &dir).unwrap(), Some(measured));
        assert_eq!(forget(&dir, &video), 2);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_limit_is_counted_in_gb() {
        assert_eq!(limit_bytes(DECODED_LIMIT_DEFAULT_GB), 20_000_000_000);
        assert_eq!(limit_bytes(DECODED_LIMIT_MAX_GB), 500_000_000_000);
    }

    #[test]
    fn a_cached_track_is_found_only_while_its_file_is_unchanged() {
        let dir = test_dir("cached-track");
        let video = dir.join("film.mkv");
        fs::write(&video, b"video").unwrap();
        assert_eq!(cached_track(&video, 1, &dir).unwrap(), None);
        let pcm = dir.join(format!("{}.{EXTENSION}", cache_key(&video, 1).unwrap()));
        write_pcm(&pcm, &[0; 8]);
        assert_eq!(cached_track(&video, 1, &dir).unwrap(), Some(pcm));
        assert_eq!(cached_track(&video, 2, &dir).unwrap(), None);
        // Another size is another file: what was decoded no longer fits.
        fs::write(&video, b"video, replaced").unwrap();
        assert_eq!(cached_track(&video, 1, &dir).unwrap(), None);
        fs::remove_dir_all(&dir).unwrap();
    }
}
