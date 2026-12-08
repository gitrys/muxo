//! Analysing files (D19): tracks from `mkvmerge -J`, missing subtitle counts from ffprobe, several
//! files at a time, as a job with progress and cancel. Files that are not analysed (cancelled,
//! app closed) stay pending and are analysed on the next start or on retry.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::AppError;
use crate::external::{self, ExternalSubtitle, SubtitleStore};
use crate::ffprobe;
use crate::jobs::{JobContext, JobKind, JobManager};
use crate::library::{self, FileStamp, Library, LibrarySnapshot};
use crate::mkvmerge::{self, Track};
use crate::tools::{self, ToolLocator};

pub const JOB_KIND: &str = "analyze-files";

/// mkvmerge mostly waits for the disk; more than a few at once does not get faster.
const MAX_WORKERS: usize = 4;

/// The programs an analysis uses, looked up once per run.
pub struct AnalysisTools {
    pub mkvmerge: Result<PathBuf, AppError>,
    /// Only for subtitle counts that mkvmerge cannot give; without it they stay unknown.
    pub ffprobe: Option<PathBuf>,
}

impl AnalysisTools {
    pub fn find(locator: &ToolLocator) -> AnalysisTools {
        AnalysisTools {
            mkvmerge: locator.find(&mkvmerge::TOOL),
            ffprobe: locator.find(&tools::FFPROBE).ok(),
        }
    }
}

/// Up to 4, but not more than the machine has cores.
pub fn default_workers() -> usize {
    std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .clamp(1, MAX_WORKERS)
}

/// Analyses one file. A failing ffprobe only leaves the subtitle counts unknown (the table shows
/// that) and the audio profiles unread; the tracks are still valid.
pub fn analyze_file(
    tools: &AnalysisTools,
    file: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<Track>, AppError> {
    let mkvmerge = tools.mkvmerge.as_ref().map_err(Clone::clone)?;
    let mut tracks = mkvmerge::identify_cancellable(mkvmerge, file, cancel)?;
    if let Some(ffprobe) = &tools.ffprobe
        && ffprobe::needs_counting(&tracks)
    {
        match ffprobe::count_subtitle_packets(ffprobe, file, cancel) {
            Ok(counts) => ffprobe::fill_missing_cues(&mut tracks, &counts),
            Err(error @ AppError::Cancelled(_)) => return Err(error),
            // No log file yet; stderr shows it in development, the table shows "unknown".
            Err(error) => log::warn!("Counting subtitles of {} failed: {error}", file.display()),
        }
    }
    // Atmos in E-AC-3 and DTS:X only show in ffprobe's profile (D178); without it the track
    // shows mkvmerge's codec, as before.
    if let Some(ffprobe) = &tools.ffprobe
        && ffprobe::needs_profiles(&tracks)
    {
        match ffprobe::audio_profiles(ffprobe, file, cancel) {
            Ok(profiles) => ffprobe::fill_audio_profiles(&mut tracks, &profiles),
            Err(error @ AppError::Cancelled(_)) => return Err(error),
            Err(error) => log::warn!(
                "Reading the audio formats of {} failed: {error}",
                file.display()
            ),
        }
    }
    Ok(tracks)
}

/// Analyses the files of `files` that are still pending in `library`, `workers` at a time, and
/// stores each result. Calls `on_done(snapshot, done, total)` after each stored file. Once
/// `cancel` is set no new file starts and running tools are stopped; their files stay pending.
/// Returns whether it was cancelled.
pub fn analyze(
    library: &Mutex<Library>,
    files: &[PathBuf],
    tools: &AnalysisTools,
    workers: usize,
    cancel: &AtomicBool,
    on_done: impl Fn(LibrarySnapshot, usize, usize) + Sync,
) -> bool {
    analyze_with_subtitles(library, files, tools, None, workers, cancel, on_done)
}

/// Like [`analyze`]; with `subtitles` set to add them, the subtitle files next to each new video
/// come with it (D34, D96: only one added and not analysed since): copied, read and added,
/// unless added before.
pub fn analyze_with_subtitles(
    library: &Mutex<Library>,
    files: &[PathBuf],
    tools: &AnalysisTools,
    subtitles: Option<&SubtitleStore>,
    workers: usize,
    cancel: &AtomicBool,
    on_done: impl Fn(LibrarySnapshot, usize, usize) + Sync,
) -> bool {
    let files: Vec<&PathBuf> = {
        let library = library::lock(library);
        files.iter().filter(|f| library.needs_analysis(f)).collect()
    };
    let total = files.len();
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);

    std::thread::scope(|scope| {
        for _ in 0..workers.clamp(1, total.max(1)) {
            scope.spawn(|| {
                loop {
                    if cancel.load(Ordering::Relaxed) {
                        return;
                    }
                    let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) else {
                        return;
                    };
                    // Taken before the analysis: a change while it runs is found on the next start.
                    let stamp = FileStamp::of(file);
                    let result = analyze_file(tools, file, Some(cancel));
                    if matches!(result, Err(AppError::Cancelled(_))) {
                        return;
                    }
                    // Only a file added and not analysed since takes the subtitles next to it
                    // (D96): one exported there later is no new track on "Re-analyse".
                    let new = library::lock(library).takes_sidecars(file);
                    let sidecars = match (&result, subtitles, &tools.mkvmerge) {
                        (Ok(_), Some(store), Ok(mkvmerge)) if new && store.sidecars() => {
                            import_sidecars(library, store, mkvmerge, file)
                        }
                        _ => None,
                    };
                    let snapshot = {
                        let mut library = library::lock(library);
                        // A failed analysis (a tool missing, say) keeps it new for the next try.
                        if result.is_ok() {
                            library.analysed_once(file);
                        }
                        // False when the file was removed meanwhile; it still counts as done.
                        library.set_result(file, result, stamp);
                        if let Some((added, failed)) = sidecars {
                            let key = file.to_string_lossy();
                            match library.add_external(&key, added) {
                                // Added meanwhile from elsewhere (D34 addendum): the copy goes.
                                Ok(known) => known.iter().for_each(external::remove_copy),
                                Err(e) => log::warn!("Adding the subtitles of {key} failed: {e}"),
                            }
                            if !failed.is_empty() {
                                library.note(&key, format!("Not added: {}", failed.join("; ")));
                            }
                        }
                        library.snapshot()
                    };
                    let finished = done.fetch_add(1, Ordering::Relaxed) + 1;
                    on_done(snapshot, finished, total);
                }
            });
        }
    });
    cancel.load(Ordering::Relaxed)
}

/// Copies and reads the subtitle files next to `video` that are not added yet (D34). Returns
/// those that worked and the failures as "name: reason"; `None` when the file is not listed.
fn import_sidecars(
    library: &Mutex<Library>,
    store: &SubtitleStore,
    mkvmerge: &Path,
    video: &Path,
) -> Option<(Vec<ExternalSubtitle>, Vec<String>)> {
    let (known, next) = library::lock(library)
        .externals_of(&video.to_string_lossy())
        .ok()?;
    let sidecars = external::sidecars_of(video);
    let imported =
        external::import_all(mkvmerge, store.root(), video, &sidecars, &known, next, None);
    // Those added before are passed over quietly: picked up again on each analysis.
    let failed = imported
        .failed
        .iter()
        .map(|(original, error)| {
            let name = original
                .file_name()
                .map(|n| n.to_string_lossy().into_owned());
            format!("{}: {error}", name.unwrap_or_default())
        })
        .collect();
    Some((imported.added, failed))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeParams {
    pub paths: Vec<String>,
}

/// The `analyze-files` job kind.
pub struct AnalyzeKind {
    library: Arc<Mutex<Library>>,
    tools: Arc<ToolLocator>,
    notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync>,
    workers: usize,
    subtitles: Option<Arc<SubtitleStore>>,
}

impl AnalyzeKind {
    pub fn new(
        library: Arc<Mutex<Library>>,
        tools: Arc<ToolLocator>,
        notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync>,
        workers: usize,
    ) -> Self {
        AnalyzeKind {
            library,
            tools,
            notify,
            workers,
            subtitles: None,
        }
    }

    /// Adds the subtitle files next to each video, as `store` says (D34).
    pub fn with_subtitles(mut self, store: Arc<SubtitleStore>) -> Self {
        self.subtitles = Some(store);
        self
    }
}

impl JobKind for AnalyzeKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let params: AnalyzeParams = serde_json::from_value(params.clone())
            .map_err(|e| AppError::Internal(format!("Invalid analysis parameters: {e}.")))?;
        let files: Vec<PathBuf> = params.paths.iter().map(PathBuf::from).collect();
        let tools = AnalysisTools::find(&self.tools);
        let progress = |fraction: f64, message: &str| {
            if let Err(e) = context.progress(Some(fraction), message) {
                log::warn!("Storing the progress of job {} failed: {e}", context.id());
            }
        };
        progress(0.0, "Starting the analysis…");

        let cancelled = analyze_with_subtitles(
            &self.library,
            &files,
            &tools,
            self.subtitles.as_deref(),
            self.workers,
            context.cancel_flag(),
            |snapshot, done, total| {
                (self.notify)(snapshot);
                progress(
                    done as f64 / total as f64,
                    &format!("Analysed {done} of {total} files"),
                );
            },
        );
        if cancelled {
            return Err(AppError::Cancelled(
                "The analysis was cancelled; the remaining files stay unanalysed.".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Queues the analysis of `paths` (files already analysed or removed by then are skipped).
pub fn enqueue_analysis(jobs: &JobManager, paths: &[PathBuf]) -> Result<u32, AppError> {
    let title = match paths.len() {
        1 => "Analyse 1 file".to_owned(),
        n => format!("Analyse {n} files"),
    };
    jobs.enqueue(
        JOB_KIND,
        &title,
        None,
        &AnalyzeParams {
            paths: paths
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect(),
        },
    )
}
