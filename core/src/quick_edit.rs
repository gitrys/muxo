//! Quick-Edit (MVP 5, D28): mkvpropedit writes the proposed names, languages and flags directly
//! into the original file, in seconds instead of a remux. Only when the proposal removes and
//! reorders nothing (`Proposal::quick_edit`). Right before writing, the file is read again: if
//! its tracks no longer match the analysis, nothing is written.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::AppError;
use crate::analysis::{self, AnalysisTools};
use crate::jobs::{JobContext, JobKind, JobManager, Lane};
use crate::language;
use crate::library::{self, FileStamp, FileStatus, Library};
use crate::matroska;
use crate::mkvmerge::{self, Track};
use crate::platform;
use crate::proposal::{self, Proposal, TrackFlag};
use crate::remux::{self, RemuxStarted, SkippedRemux};
use crate::tools::{self, ToolLocator};

pub const JOB_KIND: &str = "quick-edit-file";

/// mkvpropedit changes the header only and needs seconds; this limit only catches a hung run.
const TIMEOUT: Duration = Duration::from_secs(600);

/// The Matroska number of each track (by mkvmerge ID) from `fresh`, the file read right now, if
/// it still has the tracks of the analysis (`analysed`): same count, and per ID the same kind and
/// codec. Otherwise the file changed since, and writing would hit the wrong tracks.
pub fn matching_numbers(
    analysed: &[Track],
    fresh: &[Track],
    name: &str,
) -> Result<HashMap<u32, u32>, AppError> {
    let changed = || {
        AppError::InvalidState(format!(
            "{name} changed since it was analysed; re-analyse it first. Nothing was written."
        ))
    };
    if analysed.len() != fresh.len() {
        return Err(changed());
    }
    let mut numbers = HashMap::new();
    for track in analysed {
        let now = fresh
            .iter()
            .find(|t| t.id == track.id)
            .ok_or_else(changed)?;
        if now.kind != track.kind || now.codec != track.codec {
            return Err(changed());
        }
        numbers.insert(track.id, now.number.ok_or_else(changed)?);
    }
    Ok(numbers)
}

/// The mkvpropedit arguments that write the proposal into `file`: per track that changes
/// (`proposal::writes_change`), `--edit track:@N` and its name, language and flags, with the same
/// rules as the remux (forced for subtitles, hearing impaired and commentary for audio and
/// subtitles; an empty name removes the name; a removed language is written as "und").
pub fn arguments(
    file: &Path,
    tracks: &[Track],
    proposal: &Proposal,
    numbers: &HashMap<u32, u32>,
) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![
        "--ui-language".into(),
        platform::mkvtoolnix_english().into(),
        file.into(),
    ];
    let mut by_id: Vec<_> = proposal.tracks.iter().filter(|p| p.keep).collect();
    by_id.sort_by_key(|p| p.id);
    for proposed in by_id {
        let Some(track) = tracks.iter().find(|t| t.id == proposed.id) else {
            continue;
        };
        let Some(number) = numbers.get(&proposed.id) else {
            continue;
        };
        if !proposal::writes_change(proposed, track) {
            continue;
        }
        args.push("--edit".into());
        args.push(format!("track:@{number}").into());
        let mut set = |property: &str, value: String| {
            args.push("--set".into());
            args.push(format!("{property}={value}").into());
        };
        set("name", proposed.name.value.clone().unwrap_or_default());
        match (&proposed.language.value, &proposed.language.in_file) {
            (Some(language), _) if language::can_be_written(language) => {
                set("language", language.clone())
            }
            // A code out of the file (or an older Muxo) the tool would refuse, writing nothing (D234).
            (Some(_), _) => {}
            (None, Some(_)) => set("language", "und".to_owned()),
            (None, None) => {}
        }
        // The flags written for it (D89, D182), in the order mkvpropedit has always been given them.
        for (flag, property) in [
            (TrackFlag::Default, "flag-default"),
            (TrackFlag::Enabled, "flag-enabled"),
            (TrackFlag::Original, "flag-original"),
            (TrackFlag::Forced, "flag-forced"),
            (TrackFlag::HearingImpaired, "flag-hearing-impaired"),
            (TrackFlag::Commentary, "flag-commentary"),
        ] {
            if flag.written(track) {
                let value = if flag.proposed(proposed).value {
                    "1"
                } else {
                    "0"
                };
                set(property, value.to_owned());
            }
        }
    }
    args
}

/// mkvpropedit's errors and warnings ("Error: …", "Warning: …"), one after the other.
fn messages(stdout: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(stdout);
    let found: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("Error:") || l.starts_with("Warning:"))
        .collect();
    (!found.is_empty()).then(|| found.join(" "))
}

/// Writes the proposal into `file` with mkvpropedit, after checking the file still has the
/// analysed tracks. Returns mkvpropedit's warnings (exit code 1: written with warnings). Not
/// cancellable: stopping mkvpropedit while it writes could damage the original file.
pub fn edit_in_place(
    mkvpropedit: &Path,
    mkvmerge: &Path,
    file: &Path,
    tracks: &[Track],
    proposal: &Proposal,
) -> Result<Option<String>, AppError> {
    let name = file.file_name().map_or_else(
        || file.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    if let Some(blocker) = proposal.quick_edit.blocker {
        return Err(AppError::InvalidState(format!(
            "{name} cannot be edited in place: {}.",
            blocker.text()
        )));
    }
    matroska::check_complete(file)?;
    let fresh = mkvmerge::identify(mkvmerge, file)?;
    let numbers = matching_numbers(tracks, &fresh, &name)?;
    let args = arguments(file, tracks, proposal, &numbers);
    let output = platform::run_cancellable(mkvpropedit, &args, TIMEOUT, None)?;
    match output.exit_code {
        Some(0) => Ok(None),
        Some(1) => Ok(Some(
            messages(&output.stdout).unwrap_or_else(|| output.messages()),
        )),
        _ => Err(AppError::ToolFailed(format!(
            "mkvpropedit could not edit {name}: {}",
            messages(&output.stdout).unwrap_or_else(|| output.messages())
        ))),
    }
}

// --- The job --------------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickEditParams {
    pub path: String,
}

/// The `quick-edit-file` job kind: one file per job; after writing, the file is analysed again
/// and marked "edited in place".
pub struct QuickEditKind {
    library: Arc<Mutex<Library>>,
    tools: Arc<ToolLocator>,
    notify: Arc<dyn Fn() + Send + Sync>,
    /// Muxo's folder of cut-out audio, emptied of the file's audio when it is done (D122).
    audio_cache: Option<PathBuf>,
}

impl QuickEditKind {
    pub fn new(
        library: Arc<Mutex<Library>>,
        tools: Arc<ToolLocator>,
        notify: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        QuickEditKind {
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

impl JobKind for QuickEditKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    /// It writes the user's files: one after the other, as remuxes (D132).
    fn lane(&self) -> Lane {
        Lane::Write
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let params: QuickEditParams = serde_json::from_value(params.clone())
            .map_err(|e| AppError::Internal(format!("Invalid Quick-Edit parameters: {e}.")))?;
        // A queued job that was cancelled before it started does not run at all.
        context.check_cancelled()?;
        let (name, tracks, proposal, analysed) = {
            let library = library::lock(&self.library);
            let file = library.file(&params.path).ok_or_else(|| {
                AppError::InvalidState(format!("{} is no longer in the file list.", params.path))
            })?;
            match &file.status {
                FileStatus::Ready { tracks, proposal } => {
                    let analysed = library.analysed_stamp(&params.path);
                    (
                        file.name.clone(),
                        tracks.clone(),
                        proposal.clone(),
                        analysed,
                    )
                }
                _ => {
                    return Err(AppError::InvalidState(format!(
                        "{} is not analysed, so it cannot be edited in place. Re-analyse it first.",
                        file.name
                    )));
                }
            }
        };
        let mkvpropedit = self.tools.find(&tools::MKVPROPEDIT)?;
        let mkvmerge = self.tools.find(&mkvmerge::TOOL)?;
        if let Err(e) = context.progress(None, &format!("Editing {name} in place…")) {
            log::warn!("Storing the progress of job {} failed: {e}", context.id());
        }

        let file = PathBuf::from(&params.path);
        // The tracks alone do not tell: another file may have the same ones in other languages.
        library::check_unchanged(&file, analysed)?;
        let warnings = edit_in_place(&mkvpropedit, &mkvmerge, &file, &tracks, &proposal)?;

        // The file changed: analysed again, so its tracks and proposal show what it has now.
        let tools = AnalysisTools::find(&self.tools);
        let stamp = FileStamp::of(&file);
        let result = analysis::analyze_file(&tools, &file, None);
        let analysed = result.is_ok();
        {
            let mut library = library::lock(&self.library);
            library.set_result(&file, result.clone(), stamp);
            if analysed {
                library.mark_edited_in_place(&params.path, warnings);
            }
        }
        // Done (or changed, so its audio would be cut out again): the kept audio goes (D122).
        if let Some(dir) = &self.audio_cache {
            crate::sync::forget_audio(dir, Path::new(&params.path));
        }
        (self.notify)();
        result.map(|_| ()).map_err(|e| {
            AppError::ToolFailed(format!(
                "{name} was edited in place, but reading it again failed: {e}"
            ))
        })
    }
}

/// Queues one `quick-edit-file` job per file of `paths`. Files that are not listed, not
/// analysed, cannot be edited in place (with the reason) or are already in a remux or Quick-Edit
/// are skipped.
pub fn enqueue_quick_edit(
    jobs: &JobManager,
    library: &Library,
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
        let reason = match &file.status {
            FileStatus::Ready { proposal, .. } => {
                proposal.quick_edit.blocker.map(|b| b.text().to_owned())
            }
            FileStatus::Pending => Some("not analysed yet".to_owned()),
            FileStatus::Failed { .. } => Some("could not be analysed".to_owned()),
            FileStatus::Missing => Some("not found".to_owned()),
        };
        let reason = match reason {
            Some(reason) => Some(reason),
            None => remux::busy_reason(jobs, path)?.map(str::to_owned),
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
            &format!("Edit {} in place", file.name),
            Some(path),
            &QuickEditParams { path: path.clone() },
        )?;
        started.queued += 1;
    }
    Ok(started)
}
