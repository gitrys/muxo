//! Settings of the app that are not rules (D27, D30–D32): the output folder of the remux, the
//! folders chosen for the tools, the TMDB limits, the exclusions of the folder search, the look
//! of the app and the window. Kept in the `settings` table as key and JSON value, so new settings
//! need no migration; without a database (D16) they live in memory only.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use rusqlite::{OptionalExtension, params};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::db::{Db, TableMigrations};
use crate::folders::FolderSidebar;
use crate::logging::LogLevel;
use crate::preview;
use crate::scan::Exclusions;
use crate::tmdb::TmdbLimits;
use crate::tools::{self, ToolFolders, ToolPackage};
use crate::window_state::WindowState;

pub const MIGRATIONS: TableMigrations = TableMigrations {
    table: "settings",
    steps: &["CREATE TABLE settings (
        key TEXT PRIMARY KEY NOT NULL,
        value TEXT NOT NULL
    );"],
};

const OUTPUT_DIR: &str = "output_dir";
const TOOL_FOLDERS: &str = "tool_folders";
const TMDB_LIMITS: &str = "tmdb_limits";
const EXCLUSIONS: &str = "exclusions";
const APPEARANCE: &str = "appearance";
const WINDOW: &str = "window";
const LOG_LEVEL: &str = "log_level";
const SIDECAR_SUBTITLES: &str = "sidecar_subtitles";
const FOLDER_SIDEBAR: &str = "folder_sidebar";
const PLAYBACK_SPEED: &str = "playback_speed";

/// Light or dark (Inventar 11.1, D32); `System` follows the operating system.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

/// How the track table shows the removed tracks at first (Inventar 3.4, D32).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum RemovedTracks {
    #[default]
    Expanded,
    Collapsed,
}

/// How the track table shows the flags (D42): one letter per column (D39) or a word per flag in
/// one column, as in the old app.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum FlagStyle {
    #[default]
    Letters,
    Words,
}

/// The look of the app (D32).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Appearance {
    pub theme: Theme,
    pub removed_tracks: RemovedTracks,
    /// Missing in looks saved before D42, which then show letters.
    #[serde(default)]
    pub flag_style: FlagStyle,
}

#[derive(Debug, Default)]
pub struct Settings {
    db: Option<Arc<Db>>,
    output_dir: Option<PathBuf>,
    tool_folders: ToolFolders,
    tmdb_limits: TmdbLimits,
    exclusions: Exclusions,
    appearance: Appearance,
    window: Option<WindowState>,
    log_level: LogLevel,
    /// Subtitle files next to a video come with it (D34); on unless switched off.
    sidecar_subtitles: bool,
    folder_sidebar: FolderSidebar,
    /// mpv's speed for "Play with this subtitle" (D64); `None` is normal speed.
    playback_speed: Option<f64>,
}

impl Settings {
    /// Settings that are not saved (no database).
    pub fn in_memory() -> Settings {
        Settings {
            sidecar_subtitles: true,
            ..Settings::default()
        }
    }

    /// Loads the saved settings. A value that cannot be read counts as not set; so do TMDB limits
    /// out of range. A chosen tool folder that is gone stays chosen: the tools then show as
    /// missing there, which tells the user, rather than Muxo quietly searching elsewhere.
    pub fn load(db: Arc<Db>) -> Result<Settings, AppError> {
        let output_dir = read::<String>(&db, OUTPUT_DIR)?.map(PathBuf::from);
        let tool_folders = read::<ToolFolders>(&db, TOOL_FOLDERS)?.unwrap_or_default();
        let tmdb_limits = read::<TmdbLimits>(&db, TMDB_LIMITS)?
            .filter(|limits| limits.check().is_ok())
            .unwrap_or_default();
        let exclusions = read::<Exclusions>(&db, EXCLUSIONS)?
            .and_then(|lists| lists.checked().ok())
            .unwrap_or_default();
        let appearance = read::<Appearance>(&db, APPEARANCE)?.unwrap_or_default();
        let window = read::<WindowState>(&db, WINDOW)?;
        let log_level = read::<LogLevel>(&db, LOG_LEVEL)?.unwrap_or_default();
        let sidecar_subtitles = read::<bool>(&db, SIDECAR_SUBTITLES)?.unwrap_or(true);
        let folder_sidebar = read::<FolderSidebar>(&db, FOLDER_SIDEBAR)?
            .unwrap_or_default()
            .checked();
        let playback_speed = read::<f64>(&db, PLAYBACK_SPEED)?
            .filter(|speed| preview::checked_speed(*speed).is_ok());
        Ok(Settings {
            db: Some(db),
            output_dir,
            tool_folders,
            tmdb_limits,
            exclusions,
            appearance,
            window,
            log_level,
            sidecar_subtitles,
            folder_sidebar,
            playback_speed,
        })
    }

    /// The folder remuxed files go to; `None` until the user chooses one.
    pub fn output_dir(&self) -> Option<&Path> {
        self.output_dir.as_deref()
    }

    /// Checks and saves the output folder: an absolute path to an existing folder. The path comes
    /// from the frontend and is not trusted.
    pub fn set_output_dir(&mut self, input: &str) -> Result<PathBuf, AppError> {
        let dir = PathBuf::from(input.trim());
        if dir.as_os_str().is_empty() || !dir.is_absolute() {
            return Err(AppError::InvalidInput(format!(
                "\"{input}\" is not a full folder path. Choose the output folder with \"Change…\"."
            )));
        }
        if !dir.is_dir() {
            return Err(AppError::InvalidInput(format!(
                "The folder {} does not exist.",
                dir.display()
            )));
        }
        self.write(OUTPUT_DIR, &dir.to_string_lossy())?;
        self.output_dir = Some(dir.clone());
        Ok(dir)
    }

    pub fn tool_folders(&self) -> &ToolFolders {
        &self.tool_folders
    }

    /// Chooses the folder of a tool package, or the automatic search with `None` (D30). A folder
    /// must be absolute, exist and hold every program of the package. It comes from the frontend
    /// and is not trusted.
    pub fn set_tool_folder(
        &mut self,
        package: ToolPackage,
        input: Option<&str>,
    ) -> Result<ToolFolders, AppError> {
        let folder = match input {
            None => None,
            Some(input) => Some(check_tool_folder(package, input)?),
        };
        let mut folders = self.tool_folders.clone();
        folders.set(package, folder);
        self.write(TOOL_FOLDERS, &folders)?;
        self.tool_folders = folders.clone();
        Ok(folders)
    }

    pub fn tmdb_limits(&self) -> TmdbLimits {
        self.tmdb_limits
    }

    pub fn set_tmdb_limits(&mut self, limits: TmdbLimits) -> Result<TmdbLimits, AppError> {
        limits.check()?;
        self.write(TMDB_LIMITS, &limits)?;
        self.tmdb_limits = limits;
        Ok(limits)
    }

    /// What the folder search leaves out (D31); the default lists until the user changes them.
    pub fn exclusions(&self) -> &Exclusions {
        &self.exclusions
    }

    /// Cleans, checks and saves the exclusions; returns them as kept.
    pub fn set_exclusions(&mut self, exclusions: &Exclusions) -> Result<Exclusions, AppError> {
        let exclusions = exclusions.checked()?;
        self.write(EXCLUSIONS, &exclusions)?;
        self.exclusions = exclusions.clone();
        Ok(exclusions)
    }

    pub fn appearance(&self) -> Appearance {
        self.appearance
    }

    pub fn set_appearance(&mut self, appearance: Appearance) -> Result<Appearance, AppError> {
        self.write(APPEARANCE, &appearance)?;
        self.appearance = appearance;
        Ok(appearance)
    }

    /// The main window as it was last closed (D32); `None` before the first close.
    pub fn window(&self) -> Option<WindowState> {
        self.window
    }

    pub fn set_window(&mut self, window: WindowState) -> Result<(), AppError> {
        self.write(WINDOW, &window)?;
        self.window = Some(window);
        Ok(())
    }

    /// From which level on the log file takes messages (D33).
    pub fn log_level(&self) -> LogLevel {
        self.log_level
    }

    pub fn set_log_level(&mut self, level: LogLevel) -> Result<LogLevel, AppError> {
        self.write(LOG_LEVEL, &level)?;
        self.log_level = level;
        Ok(level)
    }

    /// Whether subtitle files next to a video come with it when it is analysed (D34).
    pub fn sidecar_subtitles(&self) -> bool {
        self.sidecar_subtitles
    }

    pub fn set_sidecar_subtitles(&mut self, on: bool) -> Result<bool, AppError> {
        self.write(SIDECAR_SUBTITLES, &on)?;
        self.sidecar_subtitles = on;
        Ok(on)
    }

    /// mpv's playback speed (D64, inventory 8.3); 1 is normal speed.
    pub fn playback_speed(&self) -> f64 {
        self.playback_speed.unwrap_or(1.0)
    }

    /// Sets it, within `preview::MIN_SPEED` and `preview::MAX_SPEED`.
    pub fn set_playback_speed(&mut self, speed: f64) -> Result<f64, AppError> {
        let speed = preview::checked_speed(speed)?;
        self.write(PLAYBACK_SPEED, &speed)?;
        self.playback_speed = Some(speed);
        Ok(speed)
    }

    /// How the folder sidebar looks (D37).
    pub fn folder_sidebar(&self) -> &FolderSidebar {
        &self.folder_sidebar
    }

    /// Saves it within bounds and returns it as kept (see [`FolderSidebar::checked`]).
    pub fn set_folder_sidebar(
        &mut self,
        sidebar: FolderSidebar,
    ) -> Result<FolderSidebar, AppError> {
        let sidebar = sidebar.checked();
        self.write(FOLDER_SIDEBAR, &sidebar)?;
        self.folder_sidebar = sidebar.clone();
        Ok(sidebar)
    }

    /// Saves one setting; without a database only the memory changes.
    fn write(&self, key: &str, value: &impl Serialize) -> Result<(), AppError> {
        let Some(db) = &self.db else {
            return Ok(());
        };
        let json = serde_json::to_string(value).map_err(|e| {
            AppError::Internal(format!("The setting {key} could not be written: {e}."))
        })?;
        db.write(|t| {
            t.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, json],
            )
        })?;
        Ok(())
    }
}

/// One saved setting; `None` when it is not there or cannot be read.
fn read<T: DeserializeOwned>(db: &Db, key: &str) -> Result<Option<T>, AppError> {
    let stored: Option<String> = db.read(|c| {
        c.query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
            r.get(0)
        })
        .optional()
    })?;
    Ok(stored.and_then(|json| serde_json::from_str(&json).ok()))
}

fn check_tool_folder(package: ToolPackage, input: &str) -> Result<String, AppError> {
    let name = package.display_name();
    let folder = PathBuf::from(input.trim());
    if folder.as_os_str().is_empty() || !folder.is_absolute() {
        return Err(AppError::InvalidInput(format!(
            "\"{input}\" is not a full folder path. Choose the {name} folder with \"Choose folder…\"."
        )));
    }
    if !folder.is_dir() {
        return Err(AppError::InvalidInput(format!(
            "The folder {} does not exist.",
            folder.display()
        )));
    }
    let missing = tools::missing_in_folder(package, &folder);
    if !missing.is_empty() {
        // The ffmpeg packages for Windows keep their programs in `bin`.
        let in_bin = tools::missing_in_folder(package, &folder.join("bin")).is_empty();
        let tip = if in_bin {
            format!(
                " They are in its subfolder {}.",
                folder.join("bin").display()
            )
        } else {
            String::new()
        };
        return Err(AppError::InvalidInput(format!(
            "{} has no {}. Choose the folder that holds the {name} programs.{tip}",
            folder.display(),
            missing.join(", ")
        )));
    }
    Ok(folder.to_string_lossy().into_owned())
}
