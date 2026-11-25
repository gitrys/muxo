//! Removes the text for the hearing impaired from subtitles (D66, issue #11 part 2, inventory 7.4
//! and 7.7): sounds in brackets, speaker labels, uppercase lines, music-only cues.
//!
//! A port of the old app's TypeScript port of Subtitle Edit's "Remove text for hearing impaired"
//! (`RemoveTextForHI`, `RemoveColon`, `StrippableText`, `HtmlUtil`), with its rules and fixes.
//! Subtitle Edit: Copyright (c) Nikolaj Olsson, MIT License, <https://github.com/SubtitleEdit>.
//! The MIT License allows this in GPL software as long as the notice stays (D21 addendum).
//!
//! Positions count characters, as the TypeScript did with its (BMP) code units; subtitles use no
//! characters outside the BMP in the places these rules look at.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::srt;

/// What the HI removal removes (Settings › Subtitle files); the defaults are the old app's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct HiRules {
    /// Text between `[ ]`.
    pub between_square: bool,
    /// Text between `( )`.
    pub between_round: bool,
    /// Text between `{ }`.
    pub between_curly: bool,
    /// A cue that is only `?…?`.
    pub between_question: bool,
    /// Text between `custom_open` and `custom_close`.
    pub custom_pair: bool,
    pub custom_open: String,
    pub custom_close: String,
    /// The pairs only count on a line of their own.
    pub only_separate_line: bool,
    /// A speaker label before a colon ("JOHN: Hello").
    pub before_colon: bool,
    /// … only if the label is uppercase.
    pub colon_only_uppercase: bool,
    /// … only if the label stands on a line of its own.
    pub colon_only_separate_line: bool,
    /// A line in uppercase ("SCREAMING"), except single letters and YES, NO, WHY, HI, OK.
    pub uppercase_lines: bool,
    /// The whole cue if it contains one of `contains_fragments`.
    pub contains: bool,
    /// Fragments, separated by comma or semicolon.
    pub contains_fragments: String,
    /// A cue or line of music symbols only (♪, ♫).
    pub only_music_symbols: bool,
    /// After removal: cues left empty go.
    pub drop_empty_cues: bool,
    /// After removal: cues left with music symbols only go.
    pub drop_music_only_cues: bool,
}

impl Default for HiRules {
    fn default() -> Self {
        HiRules {
            between_square: true,
            between_round: true,
            between_curly: true,
            between_question: false,
            custom_pair: false,
            custom_open: "♪".to_owned(),
            custom_close: "♪".to_owned(),
            only_separate_line: false,
            before_colon: true,
            colon_only_uppercase: true,
            colon_only_separate_line: false,
            uppercase_lines: false,
            contains: false,
            contains_fragments: "♪".to_owned(),
            only_music_symbols: true,
            drop_empty_cues: true,
            drop_music_only_cues: true,
        }
    }
}

/// How many of the main HI rules are on (Subtitles tab, chip "Remove HI · 6 of 9 rules", D93).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HiRuleCount {
    pub active: u32,
    pub total: u32,
}

impl HiRules {
    /// The main rules that are on, of all main rules. The modifiers ("only separate lines", "only
    /// if it is uppercase", …) and what happens after removal are not rules of their own, as in the
    /// old app.
    pub fn rule_count(&self) -> HiRuleCount {
        let main = [
            self.between_square,
            self.between_round,
            self.between_curly,
            self.between_question,
            self.custom_pair,
            self.before_colon,
            self.uppercase_lines,
            self.contains,
            self.only_music_symbols,
        ];
        let active = main.iter().filter(|on| **on).count();
        HiRuleCount {
            active: u32::try_from(active).unwrap_or(u32::MAX),
            total: u32::try_from(main.len()).unwrap_or(u32::MAX),
        }
    }

    /// The fragments of "remove cue if it contains", split at comma or semicolon.
    fn fragments(&self) -> Vec<String> {
        if !self.contains {
            return Vec::new();
        }
        self.contains_fragments
            .split([',', ';'])
            .map(str::trim)
            .filter(|f| !f.is_empty())
            .map(str::to_owned)
            .collect()
    }
}

/// An SRT without the text for the hearing impaired: each cue's text by [`remove_from_text`],
/// then cues left empty or with music symbols only dropped as the rules say.
pub fn remove_from_srt(content: &str, rules: &HiRules) -> String {
    remove_counted(content, rules).srt
}

/// What [`remove_counted`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HiRemoved {
    pub srt: String,
    /// Cues before and after.
    pub cues_before: usize,
    pub cues_after: usize,
    /// Cues whose text changed or that were dropped.
    pub changed: usize,
}

/// Why a cue is left out after the HI removal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Dropped {
    /// Nothing is left ("drop empty cues").
    Empty,
    /// Only music symbols are left ("drop music-only cues").
    Music,
}

/// One cue's text after the HI removal, and whether the cue is left out. The one place that
/// decides it, for the removal and its preview (D75).
pub fn cue_outcome(text: &str, rules: &HiRules) -> (String, Option<Dropped>) {
    let after = remove_from_text(text, rules);
    let dropped = if rules.drop_empty_cues && srt::is_empty_text(&after) {
        Some(Dropped::Empty)
    } else if rules.drop_music_only_cues && srt::is_music_only_text(&after) {
        Some(Dropped::Music)
    } else {
        None
    };
    (after, dropped)
}

/// [`remove_from_srt`], also telling how many cues it changed (the Subtitles tab, D74).
pub fn remove_counted(content: &str, rules: &HiRules) -> HiRemoved {
    let before = srt::parse(content);
    let cues_before = before.len();
    let mut changed = 0;
    let cues: Vec<srt::Cue> = before
        .into_iter()
        .filter_map(|cue| {
            let (text, dropped) = cue_outcome(&cue.text, rules);
            if dropped.is_some() || text != cue.text {
                changed += 1;
            }
            dropped.is_none().then_some(srt::Cue { text, ..cue })
        })
        .collect();
    HiRemoved {
        srt: srt::serialize(&cues),
        cues_before,
        cues_after: cues.len(),
        changed,
    }
}

/// The text of one cue without the text for the hearing impaired; empty if nothing is left.
pub fn remove_from_text(input: &str, rules: &HiRules) -> String {
    Remover { rules }.remove(input)
}

// --- Strings, counted in characters ------------------------------------------------------------

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn string(c: &[char]) -> String {
    c.iter().collect()
}

fn len(s: &str) -> usize {
    s.chars().count()
}

/// JS `indexOf(needle, from)`.
fn index_of(hay: &[char], needle: &[char], from: usize) -> Option<usize> {
    if needle.is_empty() {
        return Some(from.min(hay.len()));
    }
    (from..=hay.len().saturating_sub(needle.len()))
        .find(|&i| i + needle.len() <= hay.len() && hay[i..i + needle.len()] == *needle)
}

/// JS `lastIndexOf(needle, from)`: the last match starting at or before `from`.
fn last_index_of(hay: &[char], needle: &[char], from: usize) -> Option<usize> {
    if needle.len() > hay.len() {
        return None;
    }
    let top = from.min(hay.len() - needle.len());
    (0..=top)
        .rev()
        .find(|&i| hay[i..i + needle.len()] == *needle)
}

fn find(s: &str, needle: &str, from: usize) -> Option<usize> {
    index_of(&chars(s), &chars(needle), from)
}

/// Characters `a..b` of `s`.
fn slice(s: &str, a: usize, b: usize) -> String {
    s.chars().skip(a).take(b.saturating_sub(a)).collect()
}

fn from(s: &str, a: usize) -> String {
    s.chars().skip(a).collect()
}

fn char_at(s: &str, i: usize) -> Option<char> {
    s.chars().nth(i)
}

/// `  +` → ` `.
fn collapse_spaces(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last_space = false;
    for c in s.chars() {
        if c == ' ' && last_space {
            continue;
        }
        last_space = c == ' ';
        out.push(c);
    }
    out
}

/// Replaces every `pattern` (ASCII, any case) with `with`.
fn replace_ci(s: &str, pattern: &str, with: &str) -> String {
    let hay = chars(s);
    let needle: Vec<char> = pattern.chars().map(|c| c.to_ascii_lowercase()).collect();
    let mut out = String::new();
    let mut i = 0;
    while i < hay.len() {
        if i + needle.len() <= hay.len()
            && hay[i..i + needle.len()]
                .iter()
                .zip(&needle)
                .all(|(a, b)| a.to_ascii_lowercase() == *b)
        {
            out.push_str(with);
            i += needle.len();
        } else {
            out.push(hay[i]);
            i += 1;
        }
    }
    out
}

fn ends_with_ci(s: &[char], suffix: &str) -> bool {
    let suffix = chars(suffix);
    s.len() >= suffix.len()
        && s[s.len() - suffix.len()..]
            .iter()
            .zip(&suffix)
            .all(|(a, b)| a.to_lowercase().eq(b.to_lowercase()))
}

fn normalize_newlines(s: &str) -> String {
    s.replace("\r\n", "\n").replace(['\r', '\u{2028}'], "\n")
}

fn split_to_lines(s: &str) -> Vec<String> {
    normalize_newlines(s)
        .split('\n')
        .map(str::to_owned)
        .collect()
}

fn count_char(s: &str, c: char) -> usize {
    s.chars().filter(|x| *x == c).count()
}

fn is_only_control_or_white_space(s: &str) -> bool {
    s.chars().all(|c| (c as u32) <= 32 || c == '\u{2028}')
}

fn has_sentence_ending(line: &str) -> bool {
    matches!(line.trim_end().chars().last(), Some('.' | '!' | '?' | '…'))
}

/// HTML-like tags out (`<i>`, `<font …>`, WebVTT `<v …>`), and with `also_ssa` the `{…}` blocks.
fn remove_html_tags(input: &str, also_ssa: bool) -> String {
    if len(input) < 2 {
        return input.to_owned();
    }
    let mut s = input.to_owned();
    if also_ssa {
        s = remove_curly_blocks(&s);
    }
    if !s.contains('<') {
        return s;
    }
    let c = chars(&s);
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '<'
            && let Some(end) = index_of(&c, &['>'], i + 1)
        {
            i = end + 1;
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

fn remove_curly_blocks(text: &str) -> String {
    let mut c = chars(text);
    let mut i = 0;
    while let Some(a) = index_of(&c, &['{'], i) {
        let Some(b) = index_of(&c, &['}'], a) else {
            break;
        };
        c.drain(a..=b);
        i = a;
    }
    string(&c)
}

/// `\{\\[^}]*\}` out: ASS override tags such as `{\an8}`.
fn remove_ass_overrides(text: &str) -> String {
    let c = chars(text);
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '{'
            && c.get(i + 1) == Some(&'\\')
            && let Some(end) = index_of(&c, &['}'], i + 2)
        {
            i = end + 1;
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

/// True if only ♪/♫ and white space remain once tags and ASS override tags are gone; other `{…}`
/// text is HI text the curly-bracket rule decides on.
fn is_only_music_symbols(text: &str) -> bool {
    remove_ass_overrides(&remove_html_tags(text, false))
        .replace(['♪', '♫'], "")
        .trim()
        .is_empty()
}

// --- StrippableText -----------------------------------------------------------------------------

/// A line split into leading punctuation and tags, the text, and trailing punctuation and tags.
struct Strippable {
    pre: String,
    post: String,
    stripped: String,
}

impl Strippable {
    fn new(input: &str, strip_start: &str, strip_end: &str) -> Strippable {
        let mut text = chars(input);
        let mut pre = String::new();
        let starts = format!("<{{{strip_start}");
        if text.first().is_some_and(|c| starts.contains(*c)) {
            loop {
                let begin = text.len();
                while text.first().is_some_and(|c| strip_start.contains(*c)) {
                    pre.push(text.remove(0));
                }
                if let Some(end) = index_of(&text, &['}'], 0).filter(|e| *e > 0)
                    && text.starts_with(&['{', '\\'])
                {
                    let next = index_of(&text, &['{'], 2);
                    if next.is_none_or(|n| n > end) {
                        pre.extend(text.drain(..=end));
                    }
                }
                if let Some(end) = index_of(&text, &['>'], 0).filter(|e| *e >= 2)
                    && text.first() == Some(&'<')
                {
                    pre.extend(text.drain(..=end));
                }
                if text.len() >= begin {
                    break;
                }
            }
        }

        let mut post = String::new();
        let ends = format!(">{strip_end}");
        if text.last().is_some_and(|c| ends.contains(*c)) {
            loop {
                let begin = text.len();
                while text.last().is_some_and(|c| strip_end.contains(*c)) {
                    if let Some(c) = text.pop() {
                        post.insert(0, c);
                    }
                }
                if text.last() == Some(&'>') {
                    let cut = if ["</i>", "</b>", "</u>"]
                        .iter()
                        .any(|tag| ends_with_ci(&text, tag))
                    {
                        4
                    } else if ends_with_ci(&text, "</font>") {
                        7
                    } else {
                        0
                    };
                    if cut > 0 {
                        let tail: String = text.drain(text.len() - cut..).collect();
                        post.insert_str(0, &tail);
                    }
                    if text.last() == Some(&'>')
                        && let Some(open) = text.iter().rposition(|c| *c == '<')
                    {
                        let inner = string(&text[open + 1..text.len() - 1]);
                        if inner.to_lowercase().starts_with("/c.")
                            && !inner.contains(' ')
                            && !inner.contains('\n')
                        {
                            let tail: String = text.drain(open..).collect();
                            post.insert_str(0, &tail);
                        }
                    }
                }
                if text.len() >= begin {
                    break;
                }
            }
        }
        Strippable {
            pre,
            post,
            stripped: string(&text),
        }
    }
}

// --- RemoveTextForHI -----------------------------------------------------------------------------

const PRE: &str = " >-\"'‘`´♪¿¡.…—";
const POST: &str = " -\"'`´♪.!?:…—";

struct Remover<'a> {
    rules: &'a HiRules,
}

impl Remover<'_> {
    fn remove(&self, input: &str) -> String {
        let r = self.rules;
        let input = normalize_newlines(input);
        let probe = remove_html_tags(&input, true);
        let probe = probe.trim_start().trim_start_matches(['-', ' ']);
        if self.starts_and_ends_with_tags(probe) {
            return String::new();
        }
        if r.fragments().iter().any(|f| input.contains(f.as_str())) {
            return String::new();
        }
        // Only notes, and the music rule is off: no other rule applies, the cue stays.
        if !r.only_music_symbols && is_only_music_symbols(&input) {
            return input;
        }

        let text_in = input.replace('\u{2010}', "-");
        let mut text = self.remove_colon(&text_in);
        let lines = split_to_lines(&text);
        if lines.len() == 2 {
            if has_sentence_ending(&lines[0]) && lines[1] == "-" {
                text = lines[0].trim_start_matches('-').trim_start().to_owned();
            }
        } else if lines.len() == 3 && has_sentence_ending(&lines[1]) && lines[2] == "-" {
            text = format!("{}\n{}", lines[0], lines[1]);
        }

        let mut st = Strippable::new(&text, PRE, POST);
        let mut sb = String::new();
        let parts = split_to_lines(st.stripped.trim());
        let mut removed_dialog_in_first_line = false;
        for (line_number, s) in parts.iter().enumerate() {
            let mut sub = Strippable::new(s, PRE, POST);
            let mut stripped = sub.stripped.clone();
            let last = line_number == parts.len() - 1;
            if last && (st.post.contains('?') || sub.post.contains('?')) {
                stripped.push('?');
            }
            if !self.starts_and_ends_with_tags(&stripped) {
                if removed_dialog_in_first_line && sub.pre.contains("- ") {
                    sub.pre = sub.pre.replacen("- ", "", 1);
                }
                let mut new_text = self.remove_tags(&sub.stripped);
                if is_only_control_or_white_space(&new_text) {
                    new_text.clear();
                }
                if sub.pre == "<i>- " && new_text.starts_with("</i>") {
                    sb.push_str(&format!("- {}{}\n", from(&new_text, 4).trim(), sub.post));
                } else {
                    sb.push_str(&format!("{}{new_text}{}\n", sub.pre, sub.post));
                }
            } else {
                if line_number == 0 {
                    if st.pre.contains("- ") {
                        st.pre = st.pre.replacen("- ", "", 1);
                        removed_dialog_in_first_line = true;
                    } else if st.pre == "-" {
                        st.pre.clear();
                        removed_dialog_in_first_line = true;
                    }
                }
                if st.pre.contains("<i>") && sub.post.contains("</i>") {
                    st.pre = st.pre.replacen("<i>", "", 1);
                }
                if s.contains("<i>") && !s.contains("</i>") && st.post.contains("</i>") {
                    st.post = st.post.replacen("</i>", "", 1);
                }
                if last && st.post.replace(['♪', '♫'], "").trim().is_empty() {
                    st.post.clear();
                }
            }
        }

        if st.post.starts_with(['♪', '♫']) {
            st.post.insert(0, ' ');
        }
        let mut text = collapse_spaces(&format!("{}{}{}", st.pre, sb.trim(), st.post))
            .trim()
            .to_owned();
        for tag in ["i", "b", "u"] {
            text = replace_ci(&text, &format!("<{tag}></{tag}>"), "");
            text = replace_ci(&text, &format!("<{tag}> </{tag}>"), " ");
        }
        text = remove_empty_font_tag(&text);
        text = collapse_spaces(&text).trim().to_owned();
        text = self.remove_colon(&text);
        text = self.remove_line_if_all_uppercase(&text);
        text = self.remove_tags_inside_line(&text);

        let st2 = Strippable::new(&text, PRE, POST);
        text = st2.stripped.clone();
        if self.starts_and_ends_with_tags(&text) {
            text = self.remove_start_end_tags(&text);
        }
        text = self.remove_tags(&text);
        // Only notes left: they go only with the music rule on.
        if !(r.only_music_symbols
            && text.is_empty()
            && (st2.pre.contains('♪') || st2.post.contains('♪')))
        {
            text = format!("{}{text}{}", st2.pre, st2.post);
        }
        let mut text = text.trim().to_owned();
        if r.only_music_symbols && is_only_music_symbols(&text) {
            return String::new();
        }
        if text_in == text {
            return input;
        }
        if input.contains('\u{2010}') && !input.contains('-') {
            text = text.replace('-', "\u{2010}");
        }
        text.trim().to_owned()
    }

    /// Removes a speaker label before a colon ("JOHN: Hello" → "Hello"), not clock times, URLs or
    /// a sentence that ends in a colon.
    fn remove_colon(&self, text: &str) -> String {
        let r = self.rules;
        if !r.before_colon || !text.contains(':') {
            return text.to_owned();
        }
        let (pre_ass, body) = strip_leading_ass(text.trim_start());
        let no_tag_full = remove_html_tags(&body, true);
        let no_tag_full = no_tag_full.trim();
        if len(no_tag_full) > 10
            && find(no_tag_full, ":", 0) == Some(len(no_tag_full) - 1)
            && no_tag_full != no_tag_full.to_uppercase()
        {
            return format!("{pre_ass}{body}");
        }
        let lines = split_to_lines(&body);
        let mut out: Vec<String> = Vec::new();
        for (count, line) in lines.iter().enumerate() {
            let colon = find(line, ":", 0).unwrap_or(0);
            let plain = remove_html_tags(line, true);
            let is_last_colon =
                count == lines.len() - 1 && !plain.trim_end_matches(':').contains(':');
            if colon == 0
                || is_inside_brackets(line, colon)
                || (is_last_colon && count_char(&plain, ' ') > 1)
            {
                out.push(line.clone());
                continue;
            }
            let label = remove_html_tags(&slice(line, 0, colon), true);
            if r.colon_only_uppercase && label != label.to_uppercase() {
                out.push(line.clone());
                continue;
            }
            let after = from(line, colon + 1);
            let after = after.trim_start();
            if after.is_empty() {
                // A label on its own line ("JOHN:"); more than one space reads as a sentence
                // ending in a colon ("And then he said:"), which stays.
                if count_char(label.trim(), ' ') > 1 {
                    out.push(line.clone());
                }
                continue;
            }
            // "Only on separate line": labels in front of dialogue stay.
            if r.colon_only_separate_line {
                out.push(line.clone());
                continue;
            }
            // A URL scheme ("http://"), no speaker label.
            if from(line, colon + 1).starts_with("//") {
                out.push(line.clone());
                continue;
            }
            let before_digit = char_at(line, colon - 1).is_some_and(|c| c.is_ascii_digit());
            let after_digit = char_at(line, colon + 1).is_some_and(|c| c.is_ascii_digit());
            if before_digit && after_digit {
                out.push(line.clone());
                continue;
            }
            out.push(after.to_owned());
        }
        let new_text = out.join("\n").trim().to_owned();
        format!("{pre_ass}{new_text}")
    }

    fn remove_line_if_all_uppercase(&self, text: &str) -> String {
        if !self.rules.uppercase_lines {
            return text.to_owned();
        }
        let kept: Vec<String> = split_to_lines(text)
            .into_iter()
            .filter(|line| {
                let plain = remove_html_tags(line, true);
                if plain != plain.to_uppercase() || plain == plain.to_lowercase() {
                    return true;
                }
                let mut temp = plain.as_str();
                for c in ['.', '!', '?', ':'] {
                    temp = temp.trim_end_matches(c);
                }
                let mut temp = temp.trim().to_owned();
                for c in [' ', '-', '—'] {
                    temp = temp.replace(c, "").trim().to_owned();
                }
                len(&temp) == 1 || ["YES", "NO", "WHY", "HI", "OK"].contains(&temp.as_str())
            })
            .collect();
        kept.join("\n").trim().to_owned()
    }

    /// A tag after the end of a sentence inside the line ("Hello. [laughs]") goes too.
    fn remove_tags_inside_line(&self, input: &str) -> String {
        if self.rules.only_separate_line {
            return input.to_owned();
        }
        let mut new_text = input.to_owned();
        let mut i = 6;
        while i < len(&new_text) {
            let mut s = from(&new_text, i);
            if len(&s) > 2 && s.starts_with(['.', '?', '!']) {
                s = from(&s, 1);
                let mut pre = if s.starts_with(" <i>") {
                    " <i>"
                } else if s.starts_with(' ') {
                    " "
                } else if s.starts_with("<i>") {
                    "<i>"
                } else if s.starts_with("</i>") {
                    "</i>"
                } else {
                    ""
                }
                .to_owned();
                if !pre.is_empty() {
                    s = from(&s, len(&pre));
                    if len(&s) > 1 && s.starts_with(' ') {
                        pre.push(' ');
                        s = from(&s, 1);
                    }
                    if self.has_tags_at_start_or_end(&s) {
                        let s = self.remove_start_end_tags(&s);
                        new_text = format!("{}{pre} {s}", slice(&new_text, 0, i + 1));
                        new_text = replace_ci(&new_text, "<i></i>", "");
                        new_text = collapse_spaces(&replace_ci(&new_text, "<i> </i>", " "));
                    }
                }
            }
            i += 1;
        }
        new_text
    }

    fn remove_tags(&self, text: &str) -> String {
        let r = self.rules;
        if r.only_separate_line && !self.starts_and_ends_with_tags(text) {
            return text.to_owned();
        }
        let mut pre_ass = String::new();
        let mut t = text.to_owned();
        if t.starts_with("{\\") && find(&t, "}", 2).is_some_and(|e| e > 0) {
            let end = find(&t, "}", 3).map_or(0, |e| e + 1);
            pre_ass = slice(&t, 0, end);
            t = from(&t, end).trim_start().to_owned();
        }
        let pre_newline = if t.starts_with('\n') { "\n" } else { "" };
        if r.between_square {
            t = between_tags("[", "]:", &t);
            t = between_tags("[", "]", &t);
        }
        if r.between_curly {
            t = between_tags("{", "}:", &t);
            t = between_tags("{", "}", &t);
        }
        if r.between_round {
            t = between_tags("(", "):", &t);
            t = between_tags("(", ")", &t);
        }
        if r.between_question {
            t = between_tags("?", "?:", &t);
            t = between_tags("?", "?", &t);
        }
        if r.custom_pair && !r.custom_open.is_empty() && !r.custom_close.is_empty() {
            t = between_tags(&r.custom_open, &r.custom_close, &t);
        }
        if t.trim().is_empty() {
            return String::new();
        }
        format!("{pre_ass}{pre_newline}{}", t.trim_start())
    }

    fn remove_start_end_tags(&self, text: &str) -> String {
        let r = self.rules;
        let pairs = [
            (r.between_square, '[', ']'),
            (r.between_curly, '{', '}'),
            (r.between_round, '(', ')'),
            (r.between_question, '?', '?'),
        ];
        let mut new_text = text.to_owned();
        let mut matched = false;
        for (on, open, close) in pairs {
            if on
                && text.starts_with(open)
                && let Some(mut index) = find(text, &close.to_string(), 1)
            {
                index += 1;
                if char_at(text, index) == Some(':') {
                    index += 1;
                }
                new_text = from(text, index);
                matched = true;
                break;
            }
        }
        if !matched
            && r.custom_pair
            && !r.custom_open.is_empty()
            && !r.custom_close.is_empty()
            && text.starts_with(r.custom_open.as_str())
            && let Some(index) =
                last_index_of(&chars(text), &chars(&r.custom_close), len(text)).filter(|i| *i > 0)
        {
            new_text = from(text, index + len(&r.custom_close));
        }
        if new_text != text {
            new_text = new_text.trim_start().to_owned();
        }
        new_text
    }

    fn has_tags_at_start_or_end(&self, text: &str) -> bool {
        if self.rules.only_separate_line {
            self.starts_and_ends_with_tags(text)
        } else {
            self.remove_tags(text) != text
        }
    }

    fn starts_and_ends_with_tags(&self, text: &str) -> bool {
        let r = self.rules;
        (r.between_square && starts_ends(text, '[', ']'))
            || (r.between_curly && starts_ends(text, '{', '}'))
            || (r.between_round && starts_ends(text, '(', ')'))
            || (r.between_question && starts_ends(text, '?', '?'))
            || (r.custom_pair
                && !r.custom_open.is_empty()
                && !r.custom_close.is_empty()
                && text.starts_with(r.custom_open.as_str())
                && text.ends_with(r.custom_close.as_str()))
    }
}

fn starts_ends(text: &str, open: char, close: char) -> bool {
    if len(text) <= 1
        || !text.starts_with(open)
        || !(text.ends_with(close) || text.ends_with(&format!("{close}:")))
    {
        return false;
    }
    let c = chars(text);
    let Some(last) = c.iter().rposition(|x| *x == close) else {
        return false;
    };
    let inner = string(&c[1..last.max(1)]);
    let opens = count_char(&inner, open);
    let closes = count_char(&inner, close);
    if opens == 1 && closes == 1 {
        return inner.find(open) < inner.find(close);
    }
    opens == 0 && closes == 0
}

/// `{\…}` at the start, apart from the rest (for the colon rule).
fn strip_leading_ass(text: &str) -> (String, String) {
    if !text.starts_with("{\\") {
        return (String::new(), text.to_owned());
    }
    match find(text, "}", 0) {
        Some(end) if end > 0 => (
            slice(text, 0, end + 1),
            from(text, end + 1).trim_start().to_owned(),
        ),
        _ => (String::new(), text.to_owned()),
    }
}

/// True if the colon at `target` stands inside `( )` or `[ ]`.
fn is_inside_brackets(text: &str, target: usize) -> bool {
    let c = chars(text);
    ['(', '['].iter().zip([')', ']']).any(|(open, close)| {
        let Some(start) = last_index_of(&c, &[*open], target.saturating_sub(1)) else {
            return false;
        };
        index_of(&c, &[close], start + 1).is_some_and(|end| end > target)
    })
}

/// Removes every `start…end` from `text`, tidying the colon or comma left behind.
fn between_tags(start: &str, end: &str, text: &str) -> String {
    let mut t = chars(text.trim());
    let (s, e) = (chars(start), chars(end));
    if start == "?" || end == "?" {
        let whole = string(&t);
        return if whole.starts_with(start) && whole.ends_with(end) {
            String::new()
        } else {
            text.to_owned()
        };
    }
    let Some(mut at) = index_of(&t, &s, 0) else {
        return text.to_owned();
    };
    if t.len() - at - s.len() < e.len() {
        return text.to_owned();
    }
    while let Some(stop) = index_of(&t, &e, at + s.len()) {
        t.drain(at..stop + e.len());
        if at > 3
            && t.len() - at > 1
            && t[at] == ':'
            && t[at - 1] == ' '
            && ['.', '?', '!'].contains(&t[at - 2])
        {
            t.drain(at - 1..=at);
        } else if at == 0 && t.len() > 1 && t[0] == ':' {
            t = chars(string(&t[1..]).trim_start());
        } else {
            let head = string(&t[..at]);
            let tail = string(&t[at..]);
            if head.ends_with(", ") && tail.trim_start().starts_with(',') {
                let tail = tail.trim_start()[1..].trim_start().to_owned();
                t = chars(format!("{} {tail}", head.trim_end()).trim());
            }
        }
        match index_of(&t, &s, 0) {
            Some(next) if t.len() - next - s.len() >= e.len() => at = next,
            _ => break,
        }
    }
    collapse_spaces(&string(&t)).trim_end().to_owned()
}

/// A `<font …></font>` with nothing in it goes.
fn remove_empty_font_tag(text: &str) -> String {
    let c = chars(text);
    let lower: Vec<char> = c.iter().map(char::to_ascii_lowercase).collect();
    let Some(start) = index_of(&lower, &chars("<font "), 0) else {
        return text.to_owned();
    };
    let Some(end) = index_of(&lower, &chars("</font>"), start).filter(|e| *e > start) else {
        return text.to_owned();
    };
    if last_index_of(&c[..end], &['<'], end) != Some(start) || end < 2 {
        return text.to_owned();
    }
    let last_two = string(&c[end - 2..end]);
    if !last_two.trim_end().ends_with('>') {
        return text.to_owned();
    }
    let mut t = format!("{}{}", string(&c[..start]), string(&c[end + 7..]));
    if last_two.ends_with(' ') {
        t = format!("{} {}", slice(&t, 0, start), from(&t, start));
    }
    collapse_spaces(&t)
}
