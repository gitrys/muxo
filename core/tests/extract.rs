//! Saving a subtitle track as SRT (D65), also without HI and added as a track (D66), on copies of
//! the real fixtures. Needs mkvmerge, ffmpeg and ffprobe, like the other fixture tests.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::external;
use muxo_core::extract::{self, ExtractTools};
use muxo_core::mkvmerge::{ExternalSource, Track, TrackKind};
use muxo_core::settings::SubtitleFolder;
use muxo_core::subtitles::hi::HiRules;
use muxo_core::{AppError, platform, tools};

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

fn tool(tool: &platform::Tool) -> PathBuf {
    platform::find_tool(tool, &[repo_root()])
        .unwrap_or_else(|e| panic!("{e} These tests need it, see tests/fixtures/README.md."))
}

fn tools() -> ExtractTools {
    ExtractTools {
        ffmpeg: tool(&tools::FFMPEG),
        ffprobe: tool(&tools::FFPROBE),
    }
}

/// A copy of the fixture in `dir`, so the SRT lands there, with its tracks and cue counts.
fn copy_of(dir: &Path, relative: &str) -> (PathBuf, Vec<Track>) {
    let video = dir.join(Path::new(relative).file_name().unwrap());
    fs::copy(repo_root().join("tests/fixtures").join(relative), &video).unwrap();
    let tools = AnalysisTools {
        mkvmerge: Ok(tool(&muxo_core::mkvmerge::TOOL)),
        ffprobe: Some(tool(&tools::FFPROBE)),
    };
    let tracks = analysis::analyze_file(&tools, &video, None).unwrap();
    (video, tracks)
}

/// Saved next to the video, as SRT.
fn save(video: &Path, tracks: &[Track], id: u32) -> Result<PathBuf, AppError> {
    extract::extract(
        &tools(),
        video,
        tracks,
        id,
        video.parent().unwrap(),
        None,
        None,
    )
}

fn cues(srt: &Path) -> usize {
    fs::read_to_string(srt).unwrap().matches(" --> ").count()
}

fn first(tracks: &[Track], codec: &str) -> Track {
    tracks
        .iter()
        .find(|t| t.kind == TrackKind::Subtitles && t.codec == codec)
        .unwrap()
        .clone()
}

/// The files in `dir` other than the video, also in subfolders, by their path in `dir`.
fn others(dir: &Path, video: &Path) -> Vec<String> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path == video {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            names.extend(
                others(&path, video)
                    .into_iter()
                    .map(|n| format!("{name}/{n}")),
            );
        } else {
            names.push(name);
        }
    }
    names.sort();
    names
}

#[test]
fn an_srt_track_is_saved_next_to_the_video_with_all_its_cues() {
    let dir = TempDir::new("extract-srt");
    let (video, tracks) = copy_of(&dir.0, "movies/test-subtitle-types.mkv");
    let track = first(&tracks, "SubRip/SRT");
    let saved = save(&video, &tracks, track.id).unwrap();
    let language = track
        .language_ietf
        .clone()
        .or(track.language.clone())
        .unwrap();
    assert_eq!(
        saved,
        dir.0
            .join(format!("test-subtitle-types.ID{}.{language}.srt", track.id))
    );
    assert_eq!(
        Some(cues(&saved) as u32),
        track.cues,
        "every cue of the track"
    );
    assert_eq!(others(&dir.0, &video).len(), 1, "no temporary file left");

    // Saved again: a new name, the first file stays as it was.
    let before = fs::read(&saved).unwrap();
    let again = save(&video, &tracks, track.id).unwrap();
    assert_eq!(
        again,
        dir.0.join(format!(
            "test-subtitle-types.ID{}.{language}.2.srt",
            track.id
        ))
    );
    assert_eq!(fs::read(&saved).unwrap(), before);
}

#[test]
fn an_ass_track_becomes_srt() {
    let dir = TempDir::new("extract-ass");
    let (video, tracks) = copy_of(&dir.0, "movies/test-formats.mkv");
    let track = first(&tracks, "SubStationAlpha");
    let saved = save(&video, &tracks, track.id).unwrap();
    let text = fs::read_to_string(&saved).unwrap();
    assert!(text.contains(" --> "), "{text}");
    assert!(!text.contains("Dialogue:"), "SRT, not ASS: {text}");
    assert!(cues(&saved) > 0);
}

#[test]
fn a_cancelled_save_leaves_nothing() {
    let dir = TempDir::new("extract-cancel");
    let (video, tracks) = copy_of(&dir.0, "movies/test-subtitle-types.mkv");
    let track = first(&tracks, "SubRip/SRT");
    let cancelled = AtomicBool::new(true);
    let result = extract::extract(
        &tools(),
        &video,
        &tracks,
        track.id,
        &dir.0,
        None,
        Some(&cancelled),
    );
    assert!(matches!(result, Err(AppError::Cancelled(_))), "{result:?}");
    assert!(
        others(&dir.0, &video).is_empty(),
        "{:?}",
        others(&dir.0, &video)
    );
}

#[test]
fn only_own_text_subtitles_can_be_saved() {
    let dir = TempDir::new("extract-refused");
    let (video, mut tracks) = copy_of(&dir.0, "movies/test-subtitle-types.mkv");
    let audio = tracks
        .iter()
        .find(|t| t.kind == TrackKind::Audio)
        .unwrap()
        .id;
    assert!(matches!(
        save(&video, &tracks, audio),
        Err(AppError::InvalidInput(_))
    ));
    // An image subtitle (no fixture has one: the codec name decides, D65).
    let mut image = first(&tracks, "SubRip/SRT");
    image.id = 900;
    image.codec = "HDMV PGS".to_owned();
    let mut added = image.clone();
    added.id = 1000;
    added.codec = "SubRip/SRT".to_owned();
    added.external = Some(ExternalSource {
        path: "copy.srt".to_owned(),
        file_name: "Film.de.srt".to_owned(),
        source_id: 0,
        charset: None,
        missing: false,
    });
    tracks.extend([image, added]);
    let refused = save(&video, &tracks, 900);
    assert!(
        matches!(&refused, Err(AppError::InvalidInput(m)) if m.contains("image subtitle")),
        "{refused:?}"
    );
    assert!(matches!(
        save(&video, &tracks, 1000),
        Err(AppError::InvalidInput(_))
    ));
    assert!(matches!(
        save(&dir.0.join("gone.mkv"), &tracks, 3),
        Err(AppError::Io(_))
    ));
    assert!(others(&dir.0, &video).is_empty());
}

#[test]
fn the_name_takes_the_language_and_never_an_existing_file() {
    let dir = TempDir::new("extract-name");
    let (_, tracks) = copy_of(&dir.0, "movies/test-subtitle-types.mkv");
    let mut track = first(&tracks, "SubRip/SRT");
    track.id = 7;
    track.language = Some("ger".to_owned());
    track.language_ietf = Some("de-AT".to_owned());
    let video = Path::new("D:/Films/Film (2020).mkv");
    assert_eq!(
        extract::srt_name(video, &track, false),
        "Film (2020).ID7.de-AT.srt"
    );
    assert_eq!(
        extract::srt_name(video, &track, true),
        "Film (2020).ID7.de-AT.no-hi.srt"
    );
    track.language_ietf = None;
    assert_eq!(
        extract::srt_name(video, &track, false),
        "Film (2020).ID7.ger.srt"
    );
    track.language = None;
    assert_eq!(
        extract::srt_name(video, &track, false),
        "Film (2020).ID7.und.srt"
    );

    assert_eq!(
        extract::free_path(&dir.0, "a.ID7.de.srt"),
        dir.0.join("a.ID7.de.srt")
    );
    fs::write(dir.0.join("a.ID7.de.srt"), "x").unwrap();
    fs::write(dir.0.join("a.ID7.de.2.srt"), "x").unwrap();
    assert_eq!(
        extract::free_path(&dir.0, "a.ID7.de.srt"),
        dir.0.join("a.ID7.de.3.srt")
    );
}

/// The SDH track of the real-world fixture: "[door creaks] SDH line", hearing impaired.
fn sdh(tracks: &[Track]) -> Track {
    tracks
        .iter()
        .find(|t| t.kind == TrackKind::Subtitles && t.flags.hearing_impaired)
        .unwrap()
        .clone()
}

#[test]
fn without_hi_the_sounds_go_and_the_name_says_so() {
    let dir = TempDir::new("extract-no-hi");
    let (video, tracks) = copy_of(&dir.0, "edge/real-world-titles.mkv");
    let track = sdh(&tracks);
    let saved = extract::extract(
        &tools(),
        &video,
        &tracks,
        track.id,
        &dir.0,
        Some(&HiRules::default()),
        None,
    )
    .unwrap();
    assert!(
        saved
            .file_name()
            .unwrap()
            .to_string_lossy()
            .ends_with(".no-hi.srt"),
        "{saved:?}"
    );
    let text = fs::read_to_string(&saved).unwrap();
    assert!(
        text.contains("SDH line") && !text.contains("[door creaks]"),
        "{text}"
    );
    assert_eq!(others(&dir.0, &video).len(), 1, "no temporary file left");
}

#[test]
fn the_subfolder_is_made_when_chosen() {
    let dir = TempDir::new("extract-subfolder");
    let (video, tracks) = copy_of(&dir.0, "movies/test-subtitle-types.mkv");
    let track = first(&tracks, "SubRip/SRT");
    let folder = SubtitleFolder::Subfolder.for_video(&video).unwrap();
    assert_eq!(folder, dir.0.join("_subtitles"));
    assert_eq!(
        SubtitleFolder::NextToVideo.for_video(&video).unwrap(),
        dir.0
    );
    let saved = extract::extract(&tools(), &video, &tracks, track.id, &folder, None, None).unwrap();
    assert_eq!(saved.parent(), Some(folder.as_path()));
    assert_eq!(
        others(&dir.0, &video).len(),
        1,
        "{:?}",
        others(&dir.0, &video)
    );
}

#[test]
fn a_subtitle_without_hi_added_as_a_track_is_no_hi_track() {
    // What the job does for "Add as track without HI": save, then add as "Add subtitle…" does.
    let dir = TempDir::new("extract-add");
    let (video, tracks) = copy_of(&dir.0, "edge/real-world-titles.mkv");
    let track = sdh(&tracks);
    let saved = extract::extract(
        &tools(),
        &video,
        &tracks,
        track.id,
        &dir.0,
        Some(&HiRules::default()),
        None,
    )
    .unwrap();
    let store = dir.0.join("store");
    let added = external::import(
        &tool(&muxo_core::mkvmerge::TOOL),
        &store,
        &video,
        &saved,
        1000,
        None,
    )
    .unwrap();
    let added = added.current_track();
    assert_eq!(added.kind, TrackKind::Subtitles);
    assert!(!added.flags.hearing_impaired, "no-hi is no HI track");
    // The language comes from the file name, as an IETF tag (D34).
    assert_eq!(added.language_ietf.as_deref(), Some("en"));
    assert_eq!(track.language_ietf.as_deref(), Some("en"));
}
