//! Recognises episodes of a series from the file name or its season folder (D18).
//!
//! The file name patterns are those of the old app (`shared/series-from-filename.ts`):
//! `Show S01E02`, `Show S01 E02` (also `_`/`-` between) and `Show 1x02`, with the show name in
//! front. New: double episodes (`S02E02-E03`, `S01E01E02`), season 0 for specials, and a season
//! folder (`Season 02`, `Staffel 02`) below the show folder when the name has no pattern. The same
//! rules apply however a file was added (the old app differed between folders and single files).

use std::path::Path;

use serde::Serialize;
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SeriesInfo {
    /// The show as written, e.g. `Another Show`.
    pub name: String,
    /// Groups the files of one show: lower case, words separated by single spaces, so
    /// `Another Show` and `another.show` are the same show.
    pub key: String,
    /// 0 for specials.
    pub season: u32,
    /// `None` when only the season folder told the season.
    pub episode: Option<u32>,
    /// Last episode of a file with several (`S02E02-E03` → 3); `None` for a single episode.
    pub last_episode: Option<u32>,
}

/// Series information for a file, or `None` for a movie.
pub fn detect(path: &Path) -> Option<SeriesInfo> {
    let stem = path.file_stem()?.to_str()?;
    from_file_name(stem).or_else(|| from_season_folder(path))
}

/// Grouping key of a show name: lower case, letters and digits only, single spaces.
pub fn key_of(name: &str) -> String {
    name.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

fn from_file_name(stem: &str) -> Option<SeriesInfo> {
    // As in the old app: the first pattern whose show name is usable wins.
    [find_season_episode, find_cross]
        .into_iter()
        .find_map(|find| {
            let (start, code) = find(stem)?;
            let name = clean_show_name(&stem[..start])?;
            Some(SeriesInfo {
                key: key_of(&name),
                name,
                season: code.season,
                episode: Some(code.episode),
                last_episode: code.last_episode,
            })
        })
}

/// Where the episode code is in a file name, in UTF-16 code units as the window's strings count
/// them (D86): "Show.S02E03.de.srt" → 5..11.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub struct CodeSpan {
    pub start: u32,
    pub end: u32,
}

/// The episode code of the file name `name` (the last part of a path), found as [`detect`] finds
/// it in the name; `None` without one.
pub fn episode_code_span(name: &str) -> Option<CodeSpan> {
    let file_name = Path::new(name).file_name()?.to_str()?;
    let stem = Path::new(file_name).file_stem()?.to_str()?;
    let (start, code) = [find_season_episode, find_cross]
        .into_iter()
        .find_map(|find| {
            let (start, code) = find(stem)?;
            clean_show_name(&stem[..start])?;
            Some((start, code))
        })?;
    let units = |bytes: usize| u32::try_from(stem[..bytes].encode_utf16().count()).ok();
    Some(CodeSpan {
        start: units(start)?,
        end: units(code.end)?,
    })
}

struct Code {
    season: u32,
    episode: u32,
    last_episode: Option<u32>,
    /// Byte offset after the code, for marking it (D86).
    end: usize,
}

/// `S01E02`, `S01 E02`, `S01_E02`, `S01-E02` (and `S01E02-E03`, `S01E02E03`): byte offset of the
/// `S` and the numbers. The code must be followed by a separator or the end, and the show name in
/// front must not be empty.
fn find_season_episode(stem: &str) -> Option<(usize, Code)> {
    let bytes = stem.as_bytes();
    (1..bytes.len()).find_map(|start| {
        if !bytes[start].eq_ignore_ascii_case(&b's') {
            return None;
        }
        let (season, mut i) = digits(bytes, start + 1)?;
        while i < bytes.len() && matches!(bytes[i], b'_' | b' ' | b'-') {
            i += 1;
        }
        if !bytes.get(i)?.eq_ignore_ascii_case(&b'e') {
            return None;
        }
        let (episode, end) = digits(bytes, i + 1)?;
        let (last_episode, end) = more_episodes(bytes, end);
        separator_or_end(bytes, end).then_some((
            start,
            Code {
                season,
                episode,
                last_episode,
                end,
            },
        ))
    })
}

/// `1x02` (and `1x02-03` is not a thing; only one episode). Not inside a longer number.
fn find_cross(stem: &str) -> Option<(usize, Code)> {
    let bytes = stem.as_bytes();
    (1..bytes.len()).find_map(|start| {
        if !bytes[start].is_ascii_digit() || bytes[start - 1].is_ascii_digit() {
            return None;
        }
        let (season, i) = digits(bytes, start)?;
        if !bytes.get(i)?.eq_ignore_ascii_case(&b'x') {
            return None;
        }
        let (episode, end) = digits(bytes, i + 1)?;
        separator_or_end(bytes, end).then_some((
            start,
            Code {
                season,
                episode,
                last_episode: None,
                end,
            },
        ))
    })
}

/// 1 to 4 ASCII digits at `at` (not more, like the old app's `\d{1,4}`); the number and the
/// offset after them.
fn digits(bytes: &[u8], at: usize) -> Option<(u32, usize)> {
    let count = bytes[at.min(bytes.len())..]
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .count();
    if !(1..=4).contains(&count) {
        return None;
    }
    let text = std::str::from_utf8(&bytes[at..at + count]).ok()?;
    Some((text.parse().ok()?, at + count))
}

/// `-E03` or `E03` right after an episode: the last episode of a multi-episode file.
fn more_episodes(bytes: &[u8], at: usize) -> (Option<u32>, usize) {
    let mut i = at;
    if bytes.get(i) == Some(&b'-') {
        i += 1;
    }
    if bytes.get(i).is_some_and(|b| b.eq_ignore_ascii_case(&b'e'))
        && let Some((last, end)) = digits(bytes, i + 1)
        && separator_or_end(bytes, end)
    {
        return (Some(last), end);
    }
    (None, at)
}

fn separator_or_end(bytes: &[u8], at: usize) -> bool {
    bytes
        .get(at)
        .is_none_or(|b| matches!(b, b'.' | b' ' | b'_' | b'-'))
}

/// The show part in front of the code: `.`, `_` and `-` become spaces. Refused like in the old
/// app when nothing sensible is left (shorter than 2 characters, only digits, `S01`, `E02`).
fn clean_show_name(raw: &str) -> Option<String> {
    let name = raw
        .split(|c: char| matches!(c, '.' | '_' | '-') || c.is_whitespace())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let looks_like_code = |prefix: char| {
        name.len() > 1
            && name
                .chars()
                .next()
                .is_some_and(|c| c.eq_ignore_ascii_case(&prefix))
            && name[1..].bytes().all(|b| b.is_ascii_digit())
    };
    if name.chars().count() < 2
        || name.bytes().all(|b| b.is_ascii_digit())
        || looks_like_code('s')
        || looks_like_code('e')
    {
        return None;
    }
    Some(name)
}

/// `<show>/Season 02/<file>` or `<show>/Staffel 2/<file>`: season from the folder, show from the
/// folder above it.
fn from_season_folder(path: &Path) -> Option<SeriesInfo> {
    let season_folder = path.parent()?;
    let season = season_number(season_folder.file_name()?.to_str()?)?;
    let name = season_folder
        .parent()?
        .file_name()?
        .to_str()?
        .trim()
        .to_owned();
    if name.is_empty() {
        return None;
    }
    Some(SeriesInfo {
        key: key_of(&name),
        name,
        season,
        episode: None,
        last_episode: None,
    })
}

fn season_number(folder: &str) -> Option<u32> {
    let lower = folder.trim().to_lowercase();
    let rest = lower
        .strip_prefix("season")
        .or_else(|| lower.strip_prefix("staffel"))?
        .trim_start();
    (!rest.is_empty() && rest.len() <= 4 && rest.bytes().all(|b| b.is_ascii_digit()))
        .then(|| rest.parse().ok())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// The cases of the window's `season-subtitles.test.ts` (episodeCodeParts) before D86.
    #[test]
    fn the_episode_code_is_found_where_detect_finds_it() {
        let span = |name: &str| episode_code_span(name).map(|s| (s.start, s.end));
        assert_eq!(span("Show.S02E03.de.srt"), Some((5, 11)));
        assert_eq!(span("/subs/Show.S02E03-E04.de.srt"), Some((5, 15)));
        assert_eq!(span("Show 2x03.srt"), Some((5, 9)));
        assert_eq!(span("German.srt"), None);
        // Counted in UTF-16 units: "Ü" is one, though two bytes in UTF-8.
        assert_eq!(span("Über.S01E02.srt"), Some((5, 11)));
    }

    fn info(name: &str, season: u32, episode: Option<u32>, last: Option<u32>) -> SeriesInfo {
        SeriesInfo {
            name: name.to_owned(),
            key: key_of(name),
            season,
            episode,
            last_episode: last,
        }
    }

    fn file(name: &str) -> Option<SeriesInfo> {
        detect(Path::new(name))
    }

    #[test]
    fn recognises_the_patterns_of_the_old_app() {
        assert_eq!(
            file("Test Show - S01E02.mkv"),
            Some(info("Test Show", 1, Some(2), None))
        );
        assert_eq!(
            file("Show.Name.s02e10.720p.mkv"),
            Some(info("Show Name", 2, Some(10), None))
        );
        assert_eq!(
            file("Show S03 E04.mkv"),
            Some(info("Show", 3, Some(4), None))
        );
        assert_eq!(
            file("Show_S03_E04.mkv"),
            Some(info("Show", 3, Some(4), None))
        );
        assert_eq!(
            file("Another Show 1x01.mkv"),
            Some(info("Another Show", 1, Some(1), None))
        );
        assert_eq!(
            file("Show 12x105.mp4"),
            Some(info("Show", 12, Some(105), None))
        );
    }

    #[test]
    fn recognises_double_episodes_and_specials() {
        assert_eq!(
            file("Test Show - S02E02-E03 - Double Feature.mkv"),
            Some(info("Test Show", 2, Some(2), Some(3)))
        );
        assert_eq!(
            file("Show S01E01E02.mkv"),
            Some(info("Show", 1, Some(1), Some(2)))
        );
        assert_eq!(
            file("Test Show - S00E01 - Special.mkv"),
            Some(info("Test Show", 0, Some(1), None))
        );
    }

    #[test]
    fn names_that_are_no_episode_stay_movies() {
        for name in [
            "Movie (2019).mkv",
            "S01E02.mkv",         // no show name in front
            "S01 - S01E02.mkv",   // the "show" is only a season code
            "12 S01E02.mkv",      // only digits
            "Movie 12345x01.mkv", // too many digits
            "Show S01E02x.mkv",   // no separator after the code
            "1917.mkv",
            "Mission S1.mkv",
        ] {
            assert_eq!(file(name), None, "{name}");
        }
    }

    #[test]
    fn the_key_ignores_case_and_separators() {
        let a = file("Another Show 1x01.mkv").unwrap();
        let b = file("another.show.s01e02.mkv").unwrap();
        assert_eq!(a.key, b.key);
        assert_eq!(b.name, "another show");
        assert_eq!(key_of("Über die Brücke"), "über die brücke");
    }

    #[test]
    fn a_season_folder_names_the_show_when_the_file_does_not() {
        let path: PathBuf = ["Lost", "Season 02", "Pilot.mkv"].iter().collect();
        assert_eq!(detect(&path), Some(info("Lost", 2, None, None)));
        let path: PathBuf = ["Dark", "Staffel 1", "Folge eins.mkv"].iter().collect();
        assert_eq!(detect(&path), Some(info("Dark", 1, None, None)));
        // The file name wins when it has a pattern.
        let path: PathBuf = ["Folder", "Season 09", "Show S01E02.mkv"].iter().collect();
        assert_eq!(detect(&path), Some(info("Show", 1, Some(2), None)));
        // Not a season folder.
        let path: PathBuf = ["Movies", "Seasonal", "Film.mkv"].iter().collect();
        assert_eq!(detect(&path), None);
    }
}
