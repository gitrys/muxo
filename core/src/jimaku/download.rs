//! Downloading a Jimaku file (D195): a ZIP goes into the store of downloads as SubDL's archives do
//! ([`crate::subdl::Subdl::download_with`]); a single subtitle (`.srt`, `.ass`, `.ssa`, `.vtt`) is
//! put in a ZIP of its own first, so the store, "Add to file" and "Export…" take it unchanged.
//! RAR and 7z archives need 7-Zip, which Muxo does not call for them yet: it says so.

use std::io::{Cursor, Write};

use crate::AppError;
use crate::subdl::download::{MAX_DOWNLOAD_BYTES, too_large};

use super::{Jimaku, rejected, too_many};

/// Whether `link` is a file on Jimaku: `https`, the host `jimaku.cc`, no user and no port.
pub fn is_jimaku_link(link: &str) -> bool {
    let Some(rest) = link.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    host.eq_ignore_ascii_case("jimaku.cc") && rest.len() > host.len() + 1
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
    /// RAR or 7z: needs 7-Zip.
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
    /// the key goes with the request only when Jimaku asks for it (401 or 403).
    pub fn fetch_file(&self, url: &str) -> Result<Vec<u8>, AppError> {
        if !is_jimaku_link(url) {
            return Err(AppError::InvalidInput("This is no Jimaku file.".to_owned()));
        }
        let name = file_name_of(url)
            .ok_or_else(|| AppError::InvalidInput("This is no Jimaku file.".to_owned()))?;
        let kind = kind_of(&name);
        match kind {
            Kind::Archive => {
                return Err(AppError::InvalidState(format!(
                    "Muxo cannot open {name} yet: RAR and 7z archives need 7-Zip. Download it on jimaku.cc and add the subtitle with “Add subtitle…”."
                )));
            }
            Kind::Other => {
                return Err(AppError::InvalidInput(format!(
                    "{name} is no subtitle Muxo can take (SRT, ASS, SSA, VTT or a ZIP)."
                )));
            }
            Kind::Subtitle | Kind::Zip => {}
        }
        let mut answer = self.transport.download(url, None);
        if matches!(answer, Ok((401 | 403, _))) {
            let key = self.key()?;
            answer = self.transport.download(url, Some(&key));
        }
        match &answer {
            Ok((status, _)) => log::debug!("Jimaku download: HTTP {status}"),
            Err(e) => log::warn!("Jimaku download: {e}"),
        }
        let (status, bytes) = answer?;
        match status {
            200..=299 => {}
            401 | 403 => return Err(rejected()),
            404 | 410 => {
                return Err(AppError::InvalidInput(
                    "Jimaku no longer has this file.".to_owned(),
                ));
            }
            429 => return Err(too_many()),
            status => {
                return Err(AppError::ToolFailed(format!(
                    "Jimaku answered HTTP {status} to the download. Try again later."
                )));
            }
        }
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_DOWNLOAD_BYTES {
            return Err(too_large());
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
