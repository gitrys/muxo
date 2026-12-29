//! TMDB: its key, lookups and matches, limits; and the file names made with its titles (moved from
//! `lib.rs`, ta06 B3).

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
