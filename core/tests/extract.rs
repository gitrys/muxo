//! Saving a subtitle track as SRT (D65), also without HI and added as a track (D66), on copies of
//! the real fixtures. Needs mkvmerge, ffmpeg and ffprobe, like the other fixture tests.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::db::Db;
use muxo_core::external::{self, SubtitleStore};
use muxo_core::extract::{self, ExtractKind, ExtractMode, ExtractParams, ExtractTools};
use muxo_core::jobs::{Job, JobKind, JobManager, JobOutcome, JobState};
use muxo_core::library::{self, FileStatus, Library, LibrarySnapshot};
use muxo_core::mkvmerge::{ExternalSource, Track, TrackKind};
use muxo_core::subtitles::hi::HiRules;
use muxo_core::tools::ToolLocator;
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

/// Exported as SRT to the place the save dialog offers: next to the video, a free name (D96).
fn save(video: &Path, tracks: &[Track], id: u32) -> Result<PathBuf, AppError> {
    let track = tracks.iter().find(|t| t.id == id).unwrap();
    let target = extract::export_path(video, track, false)?;
    extract::extract(&tools(), video, tracks, id, &target, None, None)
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

/// The place the save dialog offers, for a video on a server that does not answer (D114): within
/// seconds, not after the system gave up. 192.0.2.1 is a test address nobody answers.
#[cfg(windows)]
#[test]
fn the_export_place_of_a_video_on_a_server_that_does_not_answer_is_refused_at_once() {
    let dir = TempDir::new("extract-unreachable");
    let (video, tracks) = copy_of(&dir.0, "movies/test-subtitle-types.mkv");
    let track = first(&tracks, "SubRip/SRT");
    let far = Path::new(r"\\192.0.2.1\films\Film.mkv");

    let start = Instant::now();
    let result = extract::reachable_export_path(far, &track, false, None);
    let took = start.elapsed();
    assert!(took < Duration::from_secs(4), "it waited {took:?}");
    assert!(
        matches!(&result, Err(AppError::Io(m)) if m.contains("does not answer")),
        "{result:?}"
    );
    // Next to a video that is there: the same place as before.
    assert_eq!(
        extract::reachable_export_path(&video, &track, false, None).unwrap(),
        extract::export_path(&video, &track, false).unwrap()
    );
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
        &dir.0.join("cancelled.srt"),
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
        extract::free_path(&dir.0, "a.ID7.de.srt").unwrap(),
        dir.0.join("a.ID7.de.srt")
    );
    fs::write(dir.0.join("a.ID7.de.srt"), "x").unwrap();
    fs::write(dir.0.join("a.ID7.de.2.srt"), "x").unwrap();
    assert_eq!(
        extract::free_path(&dir.0, "a.ID7.de.srt").unwrap(),
        dir.0.join("a.ID7.de.3.srt")
    );
}

/// A name that cannot be checked is not free (DS B8): `exists()` said "not there" for any error,
/// and whatever wrote there next could replace what is there.
#[test]
fn a_name_that_cannot_be_checked_is_neither_offered_nor_taken() {
    let unreadable = PathBuf::from(format!("films{}out", char::from(0)));
    for refused in [
        extract::free_path(&unreadable, "Film.ID3.de.srt"),
        extract::reserve_free_path(&unreadable, "Film.ID3.de.srt"),
    ] {
        assert!(
            matches!(&refused, Err(AppError::Io(m)) if m.contains("could not check whether")),
            "{refused:?}"
        );
    }
}

/// A free name is taken at once with an empty file; a file there stays as it is (DS B8).
#[test]
fn a_reserved_name_skips_a_taken_one_and_is_held_by_an_empty_file() {
    let dir = TempDir::new("extract-reserve");
    let taken = dir.0.join("Film.de.ass");
    fs::write(&taken, "the user's").unwrap();

    let reserved = extract::reserve_free_path(&dir.0, "Film.de.ass").unwrap();
    assert_eq!(reserved, dir.0.join("Film.de.2.ass"));
    assert_eq!(fs::read(&reserved).unwrap(), b"");
    assert_eq!(fs::read_to_string(&taken).unwrap(), "the user's");
    // Held: the next one goes past it.
    assert_eq!(
        extract::reserve_free_path(&dir.0, "Film.de.ass").unwrap(),
        dir.0.join("Film.de.3.ass")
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
        &extract::export_path(&video, &track, true).unwrap(),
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
fn an_export_goes_exactly_to_the_chosen_place_and_replaces_a_file_there() {
    let dir = TempDir::new("extract-target");
    let (video, tracks) = copy_of(&dir.0, "movies/test-subtitle-types.mkv");
    let track = first(&tracks, "SubRip/SRT");
    let chosen = dir.0.join("chosen");
    fs::create_dir_all(&chosen).unwrap();
    let target = chosen.join("My name.srt");
    // The save dialog asked before replacing a file that is there.
    fs::write(&target, "old").unwrap();
    let target = extract::checked_target(&target, "srt").unwrap();
    let saved = extract::extract(&tools(), &video, &tracks, track.id, &target, None, None).unwrap();
    assert_eq!(saved, target);
    assert_eq!(Some(cues(&saved) as u32), track.cues);
    assert_eq!(
        others(&dir.0, &video),
        ["chosen/My name.srt"],
        "nothing else, no temporary file, nothing next to the video"
    );

    // Places that are none are refused before a job starts.
    let refused = |path: &Path, extension: &str| extract::checked_target(path, extension).is_err();
    assert!(refused(Path::new("relative.srt"), "srt"), "not a full path");
    assert!(refused(&chosen.join("x.ass"), "srt"), "another extension");
    assert!(
        refused(&dir.0.join("missing").join("x.srt"), "srt"),
        "no such folder"
    );
    let folder_named_srt = dir.0.join("folder.srt");
    fs::create_dir_all(&folder_named_srt).unwrap();
    assert!(refused(&folder_named_srt, "srt"), "a folder");
    assert!(
        !refused(&chosen.join("x.SRT"), "srt"),
        "any case of the extension"
    );
}

#[test]
fn a_subtitle_without_hi_added_as_a_track_is_no_hi_track() {
    // What the job does for "Add as track without HI": write it, then add as "Add subtitle…" does.
    let dir = TempDir::new("extract-add");
    let (video, tracks) = copy_of(&dir.0, "edge/real-world-titles.mkv");
    let track = sdh(&tracks);
    let saved = extract::extract(
        &tools(),
        &video,
        &tracks,
        track.id,
        &extract::export_path(&video, &track, true).unwrap(),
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

/// Runs one `subtitle-extract` job on `video` (listed and analysed) and returns it once it ended;
/// an export goes to `target`.
fn run_job(
    dir: &Path,
    video: &Path,
    track_id: u32,
    mode: ExtractMode,
    target: Option<&Path>,
) -> Job {
    let db = Arc::new(Db::open_in(&dir.join("data")).unwrap());
    let (library, _) = Library::load(Arc::clone(&db)).unwrap();
    let library = Arc::new(Mutex::new(library));
    let added = library::lock(&library).add_pending(vec![video.to_path_buf()]);
    let store = dir.join("data/subtitles");
    analysis::analyze_with_subtitles(
        &library,
        &added.to_analyze,
        &AnalysisTools {
            mkvmerge: Ok(tool(&muxo_core::mkvmerge::TOOL)),
            ffprobe: Some(tool(&tools::FFPROBE)),
        },
        Some(&SubtitleStore::new(store.clone(), true)),
        1,
        &AtomicBool::new(false),
        |_, _, _| {},
    );
    assert!(matches!(
        library::lock(&library)
            .file(&video.to_string_lossy())
            .unwrap()
            .status,
        FileStatus::Ready { .. }
    ));
    let notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync> = Arc::new(|_| {});
    let kinds: Vec<Arc<dyn JobKind>> = vec![Arc::new(ExtractKind::new(
        Arc::clone(&library),
        Arc::new(ToolLocator::new(vec![repo_root()])),
        Some(store),
        Some(dir.join("data/temp")),
        notify,
    ))];
    let (sender, snapshots) = mpsc::channel();
    let jobs = JobManager::start(db, kinds, move |snapshot| {
        let _ = sender.send(snapshot);
    })
    .unwrap();
    let params = ExtractParams {
        path: video.to_string_lossy().into_owned(),
        track_id,
        mode,
        target: target.map(|t| t.to_string_lossy().into_owned()),
        rules: HiRules::default(),
    };
    let id = jobs
        .enqueue(extract::JOB_KIND, "Save", Some(&params.path), &params)
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(120);
    let job = loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let snapshot = snapshots
            .recv_timeout(left)
            .unwrap_or_else(|_| panic!("job {id} did not end"));
        if let Some(job) = snapshot.jobs.into_iter().find(|j| j.id == id)
            && !matches!(job.state, JobState::Queued | JobState::Running)
        {
            break job;
        }
    };
    jobs.shutdown();
    job
}

/// The job tells the saved file and whether it was added as a track as a field (D82), so the
/// window reads neither its title nor its message for it.
#[test]
fn the_job_reports_what_it_saved() {
    let dir = TempDir::new("extract-job-saved");
    let (video, tracks) = copy_of(&dir.0, "edge/real-world-titles.mkv");
    let target = dir.0.join("export.srt");
    let job = run_job(
        &dir.0,
        &video,
        first(&tracks, "SubRip/SRT").id,
        ExtractMode::Srt,
        Some(&target),
    );
    assert_eq!(job.state, JobState::Succeeded, "{job:?}");
    let Some(JobOutcome::SubtitleSaved { path, added }) = job.outcome else {
        panic!("no outcome: {job:?}");
    };
    assert!(!added);
    assert_eq!(Path::new(&path), target);
    assert!(target.is_file(), "{path}");
    assert_eq!(job.message.as_deref(), Some(path.as_str()));

    // An export without a place (a job of an older Muxo) asks to export again.
    let dir = TempDir::new("extract-job-no-target");
    let (video, tracks) = copy_of(&dir.0, "edge/real-world-titles.mkv");
    let job = run_job(
        &dir.0,
        &video,
        first(&tracks, "SubRip/SRT").id,
        ExtractMode::Srt,
        None,
    );
    assert_eq!(job.state, JobState::Failed, "{job:?}");
    assert!(
        job.error
            .as_deref()
            .unwrap_or_default()
            .contains("Export it again"),
        "{job:?}"
    );

    // Added as a track, only Muxo's copy stays (D96): no file next to the video, and the work
    // folder is gone.
    let dir = TempDir::new("extract-job-added");
    let (video, tracks) = copy_of(&dir.0, "edge/real-world-titles.mkv");
    let job = run_job(&dir.0, &video, sdh(&tracks).id, ExtractMode::AddNoHi, None);
    assert_eq!(job.state, JobState::Succeeded, "{job:?}");
    let Some(JobOutcome::SubtitleSaved { path, added }) = job.outcome else {
        panic!("no outcome: {job:?}");
    };
    assert!(added);
    assert!(path.ends_with(".no-hi.srt"), "{path}");
    let beside: Vec<String> = others(&dir.0, &video)
        .into_iter()
        .filter(|name| !name.starts_with("data/"))
        .collect();
    assert!(beside.is_empty(), "nothing next to the video: {beside:?}");
    let work = dir.0.join("data/temp/subtitle-extract");
    assert!(
        !work.exists() || fs::read_dir(&work).unwrap().next().is_none(),
        "the work folder is gone"
    );
    // Muxo's copy, and next to it the subtitle as added for "Restore original" (D103).
    let mut copies = others(&dir.0.join("data/subtitles"), &video);
    copies.sort();
    assert_eq!(copies.len(), 2, "Muxo's copy and what it keeps: {copies:?}");
    assert_eq!(
        copies[1],
        format!("{}.muxo-original", copies[0]),
        "{copies:?}"
    );
}

/// Cleaning up after an export interrupted on a server that is off does not hold up Muxo's start
/// (D161 addendum): a test address nobody answers (TEST-NET-1), where Windows waits about 40 s.
#[cfg(windows)]
#[test]
fn cleaning_up_after_an_export_on_a_server_that_is_off_does_not_wait() {
    let kind = ExtractKind::new(
        Arc::new(Mutex::new(Library::in_memory())),
        Arc::default(),
        None,
        None,
        Arc::new(|_| {}),
    );
    let params = ExtractParams {
        path: r"C:\media\Film.mkv".to_owned(),
        track_id: 2,
        mode: ExtractMode::Srt,
        target: Some(r"\\192.0.2.1\films\Film.en.srt".to_owned()),
        rules: HiRules::default(),
    };
    let started = Instant::now();
    kind.recover(&serde_json::to_value(&params).unwrap())
        .unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "it waited {:?}",
        started.elapsed()
    );
}
