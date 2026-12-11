//! Backing up and restoring the database (D192): a copy of `muxo.db` the user saves where they
//! want, and a restore that waits for the next start, since the running app holds the database.
//!
//! The keys and logins stay in the system keyring and are not in the copy (D29, D51). A restore
//! keeps the current file list (`library_files`, `loose_subtitles`): it is work in progress, not a
//! setting, and the copies of added subtitles in the data folder belong to it (D96). The job list
//! is emptied; old jobs would name files of another time or PC.

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use serde::Serialize;
use specta::Type;

use crate::AppError;
use crate::db::{Db, FILE_NAME};
use crate::tools::{self, ToolFolders, ToolPackage};

/// The restore waiting for the next start, next to `muxo.db`.
const PENDING: &str = "muxo.db.restore";
/// The database as it was before the last restore.
const BEFORE: &str = "muxo.db.bak";
/// A restore that failed at the start, kept so it is not tried again on every start.
const FAILED: &str = "muxo.db.restore-failed";
/// Set in the restored database; the window shows what to set up again until it is dismissed.
const NOTICE_KEY: &str = "restore_notice";
/// The tables of the file list, kept from the current database.
const FILE_LIST: [&str; 2] = ["library_files", "loose_subtitles"];

/// Writes a consistent copy of the open database to `target` (`VACUUM INTO`), also while jobs
/// write. An existing file at `target` is replaced only once the copy is complete.
pub fn back_up(db: &Db, target: &Path) -> Result<(), AppError> {
    let partial = sibling(target, ".partial");
    remove_if_there(&partial)?;
    let partial_text = partial.to_str().ok_or_else(|| {
        AppError::InvalidInput(format!(
            "Muxo cannot write to {}: the path has characters it cannot pass on.",
            target.display()
        ))
    })?;
    if let Err(e) = db.read(|c| c.execute("VACUUM INTO ?1", [partial_text])) {
        let _ = fs::remove_file(&partial);
        return Err(e);
    }
    fs::rename(&partial, target).map_err(|e| {
        let _ = fs::remove_file(&partial);
        AppError::Io(format!(
            "The backup could not be saved as {}: {e}.",
            target.display()
        ))
    })
}

/// Checks `source` and puts a copy of it next to the database, to replace it at the next start.
/// Refuses a file that is no Muxo database or was written by a newer Muxo; then nothing changes.
pub fn stage_restore(source: &Path, data_dir: &Path) -> Result<(), AppError> {
    check_backup(source)?;
    let pending = data_dir.join(PENDING);
    let partial = sibling(&pending, ".partial");
    let copied = fs::copy(source, &partial).map_err(|e| {
        AppError::Io(format!(
            "The backup {} could not be copied to the data folder: {e}.",
            source.display()
        ))
    });
    // Opened once, which migrates it: a file that cannot be is refused now, not at the start.
    let checked = copied.and_then(|_| Db::open(&partial).map(drop));
    if let Err(e) = checked.and_then(|()| {
        fs::rename(&partial, &pending).map_err(|e| {
            AppError::Io(format!(
                "The restore could not be prepared in {}: {e}.",
                data_dir.display()
            ))
        })
    }) {
        let _ = fs::remove_file(&partial);
        return Err(e);
    }
    Ok(())
}

/// Whether a restore waits for the next start.
pub fn restore_pending(data_dir: &Path) -> bool {
    data_dir.join(PENDING).is_file()
}

/// Drops the restore that waits for the next start; none waiting is no error.
pub fn cancel_restore(data_dir: &Path) -> Result<(), AppError> {
    remove_if_there(&data_dir.join(PENDING))
}

/// At the start, before the database is opened: puts a waiting restore in place. The database
/// before it stays as `muxo.db.bak`. Returns whether a restore was applied. A restore that fails
/// leaves the database as it was and is kept as `muxo.db.restore-failed`, not tried again.
pub fn apply_pending_restore(data_dir: &Path) -> Result<bool, AppError> {
    let pending = data_dir.join(PENDING);
    if !pending.is_file() {
        return Ok(false);
    }
    match apply(data_dir, &pending) {
        Ok(()) => Ok(true),
        Err(e) => {
            let _ = fs::rename(&pending, data_dir.join(FAILED));
            Err(e)
        }
    }
}

fn apply(data_dir: &Path, pending: &Path) -> Result<(), AppError> {
    let current = data_dir.join(FILE_NAME);
    // Both opened once, which brings their tables to the same version, so the rows of the file
    // list fit; it also rolls back what a crash left half written in the current one.
    drop(Db::open(pending)?);
    let has_current = current.is_file();
    if has_current {
        drop(Db::open(&current)?);
    }
    let fail = |e: rusqlite::Error| {
        AppError::Database(format!(
            "The backup could not be prepared for this PC: {e}."
        ))
    };
    let mut restored = Connection::open(pending).map_err(fail)?;
    if has_current {
        let current_text = current.to_str().ok_or_else(|| {
            AppError::Io(format!(
                "The data folder {} has characters SQLite cannot open.",
                data_dir.display()
            ))
        })?;
        restored
            .execute("ATTACH DATABASE ?1 AS current", [current_text])
            .map_err(fail)?;
    }
    let transaction = restored.transaction().map_err(fail)?;
    if has_current {
        for table in FILE_LIST {
            transaction
                .execute_batch(&format!(
                    "DELETE FROM main.{table}; INSERT INTO main.{table} SELECT * FROM current.{table};"
                ))
                .map_err(fail)?;
        }
    }
    transaction.execute("DELETE FROM jobs", []).map_err(fail)?;
    transaction
        .execute(
            "INSERT INTO settings (key, value) VALUES (?1, 'true')
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [NOTICE_KEY],
        )
        .map_err(fail)?;
    transaction.commit().map_err(fail)?;
    if has_current {
        restored
            .execute("DETACH DATABASE current", [])
            .map_err(fail)?;
    }
    restored.close().map_err(|(_, e)| fail(e))?;

    if has_current {
        let before = data_dir.join(BEFORE);
        remove_if_there(&before)?;
        fs::rename(&current, &before).map_err(|e| {
            AppError::Io(format!(
                "The database could not be kept as {}: {e}.",
                before.display()
            ))
        })?;
    }
    fs::rename(pending, &current).map_err(|e| {
        // Back as it was, so Muxo starts with the database it had.
        if has_current {
            let _ = fs::rename(data_dir.join(BEFORE), &current);
        }
        AppError::Io(format!(
            "The restored database could not be put in place as {}: {e}.",
            current.display()
        ))
    })
}

/// Refuses a file that is not a database of Muxo, before anything is copied.
fn check_backup(source: &Path) -> Result<(), AppError> {
    let not_muxo = || {
        AppError::InvalidInput(format!(
            "{} is no backup of Muxo's database.",
            source.display()
        ))
    };
    if !source.is_file() {
        return Err(AppError::InvalidInput(format!(
            "{} was not found.",
            source.display()
        )));
    }
    let connection = Connection::open_with_flags(source, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| not_muxo())?;
    let settings: Option<i64> = connection
        .query_row(
            "SELECT version FROM schema_versions WHERE table_name = 'settings'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| not_muxo())?;
    match settings {
        Some(_) => Ok(()),
        None => Err(not_muxo()),
    }
}

/// Whether the database was just restored and the window has not yet shown what to set up.
pub fn notice_due(db: &Db) -> Result<bool, AppError> {
    db.read(|c| {
        c.query_row(
            "SELECT 1 FROM settings WHERE key = ?1",
            [NOTICE_KEY],
            |_| Ok(()),
        )
        .optional()
        .map(|found| found.is_some())
    })
}

/// The notice after a restore was seen; it does not come again.
pub fn dismiss_notice(db: &Db) -> Result<(), AppError> {
    db.write(|t| t.execute("DELETE FROM settings WHERE key = ?1", [NOTICE_KEY]))
        .map(drop)
}

/// Something a restored database expects that this PC does not have (D192).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RestoreGap {
    TmdbKey,
    SubdlKey,
    OpenSubtitlesKey,
    OpenSubtitlesLogin,
    /// The SubSource key (D194).
    SubSourceKey,
    /// The Jimaku key (D195).
    JimakuKey,
    /// A server whose SSH login was set up, without its key in this keyring.
    ServerLogin {
        name: String,
    },
    /// A folder chosen for a tool that is not there.
    ToolFolder {
        package: ToolPackage,
        folder: String,
    },
}

/// What the window shows after a restore.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RestoreNotice {
    /// Why the restore could not be put in place at the start; the database is as it was.
    pub failed: Option<String>,
    pub gaps: Vec<RestoreGap>,
}

/// The folders chosen for tools that this PC does not have.
pub fn missing_tool_folders(folders: &ToolFolders) -> Vec<RestoreGap> {
    tools::packages()
        .filter_map(|package| {
            let folder = folders.get(package)?;
            (!Path::new(folder).is_dir()).then(|| RestoreGap::ToolFolder {
                package,
                folder: folder.to_owned(),
            })
        })
        .collect()
}

/// `path` with `suffix` added to its file name.
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn remove_if_there(path: &Path) -> Result<(), AppError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(AppError::Io(format!(
            "{} could not be removed: {e}.",
            path.display()
        ))),
    }
}
