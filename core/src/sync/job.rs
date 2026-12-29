//! The `subtitle-sync` job, and which tracks it takes.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::jobs::{JobContext, JobKind, JobOutcome};
use crate::language::LanguageTag;
use crate::library::{self, FileStatus, Library};
use crate::mkvmerge::{Track, TrackKind};
use crate::proposal::{Proposal, TrackProposal};
use crate::tools::ToolLocator;

use super::audio::audio_cache_dir;
use super::engines::{OptionValues, engine};
use super::settings::AudioKeeping;
use super::{JOB_KIND, SyncInput, outcome_message, sync};

/// What the window asks to sync (D68): the added subtitle of a file, to which audio track, with which
/// engine.
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SyncRequest {
    pub path: String,
    pub track_id: u32,
    /// `None`: the default audio track ([`default_audio`], D85).
    pub audio_track_id: Option<u32>,
    pub engine: String,
}

/// What one sync does; the engine's values and the check are those set when it was asked for, so
/// a retry does the same.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncParams {
    pub path: String,
    /// The added subtitle's track ID.
    pub track_id: u32,
    pub audio_track_id: u32,
    pub engine: String,
    pub values: OptionValues,
    pub reject_implausible: bool,
    /// How long the cut-out audio is kept (D122); missing in jobs queued before: the default.
    #[serde(default)]
    pub keep_audio: AudioKeeping,
}

/// The added subtitle `track_id` of `tracks` whose copy is there; else why not.
pub fn check_added(tracks: &[Track], track_id: u32) -> Result<&Track, AppError> {
    let subtitle = tracks
        .iter()
        .find(|t| t.id == track_id)
        .ok_or_else(|| AppError::InvalidState(format!("The file has no track {track_id}.")))?;
    let Some(external) = &subtitle.external else {
        return Err(AppError::InvalidInput(
            "Only added subtitles can be synced; save a track as SRT and add it first.".to_owned(),
        ));
    };
    if external.missing || !Path::new(&external.path).is_file() {
        return Err(AppError::InvalidState(format!(
            "Muxo's copy of {} is missing; add the subtitle again.",
            external.file_name
        )));
    }
    Ok(subtitle)
}

/// The audio track a sync of the subtitle `subtitle_id` takes when none is chosen (D68, D85,
/// D120), among the audio tracks of the file itself in the proposed order (the proposal puts the
/// original first): the first kept one in the subtitle's language, else the first removed one in
/// it, else the first kept one, else the first removed one; `None` without an audio track. The
/// languages are the proposal's (set by hand or by the rules), compared by their primary language
/// (`de-CH` matches `de`); a subtitle without a language skips the first two.
pub fn default_audio(tracks: &[Track], proposal: &Proposal, subtitle_id: u32) -> Option<u32> {
    let own_audio = |id: u32| {
        tracks
            .iter()
            .any(|t| t.id == id && t.kind == TrackKind::Audio && t.is_own())
    };
    let primary = |p: &TrackProposal| {
        p.language
            .value
            .as_deref()
            .and_then(LanguageTag::parse)
            .map(|tag| tag.primary().to_owned())
    };
    let language = proposal
        .tracks
        .iter()
        .find(|p| p.id == subtitle_id)
        .and_then(primary);
    let first = |keep: bool, same_language: bool| {
        proposal
            .tracks
            .iter()
            .filter(|p| p.keep == keep && own_audio(p.id))
            .find(|p| !same_language || (language.is_some() && primary(p) == language))
            .map(|p| p.id)
    };
    first(true, true)
        .or_else(|| first(false, true))
        .or_else(|| first(true, false))
        .or_else(|| first(false, false))
}

/// The added subtitle `track_id` of `tracks` and its copy, and that `audio_id` is an audio track
/// of the file itself; else why not.
pub fn check_tracks(tracks: &[Track], track_id: u32, audio_id: u32) -> Result<&Track, AppError> {
    let subtitle = check_added(tracks, track_id)?;
    if !tracks
        .iter()
        .any(|t| t.id == audio_id && t.kind == TrackKind::Audio && t.is_own())
    {
        return Err(AppError::InvalidInput(format!(
            "Track {audio_id} is no audio track of the file."
        )));
    }
    Ok(subtitle)
}

/// The `subtitle-sync` job kind: one subtitle per job. Its last message says what happened.
pub struct SyncKind {
    library: Arc<Mutex<Library>>,
    tools: Arc<ToolLocator>,
    /// The work folder goes to `<temp_dir>/subtitle-sync/`.
    temp_dir: PathBuf,
    notify: Arc<dyn Fn() + Send + Sync>,
}

impl SyncKind {
    pub fn new(
        library: Arc<Mutex<Library>>,
        tools: Arc<ToolLocator>,
        temp_dir: PathBuf,
        notify: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        SyncKind {
            library,
            tools,
            temp_dir,
            notify,
        }
    }

    fn work_dir(&self) -> PathBuf {
        self.temp_dir.join("subtitle-sync")
    }
}

impl JobKind for SyncKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let params: SyncParams = serde_json::from_value(params.clone())
            .map_err(|e| AppError::Internal(format!("Invalid sync parameters: {e}.")))?;
        context.check_cancelled()?;
        let engine = engine(&params.engine)?;
        let (file_name, copy, charset, subtitle_name) = {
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
            let subtitle = check_tracks(tracks, params.track_id, params.audio_track_id)?;
            let external = subtitle
                .external
                .as_ref()
                .ok_or_else(|| AppError::Internal("The added subtitle has no copy.".to_owned()))?;
            (
                file.name.clone(),
                PathBuf::from(&external.path),
                external.charset.clone(),
                external.file_name.clone(),
            )
        };
        let progress = |fraction: Option<f64>, message: &str| {
            if let Err(e) = context.progress(fraction, message) {
                log::warn!("Storing the progress of job {} failed: {e}", context.id());
            }
        };
        let outcome = sync(
            engine,
            &params.values,
            &SyncInput {
                video: Path::new(&params.path),
                audio_id: params.audio_track_id,
                subtitle: &copy,
                charset: charset.as_deref(),
                work_dir: &self.work_dir(),
                audio_cache: &audio_cache_dir(&self.temp_dir),
                keep_audio: params.keep_audio,
            },
            &self.tools,
            params.reject_implausible,
            Some(context.cancel_flag()),
            &progress,
        )?;
        if outcome.applied {
            {
                let mut library = library::lock(&self.library);
                library.external_synced(&params.path, params.track_id, outcome.cues)?;
            }
            (self.notify)();
        }
        context.finish(
            &outcome_message(engine, &outcome, &subtitle_name, &file_name),
            Some(JobOutcome::SyncEnded {
                applied: outcome.applied,
            }),
        )
    }

    /// A work folder left by a crash goes; the copy is replaced in one step, so it is whole.
    fn recover(&self, _params: &serde_json::Value) -> Result<(), AppError> {
        let _ = fs::remove_dir_all(self.work_dir());
        Ok(())
    }
}
