//! Backing up and restoring the database (D192): a copy of `muxo.db` the user saves where they
//! want, and a restore that waits for the next start, since the running app holds the database.
//!
//! The keys and logins stay in the system keyring and are not in the copy (D29, D51). A restore
//! keeps the current file list (`library_files`, `loose_subtitles`): it is work in progress, not a
//! setting, and the copies of added subtitles in the data folder belong to it (D96). The job list
//! is emptied; old jobs would name files of another time or PC.
//!
//! With keys (D201) the copy also holds the keys and logins, encrypted with a password the user
//! chooses: a table `backup_secrets` only in the copy, one row. Argon2id makes the key from the
//! password and a random salt, AES-256-GCM encrypts; a wrong password or a changed file fails the
//! tag. After a restore the window asks for the password; the keys go to the keyring only then.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use aes_gcm::aead::Aead;
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::db::{Db, FILE_NAME};
use crate::secrets::KeyringEntry;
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
pub fn back_up(
    db: &Db,
    target: &Path,
    with_keys: Option<(&SecretBundle, &str)>,
) -> Result<(), AppError> {
    let partial = sibling(target, ".partial");
    remove_if_there(&partial)?;
    let partial_text = partial.to_str().ok_or_else(|| {
        AppError::InvalidInput(format!(
            "Muxo cannot write to {}: the path has characters it cannot pass on.",
            target.display()
        ))
    })?;
    let written = db
        .read(|c| c.execute("VACUUM INTO ?1", [partial_text]))
        .and_then(|_| write_keys(&partial, with_keys));
    if let Err(e) = written {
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

/// The table of the keys in a backup; never one of the app's own tables.
const KEYS_TABLE: &str = "backup_secrets";
/// Version of what the table holds, for a later change of the method.
const KEYS_FORMAT: i64 = 1;
/// The shortest password for the keys: 12 since D214 (was 8, D201); the file holds server logins.
pub const MIN_PASSWORD: usize = 12;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;

/// The keys and logins of a backup (D201): each entry of the central list Muxo has, and the SSH
/// keys of the servers by their id. Never printed.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretBundle {
    pub entries: BTreeMap<KeyringEntry, String>,
    pub ssh_keys: BTreeMap<u32, String>,
}

impl std::fmt::Debug for SecretBundle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretBundle")
            .field("entries", &self.entries.keys().collect::<Vec<_>>())
            .field("ssh_keys", &self.ssh_keys.keys().collect::<Vec<_>>())
            .finish()
    }
}

/// The settings of Argon2id kept with the keys, so a later Muxo can read an older backup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct KdfParams {
    memory_kib: u32,
    iterations: u32,
    lanes: u32,
}

/// Stronger than the crate's default (19 MiB, 2 passes; audit ta08 N4, D214): 64 MiB and 3
/// passes, a fraction of a second on a PC. Older backups keep their own settings in the file and
/// still open.
const KDF: KdfParams = KdfParams {
    memory_kib: 64 * 1024,
    iterations: 3,
    lanes: 1,
};

impl KdfParams {
    /// Settings a backup may ask for (audit 2026-12-11 ta08 N3, D204): the file comes from
    /// outside, and 4 billion iterations or 4 GiB of memory would hang Muxo or run it out of
    /// memory before the password is even checked. The bounds leave room for stronger settings
    /// of a later Muxo (8 MiB to 1 GiB, up to 20 passes, up to 8 lanes).
    fn bounded(self) -> bool {
        (8 * 1024..=1024 * 1024).contains(&self.memory_kib)
            && (1..=20).contains(&self.iterations)
            && (1..=8).contains(&self.lanes)
    }
}

fn derive_key(password: &str, salt: &[u8], kdf: KdfParams) -> Result<[u8; 32], AppError> {
    let failed =
        |e: String| AppError::Internal(format!("The password could not be prepared: {e}."));
    let params = Params::new(kdf.memory_kib, kdf.iterations, kdf.lanes, Some(32))
        .map_err(|e| failed(e.to_string()))?;
    let mut key = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| failed(e.to_string()))?;
    Ok(key)
}

/// A password long enough for the keys.
pub fn check_password(password: &str) -> Result<(), AppError> {
    if password.chars().count() < MIN_PASSWORD {
        return Err(AppError::InvalidInput(format!(
            "The password needs at least {MIN_PASSWORD} characters."
        )));
    }
    Ok(())
}

/// Puts the keys, encrypted, into the copy at `path`, or makes sure it holds none.
fn write_keys(path: &Path, with_keys: Option<(&SecretBundle, &str)>) -> Result<(), AppError> {
    let fail = |e: rusqlite::Error| {
        AppError::Database(format!("The keys could not be put into the backup: {e}."))
    };
    let connection = Connection::open(path).map_err(fail)?;
    connection
        .execute_batch(&format!("DROP TABLE IF EXISTS {KEYS_TABLE};"))
        .map_err(fail)?;
    let Some((bundle, password)) = with_keys else {
        return Ok(());
    };
    check_password(password)?;
    let plain = serde_json::to_vec(bundle)
        .map_err(|e| AppError::Internal(format!("The keys could not be written: {e}.")))?;
    let salt: [u8; SALT_LEN] = rand::random();
    let nonce: [u8; NONCE_LEN] = rand::random();
    let key = derive_key(password, &salt, KDF)?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| AppError::Internal(format!("The keys could not be encrypted: {e}.")))?;
    let sealed = cipher
        .encrypt(&Nonce::from(nonce), plain.as_slice())
        .map_err(|e| AppError::Internal(format!("The keys could not be encrypted: {e}.")))?;
    let kdf = serde_json::to_string(&KDF)
        .map_err(|e| AppError::Internal(format!("The keys could not be written: {e}.")))?;
    connection
        .execute_batch(&format!(
            "CREATE TABLE {KEYS_TABLE} (
                 id INTEGER PRIMARY KEY CHECK (id = 1),
                 format INTEGER NOT NULL,
                 kdf TEXT NOT NULL,
                 salt BLOB NOT NULL,
                 nonce BLOB NOT NULL,
                 sealed BLOB NOT NULL
             );"
        ))
        .map_err(fail)?;
    connection
        .execute(
            &format!(
                "INSERT INTO {KEYS_TABLE} (id, format, kdf, salt, nonce, sealed)
                 VALUES (1, ?1, ?2, ?3, ?4, ?5)"
            ),
            params![KEYS_FORMAT, kdf, &salt[..], &nonce[..], sealed],
        )
        .map_err(fail)?;
    Ok(())
}

/// Whether the database holds keys from a restored backup that were not yet taken or skipped.
pub fn keys_waiting(db: &Db) -> Result<bool, AppError> {
    db.read(|c| {
        c.query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [KEYS_TABLE],
            |_| Ok(()),
        )
        .optional()
        .map(|found| found.is_some())
    })
}

/// Decrypts the keys of a restored backup with `password`. A wrong password, or a file changed
/// since, is refused; the keys stay for another try.
pub fn open_keys(db: &Db, password: &str) -> Result<SecretBundle, AppError> {
    type Row = (i64, String, Vec<u8>, Vec<u8>, Vec<u8>);
    let row: Option<Row> = db.read(|c| {
        c.query_row(
            &format!("SELECT format, kdf, salt, nonce, sealed FROM {KEYS_TABLE} WHERE id = 1"),
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .optional()
    })?;
    let unreadable = || {
        AppError::InvalidInput("The keys in this backup cannot be read by this Muxo.".to_owned())
    };
    let Some((format, kdf, salt, nonce, sealed)) = row else {
        return Err(AppError::InvalidState(
            "There are no keys from a backup to import.".to_owned(),
        ));
    };
    if format != KEYS_FORMAT {
        return Err(unreadable());
    }
    let kdf: KdfParams = serde_json::from_str(&kdf).map_err(|_| unreadable())?;
    if !kdf.bounded() {
        return Err(unreadable());
    }
    let nonce: [u8; NONCE_LEN] = nonce.try_into().map_err(|_| unreadable())?;
    let key = derive_key(password, &salt, kdf)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| unreadable())?;
    let plain = cipher
        .decrypt(&Nonce::from(nonce), sealed.as_slice())
        .map_err(|_| {
            AppError::InvalidInput("The password does not fit the keys of this backup.".to_owned())
        })?;
    serde_json::from_slice(&plain).map_err(|_| unreadable())
}

/// Removes the keys of a restored backup: taken, or skipped by the user.
pub fn drop_keys(db: &Db) -> Result<(), AppError> {
    db.write(|t| t.execute_batch(&format!("DROP TABLE IF EXISTS {KEYS_TABLE};")))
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
/// Keys not taken by then are dropped, as skipped.
pub fn dismiss_notice(db: &Db) -> Result<(), AppError> {
    db.write(|t| {
        t.execute("DELETE FROM settings WHERE key = ?1", [NOTICE_KEY])?;
        t.execute_batch(&format!("DROP TABLE IF EXISTS {KEYS_TABLE};"))
    })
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
    /// The backup holds keys and logins; the window asks for their password (D201).
    pub keys_waiting: bool,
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
