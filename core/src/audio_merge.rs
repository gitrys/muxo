//! Adding an audio track of another file to a reference file, moved by an offset (D141): with
//! `mkvmerge --sync`, so the track is copied as it is, not encoded again. A track that runs at
//! another speed is first stretched and encoded again with ffmpeg (D174). The result is a new
//! file, or it replaces the reference: written beside it, checked, then put in its place while the
//! original goes to the Recycle Bin.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::analysis::{self, AnalysisTools};
use crate::jobs::{JobContext, JobKind, JobManager, JobOutcome, Lane};
use crate::language::LanguageTag;
use crate::library::{self, FileStamp, Library};
use crate::matroska;
use crate::mkvmerge::{self, Track, TrackKind};
use crate::platform;
use crate::reach;
use crate::remux;
use crate::subtitles::drift;
use crate::tools::{self, ToolLocator};

pub const JOB_KIND: &str = "audio-merge";

/// Where the result goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum MergeTarget {
    /// A new file named as the reference, in the folder of [`NewFileFolder`].
    NewFile,
    /// The reference itself; the original goes to the Recycle Bin.
    ReplaceSource,
}

/// The folder of a new file (D142 addendum). Requests saved before it have none: they had their
/// folder chosen already (`MergeParams::output_dir`) and named the file as the reference.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum NewFileFolder {
    /// The output folder of the settings; refused when none is set.
    #[default]
    OutputFolder,
    /// The reference's folder, as `Name.merged.mkv`, so the name is not the reference's own.
    BesideReference,
    /// A folder the user chose.
    Chosen { path: String },
}

/// How a stretched track keeps its pitch (D174).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PitchMode {
    /// Speed and pitch change together, as when the track is played slower: undoes the classic
    /// PAL speed-up, which raised the pitch.
    #[default]
    Resample,
    /// Only the speed changes (Rubber Band): for a release whose pitch was already corrected.
    KeepPitch,
}

/// What a stretched track is encoded as (D174).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum StretchFormat {
    /// Lossless, 24 bit.
    #[default]
    Flac,
    /// 640 kbit/s, 256 for mono and stereo; at most 6 channels.
    Ac3,
    /// 96 kbit/s per channel.
    Opus,
}

/// Stretching the track before it is added (D174): it becomes `ratio` times as long
/// ([`crate::audio_align::AlignResult::ratio`], 25/23.976 for PAL speed-up).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SpeedChange {
    pub ratio: f64,
    #[serde(default)]
    pub pitch: PitchMode,
    #[serde(default)]
    pub format: StretchFormat,
}

/// The part of a merge's progress that stretching takes (D174).
const STRETCH_SHARE: f64 = 0.8;

/// The ratios a track may be stretched by: frame rate changes lie far inside.
pub(crate) const RATIO_RANGE: std::ops::RangeInclusive<f64> = 0.8..=1.25;

/// What the window asks for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MergeRequest {
    pub reference: String,
    /// The file the track comes from: another video, or a bare audio file (track 0).
    pub other: String,
    pub other_track: u32,
    /// How far the track is delayed (`mkvmerge --sync`); negative moves it earlier, cutting off
    /// what would come before the start.
    pub offset_ms: i32,
    /// A language code as typed (`de`, `ger`, `pt-BR`); `None` keeps the track's own.
    pub language: Option<String>,
    /// `None` keeps the track's own name.
    pub name: Option<String>,
    pub target: MergeTarget,
    /// Where a new file goes; unused when the reference is replaced.
    #[serde(default)]
    pub folder: NewFileFolder,
    /// Stretch the track first (D174); `None` moves it only. Requests saved before have none.
    #[serde(default)]
    pub speed: Option<SpeedChange>,
}

/// What a job keeps: the request, where the new file goes, and the tag of its partial file (so
/// `recover`, which gets no job id, finds it).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MergeParams {
    pub request: MergeRequest,
    pub output_dir: String,
    pub tag: String,
    /// The reference as it was when the job was queued (D218): a "Replace source" that already
    /// did its swap must not run again on its own result. Jobs saved before have none.
    #[serde(default)]
    pub reference_stamp: Option<FileStamp>,
}

impl MergeParams {
    /// Refuses a "Replace source" that would run on another file than the one it was queued for:
    /// the job already replaced it (Muxo stopped before the job ended, then "Retry"), or something
    /// else changed it. Nothing is written yet.
    fn check_reference(&self) -> Result<(), AppError> {
        if self.request.target != MergeTarget::ReplaceSource {
            return Ok(());
        }
        let reference = Path::new(&self.request.reference);
        let name = file_name(reference);
        check_original_free(reference, &self.original())?;
        let Some(queued) = self.reference_stamp else {
            return Ok(());
        };
        match FileStamp::of(reference) {
            None => Err(AppError::Io(format!(
                "{} was not found.",
                reference.display()
            ))),
            Some(now) if now == queued => Ok(()),
            Some(_) => Err(AppError::InvalidState(format!(
                "{name} changed since this job was started, perhaps because it already has the new track. Nothing was changed. Check its audio tracks, and add the track again in Audio Sync if it is missing."
            ))),
        }
    }

    fn partial(&self) -> PathBuf {
        remux::partial_path(
            Path::new(&self.output_dir),
            Path::new(&self.request.reference),
            &self.tag,
        )
    }

    fn original(&self) -> PathBuf {
        original_path(Path::new(&self.request.reference), &self.tag)
    }

    fn stretched(&self) -> PathBuf {
        stretched_path(
            Path::new(&self.output_dir),
            Path::new(&self.request.reference),
            &self.tag,
        )
    }
}

/// Where the stretched track waits for mkvmerge: beside the partial file,
/// `Name.muxo-<tag>.stretched.mka`.
pub fn stretched_path(output_dir: &Path, reference: &Path, tag: &str) -> PathBuf {
    let stem = reference
        .file_stem()
        .map_or_else(|| "output".to_owned(), |s| s.to_string_lossy().into_owned());
    output_dir.join(format!("{stem}.muxo-{tag}.stretched.mka"))
}

/// The ratio a track is stretched by: when `ratio` is that of two known frame rates
/// ([`drift::frame_rates_for`]), their exact one (23.976 is 24000/1001), as a measured ratio is
/// only close (D174): 0.00001 off is 70 ms at the end of a two-hour film. Else `ratio` itself.
pub fn exact_ratio(ratio: f64) -> f64 {
    let exact = |rate: f64| {
        if (rate - 23.976).abs() < 0.001 {
            24_000.0 / 1001.0
        } else {
            rate
        }
    };
    match drift::frame_rates_for(ratio) {
        Some((from, to)) => exact(from) / exact(to),
        None => ratio,
    }
}

/// A stretch Muxo can do: inside [`RATIO_RANGE`], and not 1 (that is moving only).
pub fn check_speed(speed: &SpeedChange) -> Result<(), AppError> {
    if !speed.ratio.is_finite() || !RATIO_RANGE.contains(&speed.ratio) {
        return Err(AppError::InvalidInput(format!(
            "A track can be stretched by a factor from {} to {}, not {:.5}.",
            RATIO_RANGE.start(),
            RATIO_RANGE.end(),
            speed.ratio
        )));
    }
    if (speed.ratio - 1.0).abs() < 1e-9 {
        return Err(AppError::InvalidInput(
            "A factor of 1 does not stretch the track; add it without stretching.".to_owned(),
        ));
    }
    Ok(())
}

/// The format can hold a track of `channels`: AC-3 has at most 6.
pub fn check_channels(format: StretchFormat, channels: Option<u32>) -> Result<(), AppError> {
    match (format, channels) {
        (StretchFormat::Ac3, Some(n)) if n > 6 => Err(AppError::InvalidInput(format!(
            "AC-3 holds at most 6 channels, the track has {n}. Choose FLAC or Opus."
        ))),
        _ => Ok(()),
    }
}

/// ffmpeg's filter: the track on the file's time line, as it was measured
/// (`aresample=async=1:first_pts=0`, D141), then stretched. With Rubber Band the timing is exact
/// (D174); without it, Resample rounds the sample rate (a few ms over hours) and Keep pitch takes
/// `atempo`.
pub fn stretch_filter(speed: &SpeedChange, rubberband: bool, channels: Option<u32>) -> String {
    let tempo = format!("{:.12}", 1.0 / speed.ratio);
    let stretch = match (speed.pitch, rubberband) {
        (PitchMode::Resample, true) => format!("rubberband=tempo={tempo}:pitch={tempo}"),
        (PitchMode::Resample, false) => format!(
            "aresample=48000,asetrate={},aresample=48000",
            (48_000.0 / speed.ratio).round() as u32
        ),
        (PitchMode::KeepPitch, true) => format!("rubberband=tempo={tempo}:channels=together"),
        (PitchMode::KeepPitch, false) => format!("atempo={tempo}"),
    };
    let mut filter = format!("aresample=async=1:first_pts=0,{stretch}");
    // libopus takes 5.1 and 7.1, not their "side" forms: the channels are only named anew.
    if speed.format == StretchFormat::Opus {
        match channels {
            Some(6) => filter.push_str(",channelmap=channel_layout=5.1"),
            Some(8) => filter.push_str(",channelmap=channel_layout=7.1"),
            _ => {}
        }
    }
    filter
}

/// ffmpeg's arguments to stretch track `id` of `other` into `output` (Matroska audio), reporting
/// how far it is on stdout (`-progress`). The track keeps its language and name.
pub fn stretch_arguments(
    other: &Path,
    id: u32,
    speed: &SpeedChange,
    rubberband: bool,
    channels: Option<u32>,
    output: &Path,
) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![
        "-nostdin".into(),
        "-v".into(),
        "error".into(),
        "-nostats".into(),
        "-progress".into(),
        "pipe:1".into(),
        "-y".into(),
        "-i".into(),
        other.into(),
        "-map".into(),
        format!("0:{id}").into(),
        "-vn".into(),
        "-sn".into(),
        "-dn".into(),
        "-af".into(),
        stretch_filter(speed, rubberband, channels).into(),
    ];
    let codec: Vec<String> = match speed.format {
        StretchFormat::Flac => ["flac", "-sample_fmt", "s32", "-bits_per_raw_sample", "24"]
            .map(str::to_owned)
            .to_vec(),
        StretchFormat::Ac3 => {
            let rate = if channels.unwrap_or(2) > 2 {
                "640k"
            } else {
                "256k"
            };
            vec!["ac3".to_owned(), "-b:a".to_owned(), rate.to_owned()]
        }
        StretchFormat::Opus => vec![
            "libopus".to_owned(),
            "-b:a".to_owned(),
            format!("{}k", 96 * channels.unwrap_or(2).max(1)),
        ],
    };
    args.push("-c:a".into());
    args.extend(codec.into_iter().map(OsString::from));
    args.extend(["-f".into(), "matroska".into(), output.into()]);
    args
}

/// ffmpeg, and whether it has the `rubberband` filter (D174).
pub struct Stretcher<'a> {
    pub locator: &'a ToolLocator,
    pub ffmpeg: PathBuf,
    pub rubberband: bool,
}

impl<'a> Stretcher<'a> {
    /// Finds ffmpeg and asks it for its filters; a build without Rubber Band stretches all the
    /// same ([`stretch_filter`]).
    pub fn find(locator: &'a ToolLocator) -> Result<Stretcher<'a>, AppError> {
        let ffmpeg = locator.find(&tools::FFMPEG)?;
        let rubberband = has_filter(&ffmpeg, "rubberband");
        if !rubberband {
            log::info!(
                "{} has no rubberband filter: stretching rounds the rate or takes atempo",
                ffmpeg.display()
            );
        }
        Ok(Stretcher {
            locator,
            ffmpeg,
            rubberband,
        })
    }
}

/// Whether `ffmpeg -filters` lists `name`; `false` when ffmpeg does not answer.
fn has_filter(ffmpeg: &Path, name: &str) -> bool {
    match platform::run(
        ffmpeg,
        ["-hide_banner", "-filters"],
        std::time::Duration::from_secs(15),
    ) {
        Ok(output) => filters_list(&String::from_utf8_lossy(&output.stdout), name),
        Err(e) => {
            log::warn!("ffmpeg did not list its filters: {e}");
            false
        }
    }
}

/// Whether the text of `ffmpeg -filters` (" .. rubberband  A->A  Apply …") lists `name`.
fn filters_list(text: &str, name: &str) -> bool {
    text.lines()
        .any(|line| line.split_whitespace().nth(1) == Some(name))
}

/// Deletes a file when dropped: the stretched track goes however the merge ends.
struct RemovedAfter(PathBuf);

impl Drop for RemovedAfter {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Stretches the request's track into `output` ([`stretch_arguments`]), reporting how far it is
/// (0 to 1) when ffprobe knows the length. A failure or a cancel removes `output`.
fn stretch_track(
    stretcher: &Stretcher<'_>,
    request: &MergeRequest,
    speed: &SpeedChange,
    channels: Option<u32>,
    output: &Path,
    cancel: Option<&AtomicBool>,
    mut progress: impl FnMut(f64),
) -> Result<(), AppError> {
    let other = Path::new(&request.other);
    let id = request.other_track;
    let length_us = crate::sync::video_length_us(other, stretcher.locator, cancel)?
        .map(|length| length * speed.ratio);
    let args = stretch_arguments(other, id, speed, stretcher.rubberband, channels, output);
    let run = platform::run_streaming_with(
        &stretcher.ffmpeg,
        &args,
        &[],
        platform::Streams::Stdout,
        cancel,
        |line| {
            if let Some(fraction) =
                length_us.and_then(|length| crate::sync::cut_progress(line, length))
            {
                progress(fraction);
            }
        },
    );
    let output_run = run.inspect_err(|_| {
        let _ = fs::remove_file(output);
    })?;
    if output_run.exit_code != Some(0) || !output.is_file() {
        let _ = fs::remove_file(output);
        let errors = platform::ProcessOutput {
            stdout: Vec::new(),
            ..output_run
        };
        return Err(AppError::ToolFailed(format!(
            "ffmpeg could not stretch the audio track: {}",
            errors.messages()
        )));
    }
    Ok(())
}

/// How the window names a stretch: "stretched 23.976 → 25 fps (Resample, FLAC)".
pub fn stretch_words(speed: &SpeedChange, rubberband: bool) -> String {
    let by = match drift::frame_rates_for(speed.ratio) {
        Some((from, to)) => format!("{from} → {to} fps"),
        None => format!("×{:.5}", speed.ratio),
    };
    let pitch = match (speed.pitch, rubberband) {
        (PitchMode::Resample, true) => "Resample",
        (PitchMode::Resample, false) => "Resample without Rubber Band",
        (PitchMode::KeepPitch, true) => "Keep pitch",
        (PitchMode::KeepPitch, false) => "Keep pitch with atempo, as ffmpeg has no Rubber Band",
    };
    let format = match speed.format {
        StretchFormat::Flac => "FLAC",
        StretchFormat::Ac3 => "AC-3",
        StretchFormat::Opus => "Opus",
    };
    format!("stretched {by} ({pitch}, {format})")
}

/// Where the reference waits while the new file takes its name: `Name.muxo-<tag>.original.mkv`.
pub fn original_path(reference: &Path, tag: &str) -> PathBuf {
    let stem = reference.file_stem().map_or_else(
        || "original".to_owned(),
        |s| s.to_string_lossy().into_owned(),
    );
    reference.with_file_name(format!("{stem}.muxo-{tag}.original.mkv"))
}

/// Where the new track goes among the reference's tracks: after its last audio track, else after
/// its last video track, else first. mkvmerge on its own puts it there too, before the
/// subtitles, but `--track-order` sets it, so the check of the written file knows where to look
/// (D142 addendum).
pub fn new_track_place(reference_tracks: &[Track]) -> usize {
    let after = |kind: TrackKind| {
        reference_tracks
            .iter()
            .rposition(|t| t.kind == kind)
            .map(|i| i + 1)
    };
    after(TrackKind::Audio)
        .or_else(|| after(TrackKind::Video))
        .unwrap_or(0)
}

/// `--track-order`'s value: the reference's tracks (file 0) in their order, `other_track` (file 1)
/// at [`new_track_place`].
fn track_order(reference_tracks: &[Track], other_track: u32) -> String {
    let mut order: Vec<String> = reference_tracks
        .iter()
        .map(|t| format!("0:{}", t.id))
        .collect();
    order.insert(
        new_track_place(reference_tracks),
        format!("1:{other_track}"),
    );
    order.join(",")
}

/// mkvmerge's arguments: everything of the reference as it is, then only `other_track` of the
/// other file, moved, with its language and name, after the reference's audio tracks. The new
/// track is never the default: the reference keeps its flags, and which track is the default is
/// for the rules of Main to decide (D142 addendum). Without the flag set, mkvmerge would take it
/// from the other file, and a track that is the default there would make a second default.
pub fn arguments(
    request: &MergeRequest,
    language: Option<&LanguageTag>,
    reference_tracks: &[Track],
    output: &Path,
) -> Vec<OsString> {
    arguments_for(
        request,
        language,
        reference_tracks,
        output,
        Path::new(&request.other),
        request.other_track,
    )
}

/// [`arguments`] with the track taken from `source`, track `id`: the stretched file (track 0)
/// instead of the other file (D174).
fn arguments_for(
    request: &MergeRequest,
    language: Option<&LanguageTag>,
    reference_tracks: &[Track],
    output: &Path,
    source: &Path,
    id: u32,
) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![
        "--gui-mode".into(),
        "-o".into(),
        output.into(),
        "--track-order".into(),
        track_order(reference_tracks, id).into(),
    ];
    args.push(request.reference.clone().into());
    for option in [
        "--no-video",
        "--no-subtitles",
        "--no-chapters",
        "--no-attachments",
        "--no-global-tags",
        "--no-buttons",
    ] {
        args.push(option.into());
    }
    args.push("--audio-tracks".into());
    args.push(id.to_string().into());
    args.push("--sync".into());
    args.push(format!("{id}:{}", request.offset_ms).into());
    if let Some(language) = language {
        args.push("--language".into());
        args.push(format!("{id}:{}", language.as_str()).into());
    }
    if let Some(name) = request.name.as_deref() {
        args.push("--track-name".into());
        args.push(format!("{id}:{name}").into());
    }
    args.push("--default-track-flag".into());
    args.push(format!("{id}:0").into());
    args.push(source.into());
    args
}

/// Why the written file is not what was asked for; `None` when it is: the reference's tracks in
/// their order, with the new audio track and its language and name at [`new_track_place`].
pub fn check_written(
    request: &MergeRequest,
    language: Option<&LanguageTag>,
    reference_tracks: &[Track],
    written: &[Track],
) -> Option<String> {
    if written.len() != reference_tracks.len() + 1 {
        return Some(format!(
            "it has {} tracks instead of {}",
            written.len(),
            reference_tracks.len() + 1
        ));
    }
    let place = new_track_place(reference_tracks);
    let (before, rest) = written.split_at(place);
    let Some((added, after)) = rest.split_first() else {
        return Some("the added track is missing".to_owned());
    };
    let kinds_kept = reference_tracks
        .iter()
        .zip(before.iter().chain(after))
        .all(|(was, now)| was.kind == now.kind && was.codec == now.codec);
    if !kinds_kept {
        return Some("the tracks of the reference changed".to_owned());
    }
    if added.kind != TrackKind::Audio {
        return Some("the added track is not an audio track".to_owned());
    }
    if let Some(wanted) = language {
        let found = added
            .language_ietf
            .as_deref()
            .or(added.language.as_deref())
            .and_then(LanguageTag::parse);
        if found.as_ref() != Some(wanted) {
            return Some(format!(
                "the added track has the language {} instead of {}",
                found.as_ref().map_or("none", LanguageTag::as_str),
                wanted.as_str()
            ));
        }
    }
    if let Some(name) = request.name.as_deref()
        && added.name.as_deref().unwrap_or_default() != name
    {
        return Some(format!(
            "the added track is named \"{}\" instead of \"{name}\"",
            added.name.as_deref().unwrap_or_default()
        ));
    }
    None
}

/// What a finished merge left behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeOutcome {
    /// The new file (with [`MergeTarget::ReplaceSource`] the reference's path).
    pub output: PathBuf,
    /// mkvmerge's warnings (exit code 1: written, but something was odd).
    pub warnings: Option<String>,
    /// The original, when it did not go to the Recycle Bin and stays beside the file.
    pub kept_original: Option<KeptOriginal>,
    /// Where the new track went among the reference's tracks ([`new_track_place`]).
    pub added_at: usize,
    /// How the track was stretched ([`stretch_words`]), if it was.
    pub stretched: Option<String>,
}

/// An original that stays beside the new file, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptOriginal {
    pub path: PathBuf,
    pub why: NotRecycled,
}

/// Why an original did not go to the Recycle Bin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotRecycled {
    /// On a network drive there is no Recycle Bin, and deleting there is final (D58).
    NetworkDrive,
    /// The Recycle Bin refused it.
    Failed(String),
}

/// Puts files into the Recycle Bin; tests pass their own.
pub type Trash = dyn Fn(&Path) -> Result<(), NotRecycled> + Send + Sync;

/// The Recycle Bin of the system: Windows' own, the freedesktop trash on Linux (as D58). On a
/// network drive (in doubt too) the original stays: deleting there would be final.
pub fn recycle(path: &Path) -> Result<(), NotRecycled> {
    recycle_with(path, platform::is_network_path, |p| {
        trash::delete(p).map_err(|e| e.to_string())
    })
}

/// [`recycle`] with the network check and the deleting passed in.
pub fn recycle_with(
    path: &Path,
    is_network: impl FnOnce(&Path) -> bool,
    delete: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), NotRecycled> {
    if is_network(path) {
        return Err(NotRecycled::NetworkDrive);
    }
    delete(path).map_err(NotRecycled::Failed)
}

/// One merge, start to end; see [`merge`].
pub struct Merge<'a> {
    pub mkvmerge: &'a Path,
    pub params: &'a MergeParams,
    pub trash: &'a dyn Fn(&Path) -> Result<(), NotRecycled>,
    /// ffmpeg for a request with [`MergeRequest::speed`]; `None` refuses one.
    pub stretch: Option<&'a Stretcher<'a>>,
}

fn io(path: &Path, e: &std::io::Error) -> AppError {
    AppError::Io(format!("{}: {e}.", path.display()))
}

/// The original of an earlier try is still beside `reference`: the swap was done then, so another
/// one would replace the only copy of the user's file (D218). A name that cannot be checked counts
/// as taken.
fn check_original_free(reference: &Path, original: &Path) -> Result<(), AppError> {
    match original.try_exists() {
        Ok(false) => Ok(()),
        Ok(true) => Err(AppError::InvalidState(format!(
            "{} was already replaced by an earlier try of this job; its original is still there as {}. Nothing was changed.",
            file_name(reference),
            file_name(original)
        ))),
        Err(e) => Err(io(original, &e)),
    }
}

/// Puts the written `partial` in the place of `reference`: the reference is renamed to
/// `original` first. When the new file cannot take its place, the original is renamed back and
/// `partial` goes; when even that fails, both stay and the message names them.
fn swap_in(partial: &Path, reference: &Path, original: &Path) -> Result<(), AppError> {
    // A rename replaces what has the name.
    check_original_free(reference, original).inspect_err(|_| remux::remove_partial(partial))?;
    fs::rename(reference, original).map_err(|e| {
        remux::remove_partial(partial);
        io(reference, &e)
    })?;
    if let Err(e) = fs::rename(partial, reference) {
        return Err(match fs::rename(original, reference) {
            Ok(()) => {
                remux::remove_partial(partial);
                AppError::Io(format!(
                    "The new file could not take the place of {}: {e}. The original is unchanged.",
                    reference.display()
                ))
            }
            // Neither name could be fixed: both files stay, and the message names them.
            Err(back) => AppError::Io(format!(
                "The new file could not take the place of {} ({e}), and the original could not be put back ({back}). The original is {}, the new file {}.",
                reference.display(),
                original.display(),
                partial.display()
            )),
        });
    }
    Ok(())
}

/// Writes the file into the partial file, checks it ([`check_written`]) and then names it: a free
/// name in the output folder, or the reference's (the reference renamed to
/// [`original_path`] first, then to the Recycle Bin). Any failure before the swap deletes the
/// partial file and leaves the reference as it was; a failed swap puts the reference back.
pub fn merge(
    merge: &Merge<'_>,
    cancel: Option<&AtomicBool>,
    mut progress: impl FnMut(f64),
) -> Result<MergeOutcome, AppError> {
    let Merge {
        mkvmerge,
        params,
        trash,
        stretch,
    } = *merge;
    let request = &params.request;
    let reference = Path::new(&request.reference);
    let other = Path::new(&request.other);
    let output_dir = Path::new(&params.output_dir);
    let partial = params.partial();
    let language = request
        .language
        .as_deref()
        .map(LanguageTag::from_input_to_write)
        .transpose()?;
    if request.target == MergeTarget::ReplaceSource && !is_mkv(reference) {
        return Err(AppError::InvalidInput(
            "Only an MKV file can be replaced; write a new file instead.".to_owned(),
        ));
    }
    if !output_dir.is_dir() {
        return Err(AppError::Io(format!(
            "The output folder {} does not exist. Choose another one.",
            output_dir.display()
        )));
    }
    params.check_reference()?;
    // mkvmerge reads a file that breaks off to its end without a word (D226).
    matroska::check_complete(reference)?;
    matroska::check_complete(other)?;
    let reference_tracks = mkvmerge::identify_cancellable(mkvmerge, reference, cancel)?;
    let other_tracks = mkvmerge::identify_cancellable(mkvmerge, other, cancel)?;
    check_audio(&other_tracks, request.other_track, other)?;
    let channels = other_tracks
        .iter()
        .find(|t| t.id == request.other_track)
        .and_then(|t| t.channels);

    // A partial file of an earlier, interrupted try is replaced.
    remux::remove_partial(&partial);
    // Stretched first (D174): ffmpeg takes most of the time, mkvmerge the rest.
    let stretched = params.stretched();
    let _removed = RemovedAfter(stretched.clone());
    let (source, source_id, share, stretched_words) = match &request.speed {
        Some(speed) => {
            check_speed(speed)?;
            check_channels(speed.format, channels)?;
            let speed = &SpeedChange {
                ratio: exact_ratio(speed.ratio),
                ..*speed
            };
            let stretcher = stretch.ok_or_else(|| {
                AppError::Internal("Stretching the track needs ffmpeg.".to_owned())
            })?;
            stretch_track(
                stretcher,
                request,
                speed,
                channels,
                &stretched,
                cancel,
                |fraction| progress(fraction * STRETCH_SHARE),
            )?;
            (
                stretched.as_path(),
                0,
                STRETCH_SHARE,
                Some(stretch_words(speed, stretcher.rubberband)),
            )
        }
        None => (other, request.other_track, 0.0, None),
    };
    let args = arguments_for(
        request,
        language.as_ref(),
        &reference_tracks,
        &partial,
        source,
        source_id,
    );
    let output = platform::run_streaming(mkvmerge, &args, cancel, |line| {
        if let Some(p) = remux::progress_of(line) {
            progress(share + p * (1.0 - share));
        }
    })
    .inspect_err(|_| remux::remove_partial(&partial))?;
    let code = match output.exit_code {
        Some(code @ (0 | 1)) if partial.is_file() => code,
        _ => {
            remux::remove_partial(&partial);
            let reason = remux::messages(&output.stdout).unwrap_or_else(|| output.messages());
            return Err(AppError::ToolFailed(format!(
                "mkvmerge could not add the track: {reason}"
            )));
        }
    };
    let warnings = (code == 1)
        .then(|| remux::messages(&output.stdout))
        .flatten();

    // Checked before it takes any name: a wrong file never replaces the reference.
    let written = mkvmerge::identify_cancellable(mkvmerge, &partial, cancel)
        .inspect_err(|_| remux::remove_partial(&partial))?;
    if let Some(problem) = check_written(request, language.as_ref(), &reference_tracks, &written) {
        remux::remove_partial(&partial);
        return Err(AppError::ToolFailed(format!(
            "The written file is not as asked: {problem}. Nothing was changed."
        )));
    }
    let added_at = new_track_place(&reference_tracks);

    match request.target {
        MergeTarget::NewFile => {
            let target = remux::move_into_free_name(&partial, output_dir, &new_file_stem(request))?;
            Ok(MergeOutcome {
                output: target,
                warnings,
                kept_original: None,
                added_at,
                stretched: stretched_words,
            })
        }
        MergeTarget::ReplaceSource => {
            let original = params.original();
            swap_in(&partial, reference, &original)?;
            let kept_original = match trash(&original) {
                Ok(()) => None,
                Err(why) => {
                    match &why {
                        NotRecycled::NetworkDrive => log::info!(
                            "{} stays: it is on a network drive, without a Recycle Bin",
                            original.display()
                        ),
                        NotRecycled::Failed(e) => log::warn!(
                            "{} could not be moved to the Recycle Bin: {e}",
                            original.display()
                        ),
                    }
                    Some(KeptOriginal {
                        path: original,
                        why,
                    })
                }
            };
            Ok(MergeOutcome {
                output: reference.to_path_buf(),
                warnings,
                kept_original,
                added_at,
                stretched: stretched_words,
            })
        }
    }
}

/// The name of a new file without `.mkv`: the reference's, with `.merged` beside it.
pub fn new_file_stem(request: &MergeRequest) -> String {
    let stem = Path::new(&request.reference)
        .file_stem()
        .map_or_else(|| "output".to_owned(), |s| s.to_string_lossy().into_owned());
    if request.folder == NewFileFolder::BesideReference {
        format!("{stem}.merged")
    } else {
        stem
    }
}

fn is_mkv(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("mkv"))
}

/// `id` is an audio track of `file` (its tracks `tracks`).
pub fn check_audio(tracks: &[Track], id: u32, file: &Path) -> Result<(), AppError> {
    let name = file.file_name().map_or_else(
        || file.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    match tracks.iter().find(|t| t.id == id) {
        Some(track) if track.kind == TrackKind::Audio => Ok(()),
        Some(_) => Err(AppError::InvalidInput(format!(
            "Track {id} of {name} is not an audio track."
        ))),
        None => Err(AppError::InvalidInput(format!("{name} has no track {id}."))),
    }
}

/// Puts the reference back when the app stopped between the two renames: its name is free and
/// the original is still there. The partial file goes.
pub fn recover_files(params: &MergeParams) {
    remux::remove_partial(&params.partial());
    let _ = fs::remove_file(params.stretched());
    if params.request.target != MergeTarget::ReplaceSource {
        return;
    }
    let reference = Path::new(&params.request.reference);
    let original = params.original();
    if original.is_file() {
        put_back(&original, reference, reference.try_exists());
    }
}

/// Renames `original` back to `reference` only when the query `reference_there` said for sure
/// that the name is free. When it is taken, the swap was done and both files stay (ta09 B6); when
/// the query failed, both stay too: the rename would replace a new file that is there (DS B8).
fn put_back(original: &Path, reference: &Path, reference_there: std::io::Result<bool>) {
    match reference_there {
        Ok(false) => match fs::rename(original, reference) {
            Ok(()) => log::info!("{} was put back after a stop.", reference.display()),
            Err(e) => log::warn!(
                "{} could not be put back after a stop: {e}",
                reference.display()
            ),
        },
        Ok(true) => {}
        Err(e) => log::warn!(
            "Muxo could not check whether {} is there ({e}); the original stays as {}.",
            reference.display(),
            original.display()
        ),
    }
}

/// The folder the result is written in: the reference's when it is replaced (on the same drive,
/// so the swap is a rename), else the one of [`NewFileFolder`]. `output_dir` is the output folder
/// of the settings.
pub fn destination(request: &MergeRequest, output_dir: Option<&Path>) -> Result<PathBuf, AppError> {
    let beside = Path::new(&request.reference)
        .parent()
        .unwrap_or(Path::new("."))
        .to_path_buf();
    if request.target == MergeTarget::ReplaceSource {
        return Ok(beside);
    }
    match &request.folder {
        NewFileFolder::OutputFolder => output_dir.map(Path::to_path_buf).ok_or_else(|| {
            AppError::InvalidInput(
                "No output folder is set in Settings. Save beside the reference or in another folder."
                    .to_owned(),
            )
        }),
        NewFileFolder::BesideReference => Ok(beside),
        NewFileFolder::Chosen { path } => {
            let folder = PathBuf::from(path);
            if folder.is_dir() {
                Ok(folder)
            } else {
                Err(AppError::Io(format!(
                    "The folder {} was not found. Choose another one.",
                    folder.display()
                )))
            }
        }
    }
}

/// The two files of `request` and the folder chosen for a new file, asked without stalling
/// (D114, D161 for the merge): a server that is off is reported within seconds instead of holding
/// up the caller until the system gives up. `offline_server` names the server a path is on when
/// it is known to be off. Run before [`enqueue`], away from the main thread.
pub fn check_reachable(
    request: &MergeRequest,
    offline_server: impl Fn(&Path) -> Option<String>,
) -> Result<(), AppError> {
    for path in [&request.reference, &request.other] {
        let path = Path::new(path);
        reach::check_path(path, offline_server(path))?;
    }
    if request.target == MergeTarget::NewFile
        && let NewFileFolder::Chosen { path } = &request.folder
    {
        let folder = Path::new(path);
        reach::check_folder(folder, offline_server(folder))?;
    }
    Ok(())
}

/// Queues a merge: refused while the reference waits for or is in a remux, Quick-Edit or merge.
/// `output_dir` is the output folder of the settings ([`destination`]).
pub fn enqueue(
    jobs: &JobManager,
    request: MergeRequest,
    output_dir: Option<&Path>,
) -> Result<u32, AppError> {
    remux::ensure_not_remuxing(&jobs.active_jobs(), &request.reference)?;
    if let Some(language) = request.language.as_deref() {
        LanguageTag::from_input_to_write(language)?;
    }
    if let Some(speed) = &request.speed {
        check_speed(speed)?;
    }
    let reference = Path::new(&request.reference);
    if !reference.is_file() {
        return Err(AppError::Io(format!(
            "{} was not found.",
            reference.display()
        )));
    }
    if !Path::new(&request.other).is_file() {
        return Err(AppError::Io(format!("{} was not found.", request.other)));
    }
    if request.target == MergeTarget::ReplaceSource && !is_mkv(reference) {
        return Err(AppError::InvalidInput(
            "Only an MKV file can be replaced; write a new file instead.".to_owned(),
        ));
    }
    let output_dir = destination(&request, output_dir)?;
    let name = file_name(reference);
    let title = format!("Add audio to {name}");
    let params = MergeParams {
        output_dir: output_dir.to_string_lossy().into_owned(),
        tag: remux::unique_tag(),
        reference_stamp: FileStamp::of(reference),
        request,
    };
    let subject = params.request.reference.clone();
    jobs.enqueue(JOB_KIND, &title, Some(&subject), &params)
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// What the window says once a merge succeeded: where the new file is, or that the reference has
/// the track, then an original left behind and mkvmerge's warnings.
pub fn finished_message(target: MergeTarget, outcome: &MergeOutcome) -> String {
    let file = file_name(&outcome.output);
    let mut message = match target {
        MergeTarget::NewFile => format!(
            "Saved as {file} in {}.",
            outcome.output.parent().unwrap_or(Path::new(".")).display()
        ),
        MergeTarget::ReplaceSource => format!("{file} now has the new audio track."),
    };
    if let Some(stretched) = &outcome.stretched {
        message.push_str(&format!(" The track was {stretched}."));
    }
    if let Some(kept) = &outcome.kept_original {
        let name = file_name(&kept.path);
        message.push_str(&match kept.why {
            NotRecycled::NetworkDrive => format!(
                " The original stays as {name}: on a network drive there is no Recycle Bin."
            ),
            NotRecycled::Failed(_) => {
                format!(" The original could not be moved to the Recycle Bin and stays as {name}.")
            }
        });
    }
    if let Some(warnings) = &outcome.warnings {
        message.push_str(&format!(" mkvmerge warned: {warnings}"));
    }
    message
}

/// The `audio-merge` job kind.
pub struct MergeKind {
    library: Arc<Mutex<Library>>,
    tools: Arc<ToolLocator>,
    notify: Arc<dyn Fn() + Send + Sync>,
    trash: Arc<Trash>,
    /// The audio a sync cut out (D122) and the tracks decoded for lining up (D141): a replaced
    /// file's go.
    audio_caches: Vec<PathBuf>,
}

impl MergeKind {
    pub fn new(
        library: Arc<Mutex<Library>>,
        tools: Arc<ToolLocator>,
        notify: Arc<dyn Fn() + Send + Sync>,
        trash: Arc<Trash>,
        audio_caches: Vec<PathBuf>,
    ) -> Self {
        MergeKind {
            library,
            tools,
            notify,
            trash,
            audio_caches,
        }
    }
}

impl JobKind for MergeKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    /// It writes the user's files: one after the other, as remuxes (D132).
    fn lane(&self) -> Lane {
        Lane::Write
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let params: MergeParams = serde_json::from_value(params.clone())
            .map_err(|e| AppError::Internal(format!("Invalid merge parameters: {e}.")))?;
        context.check_cancelled()?;
        let mkvmerge = self.tools.find(&mkvmerge::TOOL)?;
        let stretcher = match params.request.speed {
            Some(_) => Some(Stretcher::find(&self.tools)?),
            None => None,
        };
        let reference = PathBuf::from(&params.request.reference);
        let name = file_name(&reference);
        let report = |fraction: f64, message: &str| {
            if let Err(e) = context.progress(Some(fraction), message) {
                log::warn!("Storing the progress of job {} failed: {e}", context.id());
            }
        };
        let doing = if params.request.speed.is_some() {
            "Stretching and adding the audio track to"
        } else {
            "Adding the audio track to"
        };
        report(0.0, &format!("{doing} {name}…"));
        let mut last_percent = 0;
        let outcome = merge(
            &Merge {
                mkvmerge: &mkvmerge,
                params: &params,
                trash: self.trash.as_ref(),
                stretch: stretcher.as_ref(),
            },
            Some(context.cancel_flag()),
            // Every report writes the database: once per percent is enough.
            |fraction| {
                let percent = (fraction * 100.0).round() as u32;
                if percent != last_percent {
                    last_percent = percent;
                    report(fraction, &format!("{doing} {name}… {percent} %"));
                }
            },
        )?;

        if params.request.target == MergeTarget::ReplaceSource {
            // The file changed: what was kept of its audio is stale.
            for dir in &self.audio_caches {
                crate::sync::forget_audio(dir, &reference);
                crate::audio_align::forget(dir, &reference);
            }
            let listed = library::lock(&self.library)
                .file(&params.request.reference)
                .is_some();
            if listed {
                // Analysed again, so its tracks and proposal show the new track; the user's
                // changes move with their tracks (D141 addendum).
                let tools = AnalysisTools::find(&self.tools);
                let stamp = FileStamp::of(&reference);
                let result = analysis::analyze_file(&tools, &reference, None);
                {
                    let mut library = library::lock(&self.library);
                    library.set_result_after_merge(&reference, result, stamp, outcome.added_at);
                }
                (self.notify)();
            }
        }

        context.finish(
            &finished_message(params.request.target, &outcome),
            Some(JobOutcome::AudioMerged {
                path: outcome.output.to_string_lossy().into_owned(),
            }),
        )
    }

    /// The app stopped during the merge: the partial file goes, and a reference caught between
    /// the two renames is put back. In the background (D161): the reference may be on a server
    /// that is off.
    fn recover(&self, params: &serde_json::Value) -> Result<(), AppError> {
        if let Ok(params) = serde_json::from_value::<MergeParams>(params.clone()) {
            crate::jobs::clean_up_in_background("audio-merge-cleanup", move || {
                recover_files(&params);
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mkvmerge::TrackFlags;

    fn track(id: u32, kind: TrackKind, default: bool) -> Track {
        Track {
            id,
            kind,
            codec: "AC-3".to_owned(),
            language: Some("eng".to_owned()),
            language_ietf: Some("en".to_owned()),
            name: None,
            channels: Some(2),
            flags: TrackFlags {
                default,
                forced: false,
                enabled: true,
                hearing_impaired: false,
                visual_impaired: false,
                commentary: false,
                original: false,
            },
            cues: None,
            cues_estimated: false,
            frame_duration_ns: None,
            audio_profile: None,
            number: None,
            external: None,
        }
    }

    fn request() -> MergeRequest {
        MergeRequest {
            reference: "ref.mkv".to_owned(),
            other: "dub.ac3".to_owned(),
            other_track: 0,
            offset_ms: -1250,
            language: Some("ger".to_owned()),
            name: Some("Deutsch".to_owned()),
            target: MergeTarget::NewFile,
            folder: NewFileFolder::OutputFolder,
            speed: None,
        }
    }

    /// A file or a chosen folder on a server that does not answer (D161 for the merge): refused
    /// within seconds, not after the system gave up. 192.0.2.1 is a test address nobody answers.
    #[cfg(windows)]
    #[test]
    fn a_merge_with_a_place_on_a_server_that_does_not_answer_is_refused_at_once() {
        let local =
            std::env::temp_dir().join(format!("muxo-test-merge-reach-{}", std::process::id()));
        fs::create_dir_all(&local).unwrap();
        let file = local.join("ref.mkv");
        fs::write(&file, "").unwrap();
        let file = file.to_string_lossy().into_owned();
        let unreachable = r"\\192.0.2.1\films\a.mkv".to_owned();

        let cases = [
            MergeRequest {
                reference: unreachable.clone(),
                other: file.clone(),
                ..request()
            },
            MergeRequest {
                reference: file.clone(),
                other: unreachable,
                ..request()
            },
            MergeRequest {
                reference: file.clone(),
                other: file.clone(),
                folder: NewFileFolder::Chosen {
                    path: r"\\192.0.2.1\films".to_owned(),
                },
                ..request()
            },
        ];
        for case in cases {
            let start = std::time::Instant::now();
            let result = check_reachable(&case, |_| None);
            let took = start.elapsed();
            assert!(
                took < std::time::Duration::from_secs(4),
                "it waited {took:?}"
            );
            assert!(
                matches!(&result, Err(AppError::Io(m)) if m.contains("does not answer")),
                "{result:?}"
            );
        }
        // Reachable files and the output folder (checked by the job) pass.
        let fine = MergeRequest {
            reference: file.clone(),
            other: file,
            ..request()
        };
        assert!(check_reachable(&fine, |_| None).is_ok());
        let _ = fs::remove_dir_all(&local);
    }

    fn strings(args: &[OsString]) -> Vec<String> {
        args.iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn the_track_is_moved_and_named_and_the_reference_keeps_its_default() {
        let reference = [
            track(0, TrackKind::Video, true),
            track(1, TrackKind::Audio, true),
            track(2, TrackKind::Audio, false),
        ];
        let language = LanguageTag::parse("ger");
        let args = strings(&arguments(
            &request(),
            language.as_ref(),
            &reference,
            Path::new("out.mkv"),
        ));
        assert_eq!(
            args,
            [
                "--gui-mode",
                "-o",
                "out.mkv",
                "--track-order",
                "0:0,0:1,0:2,1:0",
                "ref.mkv",
                "--no-video",
                "--no-subtitles",
                "--no-chapters",
                "--no-attachments",
                "--no-global-tags",
                "--no-buttons",
                "--audio-tracks",
                "0",
                "--sync",
                "0:-1250",
                "--language",
                "0:de",
                "--track-name",
                "0:Deutsch",
                "--default-track-flag",
                "0:0",
                "dub.ac3",
            ]
        );
    }

    #[test]
    fn without_choices_the_track_keeps_its_own() {
        let request = MergeRequest {
            language: None,
            name: None,
            other_track: 2,
            offset_ms: 480,
            ..request()
        };
        let args = strings(&arguments(
            &request,
            None,
            &[track(1, TrackKind::Audio, true)],
            Path::new("out.mkv"),
        ));
        assert_eq!(
            args,
            [
                "--gui-mode",
                "-o",
                "out.mkv",
                "--track-order",
                "0:1,1:2",
                "ref.mkv",
                "--no-video",
                "--no-subtitles",
                "--no-chapters",
                "--no-attachments",
                "--no-global-tags",
                "--no-buttons",
                "--audio-tracks",
                "2",
                "--sync",
                "2:480",
                "--default-track-flag",
                "2:0",
                "dub.ac3",
            ]
        );
    }

    #[test]
    fn a_written_file_without_the_new_track_is_refused() {
        let reference = [
            track(0, TrackKind::Video, true),
            track(1, TrackKind::Audio, true),
        ];
        let language = LanguageTag::parse("ger");
        assert!(check_written(&request(), language.as_ref(), &reference, &reference).is_some());
        let mut added = track(2, TrackKind::Audio, true);
        added.language = Some("ger".to_owned());
        added.language_ietf = Some("de".to_owned());
        added.name = Some("Deutsch".to_owned());
        let mut written = reference.to_vec();
        written.push(added.clone());
        assert_eq!(
            check_written(&request(), language.as_ref(), &reference, &written),
            None
        );
        added.name = Some("German".to_owned());
        written[2] = added;
        assert!(
            check_written(&request(), language.as_ref(), &reference, &written)
                .is_some_and(|p| p.contains("named"))
        );
    }

    #[test]
    fn the_new_track_goes_after_the_last_audio_track() {
        use TrackKind::{Audio, Subtitles, Video};
        let of = |kinds: &[TrackKind]| -> Vec<Track> {
            kinds
                .iter()
                .enumerate()
                .map(|(i, kind)| track(u32::try_from(i).unwrap(), *kind, false))
                .collect()
        };
        assert_eq!(new_track_place(&of(&[Video, Audio, Audio, Subtitles])), 3);
        // Audio after subtitles (rare): still after the last audio track.
        assert_eq!(
            new_track_place(&of(&[Video, Audio, Subtitles, Audio, Subtitles])),
            4
        );
        assert_eq!(new_track_place(&of(&[Video, Subtitles])), 1);
        assert_eq!(new_track_place(&of(&[Subtitles])), 0);
        assert_eq!(
            track_order(&of(&[Video, Audio, Subtitles, Subtitles]), 2),
            "0:0,0:1,1:2,0:2,0:3"
        );
    }

    #[test]
    fn the_check_looks_for_the_new_track_before_the_subtitles() {
        let reference = [
            track(0, TrackKind::Video, true),
            track(1, TrackKind::Audio, true),
            track(2, TrackKind::Subtitles, false),
            track(3, TrackKind::Subtitles, false),
        ];
        let language = LanguageTag::parse("ger");
        let mut added = track(9, TrackKind::Audio, true);
        added.language = Some("ger".to_owned());
        added.language_ietf = Some("de".to_owned());
        added.name = Some("Deutsch".to_owned());
        // Where mkvmerge puts it with `--track-order` (and on its own): the file is as asked.
        let mut written = reference.to_vec();
        written.insert(2, added.clone());
        assert_eq!(
            check_written(&request(), language.as_ref(), &reference, &written),
            None
        );
        // Last, behind the subtitles: not where it was asked to go.
        let mut last = reference.to_vec();
        last.push(added);
        assert_eq!(
            check_written(&request(), language.as_ref(), &reference, &last).as_deref(),
            Some("the tracks of the reference changed")
        );
    }

    #[test]
    fn a_new_file_beside_the_reference_is_named_merged() {
        let beside = MergeRequest {
            reference: "/films/Film (2020).mkv".to_owned(),
            folder: NewFileFolder::BesideReference,
            ..request()
        };
        assert_eq!(new_file_stem(&beside), "Film (2020).merged");
        let elsewhere = MergeRequest {
            folder: NewFileFolder::OutputFolder,
            ..beside.clone()
        };
        assert_eq!(new_file_stem(&elsewhere), "Film (2020)");
    }

    #[test]
    fn the_folder_comes_from_the_choice() {
        let dir =
            std::env::temp_dir().join(format!("muxo-test-merge-folder-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let reference = dir.join("film.mkv");
        let base = MergeRequest {
            reference: reference.to_string_lossy().into_owned(),
            ..request()
        };
        let output = Path::new("/out");
        assert_eq!(destination(&base, Some(output)).unwrap(), output);
        // No output folder: refused, never written somewhere else.
        assert!(matches!(
            destination(&base, None),
            Err(AppError::InvalidInput(_))
        ));
        let beside = MergeRequest {
            folder: NewFileFolder::BesideReference,
            ..base.clone()
        };
        assert_eq!(destination(&beside, Some(output)).unwrap(), dir);
        let chosen = MergeRequest {
            folder: NewFileFolder::Chosen {
                path: dir.to_string_lossy().into_owned(),
            },
            ..base.clone()
        };
        assert_eq!(destination(&chosen, None).unwrap(), dir);
        let missing = MergeRequest {
            folder: NewFileFolder::Chosen {
                path: dir.join("gone").to_string_lossy().into_owned(),
            },
            ..base.clone()
        };
        assert!(matches!(destination(&missing, None), Err(AppError::Io(_))));
        // Replacing writes beside the reference, whatever the choice for a new file.
        let replace = MergeRequest {
            target: MergeTarget::ReplaceSource,
            ..base
        };
        assert_eq!(destination(&replace, Some(output)).unwrap(), dir);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_saved_request_without_a_folder_reads_as_the_output_folder() {
        let old = serde_json::json!({
            "reference": "/films/a.mkv",
            "other": "/films/b.ac3",
            "otherTrack": 0,
            "offsetMs": 0,
            "language": null,
            "name": null,
            "makeDefault": true,
            "target": "newFile"
        });
        let request: MergeRequest = serde_json::from_value(old).unwrap();
        assert_eq!(request.folder, NewFileFolder::OutputFolder);
    }

    #[test]
    fn the_message_says_where_the_new_file_is() {
        let outcome = MergeOutcome {
            output: PathBuf::from("/out/Film.mkv"),
            warnings: None,
            kept_original: None,
            added_at: 2,
            stretched: None,
        };
        let expected = format!("Saved as Film.mkv in {}.", Path::new("/out").display());
        assert_eq!(finished_message(MergeTarget::NewFile, &outcome), expected);
        let replaced = MergeOutcome {
            kept_original: Some(KeptOriginal {
                path: PathBuf::from("/films/Film.muxo-t.original.mkv"),
                why: NotRecycled::Failed("refused".to_owned()),
            }),
            warnings: Some("odd timestamps".to_owned()),
            ..outcome.clone()
        };
        assert_eq!(
            finished_message(MergeTarget::ReplaceSource, &replaced),
            "Film.mkv now has the new audio track. The original could not be moved to the Recycle Bin and stays as Film.muxo-t.original.mkv. mkvmerge warned: odd timestamps"
        );
        let on_network = MergeOutcome {
            kept_original: Some(KeptOriginal {
                path: PathBuf::from("/films/Film.muxo-t.original.mkv"),
                why: NotRecycled::NetworkDrive,
            }),
            ..outcome
        };
        assert_eq!(
            finished_message(MergeTarget::ReplaceSource, &on_network),
            "Film.mkv now has the new audio track. The original stays as Film.muxo-t.original.mkv: on a network drive there is no Recycle Bin."
        );
    }

    #[test]
    fn on_a_network_drive_the_original_does_not_go_to_the_recycle_bin() {
        let path = Path::new("/films/Film.muxo-t.original.mkv");
        let mut deleted = false;
        let result = recycle_with(
            path,
            |_| true,
            |_| {
                deleted = true;
                Ok(())
            },
        );
        assert_eq!(result, Err(NotRecycled::NetworkDrive));
        assert!(!deleted, "nothing may be deleted on a network drive");

        let mut deleted = Vec::new();
        let result = recycle_with(
            path,
            |_| false,
            |p| {
                deleted.push(p.to_path_buf());
                Ok(())
            },
        );
        assert_eq!(result, Ok(()));
        assert_eq!(deleted, [path]);

        let refused = recycle_with(path, |_| false, |_| Err("full".to_owned()));
        assert_eq!(refused, Err(NotRecycled::Failed("full".to_owned())));
    }

    #[test]
    fn the_original_waits_under_a_name_of_its_own() {
        assert_eq!(
            original_path(Path::new("/films/Film (2020).mkv"), "1a2b"),
            Path::new("/films/Film (2020).muxo-1a2b.original.mkv")
        );
    }

    #[test]
    fn a_stop_between_the_renames_puts_the_reference_back() {
        let dir =
            std::env::temp_dir().join(format!("muxo-test-merge-recover-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let reference = dir.join("film.mkv");
        let params = MergeParams {
            request: MergeRequest {
                reference: reference.to_string_lossy().into_owned(),
                target: MergeTarget::ReplaceSource,
                ..request()
            },
            output_dir: dir.to_string_lossy().into_owned(),
            tag: "t1".to_owned(),
            reference_stamp: None,
        };
        fs::write(params.original(), b"original").unwrap();
        fs::write(params.partial(), b"partial").unwrap();
        recover_files(&params);
        assert_eq!(fs::read(&reference).unwrap(), b"original");
        assert!(!params.original().exists());
        assert!(!params.partial().exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    fn swap_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("muxo-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The new file cannot take the place of the reference (here: it is gone): the reference is
    /// back under its name as it was, and nothing of the swap is left (ta09 B6).
    #[test]
    fn a_failed_swap_puts_the_reference_back_unchanged() {
        let dir = swap_dir("merge-swap-fails");
        let reference = dir.join("Film.mkv");
        let original = original_path(&reference, "t2");
        let partial = dir.join("Film.muxo-t2.partial.mkv");
        fs::write(&reference, b"the user's film").unwrap();

        let failed = swap_in(&partial, &reference, &original);
        assert!(
            matches!(&failed, Err(AppError::Io(m)) if m.ends_with("The original is unchanged.")),
            "{failed:?}"
        );
        assert_eq!(fs::read(&reference).unwrap(), b"the user's film");
        assert!(!original.exists());
        assert!(!partial.exists());

        // And the swap itself: the new file in the reference's place, the original beside it.
        fs::write(&partial, b"new").unwrap();
        swap_in(&partial, &reference, &original).unwrap();
        assert_eq!(fs::read(&reference).unwrap(), b"new");
        assert_eq!(fs::read(&original).unwrap(), b"the user's film");
        assert!(!partial.exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    /// The query for the reference's name failed after the swap (a share's hiccup): nothing is
    /// renamed, so the new file is not replaced by the original (DS B8). Taking the error for
    /// "not there", as `exists()` did, would put the original over it.
    #[test]
    fn a_failed_query_after_the_swap_leaves_both_files() {
        let dir = swap_dir("merge-recover-unchecked");
        let reference = dir.join("film.mkv");
        let original = original_path(&reference, "t4");
        fs::write(&reference, b"new").unwrap();
        fs::write(&original, b"original").unwrap();
        put_back(
            &original,
            &reference,
            Err(std::io::Error::other("the share did not answer")),
        );
        assert_eq!(fs::read(&reference).unwrap(), b"new");
        assert_eq!(fs::read(&original).unwrap(), b"original");
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Muxo stopped after the swap, before the Recycle Bin: the new file and the original both
    /// stay as they are; nothing is lost and the original stays visible (ta09 B6).
    #[test]
    fn a_stop_after_the_swap_leaves_both_files() {
        let dir = swap_dir("merge-recover-after-swap");
        let reference = dir.join("film.mkv");
        let params = MergeParams {
            request: MergeRequest {
                reference: reference.to_string_lossy().into_owned(),
                target: MergeTarget::ReplaceSource,
                ..request()
            },
            output_dir: dir.to_string_lossy().into_owned(),
            tag: "t3".to_owned(),
            reference_stamp: None,
        };
        fs::write(&reference, b"new").unwrap();
        fs::write(params.original(), b"original").unwrap();
        recover_files(&params);
        assert_eq!(fs::read(&reference).unwrap(), b"new");
        assert_eq!(fs::read(params.original()).unwrap(), b"original");
        fs::remove_dir_all(&dir).unwrap();
    }

    /// "Retry" after the swap, with the original still there (a network drive): it is the only copy
    /// of the user's file, so the swap refuses to replace it (D218).
    #[test]
    fn a_second_swap_never_replaces_the_original() {
        let dir = swap_dir("merge-swap-twice");
        let reference = dir.join("Film.mkv");
        let original = original_path(&reference, "t5");
        let partial = dir.join("Film.muxo-t5.partial.mkv");
        fs::write(&reference, b"with the dub").unwrap();
        fs::write(&original, b"the user's film").unwrap();
        fs::write(&partial, b"with the dub twice").unwrap();

        let refused = swap_in(&partial, &reference, &original);
        assert!(
            matches!(&refused, Err(AppError::InvalidState(m)) if m.contains("Film.muxo-t5.original.mkv")),
            "{refused:?}"
        );
        assert_eq!(fs::read(&reference).unwrap(), b"with the dub");
        assert_eq!(fs::read(&original).unwrap(), b"the user's film");
        assert!(!partial.exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Jobs queued by an older Muxo have no stamp; they still run.
    #[test]
    fn a_job_saved_before_the_stamp_is_read() {
        let mut saved = serde_json::to_value(MergeParams {
            request: request(),
            output_dir: "/films".to_owned(),
            tag: "t6".to_owned(),
            reference_stamp: None,
        })
        .unwrap();
        saved.as_object_mut().unwrap().remove("referenceStamp");
        let read: MergeParams = serde_json::from_value(saved).unwrap();
        assert_eq!(read.reference_stamp, None);
    }

    fn speed(ratio: f64, pitch: PitchMode, format: StretchFormat) -> SpeedChange {
        SpeedChange {
            ratio,
            pitch,
            format,
        }
    }

    const PAL: f64 = 25.0 / 23.976;

    #[test]
    fn a_measured_ratio_snaps_to_the_exact_one_of_its_frame_rates() {
        let exact = 25.0 * 1001.0 / 24_000.0;
        assert!((exact_ratio(1.04268) - exact).abs() < 1e-12);
        assert!((exact_ratio(24.0 / 25.0) - 0.96).abs() < 1e-12);
        assert!((exact_ratio(1.001) - 1001.0 / 1000.0).abs() < 1e-12);
        // No pair of frame rates: the ratio as measured.
        assert_eq!(exact_ratio(1.02), 1.02);
    }

    #[test]
    fn only_a_ratio_in_range_and_other_than_1_stretches() {
        let ok = |ratio| check_speed(&speed(ratio, PitchMode::Resample, StretchFormat::Flac));
        assert!(ok(PAL).is_ok());
        assert!(ok(0.96).is_ok());
        assert!(ok(1.0).is_err());
        assert!(ok(1.3).is_err());
        assert!(ok(0.7).is_err());
        assert!(ok(f64::NAN).is_err());
    }

    #[test]
    fn ac3_refuses_more_than_six_channels() {
        let refused = check_channels(StretchFormat::Ac3, Some(8)).unwrap_err();
        assert!(refused.to_string().contains("FLAC or Opus"), "{refused}");
        assert!(check_channels(StretchFormat::Ac3, Some(6)).is_ok());
        assert!(check_channels(StretchFormat::Flac, Some(8)).is_ok());
        assert!(check_channels(StretchFormat::Opus, Some(8)).is_ok());
        assert!(check_channels(StretchFormat::Ac3, None).is_ok());
    }

    #[test]
    fn the_filter_puts_the_track_on_its_time_line_then_stretches_it() {
        let tempo = format!("{:.12}", 1.0 / PAL);
        let flac = |pitch, rubberband| {
            stretch_filter(&speed(PAL, pitch, StretchFormat::Flac), rubberband, Some(2))
        };
        assert_eq!(
            flac(PitchMode::Resample, true),
            format!("aresample=async=1:first_pts=0,rubberband=tempo={tempo}:pitch={tempo}")
        );
        assert_eq!(
            flac(PitchMode::KeepPitch, true),
            format!("aresample=async=1:first_pts=0,rubberband=tempo={tempo}:channels=together")
        );
        // Without Rubber Band: the rate rounded, or atempo.
        assert_eq!(
            flac(PitchMode::Resample, false),
            "aresample=async=1:first_pts=0,aresample=48000,asetrate=46034,aresample=48000"
        );
        assert_eq!(
            flac(PitchMode::KeepPitch, false),
            format!("aresample=async=1:first_pts=0,atempo={tempo}")
        );
    }

    #[test]
    fn opus_gets_5_1_and_7_1_named_as_it_takes_them() {
        let opus = |channels| {
            stretch_filter(
                &speed(PAL, PitchMode::Resample, StretchFormat::Opus),
                true,
                channels,
            )
        };
        assert!(opus(Some(6)).ends_with(",channelmap=channel_layout=5.1"));
        assert!(opus(Some(8)).ends_with(",channelmap=channel_layout=7.1"));
        assert!(!opus(Some(2)).contains("channelmap"));
        let flac = stretch_filter(
            &speed(PAL, PitchMode::Resample, StretchFormat::Flac),
            true,
            Some(6),
        );
        assert!(!flac.contains("channelmap"));
    }

    #[test]
    fn the_encoder_follows_the_format_and_the_channels() {
        let args = |format, channels| {
            strings(&stretch_arguments(
                Path::new("dub.mkv"),
                2,
                &speed(PAL, PitchMode::Resample, format),
                true,
                channels,
                Path::new("out.mka"),
            ))
        };
        let flac = args(StretchFormat::Flac, Some(6));
        let at = |args: &[String], option: &str| {
            let i = args.iter().position(|a| a == option).unwrap();
            args[i + 1].clone()
        };
        assert_eq!(at(&flac, "-map"), "0:2");
        assert_eq!(at(&flac, "-i"), "dub.mkv");
        assert_eq!(at(&flac, "-c:a"), "flac");
        assert_eq!(at(&flac, "-sample_fmt"), "s32");
        assert_eq!(at(&flac, "-bits_per_raw_sample"), "24");
        assert_eq!(at(&flac, "-f"), "matroska");
        assert_eq!(flac.last().map(String::as_str), Some("out.mka"));
        assert_eq!(at(&args(StretchFormat::Ac3, Some(6)), "-b:a"), "640k");
        assert_eq!(at(&args(StretchFormat::Ac3, Some(2)), "-b:a"), "256k");
        assert_eq!(at(&args(StretchFormat::Opus, Some(6)), "-c:a"), "libopus");
        assert_eq!(at(&args(StretchFormat::Opus, Some(6)), "-b:a"), "576k");
        assert_eq!(at(&args(StretchFormat::Opus, None), "-b:a"), "192k");
    }

    #[test]
    fn the_filter_list_of_ffmpeg_is_read_by_name() {
        let text = " .. atempo            A->A       Adjust audio tempo.\n \
                    .. rubberband        A->A       Apply time-stretching and pitch-shifting.\n";
        assert!(filters_list(text, "rubberband"));
        assert!(filters_list(text, "atempo"));
        assert!(!filters_list(text, "rubber"));
        assert!(!filters_list(
            " .. atempo   A->A  Adjust audio tempo.\n",
            "rubberband"
        ));
    }

    #[test]
    fn the_stretched_track_lies_beside_the_partial_file_and_goes_after_a_stop() {
        let dir = std::env::temp_dir().join(format!("muxo-stretch-recover-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let params = MergeParams {
            request: request(),
            output_dir: dir.to_string_lossy().into_owned(),
            tag: "t1".to_owned(),
            reference_stamp: None,
        };
        let stretched = params.stretched();
        assert_eq!(stretched, dir.join("ref.muxo-t1.stretched.mka"));
        fs::write(&stretched, b"x").unwrap();
        recover_files(&params);
        assert!(!stretched.exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_request_saved_before_moves_only() {
        let old = serde_json::json!({
            "reference": "ref.mkv",
            "other": "dub.ac3",
            "otherTrack": 0,
            "offsetMs": 100,
            "language": null,
            "name": null,
            "target": "newFile"
        });
        let request: MergeRequest = serde_json::from_value(old).unwrap();
        assert_eq!(request.speed, None);
        let stretched: MergeRequest = serde_json::from_value(serde_json::json!({
            "reference": "ref.mkv",
            "other": "dub.ac3",
            "otherTrack": 0,
            "offsetMs": 100,
            "language": null,
            "name": null,
            "target": "newFile",
            "speed": { "ratio": 1.0427 }
        }))
        .unwrap();
        let speed = stretched.speed.unwrap();
        assert_eq!(speed.pitch, PitchMode::Resample);
        assert_eq!(speed.format, StretchFormat::Flac);
    }

    #[test]
    fn the_message_names_the_stretch() {
        let words = stretch_words(&speed(PAL, PitchMode::Resample, StretchFormat::Flac), true);
        assert_eq!(words, "stretched 25 → 23.976 fps (Resample, FLAC)");
        let fallback = stretch_words(
            &speed(1.02, PitchMode::KeepPitch, StretchFormat::Opus),
            false,
        );
        assert_eq!(
            fallback,
            "stretched ×1.02000 (Keep pitch with atempo, as ffmpeg has no Rubber Band, Opus)"
        );
        let outcome = MergeOutcome {
            output: PathBuf::from("/films/Film.mkv"),
            warnings: None,
            kept_original: None,
            added_at: 2,
            stretched: Some(words),
        };
        assert_eq!(
            finished_message(MergeTarget::ReplaceSource, &outcome),
            "Film.mkv now has the new audio track. The track was stretched 25 → 23.976 fps (Resample, FLAC)."
        );
    }
}
