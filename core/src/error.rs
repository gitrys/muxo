use serde::{Deserialize, Serialize};
use specta::Type;

/// Error type of every Tauri command (`Result<T, AppError>`, see AGENTS.md).
///
/// Serialized as `{ kind, message }`, so the frontend can branch on `kind` and show `message`.
/// Messages are complete English sentences, like the rest of the UI.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize, Type)]
#[serde(tag = "kind", content = "message", rename_all = "camelCase")]
pub enum AppError {
    /// A failure without a more specific kind.
    #[error("{0}")]
    Internal(String),
    /// An external tool (e.g. mkvmerge) could not be found.
    #[error("{0}")]
    ToolNotFound(String),
    /// An external tool ran but failed, timed out or wrote output that could not be read.
    #[error("{0}")]
    ToolFailed(String),
    /// The file is not a Matroska file the app can read.
    #[error("{0}")]
    UnsupportedFile(String),
    /// A file or folder could not be read.
    #[error("{0}")]
    Io(String),
    /// The database could not be opened, read or written.
    #[error("{0}")]
    Database(String),
    /// The user cancelled the action (e.g. a job).
    #[error("{0}")]
    Cancelled(String),
    /// The request does not fit the current state (e.g. cancelling a job that has finished).
    #[error("{0}")]
    InvalidState(String),
    /// A value typed by the user that cannot be used (e.g. an unknown language code).
    #[error("{0}")]
    InvalidInput(String),
}
