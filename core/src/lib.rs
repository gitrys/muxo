//! Application logic of Muxo.
//!
//! This crate never depends on Tauri (see AGENTS.md); the Tauri layer in `src-tauri` only calls into it.

pub mod analysis;
pub mod app_update;
pub mod audio_align;
pub mod audio_merge;
pub mod audio_play;
pub mod backup;
pub mod coalesce;
pub mod crash_log;
pub mod db;
pub mod edits;
mod error;
pub mod external;
pub mod extract;
pub mod ffprobe;
pub mod file_cache;
pub mod folders;
pub mod instance_lock;
pub mod jimaku;
pub mod jobs;
pub mod language;
pub mod library;
pub mod logging;
pub mod matroska;
pub mod mkvmerge;
pub mod mpv_link;
pub mod online;
pub mod opensubtitles;
pub mod output_name;
pub mod platform;
pub mod power;
pub mod preview;
pub mod proposal;
pub mod python_env;
pub mod quick_edit;
pub mod reach;
pub mod remux;
pub mod retime;
pub mod retry;
pub mod rules;
pub mod scan;
pub mod secrets;
pub mod seen;
pub mod series;
pub mod servers;
pub mod settings;
pub mod sidecar;
pub mod sound;
pub mod speech;
pub mod subdl;
pub mod subsource;
pub mod subtitle_process;
pub mod subtitle_queue;
pub mod subtitles;
pub mod sync;
pub mod title;
pub mod tmdb;
pub mod tool_install;
pub mod tools;
pub mod track_cues;
pub mod whole_file;
pub mod window_state;
pub mod work;

pub use error::AppError;

use serde::Serialize;
use specta::Type;

/// Name and version of the application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
}

/// Returns the application name and the version of this build.
pub fn app_info() -> AppInfo {
    AppInfo {
        name: "Muxo".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_reports_name_and_package_version() {
        let info = app_info();
        assert_eq!(info.name, "Muxo");
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn app_error_serializes_with_kind_and_message() {
        let json = serde_json::to_string(&AppError::Internal("boom".to_owned())).unwrap();
        assert_eq!(json, r#"{"kind":"internal","message":"boom"}"#);
    }
}
