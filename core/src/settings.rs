//! Settings of the app that are not rules (D27): for now the output folder of the remux. Kept in
//! the `settings` table as key and JSON value, so MVP 7 can add more without a migration; without
//! a database (D16) they live in memory only.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use rusqlite::{OptionalExtension, params};

use crate::AppError;
use crate::db::{Db, TableMigrations};

pub const MIGRATIONS: TableMigrations = TableMigrations {
    table: "settings",
    steps: &["CREATE TABLE settings (
        key TEXT PRIMARY KEY NOT NULL,
        value TEXT NOT NULL
    );"],
};

const OUTPUT_DIR: &str = "output_dir";

#[derive(Debug, Default)]
pub struct Settings {
    db: Option<Arc<Db>>,
    output_dir: Option<PathBuf>,
}

impl Settings {
    /// Settings that are not saved (no database).
    pub fn in_memory() -> Settings {
        Settings::default()
    }

    /// Loads the saved settings. A saved output folder that cannot be read counts as not set.
    pub fn load(db: Arc<Db>) -> Result<Settings, AppError> {
        let stored: Option<String> = db.read(|c| {
            c.query_row(
                "SELECT value FROM settings WHERE key = ?1",
                [OUTPUT_DIR],
                |r| r.get(0),
            )
            .optional()
        })?;
        let output_dir = stored
            .and_then(|json| serde_json::from_str::<String>(&json).ok())
            .map(PathBuf::from);
        Ok(Settings {
            db: Some(db),
            output_dir,
        })
    }

    /// The folder remuxed files go to; `None` until the user chooses one.
    pub fn output_dir(&self) -> Option<&Path> {
        self.output_dir.as_deref()
    }

    /// Checks and saves the output folder: an absolute path to an existing folder. The path comes
    /// from the frontend and is not trusted.
    pub fn set_output_dir(&mut self, input: &str) -> Result<PathBuf, AppError> {
        let dir = PathBuf::from(input.trim());
        if dir.as_os_str().is_empty() || !dir.is_absolute() {
            return Err(AppError::InvalidInput(format!(
                "\"{input}\" is not a full folder path. Choose the output folder with \"Change…\"."
            )));
        }
        if !dir.is_dir() {
            return Err(AppError::InvalidInput(format!(
                "The folder {} does not exist.",
                dir.display()
            )));
        }
        if let Some(db) = &self.db {
            let json = serde_json::to_string(&dir.to_string_lossy()).map_err(|e| {
                AppError::Internal(format!("The output folder could not be written: {e}."))
            })?;
            db.write(|t| {
                t.execute(
                    "INSERT INTO settings (key, value) VALUES (?1, ?2)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    params![OUTPUT_DIR, json],
                )
            })?;
        }
        self.output_dir = Some(dir.clone());
        Ok(dir)
    }
}
