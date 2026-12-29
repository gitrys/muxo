//! Reads from the head of a Matroska file how long it must be (D226), without mkvmerge: it reads a
//! file that ends early as if it were complete, and writes a shortened film without a word.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::AppError;

/// Element IDs of the top level, with their length markers as they stand in the file.
const EBML_HEADER: u32 = 0x1A45_DFA3;
const SEGMENT: u32 = 0x1853_8067;
const VOID: u32 = 0xEC;

/// Refuses `file` when it is shorter than it says itself: still being copied, or a copy or download
/// that broke off. Files that say nothing (another format, a live recording of unknown size) and
/// files that cannot be read here pass; mkvmerge gives the reason for the latter.
pub fn check_complete(file: &Path) -> Result<(), AppError> {
    let Ok(mut reader) = File::open(file) else {
        return Ok(());
    };
    let Some(expected) = expected_size(&mut reader) else {
        return Ok(());
    };
    let Ok(there) = reader.metadata().map(|m| m.len()) else {
        return Ok(());
    };
    if there >= expected {
        return Ok(());
    }
    let name = file
        .file_name()
        .map_or_else(|| file.to_string_lossy(), |n| n.to_string_lossy());
    Err(AppError::InvalidState(format!(
        "{name} is incomplete: {} are there. Nothing was written. Is it still being copied? \
         Re-analyse it once it is complete, or copy it again.",
        part_text(there, expected)
    )))
}

/// Where the Segment, which holds the whole film, ends by its own size; `None` when the file is not
/// Matroska or gives no size.
fn expected_size(reader: &mut (impl Read + Seek)) -> Option<u64> {
    let mut at = 0;
    let mut first = true;
    // The header, then the Segment; only padding may stand between them.
    loop {
        reader.seek(SeekFrom::Start(at)).ok()?;
        let id = element_id(reader)?;
        let size = element_size(reader);
        let start = reader.stream_position().ok()?;
        match id {
            SEGMENT if !first => return start.checked_add(size?),
            EBML_HEADER if first => {}
            VOID if !first => {}
            _ => return None,
        }
        first = false;
        at = start.checked_add(size?)?;
    }
}

fn byte(reader: &mut impl Read) -> Option<u8> {
    let mut one = [0];
    reader.read_exact(&mut one).ok()?;
    Some(one[0])
}

fn element_id(reader: &mut impl Read) -> Option<u32> {
    let first = byte(reader)?;
    let mut id = u32::from(first);
    // One to four bytes, by the leading zeros of the first.
    for _ in 0..first.leading_zeros() {
        id = id.checked_mul(256)? | u32::from(byte(reader)?);
    }
    Some(id)
}

/// The size of an element: one to eight bytes by the leading zeros of the first, whose marker bit
/// does not count. `None` when it is unknown, which all ones mean.
fn element_size(reader: &mut impl Read) -> Option<u64> {
    let first = byte(reader)?;
    let more = first.leading_zeros();
    if more > 7 {
        return None;
    }
    let mut size = u64::from(first) & ((1 << (7 - more)) - 1);
    for _ in 0..more {
        size = (size << 8) | u64::from(byte(reader)?);
    }
    (size != (1 << (7 * (more + 1))) - 1).then_some(size)
}

/// "3.1 of 7.4 GB", counted as the window counts sizes; in MB below one GB, and in bytes where both
/// would read the same.
fn part_text(there: u64, expected: u64) -> String {
    const MB: u64 = 1024 * 1024;
    const GB: u64 = 1024 * MB;
    let (unit, name) = if expected >= GB {
        (GB, "GB")
    } else {
        (MB, "MB")
    };
    let text = |bytes: u64| format!("{:.1}", bytes as f64 / unit as f64);
    if text(there) == text(expected) {
        format!("{there} of {expected} bytes")
    } else {
        format!("{} of {} {name}", text(there), text(expected))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    /// An EBML header of three bytes, then `rest`.
    fn matroska(rest: &[u8]) -> Option<u64> {
        let mut bytes = vec![0x1A, 0x45, 0xDF, 0xA3, 0x83, 1, 2, 3];
        bytes.extend_from_slice(rest);
        expected_size(&mut Cursor::new(bytes))
    }

    #[test]
    fn the_segment_says_where_the_file_ends() {
        // One size byte, and the eight of a real file.
        assert_eq!(matroska(&[0x18, 0x53, 0x80, 0x67, 0x85]), Some(13 + 5));
        let eight = [0x18, 0x53, 0x80, 0x67, 1, 0, 0, 1, 0, 0, 0, 0];
        assert_eq!(matroska(&eight), Some(20 + (1 << 32)));
        // Padding before it.
        let padded = [0xEC, 0x82, 0, 0, 0x18, 0x53, 0x80, 0x67, 0x85];
        assert_eq!(matroska(&padded), Some(17 + 5));
    }

    #[test]
    fn without_a_size_nothing_is_said() {
        // Unknown size of a live recording, in one byte and in eight.
        assert_eq!(matroska(&[0x18, 0x53, 0x80, 0x67, 0xFF]), None);
        let eight = [0x18, 0x53, 0x80, 0x67, 1, 255, 255, 255, 255, 255, 255, 255];
        assert_eq!(matroska(&eight), None);
        // Another element, another format, an empty or a cut head.
        assert_eq!(matroska(&[0x42, 0x86, 0x81, 1]), None);
        assert_eq!(matroska(&[0x18, 0x53]), None);
        for other in [&b"\0\0\0\x20ftypisom"[..], b"RIFF", b"", &[0; 16]] {
            assert_eq!(expected_size(&mut Cursor::new(other)), None);
        }
        assert_eq!(
            expected_size(&mut Cursor::new([0x18, 0x53, 0x80, 0x67, 0x85])),
            None
        );
    }

    #[test]
    fn the_part_there_is_named_in_a_unit_that_tells() {
        assert_eq!(part_text(3 << 30, 15 << 29), "3.0 of 7.5 GB");
        assert_eq!(part_text(1 << 18, 3 << 19), "0.2 of 1.5 MB");
        assert_eq!(
            part_text(7_400_000_000, 7_400_000_100),
            "7400000000 of 7400000100 bytes"
        );
    }
}
