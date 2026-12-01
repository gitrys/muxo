//! Playing a file with a subtitle track in mpv (D64): which subtitle mpv gets and how it is
//! started, on the analysed tracks of a real fixture. Needs mkvmerge, not mpv: starting mpv opens
//! a window, so that part is checked by hand (docs/e2e-pending.md).

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use muxo_core::AppError;
use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::mkvmerge::{ExternalSource, Track, TrackKind};
use muxo_core::platform;
use muxo_core::preview::{self, SubtitleChoice};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fixture(relative: &str) -> PathBuf {
    repo_root().join("tests").join("fixtures").join(relative)
}

fn tracks_of(relative: &str) -> Vec<Track> {
    let mkvmerge = platform::find_tool(&muxo_core::mkvmerge::TOOL, &[repo_root()])
        .unwrap_or_else(|e| panic!("{e} These tests need mkvmerge, see tests/fixtures/README.md."));
    let tools = AnalysisTools {
        mkvmerge: Ok(mkvmerge),
        ffprobe: None,
    };
    analysis::analyze_file(&tools, &fixture(relative), None).unwrap()
}

/// The fixture's tracks with an added subtitle file (D34) behind them, as the library lists them.
fn with_added(mut tracks: Vec<Track>, copy: &Path, missing: bool) -> Vec<Track> {
    let mut added = tracks
        .iter()
        .find(|t| t.kind == TrackKind::Subtitles)
        .unwrap()
        .clone();
    added.id = 1000;
    added.external = Some(ExternalSource {
        path: copy.to_string_lossy().into_owned(),
        file_name: "Film.de.srt".to_owned(),
        source_id: 0,
        charset: None,
        missing,
    });
    tracks.push(added);
    tracks
}

#[test]
fn each_subtitle_track_gets_its_place_among_the_subtitles() {
    // As mpv lists them (checked with mpv 0.42): --sid counts the subtitle tracks from 1 in file
    // order, whatever the audio and video tracks before them.
    let tracks = tracks_of("movies/test-subtitle-types.mkv");
    let subtitles: Vec<u32> = tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Subtitles)
        .map(|t| t.id)
        .collect();
    assert!(
        subtitles.len() > 2,
        "the fixture has several subtitle tracks"
    );
    assert!(subtitles[0] > 0, "and other tracks before them");
    for (place, id) in subtitles.iter().enumerate() {
        assert_eq!(
            preview::subtitle_choice(&tracks, *id).unwrap(),
            SubtitleChoice::Embedded { sid: place + 1 }
        );
    }
    let audio = tracks.iter().find(|t| t.kind == TrackKind::Audio).unwrap();
    assert!(matches!(
        preview::subtitle_choice(&tracks, audio.id),
        Err(AppError::InvalidInput(_))
    ));
    assert!(matches!(
        preview::subtitle_choice(&tracks, 999),
        Err(AppError::InvalidState(_))
    ));
}

#[test]
fn an_added_subtitle_is_given_as_file_after_the_own_ones() {
    let tracks = tracks_of("movies/test-subtitle-types.mkv");
    let own = tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Subtitles)
        .count();
    let copy = fixture("subs/de/forced.srt");
    let added = with_added(tracks.clone(), &copy, false);
    assert_eq!(
        preview::subtitle_choice(&added, 1000).unwrap(),
        SubtitleChoice::External {
            path: copy.clone(),
            sid: own + 1
        }
    );
    // A copy that is gone cannot be played.
    let gone = with_added(tracks, &copy, true);
    assert!(matches!(
        preview::subtitle_choice(&gone, 1000),
        Err(AppError::InvalidState(_))
    ));
}

#[test]
fn mpv_gets_its_window_the_subtitle_the_speed_and_the_file_last() {
    let video = fixture("movies/test-subtitle-types.mkv");
    let args = preview::mpv_args(&video, &SubtitleChoice::Embedded { sid: 3 }, None, 1.0);
    let expected: Vec<OsString> = [
        "--force-window=immediate",
        "--keep-open=yes",
        "--geometry=960x540",
        "--sid=3",
        "--",
    ]
    .iter()
    .map(OsString::from)
    .chain([video.clone().into_os_string()])
    .collect();
    assert_eq!(args, expected, "normal speed is not passed");

    let copy = fixture("subs/de/forced.srt");
    let args = preview::mpv_args(
        &video,
        &SubtitleChoice::External {
            path: copy.clone(),
            sid: 11,
        },
        None,
        1.5,
    );
    let mut sub_file = OsString::from("--sub-file=");
    sub_file.push(copy.as_os_str());
    assert!(args.contains(&OsString::from("--speed=1.5")));
    assert!(args.contains(&sub_file));
    assert!(args.contains(&OsString::from("--sid=11")));
    assert_eq!(args[args.len() - 2], OsString::from("--"));
    assert_eq!(args.last(), Some(&video.into_os_string()));
}

/// The cue list's mpv (D75): it starts at the cue and listens on Muxo's channel; the file stays last.
#[test]
fn the_controlled_mpv_starts_at_the_cue_and_listens() {
    let video = fixture("movies/test-subtitle-types.mkv");
    let ipc = PathBuf::from("muxo-mpv-test");
    let args = preview::mpv_args_at(
        &video,
        &SubtitleChoice::Embedded { sid: 2 },
        None,
        1.0,
        83_250,
        &ipc,
    );
    let mut server = OsString::from("--input-ipc-server=");
    server.push(ipc.as_os_str());
    assert!(args.contains(&OsString::from("--sid=2")));
    let n = args.len();
    assert_eq!(args[n - 4], OsString::from("--start=83.25"));
    assert_eq!(args[n - 3], server);
    assert_eq!(args[n - 2], OsString::from("--"));
    assert_eq!(args[n - 1], video.into_os_string());
}

#[test]
fn the_chosen_audio_track_gets_its_place_among_the_audio_tracks() {
    // As mpv lists them: --aid counts the audio tracks from 1 in file order (D100). The fixture
    // has English, German and French audio; the German one is the second.
    let tracks = tracks_of("movies/test-en-movie.mkv");
    let audio: Vec<&Track> = tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Audio)
        .collect();
    assert_eq!(
        audio
            .iter()
            .map(|t| t.language.as_deref())
            .collect::<Vec<_>>(),
        [Some("eng"), Some("ger"), Some("fre")]
    );
    assert!(audio[0].id > 0, "the video track comes before them");
    for (place, track) in audio.iter().enumerate() {
        assert_eq!(preview::audio_choice(&tracks, track.id).unwrap(), place + 1);
    }
    let subtitle = tracks
        .iter()
        .find(|t| t.kind == TrackKind::Subtitles)
        .unwrap();
    assert!(matches!(
        preview::audio_choice(&tracks, subtitle.id),
        Err(AppError::InvalidInput(_))
    ));
    assert!(matches!(
        preview::audio_choice(&tracks, 999),
        Err(AppError::InvalidState(_))
    ));

    // mpv gets it before the file; without a choice it picks the file's default itself.
    let video = fixture("movies/test-en-movie.mkv");
    let subtitle = SubtitleChoice::Embedded { sid: 1 };
    let args = preview::mpv_args(&video, &subtitle, Some(2), 1.0);
    assert!(args.contains(&OsString::from("--aid=2")));
    assert_eq!(args[args.len() - 2], OsString::from("--"));
    let args = preview::mpv_args(&video, &subtitle, None, 1.0);
    assert!(
        !args
            .iter()
            .any(|a| a.to_string_lossy().starts_with("--aid"))
    );
    let ipc = PathBuf::from("muxo-mpv-test");
    let args = preview::mpv_args_at(&video, &subtitle, Some(3), 1.0, 0, &ipc);
    assert!(args.contains(&OsString::from("--aid=3")));

    // A wrong audio track starts nothing.
    let no_mpv = repo_root().join("no-such-mpv");
    let subtitle = tracks
        .iter()
        .find(|t| t.kind == TrackKind::Subtitles)
        .unwrap()
        .id;
    assert!(matches!(
        preview::play(
            &no_mpv,
            &video,
            &tracks,
            subtitle,
            Some(subtitle),
            1.0,
            preview::MpvWindow::default()
        ),
        Err(AppError::InvalidInput(_))
    ));
}

#[test]
fn the_speed_stays_within_its_bounds() {
    assert_eq!(preview::checked_speed(0.25).unwrap(), 0.25);
    assert_eq!(preview::checked_speed(4.0).unwrap(), 4.0);
    for wrong in [0.0, 0.2, 4.5, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            preview::checked_speed(wrong),
            Err(AppError::InvalidInput(_))
        ));
    }
}

#[test]
fn nothing_starts_for_a_missing_file_or_a_wrong_track() {
    let tracks = tracks_of("movies/test-subtitle-types.mkv");
    let subtitle = tracks
        .iter()
        .find(|t| t.kind == TrackKind::Subtitles)
        .unwrap()
        .id;
    // The program is never reached: the checks come first.
    let no_mpv = repo_root().join("no-such-mpv");
    assert!(matches!(
        preview::play(
            &no_mpv,
            &fixture("movies/gone.mkv"),
            &tracks,
            subtitle,
            None,
            1.0,
            preview::MpvWindow::default()
        ),
        Err(AppError::Io(_))
    ));
    let video = fixture("movies/test-subtitle-types.mkv");
    let audio = tracks
        .iter()
        .find(|t| t.kind == TrackKind::Audio)
        .unwrap()
        .id;
    assert!(matches!(
        preview::play(
            &no_mpv,
            &video,
            &tracks,
            audio,
            None,
            1.0,
            preview::MpvWindow::default()
        ),
        Err(AppError::InvalidInput(_))
    ));
    let added = with_added(tracks.clone(), &repo_root().join("gone.srt"), false);
    assert!(matches!(
        preview::play(
            &no_mpv,
            &video,
            &added,
            1000,
            None,
            1.0,
            preview::MpvWindow::default()
        ),
        Err(AppError::InvalidState(_))
    ));
    assert!(matches!(
        preview::play(
            &no_mpv,
            &video,
            &tracks,
            subtitle,
            None,
            9.0,
            preview::MpvWindow::default()
        ),
        Err(AppError::InvalidInput(_))
    ));
    // A program that cannot be started is reported, not ignored.
    assert!(matches!(
        preview::play(
            &no_mpv,
            &video,
            &tracks,
            subtitle,
            None,
            1.0,
            preview::MpvWindow::default()
        ),
        Err(AppError::ToolFailed(_))
    ));
}
