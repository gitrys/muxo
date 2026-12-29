//! What the four subtitle services share (D249): their key, the cache of their searches, the texts
//! of their errors, reading their JSON and talking to them ([`http`]). How each one searches stays
//! with the service.

mod cache;
pub mod http;

use std::sync::Arc;

use serde_json::Value;

use crate::AppError;
use crate::db::Db;
use crate::secrets::{KeyStatus, Secrets};
use crate::subdl::{Reference, SeasonReference, SubdlQuery, SubdlResult};
use crate::tmdb::ApiKey;

use cache::Cache;
pub(crate) use cache::cache_migrations;

/// One service: its name and what its messages say.
#[derive(Debug)]
pub struct Service {
    /// As it writes itself; also the name of its page in Settings.
    pub name: &'static str,
    /// The table of its cache.
    pub table: &'static str,
    /// Where its key is found, after "does not accept this key.".
    pub key_from: &'static str,
    /// It answered 429.
    pub too_many: &'static str,
}

impl Service {
    /// It could not be reached. The reason of a failed request can hold the whole URL: with a
    /// secret in it, it is left out.
    pub fn unreachable(&self, what: &str, reason: &str, secrets: &[&str]) -> AppError {
        let leaks = reason.contains("api_key") || secrets.iter().any(|s| reason.contains(s));
        let reason = if leaks { "the request failed" } else { reason };
        AppError::ToolFailed(format!(
            "{} is not reachable ({what}): {reason}. Check the internet connection and try again.",
            self.name
        ))
    }

    pub fn rejected(&self) -> AppError {
        AppError::InvalidState(format!(
            "{0} rejected the API key. Check it under Settings › {0}.",
            self.name
        ))
    }

    pub fn too_many(&self) -> AppError {
        AppError::ToolFailed(self.too_many.to_owned())
    }

    pub fn unreadable(&self) -> AppError {
        AppError::ToolFailed(format!(
            "{} sent an answer Muxo cannot read. Try again later.",
            self.name
        ))
    }

    /// It answered with an error of its own (HTTP 5xx).
    pub fn failing(&self, status: u16) -> AppError {
        AppError::ToolFailed(format!(
            "{} answered HTTP {status}. Try again later.",
            self.name
        ))
    }

    /// A key as typed, or why it cannot be one.
    pub fn typed_key(&self, input: &str) -> Result<ApiKey, AppError> {
        let input = input.trim();
        if input.is_empty() || input.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(AppError::InvalidInput(format!(
                "Paste the {} API key without spaces.",
                self.name
            )));
        }
        ApiKey::new(input)
    }

    /// The service refused the key just typed.
    pub fn key_refused(&self) -> AppError {
        AppError::InvalidInput(format!(
            "{} does not accept this key. {}",
            self.name, self.key_from
        ))
    }

    /// What the HTTP `status` of a request says about the key it was sent to check.
    pub fn key_accepted(&self, status: u16) -> Result<(), AppError> {
        match status {
            200..=299 => Ok(()),
            401 | 403 => Err(self.key_refused()),
            429 => Err(self.too_many()),
            status => Err(AppError::ToolFailed(format!(
                "{} answered HTTP {status} when checking the key. Try again later.",
                self.name
            ))),
        }
    }

    /// Writes down how a request went, never its URL or the key.
    pub fn logged<T>(
        &self,
        what: &str,
        answer: Result<(u16, T), AppError>,
    ) -> Result<(u16, T), AppError> {
        match &answer {
            Ok((status, _)) => log::debug!("{} {what}: HTTP {status}", self.name),
            Err(e) => log::warn!("{} {what}: {e}", self.name),
        }
        answer
    }
}

/// A service's key and the searches cached with it.
pub struct Keyed {
    pub service: &'static Service,
    pub secrets: Secrets,
    pub cache: Cache,
}

impl Keyed {
    pub fn new(service: &'static Service, db: Option<Arc<Db>>, secrets: Secrets) -> Keyed {
        Keyed {
            service,
            secrets,
            cache: Cache::new(service, db),
        }
    }

    /// The key, or that there is none.
    pub fn key(&self) -> Result<ApiKey, AppError> {
        self.secrets.key().ok_or_else(|| {
            AppError::InvalidState(format!(
                "No {0} key: add it under Settings › {0}.",
                self.service.name
            ))
        })
    }

    /// Keeps a checked key and empties the cache: another key can be another account.
    pub fn keep(&self, key: ApiKey) -> Result<KeyStatus, AppError> {
        let status = self.secrets.set_key(key)?;
        self.cache.clear();
        Ok(status)
    }
}

/// A subtitle service as the window uses it.
pub trait OnlineService: Send + Sync {
    fn keyed(&self) -> &Keyed;

    /// Checks `input` with the service, keeps it and empties the cache. The key never goes back
    /// to the window.
    fn set_key(&self, input: &str) -> Result<KeyStatus, AppError>;

    /// A search for the listed file of `reference` (or none), from the cache unless `refresh`:
    /// "fits" against its name.
    fn search_for(
        &self,
        query: &SubdlQuery,
        reference: Option<&Reference>,
        refresh: bool,
        now_ms: i64,
    ) -> Result<SubdlResult, AppError>;

    /// A search for the listed episodes of one season (P7a): each result says which of them it
    /// covers and fits.
    fn search_for_season(
        &self,
        query: &SubdlQuery,
        season: &SeasonReference,
        refresh: bool,
        now_ms: i64,
    ) -> Result<SubdlResult, AppError>;

    fn name(&self) -> &'static str {
        self.keyed().service.name
    }

    fn status(&self) -> KeyStatus {
        self.keyed().secrets.status()
    }

    /// The key itself, for a backup with keys and for taking one from it (D201).
    fn secrets(&self) -> &Secrets {
        &self.keyed().secrets
    }

    /// Forgets the key (keyring and session) and empties the cache.
    fn remove_key(&self) -> Result<KeyStatus, AppError> {
        let status = self.keyed().secrets.remove_key()?;
        self.clear_cache();
        Ok(status)
    }

    fn clear_cache(&self) {
        self.keyed().cache.clear();
    }

    fn cache_size(&self) -> u32 {
        self.keyed().cache.len()
    }
}

// --- Reading JSON -------------------------------------------------------------------------------

/// A number sent as number or text.
pub(crate) fn number(value: Option<&Value>) -> Option<u32> {
    match value? {
        Value::Number(n) => n.as_u64().and_then(|n| u32::try_from(n).ok()),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// A text that says something, trimmed.
pub(crate) fn text(value: Option<&Value>) -> Option<String> {
    value?
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

pub(crate) fn flag(value: Option<&Value>) -> bool {
    value.and_then(Value::as_bool) == Some(true)
}

pub(crate) fn invalid(message: &str) -> AppError {
    AppError::InvalidInput(message.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    static SERVICE: Service = Service {
        name: "Test",
        table: "subdl_cache",
        key_from: "test.example",
        too_many: "Too many requests.",
    };

    #[test]
    fn a_network_error_never_holds_the_key() {
        let said = |reason: &str| {
            SERVICE
                .unreachable("/subtitles", reason, &["abc123secret", "tok.en"])
                .to_string()
        };
        assert!(!said("bad abc123secret").contains("abc123secret"));
        assert!(!said("bad tok.en").contains("tok.en"));
        // An address with the key in it is left out whole, however the key is written in it.
        assert!(!said("io: https://x.example/a?film_name=A&api_key=abc%31").contains("film_name"));
        assert!(said("connection refused").contains("connection refused"));
    }
}
