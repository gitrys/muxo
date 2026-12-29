//! Hearing the reference and the track to add of Audio sync in one stream (D154). Both tracks are
//! decoded like for measuring (mono, on the file's time line), at the sound card's rate; a mixer
//! takes the track to add moved by the offset, puts each track on the ears as asked and writes one
//! stereo stream to the sound card through cpal. One stream has one clock: the two tracks cannot
//! drift apart, and a jump or a pass of a loop needs no waiting.
//!
//! Three parts: [`prepare_track`] and [`SoundKind`] decode, [`Mixer`] computes the samples
//! (no sound card, tested sample by sample), [`SoundPlayer`] feeds them to the sound card and
//! tells where the ear is.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, OutputCallbackInfo, SampleFormat, SizedSample, StreamConfig};
use serde::{Deserialize, Serialize};

use crate::AppError;
use crate::audio_align::{self, Room, TrackAt};
use crate::audio_play::{AudioWish, Hear};
use crate::jobs::{JobContext, JobKind};
use crate::tools::ToolLocator;

pub const JOB_KIND: &str = "audio-sound";

/// How long a jump, a change of the mix, a start, a stop and the seam of a loop are cross-faded,
/// so nothing clicks.
const FADE_MS: i64 = 5;
/// How much mixed sound waits for the sound card: what a change takes to be heard.
const AHEAD_MS: i64 = 40;
/// Frames mixed in one go.
const BLOCK: usize = 256;
/// How long the start waits for the sound card.
const OPEN_TIMEOUT: Duration = Duration::from_secs(5);

// --- Preparing ---

/// Track `id` of `video` decoded for hearing at `rate`, if it is kept and the file is unchanged.
pub fn prepared_track(
    video: &Path,
    id: u32,
    rate: u32,
    dir: &Path,
) -> Result<Option<PathBuf>, AppError> {
    audio_align::cached_at(TrackAt { video, id, rate }, dir)
}

/// Decodes track `id` of `video` for hearing at `rate`, or takes the one decoded before; kept with
/// the measured tracks in `dir` in their `room` (D153, D237).
pub fn prepare_track<'r>(
    track: TrackAt<'_>,
    dir: &Path,
    room: impl Into<Room<'r>>,
    locator: &ToolLocator,
    cancel: Option<&std::sync::atomic::AtomicBool>,
    done: &dyn Fn(f64),
) -> Result<PathBuf, AppError> {
    audio_align::decoded_at(track, dir, room, locator, cancel, done)
}

/// What [`SoundKind`] prepares: both tracks of a pair at the sound card's rate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundParams {
    pub reference: String,
    pub reference_track: u32,
    pub other: String,
    pub other_track: u32,
    pub rate: u32,
}

/// Prepares the sound of a pair as a job, with progress and cancel.
pub struct SoundKind {
    tools: Arc<ToolLocator>,
    /// The tracks go to `<temp_dir>/align-audio/`, beside the measured ones.
    temp_dir: PathBuf,
    /// How many GB of decoded tracks are kept (D153), shared with the setting.
    limit_gb: Arc<AtomicU32>,
}

impl SoundKind {
    pub fn new(tools: Arc<ToolLocator>, temp_dir: PathBuf, limit_gb: Arc<AtomicU32>) -> Self {
        SoundKind {
            tools,
            temp_dir,
            limit_gb,
        }
    }
}

impl JobKind for SoundKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let params: SoundParams = serde_json::from_value(params.clone())
            .map_err(|e| AppError::Internal(format!("Invalid sound parameters: {e}.")))?;
        context.check_cancelled()?;
        let dir = audio_align::cache_dir(&self.temp_dir);
        let limit = audio_align::limit_bytes(self.limit_gb.load(Ordering::Relaxed));
        // Both stay whatever the limit: the player needs the two at once (D237).
        let pair = [
            (Path::new(&params.reference), params.reference_track),
            (Path::new(&params.other), params.other_track),
        ];
        let room = Room { limit, pair: &pair };
        let sides = [
            ("reference", &params.reference, params.reference_track, 0.0),
            ("other release", &params.other, params.other_track, 0.5),
        ];
        for (name, path, id, start) in sides {
            let progress = |done: f64| {
                let message = format!("Preparing the sound of the {name}… {:.0} %", done * 100.0);
                if let Err(e) = context.progress(Some(start + 0.5 * done), &message) {
                    log::warn!("Storing the progress of job {} failed: {e}", context.id());
                }
            };
            let track = TrackAt {
                video: Path::new(path),
                id,
                rate: params.rate,
            };
            prepare_track(
                track,
                &dir,
                room,
                &self.tools,
                Some(context.cancel_flag()),
                &progress,
            )?;
        }
        context.finish("Sound ready", None)
    }

    /// A track half decoded by a crash goes.
    fn recover(&self, _params: &serde_json::Value) -> Result<(), AppError> {
        audio_align::remove_parts(&audio_align::cache_dir(&self.temp_dir));
        Ok(())
    }
}

// --- Mixing ---

/// One track of mono samples on its file's time line, as -1.0 to 1.0; silence outside it.
pub trait Track {
    /// Its length in frames.
    fn frames(&self) -> i64;
    /// Fills `out` with the frames from `from` on.
    fn read(&mut self, from: i64, out: &mut [f32]) -> Result<(), AppError>;
}

/// Frames `from`..`from + n` clipped to `0..len`: the first frame inside and how many are.
fn inside(from: i64, n: usize, len: i64) -> Option<(i64, usize)> {
    let start = from.max(0);
    let end = (from + n as i64).min(len);
    (end > start).then(|| (start, (end - start) as usize))
}

fn to_unit(sample: i16) -> f32 {
    f32::from(sample) / 32768.0
}

/// A track held in memory, for tests and short sounds.
pub struct MemoryTrack(pub Vec<i16>);

impl Track for MemoryTrack {
    fn frames(&self) -> i64 {
        self.0.len() as i64
    }

    fn read(&mut self, from: i64, out: &mut [f32]) -> Result<(), AppError> {
        out.fill(0.0);
        if let Some((start, n)) = inside(from, out.len(), self.frames()) {
            let skip = (start - from) as usize;
            for (o, s) in out[skip..skip + n]
                .iter_mut()
                .zip(&self.0[start as usize..])
            {
                *o = to_unit(*s);
            }
        }
        Ok(())
    }
}

/// A prepared track read from its file (16-bit little endian, mono) as it plays.
pub struct FileTrack {
    path: PathBuf,
    file: File,
    len: i64,
    bytes: Vec<u8>,
}

impl FileTrack {
    pub fn open(path: &Path) -> Result<FileTrack, AppError> {
        let io = |e: std::io::Error| AppError::Io(format!("{}: {e}.", path.display()));
        let file = File::open(path).map_err(io)?;
        let len = file.metadata().map_err(io)?.len() / 2;
        Ok(FileTrack {
            path: path.to_path_buf(),
            file,
            len: len as i64,
            bytes: Vec::new(),
        })
    }
}

impl Track for FileTrack {
    fn frames(&self) -> i64 {
        self.len
    }

    fn read(&mut self, from: i64, out: &mut [f32]) -> Result<(), AppError> {
        out.fill(0.0);
        let Some((start, n)) = inside(from, out.len(), self.len) else {
            return Ok(());
        };
        let io = |e: std::io::Error| AppError::Io(format!("{}: {e}.", self.path.display()));
        self.bytes.resize(n * 2, 0);
        self.file
            .seek(SeekFrom::Start(start as u64 * 2))
            .map_err(io)?;
        self.file.read_exact(&mut self.bytes).map_err(io)?;
        let skip = (start - from) as usize;
        for (o, pair) in out[skip..skip + n]
            .iter_mut()
            .zip(self.bytes.as_chunks::<2>().0)
        {
            *o = to_unit(i16::from_le_bytes(*pair));
        }
        Ok(())
    }
}

/// How the two tracks are mixed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mix {
    /// Frames the track to add is delayed by, as `mkvmerge --sync`: at frame `n` of the reference
    /// it plays its own frame `n - offset`; negative plays it earlier. Counted after stretching.
    pub offset: i64,
    pub hear: Hear,
    /// How much of the reference goes to the left ear, 0 to 100; the track to add the other way
    /// round: 50 puts both on both ears alike, 100 the reference left and the track to add right.
    pub ears: u8,
    /// How much longer the track to add plays, stretched as when written with Resample (D174):
    /// at frame `n` of the reference it plays its own frame `(n - offset) / ratio`. 1 plays it as it is.
    pub ratio: f64,
}

impl Default for Mix {
    fn default() -> Self {
        Mix {
            offset: 0,
            hear: Hear::Both,
            ears: 50,
            ratio: 1.0,
        }
    }
}

/// A factor Muxo stretches by when it plays, as when it writes (D174); anything else plays the
/// track as it is.
fn playable_ratio(ratio: f64) -> f64 {
    if ratio.is_finite() && crate::audio_merge::RATIO_RANGE.contains(&ratio) {
        ratio
    } else {
        1.0
    }
}

/// A stretch to play, in frames of the reference: at `to` it starts again at `from`, or stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub from: i64,
    pub to: i64,
    pub repeat: bool,
}

/// Where the sound jumps or stops within what [`Mixer::render`] wrote: from frame `at` of it on,
/// the reference's frame `position` plays, or (not `playing`) nothing does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark {
    pub at: usize,
    pub position: i64,
    pub playing: bool,
}

/// The sound fading out after a change: where it was and how it was mixed; `None` is silence.
#[derive(Debug, Clone, Copy)]
struct Fade {
    position: i64,
    mix: Option<Mix>,
    done: i64,
}

/// Mixes the reference and the track to add into stereo frames (left, right), -1.0 to 1.0.
pub struct Mixer<T: Track> {
    reference: T,
    other: T,
    mix: Mix,
    range: Option<Range>,
    position: i64,
    playing: bool,
    fade: Option<Fade>,
    fade_frames: i64,
    /// Changes not yet written: they take effect at the start of the next [`Mixer::render`].
    pending: Vec<Mark>,
    reference_buf: Vec<f32>,
    other_buf: Vec<f32>,
    /// The track to add's own frames a stretched stretch is made of.
    stretch_buf: Vec<f32>,
    old: Vec<f32>,
}

impl<T: Track> Mixer<T> {
    pub fn new(reference: T, other: T, rate: u32) -> Mixer<T> {
        Mixer {
            reference,
            other,
            mix: Mix::default(),
            range: None,
            position: 0,
            playing: false,
            fade: None,
            fade_frames: (i64::from(rate) * FADE_MS / 1000).max(1),
            pending: Vec::new(),
            reference_buf: Vec::new(),
            other_buf: Vec::new(),
            stretch_buf: Vec::new(),
            old: Vec::new(),
        }
    }

    /// The frame of the reference that plays next.
    pub fn position(&self) -> i64 {
        self.position
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    /// Whether [`Mixer::render`] still has something to write: playing or fading out.
    pub fn audible(&self) -> bool {
        self.playing || self.fade.is_some()
    }

    /// The last frame of the reference; playing stops there.
    fn end(&self) -> i64 {
        self.reference.frames()
    }

    /// Starts the current sound fading out.
    fn fade_out_current(&mut self) {
        self.fade = Some(Fade {
            position: self.position,
            mix: self.playing.then_some(self.mix),
            done: 0,
        });
    }

    fn mark(&mut self) {
        self.pending.push(Mark {
            at: 0,
            position: self.position,
            playing: self.playing,
        });
    }

    /// Plays from frame `at`.
    pub fn play(&mut self, at: i64) {
        self.fade_out_current();
        self.position = at.clamp(0, self.end());
        self.playing = true;
        self.mark();
    }

    pub fn pause(&mut self) {
        if self.playing {
            self.fade_out_current();
            self.playing = false;
            self.mark();
        }
    }

    /// Goes to frame `to`; playing goes on there.
    pub fn jump(&mut self, to: i64) {
        if self.playing {
            self.fade_out_current();
        }
        self.position = to.clamp(0, self.end());
        self.mark();
    }

    pub fn set_mix(&mut self, mix: Mix) {
        if mix == self.mix {
            return;
        }
        if self.playing {
            self.fade_out_current();
        }
        self.mix = mix;
    }

    pub fn set_range(&mut self, range: Option<Range>) {
        self.range = range.filter(|r| r.to > r.from);
    }

    /// Writes the next stereo frames into `out` (left, right, left, …) and returns where in them
    /// the sound jumped or stopped, the changes made since the last call first.
    pub fn render(&mut self, out: &mut [f32]) -> Result<Vec<Mark>, AppError> {
        let frames = out.len() / 2;
        let mut marks = std::mem::take(&mut self.pending);
        let mut done = 0;
        while done < frames {
            if !self.audible() {
                out[done * 2..].fill(0.0);
                break;
            }
            let mut n = frames - done;
            if self.playing {
                let stop = self.range.map_or(self.end(), |r| r.to);
                if self.position >= stop {
                    self.at_stop(done, &mut marks);
                    continue;
                }
                n = n.min((stop - self.position) as usize);
            }
            let chunk = &mut out[done * 2..(done + n) * 2];
            if self.playing {
                self.mixed(self.position, self.mix, chunk)?;
                self.position += n as i64;
            } else {
                chunk.fill(0.0);
            }
            self.blend(chunk)?;
            done += n;
            // At the end of the range or the track the loop or the stop takes effect at once, so
            // the position never stands on the end.
            if self.playing && self.position >= self.range.map_or(self.end(), |r| r.to) {
                self.at_stop(done, &mut marks);
            }
        }
        Ok(marks)
    }

    /// The end of the range or of the reference: a loop starts again, else the sound stops.
    fn at_stop(&mut self, done: usize, marks: &mut Vec<Mark>) {
        self.fade_out_current();
        match self.range {
            Some(r) if r.repeat => self.position = r.from,
            _ => self.playing = false,
        }
        marks.push(Mark {
            at: done,
            position: self.position,
            playing: self.playing,
        });
    }

    /// Cross-fades the sound fading out into `chunk`, which holds the new sound.
    fn blend(&mut self, chunk: &mut [f32]) -> Result<(), AppError> {
        let Some(mut fade) = self.fade else {
            return Ok(());
        };
        let n = ((self.fade_frames - fade.done).max(0) as usize).min(chunk.len() / 2);
        let mut old = std::mem::take(&mut self.old);
        old.resize(n * 2, 0.0);
        match fade.mix {
            Some(mix) => self.mixed(fade.position, mix, &mut old)?,
            None => old.fill(0.0),
        }
        for (k, (new, old)) in chunk
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(old.as_chunks::<2>().0)
            .enumerate()
        {
            let weight = (fade.done + k as i64 + 1) as f32 / self.fade_frames as f32;
            for (n, o) in new.iter_mut().zip(old) {
                *n = *n * weight + o * (1.0 - weight);
            }
        }
        self.old = old;
        fade.position += n as i64;
        fade.done += n as i64;
        self.fade = (fade.done < self.fade_frames).then_some(fade);
        Ok(())
    }

    /// Fills `other_buf` with the track to add stretched by `ratio` from its stretched frame
    /// `from` on: frame `k` is its own frame `(from + k) / ratio`, between two frames linearly.
    /// Each position is worked out from whole frames, so nothing adds up over a long film.
    fn stretched(&mut self, from: i64, ratio: f64) -> Result<(), AppError> {
        let n = self.other_buf.len();
        let first = (from as f64 / ratio).floor() as i64;
        // The own frames the stretched ones lie between, and one more for the last.
        let own = ((n as f64) / ratio).ceil() as usize + 2;
        let mut source = std::mem::take(&mut self.stretch_buf);
        source.resize(own, 0.0);
        self.other.read(first, &mut source)?;
        for (k, out) in self.other_buf.iter_mut().enumerate() {
            let at = (from + k as i64) as f64 / ratio - first as f64;
            let i = at.floor().max(0.0) as usize;
            let part = (at - i as f64) as f32;
            let a = source.get(i).copied().unwrap_or(0.0);
            let b = source.get(i + 1).copied().unwrap_or(0.0);
            *out = a + (b - a) * part;
        }
        self.stretch_buf = source;
        Ok(())
    }

    /// The stereo frames of the reference from `position` on, mixed as `mix` says.
    fn mixed(&mut self, position: i64, mix: Mix, out: &mut [f32]) -> Result<(), AppError> {
        let n = out.len() / 2;
        self.reference_buf.resize(n, 0.0);
        self.other_buf.resize(n, 0.0);
        self.reference.read(position, &mut self.reference_buf)?;
        let ratio = playable_ratio(mix.ratio);
        if ratio == 1.0 {
            self.other
                .read(position - mix.offset, &mut self.other_buf)?;
        } else {
            self.stretched(position - mix.offset, ratio)?;
        }
        let left = f32::from(mix.ears.min(100)) / 100.0;
        for ((frame, r), o) in out
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(&self.reference_buf)
            .zip(&self.other_buf)
        {
            let (l, rr) = match mix.hear {
                Hear::Reference => (*r, *r),
                Hear::TrackToAdd => (*o, *o),
                Hear::Both => (left * r + (1.0 - left) * o, (1.0 - left) * r + left * o),
            };
            frame[0] = l;
            frame[1] = rr;
        }
        Ok(())
    }
}

// --- Playing ---

/// What the player is doing, as the ear hears it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundState {
    /// The time of the reference that is heard now.
    pub position_ms: i64,
    pub playing: bool,
    /// Why the sound stopped for good (the sound card went away); a new player is needed.
    pub error: Option<String>,
}

/// What the callback tells the rest: where the ear is and why the sound stopped.
#[derive(Default)]
struct Shared {
    position: AtomicI64,
    playing: AtomicBool,
    error: Mutex<Option<String>>,
}

impl Shared {
    fn fail(&self, message: String) {
        *self.error.lock().unwrap_or_else(PoisonError::into_inner) = Some(message);
    }
}

/// A [`Mark`] counted in frames written to the stream since the start.
#[derive(Debug, Clone, Copy)]
struct StreamMark {
    at: u64,
    position: i64,
    playing: bool,
}

enum Command {
    Play(i64),
    Pause,
    Jump(i64),
    Mix(Mix),
    Range(Option<Range>),
    Stop,
}

/// Plays a prepared pair on the default sound card. Changes go to a feeder thread, which mixes a
/// little ahead; the sound card's callback only copies, so it never waits.
pub struct SoundPlayer {
    rate: u32,
    mix: Mix,
    commands: Sender<Command>,
    shared: Arc<Shared>,
    feeder: Option<JoinHandle<()>>,
    stream_stop: Option<Sender<()>>,
    stream: Option<JoinHandle<()>>,
}

/// The rate of the default sound card: the rate to prepare the tracks at.
pub fn output_rate() -> Result<u32, AppError> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or_else(no_device)?;
    let config = device.default_output_config().map_err(card_error)?;
    Ok(config.sample_rate())
}

fn no_device() -> AppError {
    AppError::InvalidState("No sound output was found. Connect speakers or headphones.".to_owned())
}

fn card_error(e: cpal::Error) -> AppError {
    AppError::InvalidState(format!("The sound card refused: {e}."))
}

fn ms_to_frames(ms: i64, rate: u32) -> i64 {
    (ms * i64::from(rate) + 500 * ms.signum()) / 1000
}

fn frames_to_ms(frames: i64, rate: u32) -> i64 {
    frames * 1000 / i64::from(rate)
}

impl SoundPlayer {
    /// Opens the prepared tracks `reference` and `other` (at `rate`) on the default sound card,
    /// paused at 0. Fails when the sound card runs at another rate now: prepare them again then.
    pub fn open(reference: &Path, other: &Path, rate: u32) -> Result<SoundPlayer, AppError> {
        let mixer = Mixer::new(FileTrack::open(reference)?, FileTrack::open(other)?, rate);
        let capacity = (i64::from(rate) * 2 * AHEAD_MS * 4 / 1000) as usize;
        let (samples_in, samples_out) = rtrb::RingBuffer::<f32>::new(capacity);
        let (marks_in, marks_out) = rtrb::RingBuffer::<StreamMark>::new(256);
        let shared = Arc::new(Shared::default());

        let (stream_stop, stopped) = mpsc::channel::<()>();
        let (ready_in, ready) = mpsc::channel::<Result<(), AppError>>();
        let output = Output {
            samples: samples_out,
            marks: marks_out,
            shared: Arc::clone(&shared),
            rate,
            channels: 2,
            played: 0,
            base: StreamMark {
                at: 0,
                position: 0,
                playing: false,
            },
        };
        let on_error = Arc::clone(&shared);
        let stream = thread::Builder::new()
            .name("sound-card".to_owned())
            .spawn(move || match start_stream(output, rate, on_error) {
                Ok(stream) => {
                    let _ = ready_in.send(Ok(()));
                    // The stream plays while it lives; it ends when the player is dropped.
                    let _ = stopped.recv();
                    drop(stream);
                }
                Err(e) => {
                    let _ = ready_in.send(Err(e));
                }
            })
            .map_err(|e| AppError::Internal(format!("The sound could not start: {e}.")))?;
        match ready.recv_timeout(OPEN_TIMEOUT) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                let _ = stream.join();
                return Err(e);
            }
            Err(_) => {
                let _ = stream_stop.send(());
                return Err(AppError::InvalidState(
                    "The sound card did not answer.".to_owned(),
                ));
            }
        }

        let (commands, received) = mpsc::channel();
        let feeding = Arc::clone(&shared);
        let feeder = thread::Builder::new()
            .name("sound-mixer".to_owned())
            .spawn(move || feed(mixer, received, samples_in, marks_in, rate, &feeding))
            .map_err(|e| AppError::Internal(format!("The sound could not start: {e}.")))?;
        Ok(SoundPlayer {
            rate,
            mix: Mix::default(),
            commands,
            shared,
            feeder: Some(feeder),
            stream_stop: Some(stream_stop),
            stream: Some(stream),
        })
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    fn send(&self, command: Command) -> Result<(), AppError> {
        self.commands
            .send(command)
            .map_err(|_| AppError::InvalidState("The sound has stopped.".to_owned()))
    }

    /// Plays from `ms` of the reference.
    pub fn play(&self, ms: i64) -> Result<(), AppError> {
        self.send(Command::Play(ms_to_frames(ms, self.rate)))
    }

    pub fn pause(&self) -> Result<(), AppError> {
        self.send(Command::Pause)
    }

    /// Goes to `ms`; playing goes on there.
    pub fn jump(&self, ms: i64) -> Result<(), AppError> {
        self.send(Command::Jump(ms_to_frames(ms, self.rate)))
    }

    /// The offset of the track to add in ms, as `mkvmerge --sync`; heard at once.
    pub fn set_offset(&mut self, ms: i64) -> Result<(), AppError> {
        self.mix.offset = ms_to_frames(ms, self.rate);
        self.send(Command::Mix(self.mix))
    }

    pub fn set_hear(&mut self, hear: Hear) -> Result<(), AppError> {
        self.mix.hear = hear;
        self.send(Command::Mix(self.mix))
    }

    /// How much longer the track to add plays (see [`Mix::ratio`]); 1 plays it as it is.
    pub fn set_ratio(&mut self, ratio: f64) -> Result<(), AppError> {
        self.mix.ratio = playable_ratio(ratio);
        self.send(Command::Mix(self.mix))
    }

    /// How much of the reference goes to the left ear, 0 to 100 (see [`Mix::ears`]).
    pub fn set_ears(&mut self, percent: u8) -> Result<(), AppError> {
        self.mix.ears = percent.min(100);
        self.send(Command::Mix(self.mix))
    }

    /// `from_ms`..`to_ms` played once or again and again; `None` plays to the end.
    pub fn set_range(&self, range: Option<(i64, i64, bool)>) -> Result<(), AppError> {
        let range = range.map(|(from, to, repeat)| Range {
            from: ms_to_frames(from, self.rate),
            to: ms_to_frames(to, self.rate),
            repeat,
        });
        self.send(Command::Range(range))
    }

    /// Where the ear is now.
    pub fn state(&self) -> SoundState {
        SoundState {
            position_ms: frames_to_ms(self.shared.position.load(Ordering::Relaxed), self.rate),
            playing: self.shared.playing.load(Ordering::Relaxed),
            error: self
                .shared
                .error
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone(),
        }
    }
}

impl Drop for SoundPlayer {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Stop);
        if let Some(feeder) = self.feeder.take() {
            let _ = feeder.join();
        }
        if let Some(stop) = self.stream_stop.take() {
            let _ = stop.send(());
        }
        if let Some(stream) = self.stream.take() {
            let _ = stream.join();
        }
    }
}

/// The feeder thread: applies the changes, keeps [`AHEAD_MS`] of mixed sound in the buffer and
/// tells the callback where the sound jumps.
fn feed(
    mut mixer: Mixer<FileTrack>,
    commands: Receiver<Command>,
    mut samples: rtrb::Producer<f32>,
    mut marks: rtrb::Producer<StreamMark>,
    rate: u32,
    shared: &Shared,
) {
    let ahead = (i64::from(rate) * AHEAD_MS / 1000) as usize * 2;
    let capacity = samples.buffer().capacity();
    let mut written: u64 = 0;
    let mut block = vec![0.0f32; BLOCK * 2];
    loop {
        let wait = if mixer.audible() {
            Duration::from_millis(2)
        } else {
            Duration::from_millis(20)
        };
        match commands.recv_timeout(wait) {
            Ok(command) => {
                if !apply(&mut mixer, command) {
                    return;
                }
                // Several changes at once (a jump while the offset is dragged) are taken together.
                while let Ok(command) = commands.try_recv() {
                    if !apply(&mut mixer, command) {
                        return;
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if !mixer.audible() {
            // Changes while paused (a jump) still move the clock.
            if let Err(e) = mixer
                .render(&mut [])
                .map(|m| send_marks(&mut marks, &m, written))
            {
                shared.fail(e.to_string());
                return;
            }
            continue;
        }
        while capacity - samples.slots() < ahead && samples.slots() >= block.len() {
            let found = match mixer.render(&mut block) {
                Ok(found) => found,
                Err(e) => {
                    shared.fail(e.to_string());
                    return;
                }
            };
            send_marks(&mut marks, &found, written);
            for sample in &block {
                let _ = samples.push(*sample);
            }
            written += BLOCK as u64;
            if !mixer.audible() {
                break;
            }
        }
    }
}

/// Applies a change; false to stop.
fn apply(mixer: &mut Mixer<FileTrack>, command: Command) -> bool {
    match command {
        Command::Play(at) => mixer.play(at),
        Command::Pause => mixer.pause(),
        Command::Jump(to) => mixer.jump(to),
        Command::Mix(mix) => mixer.set_mix(mix),
        Command::Range(range) => mixer.set_range(range),
        Command::Stop => return false,
    }
    true
}

fn send_marks(marks: &mut rtrb::Producer<StreamMark>, found: &[Mark], written: u64) {
    for mark in found {
        let _ = marks.push(StreamMark {
            at: written + mark.at as u64,
            position: mark.position,
            playing: mark.playing,
        });
    }
}

/// The callback's side: copies mixed frames to the sound card and keeps the clock.
struct Output {
    samples: rtrb::Consumer<f32>,
    marks: rtrb::Consumer<StreamMark>,
    shared: Arc<Shared>,
    rate: u32,
    channels: usize,
    /// Frames taken from the buffer since the start.
    played: u64,
    /// The last mark passed: from its frame on, `position` counts up while playing.
    base: StreamMark,
}

impl Output {
    fn fill<T: SizedSample + FromSample<f32>>(
        &mut self,
        data: &mut [T],
        info: &OutputCallbackInfo,
    ) {
        let channels = self.channels.max(1);
        let first = self.passed_marks_and_position();
        for frame in data.chunks_mut(channels) {
            self.passed_marks_and_position();
            let (left, right) = if self.samples.slots() >= 2 {
                let left = self.samples.pop().unwrap_or(0.0);
                let right = self.samples.pop().unwrap_or(0.0);
                self.played += 1;
                (left, right)
            } else {
                (0.0, 0.0)
            };
            match frame {
                [only] => *only = T::from_sample((left + right) / 2.0),
                [l, r, rest @ ..] => {
                    *l = T::from_sample(left);
                    *r = T::from_sample(right);
                    for silent in rest {
                        *silent = T::from_sample(0.0);
                    }
                }
                [] => {}
            }
        }
        // What is heard now was written one latency earlier than the first frame of this call.
        let timestamp = info.timestamp();
        let latency = timestamp
            .playback
            .checked_duration_since(timestamp.callback)
            .map_or(0, |d| (d.as_secs_f64() * f64::from(self.rate)) as i64);
        let heard = if self.base.playing {
            (first - latency).max(self.base.position)
        } else {
            first
        };
        self.shared.position.store(heard, Ordering::Relaxed);
        self.shared
            .playing
            .store(self.base.playing, Ordering::Relaxed);
    }

    /// Takes the marks reached by now; returns the reference's frame that plays next.
    fn passed_marks_and_position(&mut self) -> i64 {
        while let Ok(mark) = self.marks.peek() {
            if mark.at > self.played {
                break;
            }
            self.base = *mark;
            let _ = self.marks.pop();
        }
        if self.base.playing {
            self.base.position + (self.played - self.base.at) as i64
        } else {
            self.base.position
        }
    }
}

/// Opens the default sound card at `rate` and starts the stream with `output` as its callback.
fn start_stream(
    mut output: Output,
    rate: u32,
    shared: Arc<Shared>,
) -> Result<cpal::Stream, AppError> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or_else(no_device)?;
    let supported = device.default_output_config().map_err(card_error)?;
    if supported.sample_rate() != rate {
        return Err(AppError::InvalidState(format!(
            "The sound card now runs at {} Hz instead of {rate} Hz; the sound is prepared again.",
            supported.sample_rate()
        )));
    }
    output.channels = usize::from(supported.channels());
    let config = StreamConfig {
        channels: supported.channels(),
        sample_rate: rate,
        buffer_size: cpal::BufferSize::Default,
    };
    let on_error = move |e: cpal::Error| shared.fail(format!("The sound stopped: {e}."));
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, &config, output, on_error),
        SampleFormat::F64 => build::<f64>(&device, &config, output, on_error),
        SampleFormat::I16 => build::<i16>(&device, &config, output, on_error),
        SampleFormat::I32 => build::<i32>(&device, &config, output, on_error),
        SampleFormat::U16 => build::<u16>(&device, &config, output, on_error),
        SampleFormat::I8 => build::<i8>(&device, &config, output, on_error),
        SampleFormat::U8 => build::<u8>(&device, &config, output, on_error),
        other => {
            return Err(AppError::InvalidState(format!(
                "The sound card wants samples as {other}, which Muxo does not write."
            )));
        }
    }
    .map_err(card_error)?;
    stream.play().map_err(card_error)?;
    Ok(stream)
}

fn build<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &StreamConfig,
    mut output: Output,
    on_error: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<cpal::Stream, cpal::Error> {
    device.build_output_stream::<T, _, _>(
        *config,
        move |data: &mut [T], info: &OutputCallbackInfo| output.fill(data, info),
        on_error,
        None,
    )
}

/// The pair Audio sync's sound was opened for (D155); another file or track opens it anew.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundFiles {
    pub reference: String,
    pub reference_track_id: u32,
    pub add: String,
    pub add_track_id: u32,
}

impl SoundFiles {
    pub fn of(wish: &AudioWish) -> SoundFiles {
        SoundFiles {
            reference: wish.reference_path.clone(),
            reference_track_id: wish.reference_track_id,
            add: wish.add_path.clone(),
            add_track_id: wish.add_track_id,
        }
    }
}

/// Audio sync's sound while it is open (D155): the pair, its player, and the flag that ends its
/// watcher.
struct SoundSession<P> {
    files: SoundFiles,
    player: Arc<Mutex<P>>,
    stop: Arc<AtomicBool>,
}

/// The one open sound of Audio sync (D155), if any. Generic over the player, so it is tested
/// without a sound card.
pub struct SoundSessions<P = SoundPlayer>(Mutex<Option<SoundSession<P>>>);

impl<P> Default for SoundSessions<P> {
    fn default() -> Self {
        SoundSessions(Mutex::new(None))
    }
}

impl<P> SoundSessions<P> {
    fn lock(&self) -> std::sync::MutexGuard<'_, Option<SoundSession<P>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The player opened for `files`, if it still plays.
    pub fn player_for(&self, files: &SoundFiles) -> Option<Arc<Mutex<P>>> {
        self.lock()
            .as_ref()
            .filter(|s| s.files == *files && !s.stop.load(Ordering::Relaxed))
            .map(|s| Arc::clone(&s.player))
    }

    /// Keeps `player` as the sound of `files`; `stop` ends its watcher. End an open one first.
    pub fn start(&self, files: SoundFiles, player: Arc<Mutex<P>>, stop: Arc<AtomicBool>) {
        *self.lock() = Some(SoundSession {
            files,
            player,
            stop,
        });
    }

    /// Ends the sound: its watcher lets go of the player, which stops the sound card's stream.
    pub fn end(&self) {
        if let Some(session) = self.lock().take() {
            session.stop.store(true, Ordering::Relaxed);
        }
    }

    /// Forgets the session whose watcher stopped with `stop`, not a newer one.
    pub fn forget(&self, stop: &Arc<AtomicBool>) {
        let mut session = self.lock();
        if session.as_ref().is_some_and(|s| Arc::ptr_eq(&s.stop, stop)) {
            *session = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(add_track_id: u32) -> SoundFiles {
        SoundFiles {
            reference: "a.mkv".to_owned(),
            reference_track_id: 1,
            add: "b.mkv".to_owned(),
            add_track_id,
        }
    }

    /// The open player is used again only for the same pair and while it still plays (D155).
    #[test]
    fn the_open_sound_is_used_again_only_for_its_pair_while_it_plays() {
        let sessions = SoundSessions::<u8>::default();
        assert!(sessions.player_for(&pair(2)).is_none());
        let player = Arc::new(Mutex::new(7));
        let stop = Arc::new(AtomicBool::new(false));
        sessions.start(pair(2), Arc::clone(&player), Arc::clone(&stop));
        let found = sessions.player_for(&pair(2)).unwrap();
        assert!(Arc::ptr_eq(&found, &player));
        assert!(sessions.player_for(&pair(3)).is_none());
        // A watcher that stopped by itself (sound card gone) leaves a player that no longer plays.
        stop.store(true, Ordering::Relaxed);
        assert!(sessions.player_for(&pair(2)).is_none());
    }

    /// Ending the sound tells its watcher to stop and leaves no session.
    #[test]
    fn ending_the_sound_stops_its_watcher() {
        let sessions = SoundSessions::<u8>::default();
        let stop = Arc::new(AtomicBool::new(false));
        sessions.start(pair(2), Arc::new(Mutex::new(0)), Arc::clone(&stop));
        sessions.end();
        assert!(stop.load(Ordering::Relaxed));
        let again = Arc::new(AtomicBool::new(false));
        sessions.start(pair(2), Arc::new(Mutex::new(0)), Arc::clone(&again));
        assert!(sessions.player_for(&pair(2)).is_some());
    }

    /// The watcher of an older sound, stopping late, does not forget the newer one (ta06 B3).
    #[test]
    fn an_old_watcher_does_not_forget_a_newer_sound() {
        let sessions = SoundSessions::<u8>::default();
        let old = Arc::new(AtomicBool::new(false));
        sessions.start(pair(2), Arc::new(Mutex::new(0)), Arc::clone(&old));
        sessions.end();
        let new = Arc::new(AtomicBool::new(false));
        sessions.start(pair(3), Arc::new(Mutex::new(1)), Arc::clone(&new));
        sessions.forget(&old);
        assert!(sessions.player_for(&pair(3)).is_some());
        sessions.forget(&new);
        assert!(sessions.player_for(&pair(3)).is_none());
    }

    /// 1000 frames a second: one frame is a millisecond, the fade 5 frames.
    const RATE: u32 = 1000;

    fn mixer(reference: Vec<i16>, other: Vec<i16>) -> Mixer<MemoryTrack> {
        Mixer::new(MemoryTrack(reference), MemoryTrack(other), RATE)
    }

    /// `frames` stereo frames rendered in one go, as (left, right), with the marks.
    fn rendered(m: &mut Mixer<MemoryTrack>, frames: usize) -> (Vec<(f32, f32)>, Vec<Mark>) {
        let mut out = vec![0.0; frames * 2];
        let marks = m.render(&mut out).unwrap();
        (
            out.as_chunks::<2>()
                .0
                .iter()
                .map(|f| (f[0], f[1]))
                .collect(),
            marks,
        )
    }

    /// A track of silence with a click (full scale) at `at`.
    fn click(len: usize, at: usize) -> Vec<i16> {
        let mut track = vec![0; len];
        track[at] = i16::MAX;
        track
    }

    fn first_loud(values: impl Iterator<Item = f32>) -> Option<usize> {
        values
            .enumerate()
            .find(|(_, v)| v.abs() > 0.5)
            .map(|(i, _)| i)
    }

    #[test]
    fn the_track_to_add_is_moved_by_the_offset_to_the_sample() {
        // The track to add sets in `late` frames after the reference, like dub-delayed.mkv; the
        // offset that lines them up is -late. Left: the reference, right: the track to add.
        for late in [0_i64, 37, -21] {
            let at = 500;
            let mut m = mixer(click(2000, at), click(2000, (at as i64 + late) as usize));
            m.set_mix(Mix {
                offset: -late,
                hear: Hear::Both,
                ears: 100,
                ..Mix::default()
            });
            m.play(0);
            let (frames, _) = rendered(&mut m, 1500);
            let left = first_loud(frames.iter().map(|f| f.0));
            let right = first_loud(frames.iter().map(|f| f.1));
            assert_eq!(left, Some(at), "late {late}");
            assert_eq!(right, Some(at), "late {late}");
        }
    }

    /// The frames of `values` that are loud.
    fn loud(values: impl Iterator<Item = f32>) -> Vec<usize> {
        values
            .enumerate()
            .filter(|(_, v)| v.abs() > 0.5)
            .map(|(i, _)| i)
            .collect()
    }

    /// Plays `m` in pieces of `piece` frames, as the sound card asks for them, up to `frames`.
    fn rendered_in_pieces(
        m: &mut Mixer<MemoryTrack>,
        frames: usize,
        piece: usize,
    ) -> Vec<(f32, f32)> {
        let mut all = Vec::with_capacity(frames);
        while all.len() < frames {
            let (part, _) = rendered(m, piece.min(frames - all.len()));
            all.extend(part);
        }
        all
    }

    #[test]
    fn a_stretched_track_lines_up_at_the_start_and_the_end() {
        // The track to add runs faster (26/25, like PAL): its clicks at 500 and 38_500 are 520
        // and 40_040 stretched, so with 480 frames' delay they fall on the reference's at 1000
        // and 40_520. Left: the reference, right: the track to add.
        let ratio = 26.0 / 25.0;
        let mut reference = click(42_000, 1000);
        reference[40_520] = i16::MAX;
        let mut other = click(40_000, 500);
        other[38_500] = i16::MAX;
        let mut m = mixer(reference, other);
        let mix = Mix {
            offset: 480,
            hear: Hear::Both,
            ears: 100,
            ratio,
        };
        m.set_mix(mix);
        m.play(0);
        // In odd pieces, so a stretch read across their borders counts too.
        let frames = rendered_in_pieces(&mut m, 41_000, 333);
        assert_eq!(loud(frames.iter().map(|f| f.0)), vec![1000, 40_520]);
        assert_eq!(loud(frames.iter().map(|f| f.1)), vec![1000, 40_520]);

        // Counter-check: moved alone, the click at the end comes 1540 frames early.
        let mut moved = mixer(click(42_000, 1000), {
            let mut other = click(40_000, 500);
            other[38_500] = i16::MAX;
            other
        });
        moved.set_mix(Mix {
            ratio: 1.0,
            offset: 500,
            ..mix
        });
        moved.play(0);
        let frames = rendered_in_pieces(&mut moved, 41_000, 333);
        assert_eq!(loud(frames.iter().map(|f| f.1)), vec![1000, 39_000]);
    }

    #[test]
    fn a_factor_out_of_range_plays_the_track_as_it_is() {
        let mut m = mixer(click(2000, 500), click(2000, 500));
        m.set_mix(Mix {
            hear: Hear::Both,
            ears: 100,
            ratio: 3.0,
            ..Mix::default()
        });
        m.play(0);
        let (frames, _) = rendered(&mut m, 1500);
        assert_eq!(loud(frames.iter().map(|f| f.1)), vec![500]);
    }

    #[test]
    fn outside_the_tracks_there_is_silence() {
        let mut m = mixer(vec![8000; 100], vec![8000; 50]);
        // The track to add 80 frames later: it plays at 80..130, beyond the reference's end.
        m.set_mix(Mix {
            offset: 80,
            hear: Hear::TrackToAdd,
            ears: 50,
            ..Mix::default()
        });
        m.play(0);
        let (frames, marks) = rendered(&mut m, 200);
        assert!(frames[..80].iter().all(|f| f.0 == 0.0));
        assert!(frames[80..100].iter().all(|f| f.0 > 0.2));
        // Playing stops at the reference's end, fading out over 5 frames.
        assert_eq!(
            marks.last(),
            Some(&Mark {
                at: 100,
                position: 100,
                playing: false
            })
        );
        assert!(frames[105..].iter().all(|f| *f == (0.0, 0.0)));
        assert!(!m.playing());
    }

    #[test]
    fn the_ears_share_each_track_and_never_overdrive() {
        let (r, o) = (0.5_f32, -0.25_f32);
        for (ears, left, right) in [
            (50, 0.5 * r + 0.5 * o, 0.5 * r + 0.5 * o),
            (70, 0.7 * r + 0.3 * o, 0.3 * r + 0.7 * o),
            (100, r, o),
            (0, o, r),
        ] {
            let mut m = mixer(vec![16384; 100], vec![-8192; 100]);
            m.set_mix(Mix {
                offset: 0,
                hear: Hear::Both,
                ears,
                ..Mix::default()
            });
            m.play(0);
            let (frames, _) = rendered(&mut m, 50);
            let (l, rr) = frames[20];
            assert!((l - left).abs() < 1e-4, "{ears}: left {l}, expected {left}");
            assert!(
                (rr - right).abs() < 1e-4,
                "{ears}: right {rr}, expected {right}"
            );
        }
        // Both tracks at full scale: no ear goes beyond it.
        for ears in [0, 30, 50, 70, 100] {
            let mut m = mixer(vec![i16::MAX; 100], vec![i16::MAX; 100]);
            m.set_mix(Mix {
                offset: 0,
                hear: Hear::Both,
                ears,
                ..Mix::default()
            });
            m.play(0);
            let (frames, _) = rendered(&mut m, 80);
            assert!(frames.iter().all(|f| f.0 <= 1.0 && f.1 <= 1.0), "{ears}");
        }
    }

    #[test]
    fn one_track_alone_is_on_both_ears() {
        for (hear, value) in [(Hear::Reference, 0.5), (Hear::TrackToAdd, -0.25)] {
            let mut m = mixer(vec![16384; 100], vec![-8192; 100]);
            m.set_mix(Mix {
                offset: 0,
                hear,
                ears: 100,
                ..Mix::default()
            });
            m.play(0);
            let (frames, _) = rendered(&mut m, 50);
            assert_eq!(frames[20], (value, value), "{hear:?}");
        }
    }

    /// A ramp: frame `i` holds `i`, so a frame tells where it came from.
    fn ramp(len: usize) -> Vec<i16> {
        (0..len).map(|i| i as i16).collect()
    }

    fn frame_of(value: f32) -> i64 {
        (value * 32768.0).round() as i64
    }

    #[test]
    fn a_loop_starts_again_at_the_sample_and_cross_fades_the_seam() {
        let mut m = mixer(ramp(2000), ramp(2000));
        m.set_mix(Mix {
            offset: 0,
            hear: Hear::Reference,
            ears: 50,
            ..Mix::default()
        });
        m.set_range(Some(Range {
            from: 100,
            to: 600,
            repeat: true,
        }));
        m.play(100);
        // Rendered in odd pieces, as the feeder does: the seams fall inside them.
        let mut frames = Vec::new();
        let mut marks = Vec::new();
        for size in [333, 333, 334] {
            let before = frames.len();
            let (part, found) = rendered(&mut m, size);
            frames.extend(part);
            marks.extend(found.into_iter().map(|mark| Mark {
                at: mark.at + before,
                ..mark
            }));
        }
        assert_eq!(
            marks,
            [
                Mark {
                    at: 0,
                    position: 100,
                    playing: true
                },
                Mark {
                    at: 500,
                    position: 100,
                    playing: true
                },
                Mark {
                    at: 1000,
                    position: 100,
                    playing: true
                },
            ]
        );
        // After the fade-in of the start and of each seam every frame is exactly where it belongs.
        for (i, frame) in frames.iter().enumerate() {
            let into = i % 500;
            if into >= 5 {
                assert_eq!(frame_of(frame.0), 100 + into as i64, "frame {i}");
            }
        }
        // 1000 frames from 100 with a loop of 500: twice round, back at its start.
        assert_eq!(m.position(), 100);
    }

    #[test]
    fn a_range_played_once_stops_at_its_end() {
        let mut m = mixer(ramp(2000), ramp(2000));
        m.set_mix(Mix {
            offset: 0,
            hear: Hear::Reference,
            ears: 50,
            ..Mix::default()
        });
        m.set_range(Some(Range {
            from: 100,
            to: 300,
            repeat: false,
        }));
        m.play(100);
        let (frames, marks) = rendered(&mut m, 400);
        assert_eq!(
            marks.last(),
            Some(&Mark {
                at: 200,
                position: 300,
                playing: false
            })
        );
        assert_eq!(frame_of(frames[199].0), 299);
        assert!(frames[205..].iter().all(|f| *f == (0.0, 0.0)));
        assert_eq!(m.position(), 300);
    }

    #[test]
    fn a_jump_and_a_new_offset_cross_fade_for_5_ms_then_play_exactly() {
        let mut m = mixer(ramp(3000), ramp(3000));
        m.set_mix(Mix {
            offset: 0,
            hear: Hear::Reference,
            ears: 50,
            ..Mix::default()
        });
        m.play(0);
        rendered(&mut m, 100);
        m.jump(1000);
        let (frames, marks) = rendered(&mut m, 50);
        assert_eq!(
            marks,
            [Mark {
                at: 0,
                position: 1000,
                playing: true
            }]
        );
        // During the fade the old sound (from 100 on) goes and the new one comes.
        let blended = frame_of(frames[1].0);
        assert!(blended > 100 && blended < 1000, "{blended}");
        for (i, frame) in frames.iter().enumerate().skip(5) {
            assert_eq!(frame_of(frame.0), 1000 + i as i64);
        }
        // A new offset of the track to add is heard at once, after the same fade.
        m.set_mix(Mix {
            offset: 300,
            hear: Hear::TrackToAdd,
            ears: 50,
            ..Mix::default()
        });
        let (frames, _) = rendered(&mut m, 20);
        for (i, frame) in frames.iter().enumerate().skip(5) {
            assert_eq!(frame_of(frame.0), 1050 + i as i64 - 300);
        }
        assert_eq!(m.position(), 1070);
    }

    #[test]
    fn a_jump_while_paused_moves_the_clock_without_sound() {
        let mut m = mixer(ramp(3000), ramp(3000));
        m.jump(700);
        let (frames, marks) = rendered(&mut m, 10);
        assert_eq!(
            marks,
            [Mark {
                at: 0,
                position: 700,
                playing: false
            }]
        );
        assert!(frames.iter().all(|f| *f == (0.0, 0.0)));
        // Paused, nothing is left to write; a pause fades out first.
        assert!(!m.audible());
        m.play(700);
        rendered(&mut m, 10);
        m.pause();
        assert!(m.audible());
        let (frames, _) = rendered(&mut m, 10);
        assert!(frames[5..].iter().all(|f| *f == (0.0, 0.0)));
        assert!(!m.audible());
        assert_eq!(m.position(), 710);
    }

    #[test]
    fn a_file_track_reads_its_samples_and_silence_around_them() {
        let dir = std::env::temp_dir().join(format!("muxo-test-sound-file-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("track.pcm");
        let samples: Vec<u8> = [1000_i16, -2000, 3000]
            .iter()
            .flat_map(|s| s.to_le_bytes())
            .collect();
        std::fs::write(&path, samples).unwrap();
        let mut track = FileTrack::open(&path).unwrap();
        assert_eq!(track.frames(), 3);
        let mut out = [9.0; 6];
        track.read(-2, &mut out).unwrap();
        assert_eq!(
            out.map(|v| (v * 32768.0).round() as i32),
            [0, 0, 1000, -2000, 3000, 0]
        );
        track.read(5, &mut out).unwrap();
        assert_eq!(out, [0.0; 6]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn milliseconds_and_frames_round_to_the_nearest() {
        assert_eq!(ms_to_frames(1250, 48_000), 60_000);
        assert_eq!(ms_to_frames(-1250, 48_000), -60_000);
        assert_eq!(ms_to_frames(1, 44_100), 44);
        assert_eq!(frames_to_ms(60_000, 48_000), 1250);
    }
}
