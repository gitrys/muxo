//! Hearing the reference and the track to add together in Audio sync (D146): two mpv, kept in step
//! by Muxo. A shows the reference's picture and plays its audio track; B, without a window, plays
//! the track to add, shifted by the offset. "Hear" only mutes one of them.
//!
//! One mpv cannot do this: mixing both tracks in it (`lavfi-complex`) leaves the shifted track out
//! after every jump for as long as the offset. Two mpv started together stay in step; a jump while
//! both play puts them 10-40 ms apart, as each takes its own time. So every jump and every pass of
//! a loop is done as measured: both stop, both jump, Muxo waits until both are ready, both start
//! together. That keeps them within a millisecond, at the cost of standing still 20-50 ms.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Barrier;
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use specta::Type;

use crate::AppError;
use crate::mpv_link::MpvLink;
use crate::platform;

/// How long a jump waits for both mpv to be ready before it starts them anyway.
const READY_TIMEOUT: Duration = Duration::from_secs(2);

/// Further apart than this, A and B are taken as out of step: the user jumped in mpv's own window.
/// Above the ~0.2 s a paused mpv without picture reports too early (its sound buffer).
const OUT_OF_STEP_S: f64 = 0.5;

/// What is heard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Hear {
    Reference,
    TrackToAdd,
    #[default]
    Both,
}

/// A marked stretch of the reference, in ms: played once (then it stops at its end) or looped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Stretch {
    pub from_ms: u32,
    pub to_ms: u32,
    pub looped: bool,
}

/// What the Audio sync tab wants played (D146): the reference and the track to add (tracks as
/// mkvmerge numbers them), the offset (positive: the track to add later, as `mkvmerge --sync`),
/// what is heard, where to jump (`None`: stay), whether it plays, and the marked stretch.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AudioWish {
    pub reference_path: String,
    pub reference_track_id: u32,
    pub add_path: String,
    pub add_track_id: u32,
    pub offset_ms: i32,
    pub hear: Hear,
    pub at_ms: Option<u32>,
    pub playing: bool,
    pub stretch: Option<Stretch>,
}

/// For A and B: an exact jump starts the demuxer this much earlier. Without it mpv sometimes skips
/// the audio frame the target lies in and starts with the next one (AC3: up to 32 ms later; seen
/// up to 48 ms on a fixture); 0.2 s covers frames of the usual codecs (FLAC mostly 93 ms).
pub const SEEK_MARGIN_ARG: &str = "--hr-seek-demuxer-offset=0.2";

/// The name of B's channel without the id of the Muxo that started it.
const ADD_CHANNEL_PREFIX: &str = "muxo-mpv-add-";

/// The channel of the mpv that plays the track to add: one per running Muxo.
pub fn add_ipc_path(temp_dir: &Path) -> PathBuf {
    platform::mpv_ipc_path(
        &format!("{ADD_CHANNEL_PREFIX}{}", std::process::id()),
        temp_dir,
    )
}

/// Ends the B a crashed Muxo left behind (D146 addendum): without a window and paused, it would
/// stay until the user logs off. Only B of a Muxo no longer running: never another mpv, nor the B
/// of a Muxo that still runs (a second copy may). Returns how many were asked to quit; nothing here
/// stops Muxo from starting, problems go to the log.
pub fn quit_leftovers(temp_dir: &Path) -> usize {
    let own = std::process::id();
    let mut asked = 0;
    for (ipc, pid) in platform::mpv_channels(ADD_CHANNEL_PREFIX, temp_dir) {
        if pid == own || platform::process_running(pid) {
            continue;
        }
        match platform::mpv_command(&ipc, &[json!("quit")]) {
            Ok(Some(_)) => {}
            // Nobody listens: only a socket file is left.
            Ok(None) => {
                platform::remove_dead_mpv_channel(&ipc);
                continue;
            }
            // mpv mostly quits before it answers.
            Err(e) => log::debug!("mpv at {} on quitting: {e}", ipc.display()),
        }
        log::info!(
            "Ended the mpv of Audio sync that Muxo {pid} left behind ({}).",
            ipc.display()
        );
        asked += 1;
    }
    asked
}

/// mpv's arguments for B: only the audio track `aid` (mpv's 1-based place among the file's audio
/// tracks) of `file`, no window, no keys, standing still until Muxo starts it. The user's mpv
/// configuration is read as for A, so both play on the same audio device.
pub fn add_args(file: &Path, aid: usize, ipc: &Path) -> Vec<OsString> {
    let mut server = OsString::from("--input-ipc-server=");
    server.push(ipc.as_os_str());
    vec![
        "--vid=no".into(),
        "--sid=no".into(),
        "--force-window=no".into(),
        "--audio-display=no".into(),
        "--input-default-bindings=no".into(),
        "--pause".into(),
        "--keep-open=yes".into(),
        "--hr-seek=yes".into(),
        SEEK_MARGIN_ARG.into(),
        format!("--aid={aid}").into(),
        server,
        "--".into(),
        file.as_os_str().to_owned(),
    ]
}

/// Where B starts when A starts at `at_ms`: the offset delays the track to add (as
/// `mkvmerge --sync`), so B is at `at_ms - offset_ms`. Before B's beginning, B waits at 0 for
/// `wait_ms`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddStart {
    pub at_ms: u64,
    pub wait_ms: u64,
}

pub fn add_start(at_ms: u64, offset_ms: i32) -> AddStart {
    let target = i64::try_from(at_ms).unwrap_or(i64::MAX) - i64::from(offset_ms);
    if target >= 0 {
        AddStart {
            at_ms: target.unsigned_abs(),
            wait_ms: 0,
        }
    } else {
        AddStart {
            at_ms: 0,
            wait_ms: target.unsigned_abs(),
        }
    }
}

/// What playing at `position_ms` asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    Go,
    /// The end of a looped stretch: back to its beginning.
    Back(u32),
    /// The end of a stretch played once.
    Stop,
}

pub fn next(position_ms: u32, stretch: Option<Stretch>) -> Next {
    match stretch {
        Some(s) if s.to_ms > s.from_ms && position_ms >= s.to_ms => {
            if s.looped {
                Next::Back(s.from_ms)
            } else {
                Next::Stop
            }
        }
        _ => Next::Go,
    }
}

/// Whether B (at `add_s`) is out of step with A (at `reference_s`): only where B should be well
/// inside its track (`add_duration_s` long), as it stands at 0 before and at its end after.
pub fn out_of_step(reference_s: f64, add_s: f64, offset_ms: i32, add_duration_s: f64) -> bool {
    let expected = reference_s - f64::from(offset_ms) / 1000.0;
    if expected < OUT_OF_STEP_S || expected > add_duration_s - OUT_OF_STEP_S {
        return false;
    }
    (add_s - expected).abs() > OUT_OF_STEP_S
}

fn ms_of(seconds: f64) -> u64 {
    (seconds.max(0.0) * 1000.0).round() as u64
}

fn seconds(ms: u64) -> f64 {
    ms as f64 / 1000.0
}

/// What a [`AudioPair::tick`] found: where A is, whether both play, and how long both stood still
/// if it jumped (a loop's pass, or back in step after a jump in mpv's own window).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tick {
    pub position_ms: Option<u32>,
    pub playing: bool,
    pub stood_still: Option<Duration>,
}

/// A and B, with what Muxo wants them to do.
pub struct AudioPair {
    a: MpvLink,
    b: MpvLink,
    offset_ms: i32,
    hear: Hear,
    stretch: Option<Stretch>,
    playing: bool,
    /// Set while B waits for its beginning (A plays already).
    add_waits_until: Option<Instant>,
    reference_duration_s: f64,
    add_duration_s: f64,
    /// A shows a picture: after an exact jump it starts at the first picture from the target on,
    /// and its sound with it.
    reference_has_picture: bool,
}

impl AudioPair {
    /// Takes A and B once both have loaded their file (within `timeout`), standing still, both
    /// heard.
    pub fn new(
        a: MpvLink,
        b: MpvLink,
        offset_ms: i32,
        timeout: Duration,
    ) -> Result<Self, AppError> {
        let deadline = Instant::now() + timeout;
        let (reference_duration_s, add_duration_s) = loop {
            let durations = (a.get("duration")?.as_f64(), b.get("duration")?.as_f64());
            if let (Some(reference), Some(add)) = durations {
                break (reference, add);
            }
            if Instant::now() > deadline {
                return Err(AppError::ToolFailed(
                    "mpv could not open the reference or the track to add.".to_owned(),
                ));
            }
            thread::sleep(Duration::from_millis(20));
        };
        let reference_has_picture = a.get("vid")?.as_i64().is_some();
        let mut pair = Self {
            a,
            b,
            offset_ms,
            hear: Hear::Both,
            stretch: None,
            playing: false,
            add_waits_until: None,
            reference_duration_s,
            add_duration_s,
            reference_has_picture,
        };
        pair.set_hear(Hear::Both)?;
        Ok(pair)
    }

    pub fn offset_ms(&self) -> i32 {
        self.offset_ms
    }

    pub fn hear(&self) -> Hear {
        self.hear
    }

    pub fn stretch(&self) -> Option<Stretch> {
        self.stretch
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    /// Where A is, in ms (0 before it has a position).
    pub fn position_ms(&self) -> Result<u64, AppError> {
        Ok(self.a.get("time-pos")?.as_f64().map_or(0, ms_of))
    }

    /// Both to `at_ms` of the reference (B shifted by the offset), playing or standing still
    /// there. Returns how long both stood still.
    pub fn jump(&mut self, at_ms: u64, play: bool) -> Result<Duration, AppError> {
        let started = Instant::now();
        let pause = [json!("set_property"), json!("pause"), json!(true)];
        self.together(&pause, &pause)?;
        self.add_waits_until = None;
        self.playing = false;
        let at_ms = at_ms.min(ms_of(self.reference_duration_s));
        let mut add = add_start(at_ms, self.offset_ms);
        self.together(
            &[
                json!("seek"),
                json!(seconds(at_ms)),
                json!("absolute+exact"),
            ],
            &[
                json!("seek"),
                json!(seconds(add.at_ms)),
                json!("absolute+exact"),
            ],
        )?;
        self.wait_ready()?;
        // With a picture, A starts at the first picture from the target on (up to a frame later);
        // standing still, its time-pos says where. B follows it there.
        if self.reference_has_picture
            && let Some(landed) = self.a.get("time-pos")?.as_f64().map(ms_of)
            && landed != at_ms
        {
            let moved = add_start(landed, self.offset_ms);
            if moved.at_ms != add.at_ms {
                self.b.command(&[
                    json!("seek"),
                    json!(seconds(moved.at_ms)),
                    json!("absolute+exact"),
                ])?;
                self.wait_ready()?;
            }
            add = moved;
        }
        if play {
            if add.wait_ms > 0 {
                self.a.set("pause", json!(false))?;
                self.add_waits_until = Some(Instant::now() + Duration::from_millis(add.wait_ms));
            } else {
                let go = [json!("set_property"), json!("pause"), json!(false)];
                self.together(&go, &go)?;
            }
            self.playing = true;
        }
        Ok(started.elapsed())
    }

    /// Plays both from where A is.
    pub fn play(&mut self) -> Result<(), AppError> {
        let at = self.position_ms()?;
        self.jump(at, true).map(|_| ())
    }

    pub fn pause(&mut self) -> Result<(), AppError> {
        let pause = [json!("set_property"), json!("pause"), json!(true)];
        self.together(&pause, &pause)?;
        self.playing = false;
        self.add_waits_until = None;
        Ok(())
    }

    pub fn set_hear(&mut self, hear: Hear) -> Result<(), AppError> {
        self.a.set("mute", json!(hear == Hear::TrackToAdd))?;
        self.b.set("mute", json!(hear == Hear::Reference))?;
        self.hear = hear;
        Ok(())
    }

    /// A new offset counts at once: both jump to where A is, playing on if they played.
    pub fn set_offset(&mut self, offset_ms: i32) -> Result<(), AppError> {
        if offset_ms == self.offset_ms {
            return Ok(());
        }
        self.offset_ms = offset_ms;
        let at = self.position_ms()?;
        self.jump(at, self.playing).map(|_| ())
    }

    pub fn set_stretch(&mut self, stretch: Option<Stretch>) {
        self.stretch = stretch;
    }

    /// Does what `wish` asks beyond what the pair does now, with at most one jump: a jump asked
    /// for, else one for a new offset; else only play or pause. Hear and the stretch count at once.
    pub fn apply(&mut self, wish: &AudioWish) -> Result<(), AppError> {
        if wish.hear != self.hear {
            self.set_hear(wish.hear)?;
        }
        self.stretch = wish.stretch;
        let new_offset = wish.offset_ms != self.offset_ms;
        self.offset_ms = wish.offset_ms;
        if let Some(at) = wish.at_ms {
            self.jump(u64::from(at), wish.playing)?;
        } else if new_offset {
            let at = self.position_ms()?;
            self.jump(at, wish.playing)?;
        } else if wish.playing && !self.playing {
            self.play()?;
        } else if !wish.playing && self.playing {
            self.pause()?;
        }
        Ok(())
    }

    /// Called often (every few ms) while the pair is shown: starts a waiting B, loops or stops at
    /// the end of the stretch, follows a pause, play or jump made in mpv's own window, and tells
    /// where A is. An error: A is gone or does not answer.
    pub fn tick(&mut self) -> Result<Tick, AppError> {
        let a_paused = self.a.get("pause")?.as_bool().unwrap_or(true);
        let position = self.a.get("time-pos")?.as_f64();
        let mut stood_still = None;
        // Paused or played in mpv's own window (or A stopped at its end).
        if self.playing && a_paused {
            self.b.set("pause", json!(true))?;
            self.playing = false;
            self.add_waits_until = None;
        } else if !self.playing && !a_paused {
            stood_still = Some(self.jump(position.map_or(0, ms_of), true)?);
        } else if self.playing
            && let Some(until) = self.add_waits_until
            && Instant::now() >= until
        {
            self.b.set("pause", json!(false))?;
            self.add_waits_until = None;
        }
        let position_ms = position.map(|s| u32::try_from(ms_of(s)).unwrap_or(u32::MAX));
        if stood_still.is_none()
            && let Some(at) = position_ms
        {
            match next(at, if self.playing { self.stretch } else { None }) {
                Next::Back(from) => stood_still = Some(self.jump(u64::from(from), true)?),
                Next::Stop => self.pause()?,
                Next::Go if self.add_waits_until.is_none() => {
                    let add = self.b.get("time-pos")?.as_f64();
                    if let (Some(reference), Some(add)) = (position, add)
                        && out_of_step(reference, add, self.offset_ms, self.add_duration_s)
                    {
                        stood_still = Some(self.jump(ms_of(reference), self.playing)?);
                    }
                }
                Next::Go => {}
            }
        }
        Ok(Tick {
            position_ms: if stood_still.is_some() {
                Some(u32::try_from(self.position_ms()?).unwrap_or(u32::MAX))
            } else {
                position_ms
            },
            playing: self.playing,
            stood_still,
        })
    }

    /// Ends B; A is left to the one who started it.
    pub fn quit_add(&self) {
        if let Err(e) = self.b.command(&[json!("quit")]) {
            log::warn!("Closing the mpv of the track to add failed: {e}");
        }
    }

    /// Sends `a` to A and `b` to B at the same moment, from one thread each behind a barrier.
    fn together(&self, a: &[Value], b: &[Value]) -> Result<(), AppError> {
        let barrier = Barrier::new(2);
        let (from_a, from_b) = thread::scope(|scope| {
            let other = scope.spawn(|| {
                barrier.wait();
                self.b.command(b)
            });
            barrier.wait();
            let from_a = self.a.command(a);
            let from_b = other.join().unwrap_or_else(|_| {
                Err(AppError::Internal(
                    "Talking to the mpv of the track to add failed.".to_owned(),
                ))
            });
            (from_a, from_b)
        });
        from_a?;
        from_b.map(|_| ())
    }

    /// Until both have finished jumping. Only `seeking` tells: standing still after a jump, mpv
    /// reports the target minus its sound buffer as `audio-pts` (and as `time-pos` without a
    /// picture), right again once it plays. Not ready in time: started anyway.
    fn wait_ready(&self) -> Result<(), AppError> {
        let deadline = Instant::now() + READY_TIMEOUT;
        loop {
            if is_ready(&self.a)? && is_ready(&self.b)? {
                return Ok(());
            }
            if Instant::now() > deadline {
                log::warn!("mpv did not finish jumping in time; both start anyway");
                return Ok(());
            }
            thread::sleep(Duration::from_millis(3));
        }
    }
}

fn is_ready(link: &MpvLink) -> Result<bool, AppError> {
    Ok(link.get("seeking")?.as_bool() == Some(false) && !link.get("time-pos")?.is_null())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_positive_offset_delays_the_track_to_add() {
        assert_eq!(
            add_start(20_000, 6011),
            AddStart {
                at_ms: 13_989,
                wait_ms: 0
            }
        );
        // Before its beginning: B waits at 0.
        assert_eq!(
            add_start(1000, 6011),
            AddStart {
                at_ms: 0,
                wait_ms: 5011
            }
        );
        assert_eq!(
            add_start(6011, 6011),
            AddStart {
                at_ms: 0,
                wait_ms: 0
            }
        );
        // A negative one makes it earlier.
        assert_eq!(
            add_start(0, -900),
            AddStart {
                at_ms: 900,
                wait_ms: 0
            }
        );
    }

    #[test]
    fn a_stretch_loops_or_stops_at_its_end() {
        let looped = Stretch {
            from_ms: 1000,
            to_ms: 3000,
            looped: true,
        };
        assert_eq!(next(2999, Some(looped)), Next::Go);
        assert_eq!(next(3000, Some(looped)), Next::Back(1000));
        let once = Stretch {
            looped: false,
            ..looped
        };
        assert_eq!(next(3050, Some(once)), Next::Stop);
        assert_eq!(next(3050, None), Next::Go);
        // An empty stretch does nothing.
        let empty = Stretch {
            from_ms: 3000,
            to_ms: 3000,
            looped: true,
        };
        assert_eq!(next(5000, Some(empty)), Next::Go);
    }

    #[test]
    fn out_of_step_only_well_inside_the_track_to_add() {
        // In step: B at A minus the offset, give or take a paused mpv's sound buffer.
        assert!(!out_of_step(20.0, 13.989, 6011, 40.0));
        assert!(!out_of_step(20.0, 13.8, 6011, 40.0));
        // Jumped in mpv's own window.
        assert!(out_of_step(30.0, 13.989, 6011, 40.0));
        // B before its beginning or past its end stands still there: not out of step.
        assert!(!out_of_step(3.0, 0.0, 6011, 40.0));
        assert!(!out_of_step(60.0, 40.0, 6011, 40.0));
    }

    #[test]
    fn b_plays_only_the_chosen_audio_track_without_a_window() {
        let args = add_args(Path::new("dub.mkv"), 2, Path::new("pipe"));
        let args: Vec<String> = args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        for wanted in [
            "--vid=no",
            "--sid=no",
            "--force-window=no",
            "--pause",
            "--aid=2",
        ] {
            assert!(
                args.iter().any(|a| a == wanted),
                "{wanted} missing: {args:?}"
            );
        }
        assert!(
            args.iter().any(|a| a == "--input-ipc-server=pipe"),
            "{args:?}"
        );
        assert_eq!(&args[args.len() - 2..], ["--", "dub.mkv"]);
        // No volume of its own: the user's configuration counts, as for A.
        assert!(!args.iter().any(|a| a.starts_with("--volume")), "{args:?}");
    }
}
