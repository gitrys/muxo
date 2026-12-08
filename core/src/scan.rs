//! Finds the video files in the paths the user adds (D17), leaving out what the exclusions name
//! (D31).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;

/// The video endings of the old app (`shared/media-extensions.ts`), compared without case.
pub const VIDEO_EXTENSIONS: [&str; 24] = [
    "mkv", "mp4", "avi", "mov", "wmv", "m4v", "mpg", "mpeg", "flv", "ts", "webm", "m2ts", "mts",
    "vob", "ogv", "3gp", "asf", "rm", "rmvb", "divx", "xvid", "mk3d", "mka", "mks",
];

/// Longest entry of an exclusion list.
const MAX_ENTRY_CHARS: usize = 200;

/// What the folder search leaves out (Inventar 1.2, D31): subfolders and files whose name matches
/// an entry. An entry is compared with the whole name, without case; `*` stands for any number of
/// characters, `?` for one. Without them an entry is an exact name, so "Extras" does not match
/// "Extras.Collection".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Exclusions {
    pub folders: Vec<String>,
    pub files: Vec<String>,
}

impl Default for Exclusions {
    /// The old app's lists, without "Specials" (Muxo lists season 0 as specials, D18) and without
    /// endings of other files (only videos are read anyway).
    fn default() -> Self {
        let list = |entries: &[&str]| entries.iter().map(|e| (*e).to_owned()).collect();
        Exclusions {
            folders: list(&[
                "Extras",
                "Sample",
                "samples",
                "Behind the Scenes",
                "Featurettes",
                "bonus disc",
                ".recyclebin",
                ".trashes",
            ]),
            files: list(&[
                "*sample*",
                "*trailer*",
                "*behindthescenes*",
                "._*",
                "*extras*",
            ]),
        }
    }
}

impl Exclusions {
    /// Nothing left out.
    pub fn none() -> Exclusions {
        Exclusions {
            folders: Vec::new(),
            files: Vec::new(),
        }
    }

    /// The lists as they are kept: entries trimmed, empty ones and repeats (ignoring case) dropped.
    /// An entry with a path separator or longer than 200 characters is refused. The lists come
    /// from the frontend or the database and are not trusted.
    pub fn checked(&self) -> Result<Exclusions, AppError> {
        Ok(Exclusions {
            folders: clean("folder name", &self.folders)?,
            files: clean("file name", &self.files)?,
        })
    }

    fn skips_folder(&self, name: &str) -> bool {
        self.folders
            .iter()
            .any(|entry| matches_pattern(entry, name))
    }

    fn skips_file(&self, name: &str) -> bool {
        self.files.iter().any(|entry| matches_pattern(entry, name))
    }
}

fn clean(kind: &str, entries: &[String]) -> Result<Vec<String>, AppError> {
    let mut kept: Vec<String> = Vec::new();
    for entry in entries {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        if entry.contains(['/', '\\']) {
            return Err(AppError::InvalidInput(format!(
                "\"{entry}\" is no {kind}: an entry is a name without / or \\."
            )));
        }
        if entry.chars().count() > MAX_ENTRY_CHARS {
            return Err(AppError::InvalidInput(format!(
                "An entry may have at most {MAX_ENTRY_CHARS} characters."
            )));
        }
        let lower = entry.to_lowercase();
        if !kept.iter().any(|k| k.to_lowercase() == lower) {
            kept.push(entry.to_owned());
        }
    }
    Ok(kept)
}

/// True if `name` matches `pattern` as a whole, without case: `*` is any number of characters
/// (also none), `?` exactly one.
pub fn matches_pattern(pattern: &str, name: &str) -> bool {
    let pattern: Vec<char> = pattern.to_lowercase().chars().collect();
    let name: Vec<char> = name.to_lowercase().chars().collect();
    let (mut p, mut n) = (0, 0);
    // The last `*` seen and where in the name it started to match; a mismatch lets it take one
    // more character.
    let mut star: Option<(usize, usize)> = None;
    while n < name.len() {
        match pattern.get(p) {
            Some('*') => {
                star = Some((p, n));
                p += 1;
            }
            Some(&c) if c == '?' || c == name[n] => {
                p += 1;
                n += 1;
            }
            _ => match star {
                Some((star_p, star_n)) => {
                    p = star_p + 1;
                    n = star_n + 1;
                    star = Some((star_p, star_n + 1));
                }
                None => return false,
            },
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
}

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
    /// Video files left out by the exclusions.
    pub excluded_files: usize,
    /// Folders left out by the exclusions (not entered, so their files are not counted).
    pub excluded_folders: usize,
}

/// Every video file in `paths`: files directly, folders in all depths. A folder that cannot be
/// read is skipped and reported; the rest is still searched. Symbolic links to folders are not
/// followed (they could form loops).
pub fn collect_video_files(paths: &[PathBuf]) -> ScanResult {
    collect_video_files_excluding(paths, &Exclusions::none())
}

/// Like [`collect_video_files`], leaving out the subfolders and files the exclusions name. A path
/// the user gave is never left out: a chosen file is added and a chosen folder searched, whatever
/// their names.
pub fn collect_video_files_excluding(paths: &[PathBuf], exclusions: &Exclusions) -> ScanResult {
    collect_reachable_video_files(paths, exclusions, |_| Ok(()))
}

/// Like [`collect_video_files_excluding`], asking `reachable` first for each path given: one it
/// refuses (e.g. the server is off, `reach::check_host`) is reported with the reason and not
/// searched, so it does not wait for the system's time limits (ta06 B5).
pub fn collect_reachable_video_files(
    paths: &[PathBuf],
    exclusions: &Exclusions,
    reachable: impl Fn(&Path) -> Result<(), AppError>,
) -> ScanResult {
    let mut scan = Scan {
        exclusions,
        found: BTreeSet::new(),
        skipped: Vec::new(),
        excluded_files: BTreeSet::new(),
        excluded_folders: BTreeSet::new(),
    };
    for path in paths {
        if let Err(error) = reachable(path) {
            scan.skipped.push(SkippedPath {
                path: path.display().to_string(),
                reason: error.to_string(),
            });
            continue;
        }
        match std::fs::metadata(path) {
            Err(error) => scan.skipped.push(skip(path, &error)),
            Ok(metadata) if metadata.is_dir() => scan.dir(path),
            Ok(_) if is_video(path) => {
                scan.found.insert(path.clone());
            }
            Ok(_) => {}
        }
    }
    // A file left out in a folder but chosen itself as well is added, not left out.
    let excluded_files = scan.excluded_files.difference(&scan.found).count();
    ScanResult {
        files: scan.found.into_iter().collect(),
        skipped: scan.skipped,
        excluded_files,
        excluded_folders: scan.excluded_folders.len(),
    }
}

/// The state of one search; sets, so a path given twice is counted once.
struct Scan<'a> {
    exclusions: &'a Exclusions,
    found: BTreeSet<PathBuf>,
    skipped: Vec<SkippedPath>,
    excluded_files: BTreeSet<PathBuf>,
    excluded_folders: BTreeSet<PathBuf>,
}

impl Scan<'_> {
    fn dir(&mut self, dir: &Path) {
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) => {
                self.skipped.push(skip(dir, &error));
                return;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    self.skipped.push(skip(dir, &error));
                    continue;
                }
            };
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            match entry.file_type() {
                Err(error) => self.skipped.push(skip(&path, &error)),
                Ok(file_type) if file_type.is_dir() => {
                    if self.exclusions.skips_folder(&name) {
                        self.excluded_folders.insert(path);
                    } else {
                        self.dir(&path);
                    }
                }
                Ok(file_type) => {
                    if is_video(&path) && (file_type.is_file() || links_to_file(&path)) {
                        if self.exclusions.skips_file(&name) {
                            self.excluded_files.insert(path);
                        } else {
                            self.found.insert(path);
                        }
                    }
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

    #[test]
    fn patterns_match_the_whole_name_without_case() {
        let matching = [
            ("Extras", "extras"),
            ("*sample*", "Movie.SAMPLE.mkv"),
            ("*sample*", "sample"),
            ("._*", "._Movie.mkv"),
            ("Season ??", "Season 01"),
            ("*", ""),
            ("a*b*c", "aXXbYYc"),
            ("*.mkv", "Ölfilm.MKV"),
        ];
        for (pattern, name) in matching {
            assert!(matches_pattern(pattern, name), "{pattern} / {name}");
        }
        let different = [
            ("Extras", "Extras.Collection"),
            ("Extras", "My Extras"),
            ("Season ??", "Season 1"),
            ("a*b*c", "aXXbYY"),
            ("._*", "Movie._x.mkv"),
            ("?", ""),
        ];
        for (pattern, name) in different {
            assert!(!matches_pattern(pattern, name), "{pattern} / {name}");
        }
    }

    #[test]
    fn exclusions_are_trimmed_without_repeats_and_refuse_paths() {
        let input = Exclusions {
            folders: vec![
                " Extras ".into(),
                "extras".into(),
                String::new(),
                "Sample".into(),
            ],
            files: vec!["*trailer*".into()],
        };
        assert_eq!(
            input.checked().unwrap(),
            Exclusions {
                folders: vec!["Extras".into(), "Sample".into()],
                files: vec!["*trailer*".into()],
            }
        );
        for refused in ["a/b", "C:\\x", &"x".repeat(MAX_ENTRY_CHARS + 1)] {
            let input = Exclusions {
                folders: Vec::new(),
                files: vec![refused.to_owned()],
            };
            assert!(
                matches!(input.checked(), Err(AppError::InvalidInput(_))),
                "{refused}"
            );
        }
    }
}
