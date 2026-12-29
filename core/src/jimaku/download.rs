//! Downloading a Jimaku file (D195): a ZIP goes into the store of downloads as SubDL's archives do
//! ([`crate::subdl::Subdl::download_with`]); a single subtitle (`.srt`, `.ass`, `.ssa`, `.vtt`) is
//! put in a ZIP of its own first, so the store, "Add to file" and "Export…" take it unchanged.
//! A RAR or 7z archive is opened with 7-Zip, Muxo's optional tool (D61), and its subtitles are
//! put in a ZIP the same way (D197); without 7-Zip Muxo says where to get it.

use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use crate::AppError;
use crate::subdl::download::{MAX_DOWNLOAD_BYTES, too_large};
use crate::tools::SevenZipForDownloads;

use super::{Jimaku, SERVICE};

/// Whether `link` is a file on Jimaku: `https`, the host `jimaku.cc`, no user and no port.
pub fn is_jimaku_link(link: &str) -> bool {
    let Some(rest) = link.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    host.eq_ignore_ascii_case("jimaku.cc") && rest.len() > host.len() + 1
}

/// The page of the Jimaku entry a file link belongs to (`https://jimaku.cc/entry/<id>`), to open
/// it in the browser when Muxo cannot take the file (D198); `None` for any other link.
pub fn entry_page(link: &str) -> Option<String> {
    if !is_jimaku_link(link) {
        return None;
    }
    let path = link.strip_prefix("https://")?.split(['?', '#']).next()?;
    let mut parts = path.split('/');
    let _host = parts.next()?;
    let (Some("entry"), Some(id)) = (parts.next(), parts.next()) else {
        return None;
    };
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        .then(|| format!("https://jimaku.cc/entry/{id}"))
}

/// The file name at the end of a link, percent-decoded; `None` for one that is not UTF-8 or names
/// a folder.
pub fn file_name_of(link: &str) -> Option<String> {
    let path = link.split(['?', '#']).next()?;
    let last = path.rsplit('/').next().filter(|n| !n.is_empty())?;
    let bytes = last.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(hex) = last.get(i + 1..i + 3)
            && let Ok(byte) = u8::from_str_radix(hex, 16)
        {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    let name = String::from_utf8(out).ok()?;
    // A name, not a path: the store writes it into a folder of its own.
    (!name.contains(['/', '\\']) && name != "." && name != "..").then_some(name)
}

/// What a file is, by its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Subtitle,
    Zip,
    /// RAR or 7z: opened with 7-Zip.
    Archive,
    Other,
}

fn kind_of(name: &str) -> Kind {
    let extension = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match extension.as_str() {
        "srt" | "ass" | "ssa" | "vtt" => Kind::Subtitle,
        "zip" => Kind::Zip,
        "rar" | "7z" => Kind::Archive,
        _ => Kind::Other,
    }
}

/// A folder of its own below the system's temporary folder, removed with everything in it when
/// dropped, also after an error.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Scratch, AppError> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("muxo-jimaku-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| {
            AppError::Io(format!(
                "A folder for the Jimaku archive could not be made: {e}"
            ))
        })?;
        Ok(Scratch(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            log::warn!("Removing {} failed: {e}", self.0.display());
        }
    }
}

/// The most subtitles taken from one archive (audit 2026-12-11 ta08 N2, D204): each costs a
/// 7-Zip start, and a crafted archive of 10,000 tiny files would keep one busy for an hour. Real
/// season packs hold a few dozen.
pub const MAX_ARCHIVE_SUBTITLES: usize = 500;

/// The format 7-Zip is told to read an archive as, from its name (D204): `rar` or `7z`.
fn archive_format(name: &str) -> &'static str {
    if name.to_ascii_lowercase().ends_with(".rar") {
        "rar"
    } else {
        "7z"
    }
}

/// The subtitles of a RAR or 7z archive `bytes` (named `name`), read with 7-Zip, in one ZIP with
/// their paths inside the archive. Only text subtitles are taken; an archive without one says so.
/// The archive is listed once and read only as the format its name says; each subtitle is one
/// more 7-Zip start, at most [`MAX_ARCHIVE_SUBTITLES`] (D204).
pub fn repack(name: &str, bytes: &[u8], seven_zip: &Path) -> Result<Vec<u8>, AppError> {
    let scratch = Scratch::new()?;
    let archive = scratch.0.join(name);
    std::fs::write(&archive, bytes)
        .map_err(|e| AppError::Io(format!("The Jimaku archive could not be stored: {e}")))?;
    let format = archive_format(name);
    let entries = crate::folders::archive::seven_zip_files(seven_zip, &archive, format)?;
    let subtitles: Vec<_> = entries
        .iter()
        .filter(|e| kind_of(&e.name) == Kind::Subtitle)
        .collect();
    if subtitles.len() > MAX_ARCHIVE_SUBTITLES {
        return Err(AppError::InvalidInput(format!(
            "{name} holds {} subtitles, more than Muxo takes from one archive ({MAX_ARCHIVE_SUBTITLES}). Download it on jimaku.cc and add the subtitles you need with “Add subtitle…”.",
            subtitles.len()
        )));
    }
    let failed = |e: &dyn std::fmt::Display| {
        AppError::ToolFailed(format!("The Jimaku archive could not be repacked: {e}"))
    };
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut total = 0u64;
    for entry in &subtitles {
        let data = crate::folders::archive::read_seven_zip_listed(
            seven_zip,
            &archive,
            entry,
            Some(format),
        )?;
        total += data.len() as u64;
        if total > MAX_DOWNLOAD_BYTES {
            return Err(too_large());
        }
        writer
            .start_file(entry.name.as_str(), options)
            .map_err(|e| failed(&e))?;
        writer.write_all(&data).map_err(|e| failed(&e))?;
    }
    if subtitles.is_empty() {
        return Err(AppError::InvalidInput(format!(
            "{name} holds no subtitle Muxo can take (SRT, ASS, SSA or VTT)."
        )));
    }
    Ok(writer.finish().map_err(|e| failed(&e))?.into_inner())
}

/// One file in a ZIP of its own.
pub fn zip_one(name: &str, bytes: &[u8]) -> Result<Vec<u8>, AppError> {
    let failed = |e: &dyn std::fmt::Display| {
        AppError::ToolFailed(format!("The Jimaku file could not be stored: {e}"))
    };
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(name, options).map_err(|e| failed(&e))?;
    writer.write_all(bytes).map_err(|e| failed(&e))?;
    Ok(writer.finish().map_err(|e| failed(&e))?.into_inner())
}

impl Jimaku {
    /// Downloads the file `url` for the store of downloads, as a ZIP. Jimaku's files are public:
    /// the key goes with the request only when Jimaku asks for it (401 or 403). A RAR or 7z
    /// archive needs `seven_zip` and is repacked ([`repack`]).
    pub fn fetch_file(
        &self,
        url: &str,
        seven_zip: &SevenZipForDownloads,
    ) -> Result<Vec<u8>, AppError> {
        if !is_jimaku_link(url) {
            return Err(AppError::InvalidInput("This is no Jimaku file.".to_owned()));
        }
        let name = file_name_of(url)
            .ok_or_else(|| AppError::InvalidInput("This is no Jimaku file.".to_owned()))?;
        let kind = kind_of(&name);
        match kind {
            Kind::Archive if *seven_zip == SevenZipForDownloads::Missing => {
                return Err(AppError::InvalidState(format!(
                    "{name} is a RAR or 7z archive, which opens with 7-Zip: install it (Settings › Tools), or download it on jimaku.cc and add the subtitle with “Add subtitle…”."
                )));
            }
            Kind::Archive if matches!(seven_zip, SevenZipForDownloads::TooOld(_)) => {
                return Err(AppError::InvalidState(format!(
                    "{name} is a RAR or 7z archive, and the 7-Zip found is too old to open archives from others safely: update it (Settings › Tools), or download it on jimaku.cc and add the subtitle with “Add subtitle…”."
                )));
            }
            Kind::Other => {
                return Err(AppError::InvalidInput(format!(
                    "{name} is no subtitle Muxo can take (SRT, ASS, SSA, VTT or a ZIP)."
                )));
            }
            Kind::Subtitle | Kind::Zip | Kind::Archive => {}
        }
        let mut answer = self.transport.download(url, None);
        if matches!(answer, Ok((401 | 403, _))) {
            let key = self.keyed.key()?;
            answer = self.transport.download(url, Some(&key));
        }
        match &answer {
            Ok((status, _)) => log::debug!("Jimaku download: HTTP {status}"),
            Err(e) => log::warn!("Jimaku download: {e}"),
        }
        let (status, bytes) = answer?;
        match status {
            200..=299 => {}
            401 | 403 => return Err(SERVICE.rejected()),
            404 | 410 => {
                return Err(AppError::InvalidInput(
                    "Jimaku no longer has this file.".to_owned(),
                ));
            }
            429 => return Err(SERVICE.too_many()),
            status => {
                return Err(AppError::ToolFailed(format!(
                    "Jimaku answered HTTP {status} to the download. Try again later."
                )));
            }
        }
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_DOWNLOAD_BYTES {
            return Err(too_large());
        }
        if kind == Kind::Archive
            && let SevenZipForDownloads::Ready(seven_zip) = seven_zip
        {
            return repack(&name, &bytes, seven_zip);
        }
        if kind == Kind::Zip {
            if !bytes.starts_with(b"PK") {
                return Err(AppError::ToolFailed(
                    "Jimaku sent no ZIP for this file. Try again later.".to_owned(),
                ));
            }
            return Ok(bytes);
        }
        if bytes.is_empty() || bytes.starts_with(b"<!DOCTYPE") || bytes.starts_with(b"<html") {
            return Err(AppError::ToolFailed(
                "Jimaku sent a page instead of the subtitle. Try again later.".to_owned(),
            ));
        }
        zip_one(&name, &bytes)
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn the_entry_page_comes_only_from_a_jimaku_file_link() {
        assert_eq!(
            entry_page("https://jimaku.cc/entry/123/download/a%20b.rar").as_deref(),
            Some("https://jimaku.cc/entry/123")
        );
        assert_eq!(
            entry_page("https://jimaku.cc/entry/x1/download/a.rar"),
            None
        );
        assert_eq!(entry_page("https://jimaku.cc/api/entries/1"), None);
        assert_eq!(
            entry_page("https://example.com/entry/1/download/a.rar"),
            None
        );
        assert_eq!(entry_page("http://jimaku.cc/entry/1/download/a.rar"), None);
    }

    use super::*;

    #[test]
    fn only_files_on_jimaku() {
        assert!(is_jimaku_link("https://jimaku.cc/entry/1/download/a.srt"));
        assert!(is_jimaku_link("https://JIMAKU.cc/entry/1/download/a.srt"));
        assert!(!is_jimaku_link("http://jimaku.cc/entry/1/download/a.srt"));
        assert!(!is_jimaku_link("https://jimaku.cc.evil.com/a.srt"));
        assert!(!is_jimaku_link("https://user@jimaku.cc/a.srt"));
        assert!(!is_jimaku_link("https://jimaku.cc:8443/a.srt"));
        assert!(!is_jimaku_link("https://jimaku.cc/"));
        assert!(!is_jimaku_link("/subtitle/1.zip"));
    }

    #[test]
    fn names_are_decoded_and_never_paths() {
        assert_eq!(
            file_name_of("https://jimaku.cc/entry/1/download/Frieren%20-%2005.ja.srt").as_deref(),
            Some("Frieren - 05.ja.srt")
        );
        assert_eq!(
            file_name_of("https://jimaku.cc/entry/1/download/%E8%91%AC%E9%80%81.ass?x=1")
                .as_deref(),
            Some("葬送.ass")
        );
        assert_eq!(
            file_name_of("https://jimaku.cc/entry/1/download/..%2F..%2Fx.srt"),
            None
        );
        assert_eq!(
            file_name_of("https://jimaku.cc/entry/1/download/%2E%2E"),
            None
        );
        assert_eq!(file_name_of("https://jimaku.cc/entry/1/"), None);
    }

    #[test]
    fn kinds_by_extension() {
        assert_eq!(kind_of("a.SRT"), Kind::Subtitle);
        assert_eq!(kind_of("a.ass"), Kind::Subtitle);
        assert_eq!(kind_of("a.zip"), Kind::Zip);
        assert_eq!(kind_of("a.rar"), Kind::Archive);
        assert_eq!(kind_of("a.7z"), Kind::Archive);
        assert_eq!(kind_of("a.exe"), Kind::Other);
        assert_eq!(kind_of("noextension"), Kind::Other);
    }

    #[test]
    fn a_single_file_becomes_a_zip_with_it() {
        let zip = zip_one(
            "Frieren - 05.srt",
            b"1\n00:00:01,000 --> 00:00:02,000\nhi\n",
        )
        .unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(zip)).unwrap();
        assert_eq!(archive.len(), 1);
        let mut file = archive.by_index(0).unwrap();
        assert_eq!(file.name().unwrap(), "Frieren - 05.srt");
        let mut text = String::new();
        std::io::Read::read_to_string(&mut file, &mut text).unwrap();
        assert!(text.contains("hi"));
    }
}
