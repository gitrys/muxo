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
        embed: None,
        audio_sync: false,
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
            window: preview::MpvWindow::default(),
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

    // The same file, but started for Audio sync (D146): the cue list does not take that mpv over
    // but starts one anew, which fails here, as there is no such mpv program.
    let for_audio_sync = preview::Shown {
        audio_sync: true,
        ..shown.clone()
    };
    let anew = preview::play_at(
        &PathBuf::from("no-mpv-must-start"),
        &preview::PlayAt {
            video: &film,
            tracks: &tracks,
            track_id: subtitle.id,
            audio_id: None,
            paused: false,
            subtitle: None,
            window: preview::MpvWindow::default(),
            speed: 1.0,
            start_ms: 1200,
        },
        &ipc,
        Some(&for_audio_sync),
    );
    assert!(anew.is_err(), "the mpv of Audio sync was taken over");

    // play_at closed it before starting anew.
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

/// The cue list's or a sync's request to the controlled mpv (D106 test): the added subtitle 1000,
/// paused at 1 s.
fn request<'a>(
    film: &'a Path,
    tracks: &'a [Track],
    subtitle: Option<&'a Path>,
    audio_id: Option<u32>,
) -> preview::PlayAt<'a> {
    preview::PlayAt {
        video: film,
        tracks,
        track_id: 1000,
        audio_id,
        speed: 1.0,
        start_ms: 1000,
        paused: true,
        subtitle,
        window: preview::MpvWindow::default(),
    }
}

/// The window stays (D106): the mpv Muxo controls switches to another subtitle file and another
/// audio track of the same video without starting anew, and shows a file it had loaded as it is
/// on disk now; only moving it into Muxo's window (D109) starts it anew.
#[test]
fn the_controlled_mpv_switches_subtitle_and_audio_in_its_window() {
    let mpv = platform::find_tool(&tools::MPV, &[repo_root()]).unwrap_or_else(|e| {
        panic!("{e} This test needs mpv: put it into tools/mpv/ or set MUXO_MPV.")
    });
    let temp = std::env::temp_dir().join(format!("muxo-test-mpv-switch-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp);
    std::fs::create_dir_all(&temp).unwrap();
    let ipc = platform::mpv_ipc_path(
        &format!("muxo-test-mpv-switch-{}", std::process::id()),
        &temp,
    );
    let film = repo_root().join("tests/fixtures/movies/test-en-movie.mkv");
    let copy = temp.join("copy.srt");
    let preview_file = temp.join("preview.srt");
    let line = |text: &str| format!("1\n00:00:00,000 --> 00:00:04,000\n{text}\n");
    std::fs::write(&copy, line("Copy")).unwrap();
    std::fs::write(&preview_file, line("Preview")).unwrap();

    // The film's tracks and the copy as an added subtitle (D34), as the library lists them.
    let mut tracks = tracks_of(&film);
    let mut added = tracks
        .iter()
        .find(|t| t.kind == TrackKind::Subtitles)
        .unwrap()
        .clone();
    added.id = 1000;
    added.external = Some(muxo_core::mkvmerge::ExternalSource {
        path: copy.to_string_lossy().into_owned(),
        file_name: "copy.srt".to_owned(),
        source_id: 0,
        charset: None,
        missing: false,
    });
    tracks.push(added);
    let own = tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Subtitles && t.external.is_none())
        .count();
    let german = tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Audio)
        .nth(1)
        .unwrap()
        .id;

    let subtitle = preview::SubtitleChoice::External {
        path: copy.clone(),
        sid: own + 1,
    };
    let mut args = preview::mpv_args_paused_at(&film, &subtitle, None, 1.0, 1000, &ipc);
    args.insert(0, "--ao=null".into());
    args.insert(0, "--vo=null".into());
    args.insert(0, "--no-config".into());
    let _child = Started(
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
    let property = |name: &str| {
        platform::mpv_command(&ipc, &[json!("get_property"), json!(name)])
            .ok()
            .flatten()
    };
    wait_for("the copy's text", &|| {
        property("sub-text") == Some(json!("Copy"))
    });

    // No mpv may start: the program does not exist, so starting one would fail.
    let no_mpv = PathBuf::from("no-mpv-must-start");
    let mut shown = preview::Shown {
        video: film.clone(),
        track_id: 1000,
        audio_id: None,
        subtitle: None,
        embed: None,
        audio_sync: false,
    };

    // The preview, in the same window.
    shown = preview::play_at(
        &no_mpv,
        &request(&film, &tracks, Some(&preview_file), None),
        &ipc,
        Some(&shown),
    )
    .unwrap();
    wait_for("the preview's text", &|| {
        property("sub-text") == Some(json!("Preview"))
    });

    // Back to the copy, changed on disk meanwhile (an "Apply"): shown as it is now.
    std::fs::write(&copy, line("Copy, applied")).unwrap();
    shown = preview::play_at(
        &no_mpv,
        &request(&film, &tracks, None, None),
        &ipc,
        Some(&shown),
    )
    .unwrap();
    wait_for("the changed copy", &|| {
        property("sub-text") == Some(json!("Copy, applied"))
    });

    // Another audio track: the second of the film, still the same window.
    shown = preview::play_at(
        &no_mpv,
        &request(&film, &tracks, None, Some(german)),
        &ipc,
        Some(&shown),
    )
    .unwrap();
    wait_for("the German audio", &|| property("aid") == Some(json!(2)));
    assert_eq!(shown.audio_id, Some(german));
    assert_eq!(property("pause"), Some(json!(true)));

    // Into Muxo's window instead (D109): that is chosen at the start (`--wid`), so mpv starts
    // anew, which fails here, as there is no such mpv program.
    let embedded = preview::PlayAt {
        window: preview::MpvWindow {
            embed: Some(1),
            ..preview::MpvWindow::default()
        },
        ..request(&film, &tracks, None, Some(german))
    };
    assert!(
        preview::play_at(&no_mpv, &embedded, &ipc, Some(&shown)).is_err(),
        "an mpv in a window of its own was reused for the editor"
    );

    let _ = platform::mpv_command(&ipc, &[json!("quit")]);
    let _ = std::fs::remove_dir_all(&temp);
}

/// "Keep mpv on top" (D107): an mpv Muxo starts with it stays above other windows, and switching
/// the setting switches the running window without a new start.
#[test]
fn the_controlled_mpv_starts_on_top_and_switches_in_its_window() {
    let mpv = platform::find_tool(&tools::MPV, &[repo_root()]).unwrap_or_else(|e| {
        panic!("{e} This test needs mpv: put it into tools/mpv/ or set MUXO_MPV.")
    });
    let temp = std::env::temp_dir();
    let ipc = platform::mpv_ipc_path(
        &format!("muxo-test-mpv-ontop-{}", std::process::id()),
        &temp,
    );
    let film = repo_root().join("tests/fixtures/movies/test-subtitle-types.mkv");
    let subtitle = preview::SubtitleChoice::Embedded { sid: 1 };
    let window = preview::MpvWindow {
        on_top: true,
        ..preview::MpvWindow::default()
    };
    let mut args = preview::placed(
        preview::mpv_args_paused_at(&film, &subtitle, None, 1.0, 0, &ipc),
        window,
    );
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
    let on_top = || {
        platform::mpv_command(&ipc, &[json!("get_property"), json!("ontop")])
            .ok()
            .flatten()
    };
    let deadline = Instant::now() + Duration::from_secs(10);
    while on_top().is_none() {
        assert!(Instant::now() < deadline, "mpv never answered");
        std::thread::sleep(Duration::from_millis(50));
    }
    // "--ontop" came before the end of the options, so mpv took it as one.
    assert_eq!(on_top(), Some(json!(true)));

    assert!(preview::set_on_top(&ipc, false).unwrap());
    assert_eq!(on_top(), Some(json!(false)));
    assert!(preview::set_on_top(&ipc, true).unwrap());
    assert_eq!(on_top(), Some(json!(true)));

    let _ = platform::mpv_command(&ipc, &[json!("quit")]);
    let deadline = Instant::now() + Duration::from_secs(5);
    while child.0.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "mpv did not quit");
        std::thread::sleep(Duration::from_millis(50));
    }
    // Nobody listens any more: the setting only counts for the next start.
    assert!(!preview::set_on_top(&ipc, false).unwrap());
}
