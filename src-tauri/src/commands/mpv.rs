//! mpv: playing with a subtitle, speed, placement and on top, mpv in the editor and its place in
//! the window (moved from `lib.rs`, ta06 B3).

use crate::*;

/// mpv's playback speed (D64); 1 is normal speed.
#[tauri::command]
#[specta::specta]
pub(crate) fn playback_speed(settings: State<'_, SharedSettings>) -> Result<f64, AppError> {
    Ok(lock_settings(&settings).playback_speed())
}

/// Sets mpv's playback speed (0.25 to 4).
#[tauri::command]
#[specta::specta]
pub(crate) fn set_playback_speed(
    settings: State<'_, SharedSettings>,
    speed: f64,
) -> Result<f64, AppError> {
    lock_settings(&settings).set_playback_speed(speed)
}

/// Plays the listed file `path` of the request in mpv with its subtitle track `trackId` (D64)
/// and the audio track `audioTrackId` (D100; none: the file's default), in mpv's own window; Muxo
/// does not wait for it.
#[tauri::command]
#[specta::specta]
pub(crate) async fn play_with_subtitle(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    settings: State<'_, SharedSettings>,
    tools: State<'_, SharedTools>,
    request: preview::PlayRequest,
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
    let window = mpv_window(&app, &settings);
    let speed = lock_settings(&settings).playback_speed();
    preview::play(
        &mpv,
        Path::new(&path),
        &tracks,
        track_id,
        audio_track_id,
        speed,
        window,
    )?;
    let_embedded_mpv_take_the_mouse(window.embed);
    Ok(())
}

/// The screens Muxo's window can be on, in physical pixels.
pub(crate) fn screens_of(window: &tauri::WebviewWindow) -> Vec<Screen> {
    window
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|monitor| Screen {
            x: monitor.position().x,
            y: monitor.position().y,
            width: monitor.size().width,
            height: monitor.size().height,
        })
        .collect()
}

/// How a new mpv window opens: beside Muxo's last saved place, as the setting says (D106), and
/// above other windows if set (D107). The screens are asked for before the settings are locked:
/// that call waits for the main thread.
pub(crate) fn mpv_window(app: &AppHandle, settings: &SharedSettings) -> preview::MpvWindow {
    let screens = app
        .get_webview_window(MAIN_WINDOW)
        .map(|window| screens_of(&window))
        .unwrap_or_default();
    let (placement, muxo, on_top, in_editor) = {
        let settings = lock_settings(settings);
        (
            settings.mpv_placement(),
            settings.window(),
            settings.mpv_on_top(),
            settings.mpv_in_editor(),
        )
    };
    // mpv in the editor (D109): while its place in the editor is shown, a new mpv draws into
    // Muxo's child window there.
    let embed = if in_editor && platform::CHILD_WINDOWS {
        app.try_state::<MpvPin>().and_then(|pin| pin.shown_child())
    } else {
        None
    };
    preview::MpvWindow {
        at: preview::mpv_position(placement, muxo.as_ref(), &screens),
        on_top,
        embed,
    }
}

/// How long after a start Muxo waits for an mpv in the editor to make its window (D109 addendum).
pub(crate) const EMBEDDED_MPV_WAIT: Duration = Duration::from_secs(5);

/// mpv in the editor takes the mouse, so its own controls (OSC) show (D109 addendum): mpv makes its
/// window in Muxo's child window `embed` a disabled one. Off the caller's thread, until mpv has made
/// it or [`EMBEDDED_MPV_WAIT`] is over; an mpv shown again finds its window enabled already.
pub(crate) fn let_embedded_mpv_take_the_mouse(embed: Option<isize>) {
    let Some(child) = embed else {
        return;
    };
    std::thread::spawn(move || {
        let until = std::time::Instant::now() + EMBEDDED_MPV_WAIT;
        while std::time::Instant::now() < until {
            if platform::enable_child_input(child) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    });
}

/// Where an mpv Muxo starts opens (D106).
#[tauri::command]
#[specta::specta]
pub(crate) fn mpv_placement(settings: State<'_, SharedSettings>) -> Result<MpvPlacement, AppError> {
    Ok(lock_settings(&settings).mpv_placement())
}

#[tauri::command]
#[specta::specta]
pub(crate) fn set_mpv_placement(
    settings: State<'_, SharedSettings>,
    placement: MpvPlacement,
) -> Result<MpvPlacement, AppError> {
    lock_settings(&settings).set_mpv_placement(placement)
}

/// Whether an mpv Muxo starts stays above other windows (D107).
#[tauri::command]
#[specta::specta]
pub(crate) fn mpv_on_top(settings: State<'_, SharedSettings>) -> Result<bool, AppError> {
    Ok(lock_settings(&settings).mpv_on_top())
}

/// "Show mpv inside Muxo" (D109, D146): the setting, and whether this system can (Windows).
#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MpvInEditor {
    on: bool,
    supported: bool,
}

/// Whether mpv shows in the editor of a subtitle (D109), and whether the system can.
#[tauri::command]
#[specta::specta]
pub(crate) fn mpv_in_editor(settings: State<'_, SharedSettings>) -> Result<MpvInEditor, AppError> {
    Ok(MpvInEditor {
        on: lock_settings(&settings).mpv_in_editor(),
        supported: platform::CHILD_WINDOWS,
    })
}

/// Saves "Show mpv inside Muxo" (D109). Switched off, an mpv drawn into Muxo closes and
/// its window goes; the next mpv opens as a window of its own. A sync command: the child window
/// belongs to the main thread, where it runs.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_mpv_in_editor(
    settings: State<'_, SharedSettings>,
    pin: State<'_, MpvPin>,
    cue_mpv: State<'_, CueMpv>,
    on: bool,
) -> Result<MpvInEditor, AppError> {
    let on = lock_settings(&settings).set_mpv_in_editor(on)?;
    if !on {
        let child = *pin
            .child
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(child) = child {
            platform::place_child_window(child, None);
        }
        *pin.shown
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = false;
        close_embedded_mpv(&cue_mpv);
    }
    Ok(MpvInEditor {
        on,
        supported: platform::CHILD_WINDOWS,
    })
}

/// Closes the mpv Muxo controls if it draws into Muxo's window (D109), on a thread of its own:
/// mpv may take a moment to answer.
pub(crate) fn close_embedded_mpv(cue_mpv: &CueMpv) {
    if !cue_mpv.shown().is_some_and(|s| s.embed.is_some()) {
        return;
    }
    let ipc = cue_mpv.ipc.clone();
    std::thread::spawn(move || {
        if let Err(e) = preview::pause_or_close(&ipc, true) {
            log::warn!("Closing the mpv in the editor failed: {e}");
        }
    });
}

/// Saves "Keep mpv on top" (D107); the mpv Muxo controls, if open, switches at once. An mpv from
/// "Play" without control keeps what it started with.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_mpv_on_top(
    settings: State<'_, SharedSettings>,
    cue_mpv: State<'_, CueMpv>,
    on: bool,
) -> Result<bool, AppError> {
    let on = lock_settings(&settings).set_mpv_on_top(on)?;
    let ipc = cue_mpv.ipc.clone();
    run_blocking("Asking mpv", move || preview::set_on_top(&ipc, on)).await?;
    Ok(on)
}

/// The mpv the cue list and a sync by hand control (D75, D104): its channel, what it was started
/// with, and the folder of previews of moved cues (`None` without a data folder).
pub(crate) struct CueMpv {
    pub(crate) ipc: PathBuf,
    /// Locked for a moment only, never while mpv is talked to: the window's thread reads it (D240).
    shown: Arc<Mutex<Option<preview::Shown>>>,
    /// Held while mpv is started or told where to go: one after the other.
    turn: Arc<Mutex<()>>,
    previews: Option<PathBuf>,
}

impl CueMpv {
    pub(crate) fn new(ipc: PathBuf, previews: Option<PathBuf>) -> Self {
        CueMpv {
            ipc,
            shown: Arc::default(),
            turn: Arc::default(),
            previews,
        }
    }

    /// Runs `play` with mpv's channel and what mpv shows, and keeps what it shows then. Off the
    /// window's thread and without holding what that reads: an mpv in the editor closes only while
    /// the window goes on (D240).
    pub(crate) async fn play(
        &self,
        play: impl FnOnce(&Path, Option<&preview::Shown>) -> Result<preview::Shown, AppError>
        + Send
        + 'static,
    ) -> Result<(), AppError> {
        let (ipc, shown, turn) = (self.ipc.clone(), self.shown.clone(), self.turn.clone());
        run_blocking("Starting mpv", move || {
            let _turn = turn
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let lock = || {
                shown
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
            };
            let before = lock().clone();
            let now = play(&ipc, before.as_ref())?;
            let_embedded_mpv_take_the_mouse(now.embed);
            *lock() = Some(now);
            Ok(())
        })
        .await
    }

    pub(crate) fn shown(&self) -> Option<preview::Shown> {
        self.shown
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Forgets what mpv was started with: it was closed.
    fn forget(&self) {
        *self
            .shown
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    }

    /// Where the preview of track `track_id` of `path` goes (D104).
    pub(crate) fn preview_of(&self, path: &str, track_id: u32) -> Result<PathBuf, AppError> {
        let dir = self.previews.as_ref().ok_or_else(|| {
            AppError::InvalidState(
                "Previews need Muxo's data folder, which is not available.".to_owned(),
            )
        })?;
        retime::preview_path(dir, Path::new(path), track_id)
    }
}

/// Shows the listed file in the mpv Muxo controls for a sync by hand (D104): its added subtitle,
/// moved as `retime` says if given (a preview; Muxo's copy stays), the audio track, standing still
/// at or playing from `atMs`. Jumps in the mpv that shows the same, else starts it anew. mpv is
/// talked to off the window's thread, so the window never waits for it.
#[tauri::command]
#[specta::specta]
pub(crate) async fn mpv_show_at(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    settings: State<'_, SharedSettings>,
    tools: State<'_, SharedTools>,
    cue_mpv: State<'_, CueMpv>,
    show: preview::MpvShow,
) -> Result<(), AppError> {
    let (mpv, _) = tools.mpv().ok_or_else(|| {
        AppError::ToolNotFound("mpv was not found; see Settings › Tools.".to_owned())
    })?;
    let (tracks, copy, charset) = movable_subtitle(&library, &show.path, show.track_id)?;
    let window = mpv_window(&app, &settings);
    let speed = lock_settings(&settings).playback_speed();
    let preview_file = match show.retime {
        Some(_) => Some(cue_mpv.preview_of(&show.path, show.track_id)?),
        None => None,
    };
    cue_mpv
        .play(move |ipc, before| {
            if let (Some(retime), Some(file)) = (show.retime, &preview_file) {
                retime::write_preview(&copy, charset.as_deref(), retime, file)?;
            }
            preview::play_at(
                &mpv,
                &preview::PlayAt {
                    video: Path::new(&show.path),
                    tracks: &tracks,
                    track_id: show.track_id,
                    audio_id: show.audio_track_id,
                    speed,
                    start_ms: u64::from(show.at_ms),
                    paused: show.paused,
                    subtitle: preview_file.as_deref(),
                    window,
                },
                ipc,
                before,
            )
        })
        .await
}

/// Moves the preview of the added subtitle `trackId` of `path` as `retime` says (D104); Muxo's
/// copy stays. Returns whether the mpv Muxo controls shows that preview and read it again;
/// `false`: it shows something else or is closed ("Show in mpv" starts it).
#[tauri::command]
#[specta::specta]
pub(crate) async fn mpv_preview(
    library: State<'_, SharedLibrary>,
    cue_mpv: State<'_, CueMpv>,
    path: String,
    track_id: u32,
    retime: retime::Retime,
) -> Result<bool, AppError> {
    let (_, copy, charset) = movable_subtitle(&library, &path, track_id)?;
    let file = cue_mpv.preview_of(&path, track_id)?;
    let showing = cue_mpv
        .shown()
        .is_some_and(|s| s.subtitle.as_deref() == Some(file.as_path()));
    let ipc = cue_mpv.ipc.clone();
    run_blocking("The preview", move || {
        retime::write_preview(&copy, charset.as_deref(), retime, &file)?;
        if showing {
            preview::reload_subtitle(&ipc)
        } else {
            Ok(false)
        }
    })
    .await
}

/// Closes the mpv Muxo controls if it draws into Muxo's window (D109) and shows another video than
/// `path`: the editor of `path` is opened, and its place must not show the other film (D186). An
/// mpv in a window of its own stays. Returns once mpv is gone, so the place shows after it.
#[tauri::command]
#[specta::specta]
pub(crate) async fn mpv_close_other_video(
    cue_mpv: State<'_, CueMpv>,
    path: String,
) -> Result<(), AppError> {
    if !cue_mpv
        .shown()
        .is_some_and(|s| s.embedded_with_other_video(Path::new(&path)))
    {
        return Ok(());
    }
    let ipc = cue_mpv.ipc.clone();
    run_blocking("Closing mpv", move || {
        preview::close(&ipc);
        Ok(())
    })
    .await?;
    cue_mpv.forget();
    Ok(())
}

/// Where the mpv Muxo controls is, in ms (D104); `None` when it is closed.
#[tauri::command]
#[specta::specta]
pub(crate) async fn mpv_position(cue_mpv: State<'_, CueMpv>) -> Result<Option<u32>, AppError> {
    let ipc = cue_mpv.ipc.clone();
    run_blocking("Asking mpv", move || preview::position(&ipc)).await
}

/// mpv in the editor (D109): the place in the window mpv is shown on, in physical
/// pixels from the top left of the window's inside (the page multiplies by `devicePixelRatio`,
/// which has the zoom in it). Width or height 0: the place cannot be seen now. `covered`: a part of
/// Muxo's page lies over it (a dropdown, menu, message or dialog), which the child window would
/// hide; it steps aside meanwhile, and mpv goes on.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PinArea {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    covered: bool,
}

/// The child window of Muxo's that mpv draws into, once made, and whether it is shown (D109).
#[derive(Default)]
pub(crate) struct MpvPin {
    child: Mutex<Option<isize>>,
    shown: Mutex<bool>,
}

impl MpvPin {
    /// The child window while it is shown: a new mpv draws into it.
    fn shown_child(&self) -> Option<isize> {
        let shown = *self
            .shown
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !shown {
            return None;
        }
        self.child()
    }

    /// The child window once made, shown or not.
    fn child(&self) -> Option<isize> {
        *self
            .child
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// Shows Muxo's child window for mpv on `area` of the editor, hides it (`area` of size 0: another
/// tab, the list, scrolled away), or lets mpv go (`None`: "Show mpv here" switched off) (D109). Windows moves, hides and orders the child window with Muxo's; nothing follows by
/// hand. A sync command: it runs on the main thread, which the child window belongs to. Hidden,
/// the mpv drawn into it pauses; let go, it is closed, and the next opens as a window of its own.
#[tauri::command]
#[specta::specta]
pub(crate) fn mpv_pin_area(
    app: AppHandle,
    pin: State<'_, MpvPin>,
    cue_mpv: State<'_, CueMpv>,
    area: Option<PinArea>,
) -> Result<(), AppError> {
    // Under Linux mpv stays a window of its own; the page shows no place there.
    if !platform::CHILD_WINDOWS {
        return Ok(());
    }
    let visible = area.is_some_and(|a| a.width >= 1.0 && a.height >= 1.0);
    let place = match area {
        Some(a) if visible && !a.covered => Some((
            a.x.round() as i32,
            a.y.round() as i32,
            a.width.round() as i32,
            a.height.round() as i32,
        )),
        _ => None,
    };
    {
        let mut child = pin
            .child
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if child.is_none() && place.is_some() {
            let window = app
                .get_webview_window(MAIN_WINDOW)
                .ok_or_else(|| AppError::InvalidState("Muxo's window is not there.".to_owned()))?;
            *child = Some(platform::child_window(window_handle(&window)?)?);
        }
        if let Some(child) = *child {
            platform::place_child_window(child, place);
        }
    }
    let was_shown = std::mem::replace(
        &mut *pin
            .shown
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
        visible,
    );
    let embedded = cue_mpv.shown().is_some_and(|s| s.embed.is_some());
    if embedded && was_shown && !visible {
        let ipc = cue_mpv.ipc.clone();
        let close = area.is_none();
        // Not on the main thread: mpv may take a moment to answer.
        std::thread::spawn(move || {
            if let Err(e) = preview::pause_or_close(&ipc, close) {
                log::warn!("Pausing or closing the mpv in the editor failed: {e}");
            }
        });
    }
    Ok(())
}

/// Muxo's window handle as a number, for the child window of mpv (D109).
#[cfg(windows)]
pub(crate) fn window_handle(window: &tauri::WebviewWindow) -> Result<isize, AppError> {
    window
        .hwnd()
        .map(|handle| handle.0 as isize)
        .map_err(|e| AppError::Internal(format!("Muxo's window handle could not be read: {e}.")))
}

/// Not under Linux (D109): mpv stays a window of its own there.
#[cfg(not(windows))]
pub(crate) fn window_handle(_window: &tauri::WebviewWindow) -> Result<isize, AppError> {
    Err(AppError::InvalidState(
        "mpv in the editor works under Windows only.".to_owned(),
    ))
}

/// Steps the mpv Muxo controls by a frame or a time (D104) and returns where it is then; `None`
/// when it is closed.
#[tauri::command]
#[specta::specta]
pub(crate) async fn mpv_step(
    cue_mpv: State<'_, CueMpv>,
    step: preview::MpvStep,
) -> Result<Option<u32>, AppError> {
    let ipc = cue_mpv.ipc.clone();
    run_blocking("Asking mpv", move || preview::step(&ipc, step)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D240: closing an mpv in the editor needs the window's thread, which asks what mpv shows; it
    /// must get an answer while mpv is being started.
    #[test]
    fn what_mpv_shows_can_be_read_while_mpv_starts() {
        let cue_mpv = Arc::new(CueMpv::new(PathBuf::from("unused"), None));
        let (inside, is_inside) = std::sync::mpsc::channel();
        let (read, was_read) = std::sync::mpsc::channel();
        let reader = {
            let cue_mpv = cue_mpv.clone();
            std::thread::spawn(move || {
                is_inside.recv().unwrap();
                let before = cue_mpv.shown();
                read.send(()).unwrap();
                before
            })
        };
        let shown = preview::Shown {
            video: PathBuf::from("Film.mkv"),
            track_id: 2,
            audio_id: None,
            subtitle: None,
            embed: Some(1),
        };
        let started = shown.clone();
        tauri::async_runtime::block_on(cue_mpv.play(move |_, before| {
            assert!(before.is_none());
            inside.send(()).unwrap();
            was_read
                .recv_timeout(Duration::from_secs(10))
                .expect("the window waited for mpv");
            Ok(started)
        }))
        .unwrap();
        assert!(reader.join().unwrap().is_none());
        assert_eq!(cue_mpv.shown(), Some(shown));
    }
}
