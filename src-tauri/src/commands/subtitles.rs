//! Subtitles: adding and removing them, subtitles without a video, retime, cues and HI, export,
//! sync, processing and matching (moved from `lib.rs`, ta06 B3).

use crate::*;

/// What adding subtitle files did (D34).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AddSubtitlesResult {
    pub added: u32,
    /// Files that were not added, with the reason.
    pub failed: Vec<SkippedPath>,
}

/// Adds subtitle files to the listed file `path` (D34): each is copied into the data folder and
/// read; its track joins the proposal. Not while the file waits for or is in a remux.
#[tauri::command]
#[specta::specta]
pub(crate) async fn add_subtitles(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    tools: State<'_, SharedTools>,
    subtitles: State<'_, Subtitles>,
    path: String,
    files: Vec<String>,
) -> Result<AddSubtitlesResult, AppError> {
    jobs.ensure_not_remuxing(&path)?;
    let store = subtitles.0.clone().ok_or_else(|| {
        AppError::InvalidState(
            "Subtitles cannot be added: the data folder is not available.".to_owned(),
        )
    })?;
    let (known, next) = library::lock(&library).externals_of(&path)?;
    let mkvmerge = tools.find(&mkvmerge::TOOL)?;
    let video = PathBuf::from(&path);
    let originals: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
    let locator = Arc::clone(&tools);
    let imported = tauri::async_runtime::spawn_blocking(move || {
        // A subtitle inside a RAR or 7z archive is read with 7-Zip (D61).
        let seven_zip = locator.seven_zip().map(|(path, _)| path);
        external::import_all(
            &mkvmerge,
            store.root(),
            &video,
            &originals,
            &known,
            next,
            seven_zip.as_deref(),
        )
    })
    .await
    .map_err(|e| AppError::Internal(format!("Adding the subtitles failed: {e}.")))?;
    let skipped = |path: &PathBuf, reason: String| SkippedPath {
        path: path.to_string_lossy().into_owned(),
        reason,
    };
    let mut failed: Vec<SkippedPath> = imported
        .known
        .iter()
        .map(|path| skipped(path, "added already".to_owned()))
        .chain(
            imported
                .failed
                .iter()
                .map(|(path, e)| skipped(path, e.to_string())),
        )
        .collect();
    let read = imported.added.len();
    // Added meanwhile from elsewhere (D34 addendum): the copy goes again.
    let known = library::lock(&library).add_external(&path, imported.added)?;
    for subtitle in &known {
        external::remove_copy(subtitle);
        failed.push(skipped(
            &PathBuf::from(&subtitle.original),
            "added already".to_owned(),
        ));
    }
    send_library(&app);
    Ok(AddSubtitlesResult {
        added: count(read - known.len()),
        failed,
    })
}

/// Takes the added subtitle `track_id` from the listed file `path` and deletes Muxo's copy; the
/// user's file stays.
#[tauri::command]
#[specta::specta]
pub(crate) fn remove_subtitle(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    path: String,
    track_id: u32,
) -> Result<(), AppError> {
    jobs.ensure_not_remuxing(&path)?;
    // A sync or HI removal still running would write the copy of a subtitle added again (DS B5).
    ensure_no_subtitle_job(&jobs, &path, track_id)?;
    let removed = library::lock(&library).remove_external(&path, track_id)?;
    external::remove_copy(&removed);
    send_library(&app);
    Ok(())
}

/// Adds subtitle files to the Subtitles tab without a video (D116): each is copied into
/// `loose-subtitles/` in the data folder and read like an added subtitle; only the HI removal
/// works on it, and its result is saved next to the file. SRT only (the HI removal reads only
/// SRT); a file in the list already is left alone.
#[tauri::command]
#[specta::specta]
pub(crate) async fn add_loose_subtitles(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    tools: State<'_, SharedTools>,
    subtitles: State<'_, Subtitles>,
    files: Vec<String>,
) -> Result<AddSubtitlesResult, AppError> {
    let store = subtitles.0.clone().ok_or_else(|| {
        AppError::InvalidState(
            "Subtitles cannot be added: the data folder is not available.".to_owned(),
        )
    })?;
    let known: Vec<String> = library::lock(&library)
        .loose_paths()
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let mkvmerge = tools.find(&mkvmerge::TOOL)?;
    let locator = Arc::clone(&tools);
    let (added, mut failed) = tauri::async_runtime::spawn_blocking(move || {
        // A subtitle inside a RAR or 7z archive is read with 7-Zip (D61).
        let seven_zip = locator.seven_zip().map(|(path, _)| path);
        external::import_loose(
            &mkvmerge,
            &store.loose_root(),
            files,
            &known,
            seven_zip.as_deref(),
        )
    })
    .await
    .map_err(|e| AppError::Internal(format!("Adding the subtitles failed: {e}.")))?;
    let taken = library::lock(&library).add_loose(added.clone());
    // Added meanwhile by another call: its copy was made twice, this one goes.
    for subtitle in added
        .iter()
        .filter(|a| !taken.iter().any(|t| t.original == a.original))
    {
        external::remove_copy(subtitle);
        failed.push(SkippedPath {
            path: subtitle.original.clone(),
            reason: "in the list already".to_owned(),
        });
    }
    send_library(&app);
    Ok(AddSubtitlesResult {
        added: count(taken.len()),
        failed,
    })
}

/// Takes the subtitle without a video whose file is `path` from the Subtitles tab (D116) and
/// deletes Muxo's copy; the user's file and a result saved next to it stay. Not while it is
/// being processed.
#[tauri::command]
#[specta::specta]
pub(crate) fn remove_loose_subtitle(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    path: String,
) -> Result<(), AppError> {
    ensure_no_subtitle_job(&jobs, &path, library::LOOSE_ID)?;
    let removed = library::lock(&library).remove_loose(&path)?;
    external::remove_copy(&removed);
    send_library(&app);
    Ok(())
}

/// Shows the file the processing saved for the subtitle without a video whose file is `path`
/// (D116) in the file manager. The path comes from the backend's record, not the window.
#[tauri::command]
#[specta::specta]
pub(crate) async fn reveal_loose_saved(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    path: String,
) -> Result<(), AppError> {
    let saved = library::lock(&library)
        .loose(&path)
        .and_then(|l| l.saved_to.clone())
        .ok_or_else(|| AppError::InvalidState("Nothing was saved for it yet.".to_owned()))?;
    reveal_checked(app, PathBuf::from(saved)).await
}

/// Refuses a change to the added subtitle `track_id` of `path` while a sync or processing of it
/// waits or runs (D103, D104): it would write the same copy.
/// Without a job system nothing runs, so nothing is locked.
pub(crate) fn ensure_no_subtitle_job(
    jobs: &Jobs,
    path: &str,
    track_id: u32,
) -> Result<(), AppError> {
    match jobs.manager() {
        Ok(manager) => subtitle_process::ensure_no_subtitle_job(manager, path, track_id),
        Err(_) => Ok(()),
    }
}

/// The analysed tracks of the listed file `path`, and the copy and character set of its added
/// SRT subtitle `track_id`: what a sync by hand works on (D104), or why it cannot.
pub(crate) fn movable_subtitle(
    library: &SharedLibrary,
    path: &str,
    track_id: u32,
) -> Result<(Vec<muxo_core::mkvmerge::Track>, PathBuf, Option<String>), AppError> {
    let library = library::lock(library);
    let file = library
        .file(path)
        .ok_or_else(|| AppError::InvalidState(format!("{path} is not in the file list.")))?;
    let library::FileStatus::Ready { tracks, .. } = &file.status else {
        return Err(AppError::InvalidState(format!(
            "{} is not analysed yet.",
            file.name
        )));
    };
    let track = tracks
        .iter()
        .find(|t| t.id == track_id)
        .ok_or_else(|| AppError::InvalidState(format!("The file has no track {track_id}.")))?;
    if let Some(reason) = subtitle_process::process_blocked(track) {
        return Err(AppError::InvalidState(reason));
    }
    let external = track
        .external
        .as_ref()
        .ok_or_else(|| AppError::Internal("The added subtitle has no copy.".to_owned()))?;
    Ok((
        tracks.clone(),
        PathBuf::from(&external.path),
        external.charset.clone(),
    ))
}

/// Moves the cues of the added SRT subtitle `trackId` of the listed file `path` by hand (D104)
/// and writes Muxo's copy; "Restore original" undoes it (D103). Returns how many cues it has. Not
/// while the file is in a remux or a sync or processing of the subtitle waits or runs.
#[tauri::command]
#[specta::specta]
pub(crate) async fn retime_subtitle(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    path: String,
    track_id: u32,
    retime: retime::Retime,
) -> Result<u32, AppError> {
    jobs.ensure_not_remuxing(&path)?;
    ensure_no_subtitle_job(&jobs, &path, track_id)?;
    let (_, copy, charset) = movable_subtitle(&library, &path, track_id)?;
    let cues = tauri::async_runtime::spawn_blocking(move || {
        retime::retime_copy(&copy, charset.as_deref(), retime)
    })
    .await
    .map_err(|e| AppError::Internal(format!("Moving the cues failed: {e}.")))??;
    library::lock(&library).external_synced(&path, track_id, cues)?;
    send_library(&app);
    Ok(u32::try_from(cues).unwrap_or(u32::MAX))
}

/// What moving the cues as `retime` says does (D105): the stretch and the frame rates it matches,
/// or why the two scenes make no line. Reads nothing.
#[tauri::command]
#[specta::specta]
pub(crate) fn retime_check(retime: retime::Retime) -> Result<retime::RetimeCheck, AppError> {
    retime::check(retime)
}

/// Puts the added subtitle `track_id` of the listed file `path` (or the subtitle without a video
/// whose file is `path`, D116) back as it was added (D103):
/// after HI removal or a sync that did not fit. Not while the file is in a remux or a sync or
/// processing of this subtitle waits or runs.
#[tauri::command]
#[specta::specta]
pub(crate) async fn restore_subtitle(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    tools: State<'_, SharedTools>,
    path: String,
    track_id: u32,
) -> Result<(), AppError> {
    jobs.ensure_not_remuxing(&path)?;
    ensure_no_subtitle_job(&jobs, &path, track_id)?;
    // An added subtitle, or one without a video (D116).
    let subtitle = library::lock(&library).subtitle_of(&path, track_id)?;
    let locator = Arc::clone(&tools);
    let restored = tauri::async_runtime::spawn_blocking(move || {
        // A subtitle added from a RAR or 7z archive is read with 7-Zip (D61).
        let seven_zip = locator.seven_zip().map(|(path, _)| path);
        external::restore(&subtitle, seven_zip.as_deref())
    })
    .await
    .map_err(|e| AppError::Internal(format!("Restoring the subtitle failed: {e}.")))??;
    library::lock(&library).external_restored(&path, track_id, restored)?;
    send_library(&app);
    Ok(())
}

/// Whether subtitle files next to a video come with it (D34).
#[tauri::command]
#[specta::specta]
pub(crate) fn sidecar_subtitles(settings: State<'_, SharedSettings>) -> Result<bool, AppError> {
    Ok(lock_settings(&settings).sidecar_subtitles())
}

/// Switches it; applies from the next analysis on, files already listed keep what they have.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_sidecar_subtitles(
    settings: State<'_, SharedSettings>,
    subtitles: State<'_, Subtitles>,
    on: bool,
) -> Result<bool, AppError> {
    let settings = &mut lock_settings(&settings);
    let on = settings.set_sidecar_subtitles(on)?;
    if let Some(store) = &subtitles.0 {
        apply_sidecar_subtitles(settings, store);
    }
    Ok(on)
}

/// The tools panel of the Subtitles tab: open or not, and its tab (D93).
#[tauri::command]
#[specta::specta]
pub(crate) fn subtitle_tools(
    settings: State<'_, SharedSettings>,
) -> Result<settings::SubtitleTools, AppError> {
    Ok(lock_settings(&settings).subtitle_tools())
}

/// Opens, closes or switches the tools panel; kept for the next start.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_subtitle_tools(
    settings: State<'_, SharedSettings>,
    tools: settings::SubtitleTools,
) -> Result<settings::SubtitleTools, AppError> {
    lock_settings(&settings).set_subtitle_tools(tools)
}

/// How many of the main HI rules `rules` has on (the chip in the Subtitles tab, D93).
#[tauri::command]
#[specta::specta]
pub(crate) fn hi_rule_count(rules: HiRules) -> Result<hi::HiRuleCount, AppError> {
    Ok(rules.rule_count())
}

/// Which "Speech from" of the Audio sync tab is open (D145).
#[tauri::command]
#[specta::specta]
pub(crate) fn speech_from_open(
    settings: State<'_, SharedSettings>,
) -> Result<SpeechFromOpen, AppError> {
    Ok(lock_settings(&settings).speech_from_open())
}

/// Opens or folds in "Speech from" of the Audio sync tab; kept for the next start.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_speech_from_open(
    settings: State<'_, SharedSettings>,
    open: SpeechFromOpen,
) -> Result<SpeechFromOpen, AppError> {
    lock_settings(&settings).set_speech_from_open(open)
}

/// Muxo's copy of the added subtitle `track_id` of the listed file `path`, or of the subtitle
/// without a video whose file is `path` (D116), and its character set.
pub(crate) fn added_copy(
    library: &SharedLibrary,
    path: &str,
    track_id: u32,
) -> Result<(PathBuf, Option<String>), AppError> {
    library::lock(library).subtitle_copy(path, track_id)
}

/// The cues of the added subtitle `trackId` of `path`, for the cue list (D75).
#[tauri::command]
#[specta::specta]
pub(crate) async fn subtitle_cues(
    library: State<'_, SharedLibrary>,
    path: String,
    track_id: u32,
) -> Result<Vec<cues::CueRow>, AppError> {
    let (copy, charset) = added_copy(&library, &path, track_id)?;
    run_blocking("Reading the cues", move || {
        Ok(cues::cue_rows(&cues::read_copy(&copy, charset.as_deref())?))
    })
    .await
}

/// What the HI removal with the current rules would change in the added subtitle `trackId` of
/// `path` (D75).
#[tauri::command]
#[specta::specta]
pub(crate) async fn hi_preview_of(
    library: State<'_, SharedLibrary>,
    settings: State<'_, SharedSettings>,
    path: String,
    track_id: u32,
) -> Result<cues::HiPreview, AppError> {
    let (copy, charset) = added_copy(&library, &path, track_id)?;
    let rules = lock_settings(&settings).hi_rules().clone();
    run_blocking("Previewing the HI removal", move || {
        Ok(cues::hi_preview(
            &cues::read_copy(&copy, charset.as_deref())?,
            &rules,
        ))
    })
    .await
}

/// Previews of moved cues for mpv (D104), below the temp folder.
pub(crate) const SUBTITLE_PREVIEWS: &str = "subtitle-preview";

/// Where cues read out of files are kept; `None` without a data folder.
pub(crate) struct CueCache(pub(crate) Option<PathBuf>);

/// The cues of a subtitle track for "View cues…" (D97): there, or being read by a job.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum TrackCues {
    Ready {
        cues: Vec<cues::CueRow>,
    },
    /// A track of the file is read out by job `job` (the whole file); ask again once it ended.
    Reading {
        job: u32,
    },
}

/// The cues of subtitle track `trackId` of the listed file `path` (D97): an added subtitle from
/// Muxo's copy at once; a track of the file from the cache, or else read out by a job, which this
/// starts unless one runs already. Refused with the reason for a track that has no cues to show.
#[tauri::command]
#[specta::specta]
pub(crate) async fn read_track_cues(
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    cache: State<'_, CueCache>,
    path: String,
    track_id: u32,
) -> Result<TrackCues, AppError> {
    let (name, external) = {
        let library = library::lock(&library);
        let file = library
            .file(&path)
            .ok_or_else(|| AppError::InvalidState(format!("{path} is not in the file list.")))?;
        let library::FileStatus::Ready { tracks, .. } = &file.status else {
            return Err(AppError::InvalidState(format!(
                "{} is not analysed yet.",
                file.name
            )));
        };
        if let Some(reason) = track_cues::cues_blocked(tracks, track_id) {
            return Err(AppError::InvalidInput(reason));
        }
        let external = tracks
            .iter()
            .find(|t| t.id == track_id)
            .and_then(|t| t.external.clone());
        (file.name.clone(), external)
    };
    if let Some(external) = external {
        let (copy, charset) = (PathBuf::from(&external.path), external.charset);
        return run_blocking("Reading the cues", move || {
            let rows = cues::cue_rows(&cues::read_copy(&copy, charset.as_deref())?);
            Ok(TrackCues::Ready { cues: rows })
        })
        .await;
    }
    let dir = cache.0.clone().ok_or_else(|| {
        AppError::InvalidState(
            "Cues of the file cannot be read: the data folder is not available.".to_owned(),
        )
    })?;
    let video = PathBuf::from(&path);
    if let Some(rows) = run_blocking("Reading the cues", {
        let (dir, video) = (dir.clone(), video.clone());
        move || track_cues::cached(&dir, &video, track_id)
    })
    .await?
    {
        return Ok(TrackCues::Ready { cues: rows });
    }
    let manager = jobs.manager()?;
    if let Some(job) = manager.find_active_on_track(&[track_cues::JOB_KIND], &path, track_id)? {
        return Ok(TrackCues::Reading { job });
    }
    let job = manager.enqueue_for_track(
        track_cues::JOB_KIND,
        &format!("Read the cues of subtitle track {track_id} of {name}"),
        Some(&path),
        Some(track_id),
        &track_cues::CuesParams {
            path: path.clone(),
            track_id,
        },
    )?;
    Ok(TrackCues::Reading { job })
}

/// An added subtitle: the listed file and the track.
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TrackRef {
    path: String,
    track_id: u32,
}

/// For each added subtitle, how many cues the HI removal with the current rules would change;
/// null when it cannot be told (no SRT, copy missing). For the mark at the preview button (D75).
#[tauri::command]
#[specta::specta]
pub(crate) async fn hi_change_counts(
    library: State<'_, SharedLibrary>,
    settings: State<'_, SharedSettings>,
    items: Vec<TrackRef>,
) -> Result<Vec<Option<u32>>, AppError> {
    let copies: Vec<Option<(PathBuf, Option<String>)>> = items
        .iter()
        .map(|item| added_copy(&library, &item.path, item.track_id).ok())
        .collect();
    let rules = lock_settings(&settings).hi_rules().clone();
    run_blocking("Counting HI changes", move || {
        Ok(copies
            .iter()
            .map(|copy| {
                let (copy, charset) = copy.as_ref()?;
                let text = cues::read_copy(copy, charset.as_deref()).ok()?;
                u32::try_from(cues::hi_preview(&text, &rules).changes.len()).ok()
            })
            .collect())
    })
    .await
}

/// Plays the request's `path` with its subtitle track `trackId` and the audio track
/// `audioTrackId` (D100; none: the file's default) from `startMs` on (D75, the cue list): in the mpv Muxo started for it if
/// that still shows them, else in a new one.
#[tauri::command]
#[specta::specta]
pub(crate) async fn play_subtitle_at(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    settings: State<'_, SharedSettings>,
    tools: State<'_, SharedTools>,
    cue_mpv: State<'_, CueMpv>,
    request: preview::PlayRequest,
    start_ms: u32,
) -> Result<(), AppError> {
    let preview::PlayRequest {
        path,
        track_id,
        audio_track_id,
    } = request;
    check_video(&app, &path).await?;
    let (mpv, _) = tools.mpv().ok_or_else(|| {
        AppError::ToolNotFound("mpv was not found; see Settings › Tools.".to_owned())
    })?;
    let tracks = {
        let library = library::lock(&library);
        let file = library
            .file(&path)
            .ok_or_else(|| AppError::InvalidState(format!("{path} is not in the file list.")))?;
        match &file.status {
            library::FileStatus::Ready { tracks, .. } => tracks.clone(),
            _ => {
                return Err(AppError::InvalidState(format!(
                    "{} is not analysed yet.",
                    file.name
                )));
            }
        }
    };
    let speed = lock_settings(&settings).playback_speed();
    let window = mpv_window(&app, &settings);
    let mut shown = cue_mpv
        .shown
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let now = preview::play_at(
        &mpv,
        &preview::PlayAt {
            video: Path::new(&path),
            tracks: &tracks,
            track_id,
            audio_id: audio_track_id,
            paused: false,
            subtitle: None,
            window,
            speed,
            start_ms: u64::from(start_ms),
        },
        &cue_mpv.ipc,
        shown.as_ref(),
    )?;
    let_embedded_mpv_take_the_mouse(now.embed);
    *shown = Some(now);
    Ok(())
}

/// Where an export of the subtitle track `trackId` of the listed file `path` goes unless the user
/// picks another place: next to the video, under a free name (D96). The save dialog starts there.
/// The folder is asked in the background, without the list's lock (D114): on the main thread a
/// server that is off froze the window.
#[tauri::command]
#[specta::specta]
pub(crate) async fn subtitle_export_path(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    path: String,
    track_id: u32,
    mode: extract::ExtractMode,
) -> Result<String, AppError> {
    let track = {
        let library = library::lock(&library);
        let file = library
            .file(&path)
            .ok_or_else(|| AppError::InvalidState(format!("{path} is not in the file list.")))?;
        let library::FileStatus::Ready { tracks, .. } = &file.status else {
            return Err(AppError::InvalidState(format!(
                "{} is not analysed yet.",
                file.name
            )));
        };
        extract::extractable(tracks, track_id)?.clone()
    };
    let video = PathBuf::from(path);
    let no_hi = mode != extract::ExtractMode::Srt;
    let target = run_blocking("Finding a place for the subtitle", move || {
        let offline = offline_server_in(&app, &video);
        extract::reachable_export_path(&video, &track, no_hi, offline)
    })
    .await?;
    Ok(target.to_string_lossy().into_owned())
}

/// Exports the subtitle track `trackId` of the listed file `path` as SRT to `target`, the place
/// the user chose (D65, D96), or adds it without HI as a track (`AddNoHi`, no target), as a job;
/// returns its id. Refused at once for a track that cannot become SRT or a place that is none.
#[tauri::command]
#[specta::specta]
pub(crate) async fn extract_subtitle(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    path: String,
    track_id: u32,
    mode: extract::ExtractMode,
    target: Option<String>,
) -> Result<u32, AppError> {
    // An export needs the place the user chose; adding needs none (D96). The place is asked in
    // the background, its server first (D114), before anything else is checked.
    let target = match (mode, target) {
        (extract::ExtractMode::AddNoHi, _) => None,
        (_, Some(target)) => Some(
            run_blocking("Checking the export place", {
                let app = app.clone();
                move || {
                    let target = PathBuf::from(target);
                    if let Some(folder) = target.parent() {
                        reach::check_host(folder, offline_server_in(&app, folder))?;
                    }
                    extract::checked_target(&target, "srt")
                }
            })
            .await?
            .to_string_lossy()
            .into_owned(),
        ),
        (_, None) => {
            return Err(AppError::InvalidInput(
                "Choose where to export the subtitle.".to_owned(),
            ));
        }
    };
    // Adding a track changes the file's proposal: not while it is in a remux.
    if mode == extract::ExtractMode::AddNoHi {
        jobs.ensure_not_remuxing(&path)?;
    }
    let jobs = jobs.manager()?;
    // Through the app, not as a parameter: the command has as many as clippy allows.
    let rules = lock_settings(&app.state::<SharedSettings>())
        .hi_rules()
        .clone();
    let title = {
        let library = library::lock(&library);
        let file = library
            .file(&path)
            .ok_or_else(|| AppError::InvalidState(format!("{path} is not in the file list.")))?;
        let library::FileStatus::Ready { tracks, .. } = &file.status else {
            return Err(AppError::InvalidState(format!(
                "{} is not analysed yet.",
                file.name
            )));
        };
        extract::extractable(tracks, track_id)?;
        match mode {
            extract::ExtractMode::Srt => {
                format!("Export subtitle track {track_id} of {}", file.name)
            }
            extract::ExtractMode::NoHi => {
                format!(
                    "Export subtitle track {track_id} of {} without HI",
                    file.name
                )
            }
            extract::ExtractMode::AddNoHi => {
                format!("Add subtitle track {track_id} of {} without HI", file.name)
            }
        }
    };
    jobs.enqueue(
        extract::JOB_KIND,
        &title,
        Some(&path),
        &extract::ExtractParams {
            path: path.clone(),
            track_id,
            mode,
            target,
            rules,
        },
    )
}

/// What the HI removal removes (D66).
#[tauri::command]
#[specta::specta]
pub(crate) fn hi_rules(settings: State<'_, SharedSettings>) -> Result<HiRules, AppError> {
    Ok(lock_settings(&settings).hi_rules().clone())
}

/// The default HI rules, for "Reset".
#[tauri::command]
#[specta::specta]
pub(crate) fn default_hi_rules() -> Result<HiRules, AppError> {
    Ok(HiRules::default())
}

#[tauri::command]
#[specta::specta]
pub(crate) fn set_hi_rules(
    settings: State<'_, SharedSettings>,
    rules: HiRules,
) -> Result<HiRules, AppError> {
    lock_settings(&settings).set_hi_rules(rules)
}

/// The cue texts `texts` without HI by `rules` (not yet saved), for the preview in the settings;
/// an empty text is a cue that would go.
#[tauri::command]
#[specta::specta]
pub(crate) fn remove_hi_preview(
    texts: Vec<String>,
    rules: HiRules,
) -> Result<Vec<String>, AppError> {
    let rules = settings::checked_hi_rules(rules)?;
    Ok(texts
        .iter()
        .map(|text| hi::remove_from_text(text, &rules))
        .collect())
}

/// The sync engines (D68): their descriptions and whether each is installed.
#[tauri::command]
#[specta::specta]
pub(crate) fn sync_engines(
    tools: State<'_, SharedTools>,
    settings: State<'_, SharedSettings>,
) -> Result<Vec<sync::EngineInfo>, AppError> {
    let enabled = lock_settings(&settings).sync().silero;
    let silero = sync::silero_status(&tools, enabled).usable();
    Ok(sync::engine_infos(&tools, silero))
}

/// The sync settings (D68).
#[tauri::command]
#[specta::specta]
pub(crate) fn sync_settings(
    settings: State<'_, SharedSettings>,
) -> Result<sync::SyncSettings, AppError> {
    Ok(lock_settings(&settings).sync())
}

#[tauri::command]
#[specta::specta]
pub(crate) fn set_sync_settings(
    settings: State<'_, SharedSettings>,
    mut sync: sync::SyncSettings,
) -> Result<sync::SyncSettings, AppError> {
    let mut settings = lock_settings(&settings);
    // The silero switch changes only through set_silero, which also sets it up (D70).
    sync.silero = settings.sync().silero;
    settings.set_sync(sync)
}

/// silero for ffsubsync (D70): switched on, set up, or why it cannot be.
#[tauri::command]
#[specta::specta]
pub(crate) fn silero_status(
    tools: State<'_, SharedTools>,
    settings: State<'_, SharedSettings>,
) -> Result<sync::SileroStatus, AppError> {
    let enabled = lock_settings(&settings).sync().silero;
    Ok(sync::silero_status(&tools, enabled))
}

/// Switches silero for ffsubsync on or off (D70). On: queues setting it up when it is not there
/// yet (PyTorch for the CPU and silero into Muxo's Python); refused without Muxo's Python. Off:
/// keeps the files, and ffsubsync's speech detection goes back to its default if it was silero.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_silero(
    tools: State<'_, SharedTools>,
    settings: State<'_, SharedSettings>,
    jobs: State<'_, Jobs>,
    on: bool,
) -> Result<sync::SileroStatus, AppError> {
    let status = sync::silero_status(&tools, on);
    if on && let Some(reason) = &status.unavailable {
        return Err(AppError::InvalidState(reason.clone()));
    }
    {
        let mut settings = lock_settings(&settings);
        let mut current = settings.sync();
        current.silero = on;
        if !on {
            for engine in sync::ENGINES {
                let values = sync::usable_values(engine, current.values(engine), false);
                current.options.insert(engine.id.to_owned(), values);
            }
        }
        settings.set_sync(current)?;
    }
    if on && !status.installed {
        let jobs = jobs.manager()?;
        if jobs
            .find_active(python_env::SILERO_JOB_KIND, "silero")?
            .is_none()
        {
            python_env::enqueue_silero(jobs)?;
        }
    }
    Ok(status)
}

/// The audio track a sync of the subtitle `subtitle_id` uses: the chosen one, else its default
/// (D85, D120).
pub(crate) fn chosen_or_default_audio(
    chosen: Option<u32>,
    tracks: &[muxo_core::mkvmerge::Track],
    proposal: &proposal::Proposal,
    subtitle_id: u32,
) -> Result<u32, AppError> {
    chosen
        .or_else(|| sync::default_audio(tracks, proposal, subtitle_id))
        .ok_or_else(|| {
            AppError::InvalidState("The video has no audio track to sync to.".to_owned())
        })
}

/// Syncs the added subtitle `trackId` of the listed file `path` to its audio track
/// `audioTrackId` (none: the default, D85) with `engine` (D68), as a job; returns its id. Not
/// while the file is in a remux; the engine's options and the check are taken from the settings
/// now.
#[tauri::command]
#[specta::specta]
pub(crate) fn sync_subtitle(
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    settings: State<'_, SharedSettings>,
    tools: State<'_, SharedTools>,
    request: sync::SyncRequest,
) -> Result<u32, AppError> {
    let sync::SyncRequest {
        path,
        track_id,
        audio_track_id,
        engine,
    } = request;
    jobs.ensure_not_remuxing(&path)?;
    let jobs = jobs.manager()?;
    // As the Subtitles tab does: no second sync while one waits or runs on the track.
    subtitle_process::ensure_track_free(jobs, &path, track_id)?;
    let engine = sync::engine(&engine)?;
    tools.find(&engine.program).map_err(|_| {
        AppError::ToolNotFound(format!(
            "{} is not installed; install it in the Tools view.",
            engine.name
        ))
    })?;
    let (title, audio_track_id) = {
        let library = library::lock(&library);
        let file = library
            .file(&path)
            .ok_or_else(|| AppError::InvalidState(format!("{path} is not in the file list.")))?;
        let library::FileStatus::Ready { tracks, proposal } = &file.status else {
            return Err(AppError::InvalidState(format!(
                "{} is not analysed yet.",
                file.name
            )));
        };
        let audio = chosen_or_default_audio(audio_track_id, tracks, proposal, track_id)?;
        sync::check_tracks(tracks, track_id, audio)?;
        (
            format!(
                "Sync subtitle track {track_id} of {} with {}",
                file.name, engine.name
            ),
            audio,
        )
    };
    let settings = lock_settings(&settings).sync();
    let silero = sync::silero_status(&tools, settings.silero).usable();
    jobs.enqueue_for_track(
        sync::JOB_KIND,
        &title,
        Some(&path),
        Some(track_id),
        &sync::SyncParams {
            path: path.clone(),
            track_id,
            audio_track_id,
            engine: engine.id.to_owned(),
            values: sync::usable_values(engine, settings.values(engine), silero),
            reject_implausible: settings.reject_implausible,
            keep_audio: settings.keep_audio,
        },
    )
}

/// Queues the rows of the Subtitles tab (D74): per added subtitle one job that removes HI and/or
/// syncs, with the HI rules, the engine's values and the check as set now. A row that cannot be
/// queued (in a remux, no SRT, copy missing, engine not installed, already waiting or running)
/// comes back with the reason; the others are queued anyway.
#[tauri::command]
#[specta::specta]
pub(crate) fn process_subtitles(
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    settings: State<'_, SharedSettings>,
    tools: State<'_, SharedTools>,
    requests: Vec<subtitle_process::ProcessRequest>,
) -> Result<Vec<subtitle_process::ProcessQueued>, AppError> {
    let manager = jobs.manager()?;
    let (rules, sync_settings) = {
        let settings = lock_settings(&settings);
        (settings.hi_rules().clone(), settings.sync())
    };
    // As for a single sync: silero only while it is usable, else the option's default (D70).
    let silero = sync::silero_status(&tools, sync_settings.silero).usable();
    let queue = |request: &subtitle_process::ProcessRequest| -> Result<u32, AppError> {
        jobs.ensure_not_remuxing(&request.path)?;
        subtitle_process::ensure_track_free(manager, &request.path, request.track_id)?;
        let engine = match &request.sync {
            Some(step) => {
                let engine = sync::engine(&step.engine)?;
                tools.find(&engine.program).map_err(|_| {
                    AppError::ToolNotFound(format!(
                        "{} is not installed; install it in the Tools view.",
                        engine.name
                    ))
                })?;
                Some(engine)
            }
            None => None,
        };
        let (title, audio) = {
            let library = library::lock(&library);
            if library.file(&request.path).is_none()
                && let Some(loose) = library.loose(&request.path)
            {
                // Without a video only the HI step (D116).
                let track = subtitle_process::check_loose(
                    &loose.subtitle,
                    request.track_id,
                    request.remove_hi,
                    request.sync.is_some(),
                )?;
                let name = track
                    .external
                    .as_ref()
                    .map_or_else(|| request.path.clone(), |e| e.file_name.clone());
                return manager.enqueue_for_track(
                    subtitle_process::JOB_KIND,
                    &format!("Process {name}"),
                    Some(&request.path),
                    Some(request.track_id),
                    &subtitle_process::ProcessParams {
                        path: request.path.clone(),
                        track_id: request.track_id,
                        remove_hi: request.remove_hi.then(|| rules.clone()),
                        sync: None,
                    },
                );
            }
            let file = library.file(&request.path).ok_or_else(|| {
                AppError::InvalidState(format!("{} is not in the file list.", request.path))
            })?;
            let library::FileStatus::Ready { tracks, proposal } = &file.status else {
                return Err(AppError::InvalidState(format!(
                    "{} is not analysed yet.",
                    file.name
                )));
            };
            let audio = match &request.sync {
                Some(step) => Some(chosen_or_default_audio(
                    step.audio_track_id,
                    tracks,
                    proposal,
                    request.track_id,
                )?),
                None => None,
            };
            let subtitle =
                subtitle_process::check(tracks, request.track_id, request.remove_hi, audio)?;
            let name = subtitle.external.as_ref().map_or_else(
                || format!("track {}", request.track_id),
                |e| e.file_name.clone(),
            );
            (format!("Process {name} of {}", file.name), audio)
        };
        let sync = engine
            .zip(audio)
            .map(|(engine, audio)| subtitle_process::ProcessSync {
                audio_track_id: audio,
                engine: engine.id.to_owned(),
                values: sync::usable_values(engine, sync_settings.values(engine), silero),
                reject_implausible: sync_settings.reject_implausible,
                keep_audio: sync_settings.keep_audio,
            });
        manager.enqueue_for_track(
            subtitle_process::JOB_KIND,
            &title,
            Some(&request.path),
            Some(request.track_id),
            &subtitle_process::ProcessParams {
                path: request.path.clone(),
                track_id: request.track_id,
                remove_hi: request.remove_hi.then(|| rules.clone()),
                sync,
            },
        )
    };
    Ok(requests
        .iter()
        .map(|request| {
            let queued = queue(request);
            subtitle_process::ProcessQueued {
                path: request.path.clone(),
                track_id: request.track_id,
                job: queued.as_ref().ok().copied(),
                error: queued.err().map(|e| e.to_string()),
            }
        })
        .collect())
}

/// "Stop" of the Subtitles tab (D74): cancels the waiting processing jobs and the running one;
/// returns how many. A step that already replaced the copy stays done.
#[tauri::command]
#[specta::specta]
pub(crate) fn stop_subtitle_processing(jobs: State<'_, Jobs>) -> Result<u32, AppError> {
    let stopped = jobs.manager()?.cancel_kind(subtitle_process::JOB_KIND)?;
    Ok(u32::try_from(stopped).unwrap_or(u32::MAX))
}

/// For each subtitle file, the listed video it surely belongs to (D74, by `sidecar::sure_videos`:
/// season and episode, else the name), else null. Names only; the disk is not touched.
#[tauri::command]
#[specta::specta]
pub(crate) fn match_subtitles(
    library: State<'_, SharedLibrary>,
    subtitles: Vec<String>,
) -> Result<Vec<Option<String>>, AppError> {
    let videos: Vec<(String, String)> = library::lock(&library)
        .snapshot()
        .files
        .into_iter()
        .map(|f| (f.path, f.name))
        .collect();
    let names: Vec<String> = subtitles
        .iter()
        .map(|s| {
            Path::new(s)
                .file_name()
                .map_or_else(|| s.clone(), |n| n.to_string_lossy().into_owned())
        })
        .collect();
    let video_names: Vec<&str> = videos.iter().map(|(_, name)| name.as_str()).collect();
    Ok(sidecar::sure_videos(&names, &video_names)
        .into_iter()
        .map(|index| {
            index
                .and_then(|i| videos.get(i))
                .map(|(path, _)| path.clone())
        })
        .collect())
}

/// The subtitle files among dropped or chosen paths (D74).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleFiles {
    pub files: Vec<String>,
    /// Given files that are no subtitles.
    pub skipped: u32,
}

/// The subtitle files among `paths`: subtitles as they are, folders searched with their
/// subfolders (D74).
#[tauri::command]
#[specta::specta]
pub(crate) async fn subtitle_files(paths: Vec<String>) -> Result<SubtitleFiles, AppError> {
    run_blocking("Looking for subtitle files", move || {
        let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
        let found = sidecar::subtitle_files(&paths);
        Ok(SubtitleFiles {
            files: found
                .files
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect(),
            skipped: u32::try_from(found.skipped).unwrap_or(u32::MAX),
        })
    })
    .await
}

/// Shows the SRT a finished `subtitle-extract` job saved (D65) in the file manager. Only paths
/// such a job wrote are shown, never one the window names.
#[tauri::command]
#[specta::specta]
pub(crate) async fn reveal_saved_subtitle(
    app: AppHandle,
    jobs: State<'_, Jobs>,
    job_id: u32,
) -> Result<(), AppError> {
    let snapshot = jobs.manager()?.snapshot()?;
    let saved = snapshot
        .jobs
        .iter()
        .find(|job| job.id == job_id && job.state == jobs::JobState::Succeeded)
        .and_then(|job| match &job.outcome {
            // Added as a track, it is only Muxo's copy (D96): there is no file of the user's.
            Some(jobs::JobOutcome::SubtitleSaved { path, added: false }) => Some(path.clone()),
            _ => None,
        })
        .ok_or_else(|| AppError::InvalidState("This subtitle was not exported.".to_owned()))?;
    reveal_checked(app, PathBuf::from(saved)).await
}
