//! The searches of a service, kept in SQLite for a day: one table per service, all of one form.

use std::sync::Arc;

use rusqlite::{OptionalExtension, params};

use super::Service;
use crate::db::Db;
use crate::subdl::{CACHE_MAX_AGE_MS, CACHE_MAX_ENTRIES, Fetched};

/// The migrations of a service's cache table.
macro_rules! cache_migrations {
    ($table:literal) => {
        crate::db::TableMigrations {
            table: $table,
            steps: &[concat!(
                "CREATE TABLE ",
                $table,
                " (
        query TEXT PRIMARY KEY,
        result TEXT NOT NULL,
        fetched_at INTEGER NOT NULL
    );"
            )],
        }
    };
}
pub(crate) use cache_migrations;

/// The cache of one service; without a database nothing is kept.
pub struct Cache {
    service: &'static Service,
    db: Option<Arc<Db>>,
}

impl Cache {
    pub(super) fn new(service: &'static Service, db: Option<Arc<Db>>) -> Cache {
        Cache { service, db }
    }

    /// The answer kept for `key`, unless it is older than [`CACHE_MAX_AGE_MS`].
    pub fn get(&self, key: &str, now_ms: i64) -> Option<Fetched> {
        let Service { name, table, .. } = self.service;
        let db = self.db.as_ref()?;
        let row: Option<(String, i64)> = db
            .read(|c| {
                c.query_row(
                    &format!("SELECT result, fetched_at FROM {table} WHERE query = ?1"),
                    params![key],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
            })
            .unwrap_or_else(|e| {
                log::warn!("Reading the {name} cache failed: {e}");
                None
            });
        let (json, fetched_at) = row?;
        if now_ms - fetched_at >= CACHE_MAX_AGE_MS {
            return None;
        }
        let mut fetched: Fetched = serde_json::from_str(&json).ok()?;
        fetched.cached_at_ms = Some(fetched_at);
        log::debug!(
            "{name} search from the cache ({} subtitles)",
            fetched.subtitles.len()
        );
        Some(fetched)
    }

    /// Keeps `fetched` for `key`; what is too old or beyond [`CACHE_MAX_ENTRIES`] goes.
    pub fn put(&self, key: &str, fetched: &Fetched, now_ms: i64) {
        let Service { name, table, .. } = self.service;
        let Some(db) = &self.db else { return };
        let Ok(json) = serde_json::to_string(fetched) else {
            return;
        };
        let written = db.write(|t| {
            t.execute(
                &format!(
                    "INSERT INTO {table} (query, result, fetched_at) VALUES (?1, ?2, ?3)
                     ON CONFLICT(query) DO UPDATE SET result = excluded.result,
                     fetched_at = excluded.fetched_at"
                ),
                params![key, json, now_ms],
            )?;
            t.execute(
                &format!(
                    "DELETE FROM {table} WHERE fetched_at < ?1 OR query NOT IN
                     (SELECT query FROM {table} ORDER BY fetched_at DESC LIMIT ?2)"
                ),
                params![now_ms - CACHE_MAX_AGE_MS, CACHE_MAX_ENTRIES],
            )
        });
        if let Err(e) = written {
            log::warn!("Keeping a search of {name} failed: {e}");
        }
    }

    pub fn clear(&self) {
        let Service { name, table, .. } = self.service;
        let Some(db) = &self.db else { return };
        if let Err(e) = db.write(|t| t.execute(&format!("DELETE FROM {table}"), [])) {
            log::warn!("Emptying the {name} cache failed: {e}");
        }
    }

    /// How many searches are kept.
    pub fn len(&self) -> u32 {
        let table = self.service.table;
        self.db
            .as_ref()
            .and_then(|db| {
                db.read(|c| c.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0)))
                    .ok()
            })
            .unwrap_or(0)
    }
}
