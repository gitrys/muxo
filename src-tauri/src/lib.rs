//! Tauri layer of Muxo: takes commands from the frontend, calls `muxo_core`, sends events back.
//! No application logic lives here (see AGENTS.md).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::time::Duration;

use muxo_core::analysis::{self, AnalysisTools, AnalyzeKind};
use muxo_core::app_update::{self, AppUpdate, AppUpdateState};
use muxo_core::audio_align::{self, AlignKind, AlignParams};
use muxo_core::audio_merge::{self, MergeKind, MergeRequest};
use muxo_core::audio_play::AudioWish;
use muxo_core::coalesce::{Coalescer, Latest};
use muxo_core::db::Db;
use muxo_core::edits::{MoveDirection, TrackChange};
use muxo_core::external::{self, SubtitleStore};
use muxo_core::folders::favorites::CheckedFolder;
use muxo_core::folders::{
    self, Favorite, FavoriteListing, Favorites, FolderSidebar, FolderWatcher, Lister, TrashResult,
};
use muxo_core::instance_lock::InstanceLock;
use muxo_core::jimaku::Jimaku;
use muxo_core::jobs::{self, Job, JobKind, JobManager, JobsSnapshot};
use muxo_core::language::{self, LanguageName, LanguageTag};
use muxo_core::library::{
    self, Direction, EditsApplied, HistoryStepped, LayoutCheck, Library, LibrarySnapshot, TrackEdit,
};
use muxo_core::logging::{self, LogLevel};
use muxo_core::opensubtitles::download::OpenSubtitlesQuota;
use muxo_core::opensubtitles::{LoginStatus as OpenSubtitlesLogin, OpenSubtitles};
use muxo_core::output_name::{self, FileNamePreview, FileNaming};
use muxo_core::platform::PowerOffers;
use muxo_core::power::{AfterJobs, Power, PowerState};
use muxo_core::proposal::{self, LanguageNamePreview, NamePreview, TitleKind};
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
    self, Appearance, AudioSyncLook, GroupList, MpvPlacement, OnlineSubtitles, Settings,
    SpeechFromOpen, Theme,
};
use muxo_core::sound::{self, SoundKind, SoundParams, SoundPlayer};
use muxo_core::speech;
use muxo_core::subdl::download::{
    self as subdl_download, Downloaded, Saved, TakeMode, TakeRequest,
};
use muxo_core::subdl::{Subdl, SubdlAccount, SubdlFile, SubdlQuery, SubdlResult};
use muxo_core::subsource::SubSource;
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
    AppError, backup, crash_log, extract, file_cache, mkvmerge, platform, preview, retime, scan,
    sidecar, subtitle_process, sync, track_cues,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::window::{ProgressBarState, ProgressBarStatus};
use tauri::{AppHandle, Manager, State};
use tauri_specta::{Builder, ErrorHandlingMode, Event, collect_commands, collect_events};

mod commands;
use commands::app::{
    LastToolUpdates, LogDir, MAIN_WINDOW, apply_start_background, apply_theme, apply_zoom,
    restore_window, save_window, window_saver,
};
use commands::audio::{AlignCache, AudioSound, DecodedLimit};
use commands::mpv::{CueMpv, MpvPin, let_embedded_mpv_take_the_mouse, mpv_window, screens_of};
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
type SharedOpenSubtitles = Arc<OpenSubtitles>;
/// The SubSource client with its cache and key (D194).
type SharedSubSource = Arc<SubSource>;
/// The Jimaku client with its cache and key (D195).
type SharedJimaku = Arc<Jimaku>;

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

/// Runs `work` on a background thread: for anything that touches a disk that may hang.
async fn run_blocking<T: Send + 'static>(
    what: &str,
    work: impl FnOnce() -> Result<T, AppError> + Send + 'static,
) -> Result<T, AppError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| AppError::Internal(format!("{what} failed: {e}.")))?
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

/// The folder in the data folder for copies of added subtitles whose file list was lost (D231).
const SUBTITLES_ASIDE: &str = "subtitles-before-restore";

/// The data folder at the start and the database in it.
struct OpenedData {
    dir: PathBuf,
    /// Jobs and the file list share it. An error leaves the folder: a backup can still be restored
    /// into it (D231).
    db: Result<Arc<Db>, AppError>,
    restore_failed: Option<String>,
    /// A restore just took the file list from the backup, as the one before could not be read.
    list_restored: bool,
}

/// Opens the database in the data folder. A restore waiting from the last session is put in place
/// first (D192); why it failed is kept for the window.
fn open_data() -> Result<OpenedData, AppError> {
    let dir = platform::data_dir()?;
    let (restored, restore_failed) = match backup::apply_pending_restore(&dir) {
        Ok(restored) => (restored, None),
        Err(e) => {
            log::error!("Restoring the database from a backup failed: {e}");
            (None, Some(e.to_string()))
        }
    };
    if restored.is_some() {
        log::info!("Restored the database from a backup");
    }
    Ok(OpenedData {
        db: Db::open_in(&dir).map(Arc::new),
        dir,
        restore_failed,
        list_restored: restored == Some(backup::RestoredList::FromBackup),
    })
}

/// The open database, for backing it up, and its folder, which is all a restore needs (D192, D231).
struct Database {
    db: Option<Arc<Db>>,
    dir: Option<PathBuf>,
    /// Why the restore waiting from the last session could not be put in place.
    restore_failed: Mutex<Option<String>>,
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
    // Bundled like `LibraryChanged` (D203): an analysis reports once per file, and each event made
    // the window render everything again. A change after a quiet time still goes out at once.
    let sender = Latest::start(
        "jobs",
        LIBRARY_SEND_INTERVAL,
        move |snapshot: JobsSnapshot| {
            if let Err(e) = JobsChanged(snapshot).emit(&app) {
                log::warn!("Sending JobsChanged failed: {e}");
            }
        },
    )?;
    let manager = JobManager::start(db, kinds, move |snapshot| {
        work.jobs_changed(&snapshot);
        power.jobs_changed(&snapshot.jobs);
        sender.put(snapshot);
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
/// sender reads the list when it sends, so the job kinds pass no snapshot (D203).
fn library_notifier(sender: &Arc<Coalescer>) -> Arc<dyn Fn() + Send + Sync> {
    let sender = Arc::clone(sender);
    Arc::new(move || sender.soon())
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
                |_, _| {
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
            commands::files::file_list_width,
            commands::files::set_file_list_width,
            commands::files::finish_attention,
            commands::files::set_finish_attention,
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
            commands::mpv::playback_speed,
            commands::mpv::set_playback_speed,
            commands::servers::server_guide_open,
            commands::servers::set_server_guide_open,
            commands::subtitles::speech_from_open,
            commands::subtitles::set_speech_from_open,
            commands::audio::audio_sync_look,
            commands::audio::set_audio_sync_look,
            commands::audio::decoded_audio_limit,
            commands::audio::set_decoded_audio_limit,
            commands::subtitles::subtitle_tools,
            commands::subtitles::set_subtitle_tools,
            commands::subtitles::hi_rule_count,
            commands::mpv::play_with_subtitle,
            commands::mpv::mpv_placement,
            commands::mpv::set_mpv_placement,
            commands::mpv::mpv_on_top,
            commands::mpv::set_mpv_on_top,
            commands::app::power_state,
            commands::app::set_keep_awake,
            commands::app::set_after_jobs,
            commands::app::set_after_jobs_server,
            commands::app::power_offers,
            commands::app::cancel_after_jobs,
            commands::app::after_jobs_now,
            commands::mpv::mpv_in_editor,
            commands::mpv::set_mpv_in_editor,
            commands::subtitles::subtitle_export_path,
            commands::subtitles::extract_subtitle,
            commands::subtitles::reveal_saved_subtitle,
            commands::audio::reveal_audio_merged,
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
            commands::audio::audio_tracks,
            commands::audio::start_audio_align,
            commands::audio::audio_peaks,
            commands::audio::audio_onsets,
            commands::audio::audio_sync_play,
            commands::audio::audio_sync_sound,
            commands::audio::start_audio_merge,
            commands::subtitles::stop_subtitle_processing,
            commands::subtitles::match_subtitles,
            commands::subtitles::subtitle_files,
            commands::subtitles::subtitle_cues,
            commands::subtitles::read_track_cues,
            commands::subtitles::hi_preview_of,
            commands::subtitles::hi_change_counts,
            commands::subtitles::play_subtitle_at,
            commands::mpv::mpv_show_at,
            commands::mpv::mpv_preview,
            commands::mpv::mpv_position,
            commands::mpv::mpv_pin_area,
            commands::mpv::mpv_close_other_video,
            commands::mpv::mpv_step,
            commands::files::rules,
            commands::files::set_rules,
            commands::files::reset_rules,
            commands::files::default_rules,
            commands::files::all_languages,
            commands::files::explain_subtitle_title,
            commands::files::preview_track_names,
            commands::files::preview_language_names,
            commands::files::output_dir,
            commands::files::set_output_dir,
            commands::files::remux_files,
            commands::files::remux_command,
            commands::files::quick_edit_files,
            commands::services::tmdb_status,
            commands::services::set_tmdb_key,
            commands::services::remove_tmdb_key,
            commands::services::tmdb_query_of,
            commands::services::tmdb_search,
            commands::services::set_tmdb_match,
            commands::services::set_tmdb_not_found,
            commands::services::confirm_tmdb_matches,
            commands::services::retry_tmdb_lookup,
            commands::services::subdl_status,
            commands::services::set_subdl_key,
            commands::services::remove_subdl_key,
            commands::services::subdl_files,
            commands::services::subdl_search,
            commands::services::subdl_search_season,
            commands::services::subdl_download,
            commands::services::subdl_export_place,
            commands::services::subdl_take,
            commands::services::subdl_account,
            commands::services::opensubtitles_status,
            commands::services::set_opensubtitles_key,
            commands::services::remove_opensubtitles_key,
            commands::services::opensubtitles_search,
            commands::services::opensubtitles_search_season,
            commands::services::opensubtitles_login_status,
            commands::services::set_opensubtitles_login,
            commands::services::remove_opensubtitles_login,
            commands::services::opensubtitles_account,
            commands::services::opensubtitles_quota,
            commands::services::opensubtitles_download,
            commands::services::subsource_status,
            commands::services::set_subsource_key,
            commands::services::remove_subsource_key,
            commands::services::subsource_search,
            commands::services::subsource_search_season,
            commands::services::subsource_download,
            commands::services::jimaku_status,
            commands::services::set_jimaku_key,
            commands::services::remove_jimaku_key,
            commands::services::jimaku_search,
            commands::services::jimaku_search_season,
            commands::services::jimaku_download,
            commands::services::jimaku_open_page,
            commands::services::online_subtitles_settings,
            commands::services::set_online_subtitles_settings,
            commands::services::reveal_downloaded_subtitle,
            commands::files::reveal_remuxed,
            commands::files::open_output_dir,
            commands::files::output_dir_reachable,
            commands::folders::favorite_folders,
            commands::folders::add_favorite_folder,
            commands::folders::rename_favorite_folder,
            commands::folders::move_favorite_folder,
            commands::folders::remove_favorite_folder,
            commands::folders::list_favorite_folder,
            commands::folders::trash_favorite_entries,
            commands::folders::reveal_favorite_entry,
            commands::folders::suggest_videos,
            commands::folders::episode_codes,
            commands::folders::pair_audio_files,
            commands::folders::match_episodes,
            commands::folders::open_favorite_folder,
            commands::folders::folder_sidebar,
            commands::folders::set_folder_sidebar,
            commands::folders::collapsed_profiles,
            commands::folders::set_collapsed_profiles,
            commands::folders::collapsed_groups,
            commands::folders::set_collapsed_groups,
            commands::folders::reveal_file,
            commands::app::tool_status,
            commands::app::set_tool_folder,
            commands::services::tmdb_limits,
            commands::services::file_naming,
            commands::services::default_file_naming,
            commands::services::set_file_naming,
            commands::services::preview_file_names,
            commands::services::saved_as,
            commands::services::default_tmdb_limits,
            commands::services::set_tmdb_limits,
            commands::app::appearance,
            commands::app::set_appearance,
            commands::app::on_top,
            commands::app::set_on_top,
            commands::app::log_settings,
            commands::app::set_log_level,
            commands::app::recent_log,
            commands::app::log_auto_refresh,
            commands::app::set_log_auto_refresh,
            commands::app::open_log_folder,
            commands::app::back_up_database,
            commands::app::restore_database,
            commands::app::restore_pending,
            commands::app::cancel_restore,
            commands::app::restore_notice,
            commands::app::dismiss_restore_notice,
            commands::app::import_backup_keys,
            commands::app::jobs_snapshot,
            commands::app::work_view,
            commands::app::cancel_job,
            commands::app::retry_job,
            commands::app::install_tool,
            commands::app::update_tool,
            commands::app::check_tool_updates,
            commands::app::app_update,
            commands::app::check_app_update,
            commands::app::set_app_update_check,
            commands::app::open_release_page,
            commands::servers::servers,
            commands::servers::add_server,
            commands::servers::update_server,
            commands::servers::remove_server,
            commands::servers::server_statuses,
            commands::servers::wake_server,
            commands::servers::set_up_server_ssh,
            commands::servers::test_server_ssh,
            commands::servers::suspend_server,
            commands::servers::reset_server_ssh,
            commands::servers::server_ssh_key_line,
            commands::servers::confirm_server_ssh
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
        .constant("FILE_LIST_WIDTHS", settings::FILE_LIST_WIDTHS)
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
        // A desktop notification when the jobs end in the background (D213).
        .plugin(tauri_plugin_notification::init())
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
            // The OpenSubtitles key and its cache of searches (D187), as SubDL's.
            let opensubtitles_secrets =
                || Secrets::load_for("OpenSubtitles", Box::new(KeyringStore::opensubtitles()));
            let mut opensubtitles_client: Option<SharedOpenSubtitles> = None;
            // The SubSource key and its cache of searches (D194), as SubDL's.
            let subsource_secrets =
                || Secrets::load_for("SubSource", Box::new(KeyringStore::subsource()));
            let mut subsource_client: Option<SharedSubSource> = None;
            // The Jimaku key and its cache of searches (D195), as SubDL's.
            let jimaku_secrets = || Secrets::load_for("Jimaku", Box::new(KeyringStore::jimaku()));
            let mut jimaku_client: Option<SharedJimaku> = None;
            // Before the jobs: a job left queued by the last session can report at once (D133).
            let power: SharedPower =
                Arc::new(Power::new(power_notifier(handle), server_suspender(handle)));
            let decoded_limit = Arc::new(AtomicU32::new(audio_align::DECODED_LIMIT_DEFAULT_GB));
            let mut database = Database {
                db: None,
                dir: None,
                restore_failed: Mutex::new(None),
            };
            let opened = open_data().and_then(|data| {
                database = Database {
                    db: data.db.as_ref().ok().map(Arc::clone),
                    dir: Some(data.dir.clone()),
                    restore_failed: Mutex::new(data.restore_failed),
                };
                data.db.map(|db| (db, data.dir, data.list_restored))
            });
            let (jobs, library, sender, work, to_analyze, settings, tmdb_client) = match opened {
                Ok((db, data_dir, list_restored)) => {
                    let subdl = Subdl::new(
                        Arc::new(muxo_core::subdl::HttpTransport::default()),
                        Some(Arc::clone(&db)),
                        subdl_secrets(),
                    )
                    .with_archives(data_dir.join("temp").join("subdl"));
                    // Archives waiting for a choice do not outlive a restart (D72).
                    subdl.clean_archives(true);
                    subdl_client = Some(Arc::new(subdl));
                    opensubtitles_client = Some(Arc::new(OpenSubtitles::new(
                        Arc::new(muxo_core::opensubtitles::HttpTransport::default()),
                        Some(Arc::clone(&db)),
                        opensubtitles_secrets(),
                        Box::new(KeyringStore::opensubtitles_account()),
                    )));
                    subsource_client = Some(Arc::new(SubSource::new(
                        Arc::new(muxo_core::subsource::HttpTransport::default()),
                        Some(Arc::clone(&db)),
                        subsource_secrets(),
                    )));
                    jimaku_client = Some(Arc::new(Jimaku::new(
                        Arc::new(muxo_core::jimaku::HttpTransport::default()),
                        Some(Arc::clone(&db)),
                        jimaku_secrets(),
                    )));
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
                        // After a restore that lost the file list they are kept elsewhere (D231).
                        let aside = data_dir.join(SUBTITLES_ASIDE);
                        let tidy = |root: &Path, listed: &[PathBuf]| {
                            if list_restored {
                                let moved = external::set_aside_orphans(root, listed, &aside);
                                log::info!(
                                    "Moved {moved} folders of copies to {}",
                                    aside.display()
                                );
                                0
                            } else {
                                external::remove_orphans(root, listed)
                            }
                        };
                        let removed = tidy(store.root(), videos) + tidy(&store.loose_root(), loose);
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
            app.manage(database);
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
            app.manage::<SharedOpenSubtitles>(opensubtitles_client.unwrap_or_else(|| {
                Arc::new(OpenSubtitles::new(
                    Arc::new(muxo_core::opensubtitles::HttpTransport::default()),
                    None,
                    opensubtitles_secrets(),
                    Box::new(KeyringStore::opensubtitles_account()),
                ))
            }));
            app.manage::<SharedSubSource>(subsource_client.unwrap_or_else(|| {
                Arc::new(SubSource::new(
                    Arc::new(muxo_core::subsource::HttpTransport::default()),
                    None,
                    subsource_secrets(),
                ))
            }));
            app.manage::<SharedJimaku>(jimaku_client.unwrap_or_else(|| {
                Arc::new(Jimaku::new(
                    Arc::new(muxo_core::jimaku::HttpTransport::default()),
                    None,
                    jimaku_secrets(),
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
