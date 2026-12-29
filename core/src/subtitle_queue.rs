//! Queues what the window asks for an added subtitle: one sync from Main (D68) and the rows of the
//! Subtitles tab (D74). Both check the same things and take the HI rules, the engine's values and
//! the check as set at that moment, so a retry does the same (D251).

use std::sync::Mutex;

use crate::AppError;
use crate::jobs::JobManager;
use crate::library::{self, FileStatus, Library};
use crate::mkvmerge::Track;
use crate::proposal::Proposal;
use crate::remux;
use crate::subtitle_process::{
    self, ProcessParams, ProcessQueued, ProcessRequest, ProcessSync, ensure_track_free,
};
use crate::subtitles::hi::HiRules;
use crate::sync::{self, Engine, SyncParams, SyncRequest, SyncSettings};
use crate::tools::ToolLocator;

pub struct SubtitleQueue<'a> {
    pub library: &'a Mutex<Library>,
    pub jobs: &'a JobManager,
    pub tools: &'a ToolLocator,
    pub settings: SyncSettings,
    pub rules: HiRules,
}

impl SubtitleQueue<'_> {
    /// Syncs one added subtitle to an audio track, as a job; returns its id. Not while the file is
    /// in a remux or another sync or processing of the subtitle waits or runs.
    pub fn sync(&self, request: &SyncRequest) -> Result<u32, AppError> {
        let SyncRequest { path, track_id, .. } = request;
        self.ensure_free(path, *track_id)?;
        let engine = self.installed(&request.engine)?;
        let (title, audio) = self.with_file(path, |name, tracks, proposal| {
            let audio = chosen_or_default(request.audio_track_id, tracks, proposal, *track_id)?;
            sync::check_tracks(tracks, *track_id, audio)?;
            let title = format!(
                "Sync subtitle track {track_id} of {name} with {}",
                engine.name
            );
            Ok((title, audio))
        })?;
        let step = self.step(engine, audio);
        self.jobs.enqueue_for_track(
            sync::JOB_KIND,
            &title,
            Some(path),
            Some(*track_id),
            &SyncParams {
                path: path.clone(),
                track_id: *track_id,
                audio_track_id: step.audio_track_id,
                engine: step.engine,
                values: step.values,
                reject_implausible: step.reject_implausible,
                keep_audio: step.keep_audio,
            },
        )
    }

    /// Queues each row that can be; one that cannot (in a remux, no SRT, copy missing, engine not
    /// installed, already waiting or running) comes back with the reason.
    pub fn process(&self, requests: &[ProcessRequest]) -> Vec<ProcessQueued> {
        requests
            .iter()
            .map(|request| {
                let queued = self.process_one(request);
                ProcessQueued {
                    path: request.path.clone(),
                    track_id: request.track_id,
                    job: queued.as_ref().ok().copied(),
                    error: queued.err().map(|e| e.to_string()),
                }
            })
            .collect()
    }

    fn process_one(&self, request: &ProcessRequest) -> Result<u32, AppError> {
        let ProcessRequest { path, track_id, .. } = request;
        self.ensure_free(path, *track_id)?;
        let wanted = match &request.sync {
            Some(step) => Some((step, self.installed(&step.engine)?)),
            None => None,
        };
        let (title, step) = match self.loose_title(request)? {
            Some(title) => (title, None),
            None => self.with_file(path, |name, tracks, proposal| {
                let step = match wanted {
                    Some((step, engine)) => Some(self.step(
                        engine,
                        chosen_or_default(step.audio_track_id, tracks, proposal, *track_id)?,
                    )),
                    None => None,
                };
                let audio = step.as_ref().map(|step| step.audio_track_id);
                let subtitle =
                    subtitle_process::check(tracks, *track_id, request.remove_hi, audio)?;
                let subtitle = subtitle
                    .external
                    .as_ref()
                    .map_or_else(|| format!("track {track_id}"), |e| e.file_name.clone());
                Ok((format!("Process {subtitle} of {name}"), step))
            })?,
        };
        self.jobs.enqueue_for_track(
            subtitle_process::JOB_KIND,
            &title,
            Some(path),
            Some(*track_id),
            &ProcessParams {
                path: path.clone(),
                track_id: *track_id,
                remove_hi: request.remove_hi.then(|| self.rules.clone()),
                sync: step,
            },
        )
    }

    /// The job's title for a subtitle without a video, which gets the HI step only (D116); `None`
    /// for a listed file.
    fn loose_title(&self, request: &ProcessRequest) -> Result<Option<String>, AppError> {
        let library = library::lock(self.library);
        if library.file(&request.path).is_some() {
            return Ok(None);
        }
        let Some(loose) = library.loose(&request.path) else {
            return Ok(None);
        };
        let track = subtitle_process::check_loose(
            &loose.subtitle,
            request.track_id,
            request.remove_hi,
            request.sync.is_some(),
        )?;
        let name = track
            .external
            .as_ref()
            .map_or(request.path.as_str(), |e| e.file_name.as_str());
        Ok(Some(format!("Process {name}")))
    }

    fn ensure_free(&self, path: &str, track_id: u32) -> Result<(), AppError> {
        remux::ensure_not_remuxing(&self.jobs.active_jobs(), path)?;
        ensure_track_free(self.jobs, path, track_id)
    }

    fn installed(&self, engine: &str) -> Result<&'static Engine, AppError> {
        let engine = sync::engine(engine)?;
        self.tools.find(&engine.program).map_err(|_| {
            AppError::ToolNotFound(format!(
                "{} is not installed; install it in the Tools view.",
                engine.name
            ))
        })?;
        Ok(engine)
    }

    /// The sync to queue; silero only while it is usable, else the option's default (D70).
    fn step(&self, engine: &Engine, audio_track_id: u32) -> ProcessSync {
        let silero = sync::silero_status(self.tools, self.settings.silero).usable();
        ProcessSync {
            audio_track_id,
            engine: engine.id.to_owned(),
            values: sync::usable_values(engine, self.settings.values(engine), silero),
            reject_implausible: self.settings.reject_implausible,
            keep_audio: self.settings.keep_audio,
        }
    }

    /// Reads the name, tracks and proposal of the analysed file `path`.
    fn with_file<T>(
        &self,
        path: &str,
        read: impl FnOnce(&str, &[Track], &Proposal) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let library = library::lock(self.library);
        let file = library
            .file(path)
            .ok_or_else(|| AppError::InvalidState(format!("{path} is not in the file list.")))?;
        let FileStatus::Ready { tracks, proposal } = &file.status else {
            return Err(AppError::InvalidState(format!(
                "{} is not analysed yet.",
                file.name
            )));
        };
        read(&file.name, tracks, proposal)
    }
}

/// The audio track a sync of the subtitle `subtitle_id` uses: the chosen one, else its default
/// (D85, D120).
fn chosen_or_default(
    chosen: Option<u32>,
    tracks: &[Track],
    proposal: &Proposal,
    subtitle_id: u32,
) -> Result<u32, AppError> {
    chosen
        .or_else(|| sync::default_audio(tracks, proposal, subtitle_id))
        .ok_or_else(|| {
            AppError::InvalidState("The video has no audio track to sync to.".to_owned())
        })
}
