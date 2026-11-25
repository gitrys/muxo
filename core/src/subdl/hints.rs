//! What a SubDL result says about itself (D71), ported from the old app (`shared/subdl.ts`):
//! forced / HI hints from the uploader's note, the release name and SubDL's archive name, whether
//! it fits a video file, and links without the API key. Pure; no `regex` crate (as in D66), the
//! few patterns are small functions over words.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Where a hint came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum HintSource {
    /// The uploader's note.
    Note,
    /// The release name.
    Release,
    /// SubDL's archive name, e.g. `…[YTS.MX].en[cc].zip`.
    File,
}

/// Forced / HI guessed from a result: only a suggestion, the user decides (Part 2 checks the file
/// name inside the archive again).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FlagHints {
    pub forced: Option<HintSource>,
    pub hearing_impaired: Option<HintSource>,
    /// "HI removed", "non-HI", "ohne HI" …: a hint that the subtitle is NOT for the hearing
    /// impaired. Wins over HI hints.
    pub no_hi: Option<HintSource>,
}

/// Forced and HI as Muxo takes them (D89): the one rule for the results' filter, the switches a
/// download starts with and the name of the file in the archive.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedFlags {
    pub forced: bool,
    pub hearing_impaired: bool,
}

impl FlagHints {
    /// `forced` and `hearing_impaired` as given (SubDL's flag, the user's switch), with the hints
    /// added: a forced or HI hint sets the flag, a "no HI" hint clears HI and wins.
    pub fn take(&self, forced: bool, hearing_impaired: bool) -> SuggestedFlags {
        SuggestedFlags {
            forced: forced || self.forced.is_some(),
            hearing_impaired: self.no_hi.is_none()
                && (hearing_impaired || self.hearing_impaired.is_some()),
        }
    }
}

/// The words of `text` (letters and digits), each with whether the gap before it held only
/// spaces, `.`, `_` or `-` (the separators the old app's patterns allow between two words).
fn words(text: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut word = String::new();
    let mut plain_gap = true;
    for c in text.chars() {
        if c.is_alphanumeric() {
            word.push(c);
        } else {
            if !word.is_empty() {
                out.push((std::mem::take(&mut word), plain_gap));
                plain_gap = true;
            }
            if !(c.is_whitespace() || matches!(c, '.' | '_' | '-')) {
                plain_gap = false;
            }
        }
    }
    if !word.is_empty() {
        out.push((word, plain_gap));
    }
    out
}

/// True if `text` (ignoring case) has `first` and `second` as one word ("nonhi") or as two words
/// with only plain separators between them ("non-HI", "HI removed").
fn has_pair(words: &[(String, bool)], first: &str, second: &str) -> bool {
    let joined = format!("{first}{second}");
    words.iter().enumerate().any(|(i, (word, _))| {
        let word = word.to_lowercase();
        word == joined
            || (word == first
                && words
                    .get(i + 1)
                    .is_some_and(|(next, plain)| *plain && next.to_lowercase() == second))
    })
}

/// "HI removed", "hi entfernt", "removed HI", "non-HI", "no HI", "ohne HI", "without HI", "nohi".
fn says_no_hi(text: &str) -> bool {
    let words = words(text);
    has_pair(&words, "hi", "removed")
        || has_pair(&words, "hi", "entfernt")
        || has_pair(&words, "removed", "hi")
        || ["non", "no", "ohne", "without"]
            .iter()
            .any(|first| has_pair(&words, first, "hi"))
}

fn has_word(text: &str, wanted: &str) -> bool {
    words(text)
        .iter()
        .any(|(w, _)| w.eq_ignore_ascii_case(wanted))
}

/// In notes "hi" is also a greeting: only upper-case HI and CC count there; SDH and "hearing
/// impaired" in any case.
fn note_says_hi(note: &str) -> bool {
    if words(note)
        .iter()
        .any(|(w, _)| w == "HI" || w == "CC" || w.eq_ignore_ascii_case("sdh"))
    {
        return true;
    }
    let lower = note.to_lowercase();
    lower.match_indices("hearing").any(|(at, found)| {
        lower[at + found.len()..]
            .trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '.' | '_' | '-'))
            .starts_with("impaired")
    })
}

/// Release names split at spaces, dots, brackets, `_` and `-`, in lower case.
fn release_tokens(name: &str) -> Vec<String> {
    name.to_lowercase()
        .split(|c: char| c.is_whitespace() || matches!(c, '.' | '_' | '(' | ')' | '[' | ']' | '-'))
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect()
}

fn strip_zip(name: &str) -> &str {
    let len = name.len();
    if len >= 4 && name.is_char_boundary(len - 4) && name[len - 4..].eq_ignore_ascii_case(".zip") {
        &name[..len - 4]
    } else {
        name
    }
}

/// Forced / HI from the note, the release name and the archive name, in that order.
pub fn flag_hints(release_name: &str, comment: Option<&str>, archive_name: &str) -> FlagHints {
    let note = comment.unwrap_or_default();
    let archive = strip_zip(archive_name);
    let release_tokens_ = release_tokens(release_name);
    let archive_tokens = release_tokens(archive);

    let first = |note_hit: bool, release_hit: bool, file_hit: bool| {
        if note_hit {
            Some(HintSource::Note)
        } else if release_hit {
            Some(HintSource::Release)
        } else if file_hit {
            Some(HintSource::File)
        } else {
            None
        }
    };
    let no_hi = first(
        says_no_hi(note),
        says_no_hi(release_name),
        says_no_hi(archive),
    );
    let forced = first(
        has_word(note, "forced"),
        release_tokens_.iter().any(|t| t == "forced"),
        archive_tokens.iter().any(|t| t == "forced"),
    );
    let is_hi = |t: &String| matches!(t.as_str(), "hi" | "sdh" | "cc");
    let hearing_impaired = if no_hi.is_some() {
        None
    } else {
        first(
            note_says_hi(note),
            release_tokens_.iter().any(is_hi),
            archive_tokens.iter().any(is_hi),
        )
    };
    FlagHints {
        forced,
        hearing_impaired,
        no_hi,
    }
}

const MEDIA_EXTENSIONS: &[&str] = &[
    "mkv", "mp4", "m4v", "avi", "mov", "ts", "m2ts", "webm", "srt", "ass", "ssa", "sub", "idx",
    "zip", "rar",
];

/// A release name for comparing: no media extension, lower case, every run of spaces, `.`, `_`
/// and `-` as one dot, no dots at the ends.
pub fn normalize_release(name: &str) -> String {
    let mut name = name.trim();
    if let Some((stem, ext)) = name.rsplit_once('.')
        && MEDIA_EXTENSIONS.iter().any(|e| e.eq_ignore_ascii_case(ext))
    {
        name = stem;
    }
    let mut out = String::new();
    let mut gap = false;
    for c in name.to_lowercase().chars() {
        if c.is_whitespace() || matches!(c, '.' | '_' | '-') {
            gap = true;
        } else {
            if gap && !out.is_empty() {
                out.push('.');
            }
            gap = false;
            out.push(c);
        }
    }
    out
}

/// "Same release": the subtitle's release name or one of its listed releases is the video's file
/// name. Strict on purpose: WEBDL and WEB-DL do not match, a "maybe" would mislead.
pub fn fits_file(release_name: &str, releases: &[String], file_name: &str) -> bool {
    let target = normalize_release(file_name);
    !target.is_empty()
        && std::iter::once(release_name)
            .chain(releases.iter().map(String::as_str))
            .any(|r| normalize_release(r) == target)
}

const KEY_PARAMETERS: &[&str] = &["api_key", "apikey", "key"];

/// Decodes `%xx` in a query parameter name, enough to see `api%5Fkey` as `api_key`.
fn decode_name(name: &str) -> String {
    let bytes = name.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(hex) = name.get(i + 1..i + 3)
            && let Ok(byte) = u8::from_str_radix(hex, 16)
        {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).to_lowercase()
}

/// SubDL appends the caller's key to every download link (`?api_key=…`, seen 2026-11-18 by the
/// old app): it is dropped here, before a link is cached or shown.
pub fn strip_key_from_link(link: &str) -> String {
    let Some((path, query)) = link.split_once('?') else {
        return link.to_owned();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| {
            let name = pair.split('=').next().unwrap_or_default();
            !pair.is_empty() && !KEY_PARAMETERS.contains(&decode_name(name).as_str())
        })
        .collect();
    if kept.is_empty() {
        path.to_owned()
    } else {
        format!("{path}?{}", kept.join("&"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hints(release: &str, note: Option<&str>) -> FlagHints {
        flag_hints(release, note, "")
    }

    /// D89: one rule for the results' filter, a download's switches and the archive's file name
    /// (the cases of the former `isHearingImpaired` of the window).
    #[test]
    fn flags_are_taken_with_the_hints_and_no_hi_wins() {
        let none = FlagHints::default();
        assert_eq!(none.take(false, false), SuggestedFlags::default());
        // SubDL's flag or the user's switch counts by itself.
        assert!(none.take(false, true).hearing_impaired);
        assert!(none.take(true, false).forced);
        let hi = FlagHints {
            hearing_impaired: Some(HintSource::Release),
            ..FlagHints::default()
        };
        assert!(hi.take(false, false).hearing_impaired);
        let forced = FlagHints {
            forced: Some(HintSource::Note),
            ..FlagHints::default()
        };
        assert!(forced.take(false, false).forced);
        // "HI removed" wins over SubDL's flag and an HI hint.
        let no_hi = FlagHints {
            hearing_impaired: Some(HintSource::Release),
            no_hi: Some(HintSource::Note),
            ..FlagHints::default()
        };
        assert!(!no_hi.take(false, true).hearing_impaired);
    }

    fn hint(
        forced: Option<HintSource>,
        hi: Option<HintSource>,
        no_hi: Option<HintSource>,
    ) -> FlagHints {
        FlagHints {
            forced,
            hearing_impaired: hi,
            no_hi,
        }
    }

    use HintSource::{File, Note, Release};

    #[test]
    fn forced_and_hi_from_the_note_and_the_release_name() {
        assert_eq!(
            hints("Movie.2015.1080p", Some("Nur forced, deutsche Stellen")),
            hint(Some(Note), None, None)
        );
        assert_eq!(
            hints("Movie.2015.FORCED.720p", None),
            hint(Some(Release), None, None)
        );
        assert_eq!(
            hints("Movie.2015.1080p", Some("SDH version")),
            hint(None, Some(Note), None)
        );
        assert_eq!(
            hints("Movie.2015.1080p", Some("For the hearing impaired")).hearing_impaired,
            Some(Note)
        );
        assert_eq!(
            hints("Movie.2015.1080p.HI", None).hearing_impaired,
            Some(Release)
        );
        assert_eq!(
            hints("Movie.2015.1080p", Some("Synced, with HI")).hearing_impaired,
            Some(Note)
        );
    }

    #[test]
    fn no_hi_in_any_wording_and_hi_as_a_greeting() {
        for note in [
            "HI removed",
            "hi entfernt",
            "non-HI",
            "No HI",
            "ohne HI",
            "without HI",
            "nonhi",
        ] {
            assert_eq!(
                hints("Movie.2015", Some(note)),
                hint(None, None, Some(Note)),
                "{note}"
            );
        }
        let release = hints("Movie.2015.NonHI.1080p", None);
        assert_eq!(
            (release.no_hi, release.hearing_impaired),
            (Some(Release), None)
        );
        assert_eq!(
            hints("Movie.2015", Some("hi there, enjoy!")),
            FlagHints::default()
        );
        assert_eq!(hints("Movie.2015", None), FlagHints::default());
        // Only plain separators join two words: "no, hi" is no "no HI".
        assert_eq!(hints("Movie.2015", Some("no, hi")).no_hi, None);
    }

    #[test]
    fn the_archive_name_counts_after_note_and_release_name() {
        // The real case: only the archive name says HI ("en[cc]").
        assert_eq!(
            flag_hints(
                "The.Intern.2015.UHD.BLURAY.1080p.BluRay.x264.AAC5.1-[YTS.MX]",
                None,
                "The.Intern.2015.UHD.BLURAY.1080p.BluRay.x264.AAC5.1-[YTS.MX].en[cc].zip"
            ),
            hint(None, Some(File), None)
        );
        assert_eq!(
            flag_hints("Movie.2015", None, "Movie.2015.de.forced.zip").forced,
            Some(File)
        );
        let nonhi = flag_hints("Movie.2015", None, "Movie.2015.en.nonhi.zip");
        assert_eq!((nonhi.no_hi, nonhi.hearing_impaired), (Some(File), None));
        assert_eq!(
            flag_hints("Movie.2015.HI", None, "Movie.2015.en[cc].zip").hearing_impaired,
            Some(Release)
        );
        assert_eq!(
            flag_hints("Movie.2015", Some("HI removed"), "Movie.2015.en[cc].zip"),
            hint(None, None, Some(Note))
        );
        assert_eq!(
            flag_hints("Movie.2015", None, "Movie.2015.en.zip"),
            FlagHints::default()
        );
    }

    #[test]
    fn release_names_are_compared_strictly() {
        assert_eq!(
            normalize_release("  The.Intern.2015.WEBDL-2160p-FLUX.mkv "),
            "the.intern.2015.webdl.2160p.flux"
        );
        assert_eq!(normalize_release("A  Film _ 2015"), "a.film.2015");
        let file = "The.Intern.2015.WEBDL-2160p-FLUX.mkv";
        assert!(fits_file("The Intern 2015 WEBDL 2160p FLUX", &[], file));
        assert!(fits_file(
            "Other",
            &["the.intern.2015.webdl-2160p-flux".to_owned()],
            file
        ));
        assert!(!fits_file("The.Intern.2015.WEB-DL-2160p-FLUX", &[], file));
        assert!(!fits_file("", &[], ""));
    }

    #[test]
    fn the_key_never_stays_in_a_link() {
        let key = "secret-subdl-key-123";
        assert_eq!(
            strip_key_from_link(&format!("/subtitle/3482872-8405964.zip?api_key={key}")),
            "/subtitle/3482872-8405964.zip"
        );
        assert_eq!(
            strip_key_from_link(&format!(
                "/subtitle/1-2.zip?foo=1&apiKey={key}&KEY={key}&api%5Fkey={key}"
            )),
            "/subtitle/1-2.zip?foo=1"
        );
        assert_eq!(
            strip_key_from_link("/subtitle/3-4.zip"),
            "/subtitle/3-4.zip"
        );
    }
}
