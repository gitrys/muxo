//! The rules for track proposals (D12, D22): language profiles chosen by the original language,
//! keywords for the kind of a subtitle, and the forced-by-cues rule.
//!
//! The defaults below are the user's configuration of the old app (three columns English / German
//! / other, now three profiles); the rule editor changes them, the library stores them (D26).

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::language::LanguageTag;

/// What a profile slot names as language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum LanguageRef {
    Code(LanguageTag),
    /// The original language of the file; matches nothing while it is unknown.
    Original,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SubtitleKind {
    Forced,
    Full,
    Sdh,
    Commentary,
}

impl SubtitleKind {
    pub fn label(self) -> &'static str {
        match self {
            SubtitleKind::Forced => "Forced",
            SubtitleKind::Full => "Full",
            SubtitleKind::Sdh => "SDH",
            SubtitleKind::Commentary => "Commentary",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AudioSlot {
    pub language: LanguageRef,
    /// The first kept audio track on such a slot becomes the default track.
    pub default: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleSlot {
    pub language: LanguageRef,
    pub kind: SubtitleKind,
    /// The first kept subtitle track on such a slot becomes the default track.
    pub default: bool,
}

/// Which tracks to keep, in which order, for files of certain original languages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub name: String,
    /// Which default profile this is (`english`, `german`, `other`), so it can be reset to its
    /// default alone, also after a rename; `None` for profiles the user added.
    #[serde(default)]
    pub preset: Option<String>,
    /// Original languages the profile applies to; empty means "all others" (the fallback, also
    /// used while the original language is unknown).
    pub original_languages: Vec<LanguageTag>,
    /// In the order the tracks are proposed.
    pub audio: Vec<AudioSlot>,
    pub subtitles: Vec<SubtitleSlot>,
}

/// Words in a track title that hint at its kind; matched as whole words, ignoring case.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Keywords {
    pub forced: Vec<String>,
    pub sdh: Vec<String>,
    pub commentary: Vec<String>,
}

/// A subtitle with far fewer entries than the longest one it is compared with is likely forced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForcedByCues {
    /// At most this share of the longest subtitle's entries, in percent.
    pub max_percent: u32,
    /// The longest subtitle needs at least this many entries, so short clips prove nothing.
    pub min_reference: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
// Missing fields take the defaults, so rules stored before a field existed still load.
#[serde(rename_all = "camelCase", default)]
pub struct RuleSet {
    /// The first profile whose languages include the original language applies; otherwise the
    /// first one without languages.
    pub profiles: Vec<Profile>,
    /// Remove audio and subtitle tracks that match no slot of the profile.
    pub remove_unlisted: bool,
    pub keywords: Keywords,
    pub forced_by_cues: ForcedByCues,
    pub naming: Naming,
    /// Languages for audio and subtitle tracks without one, from words in the title (D25); the
    /// first rule whose keyword the title holds (as a whole word) applies. Empty: off.
    pub language_corrections: Vec<LanguageCorrection>,
    pub subtitle_duplicates: SubtitleDuplicates,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LanguageCorrection {
    pub keywords: Vec<String>,
    pub language: LanguageTag,
}

/// Subtitles the rules remove besides those no slot takes (D25).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleDuplicates {
    /// Words in a title that mark subtitles made for a dub.
    pub dub_keywords: Vec<String>,
    /// Format names, best first: of kept subtitles with the same name and language only the best
    /// format stays (the first in file order when none is ranked).
    pub format_priority: Vec<String>,
    /// mkvmerge's codec name → format name; other codecs keep mkvmerge's name.
    pub formats: Vec<(String, String)>,
}

impl SubtitleDuplicates {
    pub fn format_name(&self, codec: &str) -> String {
        self.formats
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(codec))
            .map_or_else(|| codec.to_owned(), |(_, format)| format.clone())
    }

    /// The format's place in the priority (0 is best); `None` when it is not listed.
    pub fn rank(&self, codec: &str) -> Option<usize> {
        let format = self.format_name(codec);
        self.format_priority
            .iter()
            .position(|f| f.eq_ignore_ascii_case(&format))
    }
}

/// How a video track is named (D24).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum VideoNaming {
    /// The file name without its extension.
    FileName,
    /// A template with `{language}`.
    Template(String),
    /// The name in the file stays.
    Keep,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleTemplates {
    pub forced: String,
    pub full: String,
    pub sdh: String,
    pub commentary: String,
}

impl SubtitleTemplates {
    pub fn for_kind(&self, kind: SubtitleKind) -> &str {
        match kind {
            SubtitleKind::Forced => &self.forced,
            SubtitleKind::Full => &self.full,
            SubtitleKind::Sdh => &self.sdh,
            SubtitleKind::Commentary => &self.commentary,
        }
    }
}

/// Track names the rules propose (D24). Templates take `{language}` (English name), and for audio
/// also `{type}` (SDH, Commentary from the flags), `{codec}` and `{channels}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Naming {
    pub video: VideoNaming,
    pub audio: String,
    pub subtitles: SubtitleTemplates,
    /// Channel count → label ("6" → "5.1"); other counts show as "N ch".
    pub channels: Vec<(u32, String)>,
    /// mkvmerge's codec name → label ("AC-3" → "AC3"); other codecs keep mkvmerge's name.
    pub codecs: Vec<(String, String)>,
}

impl Naming {
    pub fn channels_label(&self, count: u32) -> String {
        self.channels
            .iter()
            .find(|(n, _)| *n == count)
            .map_or_else(|| format!("{count} ch"), |(_, label)| label.clone())
    }

    pub fn codec_label(&self, codec: &str) -> String {
        self.codecs
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(codec))
            .map_or_else(|| codec.to_owned(), |(_, label)| label.clone())
    }
}

impl RuleSet {
    /// The rules as the editor sends them or the database holds them, checked: profile names
    /// trimmed, not empty and unique; every language a code `LanguageTag::from_input` accepts, in
    /// canonical form (`ger` becomes `de`). Read JSON bypasses that form, hence the check. A
    /// profile's `preset` must name a default profile, each at most once.
    pub fn checked(mut self) -> Result<RuleSet, AppError> {
        let known: Vec<String> = RuleSet::default()
            .profiles
            .into_iter()
            .filter_map(|p| p.preset)
            .collect();
        let mut presets: Vec<&str> = Vec::new();
        for profile in &self.profiles {
            let Some(preset) = profile.preset.as_deref() else {
                continue;
            };
            if !known.iter().any(|k| k == preset) || presets.contains(&preset) {
                return Err(AppError::InvalidInput(format!(
                    "Profile \"{}\" claims to be the default profile \"{preset}\", which is \
                     unknown or claimed twice.",
                    profile.name.trim()
                )));
            }
            presets.push(preset);
        }
        let mut names: Vec<String> = Vec::new();
        for profile in &mut self.profiles {
            profile.name = profile.name.trim().to_owned();
            if profile.name.is_empty() {
                return Err(AppError::InvalidInput(
                    "Every profile needs a name.".to_owned(),
                ));
            }
            let lower = profile.name.to_lowercase();
            if names.contains(&lower) {
                return Err(AppError::InvalidInput(format!(
                    "There are two profiles named \"{}\". Give each profile its own name.",
                    profile.name
                )));
            }
            names.push(lower);
            let in_profile = |e: AppError| match e {
                AppError::InvalidInput(message) => {
                    AppError::InvalidInput(format!("Profile \"{}\": {message}", profile.name))
                }
                other => other,
            };
            let mut languages: Vec<LanguageTag> = Vec::new();
            for tag in &profile.original_languages {
                let tag = LanguageTag::from_input(tag.as_str()).map_err(in_profile)?;
                if !languages.contains(&tag) {
                    languages.push(tag);
                }
            }
            profile.original_languages = languages;
            let slots = profile
                .audio
                .iter_mut()
                .map(|s| &mut s.language)
                .chain(profile.subtitles.iter_mut().map(|s| &mut s.language));
            for language in slots {
                if let LanguageRef::Code(tag) = language {
                    *tag = LanguageTag::from_input(tag.as_str()).map_err(in_profile)?;
                }
            }
        }
        for (i, correction) in self.language_corrections.iter_mut().enumerate() {
            let what = format!("Language correction {}", i + 1);
            correction.language = LanguageTag::from_input(correction.language.as_str())
                .map_err(|e| prefixed(e, &what))?;
            correction.keywords = checked_words(std::mem::take(&mut correction.keywords), &what)?;
            if correction.keywords.is_empty() {
                return Err(AppError::InvalidInput(format!(
                    "{what} ({}) has no keyword, so it matches nothing. Add a keyword or remove \
                     the rule.",
                    correction.language
                )));
            }
        }

        let keywords = &mut self.keywords;
        keywords.forced = checked_words(std::mem::take(&mut keywords.forced), "Forced keywords")?;
        keywords.sdh = checked_words(std::mem::take(&mut keywords.sdh), "SDH keywords")?;
        keywords.commentary = checked_words(
            std::mem::take(&mut keywords.commentary),
            "Commentary keywords",
        )?;

        if self.forced_by_cues.max_percent > 100 {
            return Err(AppError::InvalidInput(format!(
                "Forced by cue count: the share must be between 0 and 100 %, not {} %.",
                self.forced_by_cues.max_percent
            )));
        }

        let duplicates = &mut self.subtitle_duplicates;
        duplicates.dub_keywords =
            checked_words(std::mem::take(&mut duplicates.dub_keywords), "Dub keywords")?;
        duplicates.format_priority = checked_words(
            std::mem::take(&mut duplicates.format_priority),
            "Format priority",
        )?;
        let mut codecs: Vec<String> = Vec::new();
        for (i, (codec, format)) in duplicates.formats.iter_mut().enumerate() {
            *codec = codec.trim().to_owned();
            *format = format.trim().to_owned();
            if codec.is_empty() || format.is_empty() {
                return Err(AppError::InvalidInput(format!(
                    "Format names, row {}: give both the codec as mkvmerge reports it and the \
                     format name.",
                    i + 1
                )));
            }
            // `format_name` takes the first row for a codec; a second one would never apply.
            let lower = codec.to_lowercase();
            if codecs.contains(&lower) {
                return Err(AppError::InvalidInput(format!(
                    "Format names: the codec \"{codec}\" is listed twice. Keep one row for it."
                )));
            }
            codecs.push(lower);
        }
        Ok(self)
    }
}

/// A list of words from the editor: trimmed, duplicates (ignoring case) dropped, the first kept.
/// An empty word is refused, since it would match nothing.
fn checked_words(words: Vec<String>, what: &str) -> Result<Vec<String>, AppError> {
    let mut checked: Vec<String> = Vec::new();
    for word in words {
        let word = word.trim().to_owned();
        if word.is_empty() {
            return Err(AppError::InvalidInput(format!(
                "{what}: an empty entry matches nothing. Remove it."
            )));
        }
        if !checked
            .iter()
            .any(|w| w.to_lowercase() == word.to_lowercase())
        {
            checked.push(word);
        }
    }
    Ok(checked)
}

/// Puts `what` in front of the message of an `InvalidInput` error.
fn prefixed(error: AppError, what: &str) -> AppError {
    match error {
        AppError::InvalidInput(message) => AppError::InvalidInput(format!("{what}: {message}")),
        other => other,
    }
}

impl Default for RuleSet {
    fn default() -> Self {
        let en = code("en");
        let de = code("de");
        RuleSet {
            profiles: vec![
                Profile {
                    name: "English original".to_owned(),
                    preset: Some("english".to_owned()),
                    original_languages: vec![tag("en")],
                    audio: vec![audio(en.clone(), true), audio(de.clone(), false)],
                    subtitles: vec![
                        subtitle(en.clone(), SubtitleKind::Forced, true),
                        subtitle(de.clone(), SubtitleKind::Forced, false),
                        subtitle(de.clone(), SubtitleKind::Full, false),
                        subtitle(en.clone(), SubtitleKind::Sdh, false),
                        subtitle(de.clone(), SubtitleKind::Sdh, false),
                        subtitle(en.clone(), SubtitleKind::Commentary, false),
                        subtitle(en.clone(), SubtitleKind::Full, false),
                    ],
                },
                Profile {
                    name: "German original".to_owned(),
                    preset: Some("german".to_owned()),
                    original_languages: vec![tag("de")],
                    audio: vec![audio(de.clone(), true)],
                    subtitles: vec![
                        subtitle(de.clone(), SubtitleKind::Forced, true),
                        subtitle(de.clone(), SubtitleKind::Full, false),
                        subtitle(de.clone(), SubtitleKind::Sdh, false),
                        subtitle(de.clone(), SubtitleKind::Commentary, false),
                    ],
                },
                Profile {
                    name: "Other original".to_owned(),
                    preset: Some("other".to_owned()),
                    original_languages: Vec::new(),
                    audio: vec![audio(LanguageRef::Original, true), audio(de.clone(), false)],
                    subtitles: vec![
                        subtitle(de.clone(), SubtitleKind::Full, true),
                        subtitle(en.clone(), SubtitleKind::Full, false),
                        subtitle(de.clone(), SubtitleKind::Sdh, false),
                        subtitle(en.clone(), SubtitleKind::Sdh, false),
                        subtitle(de, SubtitleKind::Commentary, false),
                        subtitle(en, SubtitleKind::Commentary, false),
                    ],
                },
            ],
            remove_unlisted: true,
            keywords: Keywords {
                forced: words(&["forced", "forced subtitles"]),
                sdh: words(&[
                    "sdh",
                    "hearing impaired",
                    "captions",
                    "cc",
                    "subtitles for the deaf",
                ]),
                commentary: words(&[
                    "commentary",
                    "comment",
                    "director",
                    "audio description",
                    "descr",
                    "narration",
                ]),
            },
            forced_by_cues: ForcedByCues {
                max_percent: 20,
                min_reference: 100,
            },
            // The user's naming in the old app: file name as video title, templates for audio
            // and subtitles, the old app's channel and format names; `{type}` as the old app
            // inserted it with "rename from flag".
            naming: Naming {
                video: VideoNaming::FileName,
                audio: "{language} {type} {codec} {channels}".to_owned(),
                subtitles: SubtitleTemplates {
                    forced: "Forced {language}".to_owned(),
                    full: "Full {language}".to_owned(),
                    sdh: "SDH {language}".to_owned(),
                    commentary: "Commentary {language}".to_owned(),
                },
                channels: [
                    (1, "1.0"),
                    (2, "2.0"),
                    (3, "2.1"),
                    (4, "4.0"),
                    (5, "5.0"),
                    (6, "5.1"),
                    (7, "6.1"),
                    (8, "7.1"),
                    (12, "7.1.4"),
                ]
                .into_iter()
                .map(|(n, label)| (n, label.to_owned()))
                .collect(),
                codecs: [
                    ("AC-3", "AC3"),
                    ("E-AC-3", "EAC3"),
                    ("E-AC-3 Atmos", "EAC3 Atmos"),
                    ("TrueHD Atmos", "TrueHD Atmos"),
                    ("DTS-HD Master Audio", "DTS-HD MA"),
                    ("DTS-HD High Resolution Audio", "DTS-HD HRA"),
                    ("DTS-HD Master Audio / DTS:X", "DTS-HD MA + DTS:X"),
                    ("MP3", "MP3"),
                    ("MP2", "MP2"),
                ]
                .into_iter()
                .map(|(codec, label)| (codec.to_owned(), label.to_owned()))
                .collect(),
            },
            // The user's language correction and duplicate handling in the old app.
            language_corrections: [
                ("en", &["english", "eng"][..]),
                ("de", &["german", "deutsch", "ger", "deu"]),
                ("fr", &["french", "francais", "français", "fre", "fra"]),
                ("es", &["spanish", "espanol", "español", "spa"]),
                ("it", &["italian", "italiano", "ita"]),
                ("ja", &["japanese", "jpn"]),
            ]
            .into_iter()
            .map(|(language, keywords)| LanguageCorrection {
                keywords: words(keywords),
                language: tag(language),
            })
            .collect(),
            subtitle_duplicates: SubtitleDuplicates {
                dub_keywords: words(&["(dub)", "dubbed", "dubtitle"]),
                format_priority: words(&["SRT", "ASS", "PGS", "VobSub", "SSA"]),
                // mkvmerge reports ASS and SSA both as "SubStationAlpha"; both count as ASS.
                formats: [
                    ("SubRip/SRT", "SRT"),
                    ("SubStationAlpha", "ASS"),
                    ("HDMV PGS", "PGS"),
                    ("VobSub", "VobSub"),
                ]
                .into_iter()
                .map(|(codec, format)| (codec.to_owned(), format.to_owned()))
                .collect(),
            },
        }
    }
}

/// The defaults name tags already in canonical form (a test checks that).
fn tag(code: &'static str) -> LanguageTag {
    LanguageTag::canonical(code)
}

fn code(code: &'static str) -> LanguageRef {
    LanguageRef::Code(tag(code))
}

fn audio(language: LanguageRef, default: bool) -> AudioSlot {
    AudioSlot { language, default }
}

fn subtitle(language: LanguageRef, kind: SubtitleKind, default: bool) -> SubtitleSlot {
    SubtitleSlot {
        language,
        kind,
        default,
    }
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_owned()).collect()
}

/// True if `keyword` appears in `text` as a whole word (not next to a letter or digit), ignoring
/// case: "cc" matches "English CC" but not "Soccer".
pub fn contains_word(text: &str, keyword: &str) -> bool {
    let text = text.to_lowercase();
    let keyword = keyword.trim().to_lowercase();
    if keyword.is_empty() {
        return false;
    }
    let is_word_char = |c: char| c.is_alphanumeric();
    text.match_indices(&keyword).any(|(start, found)| {
        let before = text[..start].chars().next_back();
        let after = text[start + found.len()..].chars().next();
        !before.is_some_and(is_word_char) && !after.is_some_and(is_word_char)
    })
}

/// The first keyword of `keywords` in `text`, for the reason shown to the user.
pub fn find_keyword<'k>(text: &str, keywords: &'k [String]) -> Option<&'k str> {
    keywords
        .iter()
        .map(String::as_str)
        .find(|k| contains_word(text, k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_have_a_fallback_profile_last() {
        let rules = RuleSet::default();
        let names: Vec<_> = rules.profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            ["English original", "German original", "Other original"]
        );
        assert!(rules.profiles[2].original_languages.is_empty());
        assert_eq!(rules.profiles[0].original_languages[0].as_str(), "en");
    }

    #[test]
    fn the_defaults_name_canonical_tags() {
        let rules = RuleSet::default();
        let mut tags: Vec<&LanguageTag> = Vec::new();
        for profile in &rules.profiles {
            tags.extend(&profile.original_languages);
            let slots = profile
                .audio
                .iter()
                .map(|s| &s.language)
                .chain(profile.subtitles.iter().map(|s| &s.language));
            tags.extend(slots.filter_map(|l| match l {
                LanguageRef::Code(tag) => Some(tag),
                LanguageRef::Original => None,
            }));
        }
        tags.extend(rules.language_corrections.iter().map(|c| &c.language));
        assert!(!tags.is_empty());
        for tag in tags {
            assert_eq!(LanguageTag::parse(tag.as_str()).as_ref(), Some(tag));
        }
    }

    #[test]
    fn keywords_match_whole_words_only() {
        assert!(contains_word("English CC", "cc"));
        assert!(contains_word("English (SDH)", "sdh"));
        assert!(contains_word("Director's Commentary", "director"));
        assert!(contains_word("FORCED", "forced"));
        assert!(contains_word(
            "English Forced Subtitles",
            "forced subtitles"
        ));
        assert!(!contains_word("Soccer", "cc"));
        assert!(!contains_word("Accented", "cc"));
        assert!(!contains_word("Description", "descr"));
        assert!(!contains_word("anything", " "));
    }

    #[test]
    fn the_defaults_survive_json_and_the_check() {
        let rules = RuleSet::default();
        let json = serde_json::to_string(&rules).unwrap();
        let back: RuleSet = serde_json::from_str(&json).unwrap();
        assert_eq!(back, rules);
        assert_eq!(back.checked().unwrap(), rules);
        // The shapes the editor sends.
        assert!(json.contains(r#""language":{"code":"en"}"#), "{json}");
        assert!(json.contains(r#""language":"original""#), "{json}");
        assert!(json.contains(r#""video":"fileName""#), "{json}");
    }

    #[test]
    fn missing_fields_take_the_defaults() {
        let rules: RuleSet = serde_json::from_str(r#"{"removeUnlisted":false}"#).unwrap();
        assert!(!rules.remove_unlisted);
        assert_eq!(rules.profiles, RuleSet::default().profiles);
        assert_eq!(rules.naming, RuleSet::default().naming);
    }

    #[test]
    fn the_check_writes_codes_in_canonical_form() {
        let mut rules = RuleSet::default();
        rules.profiles[0].name = "  English original ".to_owned();
        rules.profiles[0].original_languages =
            vec![LanguageTag::canonical("eng"), LanguageTag::canonical("en")];
        rules.profiles[0].audio[1].language = LanguageRef::Code(LanguageTag::canonical("ger"));
        rules.profiles[2].subtitles[0].language =
            LanguageRef::Code(LanguageTag::canonical("pt_br"));
        let rules = rules.checked().unwrap();
        assert_eq!(rules.profiles[0].name, "English original");
        assert_eq!(rules.profiles[0].original_languages, [tag("en")]);
        assert_eq!(rules.profiles[0].audio[1].language, code("de"));
        assert_eq!(
            rules.profiles[2].subtitles[0].language,
            LanguageRef::Code(LanguageTag::canonical("pt-BR"))
        );
    }

    #[test]
    fn the_check_refuses_bad_names_and_codes() {
        let refused = |change: &dyn Fn(&mut RuleSet)| {
            let mut rules = RuleSet::default();
            change(&mut rules);
            match rules.checked() {
                Err(AppError::InvalidInput(message)) => message,
                other => panic!("should be refused: {other:?}"),
            }
        };
        assert!(refused(&|r| r.profiles[1].name = " ".to_owned()).contains("needs a name"));
        let twice = refused(&|r| r.profiles[1].name = "english ORIGINAL".to_owned());
        assert!(twice.contains("two profiles"), "{twice}");
        let bad = refused(&|r| {
            r.profiles[1].original_languages = vec![LanguageTag::canonical("German")];
        });
        assert!(
            bad.starts_with("Profile \"German original\": \"German\""),
            "{bad}"
        );
        let slot = refused(&|r| {
            r.profiles[2].audio[1].language = LanguageRef::Code(LanguageTag::canonical("und"));
        });
        assert!(slot.starts_with("Profile \"Other original\""), "{slot}");
        refused(&|r| r.language_corrections[0].language = LanguageTag::canonical("x"));
        let unknown = refused(&|r| r.profiles[0].preset = Some("french".to_owned()));
        assert!(unknown.contains("\"french\""), "{unknown}");
        refused(&|r| r.profiles[1].preset = Some("english".to_owned()));
    }

    #[test]
    fn the_check_tidies_word_lists() {
        let mut rules = RuleSet::default();
        rules.keywords.sdh = words(&[" SDH ", "cc", "sdh", "CC"]);
        rules.subtitle_duplicates.format_priority = words(&["SRT", "srt", " ASS"]);
        rules.subtitle_duplicates.formats = vec![(" HDMV PGS ".to_owned(), " PGS ".to_owned())];
        rules.language_corrections[0].keywords = words(&["English", "english ", "eng"]);
        let rules = rules.checked().unwrap();
        assert_eq!(rules.keywords.sdh, ["SDH", "cc"]);
        assert_eq!(rules.subtitle_duplicates.format_priority, ["SRT", "ASS"]);
        assert_eq!(
            rules.subtitle_duplicates.formats,
            [("HDMV PGS".to_owned(), "PGS".to_owned())]
        );
        assert_eq!(rules.language_corrections[0].keywords, ["English", "eng"]);
        // The defaults have nothing to tidy.
        assert_eq!(RuleSet::default().checked().unwrap(), RuleSet::default());
    }

    #[test]
    fn the_check_refuses_rules_that_match_nothing() {
        let refused = |change: &dyn Fn(&mut RuleSet)| {
            let mut rules = RuleSet::default();
            change(&mut rules);
            match rules.checked() {
                Err(AppError::InvalidInput(message)) => message,
                other => panic!("should be refused: {other:?}"),
            }
        };
        let empty = refused(&|r| r.keywords.forced.push("  ".to_owned()));
        assert!(empty.starts_with("Forced keywords:"), "{empty}");
        let dub = refused(&|r| r.subtitle_duplicates.dub_keywords.push(String::new()));
        assert!(dub.starts_with("Dub keywords:"), "{dub}");
        let none = refused(&|r| r.language_corrections[1].keywords.clear());
        assert!(none.starts_with("Language correction 2 (de)"), "{none}");
        let code = refused(&|r| r.language_corrections[2].language = LanguageTag::canonical("x1"));
        assert!(code.starts_with("Language correction 3:"), "{code}");
        let share = refused(&|r| r.forced_by_cues.max_percent = 101);
        assert!(share.contains("101 %"), "{share}");
        let half = refused(&|r| {
            r.subtitle_duplicates
                .formats
                .push(("VobSub".to_owned(), " ".to_owned()));
        });
        assert!(half.starts_with("Format names, row 5"), "{half}");
        let twice = refused(&|r| {
            r.subtitle_duplicates
                .formats
                .push(("vobsub".to_owned(), "VOB".to_owned()));
        });
        assert!(twice.contains("\"vobsub\" is listed twice"), "{twice}");
        // 0 % turns the cue rule off and is allowed, as is 100 %.
        for percent in [0, 100] {
            let mut rules = RuleSet::default();
            rules.forced_by_cues.max_percent = percent;
            assert!(rules.checked().is_ok());
        }
    }

    #[test]
    fn each_default_profile_has_its_own_preset() {
        let presets: Vec<_> = RuleSet::default()
            .profiles
            .into_iter()
            .map(|p| p.preset)
            .collect();
        assert_eq!(
            presets,
            [
                Some("english".to_owned()),
                Some("german".to_owned()),
                Some("other".to_owned())
            ]
        );
        // Profiles the user added have none, and rules saved without the field still load.
        let profile: Profile = serde_json::from_str(
            r#"{"name":"Mine","originalLanguages":[],"audio":[],"subtitles":[]}"#,
        )
        .unwrap();
        assert_eq!(profile.preset, None);
    }

    #[test]
    fn keywords_in_other_scripts() {
        assert!(contains_word("Español (Forced)", "forced"));
        assert!(!contains_word("überforced", "forced"));
    }
}
