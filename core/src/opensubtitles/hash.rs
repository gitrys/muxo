//! The OpenSubtitles hash of a video (D187): its size plus every 64-bit little-endian word of
//! its first and last 64 KiB, wrapping, as 16 lower-case hex digits. Only these 128 KiB are read.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

/// How much of each end of the file the hash reads.
const CHUNK: u64 = 64 * 1024;

/// The hash of the file at `path`; `None` for a file shorter than 64 KiB, which has none.
pub fn moviehash(path: &Path) -> io::Result<Option<String>> {
    let mut file = File::open(path)?;
    let size = file.metadata()?.len();
    if size < CHUNK {
        return Ok(None);
    }
    let mut hash = size;
    let mut add = |file: &mut File, from: u64| -> io::Result<()> {
        file.seek(SeekFrom::Start(from))?;
        let mut buffer = vec![0u8; 64 * 1024];
        file.read_exact(&mut buffer)?;
        for word in buffer.chunks_exact(8) {
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(word);
            hash = hash.wrapping_add(u64::from_le_bytes(bytes));
        }
        Ok(())
    };
    add(&mut file, 0)?;
    add(&mut file, size - CHUNK)?;
    Ok(Some(format!("{hash:016x}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file of `bytes` in a folder of its own, removed by the caller.
    fn file(name: &str, bytes: &[u8]) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir =
            std::env::temp_dir().join(format!("muxo-test-oshash-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("video.mkv");
        std::fs::write(&path, bytes).unwrap();
        (dir, path)
    }

    #[test]
    fn a_short_file_has_no_hash() {
        let (dir, path) = file("short", &[1u8; 1000]);
        assert_eq!(moviehash(&path).unwrap(), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_hash_is_size_plus_both_ends() {
        // 200 KiB: the first 64 KiB are 1s, the middle 2s (never read), the last 64 KiB 3s.
        let mut bytes = vec![2u8; 200 * 1024];
        bytes[..64 * 1024].fill(1);
        let len = bytes.len();
        bytes[len - 64 * 1024..].fill(3);
        let (dir, path) = file("ends", &bytes);
        let words = 8 * 1024u64;
        let expected = (200 * 1024u64)
            .wrapping_add(words.wrapping_mul(0x0101_0101_0101_0101))
            .wrapping_add(words.wrapping_mul(0x0303_0303_0303_0303));
        assert_eq!(moviehash(&path).unwrap(), Some(format!("{expected:016x}")));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_file_of_exactly_64_kib_counts_its_bytes_twice() {
        let (dir, path) = file("exact", &vec![0u8; 64 * 1024]);
        assert_eq!(
            moviehash(&path).unwrap(),
            Some(format!("{:016x}", 64 * 1024))
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
