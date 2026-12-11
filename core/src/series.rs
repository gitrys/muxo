//! Recognises episodes of a series from the file name or its season folder (D18).
//!
//! The file name patterns are those of the old app (`shared/series-from-filename.ts`):
//! `Show S01E02`, `Show S01 E02` (also `_`/`-` between) and `Show 1x02`, with the show name in
//! front. New: double episodes (`S02E02-E03`, `S01E01E02`), season 0 for specials, and a season
//! folder (`Season 02`, `Staffel 02`, `Specials`) below the show folder. The show folder names the
//! show also when the file name has a pattern and names the same show, since release names of one
//! show differ (`Show` and `Show.2019`, D200); season and episode then still come from the file
//! name. The same rules
//! apply however a file was added (the old app differed between folders and single files).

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
    let folder = season_folder(path);
    match (from_file_name(stem), folder) {
        (Some(info), Some((_, name))) if same_show(&info.name, &name) => Some(SeriesInfo {
            key: key_of(&name),
            name,
            ..info
        }),
        (Some(info), _) => Some(info),
        (None, Some((season, name))) => Some(SeriesInfo {
            key: key_of(&name),
            name,
            season,
            episode: None,
            last_episode: None,
        }),
        (None, None) => None,
    }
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

/// `<show>/Season 02/<file>`, `<show>/Staffel 2/<file>` or `<show>/Specials/<file>`: the season
/// the folder tells and the show named by the folder above it.
fn season_folder(path: &Path) -> Option<(u32, String)> {
    let season_folder = path.parent()?;
    let season = season_number(season_folder.file_name()?.to_str()?)?;
    let name = season_folder
        .parent()?
        .file_name()?
        .to_str()?
        .trim()
        .to_owned();
    (!key_of(&name).is_empty()).then_some((season, name))
}

/// Whether the show folder names the show of the file name: the words of one start the other's,
/// with German umlauts spelled out (`mysteriöse` = `mysterioese`). So a release name with a year
/// (`Show.2019`) or a folder with one (`Show (2019)`) still fits, but a folder like `Downloads`
/// does not take over the show.
fn same_show(file_name: &str, folder: &str) -> bool {
    let words = |name: &str| -> Vec<String> {
        let spelled: String = name
            .to_lowercase()
            .chars()
            .flat_map(|c| match c {
                'ä' => vec!['a', 'e'],
                'ö' => vec!['o', 'e'],
                'ü' => vec!['u', 'e'],
                'ß' => vec!['s', 's'],
                other => vec![other],
            })
            .collect();
        key_of(&spelled).split(' ').map(str::to_owned).collect()
    };
    let (a, b) = (words(file_name), words(folder));
    let shorter = a.len().min(b.len());
    shorter > 0 && a[..shorter] == b[..shorter]
}

fn season_number(folder: &str) -> Option<u32> {
    let lower = folder.trim().to_lowercase();
    if lower == "specials" {
        return Some(0);
    }
    let rest = lower
        .strip_prefix("season")
        .or_else(|| lower.strip_prefix("staffel"))?
        .trim_start();
    (!rest.is_empty() && rest.len() <= 4 && rest.bytes().all(|b| b.is_ascii_digit()))
        .then(|| rest.parse().ok())?
}

/// One row of the Audio sync list (D150): a reference and the file whose track is added to it,
/// as places in the two lists given to [`pair_files`]; `None` where the partner is missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FilePair {
    pub reference: Option<u32>,
    pub other: Option<u32>,
    /// `S01E02` or `S01E02-E03`: the reference's code, else the other file's; `None` without one.
    pub code: Option<String>,
}

/// Season, episode and last episode of a file whose name tells the episode.
type EpisodeKey = (u32, u32, Option<u32>);

fn episode_key(path: &str) -> Option<EpisodeKey> {
    let info = detect(Path::new(path))?;
    Some((info.season, info.episode?, info.last_episode))
}

fn code_text((season, episode, last): EpisodeKey) -> String {
    match last {
        Some(last) => format!("S{season:02}E{episode:02}-E{last:02}"),
        None => format!("S{season:02}E{episode:02}"),
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Pairs the references with the files whose tracks are added to them (D150).
///
/// - Files with the same season and episode (and last episode) pair up.
/// - The rest without a code pair up in name order ("Ep 2" before "Ep 10"). Those left on one
///   side then take the files with a code that found no partner, in episode order, so a season
///   named `S01E01…` pairs with one named `Folge 1…`. Two files with different codes never pair.
/// - What is left has a missing partner.
/// - One reference and one other file always pair, whatever their names: the user chose them
///   for each other (D142).
///
/// Sorted by episode, rows without one after them by name.
pub fn pair_files(references: &[String], others: &[String]) -> Vec<FilePair> {
    let keys = |paths: &[String]| paths.iter().map(|p| episode_key(p)).collect::<Vec<_>>();
    let (reference_keys, other_keys) = (keys(references), keys(others));
    if references.len() == 1 && others.len() == 1 {
        return vec![FilePair {
            reference: Some(0),
            other: Some(0),
            code: reference_keys[0].or(other_keys[0]).map(code_text),
        }];
    }
    let mut pairs: Vec<(Option<usize>, Option<usize>)> = Vec::new();
    let mut taken = vec![false; others.len()];
    let mut unpaired_coded = Vec::new();
    let mut unpaired_plain = Vec::new();
    for (r, key) in reference_keys.iter().enumerate() {
        let Some(key) = key else {
            unpaired_plain.push(r);
            continue;
        };
        let partner = (0..others.len()).find(|&o| !taken[o] && other_keys[o].as_ref() == Some(key));
        match partner {
            Some(o) => {
                taken[o] = true;
                pairs.push((Some(r), Some(o)));
            }
            None => unpaired_coded.push(r),
        }
    }
    let left = |coded: bool| -> Vec<usize> {
        (0..others.len())
            .filter(|&o| !taken[o] && other_keys[o].is_some() == coded)
            .collect()
    };
    let (mut others_coded, mut others_plain) = (left(true), left(false));
    let by_name = |paths: &[String], list: &mut Vec<usize>| {
        list.sort_by(|&a, &b| {
            crate::folders::listing::natural_cmp(file_name(&paths[a]), file_name(&paths[b]))
        });
    };
    let by_code =
        |found: &[Option<EpisodeKey>], list: &mut Vec<usize>| list.sort_by_key(|&i| found[i]);
    by_name(references, &mut unpaired_plain);
    by_name(others, &mut others_plain);
    by_code(&reference_keys, &mut unpaired_coded);
    by_code(&other_keys, &mut others_coded);

    // Plain with plain; what is left on one side then with the other side's coded files.
    let common = unpaired_plain.len().min(others_plain.len());
    pairs.extend((0..common).map(|i| (Some(unpaired_plain[i]), Some(others_plain[i]))));
    let (rest_references, rest_others): (Vec<usize>, Vec<usize>) = if unpaired_plain.len() > common
    {
        let plain = &unpaired_plain[common..];
        let paired = plain.len().min(others_coded.len());
        pairs.extend((0..paired).map(|i| (Some(plain[i]), Some(others_coded[i]))));
        let mut rest = plain[paired..].to_vec();
        rest.extend(&unpaired_coded);
        (rest, others_coded[paired..].to_vec())
    } else {
        let plain = &others_plain[common..];
        let paired = plain.len().min(unpaired_coded.len());
        pairs.extend((0..paired).map(|i| (Some(unpaired_coded[i]), Some(plain[i]))));
        let mut rest = plain[paired..].to_vec();
        rest.extend(&others_coded);
        (unpaired_coded[paired..].to_vec(), rest)
    };
    pairs.extend(rest_references.into_iter().map(|r| (Some(r), None)));
    pairs.extend(rest_others.into_iter().map(|o| (None, Some(o))));

    let key_of_pair = |&(r, o): &(Option<usize>, Option<usize>)| {
        r.and_then(|r| reference_keys[r])
            .or_else(|| o.and_then(|o| other_keys[o]))
    };
    let name_of_pair = |&(r, o): &(Option<usize>, Option<usize>)| match (r, o) {
        (Some(r), _) => file_name(&references[r]),
        (None, Some(o)) => file_name(&others[o]),
        (None, None) => "",
    };
    pairs.sort_by(|a, b| match (key_of_pair(a), key_of_pair(b)) {
        (Some(x), Some(y)) => x.cmp(&y).then_with(|| a.cmp(b)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => crate::folders::listing::natural_cmp(name_of_pair(a), name_of_pair(b))
            .then_with(|| a.cmp(b)),
    });
    pairs
        .iter()
        .map(|pair| FilePair {
            reference: pair.0.and_then(|r| u32::try_from(r).ok()),
            other: pair.1.and_then(|o| u32::try_from(o).ok()),
            code: key_of_pair(pair).map(code_text),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn paths(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    /// The pairs as (reference, other, code), for short asserts.
    fn paired(
        references: &[&str],
        others: &[&str],
    ) -> Vec<(Option<u32>, Option<u32>, Option<String>)> {
        pair_files(&paths(references), &paths(others))
            .into_iter()
            .map(|p| (p.reference, p.other, p.code))
            .collect()
    }

    fn code(text: &str) -> Option<String> {
        Some(text.to_owned())
    }

    #[test]
    fn files_pair_by_episode_whatever_their_order() {
        let pairs = paired(
            &["D:/A/Show.S01E02.mkv", "D:/A/Show.S01E01.mkv"],
            &["D:/B/Show.S01E01.de.mka", "D:/B/Show.S01E02.de.mka"],
        );
        assert_eq!(
            pairs,
            vec![
                (Some(1), Some(0), code("S01E01")),
                (Some(0), Some(1), code("S01E02"))
            ]
        );
    }

    #[test]
    fn an_episode_without_partner_is_missing_and_never_takes_another_episode() {
        let pairs = paired(
            &["Show.S01E01.mkv", "Show.S01E02.mkv"],
            &["Show.S01E01.mka", "Show.S01E03.mka"],
        );
        assert_eq!(
            pairs,
            vec![
                (Some(0), Some(0), code("S01E01")),
                (Some(1), None, code("S01E02")),
                (None, Some(1), code("S01E03")),
            ]
        );
    }

    #[test]
    fn a_double_episode_pairs_only_with_the_same_double_episode() {
        let pairs = paired(
            &["Show.S02E02-E03.mkv"],
            &["Show.S02E02.mka", "Show.S02E02E03.mka"],
        );
        assert_eq!(
            pairs,
            vec![
                (None, Some(0), code("S02E02")),
                (Some(0), Some(1), code("S02E02-E03"))
            ]
        );
    }

    #[test]
    fn names_without_a_code_pair_in_natural_name_order() {
        let pairs = paired(
            &["Ep 10.mkv", "Ep 2.mkv"],
            &["Teil 2.mka", "Teil 10.mka", "Teil 11.mka"],
        );
        assert_eq!(
            pairs,
            vec![
                (Some(1), Some(0), None),
                (Some(0), Some(1), None),
                (None, Some(2), None)
            ]
        );
    }

    #[test]
    fn a_coded_season_pairs_with_a_plain_one_in_episode_order() {
        let pairs = paired(
            &["Show.S01E02.mkv", "Show.S01E01.mkv"],
            &["Folge 1.mka", "Folge 2.mka"],
        );
        assert_eq!(
            pairs,
            vec![
                (Some(1), Some(0), code("S01E01")),
                (Some(0), Some(1), code("S01E02"))
            ]
        );
        // The same the other way round: the code comes from the file that has one.
        let pairs = paired(
            &["Folge 1.mkv", "Folge 2.mkv"],
            &["Show.S01E02.mka", "Show.S01E01.mka"],
        );
        assert_eq!(
            pairs,
            vec![
                (Some(0), Some(1), code("S01E01")),
                (Some(1), Some(0), code("S01E02"))
            ]
        );
    }

    #[test]
    fn matched_episodes_come_first_and_the_plain_rest_pairs_by_name() {
        let pairs = paired(
            &["Show.S01E01.mkv", "Bonus b.mkv", "Bonus a.mkv"],
            &["Extra 1.mka", "Show.S01E01.mka"],
        );
        assert_eq!(
            pairs,
            vec![
                (Some(0), Some(1), code("S01E01")),
                (Some(2), Some(0), None),
                (Some(1), None, None)
            ]
        );
    }

    #[test]
    fn one_file_on_each_side_always_pairs() {
        assert_eq!(
            paired(&["Show.S01E02.mkv"], &["Show.S01E03.mka"]),
            vec![(Some(0), Some(0), code("S01E02"))]
        );
        assert_eq!(
            paired(&["Movie.mkv"], &["Film.mka"]),
            vec![(Some(0), Some(0), None)]
        );
    }

    #[test]
    fn a_season_told_only_by_its_folder_counts_as_without_episode() {
        let pairs = paired(
            &["D:/Show/Season 01/a.mkv", "D:/Show/Season 01/b.mkv"],
            &["x.mka", "y.mka"],
        );
        assert_eq!(
            pairs,
            vec![(Some(0), Some(0), None), (Some(1), Some(1), None)]
        );
    }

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
        // Season and episode come from a file name with a pattern, the show from the folder.
        let path: PathBuf = ["Lost", "Season 09", "lost.s01e02.mkv"].iter().collect();
        assert_eq!(detect(&path), Some(info("Lost", 1, Some(2), None)));
        // Specials are season 0.
        let path: PathBuf = ["Lost", "Specials", "Making of.mkv"].iter().collect();
        assert_eq!(detect(&path), Some(info("Lost", 0, None, None)));
        // Not a season folder.
        let path: PathBuf = ["Movies", "Seasonal", "Film.mkv"].iter().collect();
        assert_eq!(detect(&path), None);
        // Without a show folder above the season folder the file name names the show.
        let path: PathBuf = ["Season 01", "Show S01E02.mkv"].iter().collect();
        assert_eq!(detect(&path), Some(info("Show", 1, Some(2), None)));
        // A folder that names another show does not take over (D200).
        let path: PathBuf = ["Downloads", "Season 01", "Show S01E02.mkv"]
            .iter()
            .collect();
        assert_eq!(detect(&path), Some(info("Show", 1, Some(2), None)));
        // A year in the folder or the file name still fits.
        let path: PathBuf = ["Dark (2017)", "Season 01", "dark.s01e02.mkv"]
            .iter()
            .collect();
        assert_eq!(detect(&path), Some(info("Dark (2017)", 1, Some(2), None)));
    }

    /// The seasons of one show in its folder group together, though only one release name has
    /// the year (D200).
    #[test]
    fn the_show_folder_groups_release_names_that_differ() {
        let show = "Miss Fishers neue mysteriöse Mordfälle";
        let first: PathBuf = [
            "E:\\",
            show,
            "Season 01",
            "miss.fishers.neue.mysterioese.mordfaelle.s01e01.german.dl.1080p.bluray.x264-awards.mkv",
        ]
        .iter()
        .collect();
        let second: PathBuf = [
            "E:\\",
            show,
            "Season 02",
            "miss.fishers.neue.mysterioese.mordfaelle.2019.s02e01.german.1080p.web.h264-wayne.mkv",
        ]
        .iter()
        .collect();
        let (first, second) = (detect(&first).unwrap(), detect(&second).unwrap());
        assert_eq!(first.key, second.key);
        assert_eq!(first.name, show);
        assert_eq!((first.season, first.episode), (1, Some(1)));
        assert_eq!((second.season, second.episode), (2, Some(1)));
        // Without the folders they stay apart, as before.
        assert_ne!(
            file("miss.fishers.neue.mysterioese.mordfaelle.s01e01.mkv")
                .unwrap()
                .key,
            file("miss.fishers.neue.mysterioese.mordfaelle.2019.s02e01.mkv")
                .unwrap()
                .key
        );
    }
}
