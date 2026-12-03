//! Files Muxo keeps for a track of a video between jobs, in a folder of its temp folder: the cues
//! of a track (D97) and the audio a sync cut out (D101). A file is named by the video's path, the
//! track, and the video's size and time of change, so a changed video is read again. The folders
//! are emptied when Muxo starts, so they do not grow across runs; the audio only when its setting
//! says so (D122), else it keeps what belongs to files not yet done.

use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use sha2::{Digest, Sha256};

use crate::AppError;

/// The name (without extension) of what is kept for track `id` of `video`.
pub fn key(video: &Path, id: u32) -> Result<String, AppError> {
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
    Ok(hash.iter().take(12).map(|b| format!("{b:02x}")).collect())
}

/// A name for `video` by its path alone, so what is kept for it is found again after the video
/// changed (D122): the prefix of [`key`]'s files that go with the video.
pub fn video_key(video: &Path) -> String {
    let hash = Sha256::digest(video.to_string_lossy().as_bytes());
    hash.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Empties the folder `dir` of kept `what` (for the log); nothing there is no error.
pub fn clear(dir: &Path, what: &str) {
    if let Err(e) = fs::remove_dir_all(dir)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        log::warn!("The cache of {what} could not be emptied: {e}");
    }
}
