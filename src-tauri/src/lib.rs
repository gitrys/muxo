//! Tauri layer of Muxo: takes commands from the frontend, calls `muxo_core`, sends events back.
//! No application logic lives here (see AGENTS.md).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::time::Duration;

use muxo_core::analysis::{self, AnalysisTools, AnalyzeKind};
use muxo_core::audio_align::{self, AlignKind, AlignParams};
use muxo_core::audio_merge::{self, MergeKind, MergeRequest};
use muxo_core::audio_play::AudioWish;
use muxo_core::coalesce::Coalescer;
use muxo_core::db::Db;
use muxo_core::edits::{MoveDirection, TrackChange};
use muxo_core::external::{self, SubtitleStore};
use muxo_core::folders::favorites::CheckedFolder;
use muxo_core::folders::{
    self, Favorite, FavoriteListing, Favorites, FolderSidebar, FolderWatcher, Lister, TrashResult,
};
use muxo_core::instance_lock::InstanceLock;
use muxo_core::jobs::{self, Job, JobKind, JobManager, JobsSnapshot};
use muxo_core::language::{self, LanguageName, LanguageTag};
use muxo_core::library::{
    self, Direction, EditsApplied, HistoryStepped, LayoutCheck, Library, LibrarySnapshot, TrackEdit,
};
use muxo_core::logging::{self, LogLevel};
use muxo_core::output_name::{self, FileNamePreview, FileNaming};
use muxo_core::platform::PowerOffers;
use muxo_core::power::{AfterJobs, Power, PowerState};
use muxo_core::proposal::{self, NamePreview, TitleKind};
use muxo_core::python_env;
use muxo_core::quick_edit::{self, QuickEditKind};
use muxo_core::reach;
use muxo_core::remux::{self, RemuxKind, RemuxStarted};
use muxo_core::rules::{Keywords, Naming, RuleSet};
use muxo_core::scan::{Exclusions, SkippedPath};
use muxo_core::secrets::{KeyStatus, Keyring, KeyringStore, Secrets};
use muxo_core::seen::SeenValue;
use muxo_core::servers::monitor::{ServerMonitor, ServerStatus};
use muxo_core::servers::ssh::{self, SshKeys, SuspendOutcome};
use muxo_core::servers::{self, Server, ServerInput, Servers, SharedServers, wol};
use muxo_core::settings::{
    self, Appearance, AudioSyncLook, GroupList, MpvPlacement, Settings, SpeechFromOpen, Theme,
};
use muxo_core::sound::{self, SoundKind, SoundParams, SoundPlayer};
use muxo_core::speech;
use muxo_core::subdl::download::{
    self as subdl_download, Downloaded, Saved, TakeMode, TakeRequest,
};
use muxo_core::subdl::{Subdl, SubdlAccount, SubdlFile, SubdlQuery, SubdlResult};
use muxo_core::subtitles::cues;
use muxo_core::subtitles::hi::{self, HiRules};
use muxo_core::tmdb::{
    self, ApiKey, Query, Tmdb, TmdbFound, TmdbLimits, TmdbLookupKind, TmdbOption, TmdbType,
};
use muxo_core::tool_install::{self, HttpTransport, OnInstalled, ToolInstallKind};
use muxo_core::tools::{self, ToolLocator, ToolPackage, ToolsStatus};
use muxo_core::window_state::{Screen, WindowState};
use muxo_core::work::{self, WorkView};
use muxo_core::{
    AppError, crash_log, extract, file_cache, mkvmerge, platform, preview, retime, scan, sidecar,
    subtitle_process, sync, track_cues,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::window::{ProgressBarState, ProgressBarStatus};
use tauri::{AppHandle, Manager, State};
use tauri_specta::{Builder, ErrorHandlingMode, Event, collect_commands, collect_events};

mod commands;
use commands::subtitles::{CueCache, SUBTITLE_PREVIEWS, movable_subtitle};

/// The file list, shared between commands and the analysis thread.
type SharedLibrary = Arc<Mutex<Library>>;

/// The job system, or why it could not start (the app still runs; job commands report this).
struct Jobs(Result<JobManager, AppError>);

impl Jobs {
    fn manager(&self) -> Result<&JobManager, AppError> {
        self.0.as_ref().map_err(Clone::clone)
    }

    /// Refuses work on `path` while it is queued for or in a remux (Inventar 3.10). Without a job
    /// system nothing is remuxed, so nothing is locked. Changes by hand to the proposal need no
    /// call: the library refuses them itself (ta09 B2). This one is for the subtitle commands,
    /// which check before they copy files or queue a job.
    fn ensure_not_remuxing(&self, path: &str) -> Result<(), AppError> {
        match self.manager() {
            Ok(jobs) => remux::ensure_not_remuxing(&jobs.active_jobs(), path),
            Err(_) => Ok(()),
        }
    }
}

/// App settings that are not rules (D27), e.g. the output folder.
type SharedSettings = Mutex<Settings>;

/// The TMDB key (D29), shared with the lookup job.
type SharedSecrets = Arc<Secrets>;

/// The TMDB client with its cache, shared with the lookup job.
type SharedTmdb = Arc<Tmdb>;

/// The SubDL client with its cache and key (D71).
type SharedSubdl = Arc<Subdl>;

/// Where the programs are (D30), shared with the jobs that run them.
type SharedTools = Arc<ToolLocator>;

/// Where the copies of added subtitles go (D34), shared with the analysis; `None` without a data
/// folder.
struct Subtitles(Option<Arc<SubtitleStore>>);

/// Sends `LibraryChanged` (D36): at once for commands, at a bounded rate for background work.
struct LibrarySender(Arc<Coalescer>);

/// Sends `WorkChanged` (D83): where the files stand with being written, made from the newest jobs
/// and the file list when it is sent. The jobs report through `jobs_changed`; the file list
/// sends it right after itself, so the two never disagree for long.
struct WorkSender {
    /// The newest jobs, as the job system last reported them.
    jobs: Mutex<Vec<Job>>,
    library: SharedLibrary,
    sender: OnceLock<Coalescer>,
}

type SharedWork = Arc<WorkSender>;

impl WorkSender {
    /// The view now. Takes the lock of the jobs, then that of the list, never both at once.
    fn view(&self) -> WorkView {
        let jobs = self
            .jobs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        work::work_view(&jobs, library::lock(&self.library).files())
    }

    fn jobs_changed(&self, snapshot: &JobsSnapshot) {
        *self.jobs.lock().unwrap_or_else(PoisonError::into_inner) = snapshot.jobs.clone();
        if let Some(sender) = self.sender.get() {
            sender.soon();
        }
    }

    /// Sends at once; for the file list's sender, after it sent the list.
    fn send_now(&self) {
        if let Some(sender) = self.sender.get() {
            sender.now();
        }
    }
}

/// Saves the main window's place while it is moved or resized (D32), not only when it closes.
struct WindowSaver(Coalescer);

/// The PC's power while jobs run (D133), told of every change of the jobs.
type SharedPower = Arc<Power>;

/// The favorite folders of the sidebar (D37), shared with the background reads.
type SharedFavorites = Arc<Mutex<Favorites>>;

/// Reads the folders of the sidebar with a time limit (D37).
type SharedLister = Arc<Lister>;
type SharedWatcher = Arc<FolderWatcher>;

/// The online check of the servers (D50); `None` when its thread could not start.
struct Monitor(Option<ServerMonitor>);

/// The SSH keys of the servers in the system keyring (D51).
type SharedSshKeys = Arc<SshKeys>;

/// The servers after a setup, and the host key the server showed ("SHA256:…").
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SshSetUp {
    pub servers: Vec<Server>,
    pub fingerprint: String,
}

fn lock_settings(settings: &SharedSettings) -> std::sync::MutexGuard<'_, Settings> {
    // A panic while the lock was held leaves plain data behind, so the lock is reused.
    settings
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

// Settings that also live in a runtime object (ta_06 B7). The start and every setter apply them
// from `Settings` through these functions, so a saved value always takes effect at once.

fn apply_log_level(settings: &Settings) {
    logging::set_level(settings.log_level());
}

fn apply_tool_folders(settings: &Settings, tools: &ToolLocator) {
    tools.set_folders(settings.tool_folders().clone());
}

fn apply_tmdb_limits(settings: &Settings, tmdb_client: &Tmdb) {
    tmdb_client.set_limits(settings.tmdb_limits());
}

fn apply_file_naming(settings: &Settings, library: &mut Library) {
    library.set_file_naming(settings.file_naming().clone());
}

fn apply_sidecar_subtitles(settings: &Settings, store: &SubtitleStore) {
    store.set_sidecars(settings.sidecar_subtitles());
}

fn apply_keep_awake(settings: &Settings, power: &Power) {
    power.set_keep_awake(settings.keep_awake());
}

fn apply_after_jobs(settings: &Settings, power: &Power) {
    power.set_after_jobs(settings.after_jobs());
    power.set_after_jobs_server(settings.after_jobs_server());
}

/// Sent after every change of the file list, with the complete list.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct LibraryChanged(LibrarySnapshot);

/// Sent after every change of a job, with all jobs.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct JobsChanged(JobsSnapshot);

/// Where the files stand with remux and Quick-Edit (D83), after a change of the jobs or the list.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct WorkChanged(WorkView);

/// Whether the servers are online, sent whenever one changes (D50).
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct ServerStatusChanged(Vec<ServerStatus>);

/// What the PC's power does, sent whenever it changes (D133).
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct PowerChanged(PowerState);

/// Where Audio sync's sound is (D155), sent while it is open: the place in the reference and
/// whether it plays; `error`: it stopped for good (the sound card went away), Play opens it anew.
#[derive(Debug, Clone, PartialEq, Serialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct AudioPlayChanged {
    position_ms: Option<u32>,
    playing: bool,
    error: Option<String>,
}

/// A file in the folder open in the sidebar changed (D57); the sidebar lists it again.
#[derive(Debug, Clone, Serialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct FolderChanged {
    favorite_id: u32,
    rel_path: String,
}

/// Whether the SSH setup guide in Settings › Servers is open.
#[tauri::command]
#[specta::specta]
fn server_guide_open(settings: State<'_, SharedSettings>) -> Result<bool, AppError> {
    Ok(lock_settings(&settings).server_guide_open())
}

/// Opens or folds in the SSH setup guide; kept for the next start.
#[tauri::command]
#[specta::specta]
fn set_server_guide_open(
    settings: State<'_, SharedSettings>,
    open: bool,
) -> Result<bool, AppError> {
    lock_settings(&settings).set_server_guide_open(open)
}

/// Where the measurements of Audio sync read how many GB of decoded tracks they keep (D153).
struct DecodedLimit(Arc<AtomicU32>);

/// How many GB of tracks decoded for Audio sync are kept (D153).
#[tauri::command]
#[specta::specta]
fn decoded_audio_limit(settings: State<'_, SharedSettings>) -> Result<u32, AppError> {
    Ok(lock_settings(&settings).decoded_audio_gb())
}

/// Keeps `gb` inside its limits; the next measurement keeps that much. The value as saved comes
/// back.
#[tauri::command]
#[specta::specta]
fn set_decoded_audio_limit(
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
fn audio_sync_look(settings: State<'_, SharedSettings>) -> Result<AudioSyncLook, AppError> {
    Ok(lock_settings(&settings).audio_sync_look())
}

/// Keeps the look of the waveform dock, inside its limits; the value as saved comes back.
#[tauri::command]
#[specta::specta]
fn set_audio_sync_look(
    settings: State<'_, SharedSettings>,
    look: AudioSyncLook,
) -> Result<AudioSyncLook, AppError> {
    lock_settings(&settings).set_audio_sync_look(look)
}

/// mpv's playback speed (D64); 1 is normal speed.
#[tauri::command]
#[specta::specta]
fn playback_speed(settings: State<'_, SharedSettings>) -> Result<f64, AppError> {
    Ok(lock_settings(&settings).playback_speed())
}

/// Sets mpv's playback speed (0.25 to 4).
#[tauri::command]
#[specta::specta]
fn set_playback_speed(settings: State<'_, SharedSettings>, speed: f64) -> Result<f64, AppError> {
    lock_settings(&settings).set_playback_speed(speed)
}

/// Plays the listed file `path` of the request in mpv with its subtitle track `trackId` (D64)
/// and the audio track `audioTrackId` (D100; none: the file's default), in mpv's own window; Muxo
/// does not wait for it.
#[tauri::command]
#[specta::specta]
async fn play_with_subtitle(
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
fn screens_of(window: &tauri::WebviewWindow) -> Vec<Screen> {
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
fn mpv_window(app: &AppHandle, settings: &SharedSettings) -> preview::MpvWindow {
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
const EMBEDDED_MPV_WAIT: Duration = Duration::from_secs(5);

/// mpv in the editor takes the mouse, so its own controls (OSC) show (D109 addendum): mpv makes its
/// window in Muxo's child window `embed` a disabled one. Off the caller's thread, until mpv has made
/// it or [`EMBEDDED_MPV_WAIT`] is over; an mpv shown again finds its window enabled already.
fn let_embedded_mpv_take_the_mouse(embed: Option<isize>) {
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
fn mpv_placement(settings: State<'_, SharedSettings>) -> Result<MpvPlacement, AppError> {
    Ok(lock_settings(&settings).mpv_placement())
}

#[tauri::command]
#[specta::specta]
fn set_mpv_placement(
    settings: State<'_, SharedSettings>,
    placement: MpvPlacement,
) -> Result<MpvPlacement, AppError> {
    lock_settings(&settings).set_mpv_placement(placement)
}

/// Whether an mpv Muxo starts stays above other windows (D107).
#[tauri::command]
#[specta::specta]
fn mpv_on_top(settings: State<'_, SharedSettings>) -> Result<bool, AppError> {
    Ok(lock_settings(&settings).mpv_on_top())
}

/// What the PC's power does now (D133); later changes arrive as `PowerChanged`.
#[tauri::command]
#[specta::specta]
fn power_state(power: State<'_, SharedPower>) -> Result<PowerState, AppError> {
    Ok(power.state())
}

/// Saves "Keep the PC awake while jobs run" (D133); it holds or lets go at once. Not on the main
/// thread: under Linux taking the hold waits a moment for `systemd-inhibit`.
#[tauri::command]
#[specta::specta]
async fn set_keep_awake(
    settings: State<'_, SharedSettings>,
    power: State<'_, SharedPower>,
    on: bool,
) -> Result<PowerState, AppError> {
    let on = lock_settings(&settings).set_keep_awake(on)?;
    let power = Arc::clone(&power);
    tauri::async_runtime::spawn_blocking(move || power.set_keep_awake(on))
        .await
        .map_err(|e| AppError::Internal(format!("Keeping the PC awake failed: {e}.")))
}

/// Saves what the PC does when all jobs are done after a remux (D134); a waiting countdown takes
/// it at once, "Nothing" stops it.
#[tauri::command]
#[specta::specta]
async fn set_after_jobs(
    settings: State<'_, SharedSettings>,
    power: State<'_, SharedPower>,
    action: AfterJobs,
) -> Result<PowerState, AppError> {
    let action = lock_settings(&settings).set_after_jobs(action)?;
    let power = Arc::clone(&power);
    tauri::async_runtime::spawn_blocking(move || power.set_after_jobs(action))
        .await
        .map_err(|e| AppError::Internal(format!("Saving the action after the jobs failed: {e}.")))
}

/// What the system offers of the actions after the jobs now (D134 addendum 2), for greying out
/// the ones it does not; asked each time, hibernation can be turned off while Muxo runs.
#[tauri::command]
#[specta::specta]
async fn power_offers(power: State<'_, SharedPower>) -> Result<PowerOffers, AppError> {
    let power = Arc::clone(&power);
    tauri::async_runtime::spawn_blocking(move || power.offers())
        .await
        .map_err(|e| AppError::Internal(format!("Asking the system failed: {e}.")))
}

/// Stops the countdown before the action after the jobs (D134); the setting stays.
#[tauri::command]
#[specta::specta]
async fn cancel_after_jobs(power: State<'_, SharedPower>) -> Result<PowerState, AppError> {
    let power = Arc::clone(&power);
    tauri::async_runtime::spawn_blocking(move || power.cancel())
        .await
        .map_err(|e| AppError::Internal(format!("Cancelling the action failed: {e}.")))
}

/// Saves the server put to sleep when all jobs are done after a remux (D162); a waiting countdown
/// takes it at once, `None` stops it unless an action is chosen.
#[tauri::command]
#[specta::specta]
async fn set_after_jobs_server(
    settings: State<'_, SharedSettings>,
    power: State<'_, SharedPower>,
    id: Option<u32>,
) -> Result<PowerState, AppError> {
    let id = lock_settings(&settings).set_after_jobs_server(id)?;
    let power = Arc::clone(&power);
    tauri::async_runtime::spawn_blocking(move || power.set_after_jobs_server(id))
        .await
        .map_err(|e| AppError::Internal(format!("Saving the server after the jobs failed: {e}.")))
}

/// Does the waiting action after the jobs at once (D134). Returns after it: after a sleep, once
/// the PC is awake again; the state then carries a failure, if any.
#[tauri::command]
#[specta::specta]
async fn after_jobs_now(power: State<'_, SharedPower>) -> Result<PowerState, AppError> {
    let power = Arc::clone(&power);
    tauri::async_runtime::spawn_blocking(move || power.act_now())
        .await
        .map_err(|e| AppError::Internal(format!("The action after the jobs failed: {e}.")))?
}

/// "Show mpv inside Muxo" (D109, D146): the setting, and whether this system can (Windows).
#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "camelCase")]
struct MpvInEditor {
    on: bool,
    supported: bool,
}

/// Whether mpv shows in the editor of a subtitle (D109), and whether the system can.
#[tauri::command]
#[specta::specta]
fn mpv_in_editor(settings: State<'_, SharedSettings>) -> Result<MpvInEditor, AppError> {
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
fn set_mpv_in_editor(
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
fn close_embedded_mpv(cue_mpv: &CueMpv) {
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
async fn set_mpv_on_top(
    settings: State<'_, SharedSettings>,
    cue_mpv: State<'_, CueMpv>,
    on: bool,
) -> Result<bool, AppError> {
    let on = lock_settings(&settings).set_mpv_on_top(on)?;
    let ipc = cue_mpv.ipc.clone();
    tauri::async_runtime::spawn_blocking(move || preview::set_on_top(&ipc, on))
        .await
        .map_err(|e| AppError::Internal(format!("Asking mpv failed: {e}.")))??;
    Ok(on)
}

/// The mpv the cue list and a sync by hand control (D75, D104): its channel, what it was started
/// with, and the folder of previews of moved cues (`None` without a data folder).
struct CueMpv {
    ipc: PathBuf,
    shown: Mutex<Option<preview::Shown>>,
    previews: Option<PathBuf>,
}

impl CueMpv {
    fn shown(&self) -> Option<preview::Shown> {
        self.shown
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    fn set_shown(&self, now: preview::Shown) {
        *self
            .shown
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(now);
    }

    /// Where the preview of track `track_id` of `path` goes (D104).
    fn preview_of(&self, path: &str, track_id: u32) -> Result<PathBuf, AppError> {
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
async fn mpv_show_at(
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
    let ipc = cue_mpv.ipc.clone();
    let before = cue_mpv.shown();
    let now = tauri::async_runtime::spawn_blocking(move || {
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
            &ipc,
            before.as_ref(),
        )
    })
    .await
    .map_err(|e| AppError::Internal(format!("mpv could not be started: {e}.")))??;
    let_embedded_mpv_take_the_mouse(now.embed);
    cue_mpv.set_shown(now);
    Ok(())
}

/// Moves the preview of the added subtitle `trackId` of `path` as `retime` says (D104); Muxo's
/// copy stays. Returns whether the mpv Muxo controls shows that preview and read it again;
/// `false`: it shows something else or is closed ("Show in mpv" starts it).
#[tauri::command]
#[specta::specta]
async fn mpv_preview(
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
    tauri::async_runtime::spawn_blocking(move || {
        retime::write_preview(&copy, charset.as_deref(), retime, &file)?;
        if showing {
            preview::reload_subtitle(&ipc)
        } else {
            Ok(false)
        }
    })
    .await
    .map_err(|e| AppError::Internal(format!("The preview failed: {e}.")))?
}

/// Where the mpv Muxo controls is, in ms (D104); `None` when it is closed.
#[tauri::command]
#[specta::specta]
async fn mpv_position(cue_mpv: State<'_, CueMpv>) -> Result<Option<u32>, AppError> {
    let ipc = cue_mpv.ipc.clone();
    tauri::async_runtime::spawn_blocking(move || preview::position(&ipc))
        .await
        .map_err(|e| AppError::Internal(format!("Asking mpv failed: {e}.")))?
}

/// Between two looks at Audio sync's sound (D155): often while it plays, so the line follows it,
/// rarely while it stands still.
const AUDIO_TICK_PLAYING: Duration = Duration::from_millis(20);
const AUDIO_TICK_PAUSED: Duration = Duration::from_millis(100);

/// At most this often the page is told where Audio sync's sound is, while nothing else changed.
const AUDIO_EVENT_EVERY: Duration = Duration::from_millis(100);

/// Audio sync's sound while it is open (D155), kept by `core` (ta06 B3).
type AudioSound = sound::SoundSessions;

fn lock_player(player: &Mutex<SoundPlayer>) -> std::sync::MutexGuard<'_, SoundPlayer> {
    player.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether the sound of a pair can be heard (D155): prepared for the sound card's rate, being
/// prepared by a job (its id), or not at all, as no sound card answers.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "state", rename_all = "camelCase")]
enum SoundReady {
    Ready,
    Preparing { job: u32 },
    NoOutput { message: String },
}

/// The sound of Audio sync's pair to hear it (D155): a measurement keeps it; what is missing (a
/// pair measured before, another rate of the sound card, tracks gone over the limit) is prepared
/// by a job, or the one already preparing this reference is named.
#[tauri::command]
#[specta::specta]
async fn audio_sync_sound(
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
fn open_sound(dir: &Path, wish: &AudioWish) -> Result<SoundPlayer, AppError> {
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
fn apply_wish(player: &mut SoundPlayer, wish: &AudioWish) -> Result<(), AppError> {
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
async fn audio_sync_play(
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
fn watch_sound(app: AppHandle, player: Arc<Mutex<SoundPlayer>>, stop: Arc<AtomicBool>) {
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

/// mpv in the editor (D109): the place in the window mpv is shown on, in physical
/// pixels from the top left of the window's inside (the page multiplies by `devicePixelRatio`,
/// which has the zoom in it). Width or height 0: the place cannot be seen now. `covered`: a part of
/// Muxo's page lies over it (a dropdown, menu, message or dialog), which the child window would
/// hide; it steps aside meanwhile, and mpv goes on.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
struct PinArea {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    covered: bool,
}

/// The child window of Muxo's that mpv draws into, once made, and whether it is shown (D109).
#[derive(Default)]
struct MpvPin {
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
fn mpv_pin_area(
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
fn window_handle(window: &tauri::WebviewWindow) -> Result<isize, AppError> {
    window
        .hwnd()
        .map(|handle| handle.0 as isize)
        .map_err(|e| AppError::Internal(format!("Muxo's window handle could not be read: {e}.")))
}

/// Not under Linux (D109): mpv stays a window of its own there.
#[cfg(not(windows))]
fn window_handle(_window: &tauri::WebviewWindow) -> Result<isize, AppError> {
    Err(AppError::InvalidState(
        "mpv in the editor works under Windows only.".to_owned(),
    ))
}

/// Steps the mpv Muxo controls by a frame or a time (D104) and returns where it is then; `None`
/// when it is closed.
#[tauri::command]
#[specta::specta]
async fn mpv_step(
    cue_mpv: State<'_, CueMpv>,
    step: preview::MpvStep,
) -> Result<Option<u32>, AppError> {
    let ipc = cue_mpv.ipc.clone();
    tauri::async_runtime::spawn_blocking(move || preview::step(&ipc, step))
        .await
        .map_err(|e| AppError::Internal(format!("Asking mpv failed: {e}.")))?
}

/// The tracks of a file for the Audio Sync tab (D141): a video, or a bare audio file, which is
/// not listed in the library and is read directly.
#[tauri::command]
#[specta::specta]
async fn audio_tracks(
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
struct AlignCache(Option<PathBuf>);

/// The peaks of `from_ms`..`to_ms` of audio track `track_id` of `path` in `buckets` slices, for
/// the waveform of the Audio sync tab (D143). Only a track a measurement decoded is drawn;
/// nothing is decoded here.
#[tauri::command]
#[specta::specta]
async fn audio_peaks(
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
async fn audio_onsets(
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
async fn start_audio_align(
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
async fn start_audio_merge(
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
async fn reveal_audio_merged(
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

/// Shows a listed file in the system's file manager.
#[tauri::command]
#[specta::specta]
async fn reveal_file(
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

fn saved_output_dir(settings: &SharedSettings) -> Result<PathBuf, AppError> {
    lock_settings(settings)
        .output_dir()
        .map(Path::to_path_buf)
        .ok_or_else(|| AppError::InvalidState("No output folder is chosen yet.".to_owned()))
}

/// The server that holds `path` when the online check found it off; `None` while that check does
/// not run.
fn offline_server_for(monitor: &Monitor, path: &Path) -> Option<String> {
    monitor.0.as_ref()?.offline_server_for(path)
}

/// Checks in the background that the video `path` can be reached before mpv plays it (D114). The
/// playing itself then runs on the command's own thread, not the main thread: the child window
/// for mpv is made by `mpv_pin_area`, and handing mpv the mouse has a thread of its own.
async fn check_video(app: &AppHandle, path: &str) -> Result<(), AppError> {
    let app = app.clone();
    let video = PathBuf::from(path);
    run_blocking("Checking the video", move || {
        reach::check_path(&video, offline_server_in(&app, &video))
    })
    .await
}

/// Whether `path` is neither queued for nor in a remux, asked through the app from a thread of its
/// own; see [`Jobs::ensure_not_remuxing`].
fn not_remuxing(app: &AppHandle, path: &Path) -> bool {
    app.try_state::<Jobs>()
        .is_none_or(|jobs| jobs.ensure_not_remuxing(&path.to_string_lossy()).is_ok())
}

/// [`offline_server_for`] through the app, for work on a thread of its own (D114).
fn offline_server_in(app: &AppHandle, path: &Path) -> Option<String> {
    let monitor = app.try_state::<Monitor>()?;
    offline_server_for(&monitor, path)
}

/// Shows `path` in the file manager after checking, in the background, that its server answers
/// and the file is there (D114): asked on the main thread, a server that is off froze the window.
async fn reveal_checked(app: AppHandle, path: PathBuf) -> Result<(), AppError> {
    run_blocking("Showing the file", move || {
        reach::check_path(&path, offline_server_in(&app, &path))?;
        platform::reveal_in_file_manager(&path)
    })
    .await
}

/// The favorite folders of the sidebar, in the order the user chose (D37).
#[tauri::command]
#[specta::specta]
fn favorite_folders(favorites: State<'_, SharedFavorites>) -> Result<Vec<Favorite>, AppError> {
    Ok(folders::lock(&favorites).list().to_vec())
}

/// Adds a folder chosen in the dialog as the last favorite; returns all favorites.
#[tauri::command]
#[specta::specta]
async fn add_favorite_folder(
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
fn rename_favorite_folder(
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
fn move_favorite_folder(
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
fn remove_favorite_folder(
    favorites: State<'_, SharedFavorites>,
    watcher: State<'_, SharedWatcher>,
    id: u32,
) -> Result<Vec<Favorite>, AppError> {
    let mut favorites = folders::lock(&favorites);
    favorites.remove(id)?;
    watcher.stop_favorite(id);
    Ok(favorites.list().to_vec())
}

/// The servers in the order they were added (D50).
#[tauri::command]
#[specta::specta]
fn servers(servers: State<'_, SharedServers>) -> Result<Vec<Server>, AppError> {
    Ok(servers::lock(&servers).list().to_vec())
}

/// Adds a server from the settings; returns all servers. It is checked at once.
#[tauri::command]
#[specta::specta]
fn add_server(
    servers: State<'_, SharedServers>,
    monitor: State<'_, Monitor>,
    server: ServerInput,
) -> Result<Vec<Server>, AppError> {
    let list = {
        let mut servers = servers::lock(&servers);
        servers.add(&server)?;
        servers.list().to_vec()
    };
    check_servers_now(&monitor);
    Ok(list)
}

/// Replaces the fields of server `id`; returns all servers. It is checked again at once.
#[tauri::command]
#[specta::specta]
fn update_server(
    servers: State<'_, SharedServers>,
    monitor: State<'_, Monitor>,
    keys: State<'_, SharedSshKeys>,
    id: u32,
    server: ServerInput,
) -> Result<Vec<Server>, AppError> {
    let (list, voided) = {
        let mut servers = servers::lock(&servers);
        let was_ready = servers.get(id)?.ssh_ready;
        let updated = servers.update(id, &server)?;
        (servers.list().to_vec(), was_ready && !updated.ssh_ready)
    };
    // Another host, user or command: the old key no longer fits (D51).
    if voided && let Err(e) = keys.forget(id) {
        log::warn!("The SSH key of server {id} stays in the keyring: {e}");
    }
    check_servers_now(&monitor);
    Ok(list)
}

#[tauri::command]
#[specta::specta]
fn remove_server(
    servers: State<'_, SharedServers>,
    monitor: State<'_, Monitor>,
    keys: State<'_, SharedSshKeys>,
    settings: State<'_, SharedSettings>,
    power: State<'_, SharedPower>,
    id: u32,
) -> Result<Vec<Server>, AppError> {
    let list = {
        let mut servers = servers::lock(&servers);
        servers.remove(id)?;
        servers.list().to_vec()
    };
    if let Err(e) = keys.forget(id) {
        log::warn!("The SSH key of removed server {id} stays in the keyring: {e}");
    }
    // A removed server is not put to sleep after the jobs any more (D162).
    let chosen = lock_settings(&settings).after_jobs_server() == Some(id);
    if chosen {
        lock_settings(&settings).set_after_jobs_server(None)?;
        power.set_after_jobs_server(None);
    }
    check_servers_now(&monitor);
    Ok(list)
}

/// Sets up suspend by SSH with the user's password, used once and never kept (D51).
#[tauri::command]
#[specta::specta]
async fn set_up_server_ssh(
    servers: State<'_, SharedServers>,
    keys: State<'_, SharedSshKeys>,
    id: u32,
    password: String,
) -> Result<SshSetUp, AppError> {
    let (servers, keys) = (Arc::clone(&servers), Arc::clone(&keys));
    run_blocking("Setting up SSH", move || {
        let fingerprint = ssh::set_up(&servers, &keys, id, &password)?;
        drop(password);
        Ok(SshSetUp {
            servers: servers::lock(&servers).list().to_vec(),
            fingerprint,
        })
    })
    .await
}

/// The authorized_keys line of server `id`, for a server that takes no passwords; makes the key
/// in the keyring when there is none yet (D51).
#[tauri::command]
#[specta::specta]
fn server_ssh_key_line(
    servers: State<'_, SharedServers>,
    keys: State<'_, SharedSshKeys>,
    id: u32,
) -> Result<String, AppError> {
    ssh::key_line(&servers, &keys, id)
}

/// Finishes a setup by hand once the line is on the server: logs in with the key.
#[tauri::command]
#[specta::specta]
async fn confirm_server_ssh(
    servers: State<'_, SharedServers>,
    keys: State<'_, SharedSshKeys>,
    id: u32,
) -> Result<SshSetUp, AppError> {
    let (servers, keys) = (Arc::clone(&servers), Arc::clone(&keys));
    run_blocking("Checking the key", move || {
        let fingerprint = ssh::confirm(&servers, &keys, id)?;
        Ok(SshSetUp {
            servers: servers::lock(&servers).list().to_vec(),
            fingerprint,
        })
    })
    .await
}

/// Logs in with Muxo's key without running anything; returns the host key fingerprint.
#[tauri::command]
#[specta::specta]
async fn test_server_ssh(
    servers: State<'_, SharedServers>,
    keys: State<'_, SharedSshKeys>,
    id: u32,
) -> Result<String, AppError> {
    let (servers, keys) = (Arc::clone(&servers), Arc::clone(&keys));
    run_blocking("Testing SSH", move || ssh::test(&servers, &keys, id)).await
}

/// Suspends server `id` by SSH, then checks it often so "offline" shows soon.
#[tauri::command]
#[specta::specta]
async fn suspend_server(
    servers: State<'_, SharedServers>,
    keys: State<'_, SharedSshKeys>,
    monitor: State<'_, Monitor>,
    id: u32,
) -> Result<SuspendOutcome, AppError> {
    let (servers, keys) = (Arc::clone(&servers), Arc::clone(&keys));
    let outcome = run_blocking("Suspending", move || ssh::suspend(&servers, &keys, id)).await?;
    if let Some(monitor) = &monitor.0 {
        monitor.check_often();
    }
    Ok(outcome)
}

/// Forgets the SSH setup of server `id` (key and host key); returns all servers.
#[tauri::command]
#[specta::specta]
fn reset_server_ssh(
    servers: State<'_, SharedServers>,
    keys: State<'_, SharedSshKeys>,
    id: u32,
) -> Result<Vec<Server>, AppError> {
    ssh::reset(&servers, &keys, id)?;
    Ok(servers::lock(&servers).list().to_vec())
}

/// Whether each server is online now; later changes come as `ServerStatusChanged`.
#[tauri::command]
#[specta::specta]
fn server_statuses(monitor: State<'_, Monitor>) -> Result<Vec<ServerStatus>, AppError> {
    monitor
        .0
        .as_ref()
        .map(ServerMonitor::statuses)
        .ok_or_else(|| {
            AppError::Internal(
                "The online check of the servers is not running; see the log.".to_owned(),
            )
        })
}

/// Sends Wake on LAN to server `id` and then checks it often, so "online" shows soon. In the
/// background: finding the adapter toward the server resolves its name (D50 addendum).
#[tauri::command]
#[specta::specta]
async fn wake_server(
    servers: State<'_, SharedServers>,
    monitor: State<'_, Monitor>,
    id: u32,
) -> Result<(), AppError> {
    let server = servers::lock(&servers).get(id)?.clone();
    run_blocking("Wake on LAN", move || wol::wake(&server)).await?;
    if let Some(monitor) = &monitor.0 {
        monitor.check_often();
    }
    Ok(())
}

fn check_servers_now(monitor: &Monitor) {
    if let Some(monitor) = &monitor.0 {
        monitor.check_now();
    }
}

/// One folder of favorite `id` (`relPath` inside it, "" for the favorite). Reads on a background
/// thread with a time limit, so a sleeping drive never stops the window (D37).
#[tauri::command]
#[specta::specta]
async fn list_favorite_folder(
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
async fn trash_favorite_entries(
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
async fn reveal_favorite_entry(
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
fn episode_codes(names: Vec<String>) -> Result<Vec<Option<muxo_core::series::CodeSpan>>, AppError> {
    Ok(names
        .iter()
        .map(|name| muxo_core::series::episode_code_span(name))
        .collect())
}

/// The rows of the Audio sync list (D150): references and the files whose tracks are added,
/// paired by episode, else by name. Paths only; nothing is read.
#[tauri::command]
#[specta::specta]
fn pair_audio_files(
    references: Vec<String>,
    others: Vec<String>,
) -> Result<Vec<muxo_core::series::FilePair>, AppError> {
    Ok(muxo_core::series::pair_files(&references, &others))
}

/// For each subtitle file name, the index in `videos` (file names) of the one video it surely
/// belongs to, else null (D44). Names only; the disk is not touched.
#[tauri::command]
#[specta::specta]
async fn suggest_videos(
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
async fn match_episodes(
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
async fn open_favorite_folder(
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
fn folder_sidebar(settings: State<'_, SharedSettings>) -> Result<FolderSidebar, AppError> {
    Ok(lock_settings(&settings).folder_sidebar().clone())
}

/// Saves it; returns it as kept (width within bounds, valid kinds).
#[tauri::command]
#[specta::specta]
fn set_folder_sidebar(
    settings: State<'_, SharedSettings>,
    sidebar: FolderSidebar,
) -> Result<FolderSidebar, AppError> {
    lock_settings(&settings).set_folder_sidebar(sidebar)
}

/// The profiles folded in Settings › Profiles, by name.
#[tauri::command]
#[specta::specta]
fn collapsed_profiles(settings: State<'_, SharedSettings>) -> Result<Vec<String>, AppError> {
    Ok(lock_settings(&settings).collapsed_profiles().to_vec())
}

/// Saves them; returns them as kept (trimmed, each once).
#[tauri::command]
#[specta::specta]
fn set_collapsed_profiles(
    settings: State<'_, SharedSettings>,
    names: Vec<String>,
) -> Result<Vec<String>, AppError> {
    lock_settings(&settings).set_collapsed_profiles(names)
}

/// The collapsed sections of `list`, by id (D160).
#[tauri::command]
#[specta::specta]
fn collapsed_groups(
    settings: State<'_, SharedSettings>,
    list: GroupList,
) -> Result<Vec<String>, AppError> {
    Ok(lock_settings(&settings).collapsed_groups(list).to_vec())
}

/// Saves them; returns them as kept (trimmed, each once).
#[tauri::command]
#[specta::specta]
fn set_collapsed_groups(
    settings: State<'_, SharedSettings>,
    list: GroupList,
    ids: Vec<String>,
) -> Result<Vec<String>, AppError> {
    lock_settings(&settings).set_collapsed_groups(list, ids)
}

/// Runs `work` on a background thread: for anything that touches a disk that may hang.
async fn run_blocking<T: Send + 'static>(
    what: &str,
    work: impl FnOnce() -> Result<T, AppError> + Send + 'static,
) -> Result<T, AppError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| AppError::Internal(format!("{what} failed: {e}.")))?
}

/// The folder of `muxo.log` and `crash.log`; `None` without a data folder.
struct LogDir(Option<PathBuf>);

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
fn log_settings(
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
fn set_log_level(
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
async fn recent_log(log_dir: State<'_, LogDir>) -> Result<logging::RecentLog, AppError> {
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
fn log_auto_refresh(settings: State<'_, SharedSettings>) -> Result<bool, AppError> {
    Ok(lock_settings(&settings).log_auto_refresh())
}

/// Switches it on or off; kept for the next start.
#[tauri::command]
#[specta::specta]
fn set_log_auto_refresh(settings: State<'_, SharedSettings>, on: bool) -> Result<bool, AppError> {
    lock_settings(&settings).set_log_auto_refresh(on)
}

/// Opens the folder of the log files in the file manager.
#[tauri::command]
#[specta::specta]
fn open_log_folder(log_dir: State<'_, LogDir>) -> Result<(), AppError> {
    let dir = log_dir.0.as_ref().ok_or_else(|| {
        AppError::InvalidState(
            "There is no log folder: the data folder is not available.".to_owned(),
        )
    })?;
    std::fs::create_dir_all(dir)
        .map_err(|e| AppError::Internal(format!("The log folder could not be made: {e}.")))?;
    platform::open_folder(dir)
}

/// Where the TMDB key is: in the keyring, for this session only, or nowhere (D29).
#[tauri::command]
#[specta::specta]
fn tmdb_status(secrets: State<'_, SharedSecrets>) -> Result<KeyStatus, AppError> {
    Ok(secrets.status())
}

/// Checks the TMDB key with TMDB, keeps it (keyring, else this session) and looks up the films
/// and series without an answer. The key never goes back to the frontend.
#[tauri::command]
#[specta::specta]
async fn set_tmdb_key(
    library: State<'_, SharedLibrary>,
    jobs: State<'_, Jobs>,
    secrets: State<'_, SharedSecrets>,
    tmdb_client: State<'_, SharedTmdb>,
    key: String,
) -> Result<KeyStatus, AppError> {
    let key = ApiKey::new(&key)?;
    let (secrets_for_check, client) = (Arc::clone(&secrets), Arc::clone(&tmdb_client));
    let status = tauri::async_runtime::spawn_blocking(move || {
        client.check_key(&key)?;
        secrets_for_check.set_key(key)
    })
    .await
    .map_err(|e| AppError::Internal(format!("Checking the TMDB key failed: {e}.")))??;
    start_tmdb_lookup(&jobs, &library, &secrets);
    Ok(status)
}

/// What Muxo searches TMDB for with the listed file `path` (series name or title and year), to
/// fill the search field (6b).
#[tauri::command]
#[specta::specta]
fn tmdb_query_of(library: State<'_, SharedLibrary>, path: String) -> Result<Query, AppError> {
    library::lock(&library).tmdb_query_of(&path)
}

/// Films and series on TMDB for a title (and year), most similar first, to choose from (6b).
#[tauri::command]
#[specta::specta]
async fn tmdb_search(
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
    tauri::async_runtime::spawn_blocking(move || client.search_options(&key, &title, year))
        .await
        .map_err(|e| AppError::Internal(format!("The TMDB search failed: {e}.")))?
}

/// Takes the film or series `id` as the TMDB match of the listed file `path` (its series for an
/// episode), chosen by the user (6b). Title, year and language come from TMDB itself.
#[tauri::command]
#[specta::specta]
async fn set_tmdb_match(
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
    let found = tauri::async_runtime::spawn_blocking(move || client.details(&key, kind, id))
        .await
        .map_err(|e| AppError::Internal(format!("Reading the TMDB match failed: {e}.")))??;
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
fn set_tmdb_not_found(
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

/// Drops the TMDB answer of the listed file `path` (its series for an episode), also one chosen
/// by the user, and looks it up again (6b), asking TMDB itself rather than the cache.
#[tauri::command]
#[specta::specta]
fn retry_tmdb_lookup(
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
fn tmdb_key(secrets: &Secrets) -> Result<ApiKey, AppError> {
    secrets.key().ok_or_else(|| {
        AppError::InvalidState("No TMDB key: add it under Settings › TMDB.".to_owned())
    })
}

/// Forgets the TMDB key (keyring and session). Answers already found stay.
#[tauri::command]
#[specta::specta]
fn remove_tmdb_key(secrets: State<'_, SharedSecrets>) -> Result<KeyStatus, AppError> {
    secrets.remove_key()
}

/// Where the SubDL key is: in the keyring, for this session only, or nowhere (D71).
#[tauri::command]
#[specta::specta]
fn subdl_status(subdl: State<'_, SharedSubdl>) -> Result<KeyStatus, AppError> {
    Ok(subdl.status())
}

/// Checks the SubDL key with SubDL and keeps it (keyring, else this session); empties the cache
/// of searches. The key never goes back to the frontend.
#[tauri::command]
#[specta::specta]
async fn set_subdl_key(subdl: State<'_, SharedSubdl>, key: String) -> Result<KeyStatus, AppError> {
    let client = Arc::clone(&subdl);
    tauri::async_runtime::spawn_blocking(move || client.set_key(&key))
        .await
        .map_err(|e| AppError::Internal(format!("Checking the SubDL key failed: {e}.")))?
}

/// Forgets the SubDL key (keyring and session) and the cached searches.
#[tauri::command]
#[specta::specta]
fn remove_subdl_key(subdl: State<'_, SharedSubdl>) -> Result<KeyStatus, AppError> {
    subdl.remove_key()
}

/// Every listed file as the SubDL tab shows it: the search to start with, its subtitle
/// languages and the wanted ones it lacks (D71).
#[tauri::command]
#[specta::specta]
fn subdl_files(library: State<'_, SharedLibrary>) -> Result<Vec<SubdlFile>, AppError> {
    Ok(library::lock(&library).subdl_files())
}

/// Searches SubDL (D71), from the cache unless `refresh`. With `path` (a listed file): "fits"
/// against its name, and when its TMDB id finds nothing, its name once. Its path and name never
/// go to SubDL.
#[tauri::command]
#[specta::specta]
async fn subdl_search(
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
    tauri::async_runtime::spawn_blocking(move || {
        client.search_for(&query, reference.as_ref(), refresh, tmdb::now_ms())
    })
    .await
    .map_err(|e| AppError::Internal(format!("The SubDL search failed: {e}.")))?
}

/// Searches SubDL for the listed episodes `paths` of one season (P7a), from the cache unless
/// `refresh`: each result says which of them it covers and fits. Their paths and names never go
/// to SubDL.
#[tauri::command]
#[specta::specta]
async fn subdl_search_season(
    library: State<'_, SharedLibrary>,
    subdl: State<'_, SharedSubdl>,
    query: SubdlQuery,
    paths: Vec<String>,
    refresh: bool,
) -> Result<SubdlResult, AppError> {
    let season = library::lock(&library).subdl_season_reference(&paths)?;
    let client = Arc::clone(&subdl);
    tauri::async_runtime::spawn_blocking(move || {
        client.search_for_season(&query, &season, refresh, tmdb::now_ms())
    })
    .await
    .map_err(|e| AppError::Internal(format!("The SubDL search failed: {e}.")))?
}

/// Downloads the SubDL result `url` (or takes it from the last hour) and lists the subtitles in
/// it, with the one to take without asking for the listed file `path` (D72).
#[tauri::command]
#[specta::specta]
async fn subdl_download(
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
    tauri::async_runtime::spawn_blocking(move || {
        client.download(&url, path.as_deref().map(Path::new))
    })
    .await
    .map_err(|e| AppError::Internal(format!("The SubDL download failed: {e}.")))?
}

/// Where the save dialog of an export of a downloaded subtitle starts, and the extension it keeps
/// (D96): next to the listed video, under a free name.
#[tauri::command]
#[specta::specta]
async fn subdl_export_place(
    subdl: State<'_, SharedSubdl>,
    request: TakeRequest,
) -> Result<subdl_download::ExportPlace, AppError> {
    let client = Arc::clone(&subdl);
    tauri::async_runtime::spawn_blocking(move || client.export_place(&request))
        .await
        .map_err(|e| AppError::Internal(format!("Reading the download failed: {e}.")))?
}

/// Takes a subtitle of a downloaded archive (D72): "Save only" exports it to `request.target`, the
/// place the user chose; "Add to file" adds it to the listed file like "Add subtitle…" (D34),
/// leaving only Muxo's copy (D96). Adding is refused while the file waits for or is in a remux.
#[tauri::command]
#[specta::specta]
async fn subdl_take(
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
        return tauri::async_runtime::spawn_blocking(move || {
            client.export(&request, Path::new(&target))
        })
        .await
        .map_err(|e| AppError::Internal(format!("Exporting the subtitle failed: {e}.")))?;
    }
    jobs.ensure_not_remuxing(&request.path)?;
    let store = subtitles.0.clone().ok_or_else(|| {
        AppError::InvalidState(
            "Subtitles cannot be added: the data folder is not available.".to_owned(),
        )
    })?;
    let mkvmerge = tools.find(&mkvmerge::TOOL)?;
    let shared = Arc::clone(&library);
    let saved = tauri::async_runtime::spawn_blocking(move || {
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
    .await
    .map_err(|e| AppError::Internal(format!("Taking the subtitle failed: {e}.")))??;
    send_library(&app);
    Ok(saved)
}

/// The daily quotas of the SubDL account (D72).
#[tauri::command]
#[specta::specta]
async fn subdl_account(subdl: State<'_, SharedSubdl>) -> Result<SubdlAccount, AppError> {
    let client = Arc::clone(&subdl);
    tauri::async_runtime::spawn_blocking(move || client.account())
        .await
        .map_err(|e| AppError::Internal(format!("Reading the SubDL quota failed: {e}.")))?
}

/// Shows a subtitle saved from SubDL in this session in the file manager (D72); only those, never
/// a path the window names.
#[tauri::command]
#[specta::specta]
async fn reveal_downloaded_subtitle(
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

/// Checks MKVToolNix and ffmpeg anew on every call: where each program is and which version it
/// reports, with a hint for what is missing.
#[tauri::command]
#[specta::specta]
async fn tool_status(
    tools: State<'_, SharedTools>,
    updates: State<'_, LastToolUpdates>,
) -> Result<ToolsStatus, AppError> {
    check_tools(Arc::clone(&tools), updates.get()).await
}

/// The answer of the last update check (D67), so every tools status says what is pending (D84).
#[derive(Default)]
struct LastToolUpdates(Mutex<Vec<tool_install::ToolUpdate>>);

impl LastToolUpdates {
    fn get(&self) -> Vec<tool_install::ToolUpdate> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

async fn check_tools(
    locator: SharedTools,
    updates: Vec<tool_install::ToolUpdate>,
) -> Result<ToolsStatus, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut status = tools::check_tools(&locator);
        tool_install::apply_pending_updates(&mut status, &updates);
        status
    })
    .await
    .map_err(|e| AppError::Internal(format!("Checking the tools failed: {e}.")))
}

/// Chooses the folder of a tool package, or the automatic search with `folder` null (D30). Files
/// that failed for want of a tool are analysed again, as after an installation. Returns the
/// tools checked anew.
#[tauri::command]
#[specta::specta]
async fn set_tool_folder(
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

/// How long TMDB answers are cached and how fast Muxo asks (D30).
#[tauri::command]
#[specta::specta]
fn tmdb_limits(settings: State<'_, SharedSettings>) -> Result<TmdbLimits, AppError> {
    Ok(lock_settings(&settings).tmdb_limits())
}

#[tauri::command]
#[specta::specta]
fn default_tmdb_limits() -> Result<TmdbLimits, AppError> {
    Ok(TmdbLimits::default())
}

/// Checks and saves the TMDB limits; they apply from the next request and cache read on.
#[tauri::command]
#[specta::specta]
fn set_tmdb_limits(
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
fn file_naming(settings: State<'_, SharedSettings>) -> Result<FileNaming, AppError> {
    Ok(lock_settings(&settings).file_naming().clone())
}

#[tauri::command]
#[specta::specta]
fn default_file_naming() -> Result<FileNaming, AppError> {
    Ok(FileNaming::default())
}

/// Checks and saves Settings › File names; they apply from the next remux on. Titles in a
/// language not looked up yet are asked from TMDB right away (D127).
#[tauri::command]
#[specta::specta]
fn set_file_naming(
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
fn preview_file_names(naming: FileNaming) -> Result<Vec<FileNamePreview>, AppError> {
    output_name::preview(&naming)
}

/// The name a remux of the listed file `path` would write now, and why (D127). The free name
/// is looked for in the background, the server first (D114).
#[tauri::command]
#[specta::specta]
async fn saved_as(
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

/// The look of the app: theme and how removed tracks show (D32).
#[tauri::command]
#[specta::specta]
fn appearance(settings: State<'_, SharedSettings>) -> Result<Appearance, AppError> {
    Ok(lock_settings(&settings).appearance())
}

/// Saves the look; the theme also goes to the window frame, the zoom to the webview (D78). The
/// page itself switches its colours.
#[tauri::command]
#[specta::specta]
fn set_appearance(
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
fn apply_zoom(app: &AppHandle, percent: u16) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if let Err(e) = window.set_zoom(f64::from(percent) / 100.0) {
        log::warn!("The interface zoom could not be set: {e}");
    }
}

/// The label of the one window, as in tauri.conf.json.
const MAIN_WINDOW: &str = "main";

/// Whether the main window stays above all other windows (D135).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
struct OnTop {
    on: bool,
    /// Why the system does not allow it (Wayland); the pin is locked then.
    blocked: Option<String>,
}

fn on_top_of(window: &tauri::WebviewWindow) -> Result<OnTop, AppError> {
    let on = window.is_always_on_top().map_err(|e| {
        AppError::Internal(format!("Could not ask whether Muxo stays on top: {e}."))
    })?;
    Ok(OnTop {
        on,
        blocked: platform::on_top_blocked(),
    })
}

fn main_window(app: &AppHandle) -> Result<tauri::WebviewWindow, AppError> {
    app.get_webview_window(MAIN_WINDOW)
        .ok_or_else(|| AppError::Internal("The main window is gone.".to_owned()))
}

/// Whether the window stays on top (D135), for the pin in the header.
#[tauri::command]
#[specta::specta]
fn on_top(app: AppHandle) -> Result<OnTop, AppError> {
    on_top_of(&main_window(&app)?)
}

/// Keeps the window above all others or stops it (D135), and saves that with its place, so the
/// next start opens the same way. Returns what the window does now.
#[tauri::command]
#[specta::specta]
fn set_on_top(app: AppHandle, on: bool) -> Result<OnTop, AppError> {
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
fn apply_theme(app: &AppHandle, theme: Theme) {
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
fn apply_start_background(app: &AppHandle, theme: Theme) {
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
fn restore_window(app: &AppHandle, saved: Option<WindowState>) {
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
fn save_window(app: &AppHandle) {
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
const WINDOW_SAVE_INTERVAL: Duration = Duration::from_millis(500);

/// Starts the saver of the window's place. Without it the place is saved only on close.
fn window_saver(app: &AppHandle) -> Option<WindowSaver> {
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
fn jobs_snapshot(jobs: State<'_, Jobs>) -> Result<JobsSnapshot, AppError> {
    jobs.manager()?.snapshot()
}

/// Cancels a queued job, or asks a running one to stop.
#[tauri::command]
#[specta::specta]
fn cancel_job(jobs: State<'_, Jobs>, id: u32) -> Result<(), AppError> {
    jobs.manager()?.cancel(id)
}

/// Queues a failed, cancelled or interrupted job again.
#[tauri::command]
#[specta::specta]
fn retry_job(jobs: State<'_, Jobs>, id: u32) -> Result<(), AppError> {
    jobs.manager()?.retry(id)
}

/// Queues the download and installation of a tool package (Windows only, D15). Returns the job id;
/// progress arrives with `JobsChanged`.
#[tauri::command]
#[specta::specta]
fn install_tool(jobs: State<'_, Jobs>, tool: ToolPackage) -> Result<u32, AppError> {
    // Named `tool`, not `package`: the bindings use the name as is, and `package` is a reserved
    // word in TypeScript's strict mode.
    tool_install::enqueue_install(jobs.manager()?, tool)
}

/// Queues an update of a package to its newest release (D67); the same job as an installation.
#[tauri::command]
#[specta::specta]
fn update_tool(jobs: State<'_, Jobs>, tool: ToolPackage) -> Result<u32, AppError> {
    tool_install::enqueue_update(jobs.manager()?, tool)
}

/// Looks up the newest release of every package Muxo can install, against the one found (D67).
/// Goes to the internet, so only when the user asks for it.
#[tauri::command]
#[specta::specta]
async fn check_tool_updates(
    tools: State<'_, SharedTools>,
    last: State<'_, LastToolUpdates>,
) -> Result<UpdateCheck, AppError> {
    let locator = Arc::clone(&tools);
    let check = tauri::async_runtime::spawn_blocking(move || {
        let mut status = muxo_core::tools::check_tools(&locator);
        let updates = tool_install::check_updates(&tool_install::HttpTransport::default(), &status);
        tool_install::apply_pending_updates(&mut status, &updates);
        UpdateCheck { updates, status }
    })
    .await
    .map_err(|e| AppError::Internal(format!("Looking for updates failed: {e}.")))?;
    *last.0.lock().unwrap_or_else(PoisonError::into_inner) = check.updates.clone();
    Ok(check)
}

/// What an update check found, and the tools with the updates pending from it (D67, D84).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheck {
    updates: Vec<tool_install::ToolUpdate>,
    status: ToolsStatus,
}

/// The audio syncs cut out, at the start (D101, D122): "until Muxo closes" empties the folder;
/// "until the file is done" keeps the audio of `open` (listed, not done) and removes the rest. A
/// list that could not be read (`None`) leaves the audio alone, as it does the copies (D96).
fn tidy_cut_out_audio(dir: &Path, until: sync::KeepAudio, open: Option<&[PathBuf]>) {
    match (until, open) {
        (sync::KeepAudio::UntilClosed, _) => file_cache::clear(dir, "cut-out audio"),
        (sync::KeepAudio::UntilDone, Some(open)) => {
            let removed = sync::keep_audio_of(dir, open);
            if removed > 0 {
                log::info!("Removed {removed} cut-out audio files no open file uses");
            }
        }
        (sync::KeepAudio::UntilDone, None) => {}
    }
}

/// Opens the database in the data folder; jobs and the file list share it.
fn open_db() -> Result<(Arc<Db>, PathBuf), AppError> {
    let data_dir = platform::data_dir()?;
    let db = Db::open_in(&data_dir)?;
    Ok((Arc::new(db), data_dir))
}

/// Starts the job system with every job kind.
/// What the job kinds share with the commands.
struct JobShared {
    library: SharedLibrary,
    tmdb_client: SharedTmdb,
    secrets: SharedSecrets,
    tools: SharedTools,
    subtitles: Option<Arc<SubtitleStore>>,
    /// Given here, not found in the app state: a job left queued by the last session can report
    /// before `setup` has stored anything.
    library_sender: Arc<Coalescer>,
    /// Told of every change of the jobs (D83).
    work: SharedWork,
    /// Keeps the PC awake while jobs run (D133).
    power: SharedPower,
    /// How many GB of decoded Audio sync tracks the measurements keep (D153).
    decoded_limit: Arc<AtomicU32>,
}

fn start_jobs(
    app: &AppHandle,
    db: Arc<Db>,
    data_dir: &Path,
    shared: JobShared,
) -> Result<JobManager, AppError> {
    let JobShared {
        library,
        tmdb_client,
        secrets,
        tools,
        subtitles,
        library_sender,
        work,
        power,
        decoded_limit,
    } = shared;
    let work_for_start = Arc::clone(&work);
    let power_for_start = Arc::clone(&power);
    let mut analyze = AnalyzeKind::new(
        Arc::clone(&library),
        Arc::clone(&tools),
        library_notifier(&library_sender),
        analysis::default_workers(),
    );
    let subtitle_root = subtitles.as_ref().map(|store| store.root().to_path_buf());
    if let Some(store) = subtitles {
        analyze = analyze.with_subtitles(store);
    }
    // Cues read in an earlier run are not kept across starts (D97).
    let cue_cache = track_cues::cache_dir(&data_dir.join("temp"));
    track_cues::clear(&cue_cache);
    // The audio a sync cut out is tidied in `setup`, by its setting (D122).
    let audio_cache = sync::audio_cache_dir(&data_dir.join("temp"));
    let align_cache = audio_align::cache_dir(&data_dir.join("temp"));
    let kinds: Vec<Arc<dyn JobKind>> = vec![
        Arc::new(AlignKind::new(
            Arc::clone(&tools),
            data_dir.join("temp"),
            Arc::clone(&decoded_limit),
        )),
        // The sound of an Audio sync pair a measurement did not keep (D155).
        Arc::new(SoundKind::new(
            Arc::clone(&tools),
            data_dir.join("temp"),
            decoded_limit,
        )),
        Arc::new(MergeKind::new(
            Arc::clone(&library),
            Arc::clone(&tools),
            library_notifier(&library_sender),
            Arc::new(audio_merge::recycle),
            vec![audio_cache.clone(), align_cache],
        )),
        Arc::new(ToolInstallKind::new(
            Arc::new(HttpTransport::default()),
            platform::tools_root()?,
            data_dir.join("temp").join("tool-install"),
            retry_after_install(app, Arc::clone(&library)),
        )),
        Arc::new(analyze),
        Arc::new(
            RemuxKind::new(
                Arc::clone(&library),
                Arc::clone(&tools),
                library_notifier(&library_sender),
            )
            .with_audio_cache(audio_cache.clone()),
        ),
        Arc::new(
            QuickEditKind::new(
                Arc::clone(&library),
                Arc::clone(&tools),
                library_notifier(&library_sender),
            )
            .with_audio_cache(audio_cache),
        ),
        Arc::new(sync::SyncKind::new(
            Arc::clone(&library),
            Arc::clone(&tools),
            data_dir.join("temp"),
            library_notifier(&library_sender),
        )),
        Arc::new(python_env::SileroInstallKind::new(Arc::clone(&tools))),
        Arc::new(subtitle_process::ProcessKind::new(
            Arc::clone(&library),
            Arc::clone(&tools),
            data_dir.join("temp"),
            library_notifier(&library_sender),
        )),
        Arc::new(track_cues::CuesKind::new(
            Arc::clone(&library),
            Arc::clone(&tools),
            cue_cache.clone(),
        )),
        Arc::new(extract::ExtractKind::new(
            Arc::clone(&library),
            tools,
            subtitle_root,
            Some(data_dir.join("temp")),
            library_notifier(&library_sender),
        )),
        Arc::new(TmdbLookupKind::new(
            Arc::clone(&library),
            tmdb_client,
            secrets,
            library_notifier(&library_sender),
        )),
    ];
    let app = app.clone();
    let manager = JobManager::start(db, kinds, move |snapshot| {
        work.jobs_changed(&snapshot);
        power.jobs_changed(&snapshot.jobs);
        if let Err(e) = JobsChanged(snapshot).emit(&app) {
            log::warn!("Sending JobsChanged failed: {e}");
        }
    })?;
    // From now on the library refuses changes by hand to files in a remux (ta09 B2).
    library::lock(&library).lock_during_jobs(manager.active_jobs());
    // The jobs of the last session, in case the start reported none (D83).
    match manager.snapshot() {
        Ok(snapshot) => {
            work_for_start.jobs_changed(&snapshot);
            power_for_start.jobs_changed(&snapshot.jobs);
        }
        Err(e) => log::warn!("The jobs could not be read for the work state: {e}"),
    }
    Ok(manager)
}

/// After a tool was installed: analyses again the files that failed for a reason outside the file
/// (e.g. the tool was missing) and those whose subtitle counts are unknown.
fn retry_after_install(app: &AppHandle, library: SharedLibrary) -> OnInstalled {
    let app = app.clone();
    Arc::new(move |_package| {
        // A job left queued by the last session can finish before `setup` has stored the job
        // system. Skipping is safe then: the start analyses such failures again anyway.
        let Some(jobs) = app.try_state::<Jobs>() else {
            log::info!("Not analysing again after the installation: the job system is not ready.");
            return;
        };
        analyse_tool_failures_again(&app, &jobs, Arc::clone(&library));
    })
}

/// Analyses again the files that failed for a reason outside the file (e.g. a missing tool) and
/// those whose subtitle counts are unknown: after an installation or a new tool folder.
fn analyse_tool_failures_again(app: &AppHandle, jobs: &Jobs, library: SharedLibrary) {
    // Never on the main thread (an installation or `set_tool_folder`); the disk is asked without
    // the list held (D114).
    let files = match library::reset_unlocked(
        &library,
        Library::tool_retry_candidates,
        |path| offline_server_in(app, path),
        |_| true,
    ) {
        Ok(files) => files,
        Err(e) => {
            log::warn!("The files could not be analysed again after the tools changed: {e}");
            return;
        }
    };
    if files.is_empty() {
        return;
    }
    send_library(app);
    start_analysis(app, jobs, library, files);
}

/// Puts a server to sleep for the action after the jobs (D162), as the server's button does: by
/// SSH, then the online check looks often; in one of its keep-on times it stays on (D165), by this
/// PC's local time. The servers are managed after the power, so they are looked up when it runs.
fn server_suspender(app: &AppHandle) -> muxo_core::power::SuspendServer {
    let app = app.clone();
    Box::new(move |id| {
        let (Some(servers), Some(keys)) = (
            app.try_state::<SharedServers>(),
            app.try_state::<SharedSshKeys>(),
        ) else {
            return Err(AppError::Internal(
                "The servers are not loaded; see the log.".to_owned(),
            ));
        };
        let (weekday, minute) = local_weekday_minute();
        let outcome = ssh::sleep_after_jobs(&servers, &keys, id, weekday, minute)?;
        if let Some(monitor) = app.try_state::<Monitor>()
            && let Some(monitor) = &monitor.0
        {
            monitor.check_often();
        }
        log::info!("Server {id} put to sleep after the jobs: {outcome:?}");
        Ok(())
    })
}

/// Weekday (1 = Monday) and minute after midnight in this PC's time zone, for keep-on times
/// (D165). Without a known zone jiff takes UTC and logs why.
fn local_weekday_minute() -> (u8, u16) {
    let now = jiff::ZonedDateTime::now();
    let weekday = u8::try_from(now.weekday().to_monday_one_offset()).unwrap_or(1);
    let hour = u16::try_from(now.hour()).unwrap_or(0);
    let minute = u16::try_from(now.minute()).unwrap_or(0);
    (weekday, hour * 60 + minute)
}

/// Sends `PowerChanged` (D133).
fn power_notifier(app: &AppHandle) -> muxo_core::power::Notify {
    let app = app.clone();
    Box::new(move |state| {
        if let Err(e) = PowerChanged(state).emit(&app) {
            log::warn!("Sending PowerChanged failed: {e}");
        }
    })
}

/// For background work: reports each change of the file list, sent at a bounded rate (D36). The
/// snapshot of the job kind is not used, the sender reads the list when it sends.
fn library_notifier(sender: &Arc<Coalescer>) -> Arc<dyn Fn(LibrarySnapshot) + Send + Sync> {
    let sender = Arc::clone(sender);
    Arc::new(move |_snapshot| sender.soon())
}

/// Analyses `files` as a job (progress, cancel, retry). Without the job system (D16) it runs on a
/// background thread instead, without cancel.
/// Queues a TMDB lookup of every film and series without an answer, when a key is there (D29).
/// Without a job system there is no lookup; the files then keep the language from the file.
fn start_tmdb_lookup(jobs: &Jobs, library: &SharedLibrary, secrets: &Secrets) {
    let Ok(manager) = jobs.manager() else {
        return;
    };
    let queued = tmdb::enqueue_lookup(manager, &library::lock(library), secrets);
    if let Err(e) = queued {
        log::warn!("The TMDB lookup could not be queued: {e}");
    }
}

fn start_analysis(app: &AppHandle, jobs: &Jobs, library: SharedLibrary, files: Vec<PathBuf>) {
    if files.is_empty() {
        return;
    }
    let queued = jobs
        .manager()
        .and_then(|manager| analysis::enqueue_analysis(manager, &files));
    if let Err(e) = queued {
        log::warn!("Analysing without the job system: {e}");
        // Managed in `setup` before the first analysis.
        let sender = app.try_state::<LibrarySender>().map(|s| Arc::clone(&s.0));
        if sender.is_none() {
            log::warn!("The results of this analysis are shown with the next change of the list.");
        }
        // Managed before the first analysis in `setup`; the automatic search is the fallback.
        let locator = app.try_state::<SharedTools>().map_or_else(
            || Arc::new(ToolLocator::new(platform::default_tool_roots())),
            |tools| Arc::clone(&tools),
        );
        let store = app.try_state::<Subtitles>().and_then(|s| s.0.clone());
        std::thread::spawn(move || {
            let tools = AnalysisTools::find(&locator);
            analysis::analyze_with_subtitles(
                &library,
                &files,
                &tools,
                store.as_deref(),
                analysis::default_workers(),
                &AtomicBool::new(false),
                |_, _, _| {
                    if let Some(sender) = &sender {
                        sender.soon();
                    }
                },
            );
        });
    }
}

/// Starts the online check of the servers (D50); its changes go to the window.
fn start_server_monitor(app: &AppHandle, servers: &SharedServers) -> Option<ServerMonitor> {
    let app = app.clone();
    ServerMonitor::start(Arc::clone(servers), move |statuses| {
        if let Err(e) = ServerStatusChanged(statuses).emit(&app) {
            log::warn!("Sending ServerStatusChanged failed: {e}");
        }
    })
    .inspect_err(|e| log::error!("{e}"))
    .ok()
}

/// At most one `LibraryChanged` per interval from background work; enough for a smooth list,
/// while the window keeps time to parse the snapshots of big lists (audit ta_07, D36).
const LIBRARY_SEND_INTERVAL: Duration = Duration::from_millis(150);

/// Starts the sender of the file list (D36). It reads the list itself, at the time of sending,
/// so a newer list is never followed by an older one. Right after the list it sends where the
/// files stand with being written (D83), which depends on the list too.
fn library_sender(
    app: &AppHandle,
    library: &SharedLibrary,
    work: &SharedWork,
) -> Result<Arc<Coalescer>, AppError> {
    let app = app.clone();
    let library = Arc::clone(library);
    let work = Arc::clone(work);
    let sender = Coalescer::start("library", LIBRARY_SEND_INTERVAL, move || {
        let snapshot = library::lock(&library).snapshot();
        if let Err(e) = LibraryChanged(snapshot).emit(&app) {
            log::warn!("Sending LibraryChanged failed: {e}");
        }
        work.send_now();
    })?;
    Ok(Arc::new(sender))
}

/// Shows the remux batch on the main window's taskbar button (D90, Inventar 6.8): `percent`
/// while one runs, nothing (`None`) after; only when it changed since the last call. Tauri sends
/// this to the event loop without waiting, so the sender thread may call it. On Linux only
/// desktops with libunity show it; elsewhere it does nothing, which is no error.
fn show_taskbar_progress(app: &AppHandle, last: &Mutex<Option<Option<u64>>>, percent: Option<u64>) {
    let mut last = last.lock().unwrap_or_else(PoisonError::into_inner);
    if *last == Some(percent) {
        return;
    }
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    let state = ProgressBarState {
        status: Some(if percent.is_some() {
            ProgressBarStatus::Normal
        } else {
            ProgressBarStatus::None
        }),
        progress: percent,
    };
    // Kept as shown even when it failed: a system without the feature would fail every time.
    *last = Some(percent);
    if let Err(e) = window.set_progress_bar(state) {
        log::warn!("The taskbar progress could not be shown: {e}");
    }
}

/// Starts the sender of `WorkChanged` (D83), at most once per interval like the file list.
fn work_sender(app: &AppHandle, library: &SharedLibrary) -> Result<SharedWork, AppError> {
    let work = Arc::new(WorkSender {
        jobs: Mutex::new(Vec::new()),
        library: Arc::clone(library),
        sender: OnceLock::new(),
    });
    let app = app.clone();
    // Weak: the sender is part of `work` and must not keep it alive by itself.
    let weak: Weak<WorkSender> = Arc::downgrade(&work);
    // What the taskbar shows now; `None` before the first send.
    let taskbar: Mutex<Option<Option<u64>>> = Mutex::new(None);
    let sender = Coalescer::start("work", LIBRARY_SEND_INTERVAL, move || {
        let Some(work) = weak.upgrade() else {
            return;
        };
        let view = work.view();
        show_taskbar_progress(&app, &taskbar, work::taskbar_percent(view.batch.as_ref()));
        if let Err(e) = WorkChanged(view).emit(&app) {
            log::warn!("Sending WorkChanged failed: {e}");
        }
    })?;
    if work.sender.set(sender).is_err() {
        return Err(AppError::Internal(
            "The sender of the work state was started twice.".to_owned(),
        ));
    }
    Ok(work)
}

/// Where the files stand with remux and Quick-Edit, for the first render; later changes arrive
/// as `WorkChanged` (D83).
#[tauri::command]
#[specta::specta]
fn work_view(work: State<'_, SharedWork>) -> Result<WorkView, AppError> {
    Ok(work.view())
}

/// For commands: sends the file list before the command returns, as the window expects (D36).
/// Must not be called while holding the lock of the list.
fn send_library(app: &AppHandle) {
    match app.try_state::<LibrarySender>() {
        Some(sender) => sender.0.now(),
        // Commands run only after `setup`, which stores the sender.
        None => log::warn!("The file list was not sent: its sender is not ready."),
    }
}

/// Counts for the frontend; a list never holds more than `u32::MAX` files.
fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// All commands and events known to the frontend. The same builder serves Tauri and the
/// TypeScript export, so `src/bindings.ts` always matches what is registered.
fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        // Commands resolve to { status: "ok", data } or { status: "error", error: AppError }.
        .error_handling(ErrorHandlingMode::Result)
        .commands(collect_commands![
            commands::files::library_snapshot,
            commands::files::add_paths,
            commands::files::exclusions,
            commands::files::default_exclusions,
            commands::files::set_exclusions,
            commands::files::remove_files,
            commands::files::open_working_folder,
            commands::files::seen_track_values,
            commands::files::forget_seen_track_values,
            commands::files::dismiss_new_unnamed,
            commands::subtitles::add_subtitles,
            commands::subtitles::remove_subtitle,
            commands::subtitles::restore_subtitle,
            commands::subtitles::add_loose_subtitles,
            commands::subtitles::remove_loose_subtitle,
            commands::subtitles::reveal_loose_saved,
            commands::subtitles::retime_subtitle,
            commands::subtitles::retime_check,
            commands::subtitles::sidecar_subtitles,
            commands::subtitles::set_sidecar_subtitles,
            commands::files::reanalyze_files,
            commands::files::set_original_language,
            commands::files::set_series_original_language,
            commands::files::edit_track,
            commands::files::move_track,
            commands::files::revert_edits,
            commands::files::same_tracks,
            commands::files::apply_edits,
            commands::files::edit_tracks,
            commands::files::revert_all_edits,
            commands::files::undo_change,
            commands::files::redo_change,
            playback_speed,
            set_playback_speed,
            server_guide_open,
            set_server_guide_open,
            commands::subtitles::speech_from_open,
            commands::subtitles::set_speech_from_open,
            audio_sync_look,
            set_audio_sync_look,
            decoded_audio_limit,
            set_decoded_audio_limit,
            commands::subtitles::subtitle_tools,
            commands::subtitles::set_subtitle_tools,
            commands::subtitles::hi_rule_count,
            play_with_subtitle,
            mpv_placement,
            set_mpv_placement,
            mpv_on_top,
            set_mpv_on_top,
            power_state,
            set_keep_awake,
            set_after_jobs,
            set_after_jobs_server,
            power_offers,
            cancel_after_jobs,
            after_jobs_now,
            mpv_in_editor,
            set_mpv_in_editor,
            commands::subtitles::subtitle_export_path,
            commands::subtitles::extract_subtitle,
            commands::subtitles::reveal_saved_subtitle,
            reveal_audio_merged,
            commands::subtitles::hi_rules,
            commands::subtitles::default_hi_rules,
            commands::subtitles::set_hi_rules,
            commands::subtitles::remove_hi_preview,
            commands::subtitles::sync_engines,
            commands::subtitles::silero_status,
            commands::subtitles::set_silero,
            commands::subtitles::sync_settings,
            commands::subtitles::set_sync_settings,
            commands::subtitles::sync_subtitle,
            commands::subtitles::process_subtitles,
            audio_tracks,
            start_audio_align,
            audio_peaks,
            audio_onsets,
            audio_sync_play,
            audio_sync_sound,
            start_audio_merge,
            commands::subtitles::stop_subtitle_processing,
            commands::subtitles::match_subtitles,
            commands::subtitles::subtitle_files,
            commands::subtitles::subtitle_cues,
            commands::subtitles::read_track_cues,
            commands::subtitles::hi_preview_of,
            commands::subtitles::hi_change_counts,
            commands::subtitles::play_subtitle_at,
            mpv_show_at,
            mpv_preview,
            mpv_position,
            mpv_pin_area,
            mpv_step,
            commands::files::rules,
            commands::files::set_rules,
            commands::files::reset_rules,
            commands::files::default_rules,
            commands::files::all_languages,
            commands::files::explain_subtitle_title,
            commands::files::preview_track_names,
            commands::files::output_dir,
            commands::files::set_output_dir,
            commands::files::remux_files,
            commands::files::remux_command,
            commands::files::quick_edit_files,
            tmdb_status,
            set_tmdb_key,
            remove_tmdb_key,
            tmdb_query_of,
            tmdb_search,
            set_tmdb_match,
            set_tmdb_not_found,
            retry_tmdb_lookup,
            subdl_status,
            set_subdl_key,
            remove_subdl_key,
            subdl_files,
            subdl_search,
            subdl_search_season,
            subdl_download,
            subdl_export_place,
            subdl_take,
            subdl_account,
            reveal_downloaded_subtitle,
            commands::files::reveal_remuxed,
            commands::files::open_output_dir,
            commands::files::output_dir_reachable,
            favorite_folders,
            add_favorite_folder,
            rename_favorite_folder,
            move_favorite_folder,
            remove_favorite_folder,
            list_favorite_folder,
            trash_favorite_entries,
            reveal_favorite_entry,
            suggest_videos,
            episode_codes,
            pair_audio_files,
            match_episodes,
            open_favorite_folder,
            folder_sidebar,
            set_folder_sidebar,
            collapsed_profiles,
            set_collapsed_profiles,
            collapsed_groups,
            set_collapsed_groups,
            reveal_file,
            tool_status,
            set_tool_folder,
            tmdb_limits,
            file_naming,
            default_file_naming,
            set_file_naming,
            preview_file_names,
            saved_as,
            default_tmdb_limits,
            set_tmdb_limits,
            appearance,
            set_appearance,
            on_top,
            set_on_top,
            log_settings,
            set_log_level,
            recent_log,
            log_auto_refresh,
            set_log_auto_refresh,
            open_log_folder,
            jobs_snapshot,
            work_view,
            cancel_job,
            retry_job,
            install_tool,
            update_tool,
            check_tool_updates,
            servers,
            add_server,
            update_server,
            remove_server,
            server_statuses,
            wake_server,
            set_up_server_ssh,
            test_server_ssh,
            suspend_server,
            reset_server_ssh,
            server_ssh_key_line,
            confirm_server_ssh
        ])
        .events(collect_events![
            LibraryChanged,
            JobsChanged,
            WorkChanged,
            ServerStatusChanged,
            PowerChanged,
            FolderChanged,
            AudioPlayChanged
        ])
        // The file dialog filters with the same endings the folder search uses (D17).
        .constant("VIDEO_EXTENSIONS", scan::VIDEO_EXTENSIONS)
        // The subtitle file dialog offers the formats Muxo adds (D34).
        .constant("SUBTITLE_EXTENSIONS", sidecar::SUBTITLE_EXTENSIONS)
        // Speech for lining up audio comes from text subtitles only (D144).
        .constant("TEXT_SUBTITLE_CODECS", extract::TEXT_SUBTITLE_CODECS)
        // The window finds its jobs by these names (ta_06 B2).
        .constant("JOB_KINDS", jobs::JOB_KINDS)
        // The zoom the backend accepts and the name of Muxo's key on a server (D86).
        .constant("ZOOM_LIMITS", settings::ZOOM_LIMITS)
        .constant("SSH_KEY_COMMENT_PREFIX", ssh::KEY_COMMENT_PREFIX)
        // The sidebar's widths and filterable kinds, and the start of a new server (D87).
        .constant("SIDEBAR_WIDTHS", folders::SIDEBAR_WIDTHS)
        .constant("FILTERABLE_KINDS", folders::FILTERABLE_KINDS)
        .constant("NEW_SERVER", servers::ServerInput::new_server())
        // How many lines Settings › Logging shows at most (D95).
        .constant("RECENT_LOG_LINES", logging::RECENT_LINES)
        // Which flags each kind of track carries, the same list the remux writes (D89).
        .constant("TRACK_FLAGS", proposal::track_flags_by_kind())
        // Known at the first paint, so the header does not shift when it arrives.
        .constant("APP_VERSION", muxo_core::app_info().version)
        .constant("TITLE_LANGUAGES", output_name::TITLE_LANGUAGES)
        .constant("FILM_PLACEHOLDERS", output_name::FILM_PLACEHOLDERS)
        .constant("EPISODE_PLACEHOLDERS", output_name::EPISODE_PLACEHOLDERS)
        // The bounds and defaults of Settings › Audio sync and › Sync, as the backend checks them
        // (ta06 B2): the fields take no other values than the backend keeps.
        .constant(
            "DECODED_LIMIT_DEFAULT_GB",
            audio_align::DECODED_LIMIT_DEFAULT_GB,
        )
        .constant("DECODED_LIMIT_MIN_GB", audio_align::DECODED_LIMIT_MIN_GB)
        .constant("DECODED_LIMIT_MAX_GB", audio_align::DECODED_LIMIT_MAX_GB)
        .constant("AUDIO_LIMIT_MIN_GB", sync::AUDIO_LIMIT_MIN_GB)
        .constant("AUDIO_LIMIT_MAX_GB", sync::AUDIO_LIMIT_MAX_GB)
        .constant("KEEP_AUDIO_DEFAULT", sync::AudioKeeping::default())
        .constant("VISUAL_LINE_MAX", sync::VISUAL_LINE_MAX)
        .constant("VISUAL_LINES_DEFAULT", sync::VisualLines::default())
}

/// Another Muxo runs with this data folder (D166): says so in a message and ends, without
/// touching the database or the jobs. The main window from the configuration stays hidden: only
/// `restore_window` shows it, and that runs in the app's `setup`, not here.
fn tell_already_running(data_dir: &Path, context: tauri::Context<tauri::Wry>) {
    use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

    log::info!(
        "Another Muxo runs with the data folder {}; this one ends",
        data_dir.display()
    );
    let message = format!(
        "Muxo is already running with this data folder:\n{}\n\nSwitch to the open window.",
        data_dir.display()
    );
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            let handle = app.handle().clone();
            // Not on the main thread: the message waits for the event loop, which runs there.
            std::thread::spawn(move || {
                handle
                    .dialog()
                    .message(message)
                    .title("Muxo")
                    .kind(MessageDialogKind::Info)
                    .blocking_show();
                handle.exit(0);
            });
            Ok(())
        })
        .run(context);
    if let Err(e) = result {
        eprintln!("Muxo is already running with this data folder; the message failed: {e}");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let data_dir = platform::data_dir();
    // First, so that a panic anywhere later leaves a trace (D20).
    let log_dir = match &data_dir {
        Ok(dir) => {
            let log_dir = dir.join("logs");
            crash_log::install(log_dir.clone());
            // At the default level until the settings are read (D33).
            if let Err(e) = logging::install(&log_dir, LogLevel::default()) {
                eprintln!("Messages are not logged to a file: {e}");
            }
            Some(log_dir)
        }
        Err(e) => {
            eprintln!("Panics are not logged to a file: {e}");
            None
        }
    };
    log::info!("Muxo {} started", env!("CARGO_PKG_VERSION"));
    // Once: it holds the frontend's files, which a second call would put into the app twice.
    let context = tauri::generate_context!();
    // One Muxo per data folder (D166), before the database and the jobs are touched. Held until
    // `run` returns; the system ends the lock with the process in any case.
    let _instance = match data_dir.as_deref() {
        Ok(dir) => match InstanceLock::acquire(dir) {
            Ok(Some(lock)) => Some(lock),
            Ok(None) => {
                tell_already_running(dir, context);
                return;
            }
            Err(e) => {
                log::warn!("{e} A second Muxo on this data folder is not kept out.");
                None
            }
        },
        Err(_) => None,
    };
    let managed_log_dir = LogDir(log_dir.clone());
    let builder = specta_builder();

    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(builder.invoke_handler())
        .on_window_event(|window, event| {
            if window.label() != MAIN_WINDOW {
                return;
            }
            match event {
                // Saved by the saver's thread; `soon` does not block the main thread.
                tauri::WindowEvent::Moved(_) | tauri::WindowEvent::Resized(_) => {
                    if let Some(saver) = window.try_state::<WindowSaver>() {
                        saver.0.soon();
                    }
                }
                // Saved here directly, not with `Coalescer::now`: that could wait for a save of
                // the saver's thread, which itself waits for this (the main) thread.
                tauri::WindowEvent::CloseRequested { .. } => {
                    save_window(window.app_handle());
                    // An mpv drawn into Muxo's window goes with it (D109); here, not on a thread
                    // that may not run any more.
                    if let Some(cue_mpv) = window.try_state::<CueMpv>()
                        && cue_mpv.shown().is_some_and(|s| s.embed.is_some())
                        && let Err(e) = preview::pause_or_close(&cue_mpv.ipc, true)
                    {
                        log::warn!("Closing the mpv in the editor failed: {e}");
                    }
                    // Audio sync's sound goes with the window (D155).
                    if let Some(audio_sound) = window.try_state::<AudioSound>() {
                        audio_sound.end();
                    }
                    if let Some(watcher) = window.try_state::<SharedWatcher>() {
                        watcher.stop();
                    }
                    // The folder open in the sidebar counts as visited (D56).
                    if let Some(favorites) = window.try_state::<SharedFavorites>()
                        && let Err(e) = folders::lock(&favorites).leave(folders::now_ms())
                    {
                        log::warn!("Remembering the visit of the open folder failed: {e}");
                    }
                }
                _ => {}
            }
        })
        .setup(move |app| {
            builder.mount_events(app);
            let handle = app.handle();
            app.manage(managed_log_dir);

            // The TMDB key from the system keyring (D29), for the lookup job and the settings.
            let secrets: SharedSecrets = Arc::new(Secrets::load(Box::new(KeyringStore::tmdb())));
            // The automatic search until the saved tool folders are read (D30).
            let tools: SharedTools = Arc::new(ToolLocator::new(platform::default_tool_roots()));
            // The copies of added subtitles go to the data folder (D34); none without one.
            let mut subtitle_store: Option<Arc<SubtitleStore>> = None;
            let mut cue_cache: Option<PathBuf> = None;
            let mut align_cache: Option<PathBuf> = None;
            let mut subtitle_previews: Option<PathBuf> = None;
            // The favorite folders of the sidebar (D37); in memory only without a database.
            let mut favorites = Favorites::in_memory();
            // The servers (D50); in memory only without a database.
            let mut server_list = Servers::in_memory();
            // The list first: the analysis job kind works on it.
            // The SubDL key from the keyring and the cache of searches (D71); no cache without
            // a database.
            let subdl_secrets = || Secrets::load_for("SubDL", Box::new(KeyringStore::subdl()));
            let mut subdl_client: Option<SharedSubdl> = None;
            // Before the jobs: a job left queued by the last session can report at once (D133).
            let power: SharedPower =
                Arc::new(Power::new(power_notifier(handle), server_suspender(handle)));
            let decoded_limit = Arc::new(AtomicU32::new(audio_align::DECODED_LIMIT_DEFAULT_GB));
            let (jobs, library, sender, work, to_analyze, settings, tmdb_client) = match open_db() {
                Ok((db, data_dir)) => {
                    let subdl = Subdl::new(
                        Arc::new(muxo_core::subdl::HttpTransport::default()),
                        Some(Arc::clone(&db)),
                        subdl_secrets(),
                    )
                    .with_archives(data_dir.join("temp").join("subdl"));
                    // Archives waiting for a choice do not outlive a restart (D72).
                    subdl.clean_archives(true);
                    subdl_client = Some(Arc::new(subdl));
                    // The listed paths only when the list was read: with one that could not be,
                    // every folder of copies would look orphaned (D96).
                    let (mut library, to_analyze, listed) = match Library::load(Arc::clone(&db)) {
                        Ok((library, to_analyze)) => {
                            let listed = (library.paths(), library.loose_paths());
                            (library, to_analyze, Some(listed))
                        }
                        Err(e) => (Library::unsaved(&e), Vec::new(), None),
                    };
                    // The files whose cut-out audio may stay: listed and not done (D122).
                    let open_videos: Option<Vec<PathBuf>> = listed.as_ref().map(|_| {
                        library
                            .files()
                            .iter()
                            .filter(|f| f.remuxed.is_none())
                            .map(|f| PathBuf::from(&f.path))
                            .collect()
                    });
                    let settings = Settings::load(Arc::clone(&db)).unwrap_or_else(|e| {
                        log::error!("The settings could not be read: {e}");
                        Settings::unsaved(&e)
                    });
                    apply_log_level(&settings);
                    apply_tool_folders(&settings, &tools);
                    decoded_limit.store(settings.decoded_audio_gb(), Ordering::Relaxed);
                    favorites = Favorites::load(Arc::clone(&db)).unwrap_or_else(|e| {
                        log::error!("The favorite folders could not be read: {e}");
                        Favorites::in_memory()
                    });
                    server_list = Servers::load(Arc::clone(&db)).unwrap_or_else(|e| {
                        log::error!("The servers could not be read: {e}");
                        Servers::in_memory()
                    });
                    apply_file_naming(&settings, &mut library);
                    let library: SharedLibrary = Arc::new(Mutex::new(library));
                    let work = work_sender(handle, &library)?;
                    let sender = library_sender(handle, &library, &work)?;
                    let tmdb_client: SharedTmdb = Arc::new(Tmdb::new(
                        Arc::new(tmdb::HttpTransport::default()),
                        Some(Arc::clone(&db)),
                    ));
                    apply_tmdb_limits(&settings, &tmdb_client);
                    // Sidecars off until the setting is applied, like every runtime setting.
                    let store = Arc::new(SubtitleStore::new(data_dir.join("subtitles"), false));
                    apply_sidecar_subtitles(&settings, &store);
                    // Copies of files no longer listed go (D96): one working place that tidies
                    // itself, also after a failed delete or a crash.
                    if let Some((videos, loose)) = &listed {
                        let removed = external::remove_orphans(store.root(), videos)
                            + external::remove_orphans(&store.loose_root(), loose);
                        if removed > 0 {
                            log::info!("Removed {removed} folders of copies no file uses");
                        }
                    }
                    tidy_cut_out_audio(
                        &sync::audio_cache_dir(&data_dir.join("temp")),
                        settings.sync().keep_audio.until,
                        open_videos.as_deref(),
                    );
                    subtitle_store = Some(Arc::clone(&store));
                    cue_cache = Some(track_cues::cache_dir(&data_dir.join("temp")));
                    align_cache = Some(audio_align::cache_dir(&data_dir.join("temp")));
                    // Previews of moved cues are not kept across starts (D104).
                    let previews = data_dir.join("temp").join(SUBTITLE_PREVIEWS);
                    file_cache::clear(&previews, "subtitle previews");
                    subtitle_previews = Some(previews);
                    let jobs = start_jobs(
                        handle,
                        db,
                        &data_dir,
                        JobShared {
                            library: Arc::clone(&library),
                            tmdb_client: Arc::clone(&tmdb_client),
                            secrets: Arc::clone(&secrets),
                            tools: Arc::clone(&tools),
                            subtitles: Some(store),
                            library_sender: Arc::clone(&sender),
                            work: Arc::clone(&work),
                            power: Arc::clone(&power),
                            decoded_limit: Arc::clone(&decoded_limit),
                        },
                    );
                    (
                        jobs,
                        library,
                        sender,
                        work,
                        to_analyze,
                        settings,
                        tmdb_client,
                    )
                }
                Err(e) => {
                    let library: SharedLibrary = Arc::new(Mutex::new(Library::unsaved(&e)));
                    let settings = Settings::unsaved(&e);
                    let work = work_sender(handle, &library)?;
                    let sender = library_sender(handle, &library, &work)?;
                    (
                        Err(e),
                        library,
                        sender,
                        work,
                        Vec::new(),
                        settings,
                        Arc::new(Tmdb::new(Arc::new(tmdb::HttpTransport::default()), None)),
                    )
                }
            };
            app.manage(LibrarySender(sender));
            app.manage::<SharedWork>(work);
            app.manage(LastToolUpdates::default());
            app.manage(Subtitles(subtitle_store));
            app.manage(CueCache(cue_cache));
            app.manage(AlignCache(align_cache));
            app.manage(DecodedLimit(decoded_limit));
            // The cue list's mpv (D75): a named pipe on Windows; elsewhere a socket in the system's
            // temp folder, whose short path keeps within the socket path limit.
            app.manage(CueMpv {
                ipc: preview::ipc_path(&std::env::temp_dir()),
                shown: Mutex::new(None),
                previews: subtitle_previews,
            });
            app.manage(MpvPin::default());
            app.manage(AudioSound::default());
            app.manage::<SharedFavorites>(Arc::new(Mutex::new(favorites)));
            app.manage::<SharedLister>(Arc::new(Lister::default()));
            // Changes in the folder open in the sidebar (D57).
            let changed = handle.clone();
            app.manage::<SharedWatcher>(Arc::new(FolderWatcher::new(
                move |favorite_id, rel_path| {
                    let event = FolderChanged {
                        favorite_id,
                        rel_path: rel_path.to_owned(),
                    };
                    if let Err(e) = event.emit(&changed) {
                        log::warn!("Sending FolderChanged failed: {e}");
                    }
                },
            )));
            let server_list: SharedServers = Arc::new(Mutex::new(server_list));
            app.manage(Monitor(start_server_monitor(handle, &server_list)));
            app.manage(server_list);
            app.manage::<SharedSshKeys>(Arc::new(SshKeys::new(Arc::new(Keyring))));
            // The window starts hidden (tauri.conf.json): shown here, where it was last (D32).
            apply_theme(handle, settings.appearance().theme);
            apply_start_background(handle, settings.appearance().theme);
            // Before it shows, so it opens at the saved zoom without a jump (D78).
            apply_zoom(handle, settings.appearance().zoom);
            restore_window(handle, settings.window());
            apply_keep_awake(&settings, &power);
            apply_after_jobs(&settings, &power);
            app.manage(power);
            app.manage::<SharedSettings>(Mutex::new(settings));
            // After the window was put back; move events of that, if they still arrive, only save
            // the same place again.
            if let Some(saver) = window_saver(handle) {
                app.manage(saver);
            }
            app.manage(Arc::clone(&secrets));
            app.manage(tmdb_client);
            app.manage::<SharedSubdl>(subdl_client.unwrap_or_else(|| {
                Arc::new(Subdl::new(
                    Arc::new(muxo_core::subdl::HttpTransport::default()),
                    None,
                    subdl_secrets(),
                ))
            }));
            app.manage(tools);
            if let Err(e) = &jobs {
                // Also shown in the window (jobs_snapshot returns it); stderr helps in development.
                log::error!("The job system could not start: {e}");
            }
            app.manage(Jobs(jobs));
            app.manage(Arc::clone(&library));
            // Files that changed or were not finished before the last close.
            start_analysis(
                handle,
                &app.state::<Jobs>(),
                Arc::clone(&library),
                to_analyze,
            );
            // Films and series without a TMDB answer yet (new files, or no key last time).
            start_tmdb_lookup(&app.state::<Jobs>(), &library, &secrets);
            Ok(())
        })
        .run(context);

    if let Err(e) = result {
        // Tauri could not start or stopped with an error (e.g. no WebView). There is no window to
        // show it in, so it goes to the crash log and stderr, and the app exits with an error.
        let message = format!("Muxo could not run: {e}");
        eprintln!("{message}");
        if let Some(log_dir) = &log_dir
            && let Err(log_error) = crash_log::append(log_dir, &message)
        {
            eprintln!("Writing the crash log failed: {log_error}");
        }
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    /// Writes `src/bindings.ts`. Runs with `cargo test`, so the bindings are regenerated without
    /// starting the app; a changed file shows up in `git status`.
    #[test]
    fn export_typescript_bindings() {
        super::specta_builder()
            .export(
                specta_typescript::Typescript::default(),
                concat!(env!("CARGO_MANIFEST_DIR"), "/../src/bindings.ts"),
            )
            .expect("failed to export TypeScript bindings");
    }

    /// The start (D122): "until Muxo closes" empties the audio folder, "until the file is done"
    /// keeps the audio of open files only, and a list that could not be read leaves it alone.
    #[test]
    fn the_start_tidies_cut_out_audio_by_its_setting() {
        use muxo_core::{file_cache, sync::KeepAudio};
        use std::path::{Path, PathBuf};

        let dir = std::env::temp_dir().join(format!("muxo-test-tidy-audio-{}", std::process::id()));
        let open = PathBuf::from("/media/Open.mkv");
        let wav = |video: &Path| format!("{}-t.wav", file_cache::video_key(video));
        let fill = || {
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            for name in [wav(&open), wav(Path::new("/media/Done.mkv"))] {
                std::fs::write(dir.join(name), b"RIFF").unwrap();
            }
        };
        let names = || {
            let mut names: Vec<String> = std::fs::read_dir(&dir)
                .map(|entries| {
                    entries
                        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            names.sort();
            names
        };

        fill();
        super::tidy_cut_out_audio(
            &dir,
            KeepAudio::UntilDone,
            Some(std::slice::from_ref(&open)),
        );
        assert_eq!(names(), [wav(&open)]);

        fill();
        let before = names();
        super::tidy_cut_out_audio(&dir, KeepAudio::UntilDone, None);
        assert_eq!(names(), before);

        fill();
        super::tidy_cut_out_audio(
            &dir,
            KeepAudio::UntilClosed,
            Some(std::slice::from_ref(&open)),
        );
        assert!(names().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
