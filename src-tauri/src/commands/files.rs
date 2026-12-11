//! File list, exclusions, original language, changes by hand, history, rules, remux and
//! Quick-Edit (moved from `lib.rs`, ta06 B3).

use crate::*;

/// What adding files and folders did.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AddPathsResult {
    pub added: u32,
    pub already_listed: u32,
    /// Folders or paths that could not be searched; the rest was added.
    pub skipped: Vec<SkippedPath>,
    /// Video files left out by the exclusions (D31).
    pub excluded_files: u32,
    /// Folders left out by the exclusions, not searched.
    pub excluded_folders: u32,
    /// The first file taken into the list (new, or back after it was missing), in list order;
    /// the window shows it when nothing is selected (ta_01).
    pub first_added: Option<String>,
}

/// The current file list, for the first render; later changes arrive as `LibraryChanged`.
#[tauri::command]
#[specta::specta]
pub(crate) fn library_snapshot(
    library: State<'_, SharedLibrary>,
) -> Result<LibrarySnapshot, AppError> {
    Ok(library::lock(&library).snapshot())
}

/// Adds files and folders (folders searched in all depths for video files, D17, without what the
/// exclusions name, D31). Returns once the files are listed; the analysis continues in the
/// background and reports each file with `LibraryChanged`. A path whose server is off or does not
/// answer is reported as skipped at once, not searched (ta06 B5).
#[tauri::command]
#[specta::specta]
pub(crate) async fn add_paths(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    settings: State<'_, SharedSettings>,
    jobs: State<'_, Jobs>,
    secrets: State<'_, SharedSecrets>,
    paths: Vec<String>,
) -> Result<AddPathsResult, AppError> {
    let library = Arc::clone(&library);
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    let exclusions = lock_settings(&settings).exclusions().clone();

    let asking = app.clone();
    let found = run_blocking("Searching the folders", move || {
        Ok(scan::collect_reachable_video_files(
            &paths,
            &exclusions,
            |path| reach::check_host(path, offline_server_in(&asking, path)),
        ))
    })
    .await?;

    let added = library::lock(&library).add_pending(found.files);
    send_library(&app);
    let result = AddPathsResult {
        added: count(added.added),
        already_listed: count(added.already_listed),
        skipped: found.skipped,
        excluded_files: count(found.excluded_files),
        excluded_folders: count(found.excluded_folders),
        first_added: added
            .to_analyze
            .first()
            .map(|path| path.to_string_lossy().into_owned()),
    };
    start_analysis(&app, &jobs, Arc::clone(&library), added.to_analyze);
    start_tmdb_lookup(&jobs, &library, &secrets);
    Ok(result)
}

/// What the folder search leaves out (D31).
#[tauri::command]
#[specta::specta]
pub(crate) fn exclusions(settings: State<'_, SharedSettings>) -> Result<Exclusions, AppError> {
    Ok(lock_settings(&settings).exclusions().clone())
}

#[tauri::command]
#[specta::specta]
pub(crate) fn default_exclusions() -> Result<Exclusions, AppError> {
    Ok(Exclusions::default())
}

/// Checks and saves the exclusions; returns them as kept (trimmed, without repeats). Files
/// already in the list stay.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_exclusions(
    settings: State<'_, SharedSettings>,
    exclusions: Exclusions,
) -> Result<Exclusions, AppError> {
    lock_settings(&settings).set_exclusions(&exclusions)
}

/// The width of the file list beside the track table (D206).
#[tauri::command]
#[specta::specta]
pub(crate) fn file_list_width(settings: State<'_, SharedSettings>) -> Result<u16, AppError> {
    Ok(lock_settings(&settings).file_list_width())
}

/// Keeps the width of the file list, inside its limits; the width as saved comes back.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_file_list_width(
    settings: State<'_, SharedSettings>,
    width: u16,
) -> Result<u16, AppError> {
    lock_settings(&settings).set_file_list_width(width)
}

/// Every channel count and codec seen in analysed files, with the number of files (D46).
#[tauri::command]
#[specta::specta]
pub(crate) fn seen_track_values(
    library: State<'_, SharedLibrary>,
) -> Result<Vec<SeenValue>, AppError> {
    library::lock(&library).seen_values()
}

/// Forgets the values seen; later analyses fill the list again.
#[tauri::command]
#[specta::specta]
pub(crate) fn forget_seen_track_values(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
) -> Result<(), AppError> {
    library::lock(&library).forget_seen_values()?;
    send_library(&app);
    Ok(())
}

/// The user saw the notice of new channel counts and subtitle codecs without a name.
#[tauri::command]
#[specta::specta]
pub(crate) fn dismiss_new_unnamed(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
) -> Result<(), AppError> {
    library::lock(&library).dismiss_new_unnamed();
    send_library(&app);
    Ok(())
}

/// Opens the folder of Muxo's working copies of the subtitles added to the listed file `path`
/// (D34, D96), or of the subtitle without a video whose file is `path` (D116), in the file
/// manager; refused while it has none.
#[tauri::command]
#[specta::specta]
pub(crate) fn open_working_folder(
    library: State<'_, SharedLibrary>,
    subtitles: State<'_, Subtitles>,
    path: String,
) -> Result<(), AppError> {
    let store = subtitles.0.as_ref().ok_or_else(|| {
        AppError::InvalidState(
            "There are no working copies: the data folder is not available.".to_owned(),
        )
    })?;
    let (name, root) = {
        let library = library::lock(&library);
        match (library.file(&path), library.loose(&path)) {
            (Some(file), _) => (file.name.clone(), store.root().to_path_buf()),
            // A subtitle without a video has its copy in a folder of its own (D116).
            (None, Some(loose)) => (
                loose
                    .subtitle
                    .track
                    .external
                    .as_ref()
                    .map_or_else(|| path.clone(), |e| e.file_name.clone()),
                store.loose_root(),
            ),
            (None, None) => {
                return Err(AppError::InvalidState(format!(
                    "{path} is not in the file list."
                )));
            }
        }
    };
    let folder = external::folder_for(&root, Path::new(&path));
    if !folder.is_dir() {
        return Err(AppError::InvalidState(format!(
            "No subtitle is added to {name}, so there is no working folder yet."
        )));
    }
    platform::open_folder(&folder)
}

/// Removes files from the list (not from the disk). Returns how many were listed.
#[tauri::command]
#[specta::specta]
pub(crate) fn remove_files(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    subtitles: State<'_, Subtitles>,
    paths: Vec<String>,
) -> Result<u32, AppError> {
    let removed = library::lock(&library).remove(&paths);
    // The copies of their added subtitles go with them (D34); the user's files stay.
    if let Some(store) = &subtitles.0 {
        for path in &paths {
            external::remove_folder(store.root(), Path::new(path));
        }
    }
    // So does the audio a sync cut out of them (D122).
    if let Ok(data_dir) = platform::data_dir() {
        let audio = sync::audio_cache_dir(&data_dir.join("temp"));
        for path in &paths {
            sync::forget_audio(&audio, Path::new(path));
        }
    }
    send_library(&app);
    Ok(count(removed))
}

/// Analyses listed files again, e.g. when a result looks wrong. Files waiting for an analysis are
/// skipped. Returns how many files are analysed again; the results arrive with `LibraryChanged`.
#[tauri::command]
#[specta::specta]
pub(crate) async fn reanalyze_files(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    paths: Vec<String>,
) -> Result<u32, AppError> {
    for path in &paths {
        jobs.ensure_not_remuxing(path)?;
    }
    let library = Arc::clone(&library);
    // Whether the files still exist is asked in the background and without the list held (D114).
    let shared = Arc::clone(&library);
    let app_for_check = app.clone();
    let to_analyze = run_blocking("Analysing files again", move || {
        library::reset_unlocked(
            &shared,
            |list| list.reanalyze_candidates(&paths),
            |path| offline_server_in(&app_for_check, path),
            // A remux may have started while the disk was asked.
            |path| not_remuxing(&app_for_check, path),
        )
    })
    .await?;
    send_library(&app);
    let queued = count(to_analyze.len());
    start_analysis(&app, &jobs, library, to_analyze);
    Ok(queued)
}

/// Sets the original language of listed files by hand (`null`: automatic again) and makes their
/// proposals again. Returns how many of `paths` are listed. Refused while one of them waits for
/// or is in a remux (D27): the remux writes the proposal it read at its start.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_original_language(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    paths: Vec<String>,
    language: Option<String>,
) -> Result<u32, AppError> {
    let language = language
        .as_deref()
        .map(LanguageTag::from_input)
        .transpose()?;
    let listed = library::lock(&library).set_original_language(&paths, language)?;
    send_library(&app);
    Ok(count(listed))
}

/// Sets the original language of a whole series by hand (`null`: automatic again); it also
/// applies to episodes added later. Returns how many listed files belong to the series. Refused
/// while an episode waits for or is in a remux (D27), like [`set_original_language`].
#[tauri::command]
#[specta::specta]
pub(crate) fn set_series_original_language(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    series_key: String,
    language: Option<String>,
) -> Result<u32, AppError> {
    let language = language
        .as_deref()
        .map(LanguageTag::from_input)
        .transpose()?;
    let episodes = {
        let mut guard = library::lock(&library);
        // The key comes from the frontend: only series of listed files.
        if !guard.has_series(&series_key) {
            return Err(AppError::InvalidState(format!(
                "No listed file belongs to the series \"{series_key}\"."
            )));
        }
        guard.set_series_language(&series_key, language)?
    };
    send_library(&app);
    Ok(count(episodes))
}

/// Applies one change of the user to a track of a listed, analysed file (`value: null` returns it
/// to the proposal); the new proposal arrives with `LibraryChanged`.
#[tauri::command]
#[specta::specta]
pub(crate) fn edit_track(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    path: String,
    track_id: u32,
    change: TrackChange,
) -> Result<(), AppError> {
    library::lock(&library).edit_track(&path, track_id, change)?;
    send_library(&app);
    Ok(())
}

/// Moves a kept track one place up or down among the kept tracks of its kind; at the edge nothing
/// happens. The new proposal arrives with `LibraryChanged`.
#[tauri::command]
#[specta::specta]
pub(crate) fn move_track(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    path: String,
    track_id: u32,
    direction: MoveDirection,
) -> Result<(), AppError> {
    library::lock(&library).move_track(&path, track_id, direction)?;
    send_library(&app);
    Ok(())
}

/// The folder remuxed files go to; `null` until the user chooses one (D27).
#[tauri::command]
#[specta::specta]
pub(crate) fn output_dir(settings: State<'_, SharedSettings>) -> Result<Option<String>, AppError> {
    Ok(lock_settings(&settings)
        .output_dir()
        .map(|d| d.to_string_lossy().into_owned()))
}

/// Sets the output folder: an absolute path to an existing folder. Returns it as saved.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_output_dir(
    settings: State<'_, SharedSettings>,
    path: String,
) -> Result<String, AppError> {
    let dir = lock_settings(&settings).set_output_dir(&path)?;
    Ok(dir.to_string_lossy().into_owned())
}

/// Queues a Quick-Edit job per file (Flow 4, D28): mkvpropedit writes the proposal into the file
/// itself. Files it cannot do are skipped with the reason.
#[tauri::command]
#[specta::specta]
pub(crate) fn quick_edit_files(
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    paths: Vec<String>,
) -> Result<RemuxStarted, AppError> {
    let jobs = jobs.manager()?;
    let guard = library::lock(&library);
    quick_edit::enqueue_quick_edit(jobs, &guard, &paths)
}

/// Queues a remux job per file (Flow 3): the given files, or with `null` all analysed files that
/// are not remuxed and not already in a remux. Needs an output folder that can be reached: it is
/// checked in the background first, the server first (D112), so a batch to a server that is off
/// does not start at all (D161).
#[tauri::command]
#[specta::specta]
pub(crate) async fn remux_files(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    settings: State<'_, SharedSettings>,
    paths: Option<Vec<String>>,
) -> Result<RemuxStarted, AppError> {
    let output_dir = lock_settings(&settings)
        .output_dir()
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            AppError::InvalidState(
                "Choose an output folder first: remuxed files are written there.".to_owned(),
            )
        })?;
    let dir = output_dir.clone();
    run_blocking("Checking the output folder", move || {
        reach::check_folder(&dir, offline_server_in(&app, &dir))
    })
    .await?;
    let jobs = jobs.manager()?;
    let guard = library::lock(&library);
    let paths = match paths {
        Some(paths) => paths,
        None => remux::ready_to_remux(jobs, &guard)?,
    };
    remux::enqueue_remux(jobs, &guard, &output_dir, &paths)
}

/// The mkvmerge call a remux of `path` would run now (dry run, D90): shown and copied, never
/// run. The same checks as the remux itself; without an output folder the same message.
#[tauri::command]
#[specta::specta]
pub(crate) async fn remux_command(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    settings: State<'_, SharedSettings>,
    tools: State<'_, SharedTools>,
    path: String,
) -> Result<remux::RemuxCommand, AppError> {
    let output_dir = lock_settings(&settings)
        .output_dir()
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            AppError::InvalidState(
                "Choose an output folder first: remuxed files are written there.".to_owned(),
            )
        })?;
    // The list only for the input; looking for a free name goes to the disk without its lock.
    let (tracks, proposal, planned) = {
        let guard = library::lock(&library);
        let (_, tracks, proposal) = remux::remux_input(&guard, &path)?;
        (tracks, proposal, remux::planned_name(&guard, &path)?)
    };
    let mkvmerge = tools.find(&mkvmerge::TOOL)?;
    // The output folder and the free name are asked in the background, the server first (D114).
    run_blocking("Making the mkvmerge command", move || {
        reach::check_folder(&output_dir, offline_server_in(&app, &output_dir))?;
        remux::command(
            &mkvmerge,
            Path::new(&path),
            &tracks,
            &proposal,
            &output_dir,
            &planned.stem,
        )
    })
    .await
}

/// The rules proposals are made with (D26).
#[tauri::command]
#[specta::specta]
pub(crate) fn rules(library: State<'_, SharedLibrary>) -> Result<RuleSet, AppError> {
    Ok(library::lock(&library).rules().clone())
}

/// Checks and saves the rules from the editor and makes every proposal again; the user's changes
/// to files stay. Returns the rules as saved (codes in canonical form).
#[tauri::command]
#[specta::specta]
pub(crate) fn set_rules(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    rules: RuleSet,
) -> Result<RuleSet, AppError> {
    let saved = {
        let mut guard = library::lock(&library);
        guard.set_rules(rules)?;
        guard.rules().clone()
    };
    send_library(&app);
    Ok(saved)
}

/// Every language with a two-letter code and its English name, by name (D48).
#[tauri::command]
#[specta::specta]
pub(crate) fn all_languages() -> Result<Vec<LanguageName>, AppError> {
    Ok(language::all_languages())
}

/// The default rules, for the editor to show and reset single parts to.
#[tauri::command]
#[specta::specta]
pub(crate) fn default_rules() -> Result<RuleSet, AppError> {
    Ok(RuleSet::default())
}

/// The kind a subtitle with this title gets from `keywords` (the editor's draft), with the reason:
/// the test field of the rule editor. Only the title counts (no flags, cues or changes).
#[tauri::command]
#[specta::specta]
pub(crate) fn explain_subtitle_title(
    title: String,
    keywords: Keywords,
) -> Result<TitleKind, AppError> {
    Ok(proposal::explain_subtitle_title(&title, &keywords))
}

/// The names `naming` (the editor's draft) gives the tracks of an example file: the preview
/// of the rule editor, made like every proposal. `{format}` takes the saved subtitle formats
/// (D130): they are set on another page.
#[tauri::command]
#[specta::specta]
pub(crate) fn preview_track_names(
    library: State<'_, SharedLibrary>,
    naming: Naming,
) -> Result<Vec<NamePreview>, AppError> {
    let formats = library::lock(&library).rules().subtitle_duplicates.clone();
    Ok(proposal::preview_track_names(&naming, &formats))
}

/// The language codes with a region or script of the analysed files in the list, with the name
/// the drafted `naming` gives each (D179): "In your files" of the rule editor.
#[tauri::command]
#[specta::specta]
pub(crate) fn preview_language_names(
    library: State<'_, SharedLibrary>,
    naming: Naming,
) -> Result<Vec<LanguageNamePreview>, AppError> {
    Ok(library::lock(&library).language_name_preview(&naming))
}

/// Goes back to the default rules.
#[tauri::command]
#[specta::specta]
pub(crate) fn reset_rules(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
) -> Result<RuleSet, AppError> {
    let saved = {
        let mut guard = library::lock(&library);
        guard.reset_rules()?;
        guard.rules().clone()
    };
    send_library(&app);
    Ok(saved)
}

/// Drops the user's changes to one track (`trackId`) or to the whole file (`null`).
#[tauri::command]
#[specta::specta]
pub(crate) fn revert_edits(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    path: String,
    track_id: Option<u32>,
) -> Result<(), AppError> {
    library::lock(&library).revert_edits(&path, track_id)?;
    send_library(&app);
    Ok(())
}

/// Every other listed file and whether it has the same tracks as `path`, so the user's changes
/// to `path` can be applied there (D62).
#[tauri::command]
#[specta::specta]
pub(crate) fn same_tracks(
    library: State<'_, SharedLibrary>,
    path: String,
) -> Result<Vec<LayoutCheck>, AppError> {
    library::lock(&library).same_tracks(&path)
}

/// Applies the user's changes to `source` to the `targets` with the same tracks (D62); they
/// replace the changes made there. A target in a remux is left out, like every other that no
/// longer fits; the new proposals arrive with `LibraryChanged`.
#[tauri::command]
#[specta::specta]
pub(crate) fn apply_edits(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    source: String,
    targets: Vec<String>,
) -> Result<EditsApplied, AppError> {
    let outcome = library::lock(&library).apply_edits(&source, &targets)?;
    if outcome.applied > 0 {
        send_library(&app);
    }
    Ok(outcome)
}

/// Applies several changes of the user to tracks of several listed files as one step of the
/// history (D128): the bulk editor of a season or series. Files in a remux and files without the
/// track or not analysed are left out with the reason; the new proposals arrive with
/// `LibraryChanged`.
#[tauri::command]
#[specta::specta]
pub(crate) fn edit_tracks(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    edits: Vec<TrackEdit>,
) -> Result<EditsApplied, AppError> {
    let outcome = library::lock(&library).edit_tracks(&edits)?;
    if outcome.applied > 0 {
        send_library(&app);
    }
    Ok(outcome)
}

/// Drops the user's changes to each of `paths` as one step of the history (D63), e.g. from the
/// file list's menu. Files in a remux are left out with the reason.
#[tauri::command]
#[specta::specta]
pub(crate) fn revert_all_edits(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    paths: Vec<String>,
) -> Result<EditsApplied, AppError> {
    let outcome = library::lock(&library).revert_all_edits(&paths)?;
    if outcome.applied > 0 {
        send_library(&app);
    }
    Ok(outcome)
}

/// Takes the user's last change back (D63), across all files; refused while one of its files is
/// in a remux. The new proposals arrive with `LibraryChanged`.
#[tauri::command]
#[specta::specta]
pub(crate) fn undo_change(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
) -> Result<HistoryStepped, AppError> {
    step_history(&app, &library, Direction::Undo)
}

/// Makes the change taken back last again (D63); refused while one of its files is in a remux.
#[tauri::command]
#[specta::specta]
pub(crate) fn redo_change(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
) -> Result<HistoryStepped, AppError> {
    step_history(&app, &library, Direction::Redo)
}

pub(crate) fn step_history(
    app: &AppHandle,
    library: &SharedLibrary,
    direction: Direction,
) -> Result<HistoryStepped, AppError> {
    let stepped = library::lock(library).step_history(direction)?;
    send_library(app);
    Ok(stepped)
}

/// Shows the remuxed file of the listed file `path` in the file manager. The output path comes
/// from the backend's record, not from the frontend.
#[tauri::command]
#[specta::specta]
pub(crate) async fn reveal_remuxed(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    path: String,
) -> Result<(), AppError> {
    let output = library::lock(&library)
        .file(&path)
        .and_then(|f| f.remuxed.as_ref())
        .map(|r| r.output.clone())
        .ok_or_else(|| AppError::InvalidState(format!("{path} has not been remuxed.")))?;
    reveal_checked(app, PathBuf::from(output)).await
}

/// Opens the output folder in the file manager. Its path comes from the saved settings, not from
/// the frontend. The folder is checked in the background with a time limit, and refused at once
/// when its server is off (D112): asked on the main thread, a server that is off froze the window.
#[tauri::command]
#[specta::specta]
pub(crate) async fn open_output_dir(
    settings: State<'_, SharedSettings>,
    monitor: State<'_, Monitor>,
) -> Result<(), AppError> {
    let dir = saved_output_dir(&settings)?;
    let offline = offline_server_for(&monitor, &dir);
    run_blocking("Opening the output folder", move || {
        reach::check_folder(&dir, offline)?;
        platform::open_folder(&dir)
    })
    .await
}

/// Whether the computer that holds the output folder answers (D112), so the folder dialog does
/// not start there when it does not: Windows would try to open it first. True without an output
/// folder and for a local one; the folder itself is not asked.
#[tauri::command]
#[specta::specta]
pub(crate) async fn output_dir_reachable(
    settings: State<'_, SharedSettings>,
    monitor: State<'_, Monitor>,
) -> Result<bool, AppError> {
    let Some(dir) = lock_settings(&settings).output_dir().map(Path::to_path_buf) else {
        return Ok(true);
    };
    let offline = offline_server_for(&monitor, &dir);
    run_blocking("Checking the output folder", move || {
        Ok(reach::check_host(&dir, offline).is_ok())
    })
    .await
}

/// Whether the taskbar asks for attention when the jobs end in the background (D210).
#[tauri::command]
#[specta::specta]
pub(crate) fn finish_attention(settings: State<'_, SharedSettings>) -> Result<bool, AppError> {
    Ok(lock_settings(&settings).finish_attention())
}

/// Switches it; the value as saved comes back.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_finish_attention(
    settings: State<'_, SharedSettings>,
    on: bool,
) -> Result<bool, AppError> {
    lock_settings(&settings).set_finish_attention(on)
}
