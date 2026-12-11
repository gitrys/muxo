//! Measures the analysis of many files (audit 2026-12-11 ta07 P2-a, D203). Ignored by default:
//! run with `cargo test -p muxo-core --release --test perf_analysis -- --ignored --nocapture`.
//! Needs mkvmerge. The files are hard links to the fixtures (copies where links fail), in the
//! test's temporary folder under the target directory, so the disk is the same as for the build.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Instant;

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::library::{self, Library};
use muxo_core::{platform, scan};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// `count` files made from the fixtures in turn, each under its own name.
fn files(count: usize) -> Vec<PathBuf> {
    let fixtures = scan::collect_video_files(&[repo_root().join("tests").join("fixtures")]).files;
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("perf-analysis");
    std::fs::create_dir_all(&dir).unwrap();
    (0..count)
        .map(|i| {
            let source = &fixtures[i % fixtures.len()];
            let name = format!("{i:05}-{}", source.file_name().unwrap().to_string_lossy());
            let target = dir.join(name);
            if !target.exists() && std::fs::hard_link(source, &target).is_err() {
                std::fs::copy(source, &target).unwrap();
            }
            target
        })
        .collect()
}

#[test]
#[ignore = "measurement, run by hand"]
fn analysis_time_for_many_files() {
    let mkvmerge = platform::find_tool(&muxo_core::mkvmerge::TOOL, &[repo_root()]).unwrap();
    let tools = AnalysisTools {
        mkvmerge: Ok(mkvmerge),
        ffprobe: None,
    };
    for count in [250, 500, 1000] {
        let files = files(count);
        let library = Mutex::new(Library::in_memory());
        library::lock(&library).add_pending(files.clone());
        let reports = AtomicUsize::new(0);
        let start = Instant::now();
        analysis::analyze(
            &library,
            &files,
            &tools,
            analysis::default_workers(),
            &AtomicBool::new(false),
            |_, _| {
                reports.fetch_add(1, Ordering::Relaxed);
            },
        );
        let took = start.elapsed();
        println!(
            "{count} files: {:.2} s, {:.2} ms per file, {} reports",
            took.as_secs_f64(),
            took.as_secs_f64() * 1000.0 / count as f64,
            reports.load(Ordering::Relaxed)
        );
    }
}
