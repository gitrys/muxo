//! Two mpv kept in step for Audio sync (D146), for real: A plays the reference, B the track to add,
//! both without picture and sound (`--vo=null --ao=null`). How far apart they play is measured as
//! in the measurements behind D146: each mpv's `audio-pts` is polled on a connection of its own,
//! and per mpv the median of (position − clock) over a second gives its clock; A's minus B's,
//! minus the offset, is how far B is off. Needs mpv (tools/ or MUXO_MPV).

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use muxo_core::audio_play::{self, AudioPair, Hear, Stretch};
use muxo_core::mpv_link::MpvLink;
use muxo_core::{platform, tools};
use serde_json::json;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// An mpv started by a test, ended when the test ends, also when it fails.
struct Started(std::process::Child);

impl Drop for Started {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

/// Keeps (clock, position) at every fresh `audio-pts` of one mpv.
struct Sampler {
    samples: Arc<Mutex<Vec<(Instant, f64)>>>,
    stop: Arc<AtomicBool>,
}

impl Sampler {
    fn start(ipc: &Path) -> Self {
        let link = MpvLink::connect_within(ipc, Duration::from_secs(10)).unwrap();
        let samples = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let (kept, stopped) = (Arc::clone(&samples), Arc::clone(&stop));
        thread::spawn(move || {
            let mut last = None;
            while !stopped.load(Ordering::Relaxed) {
                let before = Instant::now();
                let Ok(value) = link.get("audio-pts") else {
                    return;
                };
                let after = Instant::now();
                if let Some(at) = value.as_f64()
                    && last != Some(at)
                {
                    kept.lock()
                        .unwrap()
                        .push((before + (after - before) / 2, at));
                    last = Some(at);
                }
                thread::sleep(Duration::from_millis(2));
            }
        });
        Self { samples, stop }
    }

    /// The median of position − clock between `from` and `to` (seconds since `zero`).
    fn clock(&self, zero: Instant, from: Instant, to: Instant) -> Option<f64> {
        let mut values: Vec<f64> = self
            .samples
            .lock()
            .unwrap()
            .iter()
            .filter(|(t, _)| (from..=to).contains(t))
            .map(|(t, at)| at - (*t - zero).as_secs_f64())
            .collect();
        if values.len() < 8 {
            return None;
        }
        values.sort_by(f64::total_cmp);
        Some(values[values.len() / 2])
    }

    /// A's positions, to find where a loop went back.
    fn positions(&self) -> Vec<(Instant, f64)> {
        self.samples.lock().unwrap().clone()
    }
}

impl Drop for Sampler {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// A (the reference) and B (the track to add) as Muxo starts them, without picture and sound.
struct Pair {
    pair: AudioPair,
    a: Sampler,
    b: Sampler,
    zero: Instant,
    _processes: (Started, Started),
}

fn start(name: &str, offset_ms: i32) -> Pair {
    let mpv = platform::find_tool(&tools::MPV, &[repo_root()]).unwrap_or_else(|e| {
        panic!("{e} This test needs mpv: put it into tools/mpv/ or set MUXO_MPV.")
    });
    let fixtures = repo_root().join("tests/fixtures/align");
    let temp = std::env::temp_dir();
    let id = std::process::id();
    let ipc_a = platform::mpv_ipc_path(&format!("muxo-test-play-a-{name}-{id}"), &temp);
    let ipc_b = platform::mpv_ipc_path(&format!("muxo-test-play-b-{name}-{id}"), &temp);
    let spawn = |args: Vec<std::ffi::OsString>| {
        Started(
            Command::new(&mpv)
                .args(["--no-config", "--vo=null", "--ao=null"])
                .args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        )
    };
    // A as Muxo starts it for Audio sync, as far as it counts here.
    let a = spawn(vec![
        "--pause".into(),
        "--keep-open=yes".into(),
        "--hr-seek=yes".into(),
        audio_play::SEEK_MARGIN_ARG.into(),
        format!("--input-ipc-server={}", ipc_a.display()).into(),
        "--".into(),
        fixtures.join("speech-reference.mkv").into_os_string(),
    ]);
    let b = spawn(audio_play::add_args(
        &fixtures.join("speech-dub.mkv"),
        1,
        &ipc_b,
    ));
    let pair = AudioPair::new(
        MpvLink::connect_within(&ipc_a, Duration::from_secs(10)).unwrap(),
        MpvLink::connect_within(&ipc_b, Duration::from_secs(10)).unwrap(),
        offset_ms,
        Duration::from_secs(10),
    )
    .unwrap();
    Pair {
        pair,
        a: Sampler::start(&ipc_a),
        b: Sampler::start(&ipc_b),
        zero: Instant::now(),
        _processes: (a, b),
    }
}

impl Pair {
    /// How far B is off between `from` and `to`, in ms (positive: late).
    fn off_ms(&self, from: Instant, to: Instant) -> f64 {
        let a = self.a.clock(self.zero, from, to).expect("A played");
        let b = self.b.clock(self.zero, from, to).expect("B played");
        (a - b - f64::from(self.pair.offset_ms()) / 1000.0) * 1000.0
    }

    /// Ticks as Muxo's watcher does, for `long`; returns how long both stood still at each jump.
    fn tick_for(&mut self, long: Duration) -> Vec<Duration> {
        let end = Instant::now() + long;
        let mut stood = Vec::new();
        while Instant::now() < end {
            let tick = self.pair.tick().unwrap();
            stood.extend(tick.stood_still);
            thread::sleep(Duration::from_millis(5));
        }
        stood
    }
}

fn assert_in_step(off: f64, limit: f64, what: &str) {
    println!("{what}: B is {off:.1} ms off");
    assert!(off.abs() <= limit, "{what}: B is {off:.1} ms off");
}

#[test]
fn a_jump_keeps_both_in_step_with_either_offset_and_a_new_offset_counts_at_once() {
    let mut p = start("jump", 900);
    p.pair.jump(20_000, true).unwrap();
    let t = Instant::now();
    p.tick_for(Duration::from_millis(1600));
    assert_in_step(
        p.off_ms(
            t + Duration::from_millis(300),
            t + Duration::from_millis(1500),
        ),
        10.0,
        "after a jump, offset +900",
    );

    // A new offset while playing: both jump to where A is and play on.
    p.pair.set_offset(-900).unwrap();
    assert!(p.pair.playing());
    let t = Instant::now();
    p.tick_for(Duration::from_millis(1600));
    assert_in_step(
        p.off_ms(
            t + Duration::from_millis(300),
            t + Duration::from_millis(1500),
        ),
        10.0,
        "after a new offset, -900",
    );

    // Hear switches by muting only.
    p.pair.set_hear(Hear::Reference).unwrap();
    assert_eq!(p.pair.hear(), Hear::Reference);
    assert!(p.pair.playing());
}

/// Places where mpv's exact jump missed (D146): into the middle of an AC3 frame (30.000: 937.5
/// frames of 32 ms; 2.000), and between two pictures (30.016 at 25 fps), where the reference
/// starts at the next picture. Without the earlier demuxer start and B following where A landed,
/// B was 16-48 ms off here.
#[test]
fn jumps_into_an_audio_frame_or_between_pictures_stay_in_step() {
    let mut p = start("frames", 900);
    for at in [30_000, 30_016, 29_984, 2_000] {
        p.pair.jump(at, true).unwrap();
        let t = Instant::now();
        p.tick_for(Duration::from_millis(1300));
        assert_in_step(
            p.off_ms(
                t + Duration::from_millis(300),
                t + Duration::from_millis(1250),
            ),
            10.0,
            &format!("after a jump to {at} ms"),
        );
    }
}

#[test]
fn b_waits_for_its_beginning_and_then_comes_in_step() {
    // The track to add is 2 s later: from 0.5 s on, B waits 1.5 s at its beginning.
    let mut p = start("wait", 2000);
    p.pair.jump(500, true).unwrap();
    let t = Instant::now();
    p.tick_for(Duration::from_millis(3200));
    assert_in_step(
        p.off_ms(
            t + Duration::from_millis(1900),
            t + Duration::from_millis(3100),
        ),
        15.0,
        "after waiting",
    );
}

#[test]
fn a_looped_stretch_stays_in_step_at_every_pass() {
    let mut p = start("loop", 900);
    p.pair.set_stretch(Some(Stretch {
        from_ms: 30_000,
        to_ms: 31_200,
        looped: true,
    }));
    p.pair.jump(30_000, true).unwrap();
    let begin = Instant::now();
    let stood = p.tick_for(Duration::from_millis(5000));
    println!("stood still at each pass: {stood:?}");
    assert!(stood.len() >= 3, "only {} passes", stood.len());
    for still in &stood {
        assert!(
            *still <= Duration::from_millis(150),
            "stood still {still:?}"
        );
    }
    // Each pass, away from where A went back.
    let backs: Vec<Instant> =
        p.a.positions()
            .windows(2)
            .filter(|w| w[0].0 > begin && w[1].1 < w[0].1 - 0.5)
            .map(|w| w[1].0)
            .collect();
    assert!(backs.len() >= 3, "A went back {} times", backs.len());
    for pass in backs.windows(2) {
        assert_in_step(
            p.off_ms(
                pass[0] + Duration::from_millis(250),
                pass[1] - Duration::from_millis(100),
            ),
            10.0,
            "in a pass of the loop",
        );
    }
}

#[test]
fn a_stretch_played_once_stops_at_its_end_and_a_pause_in_mpv_is_followed() {
    let mut p = start("once", -900);
    p.pair.set_stretch(Some(Stretch {
        from_ms: 5000,
        to_ms: 6000,
        looped: false,
    }));
    p.pair.jump(5000, true).unwrap();
    p.tick_for(Duration::from_millis(1800));
    assert!(!p.pair.playing(), "still playing past the stretch");
    let at = p.pair.position_ms().unwrap();
    assert!((5950..6200).contains(&at), "stopped at {at}");

    // Played in mpv's own window: both play, in step.
    p.pair.set_stretch(None);
    let a = MpvLink::connect_within(
        &platform::mpv_ipc_path(
            &format!("muxo-test-play-a-once-{}", std::process::id()),
            &std::env::temp_dir(),
        ),
        Duration::from_secs(5),
    )
    .unwrap();
    a.set("pause", json!(false)).unwrap();
    let t = Instant::now();
    p.tick_for(Duration::from_millis(1600));
    assert!(p.pair.playing());
    assert_in_step(
        p.off_ms(
            t + Duration::from_millis(300),
            t + Duration::from_millis(1500),
        ),
        10.0,
        "after playing in mpv's window",
    );

    // Paused there: B pauses too.
    a.set("pause", json!(true)).unwrap();
    p.tick_for(Duration::from_millis(100));
    assert!(!p.pair.playing());
    p.pair.quit_add();
}

/// A Muxo that crashed leaves B behind (D146 addendum): the next start ends it, but never the B of
/// a Muxo that still runs. Stands in for "a Muxo": an idle mpv whose id names the kept channel.
#[test]
fn the_b_of_a_muxo_that_is_gone_is_ended_and_that_of_a_running_one_stays() {
    let mpv = platform::find_tool(&tools::MPV, &[repo_root()]).unwrap_or_else(|e| {
        panic!("{e} This test needs mpv: put it into tools/mpv/ or set MUXO_MPV.")
    });
    let temp = std::env::temp_dir();
    let spawn = |ipc: Option<PathBuf>| {
        let mut command = Command::new(&mpv);
        command.args(["--no-config", "--vo=null", "--ao=null", "--idle=yes"]);
        if let Some(ipc) = ipc {
            command.arg(format!("--input-ipc-server={}", ipc.display()));
        }
        Started(
            command
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        )
    };
    // An id no process has: odd (Windows gives only multiples of 4), and checked.
    let gone = (0..50)
        .map(|n| 999_999 - 2 * n)
        .find(|&pid| !platform::process_running(pid))
        .expect("an id no process has");
    let gone_ipc = platform::mpv_ipc_path(&format!("muxo-mpv-add-{gone}"), &temp);
    let mut left = spawn(Some(gone_ipc.clone()));
    let running = spawn(None);
    let kept_ipc = platform::mpv_ipc_path(&format!("muxo-mpv-add-{}", running.0.id()), &temp);
    let mut kept = spawn(Some(kept_ipc.clone()));
    for ipc in [&gone_ipc, &kept_ipc] {
        MpvLink::connect_within(ipc, Duration::from_secs(10)).unwrap();
    }

    let found = platform::mpv_channels("muxo-mpv-add-", &temp);
    assert!(
        found.contains(&(gone_ipc.clone(), gone)),
        "not listed: {found:?}"
    );
    assert!(audio_play::quit_leftovers(&temp) >= 1);

    let end = Instant::now() + Duration::from_secs(3);
    while left.0.try_wait().unwrap().is_none() {
        assert!(Instant::now() < end, "the left-behind mpv still runs");
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        kept.0.try_wait().unwrap().is_none(),
        "the kept mpv was ended"
    );
}
