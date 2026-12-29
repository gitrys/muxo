//! Writing a file in one step: the content goes to a temporary file next to the target, which then
//! takes its place. A failure or a crash of Muxo leaves the old file or the new one, never half of
//! either, and no temporary file after a failure.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::AppError;

/// The end of a temporary file's name; the clean-ups of the cache folders know it.
pub const PART: &str = ".muxo-part";

/// The temporary file for `target`: next to it, so taking its place is one step.
pub fn part_of(target: &Path) -> PathBuf {
    let mut name = target.as_os_str().to_owned();
    name.push(PART);
    PathBuf::from(name)
}

/// Writes `content` to `target`, replacing a file there.
pub fn write(target: &Path, content: impl AsRef<[u8]>) -> Result<(), AppError> {
    let part = part_of(target);
    fs::write(&part, content).map_err(|e| {
        let _ = fs::remove_file(&part);
        not_written(target, e)
    })?;
    take_place(&part, target)
}

/// The finished `part` takes the place of `target`; when it cannot, it goes.
pub fn take_place(part: &Path, target: &Path) -> Result<(), AppError> {
    fs::rename(part, target).map_err(|e| {
        let _ = fs::remove_file(part);
        not_written(target, e)
    })
}

fn not_written(target: &Path, e: io::Error) -> AppError {
    AppError::Io(format!("{} could not be written: {e}.", target.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_replaced_whole_and_a_failure_leaves_no_temporary_file() {
        let dir = std::env::temp_dir().join(format!("muxo-whole-file-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Film.de.srt");
        fs::write(&file, "old").unwrap();
        write(&file, "new").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "new");

        // A folder in the way cannot be replaced by a file.
        let taken = dir.join("taken");
        fs::create_dir(&taken).unwrap();
        fs::write(taken.join("kept"), "").unwrap();
        let failed = write(&taken, "new").unwrap_err();
        assert!(failed.to_string().contains("taken could not be written"));
        let mut names: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(names, ["Film.de.srt", "taken"]);
        fs::remove_dir_all(&dir).unwrap();
    }
}
