//! Talking to a running mpv over its IPC channel (D75) for real: mpv without a window or sound
//! (`--vo=null --ao=null`) on a 5 s fixture. Needs mpv and mkvmerge (tools/ or MUXO_MPV, MUXO_MKVMERGE).

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::mkvmerge::{self, Track, TrackKind};
use muxo_core::{platform, preview, tools};
use serde_json::{Value, json};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// An mpv started by a test, ended when the test ends, also when it fails: a failed check must not
/// leave an mpv running that keeps the test run open.
struct Started(std::process::Child);

impl Drop for Started {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

fn tracks_of(film: &Path) -> Vec<Track> {
    let tools = AnalysisTools {
        mkvmerge: platform::find_tool(&mkvmerge::TOOL, &[repo_root()]),
        ffprobe: None,
    };
    analysis::analyze_file(&tools, film, None).unwrap()
}

#[test]
fn a_running_mpv_answers_seeks_and_is_gone_after_quit() {
    let mpv = platform::find_tool(&tools::MPV, &[repo_root()]).unwrap_or_else(|e| {
        panic!("{e} This test needs mpv: put it into tools/mpv/ or set MUXO_MPV.")
    });
    let temp = std::env::temp_dir();
    let ipc = platform::mpv_ipc_path(&format!("muxo-test-mpv-{}", std::process::id()), &temp);
    let film = repo_root().join("tests/fixtures/movies/test-subtitle-types.mkv");
    let mut child = Command::new(&mpv)
        .arg("--no-config")
        .arg("--idle=yes")
        .arg("--pause")
        .arg("--vo=null")
        .arg("--ao=null")
        .arg(format!("--input-ipc-server={}", ipc.display()))
        .arg("--")
        .arg(&film)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    // Until mpv has opened its channel and the file.
    let deadline = Instant::now() + Duration::from_secs(10);
    let path = loop {
        match platform::mpv_command(&ipc, &[json!("get_property"), json!("path")]) {
            Ok(Some(Value::String(path))) => break path,
            _ if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(100)),
            other => {
                let _ = child.kill();
                panic!("mpv did not answer: {other:?}");
            }
        }
    };
    assert!(path.ends_with("test-subtitle-types.mkv"), "{path}");

    platform::mpv_command(&ipc, &[json!("seek"), json!(2.5), json!("absolute")])
        .unwrap()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let at = platform::mpv_command(&ipc, &[json!("get_property"), json!("time-pos")])
            .unwrap()
            .and_then(|v| v.as_f64());
        if at.is_some_and(|t| (t - 2.5).abs() < 0.5) {
            break;
        }
        assert!(Instant::now() < deadline, "mpv is at {at:?}");
        std::thread::sleep(Duration::from_millis(50));
    }
    let refused = platform::mpv_command(&ipc, &[json!("no-such-command")]);
    assert!(refused.is_err(), "{refused:?}");

    // The cue list (D75): mpv shows this file and track, so play_at jumps in it and plays; no
    // second mpv (which would open a window) starts.
    let tracks = tracks_of(&film);
    let subtitle = tracks
        .iter()
        .find(|t| t.kind == TrackKind::Subtitles)
        .expect("the fixture has a subtitle track");
    let shown = preview::Shown {
        video: film.clone(),
        track_id: subtitle.id,
        audio_id: None,
        subtitle: None,
    };
    let now = preview::play_at(
        &PathBuf::from("no-mpv-must-start"),
        &preview::PlayAt {
            video: &film,
            tracks: &tracks,
            track_id: subtitle.id,
            audio_id: None,
            paused: false,
            subtitle: None,
            speed: 1.0,
            start_ms: 1200,
        },
        &ipc,
        Some(&shown),
    )
    .unwrap();
    assert_eq!(now, shown);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let at = platform::mpv_command(&ipc, &[json!("get_property"), json!("time-pos")])
            .unwrap()
            .and_then(|v| v.as_f64());
        let paused = platform::mpv_command(&ipc, &[json!("get_property"), json!("pause")]).unwrap();
        if at.is_some_and(|t| (1.1..3.0).contains(&t)) && paused == Some(json!(false)) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "mpv is at {at:?}, paused {paused:?}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }

    let _ = platform::mpv_command(&ipc, &[json!("quit")]);
    let deadline = Instant::now() + Duration::from_secs(5);
    while child.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "mpv did not quit");
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(
        platform::mpv_command(&ipc, &[json!("get_property"), json!("path")]).unwrap(),
        None,
        "nobody listens once mpv is closed"
    );
}

/// The mpv Muxo controls for a sync by hand (D104): it stands still where asked, tells where it
/// is, steps by frames and by time, and reads a changed preview subtitle again.
#[test]
fn the_controlled_mpv_stands_still_steps_and_reloads_its_subtitle() {
    let mpv = platform::find_tool(&tools::MPV, &[repo_root()]).unwrap_or_else(|e| {
        panic!("{e} This test needs mpv: put it into tools/mpv/ or set MUXO_MPV.")
    });
    let temp = std::env::temp_dir().join(format!("muxo-test-mpv-step-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp);
    std::fs::create_dir_all(&temp).unwrap();
    let ipc = platform::mpv_ipc_path(&format!("muxo-test-mpv-step-{}", std::process::id()), &temp);
    let film = repo_root().join("tests/fixtures/movies/test-subtitle-types.mkv");
    let preview_file = temp.join("preview.srt");
    std::fs::write(&preview_file, "1\n00:00:00,000 --> 00:00:04,000\nOne\n").unwrap();
    let tracks = tracks_of(&film);
    let own = tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Subtitles)
        .count();
    let subtitle = preview::SubtitleChoice::External {
        path: preview_file.clone(),
        sid: own + 1,
    };
    let mut args = preview::mpv_args_paused_at(&film, &subtitle, None, 1.0, 1000, &ipc);
    // No window or sound in a test; the rest as Muxo starts it.
    args.insert(0, "--ao=null".into());
    args.insert(0, "--vo=null".into());
    args.insert(0, "--no-config".into());
    let mut child = Started(
        Command::new(&mpv)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let wait_for = |what: &str, check: &dyn Fn() -> bool| {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !check() {
            assert!(Instant::now() < deadline, "mpv never got there: {what}");
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let sub_text = || {
        platform::mpv_command(&ipc, &[json!("get_property"), json!("sub-text")])
            .ok()
            .flatten()
    };

    // Paused at 1 s, showing the preview.
    wait_for("1 s, paused", &|| {
        preview::position(&ipc)
            .ok()
            .flatten()
            .is_some_and(|ms| (900..1100).contains(&ms))
    });
    assert_eq!(
        platform::mpv_command(&ipc, &[json!("get_property"), json!("pause")]).unwrap(),
        Some(json!(true))
    );
    wait_for("the preview's text", &|| sub_text() == Some(json!("One")));

    // Steps: half a second later, then one frame (25 fps) on and back.
    let later = preview::step(&ipc, preview::MpvStep::By { ms: 500 })
        .unwrap()
        .unwrap();
    assert!((1400..1600).contains(&later), "{later}");
    let on = preview::step(&ipc, preview::MpvStep::FrameForward)
        .unwrap()
        .unwrap();
    assert!(on > later && on - later <= 80, "{later} → {on}");
    let back = preview::step(&ipc, preview::MpvStep::FrameBack)
        .unwrap()
        .unwrap();
    assert!(back < on, "{on} → {back}");

    // The preview changes on disk; mpv shows the new text after a reload.
    std::fs::write(&preview_file, "1\n00:00:00,000 --> 00:00:04,000\nTwo\n").unwrap();
    assert!(preview::reload_subtitle(&ipc).unwrap());
    wait_for("the changed preview", &|| sub_text() == Some(json!("Two")));

    let _ = platform::mpv_command(&ipc, &[json!("quit")]);
    let deadline = Instant::now() + Duration::from_secs(5);
    while child.0.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "mpv did not quit");
        std::thread::sleep(Duration::from_millis(50));
    }
    // Nobody listens any more: no position, no step, no reload.
    assert_eq!(preview::position(&ipc).unwrap(), None);
    assert_eq!(
        preview::step(&ipc, preview::MpvStep::FrameForward).unwrap(),
        None
    );
    assert!(!preview::reload_subtitle(&ipc).unwrap());
    let _ = std::fs::remove_dir_all(&temp);
}
