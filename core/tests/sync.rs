//! Syncing an added subtitle to the audio (D68) for real: a file whose audio hums exactly during
//! the cues (alass hears that as speech, checked with alass 2.0), a subtitle next to it shifted by
//! 2 s, added as Muxo adds it (D34). Needs mkvmerge, ffmpeg, ffprobe and alass (Tools view › Install alass,
//! or tools/alass/); the tests of ffsubsync and autosubsync (D69) need Muxo's Python with them
//! (Tools view › Install Python (sync engines), or MUXO_PYTHON); those of LAPSE (D121) need LAPSE
//! with its speech model (Tools view › Install LAPSE, or tools/lapse/).

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::db::Db;
use muxo_core::external::SubtitleStore;
use muxo_core::library::{self, FileStatus, Library};
use muxo_core::mkvmerge::Track;
use muxo_core::subtitles::{drift, srt};
use muxo_core::sync::{self, SyncInput};
use muxo_core::tools::{self, ToolLocator};
use muxo_core::{AppError, mkvmerge, platform};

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

fn locator() -> ToolLocator {
    let locator = ToolLocator::new(vec![repo_root()]);
    locator.find(&tools::ALASS).unwrap_or_else(|e| {
        panic!(
            "{e} These tests need alass: install it in the Tools view, or put it into tools/alass/."
        )
    });
    locator.find(&tools::PYTHON).unwrap_or_else(|e| {
        panic!(
            "{e} These tests need Muxo's Python with ffsubsync and autosubsync: install \"Python              (sync engines)\" in the Tools view."
        )
    });
    locator
}

/// Where the 30 cues start, in ms: uneven gaps, so there is one best fit.
fn starts() -> Vec<i64> {
    (0..30).map(|i| 5000 + i * 7000 + (i % 3) * 900).collect()
}

fn ts(ms: i64) -> String {
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3_600_000,
        ms % 3_600_000 / 60_000,
        ms % 60_000 / 1000,
        ms % 1000
    )
}

/// The cues with `shift(i)` added to cue i.
fn subtitle(shift: impl Fn(usize) -> i64) -> String {
    starts()
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let s = s + shift(i);
            format!(
                "{}\n{} --> {}\nLine {} Grüße\n",
                i + 1,
                ts(s),
                ts(s + 2500),
                i + 1
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `media/Film.mkv`: only audio, humming during the cues at [`starts`].
fn film(dir: &Path) -> PathBuf {
    let media = dir.join("media");
    fs::create_dir_all(&media).unwrap();
    let film = media.join("Film.mkv");
    let hum: Vec<String> = starts()
        .iter()
        .map(|s| {
            let s = *s as f64 / 1000.0;
            format!("between(t,{s},{})", s + 2.5)
        })
        .collect();
    let expression = format!(
        "aevalsrc='0.6*sin(2*PI*300*t)*sin(2*PI*5*t)*({})':s=16000:d=215",
        hum.join("+")
    );
    let ffmpeg = platform::find_tool(&tools::FFMPEG, &[repo_root()]).unwrap();
    let out = platform::run(
        &ffmpeg,
        [
            "-nostdin".as_ref(),
            "-v".as_ref(),
            "error".as_ref(),
            "-f".as_ref(),
            "lavfi".as_ref(),
            "-i".as_ref(),
            expression.as_ref(),
            "-c:a".as_ref(),
            "flac".as_ref(),
            film.as_os_str(),
        ],
        std::time::Duration::from_secs(120),
    )
    .unwrap();
    assert_eq!(out.exit_code, Some(0), "{}", out.messages());
    film
}

/// The film analysed with `subtitle` next to it, as Muxo adds it; the library and its tracks.
fn added(dir: &Path, name: &str, subtitle: &[u8]) -> (Mutex<Library>, PathBuf, Vec<Track>) {
    let film = film(dir);
    fs::write(film.with_file_name(name), subtitle).unwrap();
    let store = SubtitleStore::new(dir.join("data/subtitles"), true);
    let (library, _) =
        Library::load(std::sync::Arc::new(Db::open_in(&dir.join("data")).unwrap())).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(vec![film.clone()]);
    analysis::analyze_with_subtitles(
        &library,
        &added.to_analyze,
        &AnalysisTools {
            mkvmerge: platform::find_tool(&mkvmerge::TOOL, &[repo_root()]),
            ffprobe: None,
        },
        Some(&store),
        1,
        &AtomicBool::new(false),
        |_, _| {},
    );
    let tracks = match &library::lock(&library)
        .file(&film.to_string_lossy())
        .unwrap()
        .status
    {
        FileStatus::Ready { tracks, .. } => tracks.clone(),
        other => panic!("not analysed: {other:?}"),
    };
    (library, film, tracks)
}

fn copy_of(tracks: &[Track]) -> (u32, PathBuf, Option<String>) {
    let track = tracks.iter().find(|t| t.external.is_some()).unwrap();
    let external = track.external.as_ref().unwrap();
    (
        track.id,
        PathBuf::from(&external.path),
        external.charset.clone(),
    )
}

fn run(
    film: &Path,
    copy: &Path,
    charset: Option<&str>,
    work: &Path,
    reject: bool,
    cancel: bool,
) -> Result<sync::SyncOutcome, AppError> {
    run_with("alass", film, copy, charset, work, reject, cancel)
}

fn run_with(
    engine: &str,
    film: &Path,
    copy: &Path,
    charset: Option<&str>,
    work: &Path,
    reject: bool,
    cancel: bool,
) -> Result<sync::SyncOutcome, AppError> {
    let engine = sync::engine(engine).unwrap();
    sync::sync(
        engine,
        &sync::resolved_values(engine, None),
        &SyncInput {
            video: film,
            audio_id: 0,
            subtitle: copy,
            charset,
            work_dir: work,
            audio_cache: &work.with_file_name("audio-cache"),
            keep_audio: sync::AudioKeeping::default(),
        },
        &locator(),
        reject,
        Some(&AtomicBool::new(cancel)),
        &|_, _| {},
    )
}

/// A sync with alass that notes what it said, its audio kept in `dir/audio-cache` as `keep` says
/// (D101, D122).
fn run_noted(
    film: &Path,
    copy: &Path,
    dir: &Path,
    keep: sync::AudioKeeping,
) -> (Result<sync::SyncOutcome, AppError>, Vec<String>) {
    let said = Mutex::new(Vec::new());
    let engine = sync::engine("alass").unwrap();
    let result = sync::sync(
        engine,
        &sync::resolved_values(engine, None),
        &SyncInput {
            video: film,
            audio_id: 0,
            subtitle: copy,
            charset: None,
            work_dir: &dir.join("work"),
            audio_cache: &dir.join("audio-cache"),
            keep_audio: keep,
        },
        &locator(),
        false,
        None,
        &|_, message| said.lock().unwrap().push(message.to_owned()),
    );
    (result, said.into_inner().unwrap())
}

/// The files in the audio cache, by name.
fn cached_audio(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir.join("audio-cache"))
        .map(|entries| {
            entries
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// How far each cue of `copy` is from where the audio hums.
fn misses(copy: &Path) -> Vec<i64> {
    srt::parse(&fs::read_to_string(copy).unwrap())
        .iter()
        .zip(starts())
        .map(|(cue, s)| (drift::timestamp_ms(&cue.start).unwrap() - s).abs())
        .collect()
}

#[test]
fn a_shifted_subtitle_is_synced_to_the_audio() {
    let dir = TempDir::new("sync-shifted");
    let (library, film, tracks) = added(&dir.0, "Film.en.srt", subtitle(|_| 2000).as_bytes());
    let (id, copy, charset) = copy_of(&tracks);
    let outcome = run(
        &film,
        &copy,
        charset.as_deref(),
        &dir.0.join("work"),
        true,
        false,
    )
    .unwrap();
    assert!(outcome.applied);
    assert!(
        outcome.offset_ms.is_some_and(|ms| (ms + 2000).abs() <= 50),
        "{outcome:?}"
    );
    assert!(
        misses(&copy).iter().all(|m| *m <= 50),
        "{:?}",
        misses(&copy)
    );
    assert!(fs::read_to_string(&copy).unwrap().contains("Grüße"));
    assert!(!dir.0.join("work").exists(), "the work folder goes");

    // The library takes the new copy: its cues, UTF-8.
    library::lock(&library)
        .external_synced(&film.to_string_lossy(), id, outcome.cues)
        .unwrap();
    let library = library::lock(&library);
    let FileStatus::Ready { tracks, .. } = &library.file(&film.to_string_lossy()).unwrap().status
    else {
        panic!("not ready");
    };
    let track = tracks.iter().find(|t| t.id == id).unwrap();
    assert_eq!(track.cues, Some(30));
    assert_eq!(
        track.external.as_ref().unwrap().charset.as_deref(),
        Some("UTF-8")
    );
}

#[test]
fn a_copy_in_windows_1252_comes_back_as_utf_8() {
    let dir = TempDir::new("sync-1252");
    // "Grüße" in windows-1252: ü = FC, ß = DF.
    let bytes = subtitle(|_| 2000)
        .replace('ü', "\u{1}")
        .replace('ß', "\u{2}")
        .bytes()
        .map(|b| match b {
            1 => 0xFC,
            2 => 0xDF,
            other => other,
        })
        .collect::<Vec<u8>>();
    let (_library, film, tracks) = added(&dir.0, "Film.de.srt", &bytes);
    let (_, copy, charset) = copy_of(&tracks);
    assert_eq!(charset.as_deref(), Some("windows-1252"));
    assert!(
        run(
            &film,
            &copy,
            charset.as_deref(),
            &dir.0.join("work"),
            true,
            false
        )
        .unwrap()
        .applied
    );
    let synced = fs::read_to_string(&copy).expect("UTF-8 now");
    assert!(synced.contains("Line 1 Grüße"), "{synced}");
}

#[test]
fn an_uneven_result_is_refused_unless_the_check_is_off() {
    let dir = TempDir::new("sync-uneven");
    // The first half 2 s late, the second 12 s: alass fits both, the shifts differ by 10 s.
    let (_library, film, tracks) = added(
        &dir.0,
        "Film.en.srt",
        subtitle(|i| if i < 15 { 2000 } else { 12_000 }).as_bytes(),
    );
    let (_, copy, charset) = copy_of(&tracks);
    let before = fs::read(&copy).unwrap();
    let outcome = run(
        &film,
        &copy,
        charset.as_deref(),
        &dir.0.join("work"),
        true,
        false,
    )
    .unwrap();
    assert!(!outcome.applied, "{outcome:?}");
    assert!(outcome.spread_ms.is_some_and(|s| s > 3000));
    assert_eq!(fs::read(&copy).unwrap(), before, "the copy stays as it was");

    let taken = run(
        &film,
        &copy,
        charset.as_deref(),
        &dir.0.join("work"),
        false,
        false,
    )
    .unwrap();
    assert!(taken.applied);
    assert_ne!(fs::read(&copy).unwrap(), before);
}

#[test]
fn a_cancelled_sync_changes_nothing() {
    let dir = TempDir::new("sync-cancel");
    let (_library, film, tracks) = added(&dir.0, "Film.en.srt", subtitle(|_| 2000).as_bytes());
    let (_, copy, charset) = copy_of(&tracks);
    let before = fs::read(&copy).unwrap();
    let result = run(
        &film,
        &copy,
        charset.as_deref(),
        &dir.0.join("work"),
        true,
        true,
    );
    assert!(matches!(result, Err(AppError::Cancelled(_))), "{result:?}");
    assert_eq!(fs::read(&copy).unwrap(), before);
    assert!(!dir.0.join("work").exists());
    // No half-cut audio is left for the next sync to take (D101).
    assert_eq!(cached_audio(&dir.0), Vec::<String>::new());
}

/// A second try with the same track takes the audio cut out before (D101): with another engine
/// or other options it is the same WAV.
#[test]
fn the_cut_out_audio_is_kept_for_the_next_sync() {
    let dir = TempDir::new("sync-audio-kept");
    let (_library, film, tracks) = added(&dir.0, "Film.en.srt", subtitle(|_| 2000).as_bytes());
    let (_, copy, _) = copy_of(&tracks);

    let (first, said) = run_noted(&film, &copy, &dir.0, sync::AudioKeeping::default());
    first.unwrap();
    assert!(
        said.iter().any(|m| m == "Cutting out the audio…"),
        "{said:?}"
    );
    let kept = cached_audio(&dir.0);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert!(kept[0].ends_with(".wav"), "{kept:?}");

    let (second, said) = run_noted(&film, &copy, &dir.0, sync::AudioKeeping::default());
    second.unwrap();
    assert!(
        said.iter().any(|m| m == "Using the audio cut out before…"),
        "{said:?}"
    );
    assert!(
        !said.iter().any(|m| m == "Cutting out the audio…"),
        "{said:?}"
    );
    assert_eq!(cached_audio(&dir.0), kept);

    // A changed video (a remux, say) is cut out again.
    let later =
        fs::metadata(&film).unwrap().modified().unwrap() + std::time::Duration::from_secs(60);
    fs::OpenOptions::new()
        .write(true)
        .open(&film)
        .unwrap()
        .set_modified(later)
        .unwrap();
    let (third, said) = run_noted(&film, &copy, &dir.0, sync::AudioKeeping::default());
    third.unwrap();
    assert!(
        said.iter().any(|m| m == "Cutting out the audio…"),
        "{said:?}"
    );
    assert_eq!(cached_audio(&dir.0).len(), 2);

    // Another audio track of the same video has its own name.
    assert_ne!(
        muxo_core::file_cache::key(&film, 0).unwrap(),
        muxo_core::file_cache::key(&film, 1).unwrap()
    );
}

/// Cutting out the audio shows how far ffmpeg is (D123): percentages above 0 within the first
/// 30 % of the bar before the engine starts there; nothing goes past 95 % before the end.
#[test]
fn cutting_out_the_audio_shows_a_percentage() {
    let dir = TempDir::new("sync-audio-progress");
    let (_library, film, tracks) = added(&dir.0, "Film.en.srt", subtitle(|_| 2000).as_bytes());
    let (_, copy, _) = copy_of(&tracks);
    let said = Mutex::new(Vec::new());
    let engine = sync::engine("alass").unwrap();
    sync::sync(
        engine,
        &sync::resolved_values(engine, None),
        &SyncInput {
            video: &film,
            audio_id: 0,
            subtitle: &copy,
            charset: None,
            work_dir: &dir.0.join("work"),
            audio_cache: &dir.0.join("audio-cache"),
            keep_audio: sync::AudioKeeping::default(),
        },
        &locator(),
        false,
        None,
        &|fraction, message| said.lock().unwrap().push((fraction, message.to_owned())),
    )
    .unwrap();
    let said = said.into_inner().unwrap();

    let start = said
        .iter()
        .position(|(_, m)| m.starts_with("Syncing with"))
        .unwrap_or_else(|| panic!("{said:?}"));
    assert_eq!(said[start].0, Some(0.3), "{said:?}");
    let cutting: Vec<f64> = said[..start]
        .iter()
        .filter(|(_, m)| m.starts_with("Cutting out the audio… ") && m.ends_with(" %"))
        .filter_map(|(fraction, _)| *fraction)
        .collect();
    assert!(!cutting.is_empty(), "{said:?}");
    assert!(cutting.iter().all(|f| (0.0..=0.3).contains(f)), "{said:?}");
    assert!(
        said.iter()
            .all(|(f, _)| f.is_none_or(|f| (0.0..=0.95).contains(&f))),
        "{said:?}"
    );
}

/// "Until Muxo closes" keeps the three audio tracks used last; older ones go (D101).
#[test]
fn until_closed_only_the_last_three_cut_out_audio_tracks_are_kept() {
    let dir = TempDir::new("sync-audio-three");
    let (_library, film, tracks) = added(&dir.0, "Film.en.srt", subtitle(|_| 2000).as_bytes());
    let (_, copy, _) = copy_of(&tracks);
    let cache = dir.0.join("audio-cache");
    fs::create_dir_all(&cache).unwrap();
    let now = std::time::SystemTime::now();
    for (name, hours_ago) in [("a.wav", 4), ("b.wav", 3), ("c.wav", 2), ("d.wav", 1)] {
        let path = cache.join(name);
        fs::write(&path, b"RIFF").unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(now - std::time::Duration::from_secs(hours_ago * 3600))
            .unwrap();
    }
    let until_closed = sync::AudioKeeping {
        until: sync::KeepAudio::UntilClosed,
        ..sync::AudioKeeping::default()
    };
    let (result, _) = run_noted(&film, &copy, &dir.0, until_closed);
    result.unwrap();
    let kept = cached_audio(&dir.0);
    assert_eq!(kept.len(), 3, "{kept:?}");
    assert!(
        kept.contains(&"c.wav".to_owned()) && kept.contains(&"d.wav".to_owned()),
        "{kept:?}"
    );
    assert!(
        !kept.contains(&"a.wav".to_owned()) && !kept.contains(&"b.wav".to_owned()),
        "{kept:?}"
    );
}

/// "Until the file is done" (D122, the default) keeps more than three while they fit into the
/// limit, names the audio by the video so all of it goes when the file is done, and a second sync
/// (another subtitle, say) takes it again.
#[test]
fn until_done_the_audio_stays_named_by_its_video_until_the_file_is_done() {
    let dir = TempDir::new("sync-audio-until-done");
    let (_library, film, tracks) = added(&dir.0, "Film.en.srt", subtitle(|_| 2000).as_bytes());
    let (_, copy, _) = copy_of(&tracks);
    let cache = dir.0.join("audio-cache");
    fs::create_dir_all(&cache).unwrap();
    for name in ["a-1.wav", "b-1.wav", "c-1.wav", "d-1.wav"] {
        fs::write(cache.join(name), b"RIFF").unwrap();
    }
    let (result, _) = run_noted(&film, &copy, &dir.0, sync::AudioKeeping::default());
    result.unwrap();
    let kept = cached_audio(&dir.0);
    assert_eq!(kept.len(), 5, "{kept:?}");
    let prefix = format!("{}-", muxo_core::file_cache::video_key(&film));
    assert_eq!(
        kept.iter().filter(|n| n.starts_with(&prefix)).count(),
        1,
        "{kept:?}"
    );

    let (again, said) = run_noted(&film, &copy, &dir.0, sync::AudioKeeping::default());
    again.unwrap();
    assert!(
        said.iter().any(|m| m == "Using the audio cut out before…"),
        "{said:?}"
    );

    assert_eq!(sync::forget_audio(&cache, &film), 1);
    assert_eq!(
        cached_audio(&dir.0),
        ["a-1.wav", "b-1.wav", "c-1.wav", "d-1.wav"]
    );
}

#[test]
fn only_added_subtitles_and_own_audio_tracks_go() {
    let dir = TempDir::new("sync-tracks");
    let (_library, _film, tracks) = added(&dir.0, "Film.en.srt", subtitle(|_| 0).as_bytes());
    let (id, _, _) = copy_of(&tracks);
    assert!(sync::check_tracks(&tracks, id, 0).is_ok());
    assert!(matches!(
        sync::check_tracks(&tracks, 0, 0),
        Err(AppError::InvalidInput(_))
    ));
    assert!(matches!(
        sync::check_tracks(&tracks, id, id),
        Err(AppError::InvalidInput(_))
    ));
    assert!(matches!(
        sync::check_tracks(&tracks, 77, 0),
        Err(AppError::InvalidState(_))
    ));
}

#[test]
fn ffsubsync_syncs_a_shifted_subtitle() {
    let dir = TempDir::new("sync-ffsubsync");
    let (_library, film, tracks) = added(&dir.0, "Film.en.srt", subtitle(|_| 2000).as_bytes());
    let (_, copy, charset) = copy_of(&tracks);
    let outcome = run_with(
        "ffsubsync",
        &film,
        &copy,
        charset.as_deref(),
        &dir.0.join("work"),
        true,
        false,
    )
    .unwrap();
    // ffsubsync 0.5.1 found -1.95 s here (Windows and Linux).
    assert!(outcome.applied && !outcome.engine_doubted, "{outcome:?}");
    assert!(
        misses(&copy).iter().all(|m| *m <= 100),
        "{:?}",
        misses(&copy)
    );
    assert!(fs::read_to_string(&copy).unwrap().contains("Grüße"));
    assert!(!dir.0.join("work").exists());
}

#[test]
fn autosubsync_doubting_its_fit_is_refused_unless_the_check_is_off() {
    // autosubsync is trained on speech: on the hum it finds -1.65 s but calls the fit poor
    // (exit code 1, quality 0.13 < 0.75; autosubsync 1.0.2, Windows and Linux).
    let dir = TempDir::new("sync-autosubsync");
    let (_library, film, tracks) = added(&dir.0, "Film.en.srt", subtitle(|_| 2000).as_bytes());
    let (_, copy, charset) = copy_of(&tracks);
    let before = fs::read(&copy).unwrap();
    let refused = run_with(
        "autosubsync",
        &film,
        &copy,
        charset.as_deref(),
        &dir.0.join("work"),
        true,
        false,
    )
    .unwrap();
    assert!(!refused.applied && refused.engine_doubted, "{refused:?}");
    assert_eq!(fs::read(&copy).unwrap(), before, "the copy stays as it was");

    let taken = run_with(
        "autosubsync",
        &film,
        &copy,
        charset.as_deref(),
        &dir.0.join("work"),
        false,
        false,
    )
    .unwrap();
    assert!(taken.applied && taken.engine_doubted, "{taken:?}");
    assert!(
        misses(&copy).iter().all(|m| *m <= 500),
        "{:?}",
        misses(&copy)
    );
}

/// autosubsync's steps fill the bar while it runs (D124): the step of the best fit arrives while
/// autosubsync has not yet written its output, which it does last. Buffered, the steps would come
/// only after that.
#[test]
fn autosubsync_names_its_steps_while_it_runs() {
    let dir = TempDir::new("sync-autosubsync-steps");
    let (_library, film, tracks) = added(&dir.0, "Film.en.srt", subtitle(|_| 2000).as_bytes());
    let (_, copy, charset) = copy_of(&tracks);
    let work = dir.0.join("work");
    let output = work.join("output.srt");
    let said = Mutex::new(Vec::new());
    let engine = sync::engine("autosubsync").unwrap();
    sync::sync(
        engine,
        &sync::resolved_values(engine, None),
        &SyncInput {
            video: &film,
            audio_id: 0,
            subtitle: &copy,
            charset: charset.as_deref(),
            work_dir: &work,
            audio_cache: &dir.0.join("audio-cache"),
            keep_audio: sync::AudioKeeping::default(),
        },
        &locator(),
        false,
        None,
        &|fraction, message| {
            said.lock()
                .unwrap()
                .push((fraction, message.to_owned(), output.exists()))
        },
    )
    .unwrap();
    let said = said.into_inner().unwrap();

    let step = |percent: &str| {
        said.iter()
            .find(|(_, m, _)| *m == format!("Syncing with autosubsync… {percent} %"))
            .unwrap_or_else(|| panic!("no step at {percent} %: {said:?}"))
    };
    for percent in ["0", "8", "23", "26", "100"] {
        step(percent);
    }
    let (fraction, _, written) = step("26");
    assert!(!written, "the best fit arrived after the output: {said:?}");
    // 30 % + 65 % × 0.26
    assert!(
        fraction.is_some_and(|f| (f - 0.469).abs() < 1e-9),
        "{said:?}"
    );
}

/// The adapter in Muxo's shim for silero (D70), in Muxo's Python: a stand-in model must get whole
/// 512-sample chunks (1536 at ffsubsync's 48 kHz) in order, and every window the latest
/// probability; then the real model, loaded the way ffsubsync loads it, must take ffsubsync's
/// 10 ms windows. Without the adapter both fail ("Input audio chunk is too short").
#[test]
fn the_silero_adapter_feeds_the_model_whole_chunks() {
    let locator = locator();
    let python = locator.find(&tools::PYTHON).unwrap();
    assert!(
        muxo_core::python_env::silero_ready(&python),
        "This test needs silero in Muxo's Python: switch on silero under Settings › Subtitle files \
         › Sync."
    );
    let script = r#"
import importlib.util, os, torch
hub = os.path.join(os.environ["TORCH_HOME"], "hub", "snakers4_silero-vad_master", "hubconf.py")
spec = importlib.util.spec_from_file_location("muxo_hubconf", hub)
shim = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shim)

calls = []
def fake(chunk, rate):
    calls.append((chunk.numel(), float(chunk[0])))
    return torch.tensor(len(calls) / 100)
adapter = shim.MuxoChunked(fake)
answers = [adapter(torch.full((480,), float(i)), 48000).item() for i in range(50)]
assert [n for n, _ in calls] == [1536] * 15, calls
assert [first for _, first in calls][:3] == [0.0, 3.0, 6.0], calls
assert answers[2] == 0.0 and abs(answers[3] - 0.01) < 1e-6 and abs(answers[-1] - 0.15) < 1e-6, answers

model, _ = torch.hub.load("snakers4/silero-vad", "silero_vad", force_reload=False, onnx=False)
# torch.hub loads the shim as a module of its own: compare by name.
assert type(model).__name__ == "MuxoChunked", type(model)
probabilities = [model(torch.zeros(480), 48000).item() for _ in range(100)]
assert all(0.0 <= p <= 1.0 for p in probabilities), probabilities
print("adapter ok")
"#;
    let vars = muxo_core::python_env::run_env(&python);
    let vars: Vec<(&str, &std::ffi::OsStr)> =
        vars.iter().map(|(k, v)| (*k, v.as_os_str())).collect();
    let output = platform::run_streaming_with(
        &python,
        ["-c", script],
        &vars,
        platform::Streams::Stdout,
        None,
        |_| {},
    )
    .unwrap();
    assert!(
        output.exit_code == Some(0)
            && String::from_utf8_lossy(&output.stdout).contains("adapter ok"),
        "{}",
        output.messages()
    );
}

// --- LAPSE (D121) ---------------------------------------------------------------------------------

/// LAPSE in `tools/lapse/` (or `MUXO_LAPSE`), with its speech model beside it.
fn lapse_locator() -> ToolLocator {
    let locator = locator();
    locator.find(&tools::LAPSE).unwrap_or_else(|e| {
        panic!(
            "{e} These tests need LAPSE: install it in the Tools view, or put it into tools/lapse/."
        )
    });
    locator
}

/// Where the 100 cues of [`lapse_subtitle`] start, in ms: gaps of 3 to 9 s from a fixed
/// pseudo-random sequence. Even gaps, as in [`starts`], repeat too much for LAPSE to be sure.
fn lapse_starts() -> Vec<i64> {
    let mut x: u64 = 1;
    let mut start = 5000;
    (0..100)
        .map(|_| {
            x = x
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let this = start;
            start += 3000 + ((x >> 33) % 6000) as i64;
            this
        })
        .collect()
}

fn lapse_subtitle(shift: i64) -> String {
    lapse_starts()
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let s = s + shift;
            format!(
                "{}\n{} --> {}\nLine {} Grüße\n",
                i + 1,
                ts(s),
                ts(s + 2000),
                i + 1
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The subtitle in sync, which [`lapse_on_the_subtitle`] gives LAPSE as its reference.
fn lapse_reference() -> &'static Path {
    static REFERENCE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    REFERENCE.get_or_init(|| {
        let path = std::env::temp_dir().join(format!(
            "muxo-test-lapse-reference-{}.srt",
            std::process::id()
        ));
        fs::write(&path, lapse_subtitle(0)).unwrap();
        path
    })
}

/// Muxo's LAPSE command with the subtitle in sync as reference in place of the cut-out audio: the
/// test film only hums, and LAPSE hears no speech in a hum (see
/// [`lapse_without_speech_fails_with_its_reason`]). A subtitle is a reference LAPSE accepts.
fn lapse_on_the_subtitle(
    input: &sync::EngineInput<'_>,
    values: &sync::OptionValues,
) -> Result<sync::EngineCommand, AppError> {
    let mut command = (sync::engine("lapse")?.command)(input, values)?;
    assert_eq!(command.args[0], input.reference.as_os_str());
    command.args[0] = lapse_reference().as_os_str().to_owned();
    Ok(command)
}

fn run_engine(
    engine: &sync::Engine,
    values: &sync::OptionValues,
    film: &Path,
    copy: &Path,
    work: &Path,
    reject: bool,
) -> Result<sync::SyncOutcome, AppError> {
    sync::sync(
        engine,
        values,
        &SyncInput {
            video: film,
            audio_id: 0,
            subtitle: copy,
            charset: None,
            work_dir: work,
            audio_cache: &work.with_file_name("audio-cache"),
            keep_audio: sync::AudioKeeping::default(),
        },
        &lapse_locator(),
        reject,
        None,
        &|_, _| {},
    )
}

/// How far each cue of `copy` is from where it belongs.
fn lapse_misses(copy: &Path) -> Vec<i64> {
    srt::parse(&fs::read_to_string(copy).unwrap())
        .iter()
        .zip(lapse_starts())
        .map(|(cue, s)| (drift::timestamp_ms(&cue.start).unwrap() - s).abs())
        .collect()
}

/// A fit LAPSE is sure of (exit 0) is taken; one it doubts (exit 3, the result beside the output
/// as `output.lapse-unsure.srt`) is refused while "Reject implausible sync" is on and taken when it
/// is off. LAPSE 2.5.1 finds −2.000 s with sigma 18: sure at its default confidence 8, unsure at
/// 50. The option thus reaches LAPSE too.
#[test]
fn lapse_takes_a_sure_fit_and_a_doubted_one_only_with_the_check_off() {
    let lapse = sync::engine("lapse").unwrap();
    let engine = sync::Engine {
        command: lapse_on_the_subtitle,
        ..*lapse
    };
    let sure = sync::resolved_values(lapse, None);
    let mut doubtful = sure.clone();
    doubtful.insert("confidence".to_owned(), sync::OptionValue::Number(50.0));

    let dir = TempDir::new("sync-lapse");
    let (_library, film, tracks) = added(&dir.0, "Film.en.srt", lapse_subtitle(2000).as_bytes());
    let (_, copy, _) = copy_of(&tracks);
    let before = fs::read(&copy).unwrap();
    let work = dir.0.join("work");

    let refused = run_engine(&engine, &doubtful, &film, &copy, &work, true).unwrap();
    assert!(!refused.applied && refused.engine_doubted, "{refused:?}");
    assert_eq!(fs::read(&copy).unwrap(), before, "the copy stays as it was");
    assert!(
        !work.exists(),
        "the work folder goes, with LAPSE's file in it"
    );

    let taken = run_engine(&engine, &doubtful, &film, &copy, &work, false).unwrap();
    assert!(taken.applied && taken.engine_doubted, "{taken:?}");
    assert_eq!(taken.offset_ms, Some(-2000), "{taken:?}");
    assert!(
        lapse_misses(&copy).iter().all(|m| *m <= 10),
        "{:?}",
        lapse_misses(&copy)
    );

    // Back to 2 s late, then a fit LAPSE is sure of.
    fs::write(&copy, &before).unwrap();
    let solid = run_engine(&engine, &sure, &film, &copy, &work, true).unwrap();
    assert!(solid.applied && !solid.engine_doubted, "{solid:?}");
    assert_eq!(solid.offset_ms, Some(-2000), "{solid:?}");
    assert!(
        lapse_misses(&copy).iter().all(|m| *m <= 10),
        "{:?}",
        lapse_misses(&copy)
    );
    assert!(fs::read_to_string(&copy).unwrap().contains("Grüße"));
}

/// Muxo's LAPSE on the cut-out audio as it is: the hum is no speech, LAPSE exits with 1 and says
/// so. The message names that reason, not the progress lines LAPSE printed before it.
#[test]
fn lapse_without_speech_fails_with_its_reason() {
    let lapse = sync::engine("lapse").unwrap();
    let dir = TempDir::new("sync-lapse-hum");
    let (_library, film, tracks) = added(&dir.0, "Film.en.srt", subtitle(|_| 2000).as_bytes());
    let (_, copy, _) = copy_of(&tracks);
    let before = fs::read(&copy).unwrap();
    let error = run_engine(
        lapse,
        &sync::resolved_values(lapse, None),
        &film,
        &copy,
        &dir.0.join("work"),
        true,
    )
    .unwrap_err();
    assert!(
        matches!(&error, AppError::ToolFailed(m)
            if m.starts_with("LAPSE could not sync the subtitle: ")
                && m.contains("No speech found")
                && !m.contains("Listening to the audio")),
        "{error:?}"
    );
    assert_eq!(fs::read(&copy).unwrap(), before);
}

/// Muxo's Python loads no module from the working directory (ta08 B3): `-c` and `-m` would put it
/// first on `sys.path`, so a `json.py` there would run in place of the real one.
#[test]
fn muxos_python_ignores_modules_in_the_working_directory() {
    let locator = locator();
    let python = locator.find(&tools::PYTHON).unwrap();
    let dir = TempDir::new("python-safe-path");
    let marker = dir.0.join("planted-ran");
    fs::write(
        dir.0.join("json.py"),
        "open(__file__.replace('json.py', 'planted-ran'), 'w').close()\n",
    )
    .unwrap();
    let output = std::process::Command::new(&python)
        .args(["-c", "import json; print(json.dumps(1))"])
        .envs(muxo_core::python_env::run_env(&python))
        .current_dir(&dir.0)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!marker.exists(), "json.py from the working directory ran");
}
