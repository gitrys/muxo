//! The audio an engine listens to: cut out of the video once and kept for the next sync (D101, D122).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, SystemTime};

use crate::AppError;
use crate::file_cache;
use crate::platform;
use crate::tools::{self, ToolLocator};
use crate::whole_file;

use super::settings::{AudioKeeping, KeepAudio};
use super::{AUDIO_SHARE, SyncInput};

/// Reading the length of a video from its header, for the percentage of cutting out the audio.
const LENGTH_TIMEOUT: Duration = Duration::from_secs(60);
/// The folder of Muxo's temp folder where cut-out audio is kept for the next sync (D101).
pub const AUDIO_CACHE: &str = "subtitle-audio";
/// How many cut-out audio tracks are kept, the last used ones: about 115 MB per hour of film.
const AUDIO_KEPT: usize = 3;

/// The folder of cut-out audio in Muxo's temp folder `temp_dir` (D101).
pub fn audio_cache_dir(temp_dir: &Path) -> PathBuf {
    temp_dir.join(AUDIO_CACHE)
}

/// The audio track of `input` as mono 16 kHz WAV, which every engine reads: the one cut out by an
/// earlier sync of the same track if the video has not changed since (D101), else cut out now with
/// ffmpeg. Written under another name and renamed when whole, so a cancel or a crash never leaves
/// half a track that a later sync would take; what goes beyond `input.keep_audio` is removed
/// ([`prune_audio`]).
///
/// Sample 0 is the file's time 0 (D238): a track that starts later has silence before it, or the
/// engines would take its first sound for the start of the film.
pub fn cut_out_audio(
    input: &SyncInput<'_>,
    locator: &ToolLocator,
    cancel: Option<&AtomicBool>,
    progress: &dyn Fn(Option<f64>, &str),
) -> Result<PathBuf, AppError> {
    let io = |path: &Path, e: std::io::Error| AppError::Io(format!("{}: {e}.", path.display()));
    // "<video>-<track>": the video's part finds all its audio when it is done (D122).
    let key = format!(
        "{}-{}",
        file_cache::video_key(input.video),
        file_cache::key(input.video, input.audio_id)?
    );
    // "-t0": audio kept by an older Muxo starts with the track's first sample instead.
    let key = format!("{key}-t0");
    let wav = input.audio_cache.join(format!("{key}.wav"));
    if wav.is_file() {
        progress(Some(0.0), "Using the audio cut out before…");
        mark_used(&wav);
        prune_audio(input.audio_cache, &wav, input.keep_audio);
        return Ok(wav);
    }
    progress(Some(0.0), "Cutting out the audio…");
    fs::create_dir_all(input.audio_cache).map_err(|e| io(input.audio_cache, e))?;
    let part = whole_file::part_of(&wav);
    decode_audio(
        &AudioDecode {
            video: input.video,
            audio_id: input.audio_id,
            sample_rate: 16_000,
            // The name does not end in .wav while it is written.
            format: "wav",
            output: &part,
            also: None,
        },
        locator,
        cancel,
        &|done| {
            progress(
                Some(AUDIO_SHARE * done),
                &format!("Cutting out the audio… {:.0} %", done * 100.0),
            );
        },
    )?;
    whole_file::take_place(&part, &wav)?;
    prune_audio(input.audio_cache, &wav, input.keep_audio);
    Ok(wav)
}

/// One audio track decoded to mono 16-bit PCM by [`decode_audio`].
pub(crate) struct AudioDecode<'a> {
    pub video: &'a Path,
    /// mkvmerge's track ID = ffmpeg's stream index (D19); 0 for a bare audio file.
    pub audio_id: u32,
    pub sample_rate: u32,
    /// ffmpeg's output format: "wav", or "s16le" for bare samples (D141).
    pub format: &'a str,
    pub output: &'a Path,
    /// A second output written in the same run, at its own rate (same format, channels and time
    /// line): the track to hear beside the one measured (D155). The input is decoded once.
    pub also: Option<(u32, &'a Path)>,
}

/// Decodes `decode.audio_id` of `decode.video` with ffmpeg into `decode.output`, on the file's time
/// line: sample 0 is its time 0, a track that starts later has silence before it, one that starts
/// before 0 is cut (D141, D238). Reports how far it is (0 to 1) when ffprobe knows the length
/// (D123). Any failure or a cancel removes the output (both, with [`AudioDecode::also`]), so a
/// half-written file never stays.
pub(crate) fn decode_audio(
    decode: &AudioDecode<'_>,
    locator: &ToolLocator,
    cancel: Option<&AtomicBool>,
    done: &dyn Fn(f64),
) -> Result<(), AppError> {
    let ffmpeg = locator.find(&tools::FFMPEG)?;
    let length_us = video_length_us(decode.video, locator, cancel)?;
    let parts: Vec<&Path> = std::iter::once(decode.output)
        .chain(decode.also.map(|(_, path)| path))
        .collect();
    let remove_parts = || {
        for part in &parts {
            let _ = fs::remove_file(part);
        }
    };
    let map = format!("0:{}", decode.audio_id);
    let rates: Vec<(String, &Path)> = std::iter::once((decode.sample_rate, decode.output))
        .chain(decode.also)
        .map(|(rate, path)| (rate.to_string(), path))
        .collect();
    let mut args: Vec<&std::ffi::OsStr> = vec![
        "-nostdin".as_ref(),
        "-v".as_ref(),
        "error".as_ref(),
        // How far it is, as `key=value` lines on stdout; errors stay alone on stderr.
        "-nostats".as_ref(),
        "-progress".as_ref(),
        "pipe:1".as_ref(),
        "-y".as_ref(),
        "-i".as_ref(),
        decode.video.as_os_str(),
    ];
    // Each output names all its options again; ffmpeg decodes the input once for all of them.
    for (rate, output) in &rates {
        args.extend::<[&std::ffi::OsStr; 14]>([
            "-map".as_ref(),
            map.as_ref(),
            "-vn".as_ref(),
            // Pads or trims the start to the track's first timestamp; gaps are filled with silence.
            "-af".as_ref(),
            "aresample=async=1:first_pts=0".as_ref(),
            "-ac".as_ref(),
            "1".as_ref(),
            "-ar".as_ref(),
            rate.as_ref(),
            "-c:a".as_ref(),
            "pcm_s16le".as_ref(),
            "-f".as_ref(),
            decode.format.as_ref(),
            output.as_os_str(),
        ]);
    }
    // No time limit: a cancel ends it, and the percentage shows that it goes on (D123).
    let output = platform::run_streaming_with(
        &ffmpeg,
        &args,
        &[],
        platform::Streams::Stdout,
        cancel,
        |line| {
            if let Some(fraction) = length_us.and_then(|length| cut_progress(line, length)) {
                done(fraction);
            }
        },
    );
    let output = match output {
        Ok(output) => output,
        Err(e) => {
            remove_parts();
            return Err(e);
        }
    };
    if output.exit_code != Some(0) || !parts.iter().all(|part| part.is_file()) {
        remove_parts();
        // Without the progress lines on stdout.
        let errors = platform::ProcessOutput {
            stdout: Vec::new(),
            ..output
        };
        return Err(AppError::ToolFailed(format!(
            "ffmpeg could not cut out audio track {}: {}",
            decode.audio_id,
            errors.messages()
        )));
    }
    Ok(())
}

/// The length of `video` in microseconds, from its header with ffprobe, for the percentage of
/// cutting out the audio (D123). `None` when ffprobe is missing or gives no length: the audio is
/// cut out all the same, only without a percentage. A cancel ends the sync.
pub(crate) fn video_length_us(
    video: &Path,
    locator: &ToolLocator,
    cancel: Option<&AtomicBool>,
) -> Result<Option<f64>, AppError> {
    let ffprobe = match locator.find(&tools::FFPROBE) {
        Ok(ffprobe) => ffprobe,
        Err(e) => {
            log::warn!("Cutting out the audio shows no percentage: {e}");
            return Ok(None);
        }
    };
    let output = platform::run_cancellable(
        &ffprobe,
        [
            "-v".as_ref(),
            "error".as_ref(),
            "-show_entries".as_ref(),
            "format=duration".as_ref(),
            "-of".as_ref(),
            "default=noprint_wrappers=1:nokey=1".as_ref(),
            video.as_os_str(),
        ],
        LENGTH_TIMEOUT,
        cancel,
    );
    let output = match output {
        Ok(output) => output,
        Err(e @ AppError::Cancelled(_)) => return Err(e),
        Err(e) => {
            log::warn!("Cutting out the audio shows no percentage: {e}");
            return Ok(None);
        }
    };
    let length = (output.exit_code == Some(0))
        .then(|| parse_length_us(&String::from_utf8_lossy(&output.stdout)))
        .flatten();
    if length.is_none() {
        log::warn!(
            "Cutting out the audio shows no percentage: ffprobe gave no length for {} ({})",
            video.display(),
            output.messages()
        );
    }
    Ok(length)
}

/// ffprobe's `format=duration` in seconds ("7253.504000") as microseconds; `None` for "N/A",
/// nothing or no positive length.
fn parse_length_us(text: &str) -> Option<f64> {
    let seconds: f64 = text.trim().parse().ok()?;
    (seconds.is_finite() && seconds > 0.0).then_some(seconds * 1_000_000.0)
}

/// How far ffmpeg is, from its `-progress` line `out_time_us=…` and the video's length in
/// microseconds: 0 to 1. Other lines, "N/A" and the negative times at the start give `None`.
pub(crate) fn cut_progress(line: &str, length_us: f64) -> Option<f64> {
    let done: f64 = line.trim().strip_prefix("out_time_us=")?.parse().ok()?;
    (done.is_finite() && done >= 0.0).then(|| (done / length_us).min(1.0))
}

/// Marks cut-out audio as just used, so it is among the last ones kept.
fn mark_used(wav: &Path) {
    let touched = fs::OpenOptions::new()
        .write(true)
        .open(wav)
        .and_then(|file| file.set_modified(SystemTime::now()));
    if let Err(e) = touched {
        log::warn!("{} could not be marked as used: {e}", wav.display());
    }
}

/// Removes cut-out audio in `dir` beyond what `keep` allows, the least recently used first:
/// [`KeepAudio::UntilClosed`] keeps the [`AUDIO_KEPT`] last used ones (D101),
/// [`KeepAudio::UntilDone`] as many as fit into its limit (D122). `current`, which the sync uses
/// now, always stays, even when it alone is larger.
fn prune_audio(dir: &Path, current: &Path, keep: AudioKeeping) {
    let limit = u64::from(keep.limit_gb) * 1_000_000_000;
    prune_audio_to(dir, current, keep.until, limit);
}

/// [`prune_audio`] with the limit in bytes.
fn prune_audio_to(dir: &Path, current: &Path, until: KeepAudio, limit: u64) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    // Newest first, with their sizes.
    let mut others: Vec<(SystemTime, u64, PathBuf)> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path != current && is_audio(path))
        .map(|path| {
            let meta = fs::metadata(&path).ok();
            let used = meta
                .as_ref()
                .and_then(|m| m.modified().ok())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            (used, meta.map_or(0, |m| m.len()), path)
        })
        .collect();
    others.sort_by_key(|(used, _, _)| std::cmp::Reverse(*used));
    let old: Vec<PathBuf> = match until {
        KeepAudio::UntilClosed => others
            .into_iter()
            .skip(AUDIO_KEPT.saturating_sub(1))
            .map(|(_, _, path)| path)
            .collect(),
        KeepAudio::UntilDone => {
            let mut total = fs::metadata(current).map_or(0, |m| m.len());
            others
                .into_iter()
                .filter_map(|(_, size, path)| {
                    total = total.saturating_add(size);
                    (total > limit).then_some(path)
                })
                .collect()
        }
    };
    for path in old {
        remove_audio(&path);
    }
}

/// Cut-out audio: a whole `.wav`, not one still being written.
fn is_audio(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "wav")
}

fn remove_audio(path: &Path) {
    if let Err(e) = fs::remove_file(path) {
        log::warn!("{} could not be removed: {e}", path.display());
    }
}

/// Removes the audio cut out of `video` from `dir`, all its tracks (D122): the file is done or
/// left the list. Only whole files: one being written belongs to a running sync, and a start
/// removes it if it is left over. Returns how many went.
pub fn forget_audio(dir: &Path, video: &Path) -> usize {
    let prefix = format!("{}-", file_cache::video_key(video));
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0;
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        let ours = path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(&prefix));
        if ours && is_audio(&path) {
            remove_audio(&path);
            removed += 1;
        }
    }
    removed
}

/// At the start, with [`KeepAudio::UntilDone`] (D122): keeps in `dir` only the audio of `videos`
/// (the listed files that are not done) and removes everything else, also what a crash left half
/// written and audio named before D122. Returns how many went.
pub fn keep_audio_of(dir: &Path, videos: &[PathBuf]) -> usize {
    let prefixes: Vec<String> = videos
        .iter()
        .map(|video| format!("{}-", file_cache::video_key(video)))
        .collect();
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0;
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let listed = prefixes.iter().any(|prefix| name.starts_with(prefix));
        if path.is_file() && !(listed && is_audio(&path)) {
            remove_audio(&path);
            removed += 1;
        }
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ffprobe's length and ffmpeg's `-progress` lines give the percentage of cutting out (D123).
    #[test]
    fn cutting_out_reads_the_length_and_ffmpeg_s_progress() {
        assert_eq!(parse_length_us("7253.504000\r\n"), Some(7_253_504_000.0));
        assert_eq!(parse_length_us("N/A"), None);
        assert_eq!(parse_length_us(""), None);
        assert_eq!(parse_length_us("0.000000"), None);

        let length = 10_000_000.0;
        assert_eq!(cut_progress("out_time_us=2500000", length), Some(0.25));
        // A last block past the header's length still means done, not more.
        assert_eq!(cut_progress("out_time_us=10040000", length), Some(1.0));
        assert_eq!(cut_progress("out_time_us=N/A", length), None);
        assert_eq!(cut_progress("out_time_us=-23220", length), None);
        assert_eq!(cut_progress("out_time=00:00:02.500000", length), None);
        assert_eq!(cut_progress("progress=continue", length), None);
    }

    /// An empty folder for one test.
    fn audio_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("muxo-test-audio-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// `name` in `dir` with `size` bytes, last used `hours_ago`.
    fn kept(dir: &Path, name: &str, size: usize, hours_ago: u64) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, vec![0u8; size]).unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(SystemTime::now() - Duration::from_secs(hours_ago * 3600))
            .unwrap();
        path
    }

    fn names_in(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn until_done_keeps_the_last_used_audio_that_fits_into_the_limit() {
        let dir = audio_dir("limit");
        kept(&dir, "a-1.wav", 40, 4);
        kept(&dir, "b-1.wav", 40, 3);
        kept(&dir, "c-1.wav", 40, 2);
        kept(&dir, "d-1.wav.muxo-part", 500, 0);
        let current = kept(&dir, "e-1.wav", 30, 0);
        // 30 + 40 (c) + 40 (b) = 110 fit into 120; a would make 150.
        prune_audio_to(&dir, &current, KeepAudio::UntilDone, 120);
        assert_eq!(
            names_in(&dir),
            ["b-1.wav", "c-1.wav", "d-1.wav.muxo-part", "e-1.wav"]
        );
        // The one in use stays, even alone above the limit; a part being written is not counted.
        prune_audio_to(&dir, &current, KeepAudio::UntilDone, 10);
        assert_eq!(names_in(&dir), ["d-1.wav.muxo-part", "e-1.wav"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_done_or_removed_file_takes_all_its_audio_and_only_its_own() {
        let dir = audio_dir("forget");
        let film = Path::new("/media/Film.mkv");
        let other = Path::new("/media/Other.mkv");
        let ours = file_cache::video_key(film);
        let theirs = file_cache::video_key(other);
        assert_ne!(ours, theirs);
        kept(&dir, &format!("{ours}-track1.wav"), 1, 0);
        kept(&dir, &format!("{ours}-track2.wav"), 1, 0);
        kept(&dir, &format!("{ours}-track3.wav.muxo-part"), 1, 0);
        kept(&dir, &format!("{theirs}-track1.wav"), 1, 0);
        assert_eq!(forget_audio(&dir, film), 2);
        assert_eq!(
            names_in(&dir),
            [
                format!("{ours}-track3.wav.muxo-part"),
                format!("{theirs}-track1.wav")
            ]
        );
        assert_eq!(forget_audio(&dir.join("missing"), film), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn at_the_start_only_audio_of_open_files_stays() {
        let dir = audio_dir("start");
        let open = PathBuf::from("/media/Open.mkv");
        let done = PathBuf::from("/media/Done.mkv");
        let key = |video: &Path| file_cache::video_key(video);
        kept(&dir, &format!("{}-t.wav", key(&open)), 1, 0);
        kept(&dir, &format!("{}-t.wav.muxo-part", key(&open)), 1, 0);
        kept(&dir, &format!("{}-t.wav", key(&done)), 1, 0);
        // Named before D122, without the video's part.
        kept(&dir, "0123456789abcdef01234567.wav", 1, 0);
        assert_eq!(keep_audio_of(&dir, std::slice::from_ref(&open)), 3);
        assert_eq!(names_in(&dir), [format!("{}-t.wav", key(&open))]);
        let _ = fs::remove_dir_all(&dir);
    }
}
