use serde::Serialize;
use specta::Type;

/// Error type of every Tauri command (`Result<T, AppError>`, see AGENTS.md).
///
/// Serialized as `{ kind, message }`, so the frontend can branch on `kind` and show `message`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Type)]
#[serde(tag = "kind", content = "message", rename_all = "camelCase")]
pub enum AppError {
    /// A failure without a more specific kind yet. New kinds are added when a feature needs them.
    #[error("{0}")]
    Internal(String),
}
