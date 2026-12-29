//! The app itself: window, appearance and on top, keep awake and after the jobs, logs, tools and
//! jobs (moved from `lib.rs`, ta06 B3).

use crate::*;
use muxo_core::backup::{RestoreGap, RestoreNotice, SecretBundle};
use muxo_core::jobs::JobState;
use muxo_core::secrets::KeyState;
use muxo_core::secrets::KeyringEntry;
use muxo_core::tmdb::ApiKey;
use muxo_core::tools::ToolFolders;

/// What the PC's power does now (D133); later changes arrive as `PowerChanged`.
#[tauri::command]
#[specta::specta]
pub(crate) fn power_state(power: State<'_, SharedPower>) -> Result<PowerState, AppError> {
    Ok(power.state())
}

/// Saves "Keep the PC awake while jobs run" (D133); it holds or lets go at once. Not on the main
/// thread: under Linux taking the hold waits a moment for `systemd-inhibit`.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_keep_awake(
    settings: State<'_, SharedSettings>,
    power: State<'_, SharedPower>,
    on: bool,
) -> Result<PowerState, AppError> {
    let on = lock_settings(&settings).set_keep_awake(on)?;
    let power = Arc::clone(&power);
    run_blocking("Keeping the PC awake", move || Ok(power.set_keep_awake(on))).await
}

/// Saves what the PC does when all jobs are done after a remux (D134); a waiting countdown takes
/// it at once, "Nothing" stops it.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_after_jobs(
    settings: State<'_, SharedSettings>,
    power: State<'_, SharedPower>,
    action: AfterJobs,
) -> Result<PowerState, AppError> {
    let action = lock_settings(&settings).set_after_jobs(action)?;
    let power = Arc::clone(&power);
    run_blocking("Saving the action after the jobs", move || {
        Ok(power.set_after_jobs(action))
    })
    .await
}

/// What the system offers of the actions after the jobs now (D134 addendum 2), for greying out
/// the ones it does not; asked each time, hibernation can be turned off while Muxo runs.
#[tauri::command]
#[specta::specta]
pub(crate) async fn power_offers(power: State<'_, SharedPower>) -> Result<PowerOffers, AppError> {
    let power = Arc::clone(&power);
    run_blocking("Asking the system", move || Ok(power.offers())).await
}

/// Stops the countdown before the action after the jobs (D134); the setting stays.
#[tauri::command]
#[specta::specta]
pub(crate) async fn cancel_after_jobs(
    power: State<'_, SharedPower>,
) -> Result<PowerState, AppError> {
    let power = Arc::clone(&power);
    run_blocking("Cancelling the action", move || Ok(power.cancel())).await
}

/// Saves the server put to sleep when all jobs are done after a remux (D162); a waiting countdown
/// takes it at once, `None` stops it unless an action is chosen.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_after_jobs_server(
    settings: State<'_, SharedSettings>,
    power: State<'_, SharedPower>,
    id: Option<u32>,
) -> Result<PowerState, AppError> {
    let id = lock_settings(&settings).set_after_jobs_server(id)?;
    let power = Arc::clone(&power);
    run_blocking("Saving the server after the jobs", move || {
        Ok(power.set_after_jobs_server(id))
    })
    .await
}

/// Does the waiting action after the jobs at once (D134). Returns after it: after a sleep, once
/// the PC is awake again; the state then carries a failure, if any.
#[tauri::command]
#[specta::specta]
pub(crate) async fn after_jobs_now(power: State<'_, SharedPower>) -> Result<PowerState, AppError> {
    let power = Arc::clone(&power);
    run_blocking("The action after the jobs", move || power.act_now()).await
}

/// The folder of `muxo.log` and `crash.log`; `None` without a data folder.
pub(crate) struct LogDir(pub(crate) Option<PathBuf>);

/// The log as the settings show it (D33).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LogSettings {
    pub level: LogLevel,
    /// Where the log files are; `None` when there is no data folder.
    pub folder: Option<String>,
}

#[tauri::command]
#[specta::specta]
pub(crate) fn log_settings(
    settings: State<'_, SharedSettings>,
    log_dir: State<'_, LogDir>,
) -> Result<LogSettings, AppError> {
    Ok(LogSettings {
        level: lock_settings(&settings).log_level(),
        folder: log_dir.0.as_ref().map(|dir| dir.display().to_string()),
    })
}

/// Saves the level; it applies from the next message on.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_log_level(
    settings: State<'_, SharedSettings>,
    level: LogLevel,
) -> Result<LogLevel, AppError> {
    let settings = &mut lock_settings(&settings);
    let level = settings.set_log_level(level)?;
    apply_log_level(settings);
    log::info!("Log level set to {level:?}");
    Ok(level)
}

/// The newest lines of the log for Settings › Logging (D95), read from the end of the files.
#[tauri::command]
#[specta::specta]
pub(crate) async fn recent_log(log_dir: State<'_, LogDir>) -> Result<logging::RecentLog, AppError> {
    let dir = log_dir.0.clone().ok_or_else(|| {
        AppError::InvalidState("There is no log: the data folder is not available.".to_owned())
    })?;
    run_blocking("Reading the log", move || {
        logging::recent_lines(&dir, logging::RECENT_LINES, logging::RECENT_BYTES)
    })
    .await
}

/// Whether Settings › Logging reads the recent log lines again by itself (D95).
#[tauri::command]
#[specta::specta]
pub(crate) fn log_auto_refresh(settings: State<'_, SharedSettings>) -> Result<bool, AppError> {
    Ok(lock_settings(&settings).log_auto_refresh())
}

/// Switches it on or off; kept for the next start.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_log_auto_refresh(
    settings: State<'_, SharedSettings>,
    on: bool,
) -> Result<bool, AppError> {
    lock_settings(&settings).set_log_auto_refresh(on)
}

/// Opens the folder of the log files in the file manager.
#[tauri::command]
#[specta::specta]
pub(crate) fn open_log_folder(log_dir: State<'_, LogDir>) -> Result<(), AppError> {
    let dir = log_dir.0.as_ref().ok_or_else(|| {
        AppError::InvalidState(
            "There is no log folder: the data folder is not available.".to_owned(),
        )
    })?;
    std::fs::create_dir_all(dir)
        .map_err(|e| AppError::Internal(format!("The log folder could not be made: {e}.")))?;
    platform::open_folder(dir)
}

/// Checks MKVToolNix and ffmpeg anew on every call: where each program is and which version it
/// reports, with a hint for what is missing.
#[tauri::command]
#[specta::specta]
pub(crate) async fn tool_status(
    tools: State<'_, SharedTools>,
    updates: State<'_, LastToolUpdates>,
) -> Result<ToolsStatus, AppError> {
    check_tools(Arc::clone(&tools), updates.get()).await
}

/// The answer of the last update check (D67), so every tools status says what is pending (D84).
#[derive(Default)]
pub(crate) struct LastToolUpdates(Mutex<Vec<tool_install::ToolUpdate>>);

impl LastToolUpdates {
    fn get(&self) -> Vec<tool_install::ToolUpdate> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

pub(crate) async fn check_tools(
    locator: SharedTools,
    updates: Vec<tool_install::ToolUpdate>,
) -> Result<ToolsStatus, AppError> {
    run_blocking("Checking the tools", move || {
        let mut status = tools::check_tools(&locator);
        tool_install::apply_pending_updates(&mut status, &updates);
        Ok(status)
    })
    .await
}

/// Chooses the folder of a tool package, or the automatic search with `folder` null (D30). Files
/// that failed for want of a tool are analysed again, as after an installation. Returns the
/// tools checked anew.
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_tool_folder(
    app: AppHandle,
    settings: State<'_, SharedSettings>,
    tools: State<'_, SharedTools>,
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    // Named `tool` like in `install_tool`: `package` is reserved in TypeScript's strict mode.
    tool: ToolPackage,
    folder: Option<String>,
) -> Result<ToolsStatus, AppError> {
    {
        let settings = &mut lock_settings(&settings);
        settings.set_tool_folder(tool, folder.as_deref())?;
        apply_tool_folders(settings, &tools);
    }
    analyse_tool_failures_again(&app, &jobs, Arc::clone(&library));
    let updates = app.state::<LastToolUpdates>().get();
    check_tools(Arc::clone(&tools), updates).await
}

/// The look of the app: theme and how removed tracks show (D32).
#[tauri::command]
#[specta::specta]
pub(crate) fn appearance(settings: State<'_, SharedSettings>) -> Result<Appearance, AppError> {
    Ok(lock_settings(&settings).appearance())
}

/// Saves the look; the theme also goes to the window frame, the zoom to the webview (D78). The
/// page itself switches its colours.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_appearance(
    app: AppHandle,
    settings: State<'_, SharedSettings>,
    appearance: Appearance,
) -> Result<Appearance, AppError> {
    let appearance = lock_settings(&settings).set_appearance(appearance)?;
    apply_theme(&app, appearance.theme);
    apply_zoom(&app, appearance.zoom);
    Ok(appearance)
}

/// Zooms the whole page to `percent` (D78). Like the theme, a failure leaves the setting saved and
/// is logged; the page then keeps its size.
pub(crate) fn apply_zoom(app: &AppHandle, percent: u16) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if let Err(e) = window.set_zoom(f64::from(percent) / 100.0) {
        log::warn!("The interface zoom could not be set: {e}");
    }
}

/// The label of the one window, as in tauri.conf.json.
pub(crate) const MAIN_WINDOW: &str = "main";

/// Whether the main window stays above all other windows (D135).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OnTop {
    on: bool,
    /// Why the system does not allow it (Wayland); the pin is locked then.
    blocked: Option<String>,
}

pub(crate) fn on_top_of(window: &tauri::WebviewWindow) -> Result<OnTop, AppError> {
    let on = window.is_always_on_top().map_err(|e| {
        AppError::Internal(format!("Could not ask whether Muxo stays on top: {e}."))
    })?;
    Ok(OnTop {
        on,
        blocked: platform::on_top_blocked(),
    })
}

pub(crate) fn main_window(app: &AppHandle) -> Result<tauri::WebviewWindow, AppError> {
    app.get_webview_window(MAIN_WINDOW)
        .ok_or_else(|| AppError::Internal("The main window is gone.".to_owned()))
}

/// Whether the window stays on top (D135), for the pin in the header.
#[tauri::command]
#[specta::specta]
pub(crate) fn on_top(app: AppHandle) -> Result<OnTop, AppError> {
    on_top_of(&main_window(&app)?)
}

/// Keeps the window above all others or stops it (D135), and saves that with its place, so the
/// next start opens the same way. Returns what the window does now.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_on_top(app: AppHandle, on: bool) -> Result<OnTop, AppError> {
    if let Some(reason) = platform::on_top_blocked() {
        return Err(AppError::InvalidState(reason));
    }
    let window = main_window(&app)?;
    window.set_always_on_top(on).map_err(|e| {
        AppError::Internal(format!("Could not change whether Muxo stays on top: {e}."))
    })?;
    save_window(&app);
    on_top_of(&window)
}

/// Gives the window frame (title bar) the chosen theme; `System` leaves it to the system.
pub(crate) fn apply_theme(app: &AppHandle, theme: Theme) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    let native = match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    };
    if let Err(e) = window.set_theme(native) {
        log::warn!("The window theme could not be set: {e}");
    }
}

/// Colours the window in the theme's background before it shows, so it is not white until the
/// page has painted (D81). After `apply_theme`: for `System` the window reports the system's
/// choice then.
pub(crate) fn apply_start_background(app: &AppHandle, theme: Theme) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    let system_dark = matches!(window.theme(), Ok(tauri::Theme::Dark));
    let [r, g, b] = theme.start_background(system_dark);
    if let Err(e) = window.set_background_color(Some(tauri::window::Color(r, g, b, 255))) {
        log::warn!("The window background could not be set: {e}");
    }
}

/// Puts the window where it was last closed, if that still fits a screen, and shows it. Without a
/// saved or fitting place it keeps the size from tauri.conf.json.
pub(crate) fn restore_window(app: &AppHandle, saved: Option<WindowState>) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if let Some(state) = saved {
        let screens = screens_of(&window);
        if state.fits(&screens) {
            let placed = window
                .set_size(tauri::PhysicalSize::new(state.width, state.height))
                .and_then(|()| window.set_position(tauri::PhysicalPosition::new(state.x, state.y)))
                .and_then(|()| {
                    if state.maximized {
                        window.maximize()
                    } else {
                        Ok(())
                    }
                });
            if let Err(e) = placed {
                log::warn!("The window could not be put back where it was: {e}");
            }
        }
        // Also when the place no longer fits: the pin does not depend on it (D135).
        if state.on_top
            && platform::on_top_blocked().is_none()
            && let Err(e) = window.set_always_on_top(true)
        {
            log::warn!("The window could not be kept on top again: {e}");
        }
    }
    if let Err(e) = window.show() {
        log::warn!("The window could not be shown: {e}");
    }
}

/// Saves where the main window is: when it closes, and shortly after it was moved or resized, so
/// a hard end (crash, `tauri dev` rebuilding) keeps it too. A maximized window keeps the size and
/// place it had before, to return to; a minimized one is not saved (its position is off screen
/// then).
pub(crate) fn save_window(app: &AppHandle) {
    let (Some(window), Some(settings)) = (
        app.get_webview_window(MAIN_WINDOW),
        app.try_state::<SharedSettings>(),
    ) else {
        return;
    };
    // Asked before the lock of the settings is taken: these calls wait for the main thread, where
    // synchronous commands may be waiting for that lock.
    if window.is_minimized().unwrap_or(false) {
        return;
    }
    let maximized = window.is_maximized().unwrap_or(false);
    let on_top = window.is_always_on_top().unwrap_or(false);
    let current = window.outer_position().ok().zip(window.inner_size().ok());
    let mut settings = lock_settings(&settings);
    let state = match (maximized, settings.window()) {
        (true, Some(before)) => WindowState {
            maximized: true,
            on_top,
            ..before
        },
        _ => {
            let Some((position, size)) = current else {
                return;
            };
            WindowState {
                x: position.x,
                y: position.y,
                width: size.width,
                height: size.height,
                maximized,
                on_top,
            }
        }
    };
    if let Err(e) = settings.set_window(state) {
        log::warn!("The window position could not be saved: {e}");
    }
}

/// While the window is dragged, its place is saved at most this often; the last place always.
pub(crate) const WINDOW_SAVE_INTERVAL: Duration = Duration::from_millis(500);

/// Starts the saver of the window's place. Without it the place is saved only on close.
pub(crate) fn window_saver(app: &AppHandle) -> Option<WindowSaver> {
    let app = app.clone();
    match Coalescer::start("window", WINDOW_SAVE_INTERVAL, move || save_window(&app)) {
        Ok(saver) => Some(WindowSaver(saver)),
        Err(e) => {
            log::warn!("The window position is saved only on close: {e}");
            None
        }
    }
}

/// All jobs, for the first render; later changes arrive as `JobsChanged`. Fails with the reason
/// when the database could not be opened at start.
#[tauri::command]
#[specta::specta]
pub(crate) fn jobs_snapshot(jobs: State<'_, Jobs>) -> Result<JobsSnapshot, AppError> {
    jobs.manager()?.snapshot()
}

/// Cancels a queued job, or asks a running one to stop.
#[tauri::command]
#[specta::specta]
pub(crate) fn cancel_job(jobs: State<'_, Jobs>, id: u32) -> Result<(), AppError> {
    jobs.manager()?.cancel(id)
}

/// Queues a failed, cancelled or interrupted job again; refused for what a new job of its kind would
/// be refused for (D230).
#[tauri::command]
#[specta::specta]
pub(crate) fn retry_job(jobs: State<'_, Jobs>, id: u32) -> Result<(), AppError> {
    muxo_core::retry::retry(jobs.manager()?, id)
}

/// Queues the download and installation of a tool package (Windows only, D15). Returns the job id;
/// progress arrives with `JobsChanged`.
#[tauri::command]
#[specta::specta]
pub(crate) fn install_tool(jobs: State<'_, Jobs>, tool: ToolPackage) -> Result<u32, AppError> {
    // Named `tool`, not `package`: the bindings use the name as is, and `package` is a reserved
    // word in TypeScript's strict mode.
    tool_install::enqueue_install(jobs.manager()?, tool)
}

/// Queues an update of a package to its newest release (D67); the same job as an installation.
#[tauri::command]
#[specta::specta]
pub(crate) fn update_tool(jobs: State<'_, Jobs>, tool: ToolPackage) -> Result<u32, AppError> {
    tool_install::enqueue_update(jobs.manager()?, tool)
}

/// Looks up the newest release of every package Muxo can install, against the one found (D67).
/// Goes to the internet, so only when the user asks for it.
#[tauri::command]
#[specta::specta]
pub(crate) async fn check_tool_updates(
    tools: State<'_, SharedTools>,
    last: State<'_, LastToolUpdates>,
) -> Result<UpdateCheck, AppError> {
    let locator = Arc::clone(&tools);
    let check = run_blocking("Looking for updates", move || {
        let mut status = muxo_core::tools::check_tools(&locator);
        let updates = tool_install::check_updates(&tool_install::HttpTransport::default(), &status);
        tool_install::apply_pending_updates(&mut status, &updates);
        Ok(UpdateCheck { updates, status })
    })
    .await?;
    *last.0.lock().unwrap_or_else(PoisonError::into_inner) = check.updates.clone();
    Ok(check)
}

/// The search for a newer Muxo as kept (D177), without going to the internet.
#[tauri::command]
#[specta::specta]
pub(crate) fn app_update(settings: State<'_, SharedSettings>) -> Result<AppUpdate, AppError> {
    let state = lock_settings(&settings).app_update();
    Ok(AppUpdate::of(state, &muxo_core::app_info().version, false))
}

/// Looks for a newer Muxo on GitHub (D177): with `forced` from "Check now", otherwise (at start)
/// only when switched on and a day after the last search. A failed search is kept and logged,
/// not returned as an error, so the start stays quiet and Settings › About shows it.
#[tauri::command]
#[specta::specta]
pub(crate) async fn check_app_update(
    settings: State<'_, SharedSettings>,
    forced: bool,
) -> Result<AppUpdate, AppError> {
    let before = lock_settings(&settings).app_update();
    let (found, checked_now) = run_blocking("Looking for a newer Muxo", move || {
        Ok(app_update::check(
            before,
            &HttpTransport::default(),
            app_update::now_secs(),
            forced,
        ))
    })
    .await?;
    let version = muxo_core::app_info().version;
    if !checked_now {
        return Ok(AppUpdate::of(found, &version, false));
    }
    if let Some(error) = &found.error {
        log::warn!("Looking for a newer Muxo failed: {error}");
    }
    // The switch may have changed while GitHub answered; keep it as it is now.
    let mut settings = lock_settings(&settings);
    let check_at_start = settings.app_update().check_at_start;
    let state = settings.set_app_update(AppUpdateState {
        check_at_start,
        ..found
    })?;
    Ok(AppUpdate::of(state, &version, true))
}

/// Saves "Check for a new version at start" (D177).
#[tauri::command]
#[specta::specta]
pub(crate) fn set_app_update_check(
    settings: State<'_, SharedSettings>,
    on: bool,
) -> Result<AppUpdate, AppError> {
    let mut settings = lock_settings(&settings);
    let kept = settings.app_update();
    let state = settings.set_app_update(AppUpdateState {
        check_at_start: on,
        ..kept
    })?;
    Ok(AppUpdate::of(state, &muxo_core::app_info().version, false))
}

/// Opens the page of the newer Muxo found in the browser (D177); the address is built from the
/// version, never taken from GitHub's answer.
#[tauri::command]
#[specta::specta]
pub(crate) async fn open_release_page(settings: State<'_, SharedSettings>) -> Result<(), AppError> {
    let state = lock_settings(&settings).app_update();
    let page = AppUpdate::of(state, &muxo_core::app_info().version, false)
        .release_page()
        .ok_or_else(|| {
            AppError::InvalidState(
                "No newer Muxo is known. Look again with \"Check now\" in Settings › About."
                    .to_owned(),
            )
        })?;
    run_blocking("Opening the release page", move || {
        platform::open_web_page(&page)
    })
    .await
}

/// What an update check found, and the tools with the updates pending from it (D67, D84).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheck {
    updates: Vec<tool_install::ToolUpdate>,
    status: ToolsStatus,
}

/// Where the files stand with remux and Quick-Edit, for the first render; later changes arrive
/// as `WorkChanged` (D83).
#[tauri::command]
#[specta::specta]
pub(crate) fn work_view(work: State<'_, SharedWork>) -> Result<WorkView, AppError> {
    Ok(work.view())
}

impl Database {
    fn open(&self) -> Result<(Arc<Db>, PathBuf), AppError> {
        match (&self.db, &self.dir) {
            (Some(db), Some(dir)) => Ok((Arc::clone(db), dir.clone())),
            _ => Err(AppError::InvalidState(
                "There is no database to back up: it could not be opened.".to_owned(),
            )),
        }
    }

    /// The data folder, which a restore needs; the database in it may be damaged (D231).
    fn folder(&self) -> Result<PathBuf, AppError> {
        self.dir.clone().ok_or_else(|| {
            AppError::InvalidState(
                "Nothing can be restored: the data folder is not available.".to_owned(),
            )
        })
    }

    fn failed(&self) -> std::sync::MutexGuard<'_, Option<String>> {
        self.restore_failed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// What holds Muxo's keys and logins in this session (D201): read for a backup with keys, given
/// those of a restored one, and asked what is missing after a restore.
struct KeyHolders {
    tmdb: SharedSecrets,
    subdl: SharedSubdl,
    opensubtitles: SharedOpenSubtitles,
    subsource: SharedSubSource,
    jimaku: SharedJimaku,
    servers: SharedServers,
    ssh_keys: SharedSshKeys,
}

impl KeyHolders {
    fn of(app: &AppHandle) -> KeyHolders {
        KeyHolders {
            tmdb: Arc::clone(&app.state::<SharedSecrets>()),
            subdl: Arc::clone(&app.state::<SharedSubdl>()),
            opensubtitles: Arc::clone(&app.state::<SharedOpenSubtitles>()),
            subsource: Arc::clone(&app.state::<SharedSubSource>()),
            jimaku: Arc::clone(&app.state::<SharedJimaku>()),
            servers: Arc::clone(&app.state::<SharedServers>()),
            ssh_keys: Arc::clone(&app.state::<SharedSshKeys>()),
        }
    }

    /// The API key of `entry`'s service; the OpenSubtitles account is no key.
    fn secrets(&self, entry: KeyringEntry) -> Option<&Secrets> {
        match entry {
            KeyringEntry::Tmdb => Some(&self.tmdb),
            KeyringEntry::Subdl => Some(self.subdl.secrets()),
            KeyringEntry::OpenSubtitles => Some(self.opensubtitles.secrets()),
            KeyringEntry::SubSource => Some(self.subsource.secrets()),
            KeyringEntry::Jimaku => Some(self.jimaku.secrets()),
            KeyringEntry::OpenSubtitlesAccount => None,
        }
    }

    /// Every key and login this session has, also those kept for the session only.
    fn collect(&self) -> Result<SecretBundle, AppError> {
        let mut bundle = SecretBundle::default();
        for entry in KeyringEntry::ALL {
            let value = match self.secrets(entry) {
                Some(secrets) => secrets.key().map(|key| key.as_str().to_owned()),
                None => self.opensubtitles.saved_account()?,
            };
            if let Some(value) = value {
                bundle.entries.insert(entry, value);
            }
        }
        let ids: Vec<u32> = servers::lock(&self.servers)
            .list()
            .iter()
            .map(|server| server.id)
            .collect();
        for id in ids {
            if let Some(key) = self.ssh_keys.key(id)? {
                bundle.ssh_keys.insert(id, key);
            }
        }
        Ok(bundle)
    }

    /// Keeps the keys and logins of `bundle` (keyring, else this session); an SSH key only for a
    /// server that is in the list. Returns what could not be kept.
    fn adopt(&self, bundle: SecretBundle) -> Vec<String> {
        let mut failed = Vec::new();
        for (entry, value) in bundle.entries {
            let kept = match self.secrets(entry) {
                Some(secrets) => ApiKey::new(&value)
                    .and_then(|key| secrets.set_key(key))
                    .map(drop),
                None => self.opensubtitles.adopt_account(&value).map(drop),
            };
            if let Err(e) = kept {
                failed.push(e.to_string());
            }
        }
        let listed: Vec<(u32, String)> = servers::lock(&self.servers)
            .list()
            .iter()
            .map(|server| (server.id, server.name.clone()))
            .collect();
        for (id, key) in bundle.ssh_keys {
            let Some((_, name)) = listed.iter().find(|(listed, _)| *listed == id) else {
                continue;
            };
            if let Err(e) = self.ssh_keys.adopt(id, &key) {
                failed.push(format!("{name}: {e}"));
            }
        }
        failed
    }

    /// What this PC lacks of what a restored database expects (D192).
    fn gaps(&self, tool_folders: &ToolFolders) -> Vec<RestoreGap> {
        let missing = |state: KeyState| state == KeyState::None;
        let mut gaps = Vec::new();
        for entry in KeyringEntry::ALL {
            let state = match self.secrets(entry) {
                Some(secrets) => secrets.status().state,
                None => self.opensubtitles.login_status().state,
            };
            if missing(state) {
                gaps.push(match entry {
                    KeyringEntry::Tmdb => RestoreGap::TmdbKey,
                    KeyringEntry::Subdl => RestoreGap::SubdlKey,
                    KeyringEntry::OpenSubtitles => RestoreGap::OpenSubtitlesKey,
                    KeyringEntry::OpenSubtitlesAccount => RestoreGap::OpenSubtitlesLogin,
                    KeyringEntry::SubSource => RestoreGap::SubSourceKey,
                    KeyringEntry::Jimaku => RestoreGap::JimakuKey,
                });
            }
        }
        let set_up: Vec<Server> = servers::lock(&self.servers)
            .list()
            .iter()
            .filter(|server| server.ssh_ready)
            .cloned()
            .collect();
        for server in set_up {
            match self.ssh_keys.has_key(server.id) {
                Ok(true) => {}
                Ok(false) => gaps.push(RestoreGap::ServerLogin { name: server.name }),
                // No keyring to look in: the Servers page says so itself.
                Err(e) => log::warn!("The SSH key of {} could not be looked up: {e}", server.name),
            }
        }
        gaps.extend(backup::missing_tool_folders(tool_folders));
        gaps
    }
}

/// Saves a copy of the database as `path` (D192), also while jobs run. With `password` the keys
/// and logins go in too, encrypted with it (D201); without, they stay in the system keyring only.
#[tauri::command]
#[specta::specta]
pub(crate) async fn back_up_database(
    app: AppHandle,
    database: State<'_, Database>,
    path: String,
    password: Option<String>,
) -> Result<(), AppError> {
    let (db, _) = database.open()?;
    let holders = KeyHolders::of(&app);
    run_blocking("Backing up the database", move || {
        let with_keys = match &password {
            Some(password) => {
                backup::check_password(password)?;
                Some((holders.collect()?, password.as_str()))
            }
            None => None,
        };
        backup::back_up(
            &db,
            Path::new(&path),
            with_keys
                .as_ref()
                .map(|(bundle, password)| (bundle, *password)),
        )
    })
    .await
}

/// Checks the backup at `path` and puts it in place at the next start (D192), also when the database
/// did not open (D231); refused while jobs wait or run, since the restore empties the job list.
#[tauri::command]
#[specta::specta]
pub(crate) async fn restore_database(
    database: State<'_, Database>,
    jobs: State<'_, Jobs>,
    path: String,
) -> Result<(), AppError> {
    let dir = database.folder()?;
    if let Ok(manager) = jobs.manager() {
        let busy = manager
            .snapshot()?
            .jobs
            .iter()
            .any(|job| matches!(job.state, JobState::Queued | JobState::Running));
        if busy {
            return Err(AppError::InvalidState(
                "Jobs are waiting or running. Restore once they are done or cancelled.".to_owned(),
            ));
        }
    }
    run_blocking("Preparing the restore", move || {
        backup::stage_restore(Path::new(&path), &dir)
    })
    .await
}

/// Whether a restore waits for the next start (D192).
#[tauri::command]
#[specta::specta]
pub(crate) fn restore_pending(database: State<'_, Database>) -> Result<bool, AppError> {
    Ok(database.dir.as_deref().is_some_and(backup::restore_pending))
}

/// Drops the restore that waits for the next start (D192).
#[tauri::command]
#[specta::specta]
pub(crate) fn cancel_restore(database: State<'_, Database>) -> Result<(), AppError> {
    let dir = database.folder()?;
    backup::cancel_restore(&dir)
}

/// After a restore (D192): what this PC lacks of what the restored database expects, whether keys
/// from the backup wait for their password (D201), or why the restore failed; `None` when there
/// was none. Asked at every start until the notice is dismissed, so it lists what is still
/// missing; with nothing missing and no keys waiting it is dismissed here. Not on the main thread:
/// it asks the keyring.
#[tauri::command]
#[specta::specta]
pub(crate) async fn restore_notice(
    app: AppHandle,
    database: State<'_, Database>,
) -> Result<Option<RestoreNotice>, AppError> {
    let failed = database.failed().clone();
    let due = match &database.db {
        Some(db) => backup::notice_due(db)?.then(|| Arc::clone(db)),
        None => None,
    };
    let Some(db) = due else {
        return Ok(failed.map(|failed| RestoreNotice {
            failed: Some(failed),
            gaps: Vec::new(),
            keys_waiting: false,
            list_restored: false,
        }));
    };
    notice_of(&app, db, failed).await.map(Some)
}

async fn notice_of(
    app: &AppHandle,
    db: Arc<Db>,
    failed: Option<String>,
) -> Result<RestoreNotice, AppError> {
    let tool_folders = lock_settings(&app.state::<SharedSettings>())
        .tool_folders()
        .clone();
    let holders = KeyHolders::of(app);
    run_blocking("Checking the restored settings", move || {
        let gaps = holders.gaps(&tool_folders);
        let keys_waiting = backup::keys_waiting(&db)?;
        let list_restored = backup::list_restored(&db)?;
        // Nothing left to set up: told once, then done.
        if gaps.is_empty() && failed.is_none() && !keys_waiting && !list_restored {
            backup::dismiss_notice(&db)?;
        }
        Ok(RestoreNotice {
            failed,
            gaps,
            keys_waiting,
            list_restored,
        })
    })
    .await
}

/// Takes the keys and logins of the restored backup with `password` (D201): into the keyring
/// (else for this session) and into the running services; the TMDB lookup starts with a key.
/// Answers with what is still missing. A wrong password changes nothing.
#[tauri::command]
#[specta::specta]
pub(crate) async fn import_backup_keys(
    app: AppHandle,
    database: State<'_, Database>,
    password: String,
) -> Result<RestoreNotice, AppError> {
    let (db, _) = database.open()?;
    let holders = KeyHolders::of(&app);
    let opened = Arc::clone(&db);
    let failed = run_blocking("Importing the keys", move || {
        let bundle = backup::open_keys(&opened, &password)?;
        let failed = holders.adopt(bundle);
        if failed.is_empty() {
            backup::drop_keys(&opened)?;
        }
        Ok(failed)
    })
    .await?;
    start_tmdb_lookup(
        &app.state::<Jobs>(),
        &app.state::<SharedLibrary>(),
        &app.state::<SharedSecrets>(),
    );
    if !failed.is_empty() {
        return Err(AppError::Internal(format!(
            "Some keys could not be kept: {}",
            failed.join(" ")
        )));
    }
    notice_of(&app, db, None).await
}

/// The notice after a restore was seen (D192); it does not come again.
#[tauri::command]
#[specta::specta]
pub(crate) fn dismiss_restore_notice(database: State<'_, Database>) -> Result<(), AppError> {
    *database.failed() = None;
    match &database.db {
        Some(db) => backup::dismiss_notice(db),
        None => Ok(()),
    }
}
