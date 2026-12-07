//! Folder sidebar: favourite folders, their listing, episodes and audio pairs, showing files in the
//! file manager (moved from `lib.rs`, ta06 B3).

use crate::*;

/// Shows a listed file in the system's file manager.
#[tauri::command]
#[specta::specta]
pub(crate) async fn reveal_file(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    path: String,
) -> Result<(), AppError> {
    // Only files from the list: the path comes from the frontend.
    if !library::lock(&library).contains(&path) {
        return Err(AppError::InvalidState(format!(
            "{path} is not in the file list."
        )));
    }
    reveal_checked(app, PathBuf::from(path)).await
}

/// The favorite folders of the sidebar, in the order the user chose (D37).
#[tauri::command]
#[specta::specta]
pub(crate) fn favorite_folders(
    favorites: State<'_, SharedFavorites>,
) -> Result<Vec<Favorite>, AppError> {
    Ok(folders::lock(&favorites).list().to_vec())
}

/// Adds a folder chosen in the dialog as the last favorite; returns all favorites.
#[tauri::command]
#[specta::specta]
pub(crate) async fn add_favorite_folder(
    favorites: State<'_, SharedFavorites>,
    path: String,
) -> Result<Vec<Favorite>, AppError> {
    let favorites = Arc::clone(&favorites);
    // Checking the folder touches the disk, which can hang on a sleeping drive: in the
    // background, and without holding the favorites.
    run_blocking("Adding the favorite", move || {
        let folder = CheckedFolder::check(&path)?;
        let mut favorites = folders::lock(&favorites);
        favorites.add_checked(folder)?;
        Ok(favorites.list().to_vec())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub(crate) fn rename_favorite_folder(
    favorites: State<'_, SharedFavorites>,
    id: u32,
    label: String,
) -> Result<Vec<Favorite>, AppError> {
    let mut favorites = folders::lock(&favorites);
    favorites.rename(id, &label)?;
    Ok(favorites.list().to_vec())
}

#[tauri::command]
#[specta::specta]
pub(crate) fn move_favorite_folder(
    favorites: State<'_, SharedFavorites>,
    id: u32,
    direction: MoveDirection,
) -> Result<Vec<Favorite>, AppError> {
    let mut favorites = folders::lock(&favorites);
    favorites.move_by(id, direction)?;
    Ok(favorites.list().to_vec())
}

/// Takes a folder out of the favorites; the folder itself stays.
#[tauri::command]
#[specta::specta]
pub(crate) fn remove_favorite_folder(
    favorites: State<'_, SharedFavorites>,
    watcher: State<'_, SharedWatcher>,
    id: u32,
) -> Result<Vec<Favorite>, AppError> {
    let mut favorites = folders::lock(&favorites);
    favorites.remove(id)?;
    watcher.stop_favorite(id);
    Ok(favorites.list().to_vec())
}

/// One folder of favorite `id` (`relPath` inside it, "" for the favorite). Reads on a background
/// thread with a time limit, so a sleeping drive never stops the window (D37).
#[tauri::command]
#[specta::specta]
pub(crate) async fn list_favorite_folder(
    favorites: State<'_, SharedFavorites>,
    lister: State<'_, SharedLister>,
    watcher: State<'_, SharedWatcher>,
    tools: State<'_, SharedTools>,
    id: u32,
    rel_path: String,
) -> Result<FavoriteListing, AppError> {
    let (favorites, lister, watcher, tools) = (
        Arc::clone(&favorites),
        Arc::clone(&lister),
        Arc::clone(&watcher),
        Arc::clone(&tools),
    );
    run_blocking("Reading the folder", move || {
        // RAR and 7z open with 7-Zip when it is there (D61).
        let seven_zip = tools.seven_zip().map(|(path, _)| path);
        let mut listing =
            folders::list_favorite_using(&favorites, &lister, id, &rel_path, seven_zip)?;
        // Watched only once it could be read: a sleeping drive is awake by then (D57). An archive
        // is read only and not watched (D59).
        listing.watching = if listing.in_archive {
            watcher.stop();
            false
        } else {
            watcher.watch(id, &listing.rel_path, Path::new(&listing.path))
        };
        Ok(listing)
    })
    .await
}

/// Moves entries of a favorite to the Recycle Bin (D58); says which moved and why the others
/// did not.
#[tauri::command]
#[specta::specta]
pub(crate) async fn trash_favorite_entries(
    favorites: State<'_, SharedFavorites>,
    id: u32,
    rel_paths: Vec<String>,
) -> Result<TrashResult, AppError> {
    let favorites = Arc::clone(&favorites);
    run_blocking("Moving to the Recycle Bin", move || {
        folders::trash_entries(&favorites, id, &rel_paths)
    })
    .await
}

/// Shows an entry of a favorite in the file manager.
#[tauri::command]
#[specta::specta]
pub(crate) async fn reveal_favorite_entry(
    favorites: State<'_, SharedFavorites>,
    id: u32,
    rel_path: String,
) -> Result<(), AppError> {
    let path = folders::path_in(&favorites, id, &rel_path)?;
    run_blocking("Showing the file", move || {
        // Inside an archive: the archive itself (D59).
        platform::reveal_in_file_manager(&folders::on_disk(&path))
    })
    .await
}

/// Where the episode code is in each name, for marking it in the dialogs (D86). Names only.
#[tauri::command]
#[specta::specta]
pub(crate) fn episode_codes(
    names: Vec<String>,
) -> Result<Vec<Option<muxo_core::series::CodeSpan>>, AppError> {
    Ok(names
        .iter()
        .map(|name| muxo_core::series::episode_code_span(name))
        .collect())
}

/// The rows of the Audio sync list (D150): references and the files whose tracks are added,
/// paired by episode, else by name. Paths only; nothing is read.
#[tauri::command]
#[specta::specta]
pub(crate) fn pair_audio_files(
    references: Vec<String>,
    others: Vec<String>,
) -> Result<Vec<muxo_core::series::FilePair>, AppError> {
    Ok(muxo_core::series::pair_files(&references, &others))
}

/// For each subtitle file name, the index in `videos` (file names) of the one video it surely
/// belongs to, else null (D44). Names only; the disk is not touched.
#[tauri::command]
#[specta::specta]
pub(crate) async fn suggest_videos(
    subtitles: Vec<String>,
    videos: Vec<String>,
) -> Result<Vec<Option<u32>>, AppError> {
    run_blocking("Matching subtitles to videos", move || {
        Ok(muxo_core::sidecar::sure_videos(&subtitles, &videos)
            .into_iter()
            .map(|index| index.and_then(|i| u32::try_from(i).ok()))
            .collect())
    })
    .await
}

/// For each subtitle, the index in `episodes` (paths of the episode files of a season) of the
/// episode its name names by season and episode, else null (D60), and where that code is in its
/// name (D86). Names only; the disk is not touched.
#[tauri::command]
#[specta::specta]
pub(crate) async fn match_episodes(
    subtitles: Vec<String>,
    episodes: Vec<String>,
) -> Result<Vec<muxo_core::sidecar::EpisodeMatch>, AppError> {
    run_blocking("Matching subtitles to episodes", move || {
        Ok(muxo_core::sidecar::episode_matches_with_codes(
            &subtitles, &episodes,
        ))
    })
    .await
}

/// Opens a folder of a favorite in the file manager.
#[tauri::command]
#[specta::specta]
pub(crate) async fn open_favorite_folder(
    favorites: State<'_, SharedFavorites>,
    id: u32,
    rel_path: String,
) -> Result<(), AppError> {
    let path = folders::path_in(&favorites, id, &rel_path)?;
    run_blocking("Opening the folder", move || {
        // A folder inside an archive: the archive shown in its folder (D59).
        let on_disk = folders::on_disk(&path);
        if on_disk == path {
            platform::open_folder(&path)
        } else {
            platform::reveal_in_file_manager(&on_disk)
        }
    })
    .await
}

/// How the folder sidebar looks (D37).
#[tauri::command]
#[specta::specta]
pub(crate) fn folder_sidebar(
    settings: State<'_, SharedSettings>,
) -> Result<FolderSidebar, AppError> {
    Ok(lock_settings(&settings).folder_sidebar().clone())
}

/// Saves it; returns it as kept (width within bounds, valid kinds).
#[tauri::command]
#[specta::specta]
pub(crate) fn set_folder_sidebar(
    settings: State<'_, SharedSettings>,
    sidebar: FolderSidebar,
) -> Result<FolderSidebar, AppError> {
    lock_settings(&settings).set_folder_sidebar(sidebar)
}

/// The profiles folded in Settings › Profiles, by name.
#[tauri::command]
#[specta::specta]
pub(crate) fn collapsed_profiles(
    settings: State<'_, SharedSettings>,
) -> Result<Vec<String>, AppError> {
    Ok(lock_settings(&settings).collapsed_profiles().to_vec())
}

/// Saves them; returns them as kept (trimmed, each once).
#[tauri::command]
#[specta::specta]
pub(crate) fn set_collapsed_profiles(
    settings: State<'_, SharedSettings>,
    names: Vec<String>,
) -> Result<Vec<String>, AppError> {
    lock_settings(&settings).set_collapsed_profiles(names)
}

/// The collapsed sections of `list`, by id (D160).
#[tauri::command]
#[specta::specta]
pub(crate) fn collapsed_groups(
    settings: State<'_, SharedSettings>,
    list: GroupList,
) -> Result<Vec<String>, AppError> {
    Ok(lock_settings(&settings).collapsed_groups(list).to_vec())
}

/// Saves them; returns them as kept (trimmed, each once).
#[tauri::command]
#[specta::specta]
pub(crate) fn set_collapsed_groups(
    settings: State<'_, SharedSettings>,
    list: GroupList,
    ids: Vec<String>,
) -> Result<Vec<String>, AppError> {
    lock_settings(&settings).set_collapsed_groups(list, ids)
}
