//! One Muxo per data folder (D166). A second Muxo on the same database would take the jobs of the
//! first for interrupted ones, clean up after them (e.g. delete the remux's `.partial.mkv`) and
//! run the queued ones beside it. The lock is the system's file lock on `muxo.lock` in the data
//! folder: it lasts while the process keeps the file open and ends with it, also after a crash,
//! so no stale lock is left. Builds with other data folders (e.g. two checkouts) run side by side.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::Path;

use crate::AppError;

/// The file in the data folder that is locked.
pub const LOCK_FILE: &str = "muxo.lock";

/// Held as long as this Muxo runs; dropping it ends the lock.
#[derive(Debug)]
pub struct InstanceLock {
    _file: File,
}

impl InstanceLock {
    /// Locks the data folder for this process. `Ok(None)`: another process holds it, i.e. a
    /// Muxo with this data folder is running.
    pub fn acquire(data_dir: &Path) -> Result<Option<Self>, AppError> {
        let failed = |e: std::io::Error| {
            AppError::Io(format!(
                "The data folder {} could not be locked: {e}.",
                data_dir.display()
            ))
        };
        fs::create_dir_all(data_dir).map_err(failed)?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(data_dir.join(LOCK_FILE))
            .map_err(failed)?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Self { _file: file })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(e)) => Err(failed(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("muxo-test-lock-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_second_muxo_on_the_same_data_folder_is_refused_until_the_first_ends() {
        let dir = folder("same");
        let other = folder("other");

        let first = InstanceLock::acquire(&dir).unwrap();
        assert!(first.is_some(), "the folder is created and locked");
        assert!(InstanceLock::acquire(&dir).unwrap().is_none());
        // Another data folder is not affected.
        let beside = InstanceLock::acquire(&other).unwrap();
        assert!(beside.is_some());

        drop(first);
        assert!(InstanceLock::acquire(&dir).unwrap().is_some());

        drop(beside);
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&other);
    }
}
