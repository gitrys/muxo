//! Processing an added subtitle from the Subtitles tab (D74, issue #11 part 4a, inventory 7.5):
//! remove the text for the hearing impaired from Muxo's copy (D66 rules), then sync the copy to
//! an audio track (D68), as one job per subtitle. One job, not two, so a failed HI step does not
//! go on to the sync, and a refused sync keeps the HI step: each step replaces the copy on its
//! own, in one go. The user's own file is never touched.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::jobs::{JobContext, JobKind, JobOutcome};
use crate::library::{self, FileStatus, Library, LibrarySnapshot};
use crate::mkvmerge::Track;
use crate::subtitles::hi::{self, HiRules};
use crate::sync::{self, OptionValues, SyncInput};
use crate::tools::ToolLocator;

pub const JOB_KIND: &str = "subtitle-process";

/// What the window asks for one row of the Subtitles tab.
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProcessRequest {
    /// The listed video.
    pub path: String,
    /// Its added subtitle.
    pub track_id: u32,
    pub remove_hi: bool,
    /// Sync to this audio track with this engine; none: no sync.
    pub sync: Option<ProcessSyncRequest>,
}

#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProcessSyncRequest {
    /// `None`: the default audio track (`sync::default_audio`, D85).
    pub audio_track_id: Option<u32>,
    pub engine: String,
}

/// What became of one request: its job, or why it was not queued.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProcessQueued {
    pub path: String,
    pub track_id: u32,
    pub job: Option<u32>,
    pub error: Option<String>,
}

/// The sync step as queued: the engine's values and the check as set when asked for, so a retry
/// does the same.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessSync {
    pub audio_track_id: u32,
    pub engine: String,
    pub values: OptionValues,
    pub reject_implausible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessParams {
    pub path: String,
    pub track_id: u32,
    /// The HI rules as set when asked for; none: no HI step.
    pub remove_hi: Option<HiRules>,
    pub sync: Option<ProcessSync>,
}

/// The added SRT subtitle `track_id` of `tracks` with its copy, and for a sync the audio track;
/// else why not. Also something to do must be asked for.
pub fn check(
    tracks: &[Track],
    track_id: u32,
    remove_hi: bool,
    audio_track_id: Option<u32>,
) -> Result<&Track, AppError> {
    if !remove_hi && audio_track_id.is_none() {
        return Err(AppError::InvalidInput(
            "Nothing to do: tick Remove HI or Sync.".to_owned(),
        ));
    }
    let subtitle = match audio_track_id {
        Some(audio) => sync::check_tracks(tracks, track_id, audio)?,
        None => sync::check_added(tracks, track_id)?,
    };
    let srt = subtitle
        .external
        .as_ref()
        .is_some_and(|e| is_srt(Path::new(&e.path)));
    if !srt {
        return Err(AppError::InvalidInput(
            "Remove HI and sync work on SRT subtitles only.".to_owned(),
        ));
    }
    Ok(subtitle)
}

/// Why HI removal and sync cannot work on `track` (D66, D68, D85), from what the file list knows,
/// without reading the disk: no added subtitle, its copy is missing, or it is no SRT. `None`
/// when they can; the job checks the disk again when it is asked for.
pub fn process_blocked(track: &Track) -> Option<String> {
    let Some(external) = &track.external else {
        return Some(
            "Only added subtitles can be synced; save a track as SRT and add it first.".to_owned(),
        );
    };
    if external.missing {
        return Some(format!(
            "Muxo's copy of {} is missing; add the subtitle again.",
            external.file_name
        ));
    }
    (!is_srt(Path::new(&external.path)))
        .then(|| "Remove HI and sync work on SRT subtitles only.".to_owned())
}

/// The added subtitle `track` is an SRT file (the only kind HI removal, sync and the cue list
/// read).
pub fn is_added_srt(track: &Track) -> bool {
    track
        .external
        .as_ref()
        .is_some_and(|e| is_srt(Path::new(&e.path)))
}

fn is_srt(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("srt"))
}

/// The temporary file a step writes before it replaces the copy in one go.
fn part_of(copy: &Path) -> PathBuf {
    copy.with_extension("srt.muxo-part")
}

/// Removes the text for the hearing impaired from Muxo's copy `copy` (in `charset`, D34) and
/// writes it back as UTF-8, in one step: a failure or a crash leaves the old copy or the new one.
pub fn remove_hi_from_copy(
    copy: &Path,
    charset: Option<&str>,
    rules: &HiRules,
) -> Result<hi::HiRemoved, AppError> {
    let io = |path: &Path, e: std::io::Error| AppError::Io(format!("{}: {e}.", path.display()));
    let bytes = fs::read(copy).map_err(|e| io(copy, e))?;
    let removed = hi::remove_counted(&sync::decode(&bytes, charset), rules);
    let part = part_of(copy);
    fs::write(&part, &removed.srt).map_err(|e| io(&part, e))?;
    fs::rename(&part, copy).map_err(|e| {
        let _ = fs::remove_file(&part);
        io(copy, e)
    })?;
    Ok(removed)
}

fn hi_message(removed: &hi::HiRemoved, subtitle_name: &str) -> String {
    if removed.changed == 0 {
        return format!("No HI found in {subtitle_name}.");
    }
    let dropped = removed.cues_before - removed.cues_after;
    let dropped = if dropped == 0 {
        String::new()
    } else {
        format!(", {dropped} dropped")
    };
    format!(
        "Removed HI from {subtitle_name}: {} of {} cues changed{dropped}.",
        removed.changed, removed.cues_before
    )
}

/// The `subtitle-process` job kind: one added subtitle per job; its last message says what
/// happened in each step.
pub struct ProcessKind {
    library: Arc<Mutex<Library>>,
    tools: Arc<ToolLocator>,
    /// The sync's work folder goes to `<temp_dir>/subtitle-process/`.
    temp_dir: PathBuf,
    notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync>,
}

impl ProcessKind {
    pub fn new(
        library: Arc<Mutex<Library>>,
        tools: Arc<ToolLocator>,
        temp_dir: PathBuf,
        notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync>,
    ) -> Self {
        ProcessKind {
            library,
            tools,
            temp_dir,
            notify,
        }
    }

    fn work_dir(&self) -> PathBuf {
        self.temp_dir.join("subtitle-process")
    }

    /// The copy of the subtitle and the names for the messages, checked again: the file may
    /// have changed since the job was queued.
    fn target(
        &self,
        params: &ProcessParams,
    ) -> Result<(String, PathBuf, Option<String>, String), AppError> {
        let library = library::lock(&self.library);
        let file = library.file(&params.path).ok_or_else(|| {
            AppError::InvalidState(format!("{} is no longer in the file list.", params.path))
        })?;
        let FileStatus::Ready { tracks, .. } = &file.status else {
            return Err(AppError::InvalidState(format!(
                "{} is not analysed.",
                file.name
            )));
        };
        let subtitle = check(
            tracks,
            params.track_id,
            params.remove_hi.is_some(),
            params.sync.as_ref().map(|s| s.audio_track_id),
        )?;
        let external = subtitle
            .external
            .as_ref()
            .ok_or_else(|| AppError::Internal("The added subtitle has no copy.".to_owned()))?;
        Ok((
            file.name.clone(),
            PathBuf::from(&external.path),
            external.charset.clone(),
            external.file_name.clone(),
        ))
    }

    /// After a step replaced the copy: its cues as they are now, UTF-8; the window hears of it.
    fn rewritten(&self, params: &ProcessParams, cues: usize) -> Result<(), AppError> {
        let snapshot = {
            let mut library = library::lock(&self.library);
            library.external_synced(&params.path, params.track_id, cues)?;
            library.snapshot()
        };
        (self.notify)(snapshot);
        Ok(())
    }
}

impl JobKind for ProcessKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let params: ProcessParams = serde_json::from_value(params.clone())
            .map_err(|e| AppError::Internal(format!("Invalid processing parameters: {e}.")))?;
        context.check_cancelled()?;
        let (file_name, copy, mut charset, subtitle_name) = self.target(&params)?;
        let progress = |fraction: Option<f64>, message: &str| {
            if let Err(e) = context.progress(fraction, message) {
                log::warn!("Storing the progress of job {} failed: {e}", context.id());
            }
        };
        let mut said = Vec::new();
        // Only a sync has something to tell beyond "succeeded" (D82).
        let mut ended = None;

        if let Some(rules) = &params.remove_hi {
            progress(Some(0.0), "Removing HI…");
            let removed = remove_hi_from_copy(&copy, charset.as_deref(), rules)?;
            self.rewritten(&params, removed.cues_after)?;
            charset = Some("UTF-8".to_owned());
            said.push(hi_message(&removed, &subtitle_name));
        }

        if let Some(step) = &params.sync {
            context.check_cancelled()?;
            let engine = sync::engine(&step.engine)?;
            // After an HI step the sync gets the rest of the bar.
            let start = if params.remove_hi.is_some() { 0.1 } else { 0.0 };
            let scaled = |fraction: Option<f64>, message: &str| {
                progress(fraction.map(|f| start + (1.0 - start) * f), message);
            };
            let outcome = sync::sync(
                engine,
                &step.values,
                &SyncInput {
                    video: Path::new(&params.path),
                    audio_id: step.audio_track_id,
                    subtitle: &copy,
                    charset: charset.as_deref(),
                    work_dir: &self.work_dir(),
                    audio_cache: &sync::audio_cache_dir(&self.temp_dir),
                },
                &self.tools,
                step.reject_implausible,
                Some(context.cancel_flag()),
                &scaled,
            )?;
            if outcome.applied {
                self.rewritten(&params, outcome.cues)?;
            }
            ended = Some(JobOutcome::SyncEnded {
                applied: outcome.applied,
            });
            said.push(sync::outcome_message(
                engine,
                &outcome,
                &subtitle_name,
                &file_name,
            ));
        }
        context.finish(&said.join(" "), ended)
    }

    /// A work folder and a half-written copy left by a crash go; the copy itself is whole.
    fn recover(&self, params: &serde_json::Value) -> Result<(), AppError> {
        let _ = fs::remove_dir_all(self.work_dir());
        if let Ok(params) = serde_json::from_value::<ProcessParams>(params.clone())
            && let Ok((_, copy, _, _)) = self.target(&params)
        {
            let _ = fs::remove_file(part_of(&copy));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hi_message_says_what_changed() {
        let removed = |before, after, changed| hi::HiRemoved {
            srt: String::new(),
            cues_before: before,
            cues_after: after,
            changed,
        };
        assert_eq!(
            hi_message(&removed(10, 10, 0), "a.srt"),
            "No HI found in a.srt."
        );
        assert_eq!(
            hi_message(&removed(10, 10, 3), "a.srt"),
            "Removed HI from a.srt: 3 of 10 cues changed."
        );
        assert_eq!(
            hi_message(&removed(10, 8, 4), "a.srt"),
            "Removed HI from a.srt: 4 of 10 cues changed, 2 dropped."
        );
    }
}
