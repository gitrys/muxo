//! Reading and writing SubRip (SRT) as the HI removal needs it (D66): cues with their times and
//! text; written back with new numbers. Lenient like the old app's parser: a block without a
//! number or a time line is skipped, a byte order mark and CR line ends are fine.

/// One cue; the times stay as written ("00:00:01,000").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cue {
    pub start: String,
    pub end: String,
    /// Lines joined with "\n".
    pub text: String,
}

/// The cues of an SRT text.
pub fn parse(content: &str) -> Vec<Cue> {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let normalized = content.replace("\r\n", "\n").replace('\r', "\n");
    let mut cues = Vec::new();
    for block in blocks(&normalized) {
        let lines: Vec<&str> = block.trim().split('\n').collect();
        if lines.len() < 2 {
            continue;
        }
        // The number only has to start the line, as parseInt took it.
        let number = lines[0].trim_start();
        if !number.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let time = lines[1];
        let arrow = if time.contains("-->") { "-->" } else { "—>" };
        let Some((start, rest)) = time.split_once(arrow) else {
            continue;
        };
        let end = rest.split_whitespace().next().unwrap_or("");
        cues.push(Cue {
            start: start.trim().to_owned(),
            end: end.to_owned(),
            text: lines[2..].join("\n"),
        });
    }
    cues
}

/// The text split at runs of empty lines ("\n\n+").
fn blocks(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("\n\n") {
        out.push(&rest[..at]);
        rest = rest[at..].trim_start_matches('\n');
    }
    out.push(rest);
    out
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
                    text: "Hello.\nSecond line.".to_owned()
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
            "1\n00:00:01,000 --> 00:00:02,500\nHello.\nSecond line.\n\n\
             2\n00:00:03,000 --> 00:00:04,000\n<i>Hi.</i>\n"
        );
        assert_eq!(serialize(&[]), "");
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
