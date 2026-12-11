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
use crate::app_update::AppUpdateState;
use crate::audio_align;
use crate::audio_play::Hear;
use crate::db::{Db, TableMigrations};
use crate::folders::FolderSidebar;
use crate::logging::LogLevel;
use crate::output_name::FileNaming;
use crate::power::AfterJobs;
use crate::preview;
use crate::scan::Exclusions;
use crate::subdl::OnlineSource;
use crate::subtitles::hi::HiRules;
use crate::sync::{self, SyncSettings};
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
const MPV_PLACEMENT: &str = "mpv_placement";
const MPV_ON_TOP: &str = "mpv_on_top";
const KEEP_AWAKE: &str = "keep_awake";
const AFTER_JOBS: &str = "after_jobs";
const AFTER_JOBS_SERVER: &str = "after_jobs_server";
const MPV_IN_EDITOR: &str = "mpv_in_editor";
// "subtitle_folder" ("Save subtitles to", D66) is gone (D96); a stored value is left unread.
const HI_RULES: &str = "hi_rules";
const SYNC: &str = "sync";
// "cue_panel_open" (the cue list of the Subtitles tab, D75) is gone (D108): the cues are in the
// editor of one subtitle; a stored value is left unread.
const SERVER_GUIDE_OPEN: &str = "server_guide_open";
const SUBTITLE_TOOLS: &str = "subtitle_tools";
const LOG_AUTO_REFRESH: &str = "log_auto_refresh";
const COLLAPSED_PROFILES: &str = "collapsed_profiles";
const COLLAPSED_GROUPS: &str = "collapsed_groups";
const COLLAPSED_GROUPS_ONLINE: &str = "collapsed_groups_online";
const COLLAPSED_GROUPS_SUBTITLES: &str = "collapsed_groups_subtitles";
const FILE_NAMING: &str = "file_naming";
const SPEECH_FROM_OPEN: &str = "audio_sync_speech_open";
const AUDIO_SYNC_LOOK: &str = "audio_sync_look";
const DECODED_AUDIO_GB: &str = "audio_sync_decoded_gb";
const APP_UPDATE: &str = "app_update";
const ONLINE_SUBTITLES: &str = "online_subtitles";
const FILE_LIST_WIDTH: &str = "file_list_width";
const FINISH_ATTENTION: &str = "finish_attention";

/// The width of the file list beside the track table, in CSS pixels (G6, D206): narrower gives
/// the table room, wider shows more of a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FileListWidths {
    pub min: u16,
    pub max: u16,
    pub default: u16,
}

pub const FILE_LIST_WIDTHS: FileListWidths = FileListWidths {
    min: 220,
    max: 520,
    default: 320,
};

fn checked_file_list_width(width: u16) -> u16 {
    width.clamp(FILE_LIST_WIDTHS.min, FILE_LIST_WIDTHS.max)
}

/// The "Online subtitles" tab (D187): the services it searches (D199: one or several, ticked in
/// the tab; several give one list, D190), and whether the search for a listed file sends that
/// video's OpenSubtitles hash (on unless switched off, as the user chose).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct OnlineSubtitles {
    pub sources: Vec<OnlineSource>,
    pub send_moviehash: bool,
}

/// Every service, in the order the tab lists them.
const ONLINE_SOURCES: [OnlineSource; 4] = [
    OnlineSource::Subdl,
    OnlineSource::OpenSubtitles,
    OnlineSource::SubSource,
    OnlineSource::Jimaku,
];

impl OnlineSubtitles {
    /// Each service once, in the tab's order; none chosen is SubDL.
    fn checked(mut self) -> OnlineSubtitles {
        self.sources = ONLINE_SOURCES
            .into_iter()
            .filter(|s| self.sources.contains(s))
            .collect();
        if self.sources.is_empty() {
            self.sources.push(OnlineSource::Subdl);
        }
        self
    }
}

impl Default for OnlineSubtitles {
    fn default() -> Self {
        OnlineSubtitles {
            sources: vec![OnlineSource::Subdl],
            send_moviehash: true,
        }
    }
}

/// The value as any build saved it: D187 `source`; D190 `combined` and `both` ("Both", later
/// "All"); D196 `all_sources` (empty = every service with a key); D199 `sources`.
#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct StoredOnlineSubtitles {
    sources: Vec<OnlineSource>,
    source: OnlineSource,
    send_moviehash: bool,
    combined: bool,
    both: bool,
    all_sources: Vec<OnlineSource>,
}

impl Default for StoredOnlineSubtitles {
    fn default() -> Self {
        StoredOnlineSubtitles {
            sources: Vec::new(),
            source: OnlineSource::Subdl,
            send_moviehash: true,
            combined: false,
            both: false,
            all_sources: Vec::new(),
        }
    }
}

impl From<StoredOnlineSubtitles> for OnlineSubtitles {
    /// "All" chosen becomes its services (empty: every service, as each one with a key was
    /// searched); otherwise the one service chosen (D199).
    fn from(stored: StoredOnlineSubtitles) -> Self {
        let sources = if !stored.sources.is_empty() {
            stored.sources
        } else if stored.combined && stored.both {
            if stored.all_sources.is_empty() {
                ONLINE_SOURCES.to_vec()
            } else {
                stored.all_sources
            }
        } else {
            vec![stored.source]
        };
        OnlineSubtitles {
            sources,
            send_moviehash: stored.send_moviehash,
        }
        .checked()
    }
}

/// Reads a saved value of any build (D199).
pub fn online_subtitles_from_stored(json: &str) -> Option<OnlineSubtitles> {
    serde_json::from_str::<StoredOnlineSubtitles>(json)
        .ok()
        .map(OnlineSubtitles::from)
}

/// The tab of the tools panel in the Subtitles tab (D93). "Manual sync" (D104) was one until it
/// moved to the editor of one subtitle (D108); a stored "manual" reads as a closed panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SubtitleToolsTab {
    #[default]
    Hi,
    Sync,
}

/// Where an mpv Muxo starts opens (D106): beside Muxo's window, or where the system puts it.
/// mpv does not tell where its window was moved to, so a fixed place is the next best thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum MpvPlacement {
    #[default]
    RightOfMuxo,
    LeftOfMuxo,
    System,
}

/// A list grouped by movies, series and seasons whose collapsed sections are kept (D160): each
/// has its own, so collapsing a series in one leaves it open in the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum GroupList {
    /// The file list of Main.
    Files,
    /// The list of files on the Online subtitles tab.
    OnlineSubtitles,
    /// The table of the Subtitles tab (UI audit P9).
    Subtitles,
}

impl GroupList {
    fn key(self) -> &'static str {
        match self {
            // The key from before there were several lists, so Main keeps its state.
            GroupList::Files => COLLAPSED_GROUPS,
            GroupList::OnlineSubtitles => COLLAPSED_GROUPS_ONLINE,
            GroupList::Subtitles => COLLAPSED_GROUPS_SUBTITLES,
        }
    }
}

/// The mode of "Manual sync" (D104, D105): every line by the same time, or two scenes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ManualSyncMode {
    #[default]
    Shift,
    Visual,
}

/// The tools panel of the Subtitles tab (D93): open or not, and on which tab. Closed on HI until
/// opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct SubtitleTools {
    pub open: bool,
    pub tab: SubtitleToolsTab,
    /// The mode of "Manual sync" last chosen (D105). Missing in states saved before: Shift.
    pub manual_mode: ManualSyncMode,
}

impl SubtitleTools {
    /// The state as stored: a panel saved open on "Manual sync", which is no tab any more (D108),
    /// is closed on HI and keeps its mode; anything unreadable is the default.
    fn from_stored(mut stored: serde_json::Value) -> Self {
        if stored.get("tab").and_then(serde_json::Value::as_str) == Some("manual") {
            stored["tab"] = serde_json::json!("hi");
            stored["open"] = serde_json::json!(false);
        }
        serde_json::from_value(stored).unwrap_or_default()
    }
}

/// Longest custom delimiter and fragment list of the HI rules; more is a typing slip.
const MAX_HI_DELIMITER: usize = 10;
const MAX_HI_FRAGMENTS: usize = 200;

/// The HI rules, checked: short delimiters and fragments, no line breaks in them.
pub fn checked_hi_rules(rules: HiRules) -> Result<HiRules, AppError> {
    let too_long = |s: &str, max: usize| s.chars().count() > max || s.contains(['\n', '\r']);
    if too_long(&rules.custom_open, MAX_HI_DELIMITER)
        || too_long(&rules.custom_close, MAX_HI_DELIMITER)
    {
        return Err(AppError::InvalidInput(format!(
            "A custom delimiter is one line of at most {MAX_HI_DELIMITER} characters."
        )));
    }
    if too_long(&rules.contains_fragments, MAX_HI_FRAGMENTS) {
        return Err(AppError::InvalidInput(format!(
            "The fragments are one line of at most {MAX_HI_FRAGMENTS} characters."
        )));
    }
    Ok(rules)
}

/// Light or dark (Inventar 11.1, D32); `System` follows the operating system.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    /// The window's colour until the page has painted (D81), as RGB: `--background` of the
    /// default scheme in `src/index.css`, dark or light. Other schemes differ slightly, only for
    /// that moment. `system_dark`: the operating system shows dark now.
    pub fn start_background(self, system_dark: bool) -> [u8; 3] {
        let dark = match self {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::System => system_dark,
        };
        if dark { [22, 22, 24] } else { [255, 255, 255] }
    }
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

/// The colours of the app (D76), each in a light and a dark version. The ids are kebab-case
/// because the page uses them as they are, as the class `theme-<id>` (`src/themes/`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ColorScheme {
    #[default]
    Default,
    Warm,
    Nord,
    Catppuccin,
    Graphite,
    HighContrast,
    Everforest,
    RosePine,
    Solarized,
    TokyoNight,
}

/// The font of the "Custom" look (D77); the page sets it as `data-font` on `<html>`. Fonts that
/// come with Windows; where one is missing, the system font shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum CustomFont {
    #[default]
    System,
    SegoeVariable,
    Arial,
    Verdana,
    Tahoma,
    Trebuchet,
    Calibri,
    Bahnschrift,
    CascadiaMono,
    Consolas,
}

/// The corners of the "Custom" look (D77), `data-radius`; `Scheme` keeps those of its base.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum CustomRadius {
    #[default]
    Scheme,
    Square,
    Slight,
    Normal,
    Round,
}

/// Chips, pills, progress bars and switches of the "Custom" look (D77), `data-pills`: fully
/// round, or with the corners.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum CustomPills {
    #[default]
    Round,
    Corners,
}

/// The "Custom" look (D77): the colours of a scheme with an own font and corners. Its values
/// stay while it is off, so switching back brings them again.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CustomLook {
    /// Shown instead of `Appearance::scheme`.
    pub on: bool,
    pub base: ColorScheme,
    pub font: CustomFont,
    pub radius: CustomRadius,
    pub pills: CustomPills,
}

/// Interface zoom in percent (D78): the smallest and largest value and the default. Settings,
/// Ctrl + mouse wheel and Ctrl + plus / minus step by 5 inside these limits (`src/lib/zoom.ts`).
pub const ZOOM_MIN: u16 = 70;
pub const ZOOM_MAX: u16 = 130;
pub const ZOOM_DEFAULT: u16 = 100;

/// The zoom limits for the window, as a constant of the bindings (D86), so it never offers what
/// the backend refuses.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct ZoomLimits {
    pub min: u16,
    pub max: u16,
    pub default: u16,
}

pub const ZOOM_LIMITS: ZoomLimits = ZoomLimits {
    min: ZOOM_MIN,
    max: ZOOM_MAX,
    default: ZOOM_DEFAULT,
};

fn default_zoom() -> u16 {
    ZOOM_DEFAULT
}

/// The look of the app (D32).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Appearance {
    pub theme: Theme,
    /// Missing in looks saved before D76, which then show the default colours.
    #[serde(default)]
    pub scheme: ColorScheme,
    /// Missing in looks saved before D77, which then have it off with default values.
    #[serde(default)]
    pub custom: CustomLook,
    /// Interface zoom in percent, `ZOOM_MIN` to `ZOOM_MAX` (D78). Missing in looks saved
    /// before, which then show 100 %.
    #[serde(default = "default_zoom")]
    pub zoom: u16,
    pub removed_tracks: RemovedTracks,
    /// Missing in looks saved before D42, which then show letters.
    #[serde(default)]
    pub flag_style: FlagStyle,
    /// What a link opens is framed for a moment (D80). Missing in looks saved before, which then
    /// have it on.
    #[serde(default = "default_highlight_links")]
    pub highlight_links: bool,
    /// Tracks that change place glide there, new rows fade in (D99). Missing in looks saved
    /// before, which then have it on.
    #[serde(default = "default_animations")]
    pub animations: bool,
    /// Removing asks first (D118): subtitles, files from the list, servers. Missing in looks
    /// saved before, which then ask.
    #[serde(default = "default_confirm_removal")]
    pub confirm_removal: bool,
}

fn default_confirm_removal() -> bool {
    true
}

fn default_highlight_links() -> bool {
    true
}

fn default_animations() -> bool {
    true
}

impl Default for Appearance {
    fn default() -> Appearance {
        Appearance {
            theme: Theme::default(),
            scheme: ColorScheme::default(),
            custom: CustomLook::default(),
            zoom: ZOOM_DEFAULT,
            removed_tracks: RemovedTracks::default(),
            flag_style: FlagStyle::default(),
            highlight_links: default_highlight_links(),
            animations: default_animations(),
            confirm_removal: default_confirm_removal(),
        }
    }
}

impl Appearance {
    /// The look as saved, or an error for a zoom outside the limits (D78).
    fn check(self) -> Result<Appearance, AppError> {
        if (ZOOM_MIN..=ZOOM_MAX).contains(&self.zoom) {
            Ok(self)
        } else {
            Err(AppError::InvalidInput(format!(
                "The interface zoom is {ZOOM_MIN} to {ZOOM_MAX} %, not {} %.",
                self.zoom
            )))
        }
    }

    /// A look read back from the database: a zoom outside the limits shows 100 %, the rest
    /// stays (like TMDB limits out of range, only this value).
    fn checked_on_load(self) -> Appearance {
        if self.check().is_ok() {
            self
        } else {
            Appearance {
                zoom: ZOOM_DEFAULT,
                ..self
            }
        }
    }
}

/// Which "Speech from" of the Audio sync tab is open (D145): of the reference, of the track to
/// add. Folded in until opened; kept for the next start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct SpeechFromOpen {
    pub reference: bool,
    pub other: bool,
}

/// How the waves of the Audio sync dock are drawn (D143 addendum): an envelope or the peaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum WaveShape {
    #[default]
    Envelope,
    Peaks,
}

/// How the track to add is drawn over the reference (D143 addendum).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum WaveFill {
    Filled,
    #[default]
    Outline,
}

/// Where someone speaks, in the waves (D144): grayed out with the subtitle lines, only the lines, or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SpeechMode {
    #[default]
    Gray,
    Mark,
    Off,
}

const LOOK_HEIGHT_MIN: u16 = 100;
const LOOK_HEIGHT_MAX: u16 = 500;
/// The closest view of the dock, in ms (`MIN_SPAN_MS` in `audio-view.ts`).
const LOOK_ZOOM_MIN_MS: u32 = 2000;
/// The width of the settings beside the waves, in CSS pixels (D175).
const LOOK_SETTINGS_WIDTH_MIN: u16 = 320;
const LOOK_SETTINGS_WIDTH_MAX: u16 = 640;
/// The height of the offset chart above the waves, in CSS pixels (D175).
const LOOK_CHART_HEIGHT_MIN: u16 = 100;
const LOOK_CHART_HEIGHT_MAX: u16 = 600;

/// What the waveform dock of Audio sync keeps for the next measurement and start (D148): its
/// look, what is heard and how it lies on the ears (D155), whether a mark loops, the width of
/// the view (`None`: all of it), and how the tab is laid out (D175).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct AudioSyncLook {
    /// Height of the waves in percent, 100–500 in steps of 10.
    pub height_percent: u16,
    /// Opacity of the reference and of the track to add, 0–100.
    pub reference_alpha: u8,
    pub other_alpha: u8,
    pub shape: WaveShape,
    pub fill: WaveFill,
    pub speech: SpeechMode,
    pub hear: Hear,
    /// How much of the reference goes to the left ear with both heard, 0–100; the track to add
    /// gets the rest (D155). 50: both on both ears.
    pub ears: u8,
    pub looped: bool,
    /// The width of the view in ms, at least 2 s; `None` shows the whole reference.
    pub zoom_ms: Option<u32>,
    /// The width of the settings beside the waves, 320–640 px (D175).
    pub settings_width: u16,
    /// The height of the offset chart, 100–600 px; the waves get the rest (D175).
    pub chart_height: u16,
    /// Whether the offset chart is shown, and the files in the settings (D175).
    pub chart_open: bool,
    pub files_open: bool,
}

impl Default for AudioSyncLook {
    fn default() -> Self {
        AudioSyncLook {
            height_percent: 300,
            reference_alpha: 90,
            other_alpha: 60,
            shape: WaveShape::default(),
            fill: WaveFill::default(),
            speech: SpeechMode::default(),
            hear: Hear::default(),
            ears: 50,
            looped: true,
            zoom_ms: None,
            settings_width: 400,
            chart_height: 250,
            chart_open: true,
            files_open: true,
        }
    }
}

impl AudioSyncLook {
    /// Inside its limits, the same when loading and saving: the height on a step of 10 between
    /// 100 and 500, opacities and the ears up to 100, a view of at least 2 s, the settings and the
    /// chart inside their sizes.
    pub fn checked(self) -> Self {
        let height = self.height_percent.clamp(LOOK_HEIGHT_MIN, LOOK_HEIGHT_MAX);
        AudioSyncLook {
            height_percent: (height + 5) / 10 * 10,
            reference_alpha: self.reference_alpha.min(100),
            other_alpha: self.other_alpha.min(100),
            ears: self.ears.min(100),
            zoom_ms: self.zoom_ms.map(|ms| ms.max(LOOK_ZOOM_MIN_MS)),
            settings_width: self
                .settings_width
                .clamp(LOOK_SETTINGS_WIDTH_MIN, LOOK_SETTINGS_WIDTH_MAX),
            chart_height: self
                .chart_height
                .clamp(LOOK_CHART_HEIGHT_MIN, LOOK_CHART_HEIGHT_MAX),
            ..self
        }
    }

    /// A stored value: what cannot be read (an unknown shape, a negative height) gives the defaults.
    fn from_stored(stored: serde_json::Value) -> Self {
        serde_json::from_value::<AudioSyncLook>(stored)
            .unwrap_or_default()
            .checked()
    }
}

/// The limit of decoded Audio sync tracks inside its bounds, the same when loading and saving.
fn checked_decoded_gb(gb: u32) -> u32 {
    gb.clamp(
        audio_align::DECODED_LIMIT_MIN_GB,
        audio_align::DECODED_LIMIT_MAX_GB,
    )
}

#[derive(Debug, Default)]
pub struct Settings {
    db: Option<Arc<Db>>,
    /// Why the saved settings could not be read at start ([`Settings::unsaved`]): every change is
    /// refused with it, so none seems saved that is lost on closing (DS B9).
    unsaved: Option<String>,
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
    mpv_placement: MpvPlacement,
    /// An mpv Muxo starts stays above other windows (D107); on unless switched off.
    mpv_on_top: bool,
    /// mpv draws into the editor of a subtitle (D109); on unless switched off.
    mpv_in_editor: bool,
    hi_rules: HiRules,
    /// Engine, check and engine options of the sync (D68).
    sync: SyncSettings,
    /// The SSH setup guide in Settings › Servers is open (D51); open unless folded in.
    server_guide_open: bool,
    subtitle_tools: SubtitleTools,
    /// Settings › Logging reads the recent log lines again by itself (D95); off until switched on.
    log_auto_refresh: bool,
    /// The profiles folded in Settings › Profiles, by name (profile names are unique).
    collapsed_profiles: Vec<String>,
    /// The sections of the file list that are collapsed, by id (`movies`, `series:…`,
    /// `season:…:N`, D160).
    collapsed_groups: Vec<String>,
    /// The same for the list of the Online subtitles tab (D160 addendum).
    collapsed_groups_online: Vec<String>,
    /// The same for the table of the Subtitles tab (UI audit P9).
    collapsed_groups_subtitles: Vec<String>,
    /// How remuxed files are named (D127).
    file_naming: FileNaming,
    /// The PC stays awake while jobs run (D133); on unless switched off.
    keep_awake: bool,
    /// What the PC does when all jobs are done after a remux (D134); nothing until chosen.
    after_jobs: AfterJobs,
    /// The server put to sleep when all jobs are done after a remux (D162); none until chosen.
    after_jobs_server: Option<u32>,
    speech_from_open: SpeechFromOpen,
    audio_sync_look: AudioSyncLook,
    /// How many GB of tracks decoded for Audio sync are kept (D153); `None`: the default.
    decoded_audio_gb: Option<u32>,
    /// The search for a newer Muxo (D177).
    app_update: AppUpdateState,
    online_subtitles: OnlineSubtitles,
    /// The width of the file list (D206); `None`: the default.
    file_list_width: Option<u16>,
    /// Whether the taskbar asks for attention when the jobs end while Muxo is in the background
    /// (D210); `None`: on.
    finish_attention: Option<bool>,
}

impl Settings {
    /// The defaults, when the saved settings could not be read (`reason`): shown, but every change
    /// is refused with the reason, as the file list warns in the same case (DS B9).
    pub fn unsaved(reason: &AppError) -> Settings {
        Settings {
            unsaved: Some(reason.to_string()),
            ..Settings::in_memory()
        }
    }

    /// Settings that are not saved (no database).
    pub fn in_memory() -> Settings {
        Settings {
            sidecar_subtitles: true,
            server_guide_open: true,
            mpv_on_top: true,
            mpv_in_editor: true,
            keep_awake: true,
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
        let appearance = read::<Appearance>(&db, APPEARANCE)?
            .map(Appearance::checked_on_load)
            .unwrap_or_default();
        let window = read::<WindowState>(&db, WINDOW)?;
        let log_level = read::<LogLevel>(&db, LOG_LEVEL)?.unwrap_or_default();
        let sidecar_subtitles = read::<bool>(&db, SIDECAR_SUBTITLES)?.unwrap_or(true);
        let folder_sidebar = read::<FolderSidebar>(&db, FOLDER_SIDEBAR)?
            .unwrap_or_default()
            .checked();
        let mpv_placement = read::<MpvPlacement>(&db, MPV_PLACEMENT)?.unwrap_or_default();
        let mpv_on_top = read::<bool>(&db, MPV_ON_TOP)?.unwrap_or(true);
        let mpv_in_editor = read::<bool>(&db, MPV_IN_EDITOR)?.unwrap_or(true);
        let playback_speed = read::<f64>(&db, PLAYBACK_SPEED)?
            .filter(|speed| preview::checked_speed(*speed).is_ok());
        let hi_rules = read::<HiRules>(&db, HI_RULES)?
            .and_then(|rules| checked_hi_rules(rules).ok())
            .unwrap_or_default();
        let sync = read::<SyncSettings>(&db, SYNC)?
            .unwrap_or_default()
            .checked();
        let server_guide_open = read::<bool>(&db, SERVER_GUIDE_OPEN)?.unwrap_or(true);
        let subtitle_tools = read::<serde_json::Value>(&db, SUBTITLE_TOOLS)?
            .map(SubtitleTools::from_stored)
            .unwrap_or_default();
        let log_auto_refresh = read::<bool>(&db, LOG_AUTO_REFRESH)?.unwrap_or(false);
        let collapsed_profiles = checked_profile_names(
            read::<Vec<String>>(&db, COLLAPSED_PROFILES)?.unwrap_or_default(),
        );
        let collapsed_groups =
            checked_group_ids(read::<Vec<String>>(&db, COLLAPSED_GROUPS)?.unwrap_or_default());
        let collapsed_groups_online = checked_group_ids(
            read::<Vec<String>>(&db, COLLAPSED_GROUPS_ONLINE)?.unwrap_or_default(),
        );
        let collapsed_groups_subtitles = checked_group_ids(
            read::<Vec<String>>(&db, COLLAPSED_GROUPS_SUBTITLES)?.unwrap_or_default(),
        );
        let file_naming = read::<FileNaming>(&db, FILE_NAMING)?
            .map(FileNaming::checked_on_load)
            .unwrap_or_default();
        let keep_awake = read::<bool>(&db, KEEP_AWAKE)?.unwrap_or(true);
        let after_jobs = read::<AfterJobs>(&db, AFTER_JOBS)?.unwrap_or_default();
        let after_jobs_server = read::<Option<u32>>(&db, AFTER_JOBS_SERVER)?.flatten();
        let speech_from_open = read::<SpeechFromOpen>(&db, SPEECH_FROM_OPEN)?.unwrap_or_default();
        let audio_sync_look = read::<serde_json::Value>(&db, AUDIO_SYNC_LOOK)?
            .map(AudioSyncLook::from_stored)
            .unwrap_or_default();
        let decoded_audio_gb = read::<u32>(&db, DECODED_AUDIO_GB)?.map(checked_decoded_gb);
        let app_update = read::<AppUpdateState>(&db, APP_UPDATE)?.unwrap_or_default();
        let online_subtitles = read::<StoredOnlineSubtitles>(&db, ONLINE_SUBTITLES)?
            .map(OnlineSubtitles::from)
            .unwrap_or_default();
        let file_list_width = read::<u16>(&db, FILE_LIST_WIDTH)?.map(checked_file_list_width);
        let finish_attention = read::<bool>(&db, FINISH_ATTENTION)?;
        Ok(Settings {
            db: Some(db),
            unsaved: None,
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
            mpv_placement,
            mpv_on_top,
            mpv_in_editor,
            hi_rules,
            sync,
            server_guide_open,
            subtitle_tools,
            log_auto_refresh,
            collapsed_profiles,
            collapsed_groups,
            collapsed_groups_online,
            collapsed_groups_subtitles,
            file_naming,
            keep_awake,
            after_jobs,
            after_jobs_server,
            speech_from_open,
            audio_sync_look,
            decoded_audio_gb,
            app_update,
            online_subtitles,
            file_list_width,
            finish_attention,
        })
    }

    /// The folder remuxed files go to; `None` until the user chooses one.
    pub fn output_dir(&self) -> Option<&Path> {
        self.output_dir.as_deref()
    }

    /// Checks and saves the output folder: an absolute path. The path comes from the frontend and
    /// is not trusted, but the disk is not asked whether the folder exists (D112): the path comes
    /// from the folder dialog, and on a server that is off the question would take up to a
    /// minute. A folder that is gone fails the remux with "does not exist" when it starts.
    pub fn set_output_dir(&mut self, input: &str) -> Result<PathBuf, AppError> {
        let dir = PathBuf::from(input.trim());
        if dir.as_os_str().is_empty() || !dir.is_absolute() {
            return Err(AppError::InvalidInput(format!(
                "\"{input}\" is not a full folder path. Choose the output folder with \"Change…\"."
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
        let appearance = appearance.check()?;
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

    /// Where an mpv Muxo starts opens (D106).
    pub fn mpv_placement(&self) -> MpvPlacement {
        self.mpv_placement
    }

    pub fn set_mpv_placement(&mut self, placement: MpvPlacement) -> Result<MpvPlacement, AppError> {
        self.write(MPV_PLACEMENT, &placement)?;
        self.mpv_placement = placement;
        Ok(placement)
    }

    /// Whether an mpv Muxo starts stays above other windows (D107).
    pub fn mpv_on_top(&self) -> bool {
        self.mpv_on_top
    }

    pub fn set_mpv_on_top(&mut self, on: bool) -> Result<bool, AppError> {
        self.write(MPV_ON_TOP, &on)?;
        self.mpv_on_top = on;
        Ok(on)
    }

    /// Whether the PC stays awake while jobs run (D133).
    pub fn keep_awake(&self) -> bool {
        self.keep_awake
    }

    pub fn set_keep_awake(&mut self, on: bool) -> Result<bool, AppError> {
        self.write(KEEP_AWAKE, &on)?;
        self.keep_awake = on;
        Ok(on)
    }

    /// What the PC does when all jobs are done after a remux (D134).
    pub fn after_jobs(&self) -> AfterJobs {
        self.after_jobs
    }

    pub fn set_after_jobs(&mut self, action: AfterJobs) -> Result<AfterJobs, AppError> {
        self.write(AFTER_JOBS, &action)?;
        self.after_jobs = action;
        Ok(action)
    }

    /// The server put to sleep when all jobs are done after a remux (D162).
    pub fn after_jobs_server(&self) -> Option<u32> {
        self.after_jobs_server
    }

    pub fn set_after_jobs_server(&mut self, id: Option<u32>) -> Result<Option<u32>, AppError> {
        self.write(AFTER_JOBS_SERVER, &id)?;
        self.after_jobs_server = id;
        Ok(id)
    }

    /// Whether mpv draws into the editor of a subtitle (D109), where the system can.
    pub fn mpv_in_editor(&self) -> bool {
        self.mpv_in_editor
    }

    pub fn set_mpv_in_editor(&mut self, on: bool) -> Result<bool, AppError> {
        self.write(MPV_IN_EDITOR, &on)?;
        self.mpv_in_editor = on;
        Ok(on)
    }

    /// Whether the SSH setup guide in Settings › Servers is open.
    pub fn server_guide_open(&self) -> bool {
        self.server_guide_open
    }

    pub fn set_server_guide_open(&mut self, open: bool) -> Result<bool, AppError> {
        self.write(SERVER_GUIDE_OPEN, &open)?;
        self.server_guide_open = open;
        Ok(open)
    }

    /// Which "Speech from" of the Audio sync tab is open (D145).
    pub fn speech_from_open(&self) -> SpeechFromOpen {
        self.speech_from_open
    }

    pub fn set_speech_from_open(
        &mut self,
        open: SpeechFromOpen,
    ) -> Result<SpeechFromOpen, AppError> {
        self.write(SPEECH_FROM_OPEN, &open)?;
        self.speech_from_open = open;
        Ok(open)
    }

    /// What the waveform dock of Audio sync keeps (D148).
    pub fn audio_sync_look(&self) -> AudioSyncLook {
        self.audio_sync_look
    }

    /// Saved inside its limits; the value as saved comes back.
    pub fn set_audio_sync_look(&mut self, look: AudioSyncLook) -> Result<AudioSyncLook, AppError> {
        let look = look.checked();
        self.write(AUDIO_SYNC_LOOK, &look)?;
        self.audio_sync_look = look;
        Ok(look)
    }

    /// The width of the file list (D206), inside its limits.
    pub fn file_list_width(&self) -> u16 {
        self.file_list_width.unwrap_or(FILE_LIST_WIDTHS.default)
    }

    /// Saved inside its limits; the width as saved comes back.
    pub fn set_file_list_width(&mut self, width: u16) -> Result<u16, AppError> {
        let width = checked_file_list_width(width);
        self.write(FILE_LIST_WIDTH, &width)?;
        self.file_list_width = Some(width);
        Ok(width)
    }

    /// Whether the taskbar asks for attention when the jobs end in the background (D210); on
    /// unless switched off.
    pub fn finish_attention(&self) -> bool {
        self.finish_attention.unwrap_or(true)
    }

    pub fn set_finish_attention(&mut self, on: bool) -> Result<bool, AppError> {
        self.write(FINISH_ATTENTION, &on)?;
        self.finish_attention = Some(on);
        Ok(on)
    }

    /// The services and hash setting of the "Online subtitles" tab (D187, D199).
    pub fn online_subtitles(&self) -> OnlineSubtitles {
        self.online_subtitles.clone()
    }

    pub fn set_online_subtitles(
        &mut self,
        value: OnlineSubtitles,
    ) -> Result<OnlineSubtitles, AppError> {
        let value = value.checked();
        self.write(ONLINE_SUBTITLES, &value)?;
        self.online_subtitles = value.clone();
        Ok(value)
    }

    /// The search for a newer Muxo (D177).
    pub fn app_update(&self) -> AppUpdateState {
        self.app_update.clone()
    }

    pub fn set_app_update(&mut self, state: AppUpdateState) -> Result<AppUpdateState, AppError> {
        self.write(APP_UPDATE, &state)?;
        self.app_update = state.clone();
        Ok(state)
    }

    /// How many GB of tracks decoded for Audio sync are kept, the last used ones (D153).
    pub fn decoded_audio_gb(&self) -> u32 {
        self.decoded_audio_gb
            .unwrap_or(audio_align::DECODED_LIMIT_DEFAULT_GB)
    }

    /// Saved inside its limits; the value as saved comes back.
    pub fn set_decoded_audio_gb(&mut self, gb: u32) -> Result<u32, AppError> {
        let gb = checked_decoded_gb(gb);
        self.write(DECODED_AUDIO_GB, &gb)?;
        self.decoded_audio_gb = Some(gb);
        Ok(gb)
    }

    /// The tools panel of the Subtitles tab (D93).
    pub fn subtitle_tools(&self) -> SubtitleTools {
        self.subtitle_tools
    }

    pub fn set_subtitle_tools(&mut self, tools: SubtitleTools) -> Result<SubtitleTools, AppError> {
        self.write(SUBTITLE_TOOLS, &tools)?;
        self.subtitle_tools = tools;
        Ok(tools)
    }

    /// Whether Settings › Logging reads the recent log lines again by itself (D95).
    pub fn log_auto_refresh(&self) -> bool {
        self.log_auto_refresh
    }

    pub fn set_log_auto_refresh(&mut self, on: bool) -> Result<bool, AppError> {
        self.write(LOG_AUTO_REFRESH, &on)?;
        self.log_auto_refresh = on;
        Ok(on)
    }

    /// What the HI removal removes (D66).
    /// Settings › File names (D127).
    pub fn file_naming(&self) -> &FileNaming {
        &self.file_naming
    }

    /// Checks and saves Settings › File names; returns them as kept (templates trimmed). A wrong
    /// template is refused with what is wrong, not quietly replaced.
    pub fn set_file_naming(&mut self, naming: &FileNaming) -> Result<FileNaming, AppError> {
        let naming = naming.checked()?;
        self.write(FILE_NAMING, &naming)?;
        self.file_naming = naming.clone();
        Ok(naming)
    }

    pub fn hi_rules(&self) -> &HiRules {
        &self.hi_rules
    }

    pub fn set_hi_rules(&mut self, rules: HiRules) -> Result<HiRules, AppError> {
        let rules = checked_hi_rules(rules)?;
        self.write(HI_RULES, &rules)?;
        self.hi_rules = rules.clone();
        Ok(rules)
    }

    /// The sync settings (D68), every value checked against its engine's options.
    pub fn sync(&self) -> SyncSettings {
        self.sync.clone().checked()
    }

    /// Sets them; an unknown engine or a wrong value is refused, not quietly replaced.
    pub fn set_sync(&mut self, settings: SyncSettings) -> Result<SyncSettings, AppError> {
        sync::engine(&settings.engine)?;
        for (id, values) in &settings.options {
            let engine = sync::engine(id)?;
            if &sync::resolved_values(engine, Some(values)) != values {
                return Err(AppError::InvalidInput(format!(
                    "A sync option of {} is out of its range.",
                    engine.name
                )));
            }
        }
        let settings = settings.checked();
        self.write(SYNC, &settings)?;
        self.sync = settings.clone();
        Ok(settings)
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

    /// The profiles folded in Settings › Profiles, by name.
    pub fn collapsed_profiles(&self) -> &[String] {
        &self.collapsed_profiles
    }

    /// Saves them as kept: trimmed, without empty names and doubles (ignoring case).
    pub fn set_collapsed_profiles(&mut self, names: Vec<String>) -> Result<Vec<String>, AppError> {
        let names = checked_profile_names(names);
        self.write(COLLAPSED_PROFILES, &names)?;
        self.collapsed_profiles = names.clone();
        Ok(names)
    }

    /// The collapsed sections of `list`, by id (D160).
    pub fn collapsed_groups(&self, list: GroupList) -> &[String] {
        match list {
            GroupList::Files => &self.collapsed_groups,
            GroupList::OnlineSubtitles => &self.collapsed_groups_online,
            GroupList::Subtitles => &self.collapsed_groups_subtitles,
        }
    }

    /// Saves them as kept: trimmed, without empty ids and doubles. Which ids still name a section
    /// only the window knows; it sends only those (D160).
    pub fn set_collapsed_groups(
        &mut self,
        list: GroupList,
        ids: Vec<String>,
    ) -> Result<Vec<String>, AppError> {
        let ids = checked_group_ids(ids);
        self.write(list.key(), &ids)?;
        match list {
            GroupList::Files => self.collapsed_groups = ids.clone(),
            GroupList::OnlineSubtitles => self.collapsed_groups_online = ids.clone(),
            GroupList::Subtitles => self.collapsed_groups_subtitles = ids.clone(),
        }
        Ok(ids)
    }

    /// Saves one setting; without a database only the memory changes.
    fn write(&self, key: &str, value: &impl Serialize) -> Result<(), AppError> {
        if let Some(reason) = &self.unsaved {
            return Err(AppError::InvalidState(format!(
                "Settings are not saved: they could not be read when Muxo started ({reason}). \
                 Restart Muxo."
            )));
        }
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
/// Profile names as `RuleSet::checked` keeps them: trimmed, not empty, each once (ignoring case).
fn checked_profile_names(names: Vec<String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for name in names {
        let name = name.trim();
        if !name.is_empty() && !kept.iter().any(|k| k.to_lowercase() == name.to_lowercase()) {
            kept.push(name.to_owned());
        }
    }
    kept
}

/// Section ids are made by the window from lower-case keys, so doubles are exact matches.
fn checked_group_ids(ids: Vec<String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for id in ids {
        let id = id.trim();
        if !id.is_empty() && !kept.iter().any(|k| k == id) {
            kept.push(id.to_owned());
        }
    }
    kept
}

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
