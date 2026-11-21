//! Finds the video files in the paths the user adds (D17).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::Serialize;
use specta::Type;

/// The video endings of the old app (`shared/media-extensions.ts`), compared without case.
pub const VIDEO_EXTENSIONS: [&str; 24] = [
    "mkv", "mp4", "avi", "mov", "wmv", "m4v", "mpg", "mpeg", "flv", "ts", "webm", "m2ts", "mts",
    "vob", "ogv", "3gp", "asf", "rm", "rmvb", "divx", "xvid", "mk3d", "mka", "mks",
];

/// A path that could not be searched, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SkippedPath {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ScanResult {
    /// Sorted, without duplicates.
    pub files: Vec<PathBuf>,
    pub skipped: Vec<SkippedPath>,
}

/// Every video file in `paths`: files directly, folders in all depths. A folder that cannot be
/// read is skipped and reported; the rest is still searched. Symbolic links to folders are not
/// followed (they could form loops).
pub fn collect_video_files(paths: &[PathBuf]) -> ScanResult {
    let mut found = BTreeSet::new();
    let mut skipped = Vec::new();
    for path in paths {
        match std::fs::metadata(path) {
            Err(error) => skipped.push(skip(path, &error)),
            Ok(metadata) if metadata.is_dir() => collect_from_dir(path, &mut found, &mut skipped),
            Ok(_) if is_video(path) => {
                found.insert(path.clone());
            }
            Ok(_) => {}
        }
    }
    ScanResult {
        files: found.into_iter().collect(),
        skipped,
    }
}

fn collect_from_dir(dir: &Path, found: &mut BTreeSet<PathBuf>, skipped: &mut Vec<SkippedPath>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            skipped.push(skip(dir, &error));
            return;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                skipped.push(skip(dir, &error));
                continue;
            }
        };
        let path = entry.path();
        match entry.file_type() {
            Err(error) => skipped.push(skip(&path, &error)),
            Ok(file_type) if file_type.is_dir() => collect_from_dir(&path, found, skipped),
            Ok(file_type) => {
                if is_video(&path) && (file_type.is_file() || links_to_file(&path)) {
                    found.insert(path);
                }
            }
        }
    }
}

/// True for a symbolic link that points to a file (a broken link counts as no file).
fn links_to_file(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file())
}

/// True if the file name ends in one of [`VIDEO_EXTENSIONS`].
pub fn is_video(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            VIDEO_EXTENSIONS
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
        })
}

fn skip(path: &Path, error: &std::io::Error) -> SkippedPath {
    SkippedPath {
        path: path.display().to_string(),
        reason: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_video_knows_the_endings_of_the_old_app_in_any_case() {
        for name in [
            "a.mkv",
            "a.MP4",
            "a.m2ts",
            "a.Rmvb",
            "a.mks",
            "dir.x/a.webm",
        ] {
            assert!(is_video(Path::new(name)), "{name}");
        }
        for name in ["a.srt", "a.mkv.part", "a", "a.txt", ".mkv"] {
            assert!(!is_video(Path::new(name)), "{name}");
        }
    }
}
