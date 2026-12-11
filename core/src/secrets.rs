//! The API keys of TMDB (MVP 6, D29) and SubDL (D71): kept only in the system keyring (Windows
//! Credential Manager, Secret Service on Linux), never in SQLite, logs or the frontend (brief).
//! Without a keyring (e.g. WSL without gnome-keyring) a key counts for this session only, as the
//! user decided. The SSH keys of the servers (D51) are named entries in the same keyring
//! ([`SecretVault`]).

use std::sync::Mutex;

use serde::Serialize;
use specta::Type;

use crate::AppError;
use crate::tmdb::ApiKey;

const SERVICE: &str = "muxo";
const TMDB_USER: &str = "tmdb-api-key";
const SUBDL_USER: &str = "subdl-api-key";
const OPENSUBTITLES_USER: &str = "opensubtitles-api-key";
const OPENSUBTITLES_ACCOUNT: &str = "opensubtitles-account";
const SUBSOURCE_USER: &str = "subsource-api-key";
const JIMAKU_USER: &str = "jimaku-api-key";

/// Why the keyring could not be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// No keyring on this system (or it cannot be reached): fall back to the session.
    Unavailable(String),
    /// The keyring is there but refused the action.
    Failed(String),
}

/// Where the key lives. The app uses [`KeyringStore`]; tests use a stand-in.
pub trait SecretStore: Send + Sync {
    fn get(&self) -> Result<Option<String>, StoreError>;
    fn set(&self, value: &str) -> Result<(), StoreError>;
    fn delete(&self) -> Result<(), StoreError>;
}

/// One entry of the system keyring through the `keyring` crate, under the service "muxo".
pub struct KeyringStore {
    name: String,
}

impl KeyringStore {
    /// The entry of the TMDB key.
    pub fn tmdb() -> KeyringStore {
        KeyringStore::named(TMDB_USER)
    }

    /// The entry of the SubDL key (D71).
    pub fn subdl() -> KeyringStore {
        KeyringStore::named(SUBDL_USER)
    }

    /// The entry of the OpenSubtitles key (D187).
    pub fn opensubtitles() -> KeyringStore {
        KeyringStore::named(OPENSUBTITLES_USER)
    }

    /// The entry of the optional OpenSubtitles account, name and password as JSON (D187).
    pub fn opensubtitles_account() -> KeyringStore {
        KeyringStore::named(OPENSUBTITLES_ACCOUNT)
    }

    /// The entry of the SubSource key (D194).
    pub fn subsource() -> KeyringStore {
        KeyringStore::named(SUBSOURCE_USER)
    }

    /// The entry of the Jimaku key (D195).
    pub fn jimaku() -> KeyringStore {
        KeyringStore::named(JIMAKU_USER)
    }

    pub fn named(name: &str) -> KeyringStore {
        KeyringStore {
            name: name.to_owned(),
        }
    }

    fn entry(&self) -> Result<keyring::Entry, StoreError> {
        keyring::Entry::new(SERVICE, &self.name).map_err(store_error)
    }
}

/// Named entries of a keyring (D51): one per server for its SSH key. The app uses [`Keyring`];
/// tests use a stand-in.
pub trait SecretVault: Send + Sync {
    fn entry(&self, name: &str) -> Box<dyn SecretStore>;
}

/// The system keyring.
pub struct Keyring;

impl SecretVault for Keyring {
    fn entry(&self, name: &str) -> Box<dyn SecretStore> {
        Box::new(KeyringStore::named(name))
    }
}

fn store_error(e: keyring::Error) -> StoreError {
    match e {
        keyring::Error::NoDefaultStore
        | keyring::Error::NoStorageAccess(_)
        | keyring::Error::PlatformFailure(_) => StoreError::Unavailable(e.to_string()),
        other => StoreError::Failed(other.to_string()),
    }
}

impl SecretStore for KeyringStore {
    fn get(&self) -> Result<Option<String>, StoreError> {
        match self.entry()?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(store_error(e)),
        }
    }

    fn set(&self, value: &str) -> Result<(), StoreError> {
        self.entry()?.set_password(value).map_err(store_error)
    }

    fn delete(&self) -> Result<(), StoreError> {
        match self.entry()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(store_error(e)),
        }
    }
}

/// Where an API key is, for the settings page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum KeyState {
    None,
    /// In the system keyring: it stays across starts.
    Saved,
    /// No keyring: it counts until Muxo closes.
    Session,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct KeyStatus {
    pub state: KeyState,
    /// Why the key could not go to the keyring, or why it could not be read from it.
    pub note: Option<String>,
}

/// One API key (TMDB or SubDL), from the keyring or for this session only.
pub struct Secrets {
    store: Box<dyn SecretStore>,
    /// The service the key is for, in messages ("TMDB").
    service: &'static str,
    state: Mutex<(Option<ApiKey>, KeyStatus)>,
}

impl Secrets {
    /// Reads the saved TMDB key; see [`Secrets::load_for`].
    pub fn load(store: Box<dyn SecretStore>) -> Secrets {
        Secrets::load_for("TMDB", store)
    }

    /// Reads the saved key of `service`. A keyring that cannot be reached leaves no key, with a
    /// note.
    pub fn load_for(service: &'static str, store: Box<dyn SecretStore>) -> Secrets {
        let (key, status) = match store.get() {
            Ok(Some(value)) => match ApiKey::new(&value) {
                Ok(key) => (Some(key), status(KeyState::Saved, None)),
                Err(_) => (
                    None,
                    status(
                        KeyState::None,
                        Some(format!(
                            "The saved {service} key cannot be used; enter it again."
                        )),
                    ),
                ),
            },
            Ok(None) => (None, status(KeyState::None, None)),
            Err(StoreError::Unavailable(reason)) => (
                None,
                status(KeyState::None, Some(no_keyring(service, &reason))),
            ),
            Err(StoreError::Failed(reason)) => (
                None,
                status(
                    KeyState::None,
                    Some(format!(
                        "The {service} key could not be read from the keyring: {reason}."
                    )),
                ),
            ),
        };
        Secrets {
            store,
            service,
            state: Mutex::new((key, status)),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, (Option<ApiKey>, KeyStatus)> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub fn key(&self) -> Option<ApiKey> {
        self.lock().0.clone()
    }

    pub fn status(&self) -> KeyStatus {
        self.lock().1.clone()
    }

    /// Keeps `key` (checked by the caller with the service first): in the keyring, or for this
    /// session when there is none. A keyring that refuses the key is an error, nothing is kept.
    pub fn set_key(&self, key: ApiKey) -> Result<KeyStatus, AppError> {
        let service = self.service;
        let new_status = match self.store.set(key.as_str()) {
            Ok(()) => status(KeyState::Saved, None),
            Err(StoreError::Unavailable(reason)) => {
                status(KeyState::Session, Some(no_keyring(service, &reason)))
            }
            Err(StoreError::Failed(reason)) => {
                return Err(AppError::Internal(format!(
                    "The keyring did not take the {service} key: {reason}."
                )));
            }
        };
        *self.lock() = (Some(key), new_status.clone());
        Ok(new_status)
    }

    /// Forgets the key, in the keyring and in this session.
    pub fn remove_key(&self) -> Result<KeyStatus, AppError> {
        match self.store.delete() {
            Ok(()) | Err(StoreError::Unavailable(_)) => {}
            Err(StoreError::Failed(reason)) => {
                return Err(AppError::Internal(format!(
                    "The {} key could not be removed from the keyring: {reason}.",
                    self.service
                )));
            }
        }
        let new_status = status(KeyState::None, None);
        *self.lock() = (None, new_status.clone());
        Ok(new_status)
    }
}

fn status(state: KeyState, note: Option<String>) -> KeyStatus {
    KeyStatus { state, note }
}

fn no_keyring(service: &str, reason: &str) -> String {
    format!(
        "No system keyring was found ({reason}), so the {service} key counts only until Muxo \
         closes. On Linux, a Secret Service such as GNOME Keyring or KeePassXC keeps it."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A keyring stand-in: holds one value, or answers every call with `error`.
    struct Fake {
        value: Mutex<Option<String>>,
        error: Option<StoreError>,
    }

    impl Fake {
        fn holding(value: Option<&str>) -> Box<Fake> {
            Box::new(Fake {
                value: Mutex::new(value.map(str::to_owned)),
                error: None,
            })
        }

        fn failing(error: StoreError) -> Box<Fake> {
            Box::new(Fake {
                value: Mutex::new(None),
                error: Some(error),
            })
        }

        fn check(&self) -> Result<(), StoreError> {
            self.error.clone().map_or(Ok(()), Err)
        }
    }

    impl SecretStore for Fake {
        fn get(&self) -> Result<Option<String>, StoreError> {
            self.check()?;
            Ok(self.value.lock().unwrap().clone())
        }
        fn set(&self, value: &str) -> Result<(), StoreError> {
            self.check()?;
            *self.value.lock().unwrap() = Some(value.to_owned());
            Ok(())
        }
        fn delete(&self) -> Result<(), StoreError> {
            self.check()?;
            *self.value.lock().unwrap() = None;
            Ok(())
        }
    }

    fn key(text: &str) -> ApiKey {
        ApiKey::new(text).unwrap()
    }

    #[test]
    fn a_saved_key_is_read_set_and_removed() {
        let secrets = Secrets::load(Fake::holding(Some("abc")));
        assert_eq!(secrets.status().state, KeyState::Saved);
        assert_eq!(secrets.key(), Some(key("abc")));

        let secrets = Secrets::load(Fake::holding(None));
        assert_eq!(secrets.status(), status(KeyState::None, None));
        assert_eq!(secrets.set_key(key("new")).unwrap().state, KeyState::Saved);
        assert_eq!(secrets.key(), Some(key("new")));
        assert_eq!(secrets.remove_key().unwrap().state, KeyState::None);
        assert_eq!(secrets.key(), None);
    }

    #[test]
    fn without_a_keyring_the_key_counts_for_the_session() {
        let secrets = Secrets::load(Fake::failing(StoreError::Unavailable(
            "no Secret Service".to_owned(),
        )));
        let loaded = secrets.status();
        assert_eq!(loaded.state, KeyState::None);
        assert!(loaded.note.unwrap().contains("no Secret Service"));

        let set = secrets.set_key(key("abc")).unwrap();
        assert_eq!(set.state, KeyState::Session);
        assert!(set.note.unwrap().contains("only until Muxo closes"));
        assert_eq!(secrets.key(), Some(key("abc")));
        // Removing works without a keyring too.
        assert_eq!(secrets.remove_key().unwrap().state, KeyState::None);
        assert_eq!(secrets.key(), None);
    }

    #[test]
    fn a_refusing_keyring_keeps_nothing() {
        let secrets = Secrets::load(Fake::failing(StoreError::Failed("denied".to_owned())));
        assert!(secrets.status().note.unwrap().contains("denied"));
        assert!(matches!(
            secrets.set_key(key("abc")),
            Err(AppError::Internal(m)) if m.contains("denied")
        ));
        assert_eq!(secrets.key(), None);

        // A saved value that is no key at all is not used.
        let secrets = Secrets::load(Fake::holding(Some("with space")));
        assert_eq!(secrets.key(), None);
        assert!(secrets.status().note.is_some());
    }
}
