//! TMDB, SubDL, OpenSubtitles, SubSource and Jimaku: keys, lookups and matches, subtitle search and download, limits and file names
//! (moved from `lib.rs`, ta06 B3).

use crate::*;

/// Where the TMDB key is: in the keyring, for this session only, or nowhere (D29).
#[tauri::command]
#[specta::specta]
pub(crate) fn tmdb_status(secrets: State<'_, SharedSecrets>) -> Result<KeyStatus, AppError> {
    Ok(secrets.status())
}

/// Checks the TMDB key with TMDB, keeps it (keyring, else this session) and looks up the films
/// and series without an answer. The key never goes back to the frontend.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_tmdb_key(
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    secrets: State<'_, SharedSecrets>,
    tmdb_client: State<'_, SharedTmdb>,
    key: String,
) -> Result<KeyStatus, AppError> {
    let key = ApiKey::new(&key)?;
    let (secrets_for_check, client) = (Arc::clone(&secrets), Arc::clone(&tmdb_client));
    let status = run_blocking("Checking the TMDB key", move || {
        client.check_key(&key)?;
        secrets_for_check.set_key(key)
    })
    .await?;
    start_tmdb_lookup(&jobs, &library, &secrets);
    Ok(status)
}

/// What Muxo searches TMDB for with the listed file `path` (series name or title and year), to
/// fill the search field (6b).
#[tauri::command]
#[specta::specta]
pub(crate) fn tmdb_query_of(
    library: State<'_, SharedLibrary>,
    path: String,
) -> Result<Query, AppError> {
    library::lock(&library).tmdb_query_of(&path)
}

/// Films and series on TMDB for a title (and year), most similar first, to choose from (6b).
#[tauri::command]
#[specta::specta]
pub(crate) async fn tmdb_search(
    secrets: State<'_, SharedSecrets>,
    tmdb_client: State<'_, SharedTmdb>,
    title: String,
    year: Option<u32>,
) -> Result<Vec<TmdbOption>, AppError> {
    let key = tmdb_key(&secrets)?;
    let title = title.trim().to_owned();
    if title.is_empty() {
        return Err(AppError::InvalidInput(
            "Type a title to search for.".to_owned(),
        ));
    }
    let client = Arc::clone(&tmdb_client);
    run_blocking("The TMDB search", move || {
        client.search_options(&key, &title, year)
    })
    .await
}

/// Takes the film or series `id` as the TMDB match of the listed file `path` (its series for an
/// episode), chosen by the user (6b). Title, year and language come from TMDB itself.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_tmdb_match(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    secrets: State<'_, SharedSecrets>,
    tmdb_client: State<'_, SharedTmdb>,
    path: String,
    kind: TmdbType,
    id: u32,
) -> Result<(), AppError> {
    let target = library::lock(&library).tmdb_target_of(&path)?;
    let key = tmdb_key(&secrets)?;
    let client = Arc::clone(&tmdb_client);
    let found = run_blocking("Reading the TMDB match", move || {
        client.details(&key, kind, id)
    })
    .await?;
    library::lock(&library).set_tmdb(
        &target,
        TmdbFound {
            found: Some(found),
            at_ms: tmdb::now_ms(),
            by_hand: true,
        },
    );
    send_library(&app);
    // Its title in the language of the file names (D127).
    start_tmdb_lookup(&app.state::<Jobs>(), &library, &secrets);
    Ok(())
}

/// Marks the listed file `path` (its series for an episode) as "not on TMDB", by the user (6b):
/// the Original flag in the file decides then.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_tmdb_not_found(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    path: String,
) -> Result<(), AppError> {
    {
        let mut guard = library::lock(&library);
        let target = guard.tmdb_target_of(&path)?;
        guard.set_tmdb(
            &target,
            TmdbFound {
                found: None,
                at_ms: tmdb::now_ms(),
                by_hand: true,
            },
        );
    }
    send_library(&app);
    Ok(())
}

/// Takes the stored TMDB match of each listed file in `paths` (its series for an episode) as
/// right, by the user (D185): the "TMDB uncertain" warning goes and stays gone after a restart.
#[tauri::command]
#[specta::specta]
pub(crate) fn confirm_tmdb_matches(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    paths: Vec<String>,
) -> Result<(), AppError> {
    library::lock(&library).confirm_tmdb(&paths)?;
    send_library(&app);
    Ok(())
}

/// Drops the TMDB answer of the listed file `path` (its series for an episode), also one chosen
/// by the user, and looks it up again (6b), asking TMDB itself rather than the cache.
#[tauri::command]
#[specta::specta]
pub(crate) fn retry_tmdb_lookup(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    secrets: State<'_, SharedSecrets>,
    tmdb_client: State<'_, SharedTmdb>,
    path: String,
) -> Result<(), AppError> {
    let (target, query) = {
        let guard = library::lock(&library);
        (guard.tmdb_target_of(&path)?, guard.tmdb_query_of(&path)?)
    };
    tmdb_client.forget(&query.title)?;
    library::lock(&library).clear_tmdb(&target);
    send_library(&app);
    start_tmdb_lookup(&jobs, &library, &secrets);
    Ok(())
}

/// The TMDB key, or why there is none.
pub(crate) fn tmdb_key(secrets: &Secrets) -> Result<ApiKey, AppError> {
    secrets.key().ok_or_else(|| {
        AppError::InvalidState("No TMDB key: add it under Settings › TMDB.".to_owned())
    })
}

/// Forgets the TMDB key (keyring and session). Answers already found stay.
#[tauri::command]
#[specta::specta]
pub(crate) fn remove_tmdb_key(secrets: State<'_, SharedSecrets>) -> Result<KeyStatus, AppError> {
    secrets.remove_key()
}

/// Where the SubDL key is: in the keyring, for this session only, or nowhere (D71).
#[tauri::command]
#[specta::specta]
pub(crate) fn subdl_status(subdl: State<'_, SharedSubdl>) -> Result<KeyStatus, AppError> {
    Ok(subdl.status())
}

/// Checks the SubDL key with SubDL and keeps it (keyring, else this session); empties the cache
/// of searches. The key never goes back to the frontend.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_subdl_key(
    subdl: State<'_, SharedSubdl>,
    key: String,
) -> Result<KeyStatus, AppError> {
    let client = Arc::clone(&subdl);
    run_blocking("Checking the SubDL key", move || client.set_key(&key)).await
}

/// Forgets the SubDL key (keyring and session) and the cached searches.
#[tauri::command]
#[specta::specta]
pub(crate) fn remove_subdl_key(subdl: State<'_, SharedSubdl>) -> Result<KeyStatus, AppError> {
    subdl.remove_key()
}

/// Every listed file as the SubDL tab shows it: the search to start with, its subtitle
/// languages and the wanted ones it lacks (D71).
#[tauri::command]
#[specta::specta]
pub(crate) fn subdl_files(library: State<'_, SharedLibrary>) -> Result<Vec<SubdlFile>, AppError> {
    Ok(library::lock(&library).subdl_files())
}

/// Searches SubDL (D71), from the cache unless `refresh`. With `path` (a listed file): "fits"
/// against its name, and when its TMDB id finds nothing, its name once. Its path and name never
/// go to SubDL.
#[tauri::command]
#[specta::specta]
pub(crate) async fn subdl_search(
    library: State<'_, SharedLibrary>,
    subdl: State<'_, SharedSubdl>,
    query: SubdlQuery,
    path: Option<String>,
    refresh: bool,
) -> Result<SubdlResult, AppError> {
    let reference = match &path {
        Some(path) => Some(library::lock(&library).subdl_reference(path)?),
        None => None,
    };
    let client = Arc::clone(&subdl);
    run_blocking("The SubDL search", move || {
        client.search_for(&query, reference.as_ref(), refresh, tmdb::now_ms())
    })
    .await
}

/// Searches SubDL for the listed episodes `paths` of one season (P7a), from the cache unless
/// `refresh`: each result says which of them it covers and fits. Their paths and names never go
/// to SubDL.
#[tauri::command]
#[specta::specta]
pub(crate) async fn subdl_search_season(
    library: State<'_, SharedLibrary>,
    subdl: State<'_, SharedSubdl>,
    query: SubdlQuery,
    paths: Vec<String>,
    refresh: bool,
) -> Result<SubdlResult, AppError> {
    let season = library::lock(&library).subdl_season_reference(&paths)?;
    let client = Arc::clone(&subdl);
    run_blocking("The SubDL search", move || {
        client.search_for_season(&query, &season, refresh, tmdb::now_ms())
    })
    .await
}

/// Where the OpenSubtitles key is: in the keyring, for this session only, or nowhere (D187).
#[tauri::command]
#[specta::specta]
pub(crate) fn opensubtitles_status(
    opensubtitles: State<'_, SharedOpenSubtitles>,
) -> Result<KeyStatus, AppError> {
    Ok(opensubtitles.status())
}

/// Checks the OpenSubtitles key with OpenSubtitles and keeps it (keyring, else this session);
/// empties the cache of searches. The key never goes back to the frontend.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_opensubtitles_key(
    opensubtitles: State<'_, SharedOpenSubtitles>,
    key: String,
) -> Result<KeyStatus, AppError> {
    let client = Arc::clone(&opensubtitles);
    run_blocking("Checking the OpenSubtitles key", move || {
        client.set_key(&key)
    })
    .await
}

/// Forgets the OpenSubtitles key (keyring and session) and the cached searches.
#[tauri::command]
#[specta::specta]
pub(crate) fn remove_opensubtitles_key(
    opensubtitles: State<'_, SharedOpenSubtitles>,
) -> Result<KeyStatus, AppError> {
    opensubtitles.remove_key()
}

/// Searches OpenSubtitles (D187), from the cache unless `refresh`. With `path` (a listed file):
/// "fits" against its name, its hash when the setting says so, and when its TMDB id finds nothing,
/// its name once. Its path and name never go to OpenSubtitles. A hash that cannot be read leaves
/// it out: the search still runs.
#[tauri::command]
#[specta::specta]
pub(crate) async fn opensubtitles_search(
    library: State<'_, SharedLibrary>,
    settings: State<'_, SharedSettings>,
    opensubtitles: State<'_, SharedOpenSubtitles>,
    query: SubdlQuery,
    path: Option<String>,
    refresh: bool,
) -> Result<SubdlResult, AppError> {
    let reference = match &path {
        Some(path) => Some(library::lock(&library).subdl_reference(path)?),
        None => None,
    };
    let send_hash = lock_settings(&settings).online_subtitles().send_moviehash;
    let client = Arc::clone(&opensubtitles);
    run_blocking("The OpenSubtitles search", move || {
        let hash = match (&path, send_hash) {
            (Some(path), true) => {
                match muxo_core::opensubtitles::hash::moviehash(Path::new(path)) {
                    Ok(hash) => hash,
                    Err(e) => {
                        log::warn!("The OpenSubtitles hash of a listed file failed: {e}");
                        None
                    }
                }
            }
            _ => None,
        };
        client.search_for(
            &query,
            reference.as_ref(),
            hash.as_deref(),
            refresh,
            tmdb::now_ms(),
        )
    })
    .await
}

/// Searches OpenSubtitles for the listed episodes `paths` of one season (D187, as SubDL's P7a):
/// each result says which of them it covers and fits. No hash: it is one per file.
#[tauri::command]
#[specta::specta]
pub(crate) async fn opensubtitles_search_season(
    library: State<'_, SharedLibrary>,
    opensubtitles: State<'_, SharedOpenSubtitles>,
    query: SubdlQuery,
    paths: Vec<String>,
    refresh: bool,
) -> Result<SubdlResult, AppError> {
    let season = library::lock(&library).subdl_season_reference(&paths)?;
    let client = Arc::clone(&opensubtitles);
    run_blocking("The OpenSubtitles search", move || {
        client.search_for_season(&query, &season, refresh, tmdb::now_ms())
    })
    .await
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

/// Downloads the OpenSubtitles result `url` (or takes it from the last hour) into the store of
/// downloads and lists it as SubDL's download does; then `subdl_take` / `subdl_export_place` take
/// it (D187). Counts as one download of the day.
#[tauri::command]
#[specta::specta]
pub(crate) async fn opensubtitles_download(
    library: State<'_, SharedLibrary>,
    subdl: State<'_, SharedSubdl>,
    opensubtitles: State<'_, SharedOpenSubtitles>,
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
    let (store, client) = (Arc::clone(&subdl), Arc::clone(&opensubtitles));
    run_blocking("The OpenSubtitles download", move || {
        let video = path.as_deref().map(Path::new);
        store.download_with(&url, video, || client.fetch_file(&url))
    })
    .await
}

/// Where the SubSource key is: in the keyring, for this session only, or nowhere (D194).
#[tauri::command]
#[specta::specta]
pub(crate) fn subsource_status(
    subsource: State<'_, SharedSubSource>,
) -> Result<KeyStatus, AppError> {
    Ok(subsource.status())
}

/// Checks the SubSource key with SubSource and keeps it (keyring, else this session); empties
/// the cache of searches. The key never goes back to the frontend.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_subsource_key(
    subsource: State<'_, SharedSubSource>,
    key: String,
) -> Result<KeyStatus, AppError> {
    let client = Arc::clone(&subsource);
    run_blocking("Checking the SubSource key", move || client.set_key(&key)).await
}

/// Forgets the SubSource key (keyring and session) and the cached searches.
#[tauri::command]
#[specta::specta]
pub(crate) fn remove_subsource_key(
    subsource: State<'_, SharedSubSource>,
) -> Result<KeyStatus, AppError> {
    subsource.remove_key()
}

/// Searches SubSource (D194), from the cache unless `refresh`. With `path` (a listed file):
/// "fits" against its name, and a TMDB id alone searches its name and takes the title with that
/// id. Its path and name never go to SubSource.
#[tauri::command]
#[specta::specta]
pub(crate) async fn subsource_search(
    library: State<'_, SharedLibrary>,
    subsource: State<'_, SharedSubSource>,
    query: SubdlQuery,
    path: Option<String>,
    refresh: bool,
) -> Result<SubdlResult, AppError> {
    let reference = match &path {
        Some(path) => Some(library::lock(&library).subdl_reference(path)?),
        None => None,
    };
    let client = Arc::clone(&subsource);
    run_blocking("The SubSource search", move || {
        client.search_for(&query, reference.as_ref(), refresh, tmdb::now_ms())
    })
    .await
}

/// Searches SubSource for the listed episodes `paths` of one season (D194, as SubDL's P7a): each
/// result says which of them it covers and fits.
#[tauri::command]
#[specta::specta]
pub(crate) async fn subsource_search_season(
    library: State<'_, SharedLibrary>,
    subsource: State<'_, SharedSubSource>,
    query: SubdlQuery,
    paths: Vec<String>,
    refresh: bool,
) -> Result<SubdlResult, AppError> {
    let season = library::lock(&library).subdl_season_reference(&paths)?;
    let client = Arc::clone(&subsource);
    run_blocking("The SubSource search", move || {
        client.search_for_season(&query, &season, refresh, tmdb::now_ms())
    })
    .await
}

/// Downloads the SubSource result `url` (or takes it from the last hour) into the store of
/// downloads and lists it as SubDL's download does; then `subdl_take` / `subdl_export_place` take
/// it (D194).
#[tauri::command]
#[specta::specta]
pub(crate) async fn subsource_download(
    library: State<'_, SharedLibrary>,
    subdl: State<'_, SharedSubdl>,
    subsource: State<'_, SharedSubSource>,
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
    let (store, client) = (Arc::clone(&subdl), Arc::clone(&subsource));
    run_blocking("The SubSource download", move || {
        let video = path.as_deref().map(Path::new);
        store.download_with(&url, video, || client.fetch_file(&url))
    })
    .await
}

/// Where the Jimaku key is: in the keyring, for this session only, or nowhere (D195).
#[tauri::command]
#[specta::specta]
pub(crate) fn jimaku_status(jimaku: State<'_, SharedJimaku>) -> Result<KeyStatus, AppError> {
    Ok(jimaku.status())
}

/// Checks the Jimaku key with Jimaku and keeps it (keyring, else this session); empties
/// the cache of searches. The key never goes back to the frontend.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_jimaku_key(
    jimaku: State<'_, SharedJimaku>,
    key: String,
) -> Result<KeyStatus, AppError> {
    let client = Arc::clone(&jimaku);
    run_blocking("Checking the Jimaku key", move || client.set_key(&key)).await
}

/// Forgets the Jimaku key (keyring and session) and the cached searches.
#[tauri::command]
#[specta::specta]
pub(crate) fn remove_jimaku_key(jimaku: State<'_, SharedJimaku>) -> Result<KeyStatus, AppError> {
    jimaku.remove_key()
}

/// Searches Jimaku (D195), from the cache unless `refresh`. With `path` (a listed file): "fits"
/// against its name; without a TMDB id the file's title is searched. Its path and name never go
/// to Jimaku.
#[tauri::command]
#[specta::specta]
pub(crate) async fn jimaku_search(
    library: State<'_, SharedLibrary>,
    jimaku: State<'_, SharedJimaku>,
    query: SubdlQuery,
    path: Option<String>,
    refresh: bool,
) -> Result<SubdlResult, AppError> {
    let reference = match &path {
        Some(path) => Some(library::lock(&library).subdl_reference(path)?),
        None => None,
    };
    let client = Arc::clone(&jimaku);
    run_blocking("The Jimaku search", move || {
        client.search_for(&query, reference.as_ref(), refresh, tmdb::now_ms())
    })
    .await
}

/// Searches Jimaku for the listed episodes `paths` of one season (D195, as SubDL's P7a): each
/// result says which of them it covers and fits.
#[tauri::command]
#[specta::specta]
pub(crate) async fn jimaku_search_season(
    library: State<'_, SharedLibrary>,
    jimaku: State<'_, SharedJimaku>,
    query: SubdlQuery,
    paths: Vec<String>,
    refresh: bool,
) -> Result<SubdlResult, AppError> {
    let season = library::lock(&library).subdl_season_reference(&paths)?;
    let client = Arc::clone(&jimaku);
    run_blocking("The Jimaku search", move || {
        client.search_for_season(&query, &season, refresh, tmdb::now_ms())
    })
    .await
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

/// Downloads the Jimaku file `url` (or takes it from the last hour), a single subtitle as a ZIP
/// of its own, into the store of downloads and lists it as SubDL's download does; then `subdl_take` / `subdl_export_place` take
/// it (D195).
#[tauri::command]
#[specta::specta]
pub(crate) async fn jimaku_download(
    library: State<'_, SharedLibrary>,
    subdl: State<'_, SharedSubdl>,
    jimaku: State<'_, SharedJimaku>,
    tools: State<'_, SharedTools>,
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
    let (store, client, locator) = (Arc::clone(&subdl), Arc::clone(&jimaku), Arc::clone(&tools));
    run_blocking("The Jimaku download", move || {
        let video = path.as_deref().map(Path::new);
        // A RAR or 7z archive opens with 7-Zip (D61, D197).
        let seven_zip = locator.seven_zip().map(|(path, _)| path);
        store.download_with(&url, video, || {
            client.fetch_file(&url, seven_zip.as_deref())
        })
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

/// Downloads the SubDL result `url` (or takes it from the last hour) and lists the subtitles in
/// it, with the one to take without asking for the listed file `path` (D72).
#[tauri::command]
#[specta::specta]
pub(crate) async fn subdl_download(
    library: State<'_, SharedLibrary>,
    subdl: State<'_, SharedSubdl>,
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
    let client = Arc::clone(&subdl);
    run_blocking("The SubDL download", move || {
        client.download(&url, path.as_deref().map(Path::new))
    })
    .await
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

/// The daily quotas of the SubDL account (D72).
#[tauri::command]
#[specta::specta]
pub(crate) async fn subdl_account(subdl: State<'_, SharedSubdl>) -> Result<SubdlAccount, AppError> {
    let client = Arc::clone(&subdl);
    run_blocking("Reading the SubDL quota", move || client.account()).await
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

/// How long TMDB answers are cached and how fast Muxo asks (D30).
#[tauri::command]
#[specta::specta]
pub(crate) fn tmdb_limits(settings: State<'_, SharedSettings>) -> Result<TmdbLimits, AppError> {
    Ok(lock_settings(&settings).tmdb_limits())
}

#[tauri::command]
#[specta::specta]
pub(crate) fn default_tmdb_limits() -> Result<TmdbLimits, AppError> {
    Ok(TmdbLimits::default())
}

/// Checks and saves the TMDB limits; they apply from the next request and cache read on.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_tmdb_limits(
    settings: State<'_, SharedSettings>,
    tmdb_client: State<'_, SharedTmdb>,
    limits: TmdbLimits,
) -> Result<TmdbLimits, AppError> {
    let settings = &mut lock_settings(&settings);
    let limits = settings.set_tmdb_limits(limits)?;
    apply_tmdb_limits(settings, &tmdb_client);
    Ok(limits)
}

/// How remuxed files are named (D127).
#[tauri::command]
#[specta::specta]
pub(crate) fn file_naming(settings: State<'_, SharedSettings>) -> Result<FileNaming, AppError> {
    Ok(lock_settings(&settings).file_naming().clone())
}

#[tauri::command]
#[specta::specta]
pub(crate) fn default_file_naming() -> Result<FileNaming, AppError> {
    Ok(FileNaming::default())
}

/// Checks and saves Settings › File names; they apply from the next remux on. Titles in a
/// language not looked up yet are asked from TMDB right away (D127).
#[tauri::command]
#[specta::specta]
pub(crate) fn set_file_naming(
    settings: State<'_, SharedSettings>,
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    secrets: State<'_, SharedSecrets>,
    naming: FileNaming,
) -> Result<FileNaming, AppError> {
    let naming = lock_settings(&settings).set_file_naming(&naming)?;
    library::lock(&library).set_file_naming(naming.clone());
    start_tmdb_lookup(&jobs, &library, &secrets);
    Ok(naming)
}

/// The examples of Settings › File names named by `naming` as typed, before it is saved.
#[tauri::command]
#[specta::specta]
pub(crate) fn preview_file_names(naming: FileNaming) -> Result<Vec<FileNamePreview>, AppError> {
    output_name::preview(&naming)
}

/// The name a remux of the listed file `path` would write now, and why (D127). The free name
/// is looked for in the background, the server first (D114).
#[tauri::command]
#[specta::specta]
pub(crate) async fn saved_as(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    settings: State<'_, SharedSettings>,
    path: String,
) -> Result<remux::SavedAs, AppError> {
    let planned = remux::planned_name(&library::lock(&library), &path)?;
    let output_dir = lock_settings(&settings).output_dir().map(Path::to_path_buf);
    run_blocking("Finding the output name", move || {
        let free = output_dir.map(|dir| {
            reach::check_folder(&dir, offline_server_in(&app, &dir))
                .and_then(|()| remux::target_path(&dir, &planned.stem))
        });
        Ok(remux::saved_as(planned, free))
    })
    .await
}
