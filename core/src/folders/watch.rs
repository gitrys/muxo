//! Watches the one folder open in the sidebar (D57), as the old app did (`folder-sidebar-watch.ts`):
//! not its subfolders, one watcher at a time, replaced when another folder opens. A change is
//! reported through a callback, so the app layer turns it into an event; this crate knows no Tauri.
//!
//! A folder that cannot be watched (some network shares, a folder gone meanwhile) is not an error:
//! the sidebar then says "manual refresh".

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::AppError;
use crate::coalesce::Coalescer;

/// A burst of changes (a download, a copy) gives one refresh at once, then at most one per this
/// interval, and always one after the last change.
pub const WATCH_INTERVAL: Duration = Duration::from_millis(500);

type OnChange = Arc<dyn Fn(u32, &str) + Send + Sync>;

pub struct FolderWatcher {
    on_change: OnChange,
    active: Mutex<Option<Active>>,
}

struct Active {
    favorite_id: u32,
    rel_path: String,
    // Dropped first: no more events, then the sender stops once nothing holds it.
    _watcher: RecommendedWatcher,
    _sender: Arc<Coalescer>,
}

impl FolderWatcher {
    /// `on_change(favorite_id, rel_path)` is called on a background thread after changes.
    pub fn new(on_change: impl Fn(u32, &str) + Send + Sync + 'static) -> FolderWatcher {
        FolderWatcher {
            on_change: Arc::new(on_change),
            active: Mutex::new(None),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<Active>> {
        // A panic while the lock was held leaves plain data behind, so the lock is reused.
        self.active.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Watches folder `path` (favorite `favorite_id`, `rel_path` inside it) instead of the one
    /// before; the same folder again keeps its watcher. Returns whether it is watched now.
    pub fn watch(&self, favorite_id: u32, rel_path: &str, path: &Path) -> bool {
        let mut active = self.lock();
        if active
            .as_ref()
            .is_some_and(|a| a.favorite_id == favorite_id && a.rel_path == rel_path)
        {
            return true;
        }
        // The old folder stops reporting before the new one starts.
        *active = None;
        match self.start(favorite_id, rel_path, path) {
            Ok(started) => {
                *active = Some(started);
                true
            }
            Err(e) => {
                log::info!(
                    "The folder {} is not watched, the sidebar refreshes by hand: {e}",
                    path.display()
                );
                false
            }
        }
    }

    /// The folder watched now, if any.
    pub fn watched(&self) -> Option<(u32, String)> {
        self.lock()
            .as_ref()
            .map(|a| (a.favorite_id, a.rel_path.clone()))
    }

    /// Stops watching, e.g. when the window closes.
    pub fn stop(&self) {
        *self.lock() = None;
    }

    /// Stops watching a folder of a favorite that was removed.
    pub fn stop_favorite(&self, favorite_id: u32) {
        let mut active = self.lock();
        if active
            .as_ref()
            .is_some_and(|a| a.favorite_id == favorite_id)
        {
            *active = None;
        }
    }

    fn start(&self, favorite_id: u32, rel_path: &str, path: &Path) -> Result<Active, AppError> {
        let on_change = Arc::clone(&self.on_change);
        let rel = rel_path.to_owned();
        let sender = Arc::new(Coalescer::start(
            "folder-watch",
            WATCH_INTERVAL,
            move || on_change(favorite_id, &rel),
        )?);
        let soon = Arc::clone(&sender);
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| match event {
                // Reading the folder (listing it) is no change.
                Ok(event) if matches!(event.kind, EventKind::Access(_)) => {}
                Ok(_) => soon.soon(),
                Err(e) => log::warn!("Watching a folder reported an error: {e}"),
            })
            .map_err(|e| AppError::Io(format!("The folder watcher could not start: {e}.")))?;
        watcher
            .watch(path, RecursiveMode::NonRecursive)
            .map_err(|e| AppError::Io(format!("The folder cannot be watched: {e}.")))?;
        Ok(Active {
            favorite_id,
            rel_path: rel_path.to_owned(),
            _watcher: watcher,
            _sender: sender,
        })
    }
}
