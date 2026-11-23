//! Title and year of a film from its file name (MVP 6, D29), for the TMDB search: "Film (2020)",
//! "Film [2020]", "Film.2020.1080p.BluRay", "Film_2020". The rules of the old app
//! (`shared/title-year.ts`): a year only counts when it is plausible, so "Blade Runner 2049" keeps
//! its whole title; dots, underscores and dashes become spaces.

use serde::Serialize;
use specta::Type;

/// A title to search for, with the year when the name gives one. Also the heading of the file's
/// details (D49).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct TitleYear {
    pub title: String,
    pub year: Option<u32>,
}

/// Title and year from a file name without its extension (`LibraryFile::title_stem`).
pub fn title_and_year(stem: &str) -> TitleYear {
    let stem = stem.trim();
    let max_year = current_year() + 1;
    if let Some(found) = bracketed_year(stem, max_year) {
        return found;
    }
    if let Some(found) = separated_year(stem, max_year) {
        return found;
    }
    TitleYear {
        title: spaced(stem),
        year: None,
    }
}

/// The heading of a file's details (D49): title and year of a film, as for the TMDB search; an
/// episode keeps its file name, since the series name alone would not tell the episodes apart.
pub fn heading(stem: &str, episode: bool) -> TitleYear {
    if episode {
        TitleYear {
            title: stem.trim().to_owned(),
            year: None,
        }
    } else {
        title_and_year(stem)
    }
}

/// "Title (2020) …" or "Title [2020] …": the first bracketed year with a title before it. A year
/// out of range still ends the title, as in the old app, but is not used.
fn bracketed_year(stem: &str, max_year: u32) -> Option<TitleYear> {
    let chars: Vec<char> = stem.chars().collect();
    for (i, &open) in chars.iter().enumerate() {
        let close = match open {
            '(' => ')',
            '[' => ']',
            _ => continue,
        };
        let digits: String = chars.iter().skip(i + 1).take(4).collect();
        if digits.len() == 4
            && digits.chars().all(|c| c.is_ascii_digit())
            && chars.get(i + 5) == Some(&close)
        {
            let title = spaced(&chars[..i].iter().collect::<String>());
            if title.is_empty() {
                continue;
            }
            let year: u32 = digits.parse().ok()?;
            let year = (1900..=max_year).contains(&year).then_some(year);
            return Some(TitleYear { title, year });
        }
    }
    None
}

fn is_separator(c: char) -> bool {
    matches!(c, '.' | ' ' | '_' | '-')
}

/// "Title.2020.1080p", "Title 2020", "Title_2020": a year from 1960 on between separators (or at
/// the end), with a title before it; everything after the year is release info and goes.
fn separated_year(stem: &str, max_year: u32) -> Option<TitleYear> {
    let chars: Vec<char> = stem.chars().collect();
    for i in 1..chars.len() {
        if !is_separator(chars[i - 1]) || i + 4 > chars.len() {
            continue;
        }
        let digits: String = chars[i..i + 4].iter().collect();
        if !digits.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let after = chars.get(i + 4).copied();
        if after.is_some_and(|c| !is_separator(c)) {
            continue;
        }
        let Ok(year) = digits.parse::<u32>() else {
            continue;
        };
        if !(1960..=max_year).contains(&year) {
            continue;
        }
        let title = spaced(&chars[..i - 1].iter().collect::<String>());
        if !title.is_empty() {
            return Some(TitleYear {
                title,
                year: Some(year),
            });
        }
    }
    None
}

/// Dots, underscores and dashes as spaces, runs of spaces as one, trimmed.
fn spaced(text: &str) -> String {
    text.split(|c: char| is_separator(c) || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The current year (UTC), close enough for "plausible year" (a day early or late at new year).
fn current_year() -> u32 {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // An average year of 365.2425 days.
    1970 + u32::try_from(seconds / 31_556_952).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(stem: &str) -> (String, Option<u32>) {
        let found = title_and_year(stem);
        (found.title, found.year)
    }

    #[test]
    fn heading_of_a_film_and_of_an_episode() {
        assert_eq!(
            heading("Retirement.Plan.2023.1080p", false),
            TitleYear {
                title: "Retirement Plan".into(),
                year: Some(2023)
            }
        );
        assert_eq!(
            heading("Show.S01E02.Pilot.1080p", true),
            TitleYear {
                title: "Show.S01E02.Pilot.1080p".into(),
                year: None
            }
        );
    }

    #[test]
    fn years_in_brackets() {
        assert_eq!(parse("Inception (2010)"), ("Inception".into(), Some(2010)));
        assert_eq!(parse("Inception [2010]"), ("Inception".into(), Some(2010)));
        assert_eq!(
            parse("Über die Brücke (2020) German DL 1080p"),
            ("Über die Brücke".into(), Some(2020))
        );
        assert_eq!(
            parse("The.Matrix.(1999)"),
            ("The Matrix".into(), Some(1999))
        );
        // A bracketed year out of range ends the title but is not used.
        assert_eq!(parse("Film (1234)"), ("Film".into(), None));
    }

    #[test]
    fn years_between_separators() {
        assert_eq!(
            parse("The.Matrix.1999.1080p.BluRay.x264"),
            ("The Matrix".into(), Some(1999))
        );
        assert_eq!(parse("Film_2020"), ("Film".into(), Some(2020)));
        assert_eq!(parse("Film - 2020 - Extended"), ("Film".into(), Some(2020)));
        assert_eq!(parse("Some Movie 2008"), ("Some Movie".into(), Some(2008)));
    }

    #[test]
    fn numbers_that_are_no_year_stay_in_the_title() {
        // 2049 is later than next year: part of the title.
        assert_eq!(
            parse("Blade Runner 2049"),
            ("Blade Runner 2049".into(), None)
        );
        assert_eq!(
            parse("Blade.Runner.2049.2017.1080p"),
            ("Blade Runner 2049".into(), Some(2017))
        );
        // A year needs a title before it.
        assert_eq!(parse("1917"), ("1917".into(), None));
        assert_eq!(parse("1917 (2019)"), ("1917".into(), Some(2019)));
        // Too early for the separated form, and glued to letters.
        assert_eq!(parse("Metropolis 1927"), ("Metropolis 1927".into(), None));
        assert_eq!(parse("Film2020"), ("Film2020".into(), None));
    }

    #[test]
    fn names_without_a_year() {
        assert_eq!(parse("Some_Movie.Name"), ("Some Movie Name".into(), None));
        assert_eq!(parse("  Film  "), ("Film".into(), None));
    }
}
