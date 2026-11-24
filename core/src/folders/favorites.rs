//! The favorite folders of the sidebar (Inventar 2.2, D37), in the `favorite_folders` table; without
//! a database (D16) in memory only.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rusqlite::params;
use serde::Serialize;
use specta::Type;

use crate::AppError;
use crate::db::{Db, TableMigrations};
use crate::edits::MoveDirection;

pub const MIGRATIONS: TableMigrations = TableMigrations {
    table: "favorite_folders",
    steps: &["CREATE TABLE favorite_folders (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        label TEXT NOT NULL,
        path TEXT NOT NULL,
        position INTEGER NOT NULL,
        last_rel_path TEXT NOT NULL DEFAULT ''
    );"],
};

/// When each folder was last left (D56), for "new since your last visit".
pub const VISITS_MIGRATIONS: TableMigrations = TableMigrations {
    table: "folder_visits",
    steps: &["CREATE TABLE folder_visits (
        favorite_id INTEGER NOT NULL,
        rel_path TEXT NOT NULL,
        seen_ms INTEGER NOT NULL,
        PRIMARY KEY (favorite_id, rel_path)
    );"],
};

/// Folders whose last visit is kept, as in the old app; the oldest visits go beyond that.
pub const MAX_VISITS: usize = 300;

/// A folder of a favorite: its id and the folder inside it ("" for the favorite).
type Folder = (u32, String);

/// Longest name of a favorite, in characters.
pub const MAX_LABEL_CHARS: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Favorite {
    pub id: u32,
    pub label: String,
    pub path: String,
    /// The folder inside it that was open last (idea 4 of D37); "" for the favorite itself.
    pub last_rel_path: String,
}

/// An absolute path to an existing folder; only [`CheckedFolder::check`] makes one.
#[derive(Debug, Clone)]
pub struct CheckedFolder(PathBuf);

impl CheckedFolder {
    /// The path comes from the window and is not trusted. Reads the disk.
    pub fn check(input: &str) -> Result<CheckedFolder, AppError> {
        let path = Path::new(input.trim());
        if !path.is_absolute() || !path.is_dir() {
            return Err(AppError::InvalidInput(format!(
                "{} is not a folder that can be opened.",
                path.display()
            )));
        }
        Ok(CheckedFolder(path.to_path_buf()))
    }
}

#[derive(Debug, Default)]
pub struct Favorites {
    db: Option<Arc<Db>>,
    list: Vec<Favorite>,
    /// When each folder was last left, in milliseconds since 1970 (D56).
    visits: HashMap<Folder, i64>,
    /// The folder open in the sidebar now; it counts as visited once another one opens.
    open: Option<Folder>,
}

impl Favorites {
    /// Favorites that are not saved (no database).
    pub fn in_memory() -> Favorites {
        Favorites::default()
    }

    pub fn load(db: Arc<Db>) -> Result<Favorites, AppError> {
        let list = db.read(|c| {
            let mut statement = c.prepare(
                "SELECT id, label, path, last_rel_path FROM favorite_folders
                 ORDER BY position, id",
            )?;
            statement
                .query_map([], |r| {
                    Ok(Favorite {
                        id: r.get(0)?,
                        label: r.get(1)?,
                        path: r.get(2)?,
                        last_rel_path: r.get(3)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()
        })?;
        let visits = db.read(|c| {
            let mut statement =
                c.prepare("SELECT favorite_id, rel_path, seen_ms FROM folder_visits")?;
            statement
                .query_map([], |r| Ok(((r.get(0)?, r.get(1)?), r.get(2)?)))?
                .collect::<rusqlite::Result<HashMap<Folder, i64>>>()
        })?;
        Ok(Favorites {
            db: Some(db),
            list,
            visits,
            open: None,
        })
    }

    /// In the order the user chose.
    pub fn list(&self) -> &[Favorite] {
        &self.list
    }

    pub fn get(&self, id: u32) -> Result<&Favorite, AppError> {
        self.list.iter().find(|f| f.id == id).ok_or_else(|| {
            AppError::InvalidState("This favorite folder no longer exists.".to_owned())
        })
    }

    /// Adds an existing folder as the last favorite, named like the folder. The path comes from
    /// the window and is not trusted.
    pub fn add(&mut self, input: &str) -> Result<Favorite, AppError> {
        self.add_checked(CheckedFolder::check(input)?)
    }

    /// [`Favorites::add`] for a folder checked before, without holding the favorites: checking
    /// touches the disk, which can hang on a sleeping drive.
    pub fn add_checked(&mut self, folder: CheckedFolder) -> Result<Favorite, AppError> {
        let path = folder.0.as_path();
        let path_text = path.to_string_lossy().into_owned();
        if let Some(known) = self.list.iter().find(|f| same_path(&f.path, &path_text)) {
            return Err(AppError::InvalidInput(format!(
                "{} is already a favorite (\"{}\").",
                path.display(),
                known.label
            )));
        }
        // A drive like "D:\" has no name of its own.
        let label = path
            .file_name()
            .map_or_else(|| path_text.clone(), |n| n.to_string_lossy().into_owned());
        let position = self.list.len();
        let id = match &self.db {
            Some(db) => {
                let id = db.write(|t| {
                    t.execute(
                        "INSERT INTO favorite_folders (label, path, position) VALUES (?1, ?2, ?3)",
                        params![label, path_text, sql_position(position)],
                    )?;
                    Ok(t.last_insert_rowid())
                })?;
                u32::try_from(id)
                    .map_err(|_| AppError::Internal(format!("Favorite id {id} is too large.")))?
            }
            None => self.list.iter().map(|f| f.id).max().unwrap_or(0) + 1,
        };
        let favorite = Favorite {
            id,
            label,
            path: path_text,
            last_rel_path: String::new(),
        };
        self.list.push(favorite.clone());
        Ok(favorite)
    }

    pub fn rename(&mut self, id: u32, input: &str) -> Result<Favorite, AppError> {
        let label = input.trim();
        if label.is_empty() || label.chars().count() > MAX_LABEL_CHARS {
            return Err(AppError::InvalidInput(format!(
                "A favorite needs a name of 1 to {MAX_LABEL_CHARS} characters."
            )));
        }
        self.get(id)?;
        if let Some(db) = &self.db {
            db.write(|t| {
                t.execute(
                    "UPDATE favorite_folders SET label = ?2 WHERE id = ?1",
                    params![id, label],
                )
            })?;
        }
        let favorite = self.entry(id)?;
        favorite.label = label.to_owned();
        Ok(favorite.clone())
    }

    /// One place up or down; at the edge nothing happens.
    pub fn move_by(&mut self, id: u32, direction: MoveDirection) -> Result<(), AppError> {
        let index = self.index(id)?;
        let other = match direction {
            MoveDirection::Up => index.checked_sub(1),
            MoveDirection::Down => Some(index + 1).filter(|i| *i < self.list.len()),
        };
        let Some(other) = other else {
            return Ok(());
        };
        let mut moved = self.list.clone();
        moved.swap(index, other);
        self.save_order(&moved)?;
        self.list = moved;
        Ok(())
    }

    /// Takes the folder out of the favorites; the folder itself stays.
    pub fn remove(&mut self, id: u32) -> Result<(), AppError> {
        let index = self.index(id)?;
        let mut left = self.list.clone();
        left.remove(index);
        if let Some(db) = &self.db {
            db.write(|t| {
                t.execute("DELETE FROM favorite_folders WHERE id = ?1", [id])?;
                t.execute("DELETE FROM folder_visits WHERE favorite_id = ?1", [id])?;
                for (position, favorite) in left.iter().enumerate() {
                    t.execute(
                        "UPDATE favorite_folders SET position = ?2 WHERE id = ?1",
                        params![favorite.id, sql_position(position)],
                    )?;
                }
                Ok(())
            })?;
        }
        self.list = left;
        self.visits.retain(|(favorite, _), _| *favorite != id);
        if self
            .open
            .as_ref()
            .is_some_and(|(favorite, _)| *favorite == id)
        {
            self.open = None;
        }
        Ok(())
    }

    /// Opens folder `rel_path` of `id` and returns when it was last left, `None` on the first
    /// visit (D56). The folder open before counts as visited now; opening the same folder again
    /// (refreshing) does not, so what was new stays marked until the user leaves.
    pub fn visit(&mut self, id: u32, rel_path: &str, now_ms: i64) -> Result<Option<i64>, AppError> {
        let here = (id, rel_path.to_owned());
        if self.open.as_ref() != Some(&here) {
            let previous = self.open.replace(here.clone());
            if let Some(previous) = previous {
                self.mark_seen(previous, now_ms)?;
            }
        }
        Ok(self.visits.get(&here).copied())
    }

    /// The window closes: the open folder counts as visited (D56).
    pub fn leave(&mut self, now_ms: i64) -> Result<(), AppError> {
        match self.open.take() {
            Some(previous) => self.mark_seen(previous, now_ms),
            None => Ok(()),
        }
    }

    /// When folder `rel_path` of `id` was last left, if it was.
    pub fn last_visit(&self, id: u32, rel_path: &str) -> Option<i64> {
        self.visits.get(&(id, rel_path.to_owned())).copied()
    }

    fn mark_seen(&mut self, folder: Folder, now_ms: i64) -> Result<(), AppError> {
        // A favorite removed meanwhile keeps no visits.
        if self.get(folder.0).is_err() {
            return Ok(());
        }
        let mut visits = self.visits.clone();
        visits.insert(folder.clone(), now_ms);
        let mut dropped = Vec::new();
        while visits.len() > MAX_VISITS {
            let Some(oldest) = visits
                .iter()
                .min_by_key(|(_, seen)| **seen)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            visits.remove(&oldest);
            dropped.push(oldest);
        }
        if let Some(db) = &self.db {
            db.write(|t| {
                t.execute(
                    "INSERT INTO folder_visits (favorite_id, rel_path, seen_ms) VALUES (?1, ?2, ?3)
                     ON CONFLICT (favorite_id, rel_path) DO UPDATE SET seen_ms = excluded.seen_ms",
                    params![folder.0, folder.1, now_ms],
                )?;
                for (favorite, rel_path) in &dropped {
                    t.execute(
                        "DELETE FROM folder_visits WHERE favorite_id = ?1 AND rel_path = ?2",
                        params![favorite, rel_path],
                    )?;
                }
                Ok(())
            })?;
        }
        self.visits = visits;
        Ok(())
    }

    /// Remembers the folder open in `id`, in the form [`super::listing::resolve`] gives.
    pub fn set_last_rel_path(&mut self, id: u32, rel_path: &str) -> Result<(), AppError> {
        if self.get(id)?.last_rel_path == rel_path {
            return Ok(());
        }
        if let Some(db) = &self.db {
            db.write(|t| {
                t.execute(
                    "UPDATE favorite_folders SET last_rel_path = ?2 WHERE id = ?1",
                    params![id, rel_path],
                )
            })?;
        }
        self.entry(id)?.last_rel_path = rel_path.to_owned();
        Ok(())
    }

    fn index(&self, id: u32) -> Result<usize, AppError> {
        self.get(id)?;
        self.list
            .iter()
            .position(|f| f.id == id)
            .ok_or_else(|| AppError::Internal(format!("Favorite {id} vanished.")))
    }

    fn entry(&mut self, id: u32) -> Result<&mut Favorite, AppError> {
        let index = self.index(id)?;
        self.list
            .get_mut(index)
            .ok_or_else(|| AppError::Internal(format!("Favorite {id} vanished.")))
    }

    fn save_order(&self, order: &[Favorite]) -> Result<(), AppError> {
        let Some(db) = &self.db else {
            return Ok(());
        };
        db.write(|t| {
            for (position, favorite) in order.iter().enumerate() {
                t.execute(
                    "UPDATE favorite_folders SET position = ?2 WHERE id = ?1",
                    params![favorite.id, sql_position(position)],
                )?;
            }
            Ok(())
        })
    }
}

/// Positions are small; SQLite stores them as i64.
fn sql_position(position: usize) -> i64 {
    i64::try_from(position).unwrap_or(i64::MAX)
}

/// Windows paths differ only in case and a trailing separator for the same folder.
fn same_path(a: &str, b: &str) -> bool {
    let trim = |p: &str| p.trim_end_matches(['/', '\\']).to_owned();
    if cfg!(windows) {
        trim(a).to_lowercase() == trim(b).to_lowercase()
    } else {
        trim(a) == trim(b)
    }
}
