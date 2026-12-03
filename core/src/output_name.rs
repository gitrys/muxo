//! The name of a remuxed file (D127): a template for films and one for episodes, filled with the
//! title from TMDB (in a chosen language) or from the file name. The same rules for the remux,
//! its dry run, the "Saved as" of the details and the preview of Settings › File names, so all
//! of them show the same name. The free name in the output folder (" (2)") is the remux's
//! business (`remux::target_path`).

use std::path::Path;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::language::LanguageTag;
use crate::library::LibraryFile;
use crate::title::{self, TitleYear};
use crate::tmdb::{LocalTitle, TmdbMatch, TmdbType};

/// `title_language` for the title in its own language (TMDB's `original_title`).
pub const ORIGINAL_TITLE: &str = "original";

/// The languages a title can be asked for, as TMDB writes them, with their names.
#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TitleLanguage {
    pub code: &'static str,
    pub name: &'static str,
}

pub const TITLE_LANGUAGES: &[TitleLanguage] = &[
    TitleLanguage {
        code: "de-DE",
        name: "German (de-DE)",
    },
    TitleLanguage {
        code: "en-US",
        name: "English (en-US)",
    },
    TitleLanguage {
        code: "fr-FR",
        name: "French (fr-FR)",
    },
    TitleLanguage {
        code: "es-ES",
        name: "Spanish (es-ES)",
    },
    TitleLanguage {
        code: "it-IT",
        name: "Italian (it-IT)",
    },
    TitleLanguage {
        code: ORIGINAL_TITLE,
        name: "Original title",
    },
];

/// The placeholders of the film template.
pub const FILM_PLACEHOLDERS: &[&str] = &["title", "year", "original_title", "source_name"];
/// The placeholders of the episode template.
pub const EPISODE_PLACEHOLDERS: &[&str] =
    &["series", "series_year", "season", "episode", "source_name"];

/// Longest template, in characters.
const MAX_TEMPLATE_CHARS: usize = 200;
/// Longest name Muxo makes, in characters, without " (2)" and ".mkv": well within the 255 bytes a
/// name may have on Windows and Linux.
const MAX_NAME_CHARS: usize = 180;

/// Where the title of the name comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TitleSource {
    /// The TMDB match the file has for its original language (D29).
    #[default]
    Tmdb,
    /// Title and year from the file name, as for the TMDB search.
    FileName,
}

/// What a file gets when TMDB gives no usable title: none found, uncertain, or not looked up in
/// the chosen language yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum WithoutMatch {
    /// Title and year from the file name.
    #[default]
    FileName,
    /// The source name, as without a template.
    Keep,
}

/// Settings › File names (D127).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase", default)]
pub struct FileNaming {
    /// Off: the remuxed file keeps the source name, as before D127.
    pub rename: bool,
    pub films: String,
    pub episodes: String,
    /// `{season}` and `{episode}` below 10 with a leading zero: S01E03, else S1E3.
    pub leading_zero: bool,
    pub title_from: TitleSource,
    /// One of [`TITLE_LANGUAGES`].
    pub title_language: String,
    pub without_match: WithoutMatch,
}

impl Default for FileNaming {
    fn default() -> FileNaming {
        FileNaming {
            rename: true,
            films: "{title} ({year})".to_owned(),
            episodes: "{series} - S{season}E{episode}".to_owned(),
            leading_zero: true,
            title_from: TitleSource::Tmdb,
            title_language: "de-DE".to_owned(),
            without_match: WithoutMatch::FileName,
        }
    }
}

impl FileNaming {
    /// Checks the settings from the window, which are not trusted: known placeholders only, each
    /// template with one at least, a known title language. Returns them with the templates trimmed.
    pub fn checked(&self) -> Result<FileNaming, AppError> {
        let films = check_template(
            &self.films,
            "films",
            FILM_PLACEHOLDERS,
            EPISODE_PLACEHOLDERS,
        )?;
        let episodes = check_template(
            &self.episodes,
            "episodes",
            EPISODE_PLACEHOLDERS,
            FILM_PLACEHOLDERS,
        )?;
        if !TITLE_LANGUAGES
            .iter()
            .any(|l| l.code == self.title_language)
        {
            return Err(AppError::InvalidInput(format!(
                "Muxo does not know the title language \"{}\".",
                self.title_language
            )));
        }
        Ok(FileNaming {
            films,
            episodes,
            title_language: self.title_language.clone(),
            ..self.clone()
        })
    }

    /// Settings read from the database: unreadable ones count as not set.
    pub fn checked_on_load(self) -> FileNaming {
        self.checked().unwrap_or_default()
    }

    /// The language TMDB is asked for the title in, `None` for the original title (which every
    /// answer carries). Only when the name takes its title from TMDB.
    pub fn tmdb_language(&self) -> Option<&str> {
        (self.rename
            && self.title_from == TitleSource::Tmdb
            && self.title_language != ORIGINAL_TITLE)
            .then_some(self.title_language.as_str())
    }

    /// Whether a match still needs its title asked for (D127): its original title is missing (it
    /// was stored before), or its title in the chosen language. Uncertain matches are left out:
    /// their name takes the title from the file name anyway.
    pub fn needs_title(&self, found: &TmdbMatch) -> bool {
        if !self.rename || self.title_from != TitleSource::Tmdb || found.uncertain {
            return false;
        }
        found.original_title.is_none()
            || self
                .tmdb_language()
                .is_some_and(|l| found.local_title.as_ref().is_none_or(|t| t.language != l))
    }
}

/// The template trimmed, or why it cannot be used.
fn check_template(
    template: &str,
    what: &str,
    allowed: &[&str],
    others: &[&str],
) -> Result<String, AppError> {
    let template = template.trim();
    if template.chars().count() > MAX_TEMPLATE_CHARS {
        return Err(AppError::InvalidInput(format!(
            "The template for {what} is longer than {MAX_TEMPLATE_CHARS} characters."
        )));
    }
    let mut used = 0;
    for part in parts(template) {
        match part {
            Part::Text(_) => {}
            Part::Open => {
                return Err(AppError::InvalidInput(format!(
                    "A “{{” in the template for {what} has no “}}”."
                )));
            }
            Part::Placeholder(name) if allowed.contains(&name) => used += 1,
            Part::Placeholder(name) => {
                let list = allowed
                    .iter()
                    .map(|p| format!("{{{p}}}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let hint = if others.contains(&name) {
                    format!("{{{name}}} is not for {what}. ")
                } else {
                    format!("Muxo does not know {{{name}}}. ")
                };
                return Err(AppError::InvalidInput(format!(
                    "{hint}The template for {what} can use {list}."
                )));
            }
        }
    }
    if used == 0 {
        return Err(AppError::InvalidInput(format!(
            "The template for {what} needs a placeholder such as {{{}}}, or every file gets the same name.",
            allowed[0]
        )));
    }
    Ok(template.to_owned())
}

/// A piece of a template.
#[derive(Debug, PartialEq, Eq)]
enum Part<'a> {
    Text(&'a str),
    Placeholder(&'a str),
    /// A "{" without a "}" after it.
    Open,
}

fn parts(template: &str) -> Vec<Part<'_>> {
    let mut parts = Vec::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        if open > 0 {
            parts.push(Part::Text(&rest[..open]));
        }
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            parts.push(Part::Open);
            return parts;
        };
        parts.push(Part::Placeholder(&after[..close]));
        rest = &after[close + 1..];
    }
    if !rest.is_empty() {
        parts.push(Part::Text(rest));
    }
    parts
}

/// The episode numbers of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpisodeNumbers {
    pub season: u32,
    pub episode: Option<u32>,
    pub last_episode: Option<u32>,
}

/// What the name of one file is made from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameSource {
    /// The source name without its extension.
    pub stem: String,
    /// Title and year from the file name (for an episode: from the series name).
    pub file_title: TitleYear,
    /// `None` for a film.
    pub episode: Option<EpisodeNumbers>,
    /// The file's match (a film) or its series' match (an episode).
    pub tmdb: Option<TmdbMatch>,
}

impl NameSource {
    pub fn of(file: &LibraryFile) -> NameSource {
        let stem = Path::new(&file.name)
            .file_stem()
            .map_or_else(|| file.name.clone(), |s| s.to_string_lossy().into_owned());
        match &file.series {
            Some(series) => NameSource {
                file_title: title::title_and_year(&series.name),
                episode: Some(EpisodeNumbers {
                    season: series.season,
                    episode: series.episode,
                    last_episode: series.last_episode,
                }),
                tmdb: file.series_tmdb.as_ref().and_then(|f| f.found.clone()),
                stem,
            },
            None => NameSource {
                file_title: title::title_and_year(&stem),
                episode: None,
                tmdb: file.tmdb.as_ref().and_then(|f| f.found.clone()),
                stem,
            },
        }
    }
}

/// The name a remuxed file gets, without " (2)" and ".mkv", and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OutputName {
    pub stem: String,
    /// False: the source name stays.
    pub renamed: bool,
    /// One line per decision, for "Saved as" in the details.
    pub reasons: Vec<String>,
}

/// The name of the file `source` describes, by `naming`.
pub fn output_name(source: &NameSource, naming: &FileNaming) -> OutputName {
    if !naming.rename {
        return kept(
            source,
            "The source name stays (Settings › File names).".to_owned(),
        );
    }
    let template = match source.episode {
        Some(_) => &naming.episodes,
        None => &naming.films,
    };
    let (title, title_reason) = match title_of(source, naming) {
        Ok(found) => found,
        Err(missing) => match naming.without_match {
            WithoutMatch::FileName => (
                Title::from_file(source),
                format!("{missing}: title and year from the file name."),
            ),
            WithoutMatch::Keep => {
                return kept(source, format!("{missing}: the source name stays."));
            }
        },
    };
    let numbers = source.episode.as_ref();
    if numbers.is_some_and(|n| n.episode.is_none()) && template.contains("{episode}") {
        return kept(
            source,
            "The file name gives no episode number: the source name stays.".to_owned(),
        );
    }
    let number = |n: u32| {
        if naming.leading_zero {
            format!("{n:02}")
        } else {
            n.to_string()
        }
    };
    let year = title.year.map(|y| y.to_string()).unwrap_or_default();
    let mut filled = String::new();
    for part in parts(template) {
        match part {
            Part::Text(text) => filled.push_str(text),
            // A template that was checked has none; one that was not keeps it as written.
            Part::Open => filled.push('{'),
            Part::Placeholder(name) => match name {
                "title" | "series" => filled.push_str(&title.title),
                "year" | "series_year" => filled.push_str(&year),
                "original_title" => filled.push_str(&title.original),
                "source_name" => filled.push_str(&source.stem),
                "season" => {
                    if let Some(n) = numbers {
                        filled.push_str(&number(n.season));
                    }
                }
                "episode" => {
                    if let Some(n) = numbers
                        && let Some(episode) = n.episode
                    {
                        filled.push_str(&number(episode));
                        if let Some(last) = n.last_episode {
                            filled.push_str("-E");
                            filled.push_str(&number(last));
                        }
                    }
                }
                other => {
                    filled.push('{');
                    filled.push_str(other);
                    filled.push('}');
                }
            },
        }
    }
    let stem = clean(&filled);
    if stem.is_empty() || is_reserved(&stem) {
        return kept(
            source,
            "The template gives no usable name: the source name stays.".to_owned(),
        );
    }
    OutputName {
        stem,
        renamed: true,
        reasons: vec![format!("Template “{template}”."), title_reason],
    }
}

fn kept(source: &NameSource, reason: String) -> OutputName {
    OutputName {
        stem: source.stem.clone(),
        renamed: false,
        reasons: vec![reason],
    }
}

/// The title, its year and the original title for the placeholders.
struct Title {
    title: String,
    year: Option<u32>,
    original: String,
}

impl Title {
    fn from_file(source: &NameSource) -> Title {
        Title {
            title: source.file_title.title.clone(),
            year: source.file_title.year,
            original: source.file_title.title.clone(),
        }
    }
}

/// The title from where the settings say, with the reason; or why TMDB gives none (`Err`).
fn title_of(source: &NameSource, naming: &FileNaming) -> Result<(Title, String), String> {
    if naming.title_from == TitleSource::FileName {
        return Ok((
            Title::from_file(source),
            "Title and year from the file name.".to_owned(),
        ));
    }
    let what = if source.episode.is_some() {
        "series"
    } else {
        "film"
    };
    let Some(found) = &source.tmdb else {
        return Err(format!("No TMDB match for the {what}"));
    };
    if found.uncertain {
        return Err(format!("The TMDB match for the {what} is uncertain"));
    }
    let original = found.original_title.clone();
    let title = if naming.title_language == ORIGINAL_TITLE {
        original
            .clone()
            .ok_or_else(|| "TMDB's original title is not looked up yet".to_owned())?
    } else {
        local_title(found.local_title.as_ref(), &naming.title_language).ok_or_else(|| {
            format!(
                "The {} title is not looked up on TMDB yet",
                language_name(&naming.title_language)
            )
        })?
    };
    let year = found.year.or(source.file_title.year);
    let shown = match year {
        Some(y) => format!("“{title}”, {y}"),
        None => format!("“{title}”"),
    };
    let reason = if naming.title_language == ORIGINAL_TITLE {
        format!("Original title from TMDB: {shown}.")
    } else {
        format!(
            "{} title from TMDB: {shown}.",
            language_name(&naming.title_language)
        )
    };
    Ok((
        Title {
            original: original.unwrap_or_else(|| found.title.clone()),
            title,
            year,
        },
        reason,
    ))
}

fn local_title(local: Option<&LocalTitle>, language: &str) -> Option<String> {
    local
        .filter(|l| l.language == language && !l.title.trim().is_empty())
        .map(|l| l.title.clone())
}

/// "German" for `de-DE`.
fn language_name(code: &str) -> String {
    code.split('-')
        .next()
        .and_then(LanguageTag::parse)
        .map_or_else(|| code.to_owned(), |tag| tag.display_name())
}

/// A name that is valid on Windows and Linux alike (also on a network share): a colon becomes
/// " - ", the characters Windows forbids and control characters go, runs of spaces become one,
/// empty brackets "()" and "[]" go (a missing year), and so do dots and spaces at either end
/// (Windows drops them at the end; a leading dot hides a file on Linux). Shortened to
/// [`MAX_NAME_CHARS`].
pub fn clean(name: &str) -> String {
    let colons: String = name
        .split(':')
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(" - ");
    let kept: String = colons
        .chars()
        .filter_map(|c| match c {
            c if c.is_whitespace() => Some(' '),
            c if c.is_control() => None,
            '/' | '\\' | '?' | '*' | '"' | '<' | '>' | '|' => None,
            c => Some(c),
        })
        .collect();
    let mut text = spaced(&kept);
    loop {
        let before = text.len();
        for empty in ["()", "( )", "[]", "[ ]"] {
            text = text.replace(empty, "");
        }
        text = spaced(&text);
        if text.len() == before {
            break;
        }
    }
    let trimmed = text.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let short: String = trimmed.chars().take(MAX_NAME_CHARS).collect();
    short
        .trim_end_matches(|c: char| c == '.' || c.is_whitespace())
        .to_owned()
}

/// Runs of white space as one space, trimmed.
fn spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Names Windows keeps for devices, also with an extension ("CON.mkv").
fn is_reserved(stem: &str) -> bool {
    let upper = stem.to_ascii_uppercase();
    matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((upper.starts_with("COM") || upper.starts_with("LPT"))
            && upper.len() == 4
            && upper.as_bytes()[3].is_ascii_digit())
}

/// One example of the preview in Settings › File names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FileNamePreview {
    /// The example's source name, with ".mkv".
    pub source: String,
    pub name: OutputName,
}

/// The preview in Settings › File names: three examples (a film, an episode, a file without a
/// match) named by `naming`, which comes from the window unchecked. A template that is not
/// right gives why, as saving it would.
pub fn preview(naming: &FileNaming) -> Result<Vec<FileNamePreview>, AppError> {
    let naming = naming.checked()?;
    Ok(preview_sources(&naming.title_language)
        .iter()
        .map(|source| FileNamePreview {
            source: format!("{}.mkv", source.stem),
            name: output_name(source, &naming),
        })
        .collect())
}

/// The example files of the preview, with their titles in `language` as if TMDB had given them:
/// the German ones for de-DE, TMDB's English ones for the other languages (the examples have no
/// French, Spanish or Italian titles).
pub fn preview_sources(language: &str) -> Vec<NameSource> {
    let found = |kind, title: &str, original: &str, year, german: &str| TmdbMatch {
        id: 1,
        kind,
        title: title.to_owned(),
        year: Some(year),
        original_language: None,
        uncertain: false,
        original_title: Some(original.to_owned()),
        local_title: Some(LocalTitle {
            language: language.to_owned(),
            title: if language == "de-DE" { german } else { title }.to_owned(),
        }),
    };
    let film = |stem: &str, tmdb: Option<TmdbMatch>| NameSource {
        stem: stem.to_owned(),
        file_title: title::title_and_year(stem),
        episode: None,
        tmdb,
    };
    vec![
        film(
            "Mission.Impossible.Dead.Reckoning.Part.One.2023.2160p.UHD.BluRay.x265-GRP",
            Some(found(
                TmdbType::Movie,
                "Mission: Impossible - Dead Reckoning Part One",
                "Mission: Impossible - Dead Reckoning Part One",
                2023,
                "Mission: Impossible – Dead Reckoning Teil Eins",
            )),
        ),
        NameSource {
            stem: "Dark.S01E03.German.DL.1080p.WEB.h264-GRP".to_owned(),
            file_title: title::title_and_year("Dark"),
            episode: Some(EpisodeNumbers {
                season: 1,
                episode: Some(3),
                last_episode: None,
            }),
            tmdb: Some(found(TmdbType::Tv, "Dark", "Dark", 2017, "Dark")),
        },
        film("Urlaub.Sommer.2019", None),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmdb(german: Option<&str>) -> TmdbMatch {
        TmdbMatch {
            id: 7,
            kind: TmdbType::Movie,
            title: "The Boat".to_owned(),
            year: Some(1981),
            original_language: None,
            uncertain: false,
            original_title: Some("Das Boot".to_owned()),
            local_title: german.map(|t| LocalTitle {
                language: "de-DE".to_owned(),
                title: t.to_owned(),
            }),
        }
    }

    fn film(stem: &str, found: Option<TmdbMatch>) -> NameSource {
        NameSource {
            stem: stem.to_owned(),
            file_title: title::title_and_year(stem),
            episode: None,
            tmdb: found,
        }
    }

    fn episode(season: u32, number: Option<u32>, last: Option<u32>) -> NameSource {
        NameSource {
            stem: "Dark.S01E03.1080p-GRP".to_owned(),
            file_title: title::title_and_year("Dark"),
            episode: Some(EpisodeNumbers {
                season,
                episode: number,
                last_episode: last,
            }),
            tmdb: Some(TmdbMatch {
                kind: TmdbType::Tv,
                title: "Dark".to_owned(),
                year: Some(2017),
                original_title: Some("Dark".to_owned()),
                local_title: Some(LocalTitle {
                    language: "de-DE".to_owned(),
                    title: "Dark".to_owned(),
                }),
                ..tmdb(None)
            }),
        }
    }

    fn name(source: &NameSource, naming: &FileNaming) -> String {
        output_name(source, naming).stem
    }

    #[test]
    fn a_film_gets_its_german_title_and_year() {
        let out = output_name(
            &film(
                "Das.Boot.1981.German.DL.1080p-GRP",
                Some(tmdb(Some("Das Boot"))),
            ),
            &FileNaming::default(),
        );
        assert_eq!(out.stem, "Das Boot (1981)");
        assert!(out.renamed);
        assert_eq!(
            out.reasons,
            vec![
                "Template “{title} ({year})”.".to_owned(),
                "German title from TMDB: “Das Boot”, 1981.".to_owned()
            ]
        );
    }

    #[test]
    fn the_original_title_and_the_file_name_as_sources() {
        let source = film(
            "Das.Boot.1981.German.DL.1080p-GRP",
            Some(tmdb(Some("Das Boot"))),
        );
        let original = FileNaming {
            title_language: ORIGINAL_TITLE.to_owned(),
            ..FileNaming::default()
        };
        assert_eq!(name(&source, &original), "Das Boot (1981)");
        let english_original = FileNaming {
            films: "{title} - {original_title}".to_owned(),
            title_language: "de-DE".to_owned(),
            ..FileNaming::default()
        };
        assert_eq!(
            name(&film("x", Some(tmdb(Some("Das Boot")))), &english_original),
            "Das Boot - Das Boot"
        );
        let from_file = FileNaming {
            title_from: TitleSource::FileName,
            ..FileNaming::default()
        };
        assert_eq!(
            name(
                &film("The.Boat.1981.1080p-GRP", Some(tmdb(None))),
                &from_file
            ),
            "The Boat (1981)"
        );
    }

    #[test]
    fn without_a_usable_match_the_setting_decides() {
        let naming = FileNaming::default();
        // No match: title and year from the file name.
        let out = output_name(&film("Urlaub.Sommer.2019", None), &naming);
        assert_eq!(out.stem, "Urlaub Sommer (2019)");
        assert_eq!(
            out.reasons[1],
            "No TMDB match for the film: title and year from the file name."
        );
        // The German title not looked up yet: the same, with its reason.
        let out = output_name(&film("Das.Boot.1981-GRP", Some(tmdb(None))), &naming);
        assert_eq!(out.stem, "Das Boot (1981)");
        assert!(out.reasons[1].starts_with("The German title is not looked up on TMDB yet"));
        // Uncertain: never the TMDB title.
        let uncertain = TmdbMatch {
            uncertain: true,
            ..tmdb(Some("Falsch"))
        };
        assert_eq!(
            name(&film("Das.Boot.1981-GRP", Some(uncertain)), &naming),
            "Das Boot (1981)"
        );
        // Keep: the source name stays.
        let keep = FileNaming {
            without_match: WithoutMatch::Keep,
            ..naming
        };
        let out = output_name(&film("Urlaub.Sommer.2019", None), &keep);
        assert_eq!(out.stem, "Urlaub.Sommer.2019");
        assert!(!out.renamed);
    }

    #[test]
    fn rename_off_keeps_the_source_name() {
        let naming = FileNaming {
            rename: false,
            ..FileNaming::default()
        };
        let out = output_name(
            &film("Das.Boot.1981-GRP", Some(tmdb(Some("Das Boot")))),
            &naming,
        );
        assert_eq!(out.stem, "Das.Boot.1981-GRP");
        assert!(!out.renamed);
    }

    #[test]
    fn episodes_with_and_without_a_leading_zero() {
        let naming = FileNaming::default();
        assert_eq!(name(&episode(1, Some(3), None), &naming), "Dark - S01E03");
        assert_eq!(
            name(&episode(1, Some(1), Some(2)), &naming),
            "Dark - S01E01-E02"
        );
        assert_eq!(name(&episode(10, Some(12), None), &naming), "Dark - S10E12");
        assert_eq!(name(&episode(0, Some(1), None), &naming), "Dark - S00E01");
        let plain = FileNaming {
            leading_zero: false,
            episodes: "{series} ({series_year}) - S{season}E{episode}".to_owned(),
            ..FileNaming::default()
        };
        assert_eq!(
            name(&episode(1, Some(3), None), &plain),
            "Dark (2017) - S1E3"
        );
        assert_eq!(
            name(&episode(1, Some(1), Some(2)), &plain),
            "Dark (2017) - S1E1-E2"
        );
    }

    #[test]
    fn an_episode_without_a_number_keeps_its_name() {
        let out = output_name(&episode(1, None, None), &FileNaming::default());
        assert_eq!(out.stem, "Dark.S01E03.1080p-GRP");
        assert!(!out.renamed);
    }

    #[test]
    fn names_are_cleaned_for_every_system() {
        assert_eq!(
            clean("Mission: Impossible – Dead Reckoning Teil Eins (2023)"),
            "Mission - Impossible – Dead Reckoning Teil Eins (2023)"
        );
        assert_eq!(
            clean("Who? What* \"Why\" <A|B> / C\\D"),
            "Who What Why AB CD"
        );
        assert_eq!(clean("Film ()"), "Film");
        assert_eq!(clean("Film [ ] ( )"), "Film");
        assert_eq!(clean("  .Hidden.  "), "Hidden");
        assert_eq!(clean("Film\u{7}\tTab"), "Film Tab");
        assert_eq!(clean(&"x".repeat(300)).chars().count(), MAX_NAME_CHARS);
        assert!(is_reserved("con"));
        assert!(is_reserved("COM1"));
        assert!(!is_reserved("Console"));
    }

    #[test]
    fn a_film_without_a_year_loses_the_brackets() {
        let found = TmdbMatch {
            year: None,
            ..tmdb(Some("Das Boot"))
        };
        assert_eq!(
            name(&film("Das.Boot-GRP", Some(found)), &FileNaming::default()),
            "Das Boot"
        );
    }

    #[test]
    fn templates_are_checked() {
        let with = |films: &str, episodes: &str| {
            FileNaming {
                films: films.to_owned(),
                episodes: episodes.to_owned(),
                ..FileNaming::default()
            }
            .checked()
        };
        assert!(with(" {title} ({year}) ", "{series} S{season}E{episode}").is_ok());
        assert_eq!(
            with(" {title} ({year}) ", "{series}").unwrap().films,
            "{title} ({year})"
        );
        let unknown = with("{titel}", "{series}").unwrap_err().to_string();
        assert!(unknown.contains("does not know {titel}"), "{unknown}");
        let wrong = with("{title} S{season}", "{series}")
            .unwrap_err()
            .to_string();
        assert!(wrong.contains("{season} is not for films"), "{wrong}");
        let open = with("{title", "{series}").unwrap_err().to_string();
        assert!(open.contains("has no"), "{open}");
        let none = with("Film", "{series}").unwrap_err().to_string();
        assert!(none.contains("needs a placeholder"), "{none}");
        assert!(with(&"{title}".repeat(40), "{series}").is_err());
        let language = FileNaming {
            title_language: "xx-XX".to_owned(),
            ..FileNaming::default()
        };
        assert!(language.checked().is_err());
    }

    #[test]
    fn what_still_needs_a_title() {
        let naming = FileNaming::default();
        assert!(naming.needs_title(&tmdb(None)));
        assert!(!naming.needs_title(&tmdb(Some("Das Boot"))));
        let old = TmdbMatch {
            original_title: None,
            ..tmdb(Some("Das Boot"))
        };
        assert!(naming.needs_title(&old));
        let english = TmdbMatch {
            local_title: Some(LocalTitle {
                language: "en-US".to_owned(),
                title: "The Boat".to_owned(),
            }),
            ..tmdb(None)
        };
        assert!(naming.needs_title(&english));
        let uncertain = TmdbMatch {
            uncertain: true,
            ..tmdb(None)
        };
        assert!(!naming.needs_title(&uncertain));
        let original = FileNaming {
            title_language: ORIGINAL_TITLE.to_owned(),
            ..FileNaming::default()
        };
        assert!(!original.needs_title(&tmdb(None)));
        assert_eq!(original.tmdb_language(), None);
        let off = FileNaming {
            rename: false,
            ..FileNaming::default()
        };
        assert!(!off.needs_title(&tmdb(None)));
    }

    #[test]
    fn the_preview_shows_each_kind_of_file() {
        let names = |naming: &FileNaming| -> Vec<String> {
            preview(naming)
                .unwrap()
                .into_iter()
                .map(|p| p.name.stem)
                .collect()
        };
        assert_eq!(
            names(&FileNaming::default()),
            vec![
                "Mission - Impossible – Dead Reckoning Teil Eins (2023)",
                "Dark - S01E03",
                "Urlaub Sommer (2019)",
            ]
        );
        let english = FileNaming {
            title_language: "en-US".to_owned(),
            leading_zero: false,
            ..FileNaming::default()
        };
        assert_eq!(
            names(&english),
            vec![
                "Mission - Impossible - Dead Reckoning Part One (2023)",
                "Dark - S1E3",
                "Urlaub Sommer (2019)",
            ]
        );
        let wrong = FileNaming {
            films: "{nope}".to_owned(),
            ..FileNaming::default()
        };
        assert!(preview(&wrong).is_err());
        assert_eq!(
            preview(&FileNaming::default()).unwrap()[1].source,
            "Dark.S01E03.German.DL.1080p.WEB.h264-GRP.mkv"
        );
    }
}
