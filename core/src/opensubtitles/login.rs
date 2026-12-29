//! The optional OpenSubtitles account (D187 part B): name and password in the keyring (one entry,
//! as JSON), for this session only without one, as the keys are (`secrets`). With an account
//! OpenSubtitles allows more downloads a day. The token of a login lives in memory only.

use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::secrets::{KeyState, SecretStore, StoreError, still_in_keyring};

/// Name and password of the account. Never printed.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Credentials({}, …)", self.username)
    }
}

impl Credentials {
    /// Trimmed name, password as typed, or why they cannot be used.
    pub fn new(username: &str, password: &str) -> Result<Credentials, AppError> {
        let username = username.trim();
        if username.is_empty() || password.is_empty() {
            return Err(AppError::InvalidInput(
                "Enter the user name and the password of your OpenSubtitles account.".to_owned(),
            ));
        }
        if username.chars().count() > 100 || password.chars().count() > 200 {
            return Err(AppError::InvalidInput(
                "The user name or password is too long.".to_owned(),
            ));
        }
        Ok(Credentials {
            username: username.to_owned(),
            password: password.to_owned(),
        })
    }
}

/// Where the account is, for the settings page; the password never goes to the window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LoginStatus {
    pub state: KeyState,
    pub username: Option<String>,
    /// Why the keyring could not be used.
    pub note: Option<String>,
}

/// The token of a login and the host OpenSubtitles named for it.
#[derive(Clone, PartialEq, Eq)]
pub struct Token {
    pub token: String,
    pub host: String,
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Token(…, {})", self.host)
    }
}

struct State {
    credentials: Option<Credentials>,
    status: LoginStatus,
    token: Option<Token>,
    /// The keyring holds an account, also when a newer one counts for this session only.
    in_keyring: bool,
}

pub struct Login {
    store: Box<dyn SecretStore>,
    state: Mutex<State>,
}

fn no_keyring(reason: &str) -> String {
    format!(
        "No system keyring was found ({reason}), so the OpenSubtitles account counts only until Muxo closes."
    )
}

impl Login {
    /// Reads the saved account; a keyring that cannot be reached leaves none, with a note.
    pub fn load(store: Box<dyn SecretStore>) -> Login {
        let none = |note: Option<String>| LoginStatus {
            state: KeyState::None,
            username: None,
            note,
        };
        let (credentials, status) = match store.get() {
            Ok(Some(json)) => match serde_json::from_str::<Credentials>(&json) {
                Ok(c) => {
                    let status = LoginStatus {
                        state: KeyState::Saved,
                        username: Some(c.username.clone()),
                        note: None,
                    };
                    (Some(c), status)
                }
                Err(_) => (
                    None,
                    none(Some(
                        "The saved OpenSubtitles account cannot be used; enter it again."
                            .to_owned(),
                    )),
                ),
            },
            Ok(None) => (None, none(None)),
            Err(StoreError::Unavailable(reason)) => (None, none(Some(no_keyring(&reason)))),
            Err(StoreError::Failed(reason)) => (
                None,
                none(Some(format!(
                    "The OpenSubtitles account could not be read from the keyring: {reason}."
                ))),
            ),
        };
        Login {
            store,
            state: Mutex::new(State {
                in_keyring: status.state == KeyState::Saved,
                credentials,
                status,
                token: None,
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn status(&self) -> LoginStatus {
        self.lock().status.clone()
    }

    pub fn credentials(&self) -> Option<Credentials> {
        self.lock().credentials.clone()
    }

    pub fn token(&self) -> Option<Token> {
        self.lock().token.clone()
    }

    pub fn set_token(&self, token: Option<Token>) {
        self.lock().token = token;
    }

    /// Keeps `credentials` from a backup (D201), without a token: the next download logs in.
    pub fn adopt(&self, credentials: Credentials) -> Result<LoginStatus, AppError> {
        self.keep(credentials, None)
    }

    /// Keeps `credentials` (checked by the caller with a login) and their `token`: in the
    /// keyring, or for this session when there is none.
    pub fn set(&self, credentials: Credentials, token: Token) -> Result<LoginStatus, AppError> {
        self.keep(credentials, Some(token))
    }

    fn keep(
        &self,
        credentials: Credentials,
        token: Option<Token>,
    ) -> Result<LoginStatus, AppError> {
        let json = serde_json::to_string(&credentials)
            .map_err(|e| AppError::Internal(format!("The account could not be stored: {e}")))?;
        let (state, note) = match self.store.set(&json) {
            Ok(()) => (KeyState::Saved, None),
            Err(StoreError::Unavailable(reason)) => (KeyState::Session, Some(no_keyring(&reason))),
            Err(StoreError::Failed(reason)) => {
                return Err(AppError::Internal(format!(
                    "The keyring did not take the OpenSubtitles account: {reason}."
                )));
            }
        };
        let status = LoginStatus {
            state,
            username: Some(credentials.username.clone()),
            note,
        };
        let mut locked = self.lock();
        locked.in_keyring |= status.state == KeyState::Saved;
        locked.credentials = Some(credentials);
        locked.status = status.clone();
        locked.token = token;
        Ok(status)
    }

    /// Forgets the account and its token, in the keyring and in this session; an error while a
    /// keyring that holds it cannot be reached (D244).
    pub fn remove(&self) -> Result<LoginStatus, AppError> {
        match self.store.delete() {
            Ok(()) => {}
            Err(StoreError::Unavailable(reason)) => {
                if self.lock().in_keyring {
                    return Err(still_in_keyring("OpenSubtitles account", &reason));
                }
            }
            Err(StoreError::Failed(reason)) => {
                return Err(AppError::Internal(format!(
                    "The OpenSubtitles account could not be removed from the keyring: {reason}."
                )));
            }
        }
        let status = LoginStatus {
            state: KeyState::None,
            username: None,
            note: None,
        };
        let mut locked = self.lock();
        locked.in_keyring = false;
        locked.credentials = None;
        locked.status = status.clone();
        locked.token = None;
        Ok(status)
    }
}
