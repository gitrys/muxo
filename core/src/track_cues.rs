//! The cues of a subtitle track, to look at them (D97): whether Muxo took a track for forced, SDH
//! or commentary rightly. An added subtitle is read from Muxo's copy at once. A track of the file
//! is taken out with ffmpeg as "Export as SRT" does, which reads the whole file, so as a job; the
//! SRT is kept in a cache until the file changes or Muxo starts again.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::AppError;
use crate::extract::{self, ExtractTools};
use crate::jobs::{JobContext, JobKind};
use crate::library::Library;
use crate::mkvmerge::Track;
use crate::subtitle_process;
use crate::subtitles::cues::{self, CueRow};
use crate::tools::{self, ToolLocator};

pub const JOB_KIND: &str = "subtitle-cues";

/// Why the cues of subtitle track `id` of `tracks` cannot be shown; `None` when they can.
pub fn cues_blocked(tracks: &[Track], id: u32) -> Option<String> {
    let track = tracks.iter().find(|t| t.id == id)?;
    match &track.external {
        Some(external) if external.missing => Some(format!(
            "Muxo's copy of {} is missing; add the subtitle again.",
            external.file_name
        )),
        Some(_) if !subtitle_process::is_added_srt(track) => {
            Some("Muxo shows the cues of SRT subtitles only.".to_owned())
        }
        Some(_) => None,
        None => extract::extractable(tracks, id)
            .err()
            .map(|e| e.to_string()),
    }
}

/// Where the cues of track `id` of `video` are kept: named by the path, the track, and the file's
/// size and time of change, so a changed file is read again.
pub fn cache_path(cache_dir: &Path, video: &Path, id: u32) -> Result<PathBuf, AppError> {
    let meta = fs::metadata(video)
        .map_err(|e| AppError::Io(format!("{} cannot be read: {e}.", video.display())))?;
    let changed = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis());
    let key = format!(
        "{}\n{id}\n{}\n{changed}",
        video.to_string_lossy(),
        meta.len()
    );
    let hash = Sha256::digest(key.as_bytes());
    let name: String = hash.iter().take(12).map(|b| format!("{b:02x}")).collect();
    Ok(cache_dir.join(format!("{name}.srt")))
}

/// The cues of track `id` of `video` if they were read since the file last changed.
pub fn cached(cache_dir: &Path, video: &Path, id: u32) -> Result<Option<Vec<CueRow>>, AppError> {
    let path = cache_path(cache_dir, video, id)?;
    if !path.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path)
        .map_err(|e| AppError::Io(format!("{} cannot be read: {e}.", path.display())))?;
    Ok(Some(cues::cue_rows(&text)))
}

/// Empties the cache; on start, so it does not grow across runs.
pub fn clear(cache_dir: &Path) {
    if let Err(e) = fs::remove_dir_all(cache_dir)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        log::warn!("The cache of cues could not be emptied: {e}");
    }
}

/// What one job reads: track `track_id` of the listed file `path`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CuesParams {
    pub path: String,
    pub track_id: u32,
}

/// The `subtitle-cues` job kind: takes one track of a file out into the cache.
pub struct CuesKind {
    library: Arc<Mutex<Library>>,
    tools: Arc<ToolLocator>,
    cache_dir: PathBuf,
}

impl CuesKind {
    pub fn new(library: Arc<Mutex<Library>>, tools: Arc<ToolLocator>, cache_dir: PathBuf) -> Self {
        CuesKind {
            library,
            tools,
            cache_dir,
        }
    }
}

impl JobKind for CuesKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let params: CuesParams = serde_json::from_value(params.clone())
            .map_err(|e| AppError::Internal(format!("Invalid parameters: {e}.")))?;
        context.check_cancelled()?;
        let tracks = extract::ready_tracks(&self.library, &params.path)?;
        let tools = ExtractTools {
            ffmpeg: self.tools.find(&tools::FFMPEG)?,
            ffprobe: self.tools.find(&tools::FFPROBE)?,
        };
        if let Err(e) = context.progress(None, "Reading the whole file for the subtitle…") {
            log::warn!("Storing the progress of job {} failed: {e}", context.id());
        }
        let video = Path::new(&params.path);
        let target = cache_path(&self.cache_dir, video, params.track_id)?;
        fs::create_dir_all(&self.cache_dir).map_err(|e| {
            AppError::Io(format!(
                "{} could not be made: {e}.",
                self.cache_dir.display()
            ))
        })?;
        let saved = extract::extract(
            &tools,
            video,
            &tracks,
            params.track_id,
            &target,
            None,
            Some(context.cancel_flag()),
        )?;
        let count = fs::read_to_string(&saved)
            .map(|text| cues::cue_rows(&text).len())
            .unwrap_or(0);
        context.finish(&format!("Read {count} cues"), None)
    }

    /// Temporary files of an interrupted run go; a finished cache file stays good.
    fn recover(&self, _params: &serde_json::Value) -> Result<(), AppError> {
        if let Ok(entries) = fs::read_dir(&self.cache_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.to_string_lossy().ends_with(".muxo-part") {
                    let _ = fs::remove_file(path);
                }
            }
        }
        Ok(())
    }
}
