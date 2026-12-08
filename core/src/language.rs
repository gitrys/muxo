//! Track languages in one form for comparing (D22).
//!
//! mkvmerge reports a legacy ISO 639-2 code (`ger`, `chi`) and, for newer files, an IETF BCP 47
//! tag (`de-CH`, `zh-Hant`, `yue`). The tag keeps region and script and knows languages the legacy
//! code cannot tell apart (Cantonese is `chi` there), so it is preferred; the legacy code is the
//! fallback (tests/fixtures/README.md).

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::mkvmerge::Track;

/// A language tag in canonical form: the primary language as ISO 639-1 where one exists (`de`,
/// `zh`), else as ISO 639-3 (`yue`), in lower case; a script in title case (`Hant`), a region in
/// upper case (`BR`, `419`); other subtags in lower case.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[serde(transparent)]
pub struct LanguageTag(String);

impl LanguageTag {
    /// Parses `ger`, `deu`, `de`, `de-ch`, `pt_BR` and the like. `None` for an empty tag and for
    /// `und` (undetermined), which names no language.
    pub fn parse(tag: &str) -> Option<LanguageTag> {
        let mut subtags = tag.trim().split(['-', '_']).filter(|s| !s.is_empty());
        let primary = canonical_primary(subtags.next()?)?;
        let mut canonical = primary;
        for subtag in subtags {
            canonical.push('-');
            canonical.push_str(&canonical_subtag(subtag));
        }
        Some(LanguageTag(canonical))
    }

    /// Parses a language typed by the user, more strictly than [`LanguageTag::parse`]: a primary
    /// language of 2 or 3 letters, further subtags of 1 to 8 letters or digits (`en`, `ger`,
    /// `pt-BR`, `zh-Hant`, `es-419`). Words such as "German" and `und` are refused.
    pub fn from_input(input: &str) -> Result<LanguageTag, AppError> {
        let input = input.trim();
        let refused = || {
            AppError::InvalidInput(format!(
                "\"{input}\" is not a language code. Use a code such as en, de, ja or pt-BR."
            ))
        };
        let mut subtags = input.split(['-', '_']);
        let primary = subtags.next().unwrap_or_default();
        let primary_ok =
            (2..=3).contains(&primary.len()) && primary.chars().all(|c| c.is_ascii_alphabetic());
        let rest_ok = subtags
            .all(|s| (1..=8).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric()));
        if !primary_ok || !rest_ok {
            return Err(refused());
        }
        LanguageTag::parse(input).ok_or_else(refused)
    }

    /// A tag written in canonical form already (built-in defaults); `parse` for anything else.
    pub(crate) fn canonical(tag: &'static str) -> LanguageTag {
        LanguageTag(tag.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The English name for track names (D24): "German", with region or script in brackets
    /// ("Portuguese (BR)", "Chinese (Hant)"); the code itself for a language ISO 639 does not
    /// know.
    pub fn display_name(&self) -> String {
        self.display_name_with(true)
    }

    /// [`LanguageTag::display_name`], without the region when `region` is false (D179): "English"
    /// for `en-US`; a script stays ("Chinese (Hant)" for `zh-Hant-TW`).
    pub fn display_name_with(&self, region: bool) -> String {
        if !region && self.region().is_some() {
            return self.without_region().display_name_with(true);
        }
        let primary = self.primary();
        let base = match primary {
            // Shorter than the ISO names "Modern Greek", "Yue Chinese", "Mandarin Chinese".
            "el" => "Greek".to_owned(),
            "yue" => "Cantonese".to_owned(),
            "cmn" => "Mandarin".to_owned(),
            _ => match primary.len() {
                2 => isolang::Language::from_639_1(primary),
                3 => isolang::Language::from_639_3(primary),
                _ => None,
            }
            .map_or_else(|| primary.to_owned(), |l| l.to_name().to_owned()),
        };
        let rest: Vec<&str> = self.0.split('-').skip(1).collect();
        if rest.is_empty() {
            base
        } else {
            format!("{base} ({})", rest.join("-"))
        }
    }

    /// The primary language (`pt` for `pt-BR`).
    pub fn primary(&self) -> &str {
        self.0.split('-').next().unwrap_or(&self.0)
    }

    /// The region (D179): `US` in `en-US`, `419` in `es-419`, `TW` in `zh-Hant-TW`; a subtag of
    /// two letters or three digits after the primary language and before any singleton (`x-…`).
    /// `None` for `en`, `zh-Hant`.
    pub fn region(&self) -> Option<&str> {
        self.region_index().and_then(|i| self.0.split('-').nth(i))
    }

    /// The tag without its region (D179): `en` for `en-US`, `zh-Hant` for `zh-Hant-TW`; the tag
    /// itself when it has none.
    pub fn without_region(&self) -> LanguageTag {
        match self.region_index() {
            Some(index) => LanguageTag(
                self.0
                    .split('-')
                    .enumerate()
                    .filter(|(i, _)| *i != index)
                    .map(|(_, s)| s)
                    .collect::<Vec<_>>()
                    .join("-"),
            ),
            None => self.clone(),
        }
    }

    fn region_index(&self) -> Option<usize> {
        for (i, subtag) in self.0.split('-').enumerate().skip(1) {
            if subtag.len() == 1 {
                return None;
            }
            let letters = subtag.len() == 2 && subtag.chars().all(|c| c.is_ascii_alphabetic());
            let digits = subtag.len() == 3 && subtag.chars().all(|c| c.is_ascii_digit());
            if letters || digits {
                return Some(i);
            }
        }
        None
    }

    /// True if a rule naming `self` applies to a track in `other`: `other` is `self` or a more
    /// specific form of it. `de` covers `de-CH`; `pt-BR` does not cover `pt` or `pt-PT`.
    pub fn covers(&self, other: &LanguageTag) -> bool {
        other.0 == self.0
            || other
                .0
                .strip_prefix(&self.0)
                .is_some_and(|rest| rest.starts_with('-'))
    }
}

/// Codes that count as one language (D158): a track whose file gives one of `codes`, or a more
/// specific form of it (`nb-NO`), gets `language` with the rest of its tag (`no-NO`). For the
/// Norwegian written forms (`nb`, `nn` as `no`) and retired codes (`iw` as `he`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LanguageMapping {
    pub language: LanguageTag,
    pub codes: Vec<LanguageTag>,
}

/// What [`LanguageTag::mapped`] found: the language a tag counts as, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mapped<'m> {
    /// The row's language with the rest of the tag (`no-NO` for `nb-NO`).
    pub tag: LanguageTag,
    /// The code of the row that covers the tag (`nb`).
    pub code: &'m LanguageTag,
    /// The row's language (`no`).
    pub language: &'m LanguageTag,
}

impl LanguageTag {
    /// The language `self` counts as by the first row of `mappings` with a code that covers it;
    /// `None` when none does.
    pub fn mapped<'m>(&self, mappings: &'m [LanguageMapping]) -> Option<Mapped<'m>> {
        mappings.iter().find_map(|m| {
            let code = m.codes.iter().find(|c| c.covers(self))?;
            let rest = self.0.strip_prefix(code.as_str()).unwrap_or_default();
            Some(Mapped {
                tag: LanguageTag(format!("{}{rest}", m.language.as_str())),
                code,
                language: &m.language,
            })
        })
    }
}

impl std::fmt::Display for LanguageTag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The language of a track: its IETF tag, else its legacy code; `None` when it has neither or
/// only `und`.
pub fn of_track(track: &Track) -> Option<LanguageTag> {
    track
        .language_ietf
        .as_deref()
        .and_then(LanguageTag::parse)
        .or_else(|| track.language.as_deref().and_then(LanguageTag::parse))
}

fn canonical_primary(code: &str) -> Option<String> {
    let code = code.to_ascii_lowercase();
    if code == "und" {
        return None;
    }
    let code = bibliographic_to_terminology(&code).unwrap_or(&code);
    let two_letter = match code.len() {
        3 => isolang::Language::from_639_3(code).and_then(|l| l.to_639_1()),
        _ => None,
    };
    Some(two_letter.unwrap_or(code).to_owned())
}

fn canonical_subtag(subtag: &str) -> String {
    match subtag.len() {
        // Script (`Hant`).
        4 if subtag.chars().all(|c| c.is_ascii_alphabetic()) => {
            let mut chars = subtag.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_ascii_uppercase().to_string() + &chars.as_str().to_ascii_lowercase()
            })
        }
        // Region (`BR`, `419`).
        2 | 3 if subtag.chars().all(|c| c.is_ascii_alphanumeric()) => subtag.to_ascii_uppercase(),
        _ => subtag.to_ascii_lowercase(),
    }
}

/// The 20 ISO 639-2/B codes that differ from ISO 639-3 (Matroska stores `ger`, not `deu`).
fn bibliographic_to_terminology(code: &str) -> Option<&'static str> {
    Some(match code {
        "alb" => "sqi",
        "arm" => "hye",
        "baq" => "eus",
        "bur" => "mya",
        "chi" => "zho",
        "cze" => "ces",
        "dut" => "nld",
        "fre" => "fra",
        "geo" => "kat",
        "ger" => "deu",
        "gre" => "ell",
        "ice" => "isl",
        "mac" => "mkd",
        "mao" => "mri",
        "may" => "msa",
        "per" => "fas",
        "rum" => "ron",
        "slo" => "slk",
        "tib" => "bod",
        "wel" => "cym",
        _ => return None,
    })
}

/// A language with its English name, for choosing one in the window (D48).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct LanguageName {
    pub code: String,
    pub name: String,
}

/// Every language with a two-letter code (ISO 639-1), by name: what "Other language" offers.
pub fn all_languages() -> Vec<LanguageName> {
    let letters = || b'a'..=b'z';
    let mut languages: Vec<LanguageName> = letters()
        .flat_map(|first| letters().map(move |second| [first, second]))
        .filter_map(|code| {
            let code = std::str::from_utf8(&code).ok()?.to_owned();
            isolang::Language::from_639_1(&code)?;
            let name = LanguageTag(code.clone()).display_name();
            Some(LanguageName { code, name })
        })
        .collect();
    languages.sort_by(|a, b| a.name.cmp(&b.name));
    languages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_two_letter_language_has_its_name() {
        let all = all_languages();
        assert!(all.len() > 150, "{}", all.len());
        let name = |code: &str| all.iter().find(|l| l.code == code).map(|l| l.name.as_str());
        assert_eq!(name("en"), Some("English"));
        assert_eq!(name("de"), Some("German"));
        assert_eq!(name("el"), Some("Greek"));
        assert!(
            all.windows(2).all(|w| w[0].name <= w[1].name),
            "sorted by name"
        );
    }

    fn tag(s: &str) -> LanguageTag {
        LanguageTag::parse(s).unwrap_or_else(|| panic!("{s} should parse"))
    }

    #[test]
    fn legacy_codes_and_tags_become_one_form() {
        for s in ["ger", "deu", "de", "DE"] {
            assert_eq!(tag(s).as_str(), "de", "{s}");
        }
        assert_eq!(tag("chi").as_str(), "zh");
        assert_eq!(tag("fre").as_str(), "fr");
        assert_eq!(tag("dut").as_str(), "nl");
        assert_eq!(tag("eng").as_str(), "en");
        // No ISO 639-1 code: the 639-3 code stays.
        assert_eq!(tag("yue").as_str(), "yue");
        assert_eq!(tag("de-ch").as_str(), "de-CH");
        assert_eq!(tag("pt_br").as_str(), "pt-BR");
        assert_eq!(tag("zh-hant").as_str(), "zh-Hant");
        assert_eq!(tag("es-419").as_str(), "es-419");
        assert_eq!(tag("zh-Hant-TW").as_str(), "zh-Hant-TW");
    }

    #[test]
    fn undetermined_and_empty_name_no_language() {
        assert_eq!(LanguageTag::parse("und"), None);
        assert_eq!(LanguageTag::parse(""), None);
        assert_eq!(LanguageTag::parse(" - "), None);
    }

    #[test]
    fn unknown_codes_are_kept() {
        assert_eq!(tag("qaa").as_str(), "qaa");
        assert_eq!(tag("xx").as_str(), "xx");
    }

    #[test]
    fn a_rule_covers_more_specific_tags_only() {
        assert!(tag("de").covers(&tag("de")));
        assert!(tag("de").covers(&tag("de-CH")));
        assert!(tag("zh").covers(&tag("zh-Hant")));
        assert!(tag("pt-BR").covers(&tag("pt-BR")));
        assert!(!tag("pt-BR").covers(&tag("pt")));
        assert!(!tag("pt-BR").covers(&tag("pt-PT")));
        assert!(!tag("zh").covers(&tag("yue")));
        // A prefix of the text is not a prefix of the tag.
        assert!(!tag("de").covers(&tag("del")));
    }

    #[test]
    fn typed_codes_are_checked() {
        let ok = |s: &str| LanguageTag::from_input(s).map(|t| t.as_str().to_owned());
        assert_eq!(ok(" EN ").ok().as_deref(), Some("en"));
        assert_eq!(ok("ger").ok().as_deref(), Some("de"));
        assert_eq!(ok("pt-br").ok().as_deref(), Some("pt-BR"));
        assert_eq!(ok("zh_Hant").ok().as_deref(), Some("zh-Hant"));
        assert_eq!(ok("es-419").ok().as_deref(), Some("es-419"));
        for refused in [
            "",
            "und",
            "German",
            "d",
            "de-",
            "de--CH",
            "e1",
            "de-toolongsubtag",
        ] {
            assert!(
                matches!(
                    LanguageTag::from_input(refused),
                    Err(AppError::InvalidInput(_))
                ),
                "{refused:?} should be refused"
            );
        }
    }

    #[test]
    fn english_names_for_track_names() {
        assert_eq!(tag("ger").display_name(), "German");
        assert_eq!(tag("en").display_name(), "English");
        assert_eq!(tag("pt-BR").display_name(), "Portuguese (BR)");
        assert_eq!(tag("zh-Hant").display_name(), "Chinese (Hant)");
        assert_eq!(tag("es-419").display_name(), "Spanish (419)");
        assert_eq!(tag("yue").display_name(), "Cantonese");
        assert_eq!(tag("el").display_name(), "Greek");
        assert_eq!(tag("qaa").display_name(), "qaa");
    }

    #[test]
    fn a_mapping_gives_its_language_with_the_rest_of_the_tag() {
        let mappings = [
            LanguageMapping {
                language: tag("he"),
                codes: vec![tag("iw")],
            },
            LanguageMapping {
                language: tag("no"),
                codes: vec![tag("nb"), tag("nn")],
            },
        ];
        let found = tag("nob").mapped(&mappings).unwrap();
        assert_eq!(
            (
                found.tag.as_str(),
                found.code.as_str(),
                found.language.as_str()
            ),
            ("no", "nb", "no")
        );
        assert_eq!(
            tag("nb-NO").mapped(&mappings).unwrap().tag.as_str(),
            "no-NO"
        );
        let nn = tag("nn").mapped(&mappings).unwrap();
        assert_eq!((nn.tag.as_str(), nn.code.as_str()), ("no", "nn"));
        assert_eq!(tag("iw").mapped(&mappings).unwrap().tag.as_str(), "he");
        assert!(tag("no").mapped(&mappings).is_none());
        // `nb` does not cover a language that only starts with the same letters.
        assert!(tag("nbx").mapped(&mappings).is_none());
        assert!(tag("nb").mapped(&[]).is_none());
    }

    #[test]
    fn names_without_the_region_keep_the_script() {
        let short = |s: &str| tag(s).display_name_with(false);
        assert_eq!(short("en-US"), "English");
        assert_eq!(short("es-419"), "Spanish");
        assert_eq!(short("de-CH"), "German");
        assert_eq!(short("zh-Hant"), "Chinese (Hant)");
        assert_eq!(short("zh-Hant-TW"), "Chinese (Hant)");
        assert_eq!(short("en"), "English");
        assert_eq!(
            tag("zh-Hant-TW").display_name_with(true),
            "Chinese (Hant-TW)"
        );
    }

    #[test]
    fn region_is_two_letters_or_three_digits_before_a_singleton() {
        let region = |s: &str| tag(s).region().map(str::to_owned);
        assert_eq!(region("en-US").as_deref(), Some("US"));
        assert_eq!(region("es-419").as_deref(), Some("419"));
        assert_eq!(region("zh-Hant-TW").as_deref(), Some("TW"));
        assert_eq!(region("zh-Hant"), None);
        assert_eq!(region("en"), None);
        assert_eq!(region("en-x-ab"), None);
        assert_eq!(tag("en-US").without_region().as_str(), "en");
        assert_eq!(tag("zh-Hant-TW").without_region().as_str(), "zh-Hant");
        assert_eq!(tag("zh-Hant").without_region().as_str(), "zh-Hant");
    }

    #[test]
    fn primary_language() {
        assert_eq!(tag("pt-BR").primary(), "pt");
        assert_eq!(tag("de").primary(), "de");
    }
}
