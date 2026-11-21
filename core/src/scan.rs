//! Finds the Matroska files in the paths the user adds.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::AppError;

/// Returns every `.mkv` file in `paths`: files directly, folders recursively. Sorted, without
/// duplicates. Symbolic links to folders are not followed (they could form loops).
pub fn collect_mkv_files(paths: &[PathBuf]) -> Result<Vec<PathBuf>, AppError> {
    let mut found = BTreeSet::new();
    for path in paths {
        let metadata = std::fs::metadata(path).map_err(|e| io_error(path, &e))?;
        if metadata.is_dir() {
            collect_from_dir(path, &mut found)?;
        } else if is_mkv(path) {
            found.insert(path.clone());
        }
    }
    Ok(found.into_iter().collect())
}

fn collect_from_dir(dir: &Path, found: &mut BTreeSet<PathBuf>) -> Result<(), AppError> {
    let entries = std::fs::read_dir(dir).map_err(|e| io_error(dir, &e))?;
    for entry in entries {
        let entry = entry.map_err(|e| io_error(dir, &e))?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(|e| io_error(&path, &e))?;
        if file_type.is_dir() {
            collect_from_dir(&path, found)?;
        } else if is_mkv(&path) && (file_type.is_file() || links_to_file(&path)) {
            found.insert(path);
        }
    }
    Ok(())
}

/// True for a symbolic link that points to a file (a broken link counts as no file).
fn links_to_file(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file())
}

fn is_mkv(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("mkv"))
}

fn io_error(path: &Path, error: &std::io::Error) -> AppError {
    AppError::Io(format!("{} cannot be read: {error}.", path.display()))
}
