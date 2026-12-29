//! The SQLite database (D5): one file, every table with its own schema version and migrations,
//! every write in a transaction (AGENTS.md).

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use rusqlite::{Connection, ErrorCode, OptionalExtension, Transaction};

use crate::AppError;
use crate::{
    folders, jimaku, jobs, library, opensubtitles, seen, servers, settings, subdl, subsource, tmdb,
};

/// File name of the database inside the data folder.
pub const FILE_NAME: &str = "muxo.db";

/// The migrations of one table. Its schema version is the number of steps; step `n` turns
/// version `n` into version `n + 1`. Steps are only ever appended, never changed.
pub struct TableMigrations {
    pub table: &'static str,
    pub steps: &'static [&'static str],
}

/// Every table of the app, in the order they are migrated.
const TABLES: &[&TableMigrations] = &[
    &jobs::MIGRATIONS,
    &library::MIGRATIONS,
    &library::SERIES_MIGRATIONS,
    &library::SERIES_TMDB_MIGRATIONS,
    &library::RULES_MIGRATIONS,
    &library::LOOSE_MIGRATIONS,
    &settings::MIGRATIONS,
    &tmdb::CACHE_MIGRATIONS,
    &tmdb::TITLES_MIGRATIONS,
    &subdl::CACHE_MIGRATIONS,
    &opensubtitles::CACHE_MIGRATIONS,
    &subsource::CACHE_MIGRATIONS,
    &jimaku::CACHE_MIGRATIONS,
    &folders::favorites::MIGRATIONS,
    &folders::favorites::VISITS_MIGRATIONS,
    &seen::MIGRATIONS,
    &servers::MIGRATIONS,
];

/// How long a statement waits for a lock held by another connection (e.g. a second app instance).
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// The open database. One connection, shared behind a lock.
pub struct Db {
    path: PathBuf,
    connection: Mutex<Connection>,
}

impl std::fmt::Debug for Db {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Db").field("path", &self.path).finish()
    }
}

/// Why a database file did not open.
pub(crate) struct OpenFailure {
    pub(crate) error: AppError,
    /// The file itself is the reason: damaged, or written by a newer Muxo. Not so when it is only
    /// locked or cannot be reached: then it may open the next time (D231).
    pub(crate) unusable: bool,
}

/// Whether SQLite says that the file is damaged or no database at all.
pub(crate) fn is_damage(e: &rusqlite::Error) -> bool {
    matches!(
        e.sqlite_error_code(),
        Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase)
    )
}

impl Db {
    /// Opens `<dir>/muxo.db`, creating the folder and the file if needed, and migrates every
    /// table to the version this app knows.
    pub fn open_in(dir: &Path) -> Result<Db, AppError> {
        std::fs::create_dir_all(dir).map_err(|e| {
            AppError::Io(format!(
                "The data folder {} could not be created: {e}.",
                dir.display()
            ))
        })?;
        Db::open(&dir.join(FILE_NAME))
    }

    /// Opens the database file and migrates every table. Fails without changing anything if a
    /// table is newer than this app knows (the file was written by a newer Muxo).
    pub fn open(path: &Path) -> Result<Db, AppError> {
        Db::try_open(path).map_err(|failure| failure.error)
    }

    /// [`Db::open`], telling a file that cannot be used from one that only could not be opened.
    pub(crate) fn try_open(path: &Path) -> Result<Db, OpenFailure> {
        let fail = |e: rusqlite::Error| OpenFailure {
            unusable: is_damage(&e),
            error: AppError::Database(format!(
                "The database {} could not be opened: {e}.",
                path.display()
            )),
        };
        let mut connection = Connection::open(path).map_err(fail)?;
        connection.busy_timeout(BUSY_TIMEOUT).map_err(fail)?;
        connection
            .pragma_update(None, "foreign_keys", true)
            .map_err(fail)?;
        migrate(&mut connection, TABLES).map_err(|e| match e {
            MigrationError::Sql(e) => OpenFailure {
                unusable: is_damage(&e),
                error: AppError::Database(format!(
                    "The database {} could not be updated: {e}.",
                    path.display()
                )),
            },
            MigrationError::Newer {
                table,
                found,
                known,
            } => OpenFailure {
                unusable: true,
                error: AppError::Database(format!(
                    "The database {} was written by a newer Muxo (table {table}: version {found}, \
                     this Muxo knows {known}). Update Muxo or set MUXO_DATA_DIR to another folder.",
                    path.display()
                )),
            },
        })?;
        Ok(Db {
            path: path.to_path_buf(),
            connection: Mutex::new(connection),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Runs `f` with the connection, for reads.
    pub fn read<T>(
        &self,
        f: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> Result<T, AppError> {
        f(&self.lock()).map_err(|e| self.error(e))
    }

    /// Runs `f` in a transaction; it is committed only if `f` succeeds.
    pub fn write<T>(
        &self,
        f: impl FnOnce(&Transaction<'_>) -> rusqlite::Result<T>,
    ) -> Result<T, AppError> {
        let mut connection = self.lock();
        let result = (|| {
            let transaction = connection.transaction()?;
            let value = f(&transaction)?;
            transaction.commit()?;
            Ok(value)
        })();
        result.map_err(|e| self.error(e))
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        // A panic while the lock was held leaves no half transaction behind (it rolls back on
        // drop), so the connection is still usable.
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn error(&self, e: rusqlite::Error) -> AppError {
        AppError::Database(format!(
            "Reading or writing the database {} failed: {e}.",
            self.path.display()
        ))
    }
}

enum MigrationError {
    Sql(rusqlite::Error),
    Newer {
        table: &'static str,
        found: i64,
        known: usize,
    },
}

impl From<rusqlite::Error> for MigrationError {
    fn from(e: rusqlite::Error) -> Self {
        MigrationError::Sql(e)
    }
}

/// Brings every table to its latest version in one transaction: all or nothing.
fn migrate(connection: &mut Connection, tables: &[&TableMigrations]) -> Result<(), MigrationError> {
    let transaction = connection.transaction()?;
    transaction.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_versions (
             table_name TEXT PRIMARY KEY NOT NULL,
             version INTEGER NOT NULL
         );",
    )?;
    for table in tables {
        let found: i64 = transaction
            .query_row(
                "SELECT version FROM schema_versions WHERE table_name = ?1",
                [table.table],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or(0);
        let known = table.steps.len();
        let from = usize::try_from(found).unwrap_or(usize::MAX);
        if from > known {
            return Err(MigrationError::Newer {
                table: table.table,
                found,
                known,
            });
        }
        for step in &table.steps[from..] {
            transaction.execute_batch(step)?;
        }
        if from < known {
            transaction.execute(
                "INSERT INTO schema_versions (table_name, version) VALUES (?1, ?2)
                 ON CONFLICT(table_name) DO UPDATE SET version = excluded.version",
                (table.table, known as i64),
            )?;
        }
    }
    transaction.commit()?;
    Ok(())
}

/// Schema version of `table` as stored in the database (0 if it has none yet).
pub fn schema_version(db: &Db, table: &str) -> Result<i64, AppError> {
    db.read(|c| {
        c.query_row(
            "SELECT version FROM schema_versions WHERE table_name = ?1",
            [table],
            |row| row.get(0),
        )
        .optional()
        .map(|v| v.unwrap_or(0))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: TableMigrations = TableMigrations {
        table: "things",
        steps: &["CREATE TABLE things (id INTEGER PRIMARY KEY);"],
    };
    const SECOND: TableMigrations = TableMigrations {
        table: "things",
        steps: &[
            "CREATE TABLE things (id INTEGER PRIMARY KEY);",
            "ALTER TABLE things ADD COLUMN name TEXT;",
        ],
    };
    const BROKEN: TableMigrations = TableMigrations {
        table: "things",
        steps: &[
            "CREATE TABLE things (id INTEGER PRIMARY KEY);",
            "ALTER TABLE things ADD COLUMN name TEXT;",
            "THIS IS NOT SQL;",
        ],
    };

    fn version(c: &Connection) -> i64 {
        c.query_row(
            "SELECT version FROM schema_versions WHERE table_name = 'things'",
            [],
            |row| row.get(0),
        )
        .unwrap()
    }

    #[test]
    fn migrate_applies_only_the_missing_steps() {
        let mut c = Connection::open_in_memory().unwrap();
        assert!(migrate(&mut c, &[&FIRST]).is_ok());
        assert_eq!(version(&c), 1);
        c.execute("INSERT INTO things (id) VALUES (7)", []).unwrap();

        assert!(migrate(&mut c, &[&SECOND]).is_ok());
        assert_eq!(version(&c), 2);
        // The row survived and the new column exists.
        let name: Option<String> = c
            .query_row("SELECT name FROM things WHERE id = 7", [], |r| r.get(0))
            .unwrap();
        assert_eq!(name, None);

        // Running it again changes nothing.
        assert!(migrate(&mut c, &[&SECOND]).is_ok());
        assert_eq!(version(&c), 2);
    }

    #[test]
    fn migrate_rejects_a_newer_database() {
        let mut c = Connection::open_in_memory().unwrap();
        assert!(migrate(&mut c, &[&SECOND]).is_ok());
        assert!(matches!(
            migrate(&mut c, &[&FIRST]),
            Err(MigrationError::Newer {
                found: 2,
                known: 1,
                ..
            })
        ));
    }

    #[test]
    fn migrate_rolls_back_every_step_when_one_fails() {
        let mut c = Connection::open_in_memory().unwrap();
        assert!(migrate(&mut c, &[&FIRST]).is_ok());
        assert!(matches!(
            migrate(&mut c, &[&BROKEN]),
            Err(MigrationError::Sql(_))
        ));
        // Step 2 ran before step 3 failed, but the transaction undid it.
        assert_eq!(version(&c), 1);
        assert!(c.prepare("SELECT name FROM things").is_err());
        assert!(c.prepare("SELECT id FROM things").is_ok());
    }
}
