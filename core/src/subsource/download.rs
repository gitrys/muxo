//! Downloading a SubSource result (D194): `/subtitles/<id>/download` gives a ZIP, which goes into
//! the store of downloads as SubDL's archives do ([`crate::subdl::Subdl::download_with`]), with the
//! key `subsource:<id>`.

use crate::AppError;
use crate::subdl::download::{MAX_DOWNLOAD_BYTES, too_large};

use super::{SERVICE, SubSource};

/// The id of a result link `subsource:<digits>`, or why it is none.
pub fn id_of(url: &str) -> Result<u32, AppError> {
    url.strip_prefix("subsource:")
        .filter(|id| !id.is_empty() && id.len() <= 10 && id.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|id| id.parse().ok())
        .ok_or_else(|| AppError::InvalidInput("This is no SubSource result.".to_owned()))
}

/// Whether a redirect of a download stays with SubSource: `https`, a host of `subsource.net`, no
/// user and no port. Only then does Muxo follow it (without the key).
pub fn is_subsource_link(link: &str) -> bool {
    let Some(rest) = link.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if host.contains('@') || host.contains(':') {
        return false;
    }
    let host = host.to_ascii_lowercase();
    host == "subsource.net" || host.ends_with(".subsource.net")
}

impl SubSource {
    /// Downloads the ZIP of the result `url` for the store of downloads.
    pub fn fetch_file(&self, url: &str) -> Result<Vec<u8>, AppError> {
        let id = id_of(url)?;
        let key = self.keyed.key()?;
        let answer = self.transport.download(id, &key);
        match &answer {
            Ok((status, _)) => log::debug!("SubSource download {id}: HTTP {status}"),
            Err(e) => log::warn!("SubSource download {id}: {e}"),
        }
        let (status, bytes) = answer?;
        match status {
            200..=299 => {}
            401 | 403 => return Err(SERVICE.rejected()),
            404 | 410 => {
                return Err(AppError::InvalidInput(
                    "SubSource no longer has this subtitle.".to_owned(),
                ));
            }
            429 => return Err(SERVICE.too_many()),
            status => {
                return Err(AppError::ToolFailed(format!(
                    "SubSource answered HTTP {status} to the download. Try again later."
                )));
            }
        }
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_DOWNLOAD_BYTES {
            return Err(too_large());
        }
        if !bytes.starts_with(b"PK") {
            return Err(AppError::ToolFailed(
                "SubSource sent no ZIP for this subtitle. Try again later.".to_owned(),
            ));
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_of_links() {
        assert_eq!(id_of("subsource:12345").unwrap(), 12345);
        assert!(id_of("subsource:").is_err());
        assert!(id_of("subsource:12a").is_err());
        assert!(id_of("subsource:../x").is_err());
        assert!(id_of("opensubtitles:1").is_err());
        assert!(id_of("subsource:99999999999").is_err());
    }

    #[test]
    fn redirects_only_to_subsource() {
        assert!(is_subsource_link("https://subsource.net/x.zip"));
        assert!(is_subsource_link("https://cdn.SubSource.net/a/b.zip?t=1"));
        assert!(!is_subsource_link("http://subsource.net/x.zip"));
        assert!(!is_subsource_link("https://subsource.net.evil.com/x"));
        assert!(!is_subsource_link("https://evilsubsource.net/x"));
        assert!(!is_subsource_link("https://user@subsource.net/x"));
        assert!(!is_subsource_link("https://subsource.net:8443/x"));
    }
}
