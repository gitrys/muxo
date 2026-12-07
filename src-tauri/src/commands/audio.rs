//! Audio sync: tracks, peaks and onsets, measuring, merging, and hearing the pair (moved from
//! `lib.rs`, ta06 B3).

use crate::*;

/// Where the measurements of Audio sync read how many GB of decoded tracks they keep (D153).
pub(crate) struct DecodedLimit(pub(crate) Arc<AtomicU32>);

/// How many GB of tracks decoded for Audio sync are kept (D153).
#[tauri::command]
#[specta::specta]
pub(crate) fn decoded_audio_limit(settings: State<'_, SharedSettings>) -> Result<u32, AppError> {
    Ok(lock_settings(&settings).decoded_audio_gb())
}

/// Keeps `gb` inside its limits; the next measurement keeps that much. The value as saved comes
/// back.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_decoded_audio_limit(
    settings: State<'_, SharedSettings>,
    limit: State<'_, DecodedLimit>,
    gb: u32,
) -> Result<u32, AppError> {
    let gb = lock_settings(&settings).set_decoded_audio_gb(gb)?;
    limit.0.store(gb, Ordering::Relaxed);
    Ok(gb)
}

/// What the waveform dock of Audio sync keeps for the next measurement and start (D148).
#[tauri::command]
#[specta::specta]
pub(crate) fn audio_sync_look(
    settings: State<'_, SharedSettings>,
) -> Result<AudioSyncLook, AppError> {
    Ok(lock_settings(&settings).audio_sync_look())
}

/// Keeps the look of the waveform dock, inside its limits; the value as saved comes back.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_audio_sync_look(
    settings: State<'_, SharedSettings>,
    look: AudioSyncLook,
) -> Result<AudioSyncLook, AppError> {
    lock_settings(&settings).set_audio_sync_look(look)
}

/// Between two looks at Audio sync's sound (D155): often while it plays, so the line follows it,
/// rarely while it stands still.
pub(crate) const AUDIO_TICK_PLAYING: Duration = Duration::from_millis(20);

pub(crate) const AUDIO_TICK_PAUSED: Duration = Duration::from_millis(100);

/// At most this often the page is told where Audio sync's sound is, while nothing else changed.
pub(crate) const AUDIO_EVENT_EVERY: Duration = Duration::from_millis(100);

/// Audio sync's sound while it is open (D155), kept by `core` (ta06 B3).
pub(crate) type AudioSound = sound::SoundSessions;

pub(crate) fn lock_player(player: &Mutex<SoundPlayer>) -> std::sync::MutexGuard<'_, SoundPlayer> {
    player.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether the sound of a pair can be heard (D155): prepared for the sound card's rate, being
/// prepared by a job (its id), or not at all, as no sound card answers.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "state", rename_all = "camelCase")]
pub(crate) enum SoundReady {
    Ready,
    Preparing { job: u32 },
    NoOutput { message: String },
}

/// The sound of Audio sync's pair to hear it (D155): a measurement keeps it; what is missing (a
/// pair measured before, another rate of the sound card, tracks gone over the limit) is prepared
/// by a job, or the one already preparing this reference is named.
#[tauri::command]
#[specta::specta]
pub(crate) async fn audio_sync_sound(
    jobs: State<'_, Jobs>,
    cache: State<'_, AlignCache>,
    reference: String,
    reference_track: u32,
    other: String,
    other_track: u32,
) -> Result<SoundReady, AppError> {
    let dir = cache.0.clone().ok_or_else(|| {
        AppError::InvalidState("Without a data folder no sound can be prepared.".to_owned())
    })?;
    let (reference_at, other_at) = (reference.clone(), other.clone());
    let found = tauri::async_runtime::spawn_blocking(move || {
        let rate = match sound::output_rate() {
            Ok(rate) => rate,
            Err(e) => return Ok(Err(e.to_string())),
        };
        let kept = sound::prepared_track(Path::new(&reference_at), reference_track, rate, &dir)?
            .is_some()
            && sound::prepared_track(Path::new(&other_at), other_track, rate, &dir)?.is_some();
        Ok::<_, AppError>(Ok((rate, kept)))
    })
    .await
    .map_err(|e| AppError::Internal(format!("Looking for the sound failed: {e}.")))??;
    let (rate, kept) = match found {
        Ok(found) => found,
        Err(message) => return Ok(SoundReady::NoOutput { message }),
    };
    if kept {
        return Ok(SoundReady::Ready);
    }
    let manager = jobs.manager()?;
    if let Some(job) = manager.find_active(sound::JOB_KIND, &reference)? {
        return Ok(SoundReady::Preparing { job });
    }
    let name = Path::new(&reference)
        .file_name()
        .map_or_else(|| reference.clone(), |n| n.to_string_lossy().into_owned());
    let job = manager.enqueue(
        sound::JOB_KIND,
        &format!("Prepare the sound of {name}"),
        Some(&reference),
        &SoundParams {
            reference: reference.clone(),
            reference_track,
            other,
            other_track,
            rate,
        },
    )?;
    Ok(SoundReady::Preparing { job })
}

/// Opens Audio sync's sound for `wish`'s pair (D155): the tracks prepared for the sound card's
/// rate. Missing ones fail; the page then asks [`audio_sync_sound`] to prepare them.
pub(crate) fn open_sound(dir: &Path, wish: &AudioWish) -> Result<SoundPlayer, AppError> {
    let rate = sound::output_rate()?;
    let prepared = |path: &str, id: u32| {
        sound::prepared_track(Path::new(path), id, rate, dir)?.ok_or_else(|| {
            AppError::InvalidState(
                "The sound of these tracks is not prepared yet; Muxo prepares it now.".to_owned(),
            )
        })
    };
    let reference = prepared(&wish.reference_path, wish.reference_track_id)?;
    let add = prepared(&wish.add_path, wish.add_track_id)?;
    SoundPlayer::open(&reference, &add, rate)
}

/// Does what `wish` asks of an open player: the sound first, then where and whether it plays.
pub(crate) fn apply_wish(player: &mut SoundPlayer, wish: &AudioWish) -> Result<(), AppError> {
    player.set_offset(i64::from(wish.offset_ms))?;
    player.set_hear(wish.hear)?;
    player.set_ears(wish.ears)?;
    player.set_range(
        wish.stretch
            .map(|s| (i64::from(s.from_ms), i64::from(s.to_ms), s.looped)),
    )?;
    match (wish.playing, wish.at_ms) {
        (true, Some(at)) => player.play(i64::from(at)),
        (true, None) => {
            let state = player.state();
            if state.playing {
                Ok(())
            } else {
                player.play(state.position_ms)
            }
        }
        (false, at) => {
            player.pause()?;
            match at {
                Some(at) => player.jump(i64::from(at)),
                None => Ok(()),
            }
        }
    }
}

/// Plays Audio sync's reference and track to add as `wish` says, with Muxo's own sound (D155):
/// one stream, the track to add moved by the offset to the sample. Opened anew for other files or
/// tracks; else adjusted. Where it is comes back as `AudioPlayChanged`.
#[tauri::command]
#[specta::specta]
pub(crate) async fn audio_sync_play(
    app: AppHandle,
    cache: State<'_, AlignCache>,
    audio_sound: State<'_, AudioSound>,
    wish: AudioWish,
) -> Result<(), AppError> {
    let files = sound::SoundFiles::of(&wish);
    let player = match audio_sound.player_for(&files) {
        Some(player) => player,
        // To stand still, nothing needs to open (a pause for files no longer shown, say).
        None if !wish.playing => return Ok(()),
        None => {
            audio_sound.end();
            let dir = cache.0.clone().ok_or_else(|| {
                AppError::InvalidState("Without a data folder no sound is kept.".to_owned())
            })?;
            let open = wish.clone();
            let player = tauri::async_runtime::spawn_blocking(move || open_sound(&dir, &open))
                .await
                .map_err(|e| AppError::Internal(format!("The sound could not start: {e}.")))??;
            let player = Arc::new(Mutex::new(player));
            let stop = Arc::new(AtomicBool::new(false));
            watch_sound(app.clone(), Arc::clone(&player), Arc::clone(&stop));
            audio_sound.start(files, Arc::clone(&player), stop);
            player
        }
    };
    apply_wish(&mut lock_player(&player), &wish)
}

/// Audio sync's watcher (D155): tells the page where the sound is and whether it plays (it stops
/// by itself at the end of a stretch played once); a sound card gone ends it with the reason.
pub(crate) fn watch_sound(app: AppHandle, player: Arc<Mutex<SoundPlayer>>, stop: Arc<AtomicBool>) {
    let spawned = std::thread::Builder::new()
        .name("audio-sync-sound".to_owned())
        .spawn(move || {
            let mut sent: Option<(std::time::Instant, AudioPlayChanged)> = None;
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                let state = lock_player(&player).state();
                if let Some(error) = state.error {
                    log::info!("Audio sync's sound stopped: {error}");
                    stop.store(true, std::sync::atomic::Ordering::Relaxed);
                    if let Some(audio_sound) = app.try_state::<AudioSound>() {
                        audio_sound.forget(&stop);
                    }
                    let ended = AudioPlayChanged {
                        position_ms: None,
                        playing: false,
                        error: Some(error),
                    };
                    if let Err(e) = ended.emit(&app) {
                        log::warn!("Sending the state of Audio sync's sound failed: {e}");
                    }
                    return;
                }
                let now = AudioPlayChanged {
                    position_ms: u32::try_from(state.position_ms.max(0)).ok(),
                    playing: state.playing,
                    error: None,
                };
                let due = sent.as_ref().is_none_or(|(at, last)| {
                    last.playing != now.playing
                        || (last.position_ms != now.position_ms
                            && at.elapsed() >= AUDIO_EVENT_EVERY)
                });
                if due {
                    if let Err(e) = now.clone().emit(&app) {
                        log::warn!("Sending the state of Audio sync's sound failed: {e}");
                    }
                    sent = Some((std::time::Instant::now(), now.clone()));
                }
                std::thread::sleep(if now.playing {
                    AUDIO_TICK_PLAYING
                } else {
                    AUDIO_TICK_PAUSED
                });
            }
        });
    if let Err(e) = spawned {
        log::warn!("Watching Audio sync's sound could not start: {e}");
    }
}

/// The tracks of a file for the Audio Sync tab (D141): a video, or a bare audio file, which is
/// not listed in the library and is read directly.
#[tauri::command]
#[specta::specta]
pub(crate) async fn audio_tracks(
    tools: State<'_, SharedTools>,
    path: String,
) -> Result<Vec<mkvmerge::Track>, AppError> {
    let tools = Arc::clone(&tools);
    tauri::async_runtime::spawn_blocking(move || {
        let mkvmerge = tools.find(&mkvmerge::TOOL)?;
        mkvmerge::identify(&mkvmerge, Path::new(&path))
    })
    .await
    .map_err(|e| AppError::Internal(format!("Reading the tracks failed: {e}.")))?
}

/// Where the tracks decoded for lining up are kept (D141); `None` without a data folder.
pub(crate) struct AlignCache(pub(crate) Option<PathBuf>);

/// The peaks of `from_ms`..`to_ms` of audio track `track_id` of `path` in `buckets` slices, for
/// the waveform of the Audio sync tab (D143). Only a track a measurement decoded is drawn;
/// nothing is decoded here.
#[tauri::command]
#[specta::specta]
pub(crate) async fn audio_peaks(
    cache: State<'_, AlignCache>,
    path: String,
    track_id: u32,
    from_ms: i32,
    to_ms: i32,
    buckets: u32,
) -> Result<audio_align::Peaks, AppError> {
    let dir = cache.0.clone().ok_or_else(|| {
        AppError::InvalidState("Without a data folder no decoded tracks are kept.".to_owned())
    })?;
    tauri::async_runtime::spawn_blocking(move || {
        let pcm =
            audio_align::cached_track(Path::new(&path), track_id, &dir)?.ok_or_else(|| {
                AppError::InvalidState(
                    "The decoded tracks are gone. Measure again to see them, or keep more under Settings › Audio sync.".to_owned(),
                )
            })?;
        audio_align::peaks(&pcm, i64::from(from_ms), i64::from(to_ms), buckets)
    })
    .await
    .map_err(|e| AppError::Internal(format!("Reading the waveform failed: {e}.")))?
}

/// The onsets of `from_ms`..`to_ms` of audio track `track_id` of `path` (up to 5 minutes), marking
/// what sets in sharply in the waveforms (D143 addendum). Like [`audio_peaks`], only a track a
/// measurement decoded.
#[tauri::command]
#[specta::specta]
pub(crate) async fn audio_onsets(
    cache: State<'_, AlignCache>,
    path: String,
    track_id: u32,
    from_ms: i32,
    to_ms: i32,
) -> Result<audio_align::OnsetCurve, AppError> {
    let dir = cache.0.clone().ok_or_else(|| {
        AppError::InvalidState("Without a data folder no decoded tracks are kept.".to_owned())
    })?;
    tauri::async_runtime::spawn_blocking(move || {
        let pcm =
            audio_align::cached_track(Path::new(&path), track_id, &dir)?.ok_or_else(|| {
                AppError::InvalidState(
                    "The decoded tracks are gone. Measure again to see them, or keep more under Settings › Audio sync.".to_owned(),
                )
            })?;
        audio_align::onsets(&pcm, i64::from(from_ms), i64::from(to_ms))
    })
    .await
    .map_err(|e| AppError::Internal(format!("Reading the onsets failed: {e}.")))?
}

/// Lines up audio track `otherTrack` of `other` with `referenceTrack` of `reference` (D141), as
/// a job; returns its id. Its outcome carries the offset, the speed and the windows found, and the
/// lines of the subtitles `referenceSpeech` and `otherSpeech` (each timed to its own file) for the
/// waveform dock (D144); a source that cannot give them is refused with the reason.
#[tauri::command]
#[specta::specta]
pub(crate) async fn start_audio_align(
    jobs: State<'_, Jobs>,
    tools: State<'_, SharedTools>,
    request: AlignParams,
) -> Result<u32, AppError> {
    let tools = Arc::clone(&tools);
    let checked = request.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mkvmerge = tools.find(&mkvmerge::TOOL)?;
        for (path, track, speech) in [
            (
                &checked.reference,
                checked.reference_track,
                &checked.reference_speech,
            ),
            (&checked.other, checked.other_track, &checked.other_speech),
        ] {
            let path = Path::new(path);
            let found = mkvmerge::identify(&mkvmerge, path)?;
            audio_merge::check_audio(&found, track, path)?;
            for source in speech {
                speech::check(&found, source)?;
            }
        }
        Ok::<(), AppError>(())
    })
    .await
    .map_err(|e| AppError::Internal(format!("Reading the tracks failed: {e}.")))??;
    let name = |path: &str| {
        Path::new(path)
            .file_name()
            .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned())
    };
    let title = format!(
        "Line up {} with {}",
        name(&request.other),
        name(&request.reference)
    );
    let subject = request.reference.clone();
    jobs.manager()?
        .enqueue(audio_align::JOB_KIND, &title, Some(&subject), &request)
}

/// Adds an audio track to a file, moved by an offset (D141), as a job; returns its id. A new file
/// goes into the folder the request chooses (D142 addendum). The files and a chosen folder are
/// asked in the background first (D114, D161): on the main thread a server that is off froze the
/// window.
#[tauri::command]
#[specta::specta]
pub(crate) async fn start_audio_merge(
    app: AppHandle,
    jobs: State<'_, Jobs>,
    settings: State<'_, SharedSettings>,
    request: MergeRequest,
) -> Result<u32, AppError> {
    let output_dir = lock_settings(&settings).output_dir().map(Path::to_path_buf);
    let request = run_blocking("Checking the files", move || {
        audio_merge::check_reachable(&request, |path| offline_server_in(&app, path))?;
        Ok(request)
    })
    .await?;
    audio_merge::enqueue(jobs.manager()?, request, output_dir.as_deref())
}

/// Shows the file a finished `audio-merge` job wrote (D142 addendum) in the file manager. Only
/// paths such a job wrote are shown, never one the window names.
#[tauri::command]
#[specta::specta]
pub(crate) async fn reveal_audio_merged(
    app: AppHandle,
    jobs: State<'_, Jobs>,
    job_id: u32,
) -> Result<(), AppError> {
    let snapshot = jobs.manager()?.snapshot()?;
    let written = snapshot
        .jobs
        .iter()
        .find(|job| job.id == job_id && job.state == jobs::JobState::Succeeded)
        .and_then(|job| match &job.outcome {
            Some(jobs::JobOutcome::AudioMerged { path }) => Some(path.clone()),
            _ => None,
        })
        .ok_or_else(|| {
            AppError::InvalidState(
                "This job wrote no file to show. It may be too old; Muxo keeps only the newest jobs."
                    .to_owned(),
            )
        })?;
    reveal_checked(app, PathBuf::from(written)).await
}
