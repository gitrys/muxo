//! Reading a subtitle in its character set.

/// windows-1252 bytes 0x80–0x9F; the others are the same as in Latin-1.
const CP1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{81}', '\u{201A}', '\u{192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{2C6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\u{8D}', '\u{17D}', '\u{8F}',
    '\u{90}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{2DC}', '\u{2122}', '\u{161}', '\u{203A}', '\u{153}', '\u{9D}', '\u{17E}', '\u{178}',
];

/// The text of a subtitle copy in the character set Muxo noted for it (D34): UTF-8 (also with a
/// byte order mark), windows-1252, or UTF-16 with a byte order mark (`None`).
pub fn decode(bytes: &[u8], charset: Option<&str>) -> String {
    let utf16 = |bytes: &[u8], le: bool| {
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| {
                if le {
                    u16::from_le_bytes(*pair)
                } else {
                    u16::from_be_bytes(*pair)
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return utf16(rest, true);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return utf16(rest, false);
    }
    match charset {
        Some(cs) if cs.eq_ignore_ascii_case("windows-1252") => bytes
            .iter()
            .map(|&b| match b {
                0x80..=0x9F => CP1252_HIGH[usize::from(b - 0x80)],
                _ => char::from(b),
            })
            .collect(),
        _ => {
            let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
            String::from_utf8_lossy(bytes).into_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_is_read_in_its_character_set() {
        assert_eq!(
            decode(b"\xEF\xBB\xBFGr\xC3\xBC\xC3\x9Fe", Some("UTF-8")),
            "Grüße"
        );
        assert_eq!(
            decode(b"Gr\xFC\xDFe \x80 \x93x\x94", Some("windows-1252")),
            "Grüße € “x”"
        );
        assert_eq!(decode(&[0xFF, 0xFE, b'H', 0, b'i', 0], None), "Hi");
        assert_eq!(decode(&[0xFE, 0xFF, 0, b'H', 0, b'i'], None), "Hi");
    }
}
