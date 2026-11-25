//! The folder sidebar (Inventar 2, D37): favorite folders, browsing them one level at a time, and
//! how the sidebar looks. The window never names a folder by its full path, only by favorite and
//! the path inside it, which is checked to stay inside.

pub mod archive;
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
use crate::platform;

pub const DEFAULT_WIDTH: u32 = 280;
pub const MIN_WIDTH: u32 = 220;
pub const MAX_WIDTH: u32 = 560;

/// The widths of the sidebar, as a constant of the bindings (D87), so the resize handle never
/// offers what the backend clamps away.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct SidebarWidths {
    pub min: u32,
    pub max: u32,
    pub default: u32,
}

pub const SIDEBAR_WIDTHS: SidebarWidths = SidebarWidths {
    min: MIN_WIDTH,
    max: MAX_WIDTH,
    default: DEFAULT_WIDTH,
};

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
    /// Entries here can go to the Recycle Bin (D58); false on a network drive, where deleting is
    /// final, and inside an archive.
    pub can_trash: bool,
    /// A folder inside a ZIP archive (D59): read only, not watched, nothing marked new.
    pub in_archive: bool,
}

/// At most this many entries go to the Recycle Bin in one request, as in the old app.
pub const MAX_TRASH_ENTRIES: usize = 1000;

/// What moving entries to the Recycle Bin did (D58): the entries moved, and the others with why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrashResult {
    pub trashed: Vec<String>,
    pub failed: Vec<TrashFailure>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrashFailure {
    pub rel_path: String,
    pub reason: String,
}

/// The reason a network drive gives for no Recycle Bin.
pub const NO_RECYCLE_BIN: &str = "Network folders have no Recycle Bin";

/// Moves entries `rel_paths` of favorite `id` to the system's Recycle Bin (D58). Each one must
/// lie inside the favorite, must not be the favorite itself and not on a network drive, where
/// deleting would be final. The paths come from the window and are not trusted.
pub fn trash_entries(
    favorites: &Mutex<Favorites>,
    id: u32,
    rel_paths: &[String],
) -> Result<TrashResult, AppError> {
    trash_entries_with(
        favorites,
        id,
        rel_paths,
        platform::is_network_path,
        |path| trash::delete(path).map_err(|e| e.to_string()),
    )
}

/// [`trash_entries`] with another network check and another way to remove, for the tests (so a
/// test run never fills the user's Recycle Bin).
pub fn trash_entries_with(
    favorites: &Mutex<Favorites>,
    id: u32,
    rel_paths: &[String],
    is_network: impl Fn(&Path) -> bool,
    remove: impl Fn(&Path) -> Result<(), String>,
) -> Result<TrashResult, AppError> {
    if rel_paths.is_empty() || rel_paths.len() > MAX_TRASH_ENTRIES {
        return Err(AppError::InvalidInput(format!(
            "Between 1 and {MAX_TRASH_ENTRIES} entries can go to the Recycle Bin at once."
        )));
    }
    let root = PathBuf::from(&lock(favorites).get(id)?.path);
    let mut result = TrashResult {
        trashed: Vec::new(),
        failed: Vec::new(),
    };
    for rel in rel_paths {
        let mut fail = |reason: String| {
            result.failed.push(TrashFailure {
                rel_path: rel.clone(),
                reason,
            });
        };
        let (path, rel_path) = match listing::resolve(&root, rel) {
            Ok(resolved) => resolved,
            Err(e) => {
                fail(e.to_string());
                continue;
            }
        };
        if rel_path.is_empty() {
            fail("The favorite folder itself cannot be removed here".to_owned());
        } else if is_network(&path) {
            fail(NO_RECYCLE_BIN.to_owned());
        } else if archive::locate(&path).is_some_and(|(_, inner)| !inner.is_empty()) {
            fail("Entries inside archives cannot be removed".to_owned());
        } else if path.symlink_metadata().is_err() {
            fail("It is no longer there".to_owned());
        } else {
            match remove(&path) {
                Ok(()) => result.trashed.push(rel_path),
                Err(reason) => fail(reason),
            }
        }
    }
    Ok(result)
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
    list_favorite_using(favorites, lister, id, rel, None)
}

/// [`list_favorite`] with 7-Zip for RAR and 7z archives (D61); `None` opens only ZIP.
pub fn list_favorite_using(
    favorites: &Mutex<Favorites>,
    lister: &Lister,
    id: u32,
    rel: &str,
    seven_zip: Option<PathBuf>,
) -> Result<FavoriteListing, AppError> {
    let mut listed = list_favorite_with(
        favorites,
        lister,
        id,
        rel,
        listing::LIST_TIMEOUT,
        move |root, folder| read_folder(root, folder, seven_zip.as_deref()),
    )?;
    listed.can_trash = !listed.in_archive && !platform::is_network_path(Path::new(&listed.path));
    Ok(listed)
}

/// Reads `folder` of favorite `root`: a folder on disk, or one inside an archive (D59, D61).
pub fn read_folder(
    root: &Path,
    folder: &Path,
    seven_zip: Option<&Path>,
) -> Result<Listing, AppError> {
    let mut listing = match archive::locate(folder) {
        Some((found, inner)) => archive::list(root, &found, &inner, seven_zip)?,
        None => listing::list(root, folder)?,
    };
    archive::mark_openable(&mut listing, seven_zip.is_some());
    Ok(listing)
}

/// Where an entry is on disk for the file manager: the archive itself for an entry inside one
/// (D59), else the entry. Reads the disk.
pub fn on_disk(path: &Path) -> PathBuf {
    match archive::locate(path) {
        Some((zip, inner)) if !inner.is_empty() => zip,
        _ => path.to_path_buf(),
    }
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
    // Inside an archive nothing is new: its files keep the times they were packed with.
    if !listing.in_archive {
        for entry in &mut entries {
            entry.is_new = listing::is_new(entry, last_visit);
        }
    }
    Ok(FavoriteListing {
        favorite_id: id,
        rel_path,
        path: listing.path,
        entries,
        truncated: listing.truncated,
        watching: false,
        can_trash: false,
        in_archive: listing.in_archive,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window starts with the default and clamps to min and max (D87): the default must lie
    /// between them, or a fresh sidebar would jump on its first save.
    #[test]
    fn the_default_width_lies_within_the_limits() {
        let SidebarWidths { min, max, default } = SIDEBAR_WIDTHS;
        assert!(min <= default && default <= max, "{min} {default} {max}");
    }
}
