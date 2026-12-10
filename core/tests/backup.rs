//! Backing up and restoring the database (D192): the copy, the restore at the next start, the
//! file list kept from the current database, the emptied job list, the notice and the refusals.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use muxo_core::AppError;
use muxo_core::backup::{self, RestoreGap};
use muxo_core::db::Db;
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
        backup::back_up(&db, &copy).unwrap();
        // A second backup replaces the first.
        backup::back_up(&db, &copy).unwrap();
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
    assert!(backup::apply_pending_restore(&data).unwrap());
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
    assert!(!backup::apply_pending_restore(&data).unwrap());
}

#[test]
fn a_cancelled_restore_is_not_applied() {
    let temp = TempDir::new("cancel");
    let data = temp.0.join("data");
    let copy = temp.0.join("copy.db");
    {
        let db = open(&data);
        backup::back_up(&db, &copy).unwrap();
    }
    backup::stage_restore(&copy, &data).unwrap();
    backup::cancel_restore(&data).unwrap();
    assert!(!backup::restore_pending(&data));
    assert!(!backup::apply_pending_restore(&data).unwrap());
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
        backup::back_up(&db, &newer).unwrap();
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
