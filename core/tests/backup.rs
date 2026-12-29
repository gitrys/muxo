//! Backing up and restoring the database (D192): the copy, the restore at the next start, the
//! file list kept from the current database, the emptied job list, the notice and the refusals.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use muxo_core::AppError;
use muxo_core::backup::{self, RestoreGap, RestoredList, SecretBundle};
use muxo_core::db::Db;
use muxo_core::secrets::KeyringEntry;
use muxo_core::settings::Settings;
use muxo_core::tools::{ToolFolders, ToolPackage};

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let dir =
            std::env::temp_dir().join(format!("muxo-test-backup-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn open(dir: &Path) -> Arc<Db> {
    Arc::new(Db::open_in(dir).unwrap())
}

fn add_file(db: &Db, path: &str) {
    db.write(|t| {
        t.execute(
            "INSERT INTO library_files (path, name, position, status, added_at)
             VALUES (?1, ?1, 0, 'ready', 0)",
            [path],
        )
    })
    .unwrap();
}

fn files(db: &Db) -> Vec<String> {
    db.read(|c| {
        let mut statement = c.prepare("SELECT path FROM library_files ORDER BY path")?;
        let rows = statement.query_map([], |row| row.get(0))?;
        rows.collect()
    })
    .unwrap()
}

fn add_job(db: &Db) {
    db.write(|t| {
        t.execute(
            "INSERT INTO jobs (kind, title, params, state, created_at, updated_at)
             VALUES ('remux', 'Old job', '{}', 'interrupted', 0, 0)",
            [],
        )
    })
    .unwrap();
}

fn job_count(db: &Db) -> i64 {
    db.read(|c| c.query_row("SELECT COUNT(*) FROM jobs", [], |row| row.get(0)))
        .unwrap()
}

fn output_dir(db: &Arc<Db>) -> Option<PathBuf> {
    Settings::load(Arc::clone(db))
        .unwrap()
        .output_dir()
        .map(Path::to_path_buf)
}

#[test]
fn a_backup_restored_at_the_next_start_brings_its_settings_and_keeps_the_file_list() {
    let temp = TempDir::new("restore");
    let data = temp.0.join("data");
    let out_old = temp.0.join("out-old");
    let out_new = temp.0.join("out-new");
    fs::create_dir_all(&out_old).unwrap();
    fs::create_dir_all(&out_new).unwrap();
    let copy = temp.0.join("saved").join("muxo-backup.db");
    fs::create_dir_all(copy.parent().unwrap()).unwrap();

    // The state backed up: one output folder, one file, one job.
    {
        let db = open(&data);
        let mut settings = Settings::load(Arc::clone(&db)).unwrap();
        settings.set_output_dir(out_old.to_str().unwrap()).unwrap();
        add_file(&db, "backed-up.mkv");
        add_job(&db);
        backup::back_up(&db, &copy, None).unwrap();
        // A second backup replaces the first.
        backup::back_up(&db, &copy, None).unwrap();
        assert!(!backup::notice_due(&db).unwrap());
    }

    // Later: another output folder and another file list, then the restore.
    {
        let db = open(&data);
        let mut settings = Settings::load(Arc::clone(&db)).unwrap();
        settings.set_output_dir(out_new.to_str().unwrap()).unwrap();
        db.write(|t| t.execute("DELETE FROM library_files", []))
            .unwrap();
        add_file(&db, "current.mkv");
        backup::stage_restore(&copy, &data).unwrap();
        assert!(backup::restore_pending(&data));
        // Nothing changed while Muxo runs.
        assert_eq!(output_dir(&db).as_deref(), Some(out_new.as_path()));
    }

    // The next start.
    assert_eq!(
        backup::apply_pending_restore(&data).unwrap(),
        Some(RestoredList::Kept)
    );
    assert!(!backup::restore_pending(&data));
    assert!(data.join("muxo.db.bak").is_file());
    let db = open(&data);
    assert_eq!(output_dir(&db).as_deref(), Some(out_old.as_path()));
    assert_eq!(files(&db), vec!["current.mkv".to_owned()]);
    assert_eq!(job_count(&db), 0);
    assert!(backup::notice_due(&db).unwrap());
    backup::dismiss_notice(&db).unwrap();
    assert!(!backup::notice_due(&db).unwrap());
    drop(db);

    // Without a waiting restore, a start changes nothing.
    assert_eq!(backup::apply_pending_restore(&data).unwrap(), None);
}

#[test]
fn a_cancelled_restore_is_not_applied() {
    let temp = TempDir::new("cancel");
    let data = temp.0.join("data");
    let copy = temp.0.join("copy.db");
    {
        let db = open(&data);
        backup::back_up(&db, &copy, None).unwrap();
    }
    backup::stage_restore(&copy, &data).unwrap();
    backup::cancel_restore(&data).unwrap();
    assert!(!backup::restore_pending(&data));
    assert_eq!(backup::apply_pending_restore(&data).unwrap(), None);
    assert!(!data.join("muxo.db.bak").exists());
    // Cancelling again is no error.
    backup::cancel_restore(&data).unwrap();
}

fn refused(result: Result<(), AppError>) -> String {
    match result {
        Err(AppError::InvalidInput(message) | AppError::Database(message)) => message,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn files_that_are_no_backup_of_this_muxo_are_refused_and_nothing_waits() {
    let temp = TempDir::new("refuse");
    let data = temp.0.join("data");
    drop(open(&data));

    let text = temp.0.join("notes.db");
    fs::write(&text, "not a database").unwrap();
    assert!(refused(backup::stage_restore(&text, &data)).contains("no backup"));

    // A SQLite file of another program.
    let other = temp.0.join("other.db");
    rusqlite::Connection::open(&other)
        .unwrap()
        .execute_batch("CREATE TABLE things (id INTEGER);")
        .unwrap();
    assert!(refused(backup::stage_restore(&other, &data)).contains("no backup"));

    // Written by a newer Muxo: a table version this one does not know.
    let newer = temp.0.join("newer.db");
    {
        let db = open(&temp.0.join("newer"));
        backup::back_up(&db, &newer, None).unwrap();
    }
    rusqlite::Connection::open(&newer)
        .unwrap()
        .execute(
            "UPDATE schema_versions SET version = 999 WHERE table_name = 'settings'",
            [],
        )
        .unwrap();
    assert!(refused(backup::stage_restore(&newer, &data)).contains("newer Muxo"));

    assert!(
        refused(backup::stage_restore(&temp.0.join("missing.db"), &data)).contains("not found")
    );
    assert!(!backup::restore_pending(&data));
    assert!(
        fs::read_dir(&data)
            .unwrap()
            .flatten()
            .all(|entry| !entry.file_name().to_string_lossy().contains("partial"))
    );
}

#[test]
fn a_restore_that_fails_at_the_start_leaves_the_database_and_is_not_tried_again() {
    let temp = TempDir::new("failed");
    let data = temp.0.join("data");
    let out = temp.0.join("out");
    fs::create_dir_all(&out).unwrap();
    {
        let db = open(&data);
        let mut settings = Settings::load(Arc::clone(&db)).unwrap();
        settings.set_output_dir(out.to_str().unwrap()).unwrap();
    }
    // A waiting file that became unusable after it was checked.
    fs::write(data.join("muxo.db.restore"), "broken").unwrap();
    assert!(backup::apply_pending_restore(&data).is_err());
    assert!(!backup::restore_pending(&data));
    assert!(data.join("muxo.db.restore-failed").is_file());
    let db = open(&data);
    assert_eq!(output_dir(&db).as_deref(), Some(out.as_path()));
    assert!(!backup::notice_due(&db).unwrap());
}

/// Where the page `number` (from 1) of a database with SQLite's usual page size lies.
fn page(bytes: &[u8], number: usize) -> std::ops::Range<usize> {
    let size = usize::from(u16::from_be_bytes([bytes[16], bytes[17]]));
    (number - 1) * size..number * size
}

/// The first page of the file list.
fn root_page(db: &Db) -> u32 {
    db.read(|c| {
        c.query_row(
            "SELECT rootpage FROM sqlite_master WHERE name = 'library_files'",
            [],
            |row| row.get(0),
        )
    })
    .unwrap()
}

/// D231: a damaged database, or one of a newer Muxo, gives way to the backup, with its file list.
#[test]
fn a_backup_replaces_a_database_that_cannot_be_read() {
    for case in ["all", "half", "file list", "newer"] {
        let temp = TempDir::new(&format!("damaged-{}", case.replace(' ', "-")));
        let data = temp.0.join("data");
        let out = temp.0.join("out");
        fs::create_dir_all(&out).unwrap();
        let copy = temp.0.join("copy.db");
        let list_page: u32;
        {
            let db = open(&data);
            let mut settings = Settings::load(Arc::clone(&db)).unwrap();
            settings.set_output_dir(out.to_str().unwrap()).unwrap();
            add_file(&db, "backed-up.mkv");
            backup::back_up(&db, &copy, None).unwrap();
            add_file(&db, "since-then.mkv");
            add_job(&db);
            list_page = root_page(&db);
            if case == "newer" {
                db.write(|t| t.execute("UPDATE schema_versions SET version = 999", []))
                    .unwrap();
            }
        }
        let file = data.join("muxo.db");
        let mut bytes = fs::read(&file).unwrap();
        let half = bytes.len() / 2;
        match case {
            "all" => bytes.fill(7),
            "half" => bytes[half..].fill(7),
            "file list" => {
                let range = page(&bytes, usize::try_from(list_page).unwrap());
                bytes[range].fill(7);
            }
            _ => {}
        }
        fs::write(&file, &bytes).unwrap();
        assert_eq!(Db::open_in(&data).is_ok(), case == "file list", "{case}");
        // An earlier restore's copy, and what SQLite left beside the damaged file.
        fs::write(data.join("muxo.db.bak"), "before").unwrap();
        fs::write(data.join("muxo.db-journal"), "left over").unwrap();

        backup::stage_restore(&copy, &data).unwrap();
        assert_eq!(
            backup::apply_pending_restore(&data).unwrap(),
            Some(RestoredList::FromBackup),
            "{case}"
        );
        assert!(!data.join("muxo.db-journal").exists(), "{case}");
        let db = open(&data);
        assert_eq!(output_dir(&db).as_deref(), Some(out.as_path()), "{case}");
        assert_eq!(files(&db), ["backed-up.mkv"], "{case}");
        assert_eq!(job_count(&db), 0, "{case}");
        assert_eq!(fs::read(data.join("muxo.db.damaged")).unwrap(), bytes);
        assert_eq!(fs::read(data.join("muxo.db.bak")).unwrap(), b"before");
        assert!(backup::notice_due(&db).unwrap() && backup::list_restored(&db).unwrap());
        backup::dismiss_notice(&db).unwrap();
        assert!(!backup::list_restored(&db).unwrap());
    }
}

/// D231: with the damage in the backup, the restore fails and the good file list stays.
#[test]
fn a_damaged_backup_does_not_cost_the_current_file_list() {
    let temp = TempDir::new("damaged-backup");
    let data = temp.0.join("data");
    let copy = temp.0.join("copy.db");
    let list_page: u32;
    {
        let db = open(&data);
        add_file(&db, "current.mkv");
        backup::back_up(&db, &copy, None).unwrap();
        list_page = root_page(&Db::open(&copy).unwrap());
    }
    let mut bytes = fs::read(&copy).unwrap();
    let range = page(&bytes, usize::try_from(list_page).unwrap());
    bytes[range].fill(7);
    fs::write(&copy, &bytes).unwrap();
    // Refused when chosen, or else at the start.
    if backup::stage_restore(&copy, &data).is_ok() {
        assert!(backup::apply_pending_restore(&data).is_err());
    }
    assert!(!data.join("muxo.db.damaged").exists());
    assert_eq!(files(&open(&data)), ["current.mkv"]);
}

/// D231: a database that is only in use is not damaged; the restore fails and it stays.
#[test]
fn a_locked_database_is_not_taken_for_a_damaged_one() {
    let temp = TempDir::new("locked");
    let data = temp.0.join("data");
    let copy = temp.0.join("copy.db");
    {
        let db = open(&data);
        add_file(&db, "current.mkv");
        backup::back_up(&db, &copy, None).unwrap();
    }
    backup::stage_restore(&copy, &data).unwrap();
    let other = rusqlite::Connection::open(data.join("muxo.db")).unwrap();
    other.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    assert!(backup::apply_pending_restore(&data).is_err());
    drop(other);
    assert!(data.join("muxo.db.restore-failed").is_file());
    assert!(!data.join("muxo.db.damaged").exists());
    assert_eq!(files(&open(&data)), ["current.mkv"]);
}

#[test]
fn tool_folders_that_are_not_on_this_pc_are_named() {
    let temp = TempDir::new("tools");
    let there = temp.0.join("mkvtoolnix");
    fs::create_dir_all(&there).unwrap();
    let gone = temp.0.join("ffmpeg-elsewhere");
    let folders = ToolFolders {
        mkvtoolnix: Some(there.to_string_lossy().into_owned()),
        ffmpeg: Some(gone.to_string_lossy().into_owned()),
        ..ToolFolders::default()
    };
    assert_eq!(
        backup::missing_tool_folders(&folders),
        vec![RestoreGap::ToolFolder {
            package: ToolPackage::Ffmpeg,
            folder: gone.to_string_lossy().into_owned(),
        }]
    );
}

fn bundle() -> SecretBundle {
    SecretBundle {
        entries: [
            (KeyringEntry::Tmdb, "tmdb-secret".to_owned()),
            (
                KeyringEntry::OpenSubtitlesAccount,
                r#"{"username":"me","password":"pw"}"#.to_owned(),
            ),
        ]
        .into_iter()
        .collect(),
        ssh_keys: [(3, "-----BEGIN OPENSSH PRIVATE KEY-----".to_owned())]
            .into_iter()
            .collect(),
    }
}

/// Restores `copy` into `data` as the next start does and opens the result.
fn restored(copy: &Path, data: &Path) -> Arc<Db> {
    drop(open(data));
    backup::stage_restore(copy, data).unwrap();
    assert_eq!(
        backup::apply_pending_restore(data).unwrap(),
        Some(RestoredList::Kept)
    );
    open(data)
}

#[test]
fn keys_in_a_backup_are_encrypted_and_come_back_only_with_the_password() {
    let temp = TempDir::new("keys");
    let copy = temp.0.join("with-keys.db");
    {
        let db = open(&temp.0.join("source"));
        assert!(matches!(
            backup::back_up(&db, &copy, Some((&bundle(), "short"))),
            Err(AppError::InvalidInput(m)) if m.contains("at least 12")
        ));
        assert!(!copy.exists());
        backup::back_up(&db, &copy, Some((&bundle(), "correct horse"))).unwrap();
        // The running database holds no keys.
        assert!(!backup::keys_waiting(&db).unwrap());
    }
    // No secret in the file as plain text.
    let raw = fs::read(&copy).unwrap();
    for secret in ["tmdb-secret", "OPENSSH", "\"password\""] {
        assert!(
            !raw.windows(secret.len()).any(|w| w == secret.as_bytes()),
            "{secret} is readable in the backup"
        );
    }

    let db = restored(&copy, &temp.0.join("data"));
    assert!(backup::keys_waiting(&db).unwrap());
    assert!(matches!(
        backup::open_keys(&db, "wrong password"),
        Err(AppError::InvalidInput(m)) if m.contains("does not fit")
    ));
    // A wrong password leaves them for another try.
    assert!(backup::keys_waiting(&db).unwrap());
    assert_eq!(backup::open_keys(&db, "correct horse").unwrap(), bundle());
    backup::drop_keys(&db).unwrap();
    assert!(!backup::keys_waiting(&db).unwrap());
}

#[test]
fn changed_keys_are_refused_and_closing_the_notice_drops_them() {
    let temp = TempDir::new("tampered");
    let copy = temp.0.join("with-keys.db");
    {
        let db = open(&temp.0.join("source"));
        backup::back_up(&db, &copy, Some((&bundle(), "correct horse"))).unwrap();
    }
    rusqlite::Connection::open(&copy)
        .unwrap()
        .execute(
            "UPDATE backup_secrets SET sealed = substr(sealed, 1, length(sealed) - 1) || x'00'",
            [],
        )
        .unwrap();
    let db = restored(&copy, &temp.0.join("data"));
    assert!(backup::open_keys(&db, "correct horse").is_err());
    backup::dismiss_notice(&db).unwrap();
    assert!(!backup::keys_waiting(&db).unwrap());
}

#[test]
fn key_settings_beyond_the_bounds_are_refused_before_any_work() {
    let temp = TempDir::new("kdf-bounds");
    let copy = temp.0.join("with-keys.db");
    {
        let db = open(&temp.0.join("source"));
        backup::back_up(&db, &copy, Some((&bundle(), "correct horse"))).unwrap();
    }
    // A backup from someone else asking for 4 billion passes, or 4 GiB of memory (D204).
    for kdf in [
        r#"{"memory_kib":19456,"iterations":4000000000,"lanes":1}"#,
        r#"{"memory_kib":4194304,"iterations":2,"lanes":1}"#,
        r#"{"memory_kib":19456,"iterations":2,"lanes":64}"#,
    ] {
        let tampered = temp.0.join("tampered.db");
        fs::copy(&copy, &tampered).unwrap();
        rusqlite::Connection::open(&tampered)
            .unwrap()
            .execute("UPDATE backup_secrets SET kdf = ?1", [kdf])
            .unwrap();
        let data = temp.0.join("data");
        let _ = fs::remove_dir_all(&data);
        let db = restored(&tampered, &data);
        let started = std::time::Instant::now();
        assert!(matches!(
            backup::open_keys(&db, "correct horse"),
            Err(AppError::InvalidInput(m)) if m.contains("cannot be read")
        ));
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "{kdf}"
        );
        drop(db);
        fs::remove_file(&tampered).unwrap();
    }
}

#[test]
fn a_backup_without_keys_drops_keys_left_from_a_restore() {
    let temp = TempDir::new("leftover");
    let with_keys = temp.0.join("with-keys.db");
    {
        let db = open(&temp.0.join("source"));
        backup::back_up(&db, &with_keys, Some((&bundle(), "correct horse"))).unwrap();
    }
    let db = restored(&with_keys, &temp.0.join("data"));
    assert!(backup::keys_waiting(&db).unwrap());
    // Backed up again before the keys were taken: the new copy has none.
    let again = temp.0.join("again.db");
    backup::back_up(&db, &again, None).unwrap();
    drop(db);
    let db = restored(&again, &temp.0.join("data2"));
    assert!(!backup::keys_waiting(&db).unwrap());
}

#[test]
fn new_backups_use_the_stronger_key_settings_and_a_longer_password() {
    // D214: 12 characters at least, Argon2id with 64 MiB and 3 passes kept with the keys.
    assert!(backup::check_password("elevenchars").is_err());
    assert!(backup::check_password("twelve chars").is_ok());
    let temp = TempDir::new("kdf-strong");
    let copy = temp.0.join("with-keys.db");
    let db = open(&temp.0.join("source"));
    backup::back_up(&db, &copy, Some((&bundle(), "correct horse"))).unwrap();
    let kdf: String = rusqlite::Connection::open(&copy)
        .unwrap()
        .query_row("SELECT kdf FROM backup_secrets", [], |r| r.get(0))
        .unwrap();
    assert_eq!(kdf, r#"{"memory_kib":65536,"iterations":3,"lanes":1}"#);
}
