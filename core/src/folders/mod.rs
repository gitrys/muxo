//! The folder sidebar (Inventar 2, D37): favorite folders, browsing them one level at a time, and
//! how the sidebar looks. The window never names a folder by its full path, only by favorite and
//! the path inside it, which is checked to stay inside.

pub mod favorites;
pub mod listing;
pub mod watch;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use specta::Type;

pub use favorites::{Favorite, Favorites};
pub use listing::{EntryKind, FolderEntry, Lister, Listing};
pub use watch::FolderWatcher;

use crate::AppError;

pub const DEFAULT_WIDTH: u32 = 280;
pub const MIN_WIDTH: u32 = 220;
pub const MAX_WIDTH: u32 = 560;

/// The kinds the sidebar filter can hide; folders always show, to move around.
pub const FILTERABLE_KINDS: [EntryKind; 4] = [
    EntryKind::Video,
    EntryKind::Subtitle,
    EntryKind::Archive,
    EntryKind::Other,
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SortMode {
    /// Folders first, then by name.
    #[default]
    Name,
    /// Folders first, then the most recently changed file first.
    Newest,
}

/// How the sidebar looks; kept in the settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FolderSidebar {
    /// Shown, or only the narrow rail.
    pub open: bool,
    pub width: u32,
    pub visible_kinds: Vec<EntryKind>,
    pub sort: SortMode,
    /// The favorite open last.
    pub active_favorite: Option<u32>,
}

impl Default for FolderSidebar {
    fn default() -> Self {
        FolderSidebar {
            open: false,
            width: DEFAULT_WIDTH,
            visible_kinds: FILTERABLE_KINDS.to_vec(),
            sort: SortMode::default(),
            active_favorite: None,
        }
    }
}

impl FolderSidebar {
    /// Within bounds: the width clamped, only filterable kinds, each once; none at all shows all.
    pub fn checked(mut self) -> FolderSidebar {
        self.width = self.width.clamp(MIN_WIDTH, MAX_WIDTH);
        let mut kinds = Vec::new();
        for kind in self.visible_kinds {
            if FILTERABLE_KINDS.contains(&kind) && !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        self.visible_kinds = if kinds.is_empty() {
            FILTERABLE_KINDS.to_vec()
        } else {
            kinds
        };
        self
    }
}

/// One folder of a favorite, as the window shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteListing {
    pub favorite_id: u32,
    /// The folder inside the favorite, written the same way every time; "" for the favorite.
    pub rel_path: String,
    /// The folder itself, e.g. to add all of it to the list (D44).
    pub path: String,
    pub entries: Vec<FolderEntry>,
    pub truncated: bool,
    /// Changes come by themselves (D57); false: the sidebar says "manual refresh". Set by the
    /// app layer, which watches the folder after listing it.
    pub watching: bool,
}

/// Milliseconds since 1970-01-01 UTC, the unit of the file times.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

pub fn lock(favorites: &Mutex<Favorites>) -> MutexGuard<'_, Favorites> {
    // A panic while the lock was held leaves plain data behind, so the lock is reused.
    favorites.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The full path of `rel` inside favorite `id`, checked to stay inside.
pub fn path_in(favorites: &Mutex<Favorites>, id: u32, rel: &str) -> Result<PathBuf, AppError> {
    let root = PathBuf::from(&lock(favorites).get(id)?.path);
    Ok(listing::resolve(&root, rel)?.0)
}

/// Lists `rel` inside favorite `id` and remembers it as the folder open there. The favorites are
/// locked only briefly, never while the disk is read, so a hanging drive blocks nothing else.
pub fn list_favorite(
    favorites: &Mutex<Favorites>,
    lister: &Lister,
    id: u32,
    rel: &str,
) -> Result<FavoriteListing, AppError> {
    list_favorite_with(
        favorites,
        lister,
        id,
        rel,
        listing::LIST_TIMEOUT,
        listing::list,
    )
}

/// [`list_favorite`] with another way to read the folder and another time limit, for the tests
/// (e.g. a read that hangs like a sleeping drive).
pub fn list_favorite_with(
    favorites: &Mutex<Favorites>,
    lister: &Lister,
    id: u32,
    rel: &str,
    timeout: std::time::Duration,
    read: impl FnOnce(&Path, &Path) -> Result<Listing, AppError> + Send + 'static,
) -> Result<FavoriteListing, AppError> {
    let root = PathBuf::from(&lock(favorites).get(id)?.path);
    let (folder, rel_path) = listing::resolve(&root, rel)?;
    let listing = {
        let (root, target) = (root.clone(), folder.clone());
        lister.run(&folder, timeout, move || read(&root, &target))?
    };
    let mut last_visit = None;
    {
        let mut favorites = lock(favorites);
        // Removed or moved to another folder meanwhile: nothing to remember.
        if favorites.get(id).is_ok_and(|f| Path::new(&f.path) == root) {
            if let Err(e) = favorites.set_last_rel_path(id, &rel_path) {
                log::warn!("Remembering the open folder of favorite {id} failed: {e}");
            }
            // The marks still show; only the next visit may miss what this one saw.
            match favorites.visit(id, &rel_path, now_ms()) {
                Ok(seen) => last_visit = seen,
                Err(e) => {
                    log::warn!("Remembering the visit of a folder of favorite {id} failed: {e}");
                    last_visit = favorites.last_visit(id, &rel_path);
                }
            }
        }
    }
    let mut entries = listing.entries;
    for entry in &mut entries {
        entry.is_new = listing::is_new(entry, last_visit);
    }
    Ok(FavoriteListing {
        favorite_id: id,
        rel_path,
        path: listing.path,
        entries,
        truncated: listing.truncated,
        watching: false,
    })
}
