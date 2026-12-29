//! Writing a file anew with mkvmerge (MVP 4, D27): the kept tracks in the proposed order, with
//! the proposed languages, names and flags. mkvmerge writes into a partial file in the output
//! folder first; only a finished file is renamed to its final name, so a half-written file never
//! carries the final name. The source is only read.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::jobs::{ActiveJobs, JobContext, JobKind, JobManager, Lane};
use crate::language::{self, LanguageTag};
use crate::library::{self, FileStatus, Library, LibraryFile};
use crate::matroska;
use crate::mkvmerge::{self, ExternalSource, Track, TrackKind};
use crate::output_name::{self, NameSource, OutputName};
use crate::platform;
use crate::proposal::{Proposal, TrackFlag, TrackProposal};
use crate::reach;
use crate::tools::ToolLocator;

pub const JOB_KIND: &str = "remux-file";

/// Longest mkvmerge message taken into an error or warning.
const MAX_MESSAGE_CHARS: usize = 1000;

/// The mkvmerge arguments that write `source` to `output` as the proposal says: `--gui-mode` for
/// the progress lines, the kept tracks of each kind (or none), per kept track its language, name
/// and flags, and their order. Chapters, attachments (fonts of styled subtitles) and tags stay,
/// as mkvmerge keeps them by default. Each kept added subtitle (D34) is a further input after
/// the source (input 1, 2, …), with its options in front of it.
pub fn arguments(
    tracks: &[Track],
    proposal: &Proposal,
    source: &Path,
    output: &Path,
) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec!["--gui-mode".into(), "-o".into(), output.into()];
    let kept: Vec<(&TrackProposal, &Track)> = proposal
        .tracks
        .iter()
        .filter(|p| p.keep)
        .filter_map(|p| Some((p, tracks.iter().find(|t| t.id == p.id)?)))
        .collect();
    let own: Vec<(&TrackProposal, &Track)> =
        kept.iter().filter(|(_, t)| t.is_own()).copied().collect();
    // The inputs after the source, numbered in the proposed order.
    let added: Vec<(&TrackProposal, &Track, &ExternalSource)> = kept
        .iter()
        .filter_map(|(p, t)| Some((*p, *t, t.external.as_ref()?)))
        .collect();

    for (kind, select, none) in [
        (TrackKind::Video, "--video-tracks", "--no-video"),
        (TrackKind::Audio, "--audio-tracks", "--no-audio"),
        (TrackKind::Subtitles, "--subtitle-tracks", "--no-subtitles"),
    ] {
        let ids: Vec<String> = own
            .iter()
            .filter(|(_, t)| t.kind == kind)
            .map(|(p, _)| p.id.to_string())
            .collect();
        if ids.is_empty() {
            args.push(none.into());
        } else {
            args.push(select.into());
            args.push(ids.join(",").into());
        }
    }
    for (proposed, track) in &own {
        track_options(&mut args, proposed, track, proposed.id);
    }

    if kept.len() > 1 {
        let order: Vec<String> = kept
            .iter()
            .map(|(p, t)| match &t.external {
                None => format!("0:{}", p.id),
                Some(source) => {
                    let input = added.iter().position(|(a, _, _)| a.id == p.id).unwrap_or(0) + 1;
                    format!("{input}:{}", source.source_id)
                }
            })
            .collect();
        args.push("--track-order".into());
        args.push(order.join(",").into());
    }
    args.push(source.into());

    for (proposed, track, source) in &added {
        if let Some(charset) = &source.charset {
            args.push("--sub-charset".into());
            args.push(format!("{}:{charset}", source.source_id).into());
        }
        track_options(&mut args, proposed, track, source.source_id);
        args.push(source.path.as_str().into());
    }
    args
}

/// Language, name and flags of one kept track; `id` is its ID within its input.
fn track_options(args: &mut Vec<OsString>, proposed: &TrackProposal, track: &Track, id: u32) {
    let mut option = |name: &str, value: String| {
        args.push(name.into());
        args.push(format!("{id}:{value}").into());
    };
    match (&proposed.language.value, &proposed.language.in_file) {
        (Some(language), _) if language::can_be_written(language) => {
            option("--language", language.clone())
        }
        // A code out of the file (or an older Muxo) the tool would refuse, writing nothing (D234).
        (Some(_), _) => {}
        // The language was taken away: written as "undetermined".
        (None, Some(_)) => option("--language", "und".to_owned()),
        (None, None) => {}
    }
    // An empty name removes the one in the file.
    option(
        "--track-name",
        proposed.name.value.clone().unwrap_or_default(),
    );
    // The flags written for it (D89, D182), in the order mkvmerge has always been given them.
    for (flag, name) in [
        (TrackFlag::Default, "--default-track-flag"),
        (TrackFlag::Enabled, "--track-enabled-flag"),
        (TrackFlag::Original, "--original-flag"),
        (TrackFlag::Forced, "--forced-display-flag"),
        (TrackFlag::HearingImpaired, "--hearing-impaired-flag"),
        (TrackFlag::Commentary, "--commentary-flag"),
    ] {
        if flag.written(track) {
            let value = if flag.proposed(proposed).value {
                "1"
            } else {
                "0"
            };
            option(name, value.to_owned());
        }
    }
}

/// The name of a kept added subtitle whose copy is gone (D34): the remux needs it.
pub fn missing_external(tracks: &[Track], proposal: &Proposal) -> Option<String> {
    proposal
        .tracks
        .iter()
        .filter(|p| p.keep)
        .filter_map(|p| tracks.iter().find(|t| t.id == p.id)?.external.as_ref())
        .find(|source| !crate::sidecar::copy_complete(Path::new(&source.path)))
        .map(|source| source.file_name.clone())
}

/// What a remux of `path` takes from the list: the file's name, its tracks and the proposal as
/// they are now. Refused, with the reason the window shows, when the file is no longer listed,
/// not analysed, or a kept added subtitle is gone. The one check for the job and the dry run
/// (D90).
pub fn remux_input(
    library: &Library,
    path: &str,
) -> Result<(String, Vec<Track>, Proposal), AppError> {
    let file = library
        .file(path)
        .ok_or_else(|| AppError::InvalidState(format!("{path} is no longer in the file list.")))?;
    let FileStatus::Ready { tracks, proposal } = &file.status else {
        return Err(AppError::InvalidState(format!(
            "{} is not analysed, so it cannot be remuxed. Re-analyse it first.",
            file.name
        )));
    };
    if let Some(gone) = missing_external(tracks, proposal) {
        return Err(AppError::InvalidState(format!(
            "The added subtitle {gone} of {} is gone; add it again or remove it from the tracks.",
            file.name
        )));
    }
    Ok((file.name.clone(), tracks.clone(), proposal.as_ref().clone()))
}

/// The name a remux of the listed file `path` gives the new file (D127), without " (2)" and
/// ".mkv", by Settings › File names; with the reasons for "Saved as".
pub fn planned_name(library: &Library, path: &str) -> Result<OutputName, AppError> {
    let file = library
        .file(path)
        .ok_or_else(|| AppError::InvalidState(format!("{path} is no longer in the file list.")))?;
    Ok(output_name::output_name(
        &NameSource::of(file),
        library.file_naming(),
    ))
}

/// The name a remux of a file would write now, for "Saved as" in the details (D127).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SavedAs {
    /// With ".mkv" and " (2)" if the name is taken.
    pub file_name: String,
    /// False: the source name stays.
    pub renamed: bool,
    /// One line per decision.
    pub reasons: Vec<String>,
}

/// "Saved as" for the `planned` name: `free` is the free path in the output folder
/// ([`target_path`]), why it could not be looked for, or `None` without an output folder.
pub fn saved_as(planned: OutputName, free: Option<Result<PathBuf, AppError>>) -> SavedAs {
    let stem = if planned.stem.trim().is_empty() {
        "output"
    } else {
        planned.stem.as_str()
    };
    let wanted = format!("{stem}.mkv");
    let mut reasons = planned.reasons.clone();
    let file_name = match free {
        Some(Ok(path)) => {
            let name = path
                .file_name()
                .map_or_else(|| wanted.clone(), |n| n.to_string_lossy().into_owned());
            if name != wanted {
                reasons.push(format!(
                    "“{wanted}” is taken in the output folder: the next free name."
                ));
            }
            name
        }
        Some(Err(e)) => {
            reasons.push(format!(
                "Whether the name is taken is looked at when the remux starts: {e}"
            ));
            wanted
        }
        None => {
            reasons.push(
                "No output folder yet: a taken name gets \" (2)\" when the remux starts."
                    .to_owned(),
            );
            wanted
        }
    };
    SavedAs {
        file_name,
        renamed: planned.renamed,
        reasons,
    }
}

/// The mkvmerge call a remux of a file would run, to look at and copy (dry run, D90).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RemuxCommand {
    pub program: String,
    pub args: Vec<String>,
    /// Program and arguments as one line for the system's shell.
    pub line: String,
    /// The file the remux would write now; the remux itself writes a `.partial.mkv` first and
    /// renames it at the end.
    pub output: String,
}

/// The call a remux of `source` into `output_dir` would run now, with the free final name for
/// `name` (from [`planned_name`]) as its output ([`target_path`]). Runs nothing and writes
/// nothing.
pub fn command(
    mkvmerge: &Path,
    source: &Path,
    tracks: &[Track],
    proposal: &Proposal,
    output_dir: &Path,
    name: &str,
) -> Result<RemuxCommand, AppError> {
    if !output_dir.is_dir() {
        return Err(AppError::Io(format!(
            "The output folder {} does not exist. Choose another one.",
            output_dir.display()
        )));
    }
    let output = target_path(output_dir, name)?;
    let args: Vec<String> = arguments(tracks, proposal, source, &output)
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let program = mkvmerge.to_string_lossy().into_owned();
    Ok(RemuxCommand {
        line: platform::command_line(&program, &args),
        program,
        args,
        output: output.to_string_lossy().into_owned(),
    })
}

/// The names a remuxed file named `stem` may get in `output_dir` (D127), in order: `stem.mkv`,
/// then with " (2)", " (3)" and so on.
fn candidate_names(output_dir: &Path, stem: &str) -> impl Iterator<Item = PathBuf> {
    let stem = if stem.trim().is_empty() {
        "output".to_owned()
    } else {
        stem.to_owned()
    };
    let dir = output_dir.to_path_buf();
    (1..=9999).map(move |n| {
        dir.join(if n == 1 {
            format!("{stem}.mkv")
        } else {
            format!("{stem} ({n}).mkv")
        })
    })
}

fn no_free_name(output_dir: &Path, stem: &str) -> AppError {
    AppError::Io(format!(
        "{} has no free name for {stem}.mkv; tidy up the folder.",
        output_dir.display()
    ))
}

/// The error for a name whose query failed: it is not free (DS B8).
pub(crate) fn not_checked(path: &Path, e: &std::io::Error) -> AppError {
    AppError::Io(format!(
        "Muxo could not check whether {} is free: {e}.",
        path.display()
    ))
}

/// A free name in `output_dir` for a remuxed file named `stem` (D127), as shown before a remux:
/// `stem.mkv`, else with " (2)", " (3)" and so on. Never the source itself (it exists, so it is
/// never free); a name that cannot be checked is an error, not free (DS B8). The remux itself
/// takes its name with [`move_into_free_name`].
pub fn target_path(output_dir: &Path, stem: &str) -> Result<PathBuf, AppError> {
    for path in candidate_names(output_dir, stem) {
        match path.try_exists() {
            Ok(false) => return Ok(path),
            Ok(true) => {}
            Err(e) => return Err(not_checked(&path, &e)),
        }
    }
    Err(no_free_name(output_dir, stem))
}

/// Gives the written `partial` the first free name of [`target_path`] and returns it. The name is
/// taken with `create_new` first, as SubDL does, so a file that is there (or appears meanwhile)
/// is never replaced: only Muxo's own empty stand-in is (DS B8). On failure the stand-in and
/// `partial` go.
pub fn move_into_free_name(
    partial: &Path,
    output_dir: &Path,
    stem: &str,
) -> Result<PathBuf, AppError> {
    let mut taken = None;
    for path in candidate_names(output_dir, stem) {
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(_) => {
                taken = Some(path);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => {
                remove_partial(partial);
                return Err(not_checked(&path, &e));
            }
        }
    }
    let Some(target) = taken else {
        remove_partial(partial);
        return Err(no_free_name(output_dir, stem));
    };
    fs::rename(partial, &target).map_err(|e| {
        let _ = fs::remove_file(&target);
        remove_partial(partial);
        AppError::Io(format!(
            "The new file could not be named {}: {e}.",
            target.display()
        ))
    })?;
    Ok(target)
}

/// The partial file of a remux in `output_dir`: `Name.muxo-<tag>.partial.mkv` (the tag is the
/// job's id), so it is clearly Muxo's and two jobs never share one.
pub fn partial_path(output_dir: &Path, source: &Path, tag: &str) -> PathBuf {
    let stem = source
        .file_stem()
        .map_or_else(|| "output".to_owned(), |s| s.to_string_lossy().into_owned());
    output_dir.join(format!("{stem}.muxo-{tag}.partial.mkv"))
}

/// The progress of a `#GUI#progress 45%` line, from 0.0 to 1.0.
pub fn progress_of(line: &str) -> Option<f64> {
    let percent: f64 = line
        .strip_prefix("#GUI#progress ")?
        .trim()
        .strip_suffix('%')?
        .parse()
        .ok()?;
    Some((percent / 100.0).clamp(0.0, 1.0))
}

/// mkvmerge's warnings and errors (`#GUI#warning …`, `#GUI#error …`) without the prefixes, one
/// after the other; `None` when there are none. Shortened at the end, where the cause usually is.
pub(crate) fn messages(stdout: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(stdout);
    let found: Vec<&str> = text
        .lines()
        .filter_map(|l| {
            l.strip_prefix("#GUI#warning ")
                .or_else(|| l.strip_prefix("#GUI#error "))
        })
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if found.is_empty() {
        return None;
    }
    let joined = found.join(" ");
    let count = joined.chars().count();
    Some(if count > MAX_MESSAGE_CHARS {
        let tail: String = joined.chars().skip(count - MAX_MESSAGE_CHARS).collect();
        format!("… {tail}")
    } else {
        joined
    })
}

// --- The check after the remux (D131) ---------------------------------------------------------

/// How the new file differs from the plan it was written by: the kept tracks of `proposal` in
/// its order, each with its kind and codec, language, name and the flags its kind carries (as
/// [`track_options`] gives them). `written` is the new file as `mkvmerge -J` reads it; `tracks`
/// the source's. Languages are compared as tags (`ger` is `de`, `und` is none); an empty name is
/// no name. Empty: the file is as planned. Chapters, attachments and tags are not compared: the
/// proposal does not describe them.
pub fn differences(tracks: &[Track], proposal: &Proposal, written: &[Track]) -> Vec<String> {
    let kept: Vec<(&TrackProposal, &Track)> = proposal
        .tracks
        .iter()
        .filter(|p| p.keep)
        .filter_map(|p| Some((p, tracks.iter().find(|t| t.id == p.id)?)))
        .collect();
    // Another count shifts every track after the gap: one message says it better than many.
    if written.len() != kept.len() {
        return vec![format!(
            "The file has {} tracks, the plan {}.",
            written.len(),
            kept.len()
        )];
    }
    let mut found = Vec::new();
    for ((proposed, source), out) in kept.iter().zip(written) {
        let at = format!("Track {} ({})", proposed.id, kind_name(source.kind));
        if out.kind != source.kind || !same_codec(&source.codec, &out.codec) {
            found.push(format!(
                "{at}: the file has a track of kind {} ({}) in its place.",
                kind_name(out.kind),
                out.codec
            ));
            continue;
        }
        let planned = proposed
            .language
            .value
            .as_deref()
            .and_then(LanguageTag::parse);
        let actual = language::of_track(out);
        if planned != actual {
            found.push(format!(
                "{at}: language should be {}, the file has {}.",
                language_text(planned.as_ref()),
                language_text(actual.as_ref())
            ));
        }
        let planned_name = proposed.name.value.as_deref().filter(|n| !n.is_empty());
        let actual_name = out.name.as_deref().filter(|n| !n.is_empty());
        if planned_name != actual_name {
            found.push(format!(
                "{at}: name should be {}, the file has {}.",
                name_text(planned_name),
                name_text(actual_name)
            ));
        }
        for flag in TrackFlag::written_for(out) {
            let planned = flag.proposed(proposed).value;
            if planned != flag.in_file(out) {
                found.push(format!(
                    "{at}: {} should be {}, the file has it {}.",
                    flag_name(flag),
                    on_off(planned),
                    on_off(!planned)
                ));
            }
        }
    }
    found
}

/// The film is clearly shorter than the source (D226): part of the source could not be read. From
/// 1 % and ten seconds on, because a removed track may have run a little longer than the film.
fn shorter(source: Option<Duration>, written: Option<Duration>) -> Option<String> {
    let (source, written) = (source?, written?);
    let missing = source.checked_sub(written)?;
    (missing >= Duration::from_secs(10) && missing >= source / 100).then(|| {
        format!(
            "The file runs {}, the source {}: part of the source may be missing or unreadable.",
            length_text(written),
            length_text(source)
        )
    })
}

/// "1:02:09".
fn length_text(length: Duration) -> String {
    let s = length.as_secs();
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// Codecs mkvmerge changes on its own when it writes Matroska: (in the source, in the new file).
/// MP4 subtitles (Timed Text, tx3g) become SubRip.
const CONVERTED_CODECS: &[(&str, &str)] = &[("Timed Text", "SubRip/SRT")];

/// True if a track with codec `source` is as planned with codec `written` in the new file: the
/// same codec, or one mkvmerge converts it to ([`CONVERTED_CODECS`]).
fn same_codec(source: &str, written: &str) -> bool {
    source == written || CONVERTED_CODECS.contains(&(source, written))
}

fn kind_name(kind: TrackKind) -> &'static str {
    match kind {
        TrackKind::Video => "video",
        TrackKind::Audio => "audio",
        TrackKind::Subtitles => "subtitles",
        TrackKind::Other => "other",
    }
}

fn language_text(language: Option<&LanguageTag>) -> String {
    language.map_or_else(|| "none".to_owned(), ToString::to_string)
}

fn name_text(name: Option<&str>) -> String {
    name.map_or_else(|| "none".to_owned(), |n| format!("\"{n}\""))
}

fn flag_name(flag: TrackFlag) -> &'static str {
    match flag {
        TrackFlag::Default => "the default flag",
        TrackFlag::Forced => "the forced flag",
        TrackFlag::HearingImpaired => "the hearing impaired flag",
        TrackFlag::Commentary => "the commentary flag",
        TrackFlag::Original => "the original flag",
        TrackFlag::Enabled => "the enabled flag",
    }
}

fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

/// What a finished remux left behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemuxOutcome {
    /// The new file.
    pub output: PathBuf,
    /// mkvmerge's warnings (exit code 1: the file is written, but something was odd).
    pub warnings: Option<String>,
    /// How the new file differs from the plan (D131, [`differences`]); empty when it is as
    /// planned.
    pub differences: Vec<String>,
}

/// One remux, start to end.
pub struct RemuxRequest<'a> {
    pub mkvmerge: &'a Path,
    pub source: &'a Path,
    pub tracks: &'a [Track],
    pub proposal: &'a Proposal,
    pub output_dir: &'a Path,
    /// The name of the new file without " (2)" and ".mkv" ([`planned_name`]).
    pub name: &'a str,
    /// See [`partial_path`].
    pub partial: &'a Path,
}

/// Writes the file: into the partial file, then, if mkvmerge succeeded, renamed to a free final
/// name ([`target_path`]), and read again to compare it with the plan (D131). On an error or
/// cancel the partial file is deleted and the error returned; `progress` gets 0.0 to 1.0 on the
/// way.
pub fn remux_file(
    request: &RemuxRequest<'_>,
    cancel: Option<&AtomicBool>,
    mut progress: impl FnMut(f64),
) -> Result<RemuxOutcome, AppError> {
    let RemuxRequest {
        mkvmerge,
        source,
        tracks,
        proposal,
        output_dir,
        name: stem,
        partial,
    } = *request;
    // The disk is asked on a thread of its own (D161): the server of the output folder first, the
    // folder within a time limit (D112), and a cancel does not wait for a server that is off.
    let (dir, from, part) = (
        output_dir.to_path_buf(),
        source.to_path_buf(),
        partial.to_path_buf(),
    );
    reach::unless_cancelled(cancel, move || {
        reach::check_folder(&dir, None)?;
        reach::check_host(&from, None)?;
        if !from.is_file() {
            return Err(AppError::Io(format!("{} was not found.", from.display())));
        }
        matroska::check_complete(&from)?;
        // A partial file of an earlier, interrupted try is replaced.
        remove_partial(&part);
        Ok(())
    })?;
    if cancel.is_some_and(|c| c.load(std::sync::atomic::Ordering::Relaxed)) {
        return Err(AppError::Cancelled("The remux was cancelled.".to_owned()));
    }

    // Before mkvmerge runs: what the source should give, whatever becomes of it meanwhile. A source
    // mkvmerge cannot read fails below with its reason.
    let source_length = mkvmerge::identify_with_length(mkvmerge, source, cancel)
        .ok()
        .and_then(|(_, length)| length);

    let args = arguments(tracks, proposal, source, partial);
    let output = platform::run_streaming(mkvmerge, &args, cancel, |line| {
        if let Some(p) = progress_of(line) {
            progress(p);
        }
    })
    .inspect_err(|_| remove_partial(partial))?;

    let name = source.file_name().map_or_else(
        || source.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    match output.exit_code {
        Some(code @ (0 | 1)) if partial.is_file() => {
            let target = move_into_free_name(partial, output_dir, stem)?;
            // The new file stays whatever the check finds: it is written, and often usable.
            let differences = match mkvmerge::identify_with_length(mkvmerge, &target, None) {
                Ok((written, length)) => {
                    let mut found = differences(tracks, proposal, &written);
                    found.extend(shorter(source_length, length));
                    found
                }
                Err(e) => vec![format!("The new file could not be read to check it: {e}")],
            };
            Ok(RemuxOutcome {
                output: target,
                warnings: (code == 1).then(|| messages(&output.stdout)).flatten(),
                differences,
            })
        }
        _ => {
            remove_partial(partial);
            let reason = messages(&output.stdout).unwrap_or_else(|| output.messages());
            Err(AppError::ToolFailed(format!(
                "mkvmerge could not remux {name}: {reason}"
            )))
        }
    }
}

/// Deletes a partial file; one that is not there is fine.
pub fn remove_partial(partial: &Path) {
    // Nothing to do when it is missing; a file that cannot be deleted stays visible to the user
    // under its `.partial.mkv` name.
    let _ = fs::remove_file(partial);
}

// --- The job --------------------------------------------------------------------------------

/// What a `remux-file` job keeps: the file, the output folder chosen when it was queued, and the
/// tag of its partial file (so `recover`, which gets no job id, finds it).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemuxParams {
    pub path: String,
    pub output_dir: String,
    pub tag: String,
}

impl RemuxParams {
    fn partial(&self) -> PathBuf {
        partial_path(
            Path::new(&self.output_dir),
            Path::new(&self.path),
            &self.tag,
        )
    }
}

/// The `remux-file` job kind: one file per job (Flow 3), so each has its own progress, cancel
/// and retry.
pub struct RemuxKind {
    library: Arc<Mutex<Library>>,
    tools: Arc<ToolLocator>,
    notify: Arc<dyn Fn() + Send + Sync>,
    /// Muxo's folder of cut-out audio, emptied of the file's audio when it is done (D122).
    audio_cache: Option<PathBuf>,
}

impl RemuxKind {
    pub fn new(
        library: Arc<Mutex<Library>>,
        tools: Arc<ToolLocator>,
        notify: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        RemuxKind {
            library,
            tools,
            notify,
            audio_cache: None,
        }
    }

    /// Removes the audio a sync cut out of a file from `dir` once the file is done (D122).
    pub fn with_audio_cache(mut self, dir: PathBuf) -> Self {
        self.audio_cache = Some(dir);
        self
    }
}

impl JobKind for RemuxKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    /// It writes the user's files: one after the other (D132).
    fn lane(&self) -> Lane {
        Lane::Write
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let params: RemuxParams = serde_json::from_value(params.clone())
            .map_err(|e| AppError::Internal(format!("Invalid remux parameters: {e}.")))?;
        // The proposal as it is now. Changes by hand, the original language among them, are
        // locked while the job is queued or running (D27); rules and TMDB answers are not.
        let ((name, tracks, proposal), planned, analysed) = {
            let library = library::lock(&self.library);
            (
                remux_input(&library, &params.path)?,
                planned_name(&library, &params.path)?,
                library.analysed_stamp(&params.path),
            )
        };
        let mkvmerge = self.tools.find(&mkvmerge::TOOL)?;
        let report = |fraction: f64, message: &str| {
            if let Err(e) = context.progress(Some(fraction), message) {
                log::warn!("Storing the progress of job {} failed: {e}", context.id());
            }
        };
        report(0.0, &format!("Remuxing {name}…"));

        let source = PathBuf::from(&params.path);
        // The plan is for the file as it was analysed (D219). Asked on a thread of its own, as in
        // `remux_file`: the file may be on a server that is off.
        let from = source.clone();
        reach::unless_cancelled(Some(context.cancel_flag()), move || {
            reach::check_host(&from, None)?;
            library::check_unchanged(&from, analysed)
        })?;
        let partial = params.partial();
        let mut last_percent = 0;
        let outcome = remux_file(
            &RemuxRequest {
                mkvmerge: &mkvmerge,
                source: &source,
                tracks: &tracks,
                proposal: &proposal,
                output_dir: Path::new(&params.output_dir),
                name: &planned.stem,
                partial: &partial,
            },
            Some(context.cancel_flag()),
            // Every report writes the database: once per percent is enough.
            |fraction| {
                let percent = (fraction * 100.0).round() as u32;
                if percent != last_percent {
                    last_percent = percent;
                    report(fraction, &format!("Remuxing {name}… {percent} %"));
                }
            },
        )?;

        {
            let mut library = library::lock(&self.library);
            // False when the file was removed meanwhile; the new file stays all the same.
            library.mark_remuxed(&params.path, &outcome);
        }
        // Done: the audio a sync cut out of it is no longer needed (D122).
        if let Some(dir) = &self.audio_cache {
            crate::sync::forget_audio(dir, Path::new(&params.path));
        }
        (self.notify)();
        Ok(())
    }

    /// The app stopped during the remux: the partial file is useless, so it goes. Deleted on a
    /// thread of its own without waiting (D161): this runs while Muxo starts, and the output
    /// folder may be on a server that is off.
    fn recover(&self, params: &serde_json::Value) -> Result<(), AppError> {
        if let Ok(params) = serde_json::from_value::<RemuxParams>(params.clone()) {
            let partial = params.partial();
            crate::jobs::clean_up_in_background("remux-cleanup", move || remove_partial(&partial));
        }
        Ok(())
    }
}

/// A file that was not queued, with the reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SkippedRemux {
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RemuxStarted {
    pub queued: u32,
    pub skipped: Vec<SkippedRemux>,
}

/// The files "Remux all ready" takes: analysed, not remuxed yet, and not already queued or
/// running (those are left out quietly, not reported as skipped).
pub fn ready_to_remux(jobs: &JobManager, library: &Library) -> Result<Vec<String>, AppError> {
    let mut ready = Vec::new();
    for file in library.files() {
        // Asked only for analysed, not remuxed files: each check reads the database.
        if ready_for_remux(file, false) && busy_reason(jobs, &file.path)?.is_none() {
            ready.push(file.path.clone());
        }
    }
    Ok(ready)
}

/// The one rule for "ready to remux" (D83): analysed, not remuxed yet, and not `busy` with a
/// remux or Quick-Edit. Used by "Remux all ready" and by the count the window shows.
pub fn ready_for_remux(file: &LibraryFile, busy: bool) -> bool {
    !busy && matches!(file.status, FileStatus::Ready { .. }) && file.remuxed.is_none()
}

/// Queues one `remux-file` job per file of `paths` into `output_dir`. Files that are not listed,
/// not analysed or already queued or running are skipped with the reason.
pub fn enqueue_remux(
    jobs: &JobManager,
    library: &Library,
    output_dir: &Path,
    paths: &[String],
) -> Result<RemuxStarted, AppError> {
    let mut started = RemuxStarted::default();
    for path in paths {
        let Some(file) = library.file(path) else {
            started.skipped.push(SkippedRemux {
                name: path.clone(),
                reason: "not in the file list".to_owned(),
            });
            continue;
        };
        let not_ready = match &file.status {
            FileStatus::Ready { tracks, proposal } => missing_external(tracks, proposal)
                .map(|name| format!("the added subtitle {name} is gone")),
            FileStatus::Pending => Some("not analysed yet".to_owned()),
            FileStatus::Failed { .. } => Some("could not be analysed".to_owned()),
            FileStatus::Missing => Some("not found".to_owned()),
        };
        let reason = match not_ready {
            Some(reason) => Some(reason),
            None => busy_reason(jobs, path)?.map(str::to_owned),
        };
        if let Some(reason) = reason {
            started.skipped.push(SkippedRemux {
                name: file.name.clone(),
                reason,
            });
            continue;
        }
        jobs.enqueue(
            JOB_KIND,
            &format!("Remux {}", file.name),
            Some(path),
            &RemuxParams {
                path: path.clone(),
                output_dir: output_dir.to_string_lossy().into_owned(),
                tag: unique_tag(),
            },
        )?;
        started.queued += 1;
    }
    Ok(started)
}

/// Why `path` cannot get another remux or Quick-Edit now: it waits for or is in one (D27, D28).
/// The two exclude each other, since both take the proposal when they start.
pub fn busy_reason(jobs: &JobManager, path: &str) -> Result<Option<&'static str>, AppError> {
    if jobs.find_active(JOB_KIND, path)?.is_some() {
        return Ok(Some("already being remuxed"));
    }
    if jobs
        .find_active(crate::quick_edit::JOB_KIND, path)?
        .is_some()
    {
        return Ok(Some("already being edited in place"));
    }
    if jobs
        .find_active(crate::audio_merge::JOB_KIND, path)?
        .is_some()
    {
        return Ok(Some("already getting an audio track"));
    }
    Ok(None)
}

/// Refuses changes to a file while it waits for or is in a remux or Quick-Edit (Inventar 3.10):
/// the job takes the proposal when it starts, and a change meanwhile would be lost or half
/// applied.
pub fn ensure_not_remuxing(jobs: &ActiveJobs, path: &str) -> Result<(), AppError> {
    let name = || {
        Path::new(path)
            .file_name()
            .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned())
    };
    if jobs.find_active(JOB_KIND, path)?.is_some() {
        return Err(AppError::InvalidState(format!(
            "{} is being remuxed. Change it after the remux, or cancel the remux first.",
            name()
        )));
    }
    if jobs
        .find_active(crate::quick_edit::JOB_KIND, path)?
        .is_some()
    {
        return Err(AppError::InvalidState(format!(
            "{} is being edited in place. Change it after that.",
            name()
        )));
    }
    if jobs
        .find_active(crate::audio_merge::JOB_KIND, path)?
        .is_some()
    {
        return Err(AppError::InvalidState(format!(
            "{} is getting an audio track. Change it after that.",
            name()
        )));
    }
    Ok(())
}

/// [`ensure_not_remuxing`] for a change that applies to all of `paths` at once, e.g. the original
/// language of several files or of a series (D27): refused as a whole while any of them waits
/// for or is in such a job, with that file's reason when it is the only one.
pub fn ensure_none_remuxing(jobs: &ActiveJobs, paths: &[String]) -> Result<(), AppError> {
    let mut locked = Vec::new();
    for path in paths {
        match ensure_not_remuxing(jobs, path) {
            Ok(()) => {}
            Err(e @ AppError::InvalidState(_)) => locked.push(e),
            Err(other) => return Err(other),
        }
    }
    match locked.len() {
        0 => Ok(()),
        1 => Err(locked.remove(0)),
        n => Err(AppError::InvalidState(format!(
            "{n} of these files wait for or are in a remux, Quick-Edit or audio merge. \
             Change them after that."
        ))),
    }
}

/// A tag no other partial file has: the time in nanoseconds, plus a counter for calls within one.
pub(crate) fn unique_tag() -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!("{nanos:x}{:x}", COUNTER.fetch_add(1, Ordering::Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mkvmerge::TrackFlags;
    use crate::rules::RuleSet;

    #[test]
    fn a_file_clearly_shorter_than_its_source_is_told() {
        let at = |source: u64, written: u64| {
            shorter(
                Some(Duration::from_secs(source)),
                Some(Duration::from_secs(written)),
            )
        };
        let told = at(7469, 3729).unwrap();
        assert!(told.contains("runs 1:02:09, the source 2:04:29"), "{told}");
        // Below ten seconds, below 1 %, as long, longer (an added subtitle).
        for (source, written) in [(75, 66), (7469, 7409), (75, 75), (75, 80)] {
            assert_eq!(at(source, written), None);
        }
        assert_eq!(shorter(None, Some(Duration::from_secs(1))), None);
        assert_eq!(shorter(Some(Duration::from_secs(75)), None), None);
    }

    fn source_track(id: u32, kind: TrackKind, codec: &str, language: &str, name: &str) -> Track {
        Track {
            id,
            kind,
            codec: codec.to_owned(),
            language: None,
            language_ietf: Some(language.to_owned()),
            name: (!name.is_empty()).then(|| name.to_owned()),
            channels: (kind == TrackKind::Audio).then_some(2),
            flags: TrackFlags {
                default: false,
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
            number: Some(id + 1),
            external: None,
        }
    }

    /// A film with video, German audio and German and English subtitles, and the default plan.
    fn planned() -> (Vec<Track>, Proposal) {
        let tracks = vec![
            source_track(0, TrackKind::Video, "AVC/H.264/MPEG-4p10", "en", ""),
            source_track(1, TrackKind::Audio, "AC-3", "de", "Deutsch"),
            source_track(2, TrackKind::Subtitles, "SubRip/SRT", "de", "Deutsch"),
            source_track(3, TrackKind::Subtitles, "SubRip/SRT", "en", "English"),
        ];
        let mut rules = RuleSet::default();
        rules.profiles.clear();
        let proposal = crate::proposal::propose(&tracks, &rules);
        (tracks, proposal)
    }

    /// The new file exactly as planned, the way `mkvmerge -J` reads it.
    fn as_planned(tracks: &[Track], proposal: &Proposal) -> Vec<Track> {
        proposal
            .tracks
            .iter()
            .filter(|p| p.keep)
            .enumerate()
            .map(|(i, p)| {
                let mut t = tracks.iter().find(|t| t.id == p.id).unwrap().clone();
                t.id = u32::try_from(i).unwrap();
                t.language_ietf = p.language.value.clone().or_else(|| Some("und".to_owned()));
                t.name = p.name.value.clone();
                t.flags.default = p.default.value;
                t.flags.forced = p.forced.value;
                t.flags.hearing_impaired = p.hearing_impaired.value;
                t.flags.commentary = p.commentary.value;
                t.flags.original = p.original.value;
                t.flags.enabled = p.enabled.value;
                t
            })
            .collect()
    }

    /// An added subtitle (D34): Muxo's copy at `path`, its text in `charset` as detected.
    fn added_subtitle(id: u32, path: &str, charset: Option<&str>) -> Track {
        let mut track = source_track(id, TrackKind::Subtitles, "SubRip/SRT", "fr", "");
        track.external = Some(ExternalSource {
            path: path.to_owned(),
            file_name: path.to_owned(),
            source_id: 0,
            charset: charset.map(str::to_owned),
            missing: false,
        });
        track
    }

    /// ta09 B7: the detected character set reaches mkvmerge for its own input only, so umlauts
    /// of a Windows-1252 SRT stay right without reading the new file back.
    #[test]
    fn an_added_subtitle_gives_mkvmerge_its_character_set() {
        let (mut tracks, _) = planned();
        tracks.push(added_subtitle(1000, "copies/fr.srt", Some("windows-1252")));
        tracks.push(added_subtitle(1001, "copies/utf16.srt", None));
        let mut rules = RuleSet::default();
        rules.profiles.clear();
        let proposal = crate::proposal::propose(&tracks, &rules);
        let args: Vec<String> = arguments(
            &tracks,
            &proposal,
            Path::new("film.mkv"),
            Path::new("out.mkv"),
        )
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();

        let fr = args.iter().position(|a| a == "copies/fr.srt").unwrap();
        let charset = args.iter().position(|a| a == "--sub-charset").unwrap();
        assert!(charset < fr, "{args:?}");
        assert_eq!(args[charset + 1], "0:windows-1252");
        assert!(
            !args[charset + 2..fr]
                .iter()
                .any(|a| a.ends_with(".srt") || a == "film.mkv"),
            "the character set belongs to the French copy: {args:?}"
        );
        assert_eq!(
            args.iter().filter(|a| *a == "--sub-charset").count(),
            1,
            "{args:?}"
        );
        assert!(args.iter().any(|a| a == "copies/utf16.srt"), "{args:?}");
    }

    #[test]
    fn a_file_as_planned_has_no_differences() {
        let (tracks, proposal) = planned();
        let mut written = as_planned(&tracks, &proposal);
        assert_eq!(written.len(), 4);
        assert_eq!(
            differences(&tracks, &proposal, &written),
            Vec::<String>::new()
        );
        // Only written differently: the legacy code for German, and an empty name for none.
        written[1].language_ietf = None;
        written[1].language = Some("ger".to_owned());
        written[0].name = Some(String::new());
        assert_eq!(
            differences(&tracks, &proposal, &written),
            Vec::<String>::new()
        );
    }

    #[test]
    fn language_name_and_flags_that_differ_are_named() {
        let (tracks, proposal) = planned();
        let mut written = as_planned(&tracks, &proposal);
        let name = proposal.tracks[2].name.value.clone().unwrap();
        written[2].language_ietf = Some("und".to_owned());
        written[2].name = None;
        written[3].flags.default = !written[3].flags.default;
        let default = if written[3].flags.default {
            "off"
        } else {
            "on"
        };
        let has = if written[3].flags.default {
            "on"
        } else {
            "off"
        };
        assert_eq!(
            differences(&tracks, &proposal, &written),
            [
                "Track 2 (subtitles): language should be de, the file has none.".to_owned(),
                format!("Track 2 (subtitles): name should be \"{name}\", the file has none."),
                format!(
                    "Track 3 (subtitles): the default flag should be {default}, the file has it {has}."
                ),
            ]
        );
    }

    #[test]
    fn another_count_or_order_is_named() {
        let (tracks, proposal) = planned();
        let mut written = as_planned(&tracks, &proposal);
        written.pop();
        assert_eq!(
            differences(&tracks, &proposal, &written),
            ["The file has 3 tracks, the plan 4."]
        );

        let mut written = as_planned(&tracks, &proposal);
        written.swap(0, 1);
        let found = differences(&tracks, &proposal, &written);
        assert_eq!(
            found,
            [
                "Track 0 (video): the file has a track of kind audio (AC-3) in its place.",
                "Track 1 (audio): the file has a track of kind video (AVC/H.264/MPEG-4p10) in its place.",
            ]
        );
    }

    #[test]
    fn mp4_timed_text_written_as_srt_is_as_planned() {
        let mut tracks = planned().0;
        tracks[2].codec = "Timed Text".to_owned();
        tracks[3].codec = "Timed Text".to_owned();
        let mut rules = RuleSet::default();
        rules.profiles.clear();
        let proposal = crate::proposal::propose(&tracks, &rules);
        let mut written = as_planned(&tracks, &proposal);
        for t in written
            .iter_mut()
            .filter(|t| t.kind == TrackKind::Subtitles)
        {
            t.codec = "SubRip/SRT".to_owned();
        }
        assert_eq!(
            differences(&tracks, &proposal, &written),
            Vec::<String>::new()
        );

        // The other checks still run on a converted track.
        let i = written
            .iter()
            .rposition(|t| t.kind == TrackKind::Subtitles)
            .unwrap();
        written[i].name = Some("Wrong".to_owned());
        let found = differences(&tracks, &proposal, &written);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("Track 3 (subtitles): name should be"),
            "{found:?}"
        );

        // mkvmerge never turns SubRip into Timed Text.
        let (tracks, proposal) = planned();
        let mut written = as_planned(&tracks, &proposal);
        let i = written
            .iter()
            .position(|t| t.kind == TrackKind::Subtitles)
            .unwrap();
        written[i].codec = "Timed Text".to_owned();
        assert_eq!(
            differences(&tracks, &proposal, &written),
            [
                "Track 2 (subtitles): the file has a track of kind subtitles (Timed Text) in its place."
            ]
        );
    }

    #[test]
    fn progress_lines_are_read() {
        assert_eq!(progress_of("#GUI#progress 45%"), Some(0.45));
        assert_eq!(progress_of("#GUI#progress 100%"), Some(1.0));
        assert_eq!(progress_of("#GUI#progress 0%"), Some(0.0));
        assert_eq!(progress_of("Multiplexing took 2 seconds."), None);
        assert_eq!(progress_of("#GUI#progress x%"), None);
    }

    #[test]
    fn warnings_and_errors_are_taken_without_prefix() {
        let out =
            b"mkvmerge v103.0\n#GUI#progress 50%\n#GUI#warning One.\n#GUI#error Two.\nDone.\n";
        assert_eq!(messages(out).as_deref(), Some("One. Two."));
        assert_eq!(
            messages(b"#GUI#progress 100%\nMultiplexing took 0 seconds.\n"),
            None
        );
        let long = format!("#GUI#error {}\n", "x".repeat(2000));
        let short = messages(long.as_bytes()).unwrap();
        assert!(short.starts_with("… ") && short.chars().count() == MAX_MESSAGE_CHARS + 2);
    }

    #[test]
    fn partial_files_carry_the_tag() {
        let dir = Path::new("out");
        assert_eq!(
            partial_path(dir, Path::new("in/Film (2020).mp4"), "17"),
            dir.join("Film (2020).muxo-17.partial.mkv")
        );
    }
}
