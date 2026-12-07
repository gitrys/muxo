//! Processing an added subtitle from the Subtitles tab (D74, issue #11 part 4a, inventory 7.5):
//! remove the text for the hearing impaired from Muxo's copy (D66 rules), then sync the copy to
//! an audio track (D68), as one job per subtitle. One job, not two, so a failed HI step does not
//! go on to the sync, and a refused sync keeps the HI step: each step replaces the copy on its
//! own, in one go. The user's own file is never touched.
//!
//! A subtitle without a video (D116) gets the HI step only; its result is then saved next to the
//! user's file as `<name>.no-hi.srt` (`loose_target`), since there is no remux to take it.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::external::ExternalSubtitle;
use crate::folders;
use crate::jobs::{JobContext, JobKind, JobManager, JobOutcome};
use crate::library::{self, FileStatus, LOOSE_ID, Library, LibrarySnapshot};
use crate::mkvmerge::Track;
use crate::subtitles::hi::{self, HiRules};
use crate::sync::{self, OptionValues, SyncInput};
use crate::tools::ToolLocator;

pub const JOB_KIND: &str = "subtitle-process";

/// Refuses a change to the added subtitle `track_id` of `path` while a sync or processing of it
/// waits or runs (D103, D104): it would write the same copy. Removing it is refused too (D68
/// addendum): a subtitle added again would get the same ID and copy, and the old job would write
/// its result there.
pub fn ensure_no_subtitle_job(
    jobs: &JobManager,
    path: &str,
    track_id: u32,
) -> Result<(), AppError> {
    if jobs
        .find_active_on_track(&[sync::JOB_KIND, JOB_KIND], path, track_id)?
        .is_some()
    {
        return Err(AppError::InvalidState(
            "This subtitle is being synced or processed; wait for it or cancel it first."
                .to_owned(),
        ));
    }
    Ok(())
}

/// What the window asks for one row of the Subtitles tab.
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProcessRequest {
    /// The listed video, or the file of a subtitle without a video (D116).
    pub path: String,
    /// Its added subtitle; [`LOOSE_ID`] for one without a video.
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
    /// How long the cut-out audio is kept (D122); missing in jobs queued before: the default.
    #[serde(default)]
    pub keep_audio: sync::AudioKeeping,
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

/// Refuses a sync or processing of the subtitle `track_id` of `path` while one of either waits or
/// runs on it, from Main's "Sync to audio…" (D68) and the Subtitles tab (D74) alike: a second one
/// would run on what the first wrote, and a double click queued two.
pub fn ensure_track_free(jobs: &JobManager, path: &str, track_id: u32) -> Result<(), AppError> {
    if jobs
        .find_active_on_track(&[JOB_KIND, sync::JOB_KIND], path, track_id)?
        .is_some()
    {
        return Err(AppError::InvalidState(
            "This subtitle already waits for or is in a sync or processing.".to_owned(),
        ));
    }
    Ok(())
}

/// [`check`] for a subtitle without a video (D116): the HI step only, there is nothing to sync
/// to. Returns its track.
pub fn check_loose(
    subtitle: &ExternalSubtitle,
    track_id: u32,
    remove_hi: bool,
    sync: bool,
) -> Result<Track, AppError> {
    if sync {
        return Err(AppError::InvalidInput(
            "A sync needs a video: add the subtitle to a video for that.".to_owned(),
        ));
    }
    if track_id != LOOSE_ID {
        return Err(AppError::InvalidState(format!(
            "Track {track_id} is no added subtitle."
        )));
    }
    let track = subtitle.current_track();
    check(std::slice::from_ref(&track), track_id, remove_hi, None)?;
    Ok(track)
}

/// The folder the result of the subtitle without a video `original` goes to (D116): its own, or
/// the one of the archive it lies in.
fn loose_folder(original: &Path) -> Result<PathBuf, AppError> {
    let file = match folders::archive::locate(original) {
        Some((archive, inner)) if !inner.is_empty() => archive,
        _ => original.to_path_buf(),
    };
    file.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .ok_or_else(|| AppError::InvalidInput(format!("{} has no folder.", original.display())))
}

/// The name of the HI-free version of `original`: `Film.en.srt` → `Film.en.no-hi.srt`, which
/// Muxo and players read as "HI removed" (D66).
fn no_hi_name(original: &Path) -> String {
    let stem = original
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "subtitle".to_owned());
    format!("{stem}.no-hi.srt")
}

/// Where the result of a subtitle without a video is saved (D116), see [`loose_target`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LooseTarget {
    pub path: PathBuf,
    /// Muxo has just taken the name with an empty file (DS B8); it goes again if saving fails.
    pub reserved: bool,
}

/// Where the result of the subtitle without a video `original` is saved (D116): the file saved
/// for it before, which is Muxo's own and is replaced; else `<name>.no-hi.srt` next to it (next
/// to its archive), with a number when that name is taken: never over another file. That name is
/// taken at once with an empty file, so nothing that appears meanwhile is replaced either, and a
/// name that cannot be checked is an error (DS B8).
pub fn loose_target(original: &Path, saved_before: Option<&Path>) -> Result<LooseTarget, AppError> {
    if let Some(before) = saved_before {
        return Ok(LooseTarget {
            path: before.to_path_buf(),
            reserved: false,
        });
    }
    let path = crate::extract::reserve_free_path(&loose_folder(original)?, &no_hi_name(original))?;
    Ok(LooseTarget {
        path,
        reserved: true,
    })
}

/// The temporary file a result for `original` is written to before it gets its name; one per
/// subtitle, so a crash leaves nothing `recover` cannot find.
fn loose_part(original: &Path) -> Result<PathBuf, AppError> {
    Ok(loose_folder(original)?.join(format!(".{}.muxo-part", no_hi_name(original))))
}

/// Saves Muxo's copy `copy` as `target` for the subtitle without a video `original`, in one step:
/// a failure leaves a file saved before as it was and removes a name just reserved for it.
pub fn save_loose(original: &Path, copy: &Path, target: &LooseTarget) -> Result<(), AppError> {
    let io = |path: &Path, e: std::io::Error| AppError::Io(format!("{}: {e}.", path.display()));
    let saved = loose_part(original).and_then(|part| {
        fs::copy(copy, &part).map_err(|e| io(&part, e))?;
        fs::rename(&part, &target.path).map_err(|e| {
            let _ = fs::remove_file(&part);
            io(&target.path, e)
        })
    });
    if saved.is_err() && target.reserved {
        let _ = fs::remove_file(&target.path);
    }
    saved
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

/// What a job works on, checked when it runs.
struct Target {
    /// The listed video, for the messages; `None` for a subtitle without one (D116).
    video_name: Option<String>,
    copy: PathBuf,
    charset: Option<String>,
    subtitle_name: String,
    loose: Option<Loose>,
}

/// A subtitle without a video (D116): its file, where its result went, whether its copy was
/// changed before this job.
struct Loose {
    original: PathBuf,
    saved_to: Option<PathBuf>,
    changed: bool,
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
    fn target(&self, params: &ProcessParams) -> Result<Target, AppError> {
        let library = library::lock(&self.library);
        if library.file(&params.path).is_none()
            && let Some(loose) = library.loose(&params.path)
        {
            let track = check_loose(
                &loose.subtitle,
                params.track_id,
                params.remove_hi.is_some(),
                params.sync.is_some(),
            )?;
            let external = track
                .external
                .ok_or_else(|| AppError::Internal("The subtitle has no copy.".to_owned()))?;
            return Ok(Target {
                video_name: None,
                copy: PathBuf::from(&external.path),
                charset: external.charset,
                subtitle_name: external.file_name,
                loose: Some(Loose {
                    original: PathBuf::from(&loose.subtitle.original),
                    saved_to: loose.saved_to.as_ref().map(PathBuf::from),
                    changed: loose.subtitle.changed,
                }),
            });
        }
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
        Ok(Target {
            video_name: Some(file.name.clone()),
            copy: PathBuf::from(&external.path),
            charset: external.charset.clone(),
            subtitle_name: external.file_name.clone(),
            loose: None,
        })
    }

    /// [`Self::rewritten`] for a subtitle without a video (D116): changed only when `changed`.
    fn loose_rewritten(
        &self,
        params: &ProcessParams,
        cues: usize,
        changed: bool,
    ) -> Result<(), AppError> {
        let snapshot = {
            let mut library = library::lock(&self.library);
            library.loose_synced(&params.path, cues, changed)?;
            library.snapshot()
        };
        (self.notify)(snapshot);
        Ok(())
    }

    /// Saves the result of the subtitle without a video (D116) next to the user's file and notes
    /// where; says so, or that there was nothing to save.
    fn save_loose(
        &self,
        params: &ProcessParams,
        target: &Target,
        loose: &Loose,
        removed: &hi::HiRemoved,
    ) -> Result<String, AppError> {
        let changed_now = removed.changed > 0 || removed.cues_before != removed.cues_after;
        if !changed_now && !loose.changed {
            return Ok("Nothing to save: it is as it was added.".to_owned());
        }
        let saved = loose_target(&loose.original, loose.saved_to.as_deref())?;
        save_loose(&loose.original, &target.copy, &saved)?;
        let saved = saved.path;
        let snapshot = {
            let mut library = library::lock(&self.library);
            library.loose_saved(&params.path, saved.to_string_lossy().into_owned())?;
            library.snapshot()
        };
        (self.notify)(snapshot);
        let name = saved.file_name().map_or_else(
            || saved.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        Ok(format!("Saved as {name}."))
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
        let target = self.target(&params)?;
        let copy = target.copy.clone();
        let mut charset = target.charset.clone();
        let subtitle_name = target.subtitle_name.clone();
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
            if target.loose.is_some() {
                let changed = removed.changed > 0 || removed.cues_before != removed.cues_after;
                self.loose_rewritten(&params, removed.cues_after, changed)?;
            } else {
                self.rewritten(&params, removed.cues_after)?;
            }
            charset = Some("UTF-8".to_owned());
            said.push(hi_message(&removed, &subtitle_name));
            if let Some(loose) = &target.loose {
                said.push(self.save_loose(&params, &target, loose, &removed)?);
            }
        }

        if let Some(step) = &params.sync {
            context.check_cancelled()?;
            let file_name = target.video_name.clone().ok_or_else(|| {
                AppError::InvalidInput(
                    "A sync needs a video: add the subtitle to a video for that.".to_owned(),
                )
            })?;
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
                    keep_audio: step.keep_audio,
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

    /// A work folder and a half-written copy left by a crash go; the copy itself is whole. The
    /// work folder at once, as a queued job may use it right after; the part files in the
    /// background (D161), as one lies beside a loose subtitle, maybe on a server that is off.
    fn recover(&self, params: &serde_json::Value) -> Result<(), AppError> {
        let _ = fs::remove_dir_all(self.work_dir());
        if let Ok(params) = serde_json::from_value::<ProcessParams>(params.clone())
            && let Ok(target) = self.target(&params)
        {
            let copy_part = part_of(&target.copy);
            let loose = target.loose.map(|l| l.original);
            crate::jobs::clean_up_in_background("subtitle-process-cleanup", move || {
                let _ = fs::remove_file(copy_part);
                if let Some(part) = loose.and_then(|original| loose_part(&original).ok()) {
                    let _ = fs::remove_file(part);
                }
            });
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
