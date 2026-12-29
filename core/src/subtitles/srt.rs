//! Reading and writing SubRip (SRT) as the HI removal needs it (D66): cues with their times and
//! text; written back with new numbers. Lenient like mkvmerge: separating lines may hold white
//! space, a cue may hold empty lines, a byte order mark and CR line ends are fine.

/// One cue; the times stay as written ("00:00:01,000").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cue {
    pub start: String,
    pub end: String,
    /// Lines joined with "\n".
    pub text: String,
}

/// The cues of an SRT text. As mkvmerge reads it (D236): a cue starts after a line that is empty or
/// only white space; what follows such a line without starting a cue is still text of the cue
/// before.
pub fn parse(content: &str) -> Vec<Cue> {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let normalized = content.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mut cues: Vec<Cue> = Vec::new();
    let mut after_blank = true;
    let mut i = 0;
    while i < lines.len() {
        let header = after_blank.then(|| cue_header(&lines[i..])).flatten();
        after_blank = lines[i].trim().is_empty();
        if let Some((cue, taken)) = header {
            cues.push(cue);
            i += taken;
            continue;
        }
        if let Some(cue) = cues.last_mut() {
            cue.text.push_str(lines[i]);
            cue.text.push('\n');
        }
        i += 1;
    }
    for cue in &mut cues {
        cue.text.truncate(cue.text.trim_end().len());
    }
    cues
}

/// The cue whose number and time line `lines` start with, still without text, and how many lines
/// that took. The number only has to start its line, as parseInt took it.
fn cue_header(lines: &[&str]) -> Option<(Cue, usize)> {
    let digit_first = |line: &&str| line.trim_start().starts_with(|c: char| c.is_ascii_digit());
    lines.first().filter(|line| digit_first(line))?;
    let time = lines.get(1)?;
    let (start, rest) = time.split_once("-->").or_else(|| time.split_once("—>"))?;
    let cue = Cue {
        start: start.trim().to_owned(),
        end: rest.split_whitespace().next().unwrap_or("").to_owned(),
        text: String::new(),
    };
    Some((cue, 2))
}

/// The cues as SRT, numbered from 1, ending in one line break.
pub fn serialize(cues: &[Cue]) -> String {
    let mut out = String::new();
    for (n, cue) in cues.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            n + 1,
            cue.start,
            cue.end,
            cue.text.replace("\r\n", "\n")
        ));
    }
    let trimmed = out.trim_end_matches('\n');
    if trimmed.is_empty() {
        String::new()
    } else {
        format!("{trimmed}\n")
    }
}

/// `text` without HTML-like tags ("<i>") and `{…}` blocks, for the checks below.
fn without_tags(text: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let close = match chars[i] {
            // "<[^>]+>": at least one character inside.
            '<' => chars[i + 1..]
                .iter()
                .position(|c| *c == '>')
                .filter(|at| *at > 0),
            // "\{[^}]*\}"
            '{' => chars[i + 1..].iter().position(|c| *c == '}'),
            _ => None,
        };
        match close {
            Some(at) => i += at + 2,
            None => {
                out.push(chars[i]);
                i += 1;
            }
        }
    }
    out
}

/// True if nothing but tags and white space is left.
pub fn is_empty_text(text: &str) -> bool {
    without_tags(text).trim().is_empty()
}

/// True if nothing readable is left once tags and music symbols are gone.
pub fn is_music_only_text(text: &str) -> bool {
    without_tags(text).replace(['♪', '♫'], "").trim().is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cues_read_back_with_new_numbers() {
        let text = "\u{feff}7\r\n00:00:01,000 --> 00:00:02,500\r\nHello.\r\nSecond line.\r\n\r\n\r\n\
                    x\r\nno cue\r\n\r\n\
                    9\r\n00:00:03,000 --> 00:00:04,000 X1:0\r\n<i>Hi.</i>\r\n";
        let cues = parse(text);
        assert_eq!(
            cues,
            [
                Cue {
                    start: "00:00:01,000".to_owned(),
                    end: "00:00:02,500".to_owned(),
                    text: "Hello.\nSecond line.\n\n\nx\nno cue".to_owned()
                },
                Cue {
                    start: "00:00:03,000".to_owned(),
                    end: "00:00:04,000".to_owned(),
                    text: "<i>Hi.</i>".to_owned()
                },
            ]
        );
        assert_eq!(
            serialize(&cues),
            "1\n00:00:01,000 --> 00:00:02,500\nHello.\nSecond line.\n\n\nx\nno cue\n\n\
             2\n00:00:03,000 --> 00:00:04,000\n<i>Hi.</i>\n"
        );
        assert_eq!(serialize(&[]), "");
    }

    /// D236: as mkvmerge reads the same text.
    #[test]
    fn separating_lines_may_hold_white_space_and_cues_empty_lines() {
        let text = "1\n00:00:01,000 --> 00:00:02,000\nHello.\n \n\
                    2\n00:00:03,000 --> 00:00:04,000\nInner\n\nempty line\n\t\n\
                    3\n00:00:05,000 --> 00:00:06,000\n12\n\n \n\
                     4 \n00:00:07,000 --> 00:00:08,000\n\n\
                    5\n00:00:09,000 --> 00:00:10,000\nlast\n";
        let cues = parse(text);
        let texts: Vec<&str> = cues.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(texts, ["Hello.", "Inner\n\nempty line", "12", "", "last"]);
        assert_eq!(parse(&serialize(&cues)), cues);
        assert!(parse("no cue\n\nat all").is_empty());
    }

    #[test]
    fn empty_and_music_only_texts_are_told_apart() {
        assert!(is_empty_text(" <i></i> "));
        assert!(is_empty_text("{\\an8}"));
        assert!(!is_empty_text("♪"));
        assert!(is_music_only_text("<i>♪ ♫</i>"));
        assert!(!is_music_only_text("♪ la la ♪"));
    }
}
