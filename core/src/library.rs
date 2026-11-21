//! The list of files the user works on. Owned by the backend; the frontend only shows snapshots
//! (AGENTS.md: the backend owns the state).
//!
//! Kept in memory for now; storing it in SQLite comes with the first MVP step.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use specta::Type;

use crate::AppError;
use crate::mkvmerge::{self, Track};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum FileStatus {
    /// Added, not analysed yet.
    Pending,
    Ready {
        tracks: Vec<Track>,
    },
    Failed {
        error: AppError,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFile {
    /// Full path, also the key of the entry.
    pub path: String,
    pub name: String,
    pub status: FileStatus,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub files: Vec<LibraryFile>,
}

#[derive(Debug, Default)]
pub struct Library {
    files: Vec<LibraryFile>,
}

impl Library {
    pub fn snapshot(&self) -> LibrarySnapshot {
        LibrarySnapshot {
            files: self.files.clone(),
        }
    }

    /// Adds the files as pending and returns those that were not in the list yet.
    pub fn add_pending(&mut self, paths: Vec<PathBuf>) -> Vec<PathBuf> {
        let mut added = Vec::new();
        for path in paths {
            let key = path_key(&path);
            if self.files.iter().any(|f| f.path == key) {
                continue;
            }
            self.files.push(LibraryFile {
                name: path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| key.clone()),
                path: key,
                status: FileStatus::Pending,
            });
            added.push(path);
        }
        added
    }

    /// Stores the analysis result of a file. Returns false if the file is not in the list.
    pub fn set_result(&mut self, path: &Path, result: Result<Vec<Track>, AppError>) -> bool {
        let key = path_key(path);
        let Some(file) = self.files.iter_mut().find(|f| f.path == key) else {
            return false;
        };
        file.status = match result {
            Ok(tracks) => FileStatus::Ready { tracks },
            Err(error) => FileStatus::Failed { error },
        };
        true
    }
}

/// Analyses `files` one after the other and calls `notify` with a fresh snapshot after each one,
/// so the frontend fills in file by file. If mkvmerge is missing, every file fails with that error.
///
/// Runs on the caller's thread; the Tauri layer starts it on a background thread. Not a job yet
/// (no cancel, no resume after restart): that comes with the job system.
pub fn analyze_files(
    library: &Mutex<Library>,
    files: &[PathBuf],
    mkvmerge_path: &Result<PathBuf, AppError>,
    notify: impl Fn(LibrarySnapshot),
) {
    for file in files {
        let result = match mkvmerge_path {
            Ok(tool) => mkvmerge::identify(tool, file),
            Err(error) => Err(error.clone()),
        };
        let snapshot = {
            let mut library = lock(library);
            library.set_result(file, result);
            library.snapshot()
        };
        notify(snapshot);
    }
}

/// Locks the library. A panic while it was held leaves plain data behind, so the lock is reused.
pub fn lock(library: &Mutex<Library>) -> std::sync::MutexGuard<'_, Library> {
    library
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}
