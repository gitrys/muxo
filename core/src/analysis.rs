//! Analysing files (D19): tracks from `mkvmerge -J`, missing subtitle counts from ffprobe, several
//! files at a time, as a job with progress and cancel. Files that are not analysed (cancelled,
//! app closed) stay pending and are analysed on the next start or on retry.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::AppError;
use crate::ffprobe;
use crate::jobs::{JobContext, JobKind, JobManager};
use crate::library::{self, FileStamp, Library, LibrarySnapshot};
use crate::mkvmerge::{self, Track};
use crate::platform;
use crate::tools;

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
    pub fn find(roots: &[PathBuf]) -> AnalysisTools {
        AnalysisTools {
            mkvmerge: platform::find_tool(&mkvmerge::TOOL, roots),
            ffprobe: platform::find_tool(&tools::FFPROBE, roots).ok(),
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
/// that); the tracks are still valid.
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
            Err(error) => eprintln!("Counting subtitles of {} failed: {error}", file.display()),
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
                    let snapshot = {
                        let mut library = library::lock(library);
                        // False when the file was removed meanwhile; it still counts as done.
                        library.set_result(file, result, stamp);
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeParams {
    pub paths: Vec<String>,
}

/// The `analyze-files` job kind.
pub struct AnalyzeKind {
    library: Arc<Mutex<Library>>,
    tool_roots: Vec<PathBuf>,
    notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync>,
    workers: usize,
}

impl AnalyzeKind {
    pub fn new(
        library: Arc<Mutex<Library>>,
        tool_roots: Vec<PathBuf>,
        notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync>,
        workers: usize,
    ) -> Self {
        AnalyzeKind {
            library,
            tool_roots,
            notify,
            workers,
        }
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
        let tools = AnalysisTools::find(&self.tool_roots);
        let progress = |fraction: f64, message: &str| {
            if let Err(e) = context.progress(Some(fraction), message) {
                eprintln!("Storing the progress of job {} failed: {e}", context.id());
            }
        };
        progress(0.0, "Starting the analysis…");

        let cancelled = analyze(
            &self.library,
            &files,
            &tools,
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
