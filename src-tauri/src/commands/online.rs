//! Online subtitles: keys, search and download of the four services (SubDL, OpenSubtitles,
//! SubSource, Jimaku), one command for all of them each (D249), and what only one of them has.

use crate::*;
use muxo_core::opensubtitles::hash::moviehash;

/// The service `source` stands for.
fn service(app: &AppHandle, source: OnlineSource) -> Arc<dyn OnlineService> {
    match source {
        OnlineSource::Subdl => Arc::<Subdl>::clone(&app.state::<SharedSubdl>()),
        OnlineSource::OpenSubtitles => {
            Arc::<OpenSubtitles>::clone(&app.state::<SharedOpenSubtitles>())
        }
        OnlineSource::SubSource => Arc::<SubSource>::clone(&app.state::<SharedSubSource>()),
        OnlineSource::Jimaku => Arc::<Jimaku>::clone(&app.state::<SharedJimaku>()),
    }
}

/// Where the key of a service is: in the keyring, for this session only, or nowhere (D71).
#[tauri::command]
#[specta::specta]
pub(crate) fn online_key_status(
    app: AppHandle,
    source: OnlineSource,
) -> Result<KeyStatus, AppError> {
    Ok(service(&app, source).status())
}

/// Checks a key with its service and keeps it (keyring, else this session); empties the cache of
/// its searches. The key never goes back to the frontend.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_online_key(
    app: AppHandle,
    source: OnlineSource,
    key: String,
) -> Result<KeyStatus, AppError> {
    let client = service(&app, source);
    let what = format!("Checking the {} key", client.name());
    run_blocking(&what, move || client.set_key(&key)).await
}

/// Forgets the key of a service (keyring and session) and its cached searches.
#[tauri::command]
#[specta::specta]
pub(crate) fn remove_online_key(
    app: AppHandle,
    source: OnlineSource,
) -> Result<KeyStatus, AppError> {
    service(&app, source).remove_key()
}

/// Searches a service (D71, D187, D194, D195), from the cache unless `refresh`. With `path` (a
/// listed file): "fits" against its name, and its name to search by where the TMDB id is not
/// enough. Its path and file name never leave the computer; only OpenSubtitles gets the video's
/// hash, when the setting says so. A hash that cannot be read is left out: the search still runs.
#[tauri::command]
#[specta::specta]
pub(crate) async fn online_search(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    settings: State<'_, SharedSettings>,
    source: OnlineSource,
    query: SubdlQuery,
    path: Option<String>,
    refresh: bool,
) -> Result<SubdlResult, AppError> {
    let mut reference = match &path {
        Some(path) => Some(library::lock(&library).subdl_reference(path)?),
        None => None,
    };
    let send_hash = source == OnlineSource::OpenSubtitles
        && lock_settings(&settings).online_subtitles().send_moviehash;
    let client = service(&app, source);
    let what = format!("The {} search", client.name());
    run_blocking(&what, move || {
        if send_hash && let (Some(path), Some(reference)) = (&path, &mut reference) {
            reference.moviehash = moviehash(Path::new(path)).unwrap_or_else(|e| {
                log::warn!("The OpenSubtitles hash of a listed file failed: {e}");
                None
            });
        }
        client.search_for(&query, reference.as_ref(), refresh, tmdb::now_ms())
    })
    .await
}

/// Searches a service for the listed episodes `paths` of one season (P7a), from the cache unless
/// `refresh`: each result says which of them it covers and fits. Their paths and names never
/// leave the computer; no hash goes along: it is one per file.
#[tauri::command]
#[specta::specta]
pub(crate) async fn online_search_season(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    source: OnlineSource,
    query: SubdlQuery,
    paths: Vec<String>,
    refresh: bool,
) -> Result<SubdlResult, AppError> {
    let season = library::lock(&library).subdl_season_reference(&paths)?;
    let client = service(&app, source);
    let what = format!("The {} search", client.name());
    run_blocking(&what, move || {
        client.search_for_season(&query, &season, refresh, tmdb::now_ms())
    })
    .await
}

/// Downloads the result `url` of a service (or takes it from the last hour) into the store of
/// downloads and lists the subtitles in it, with the one to take without asking for the listed
/// file `path` (D72); then `subdl_take` / `subdl_export_place` take it. At OpenSubtitles it counts
/// as one download of the day (D187); a single subtitle of Jimaku is kept as a ZIP of its own
/// (D195).
#[tauri::command]
#[specta::specta]
pub(crate) async fn online_download(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    source: OnlineSource,
    url: String,
    path: Option<String>,
) -> Result<Downloaded, AppError> {
    if let Some(path) = &path
        && !library::lock(&library).contains(path)
    {
        return Err(AppError::InvalidState(format!(
            "{path} is not in the file list."
        )));
    }
    let what = format!("The {} download", service(&app, source).name());
    run_blocking(&what, move || {
        let store = app.state::<SharedSubdl>();
        let video = path.as_deref().map(Path::new);
        match source {
            OnlineSource::Subdl => store.download(&url, video),
            OnlineSource::OpenSubtitles => store.download_with(&url, video, || {
                app.state::<SharedOpenSubtitles>().fetch_file(&url)
            }),
            OnlineSource::SubSource => store.download_with(&url, video, || {
                app.state::<SharedSubSource>().fetch_file(&url)
            }),
            OnlineSource::Jimaku => {
                // A RAR or 7z archive opens with 7-Zip (D61, D197), from others only a recent one
                // (D204).
                let seven_zip = app.state::<SharedTools>().seven_zip_for_downloads();
                store.download_with(&url, video, || {
                    app.state::<SharedJimaku>().fetch_file(&url, &seven_zip)
                })
            }
        }
    })
    .await
}

/// Every listed file as the SubDL tab shows it: the search to start with, its subtitle
/// languages and the wanted ones it lacks (D71).
#[tauri::command]
#[specta::specta]
pub(crate) fn subdl_files(library: State<'_, SharedLibrary>) -> Result<Vec<SubdlFile>, AppError> {
    Ok(library::lock(&library).subdl_files())
}

/// Where the save dialog of an export of a downloaded subtitle starts, and the extension it keeps
/// (D96): next to the listed video, under a free name.
#[tauri::command]
#[specta::specta]
pub(crate) async fn subdl_export_place(
    subdl: State<'_, SharedSubdl>,
    request: TakeRequest,
) -> Result<subdl_download::ExportPlace, AppError> {
    let client = Arc::clone(&subdl);
    run_blocking("Reading the download", move || {
        client.export_place(&request)
    })
    .await
}

/// Takes a subtitle of a downloaded archive (D72): "Save only" exports it to `request.target`, the
/// place the user chose; "Add to file" adds it to the listed file like "Add subtitle…" (D34),
/// leaving only Muxo's copy (D96). Adding is refused while the file waits for or is in a remux.
#[tauri::command]
#[specta::specta]
pub(crate) async fn subdl_take(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    tools: State<'_, SharedTools>,
    subtitles: State<'_, Subtitles>,
    subdl: State<'_, SharedSubdl>,
    request: TakeRequest,
) -> Result<Saved, AppError> {
    if !library::lock(&library).contains(&request.path) {
        return Err(AppError::InvalidState(format!(
            "{} is not in the file list.",
            request.path
        )));
    }
    let client = Arc::clone(&subdl);
    if request.mode == TakeMode::SaveOnly {
        let target = request.target.clone().ok_or_else(|| {
            AppError::InvalidInput("Choose where to export the subtitle.".to_owned())
        })?;
        return run_blocking("Exporting the subtitle", move || {
            client.export(&request, Path::new(&target))
        })
        .await;
    }
    jobs.ensure_not_remuxing(&request.path)?;
    let store = subtitles.0.clone().ok_or_else(|| {
        AppError::InvalidState(
            "Subtitles cannot be added: the data folder is not available.".to_owned(),
        )
    })?;
    let mkvmerge = tools.find(&mkvmerge::TOOL)?;
    let shared = Arc::clone(&library);
    let saved = run_blocking("Taking the subtitle", move || {
        let (saved, file) = client.take_for_adding(&request)?;
        let added =
            subdl_download::add_saved(&shared, &mkvmerge, store.root(), &request.path, &file);
        // Only Muxo's copy stays (D96), whether it was added or not.
        if let Some(work) = file.parent() {
            let _ = std::fs::remove_dir_all(work);
        }
        added.map_err(|e| {
            AppError::InvalidState(format!("{} could not be added: {e}", saved.file_name))
        })?;
        Ok::<_, AppError>(saved)
    })
    .await?;
    send_library(&app);
    Ok(saved)
}

/// Shows a subtitle saved from SubDL in this session in the file manager (D72); only those, never
/// a path the window names.
#[tauri::command]
#[specta::specta]
pub(crate) async fn reveal_downloaded_subtitle(
    app: AppHandle,
    subdl: State<'_, SharedSubdl>,
    path: String,
) -> Result<(), AppError> {
    let path = PathBuf::from(path);
    if !subdl.was_saved(&path) {
        return Err(AppError::InvalidState(
            "This subtitle was not saved from SubDL.".to_owned(),
        ));
    }
    reveal_checked(app, path).await
}

/// The daily quotas of the SubDL account (D72).
#[tauri::command]
#[specta::specta]
pub(crate) async fn subdl_account(subdl: State<'_, SharedSubdl>) -> Result<SubdlAccount, AppError> {
    let client = Arc::clone(&subdl);
    run_blocking("Reading the SubDL quota", move || client.account()).await
}

/// The optional OpenSubtitles account: where it is kept and its name, never the password (D187).
#[tauri::command]
#[specta::specta]
pub(crate) fn opensubtitles_login_status(
    opensubtitles: State<'_, SharedOpenSubtitles>,
) -> Result<OpenSubtitlesLogin, AppError> {
    Ok(opensubtitles.login_status())
}

/// Logs in with OpenSubtitles and keeps name and password (keyring, else this session); with an
/// account OpenSubtitles allows more downloads a day.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_opensubtitles_login(
    opensubtitles: State<'_, SharedOpenSubtitles>,
    username: String,
    password: String,
) -> Result<OpenSubtitlesLogin, AppError> {
    let client = Arc::clone(&opensubtitles);
    run_blocking("Logging in to OpenSubtitles", move || {
        client.set_login(&username, &password)
    })
    .await
}

/// Forgets the OpenSubtitles account; downloads go without one again.
#[tauri::command]
#[specta::specta]
pub(crate) fn remove_opensubtitles_login(
    opensubtitles: State<'_, SharedOpenSubtitles>,
) -> Result<OpenSubtitlesLogin, AppError> {
    opensubtitles.remove_login()
}

/// The day's OpenSubtitles downloads: from the account, else as the last download said; `None`
/// before any (D187).
#[tauri::command]
#[specta::specta]
pub(crate) async fn opensubtitles_account(
    opensubtitles: State<'_, SharedOpenSubtitles>,
) -> Result<Option<OpenSubtitlesQuota>, AppError> {
    let client = Arc::clone(&opensubtitles);
    run_blocking("Reading the OpenSubtitles downloads", move || {
        client.account()
    })
    .await
}

/// The day's OpenSubtitles downloads as OpenSubtitles said last, without asking it again; `None`
/// before any answer in this session. For the activity center (D193), which must not cost a request.
#[tauri::command]
#[specta::specta]
pub(crate) fn opensubtitles_quota(
    opensubtitles: State<'_, SharedOpenSubtitles>,
) -> Result<Option<OpenSubtitlesQuota>, AppError> {
    Ok(opensubtitles.quota())
}

/// Opens the page of the Jimaku entry that the file `url` belongs to in the browser, for a RAR or
/// 7z archive without 7-Zip (D198); only links to jimaku.cc are opened.
#[tauri::command]
#[specta::specta]
pub(crate) async fn jimaku_open_page(url: String) -> Result<(), AppError> {
    let page = muxo_core::jimaku::download::entry_page(&url)
        .ok_or_else(|| AppError::InvalidInput("This is not a file on Jimaku.".to_owned()))?;
    run_blocking("Opening the Jimaku page", move || {
        muxo_core::platform::open_web_page(&page)
    })
    .await
}

/// The service the "Online subtitles" tab searches and whether OpenSubtitles gets the video's
/// hash (D187).
#[tauri::command]
#[specta::specta]
pub(crate) fn online_subtitles_settings(
    settings: State<'_, SharedSettings>,
) -> Result<OnlineSubtitles, AppError> {
    Ok(lock_settings(&settings).online_subtitles())
}

#[tauri::command]
#[specta::specta]
pub(crate) fn set_online_subtitles_settings(
    settings: State<'_, SharedSettings>,
    value: OnlineSubtitles,
) -> Result<OnlineSubtitles, AppError> {
    lock_settings(&settings).set_online_subtitles(value)
}
