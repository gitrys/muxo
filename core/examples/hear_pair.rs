//! Hears a pair of Audio sync through Muxo's own sound engine (D154), before it is in the app:
//!
//! ```text
//! cargo run -p muxo-core --example hear_pair -- <reference> <track> <track to add> <track>
//!     <offset ms> [from s] [seconds] [both|reference|other] [ears %] [loop]
//! ```
//!
//! Track numbers are mkvmerge's IDs (0 for a bare audio file); the offset is what Muxo measured
//! (as `mkvmerge --sync`). `ears` is how much of the reference goes to the left ear: 50 both on
//! both ears, 100 the reference left and the track to add right. With `loop` the stretch plays
//! three times in a row. ffmpeg and ffprobe are taken from tools/ or PATH like in Muxo; the
//! prepared tracks go to the system's temp folder (muxo-hear-pair) and stay for the next run.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use muxo_core::audio_align::{self, TrackAt};
use muxo_core::audio_play::Hear;
use muxo_core::sound::{self, SoundPlayer};
use muxo_core::tools::ToolLocator;

const USAGE: &str = "hear_pair <reference> <track> <track to add> <track> <offset ms> [from s] \
                     [seconds] [both|reference|other] [ears %] [loop]";

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 5 {
        return Err(format!("usage: {USAGE}").into());
    }
    let number = |i: usize, default: f64| -> Result<f64, Box<dyn Error>> {
        args.get(i)
            .map_or(Ok(default), |s| s.parse::<f64>())
            .map_err(|e| format!("argument {}: {e}", i + 1).into())
    };
    let reference = PathBuf::from(&args[0]);
    let reference_track = number(1, 0.0)? as u32;
    let other = PathBuf::from(&args[2]);
    let other_track = number(3, 0.0)? as u32;
    let offset_ms = number(4, 0.0)? as i64;
    let from_ms = (number(5, 0.0)? * 1000.0) as i64;
    let seconds = number(6, 20.0)?;
    let hear = match args.get(7).map(String::as_str) {
        None | Some("both") => Hear::Both,
        Some("reference") => Hear::Reference,
        Some("other") => Hear::TrackToAdd,
        Some(other) => return Err(format!("\"{other}\": both, reference or other").into()),
    };
    let ears = number(8, 50.0)?.clamp(0.0, 100.0) as u8;
    let repeat = args.get(9).is_some_and(|a| a == "loop");

    let rate = sound::output_rate()?;
    println!("Sound card: {rate} Hz");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let locator = ToolLocator::new(vec![root]);
    let dir = std::env::temp_dir().join("muxo-hear-pair");
    let limit = audio_align::limit_bytes(4);
    let mut prepared = Vec::new();
    for (name, video, id) in [
        ("reference", &reference, reference_track),
        ("other release", &other, other_track),
    ] {
        let started = Instant::now();
        let track = TrackAt { video, id, rate };
        let pcm = sound::prepare_track(track, &dir, limit, &locator, None, &|done| {
            print!("\rPreparing the {name}… {:.0} %   ", done * 100.0);
        })?;
        println!(
            "\rPrepared the {name} in {:.1} s   ",
            started.elapsed().as_secs_f64()
        );
        prepared.push(pcm);
    }

    let mut player = SoundPlayer::open(&prepared[0], &prepared[1], rate)?;
    player.set_offset(offset_ms)?;
    player.set_hear(hear)?;
    player.set_ears(ears)?;
    let to_ms = from_ms + (seconds * 1000.0) as i64;
    player.set_range(Some((from_ms, to_ms, repeat)))?;
    player.play(from_ms)?;
    let passes = if repeat { 3.0 } else { 1.0 };
    let until = Instant::now() + Duration::from_secs_f64(seconds * passes + 0.3);
    while Instant::now() < until {
        thread::sleep(Duration::from_millis(250));
        let state = player.state();
        print!(
            "\r{:>8.3} s  {}   ",
            state.position_ms as f64 / 1000.0,
            if state.playing { "playing" } else { "stopped" }
        );
        if let Some(error) = state.error {
            println!();
            return Err(error.into());
        }
        if !state.playing && !repeat {
            break;
        }
    }
    println!();
    Ok(())
}
