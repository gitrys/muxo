//! The list of files the user works on. Owned by the backend; the frontend only shows snapshots
//! (AGENTS.md: the backend owns the state).
//!
//! Kept in memory and written through to the `library_files` table (D17), so the list and the
//! analysis results survive a restart. Without a database (D16) it works in memory only.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

use rusqlite::{ErrorCode, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::db::{Db, TableMigrations};
use crate::edits::{FileEdits, MoveDirection, TrackChange};
use crate::external::{self, ExternalSubtitle};
use crate::ffprobe;
use crate::jobs::ActiveJobs;
use crate::language::LanguageTag;
use crate::mkvmerge::{Track, TrackKind};
use crate::output_name::FileNaming;
use crate::proposal::{self, GivenOriginal, Proposal};
use crate::reach;
use crate::remux::RemuxOutcome;
use crate::rules::RuleSet;
use crate::seen::{self, SeenKind, SeenValue};
use crate::series::{self, SeriesInfo};
use crate::title;
use crate::tmdb::{LocalTitle, Query, Target, TmdbFound, TmdbType};

mod done;
mod facts;
pub use facts::{AddedSubtitle, FileFacts, OriginalSource};
mod edits;
mod history;
mod job_lock;
pub use edits::{EditsApplied, LayoutCheck, TrackEdit};
pub use history::{Direction, HistoryState, HistoryStepped, MAX_STEPS};
mod languages;
mod load;
mod loose;
pub use loose::{LOOSE_ID, LOOSE_MIGRATIONS, LooseRow, LooseSubtitle};
mod subdl;
mod subtitles;
mod tmdb;

pub const MIGRATIONS: TableMigrations = TableMigrations {
    table: "library_files",
    steps: &[
        "CREATE TABLE library_files (
        path TEXT PRIMARY KEY NOT NULL,
        name TEXT NOT NULL,
        position INTEGER NOT NULL,
        status TEXT NOT NULL,
        tracks TEXT,
        error TEXT,
        file_size INTEGER,
        file_modified INTEGER,
        added_at INTEGER NOT NULL
    );",
        // v2: original language set by hand (MVP 3c-1).
        "ALTER TABLE library_files ADD COLUMN original_language TEXT;",
        // v3: the user's changes to the proposal, as JSON (MVP 3c-2a, D23).
        "ALTER TABLE library_files ADD COLUMN edits TEXT;",
        // v4: where and when the file was last remuxed (MVP 4a, D27), as JSON.
        "ALTER TABLE library_files ADD COLUMN remuxed TEXT;",
        // v5: the TMDB answer for a film (MVP 6a, D29), as JSON.
        "ALTER TABLE library_files ADD COLUMN tmdb TEXT;",
        // v6: automatic TMDB answers are looked up again, as ties now go to TMDB's first (D29,
        // addendum on ties); answers chosen by hand stay. Unreadable JSON is dropped as well.
        "UPDATE library_files SET tmdb = NULL WHERE tmdb IS NOT NULL
         AND (CASE WHEN json_valid(tmdb) THEN COALESCE(json_extract(tmdb, '$.byHand'), 0) ELSE 0 END) = 0;",
        // v7: subtitle files added to the video (MVP 8, D34), as JSON.
        "ALTER TABLE library_files ADD COLUMN external_subtitles TEXT;",
        // v8: analysed files are read once more for the frame rate of their video tracks (D163):
        // forgetting the size and time of change makes the stored result count as outdated. The
        // user's changes and TMDB answers stay; the new analysis drops the remux mark (`set_result`,
        // D27), so remuxed files show as not remuxed (D163, addendum).
        "UPDATE library_files SET file_size = NULL, file_modified = NULL WHERE status = 'ready';",
    ],
};

/// TMDB answers for whole series, by series key (MVP 6a, D29): one lookup serves all episodes,
/// and stays when the episodes are removed, like `series_languages`.
pub const SERIES_TMDB_MIGRATIONS: TableMigrations = TableMigrations {
    table: "series_tmdb",
    steps: &[
        "CREATE TABLE series_tmdb (
        series_key TEXT PRIMARY KEY NOT NULL,
        result TEXT NOT NULL
    );",
        // v2: like library_files v6, automatic answers are looked up again.
        "DELETE FROM series_tmdb
         WHERE (CASE WHEN json_valid(result) THEN COALESCE(json_extract(result, '$.byHand'), 0) ELSE 0 END) = 0;",
    ],
};

/// Original languages set by hand for a whole series, by series key (D18); kept when the
/// episodes are removed, so they apply again when added later.
pub const SERIES_MIGRATIONS: TableMigrations = TableMigrations {
    table: "series_languages",
    steps: &["CREATE TABLE series_languages (
        series_key TEXT PRIMARY KEY NOT NULL,
        language TEXT NOT NULL
    );"],
};

/// The rules for proposals (D26): one row with the rule set as JSON; none means the defaults.
pub const RULES_MIGRATIONS: TableMigrations = TableMigrations {
    table: "rules",
    steps: &["CREATE TABLE rules (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        rule_set TEXT NOT NULL
    );"],
};

/// Sets a file to a new status and drops its stored result, so it is analysed again. Not for a file
/// that is only missing: its result counts again when it comes back (D229).
const RESET_STATUS: &str = "UPDATE library_files SET status = ?2, tracks = NULL, error = NULL,
     file_size = NULL, file_modified = NULL WHERE path = ?1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum FileStatus {
    /// Added, not analysed yet.
    Pending,
    Ready {
        /// The file's own tracks, then those of its added subtitle files (D34). Only the own ones
        /// are stored; tell them apart with [`Track::is_own`].
        tracks: Vec<Track>,
        /// What to do with the tracks (D22). Computed from the tracks, never stored, so changed
        /// rules apply to saved lists too.
        proposal: Box<Proposal>,
    },
    Failed {
        error: AppError,
    },
    /// The file no longer exists at its path (found on start); it stays until the user removes it.
    Missing,
}

impl FileStatus {
    /// An analysed file with its tracks and the proposal for them.
    fn ready(
        tracks: Vec<Track>,
        rules: &RuleSet,
        given: Option<GivenOriginal>,
        edits: &FileEdits,
        title: &str,
    ) -> FileStatus {
        let proposal = proposal::propose_with(&tracks, rules, given, edits, title);
        FileStatus::Ready {
            tracks,
            proposal: Box::new(proposal),
        }
    }

    fn key(&self) -> &'static str {
        match self {
            FileStatus::Pending => "pending",
            FileStatus::Ready { .. } => "ready",
            FileStatus::Failed { .. } => "failed",
            FileStatus::Missing => "missing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFile {
    /// Full path, also the key of the entry.
    pub path: String,
    pub name: String,
    pub status: FileStatus,
    /// Show, season and episode when the file is an episode (D18); `None` for a movie. Derived
    /// from the path, not stored, so improved rules apply to saved lists too.
    pub series: Option<SeriesInfo>,
    /// Original language set by hand for this file; wins over the series setting.
    pub original_language: Option<LanguageTag>,
    /// Original language set by hand for the file's series, if it is an episode.
    pub series_language: Option<LanguageTag>,
    /// The user's changes to the proposal (D23); the proposal shows their effect.
    #[serde(skip)]
    pub(crate) edits: FileEdits,
    /// A notice shown with the file until its next change: why the user's changes were dropped
    /// (the tracks changed), or which subtitle files next to it were not added (D34).
    pub notice: Option<String>,
    /// Set once the file is remuxed (D27); dropped by a change by hand or a new analysis.
    pub remuxed: Option<Remuxed>,
    /// TMDB's answer for a film (D29); `None` while it was not looked up.
    pub tmdb: Option<TmdbFound>,
    /// TMDB's answer for the file's series, if it is an episode.
    pub series_tmdb: Option<TmdbFound>,
    /// Title and year for the heading of the details (D49), from the file name; derived, not
    /// stored, like `series`.
    pub title: title::TitleYear,
    /// Bytes when the file was analysed last; `None` before its first analysis. For the size of
    /// the list in its footer, so it is not read from the disk again.
    pub size: Option<f64>,
    /// Subtitle files added to the video (D34); their tracks follow the file's own in `status`.
    #[serde(skip)]
    pub(crate) external: Vec<ExternalSubtitle>,
    /// What follows from the list for the window (D84); filled in for each snapshot only.
    pub facts: FileFacts,
}

/// A file name without its extension.
fn stem_of(name: &str) -> String {
    Path::new(name).file_stem().map_or_else(
        || name.to_owned(),
        |stem| stem.to_string_lossy().into_owned(),
    )
}

/// The heading of a file's details (D49) from its name.
fn heading_of(name: &str, series: Option<&SeriesInfo>) -> title::TitleYear {
    title::heading(&stem_of(name), series.is_some())
}

/// The file's own tracks followed by those of its added subtitles (D34), each marked missing
/// when its copy is gone.
fn with_external(own: Vec<Track>, external: &[ExternalSubtitle]) -> Vec<Track> {
    let mut tracks: Vec<Track> = own.into_iter().filter(Track::is_own).collect();
    tracks.extend(external.iter().map(ExternalSubtitle::current_track));
    tracks
}

impl LibraryFile {
    /// The file name without its extension: the video title when the rules say so (D24).
    fn title_stem(&self) -> String {
        stem_of(&self.name)
    }

    /// The original language for the proposal when one is known from outside the file: set by
    /// hand for the file, else for its series, else from TMDB (the series' match for an episode,
    /// the file's for a film). TMDB wins over the Original flag in the file (D29), which the
    /// proposal only uses without a given language.
    fn given_original(&self) -> Option<GivenOriginal> {
        if let Some(language) = &self.original_language {
            return Some(GivenOriginal {
                language: language.clone(),
                reason: "Set by you for this file".to_owned(),
            });
        }
        if let (Some(series), Some(language)) = (&self.series, &self.series_language) {
            return Some(GivenOriginal {
                language: language.clone(),
                reason: format!("Set by you for the series {}", series.name),
            });
        }
        let tmdb = if self.series.is_some() {
            &self.series_tmdb
        } else {
            &self.tmdb
        };
        let found = tmdb.as_ref()?.found.as_ref()?;
        Some(GivenOriginal {
            language: found.original_language.clone()?,
            reason: found.reason(),
        })
    }

    /// What to ask TMDB for this file, unless a language set by hand makes it needless: the
    /// series by its name (episodes), else the film by title and year from the file name.
    fn tmdb_query(&self) -> Option<(Target, Query)> {
        if self.original_language.is_some() || self.status == FileStatus::Missing {
            return None;
        }
        match &self.series {
            Some(series) => {
                if self.series_language.is_some() || self.series_tmdb.is_some() {
                    return None;
                }
                let name = title::title_and_year(&series.name);
                Some((
                    Target::Series(series.key.clone()),
                    Query {
                        title: name.title,
                        year: name.year,
                        series: true,
                    },
                ))
            }
            None => {
                if self.tmdb.is_some() {
                    return None;
                }
                let name = title::title_and_year(&self.title_stem());
                Some((
                    Target::File(self.path.clone()),
                    Query {
                        title: name.title,
                        year: name.year,
                        series: false,
                    },
                ))
            }
        }
    }

    /// Drops the user's order of a kind where the rules give the same order anyway (after a move
    /// back, a reset or a change that keeps or removes tracks), so it does not count as a change.
    fn tidy_order(&mut self, rules: &RuleSet) {
        let FileStatus::Ready { tracks, .. } = &self.status else {
            return;
        };
        if self.edits.order().is_empty() {
            return;
        }
        let given = self.given_original();
        let title = self.title_stem();
        let now = proposal::propose_with(tracks, rules, given.clone(), &self.edits, &title);
        let mut kinds: Vec<TrackKind> = Vec::new();
        for id in self.edits.order() {
            if let Some(kind) = tracks.iter().find(|t| t.id == *id).map(|t| t.kind)
                && !kinds.contains(&kind)
            {
                kinds.push(kind);
            }
        }
        for kind in kinds {
            let mut without = self.edits.clone();
            without.set_order(tracks, kind, Vec::new());
            let by_rules = proposal::propose_with(tracks, rules, given.clone(), &without, &title);
            if kept_of_kind(&by_rules, tracks, kind) == kept_of_kind(&now, tracks, kind) {
                self.edits = without;
            }
        }
    }

    /// Makes the proposal again, after the original language or the user's changes changed.
    fn refresh_proposal(&mut self, rules: &RuleSet) {
        let given = self.given_original();
        let title = self.title_stem();
        if let FileStatus::Ready { tracks, proposal } = &mut self.status {
            **proposal = proposal::propose_with(tracks, rules, given, &self.edits, &title);
        }
    }
}

/// Where and when a file was last remuxed (D27).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Remuxed {
    /// The new file.
    pub output: String,
    /// Milliseconds since 1970-01-01 UTC.
    #[specta(type = f64)]
    pub at_ms: i64,
    /// mkvmerge's or mkvpropedit's warnings, if it wrote the file with some.
    pub warnings: Option<String>,
    /// How the new file differs from the plan, as read after the remux (D131); empty when it is
    /// as planned, after Quick-Edit, and in records saved before D131.
    #[serde(default)]
    pub differences: Vec<String>,
    /// Edited in place by Quick-Edit (D28): `output` is the file itself. Missing in records
    /// saved before MVP 5, which are all remuxes.
    #[serde(default)]
    pub in_place: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub files: Vec<LibraryFile>,
    /// Set when changes are not saved, so they only live until the app closes, or when something
    /// stored could not be read at the start.
    pub warning: Option<String>,
    /// Set when the saved rules could not be read; the defaults apply until rules are saved.
    pub rules_notice: Option<String>,
    /// Channel counts and subtitle codecs without a name, new since the last notice (D46).
    pub new_unnamed: Vec<SeenValue>,
    /// What undo and redo would change (D63).
    pub history: HistoryState,
    /// The added subtitles by their name, for the folder sidebar (D44, D84).
    pub added_subtitles: Vec<AddedSubtitle>,
    /// Subtitles in the Subtitles tab without a video (D116).
    pub loose_subtitles: Vec<LooseRow>,
}

/// Size and modification time of a file when it was analysed; a different value on start means
/// the file changed and is analysed again. An audio merge keeps one in its job (D218).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileStamp {
    pub size: u64,
    /// Milliseconds since 1970-01-01 UTC.
    pub modified_ms: i64,
}

impl FileStamp {
    /// The stamp of the file now; `None` if it cannot be read (e.g. it no longer exists).
    pub fn of(path: &Path) -> Option<FileStamp> {
        let metadata = std::fs::metadata(path).ok()?;
        let modified = metadata.modified().ok()?;
        let modified_ms = match modified.duration_since(UNIX_EPOCH) {
            Ok(d) => i64::try_from(d.as_millis()).unwrap_or(i64::MAX),
            Err(e) => -i64::try_from(e.duration().as_millis()).unwrap_or(i64::MAX),
        };
        Some(FileStamp {
            size: metadata.len(),
            modified_ms,
        })
    }
}

/// Refuses to write from or into `file` when it is not the one that was analysed (D219): its
/// tracks may be others now, though their numbers still fit. `analysed` is
/// [`Library::analysed_stamp`]; without one nobody knows, which counts as changed.
pub fn check_unchanged(file: &Path, analysed: Option<FileStamp>) -> Result<(), AppError> {
    match FileStamp::of(file) {
        None => Err(AppError::Io(format!("{} was not found.", file.display()))),
        now if now == analysed => Ok(()),
        _ => Err(AppError::InvalidState(format!(
            "{} changed since it was analysed. Nothing was written. Re-analyse it first and check the tracks.",
            file.file_name()
                .map_or_else(|| file.to_string_lossy(), |n| n.to_string_lossy())
        ))),
    }
}

/// What adding paths did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Added {
    /// New entries, plus listed entries that were missing and exist again: these need an analysis.
    pub to_analyze: Vec<PathBuf>,
    pub added: usize,
    pub already_listed: usize,
}

#[derive(Debug, Default)]
pub struct Library {
    files: Vec<LibraryFile>,
    /// The stamp each file was analysed at, by its key (D219); as stored with the result.
    stamps: HashMap<String, FileStamp>,
    /// The stamp of the stored result of each file that is missing, or was until its new analysis
    /// (D229): the row in the database stays as it is, so nothing is lost while a server is off.
    gone: HashMap<String, FileStamp>,
    /// Original languages set by hand for whole series, by series key.
    series_languages: HashMap<String, LanguageTag>,
    /// TMDB's answers for whole series, by series key (D29).
    series_tmdb: HashMap<String, TmdbFound>,
    db: Option<Arc<Db>>,
    /// What was lost on loading, or that the list is not saved at all; shown until the user closes
    /// it, a save does not take it back (D232).
    lasting_warning: Option<String>,
    /// The last failure to save; shown until every change is stored.
    save_warning: Option<String>,
    /// The changes that failure left unsaved.
    unsaved: UnsavedWrites,
    /// The rules proposals are made with (D26); shared so a change can borrow them while it
    /// changes a file.
    rules: Arc<RuleSet>,
    rules_notice: Option<String>,
    /// Channel counts and subtitle codecs the rules have no name for, seen by an analysis for the
    /// first time (D46); told to the user until dismissed.
    new_unnamed: Vec<SeenValue>,
    /// The user's changes to take back and make again (D63); in memory only.
    history: history::History,
    /// Files added and not analysed since (D96): only these take the subtitle files next to them,
    /// so a file exported there later does not become a track on the next analysis. In memory
    /// only; on loading, a file never analysed counts as new again.
    unanalysed_new: HashSet<String>,
    /// Subtitles in the Subtitles tab without a video (D116), in the order they were added.
    loose: Vec<LooseSubtitle>,
    /// Settings › File names (D127), given by the app from its settings: the remux and the TMDB
    /// lookup read them here.
    file_naming: FileNaming,
    /// The jobs whose files no change by hand may touch (ta09 B2); `None` without a job system,
    /// when nothing is remuxed and so nothing is locked.
    job_lock: Option<ActiveJobs>,
}

impl Library {
    /// Whether the analysis of `path` takes the subtitle files next to it (D96): only while the
    /// file is new, i.e. added and not analysed since.
    pub fn takes_sidecars(&self, path: &Path) -> bool {
        self.unanalysed_new.contains(&path_key(path))
    }

    /// `path` was analysed: from now on it is no longer new (D96).
    pub fn analysed_once(&mut self, path: &Path) {
        self.unanalysed_new.remove(&path_key(path));
    }

    /// A list that is not saved (no database available).
    pub fn in_memory() -> Library {
        Library::default()
    }

    /// A list that is not saved because the saved one could not be opened; every snapshot says so.
    pub fn unsaved(reason: &AppError) -> Library {
        Library {
            lasting_warning: Some(format!(
                "The file list is not saved and is lost when Muxo closes: {reason}"
            )),
            ..Library::default()
        }
    }

    pub fn contains(&self, path: &str) -> bool {
        self.files.iter().any(|f| f.path == path)
    }

    /// The paths of all listed files, in list order.
    pub fn paths(&self) -> Vec<PathBuf> {
        self.files.iter().map(|f| PathBuf::from(&f.path)).collect()
    }

    /// True if the file is listed and waits for an analysis (`analysis::analyze` skips the rest).
    pub fn needs_analysis(&self, path: &Path) -> bool {
        let key = path_key(path);
        self.files
            .iter()
            .any(|f| f.path == key && f.status == FileStatus::Pending)
    }

    /// The listed file `path`, without copying the list (ta_06 B4).
    pub fn file(&self, path: &str) -> Option<&LibraryFile> {
        self.files.iter().find(|f| f.path == path)
    }

    /// The stamp the tracks of `path` were read at, for [`check_unchanged`].
    pub fn analysed_stamp(&self, path: &str) -> Option<FileStamp> {
        self.stamps.get(path).copied()
    }

    /// The listed file `path` to change, or why there is none.
    fn listed_mut(&mut self, path: &str) -> Result<&mut LibraryFile, AppError> {
        self.files
            .iter_mut()
            .find(|f| f.path == path)
            .ok_or_else(|| AppError::InvalidState(format!("{path} is not in the file list.")))
    }

    /// The listed files in list order.
    pub fn files(&self) -> &[LibraryFile] {
        &self.files
    }

    pub fn snapshot(&self) -> LibrarySnapshot {
        LibrarySnapshot {
            // The facts are made here, the one place, so every snapshot has them current (D84).
            files: self
                .files
                .iter()
                .map(|file| LibraryFile {
                    facts: file.facts(),
                    ..file.clone()
                })
                .collect(),
            warning: match &self.save_warning {
                Some(warning) => Some(joined(self.lasting_warning.as_deref(), warning)),
                None => self.lasting_warning.clone(),
            },
            rules_notice: self.rules_notice.clone(),
            new_unnamed: self.new_unnamed.clone(),
            history: self.history.state(),
            added_subtitles: facts::added_subtitles(&self.files),
            loose_subtitles: self.loose_rows(),
        }
    }

    /// The language codes with a region or script of the analysed files in the list, each with
    /// the name `naming` gives it (D179, the preview of the rule editor).
    pub fn language_name_preview(
        &self,
        naming: &crate::rules::Naming,
    ) -> Vec<crate::proposal::LanguageNamePreview> {
        crate::proposal::preview_language_names(
            naming,
            self.files.iter().filter_map(|file| match &file.status {
                FileStatus::Ready { tracks, proposal } => {
                    Some((tracks.as_slice(), proposal.as_ref()))
                }
                _ => None,
            }),
        )
    }

    /// Every channel count and codec seen in analysed files, with the number of files (D46);
    /// empty without a database.
    pub fn seen_values(&self) -> Result<Vec<SeenValue>, AppError> {
        match &self.db {
            Some(db) => db.read(seen::list),
            None => Ok(Vec::new()),
        }
    }

    /// Forgets the values seen; files analysed later fill the list again.
    pub fn forget_seen_values(&mut self) -> Result<(), AppError> {
        self.new_unnamed.clear();
        match &self.db {
            Some(db) => db.write(seen::forget),
            None => Ok(()),
        }
    }

    /// The user saw the notice of new values without a name.
    pub fn dismiss_new_unnamed(&mut self) {
        self.new_unnamed.clear();
    }

    /// Records the values of an analysed file (D46) and keeps those seen for the first time that
    /// the rules have no name for: channel counts and subtitle codecs. A failure is logged; the
    /// analysis result stands.
    fn record_seen(&mut self, key: &str, tracks: &[Track]) {
        let Some(db) = &self.db else {
            return;
        };
        let new = match db.write(|t| seen::record(t, key, tracks)) {
            Ok(new) => new,
            Err(e) => {
                log::warn!("The track values of {key} could not be noted: {e}");
                return;
            }
        };
        for value in new {
            if told_unnamed(&self.rules, &value) && !self.new_unnamed.contains(&value) {
                self.new_unnamed.push(value);
            }
        }
    }

    /// The rules proposals are made with.
    pub fn rules(&self) -> &RuleSet {
        &self.rules
    }

    /// Checks and saves the rules, then makes every proposal again with them. The user's changes
    /// to files stay as they are (D26). If saving fails, the old rules stay in effect.
    pub fn set_rules(&mut self, rules: RuleSet) -> Result<(), AppError> {
        let rules = rules.checked()?;
        if let Some(db) = &self.db {
            let json = serde_json::to_string(&rules).map_err(|e| {
                AppError::InvalidState(format!("The rules could not be written: {e}"))
            })?;
            db.write(|t| {
                t.execute(
                    "INSERT INTO rules (id, rule_set) VALUES (1, ?1)
                     ON CONFLICT(id) DO UPDATE SET rule_set = excluded.rule_set",
                    [json],
                )
            })?;
        }
        self.apply_rules(rules);
        Ok(())
    }

    /// Goes back to the default rules and drops the saved ones.
    pub fn reset_rules(&mut self) -> Result<(), AppError> {
        if let Some(db) = &self.db {
            db.write(|t| t.execute("DELETE FROM rules", []))?;
        }
        self.apply_rules(RuleSet::default());
        Ok(())
    }

    fn apply_rules(&mut self, rules: RuleSet) {
        self.rules = Arc::new(rules);
        self.rules_notice = None;
        let rules = Arc::clone(&self.rules);
        // What got a name meanwhile is no longer news (D46).
        self.new_unnamed.retain(|value| told_unnamed(&rules, value));
        for file in &mut self.files {
            file.refresh_proposal(&rules);
        }
    }

    /// Adds the files as pending, in the given order after the existing ones. A listed file that
    /// was missing and exists again is set to pending and analysed again.
    pub fn add_pending(&mut self, paths: Vec<PathBuf>) -> Added {
        let mut added = Added::default();
        let mut new_rows = Vec::new();
        let mut reappeared = Vec::new();
        for path in paths {
            let key = path_key(&path);
            if let Some(file) = self.files.iter_mut().find(|f| f.path == key) {
                added.already_listed += 1;
                if file.status == FileStatus::Missing && path.exists() {
                    file.status = FileStatus::Pending;
                    // Added again: it takes the subtitles next to it again (D96).
                    self.unanalysed_new.insert(key.clone());
                    // A stored result stays until the new one: Muxo may close before it.
                    if !self.gone.contains_key(&key) {
                        reappeared.push(key);
                    }
                    added.to_analyze.push(path);
                }
                continue;
            }
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| key.clone());
            let series = series::detect(&path);
            let series_language = series
                .as_ref()
                .and_then(|s| self.series_languages.get(&s.key).cloned());
            let series_tmdb = series
                .as_ref()
                .and_then(|s| self.series_tmdb.get(&s.key).cloned());
            self.files.push(LibraryFile {
                title: heading_of(&name, series.as_ref()),
                path: key.clone(),
                name: name.clone(),
                status: FileStatus::Pending,
                series,
                original_language: None,
                series_language,
                edits: FileEdits::default(),
                notice: None,
                remuxed: None,
                tmdb: None,
                series_tmdb,
                size: None,
                external: Vec::new(),
                facts: FileFacts::default(),
            });
            self.unanalysed_new.insert(key.clone());
            new_rows.push((key, name));
            added.added += 1;
            added.to_analyze.push(path);
        }

        self.save(move |t| {
            let next: i64 = t.query_row(
                "SELECT COALESCE(MAX(position), -1) + 1 FROM library_files",
                [],
                |r| r.get(0),
            )?;
            let now = now_ms();
            for (offset, (path, name)) in new_rows.iter().enumerate() {
                t.execute(
                    "INSERT INTO library_files (path, name, position, status, added_at)
                     VALUES (?1, ?2, ?3, 'pending', ?4)",
                    params![path, name, next + offset as i64, now],
                )?;
            }
            for path in &reappeared {
                t.execute(
                    "UPDATE library_files SET status = 'pending' WHERE path = ?1",
                    [path],
                )?;
            }
            Ok(())
        });
        added
    }

    /// Stores the analysis result of a file and the stamp it was analysed at. Returns false if the
    /// file is not in the list (e.g. it was removed while being analysed).
    pub fn set_result(
        &mut self,
        path: &Path,
        result: Result<Vec<Track>, AppError>,
        stamp: Option<FileStamp>,
    ) -> bool {
        let key = path_key(path);
        if !self.files.iter().any(|f| f.path == key) {
            return false;
        }
        if let Ok(tracks) = &result {
            self.record_seen(&key, tracks);
        }
        let Some(file) = self.files.iter_mut().find(|f| f.path == key) else {
            return false;
        };
        file.status = match result {
            Ok(tracks) => {
                // Changes made on other tracks would hit the wrong ones: drop them and say so.
                if !file.edits.fits(&tracks) {
                    file.edits = FileEdits::default();
                    file.notice = Some(
                        "Your changes were dropped because the tracks of the file changed."
                            .to_owned(),
                    );
                }
                FileStatus::ready(
                    with_external(tracks, &file.external),
                    &self.rules,
                    file.given_original(),
                    &file.edits,
                    &file.title_stem(),
                )
            }
            Err(error) => FileStatus::Failed { error },
        };
        let (tracks, error) = match &file.status {
            // Only the file's own tracks; the added subtitles are stored on their own (D34).
            FileStatus::Ready { tracks, .. } => {
                let own: Vec<&Track> = tracks.iter().filter(|t| t.is_own()).collect();
                (serde_json::to_string(&own).ok(), None)
            }
            FileStatus::Failed { error } => (None, serde_json::to_string(error).ok()),
            _ => (None, None),
        };
        // A new analysis means the file is looked at anew: its remux is no longer the last word.
        // Not when the file was only away and is back unchanged (D229). A failed analysis is not
        // about such a file (it was read before), so it still counts as unchanged for the next.
        let keep_done = self
            .gone
            .get(&key)
            .is_some_and(|was| stamp.is_none_or(|now| now == *was));
        if !keep_done {
            file.remuxed = None;
        }
        if !keep_done || matches!(file.status, FileStatus::Ready { .. }) {
            self.gone.remove(&key);
        }
        match stamp {
            Some(stamp) => {
                file.size = Some(stamp.size as f64);
                self.stamps.insert(key.clone(), stamp);
            }
            None => {
                self.stamps.remove(&key);
            }
        }
        let status = file.status.key();
        let edits = file.edits.to_json();
        self.save(move |t| {
            t.execute(
                "UPDATE library_files SET status = ?2, tracks = ?3, error = ?4, file_size = ?5,
                 file_modified = ?6, edits = ?7,
                 remuxed = CASE WHEN ?8 THEN remuxed ELSE NULL END WHERE path = ?1",
                params![
                    key,
                    status,
                    tracks,
                    error,
                    stamp.map(|s| s.size as i64),
                    stamp.map(|s| s.modified_ms),
                    edits,
                    keep_done
                ],
            )
        });
        true
    }

    /// [`Library::set_result`] for a file an audio track was added to at `place` among its own
    /// tracks ("Replace source", D141 addendum): the changes move onto the new track IDs instead
    /// of being dropped, and are stored with the result.
    pub fn set_result_after_merge(
        &mut self,
        path: &Path,
        result: Result<Vec<Track>, AppError>,
        stamp: Option<FileStamp>,
        place: usize,
    ) -> bool {
        let key = path_key(path);
        if let (Ok(tracks), Some(file)) = (&result, self.files.iter_mut().find(|f| f.path == key))
            && let Some(moved) = file.edits.with_track_inserted(place, tracks)
        {
            file.edits = moved;
        }
        self.set_result(path, result, stamp)
    }

    /// Drops the results of the listed files among `paths` and returns those to analyse again, in
    /// list order. Pending files are skipped (they wait already); a file that is gone becomes
    /// `Missing`. Paths that are not listed are ignored. Asks the disk while the list is borrowed:
    /// with a shared list use [`reset_unlocked`] with [`Library::reanalyze_candidates`] (D114).
    pub fn reanalyze(&mut self, paths: &[String]) -> Vec<PathBuf> {
        let candidates = self.reanalyze_candidates(paths);
        let found = candidates.iter().map(|p| p.exists()).collect::<Vec<_>>();
        self.apply_reset(&candidates, &found)
    }

    /// After a tool was installed: returns the files to analyse again, i.e. those that failed for a
    /// reason outside the file (anything but `UnsupportedFile`) and those whose subtitle counts are
    /// unknown (ffprobe was missing). Their results are dropped like with [`Library::reanalyze`],
    /// which says how to do it on a shared list.
    pub fn retry_after_tool_install(&mut self) -> Vec<PathBuf> {
        let candidates = self.tool_retry_candidates();
        let found = candidates.iter().map(|p| p.exists()).collect::<Vec<_>>();
        self.apply_reset(&candidates, &found)
    }

    /// The files [`Library::reanalyze`] resets, without asking the disk.
    pub fn reanalyze_candidates(&self, paths: &[String]) -> Vec<PathBuf> {
        let paths: HashSet<&str> = paths.iter().map(String::as_str).collect();
        self.reset_candidates(|file| paths.contains(file.path.as_str()))
    }

    /// The files [`Library::retry_after_tool_install`] resets, without asking the disk.
    pub fn tool_retry_candidates(&self) -> Vec<PathBuf> {
        self.reset_candidates(|file| match &file.status {
            FileStatus::Failed { error } => is_environment_failure(error),
            FileStatus::Ready { tracks, .. } => ffprobe::needs_counting(tracks),
            FileStatus::Pending | FileStatus::Missing => false,
        })
    }

    /// The selected files that are not pending, in list order.
    fn reset_candidates(&self, select: impl Fn(&LibraryFile) -> bool) -> Vec<PathBuf> {
        self.files
            .iter()
            .filter(|file| file.status != FileStatus::Pending && select(file))
            .map(|file| PathBuf::from(&file.path))
            .collect()
    }

    /// Sets each of `candidates` to pending when `found` says it exists, else to `Missing`, and
    /// saves that. Returns the files set to pending. A candidate removed or set to pending since
    /// it was chosen is left alone: the list may have changed while the disk was asked. The stored
    /// result of a file that is gone, or was until now, stays (D229).
    pub fn apply_reset(&mut self, candidates: &[PathBuf], found: &[bool]) -> Vec<PathBuf> {
        let found: HashMap<&Path, bool> = candidates
            .iter()
            .map(PathBuf::as_path)
            .zip(found.iter().copied())
            .collect();
        let mut to_analyze = Vec::new();
        let mut changed = Vec::new();
        for file in self.files.iter_mut() {
            if file.status == FileStatus::Pending {
                continue;
            }
            let path = PathBuf::from(&file.path);
            let Some(exists) = found.get(path.as_path()).copied() else {
                continue;
            };
            if exists {
                file.status = FileStatus::Pending;
                to_analyze.push(path);
            } else if file.status == FileStatus::Missing {
                continue;
            } else {
                file.status = FileStatus::Missing;
                if let Some(stamp) = self.stamps.get(&file.path) {
                    self.gone.insert(file.path.clone(), *stamp);
                }
            }
            if !self.gone.contains_key(&file.path) {
                changed.push((file.path.clone(), file.status.key()));
            }
        }
        if !changed.is_empty() {
            self.save(move |t| {
                for (path, status) in &changed {
                    t.execute(RESET_STATUS, params![path, status])?;
                }
                Ok(())
            });
        }
        to_analyze
    }

    /// Removes the files from the list (not from the disk). Returns how many were listed.
    pub fn remove(&mut self, paths: &[String]) -> usize {
        let before = self.files.len();
        self.files.retain(|f| !paths.contains(&f.path));
        self.gone.retain(|path, _| !paths.contains(path));
        let removed = before - self.files.len();
        let paths = paths.to_vec();
        self.save(move |t| {
            for path in &paths {
                t.execute("DELETE FROM library_files WHERE path = ?1", [path])?;
            }
            Ok(())
        });
        removed
    }

    /// Runs a write against the database, if there is one. A failure keeps the change in memory and
    /// the write for the next save, which runs all of them again in their order (D232); until they
    /// are stored, the snapshot's warning says so.
    fn save<T>(
        &mut self,
        write: impl Fn(&rusqlite::Transaction<'_>) -> rusqlite::Result<T> + Send + 'static,
    ) {
        let Some(db) = &self.db else {
            return;
        };
        self.unsaved.push(Box::new(move |t| write(t).map(drop)));
        loop {
            // A write the database refuses for what it says would hold up all later ones.
            let refused = Cell::new(None);
            let result = db.write(|t| {
                for (index, write) in self.unsaved.0.iter().enumerate() {
                    if let Err(e) = write(t) {
                        if e.sqlite_error_code() == Some(ErrorCode::ConstraintViolation) {
                            refused.set(Some(index));
                        }
                        return Err(e);
                    }
                }
                Ok(())
            });
            match (result, refused.get()) {
                (Ok(()), _) => {
                    self.unsaved.0.clear();
                    self.save_warning = None;
                }
                (Err(e), Some(index)) => {
                    log::error!("A change to the file list was refused by the database: {e}");
                    self.lasting_warning = Some(joined(
                        self.lasting_warning.as_deref(),
                        &format!("A change to the file list could not be saved: {e}"),
                    ));
                    drop(self.unsaved.0.remove(index));
                    continue;
                }
                (Err(e), None) => {
                    self.save_warning = Some(format!(
                        "The file list could not be saved. Muxo tries again with the next change; \
                         until then the changes are lost when it closes: {e}"
                    ));
                }
            }
            return;
        }
    }
}

type Write = Box<dyn Fn(&rusqlite::Transaction<'_>) -> rusqlite::Result<()> + Send>;

/// The writes that are not in the database yet, oldest first (D232).
#[derive(Default)]
struct UnsavedWrites(Vec<Write>);

impl UnsavedWrites {
    fn push(&mut self, write: Write) {
        self.0.push(write);
    }
}

impl fmt::Debug for UnsavedWrites {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "UnsavedWrites({})", self.0.len())
    }
}

/// Two messages as one, each once.
fn joined(first: Option<&str>, second: &str) -> String {
    match first {
        Some(first) if first.contains(second) => first.to_owned(),
        Some(first) => format!("{first} {second}"),
        None => second.to_owned(),
    }
}

/// The kept tracks of `kind` in the proposed order; the same rule as `TrackProposal.movable`.
fn kept_of_kind(proposal: &Proposal, tracks: &[Track], kind: TrackKind) -> Vec<u32> {
    crate::proposal::kept_of_kind(&proposal.tracks, tracks, kind)
}

/// Matroska takes long names, but a track name is one line; more than this is a typing slip.
const MAX_NAME_CHARS: usize = 255;

/// A track name typed by the user, trimmed; refused if it spans lines, holds control characters
/// or is too long. Empty means "no title".
fn checked_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();
    if name.chars().any(char::is_control) {
        return Err(AppError::InvalidInput(
            "A track name must be a single line without control characters.".to_owned(),
        ));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::InvalidInput(format!(
            "A track name can have at most {MAX_NAME_CHARS} characters."
        )));
    }
    Ok(name.to_owned())
}

/// Whether a value seen is one the user is told about while the rules have no name for it (D46):
/// a channel count without a channel name, or a subtitle codec without a format.
fn told_unnamed(rules: &RuleSet, value: &SeenValue) -> bool {
    match (value.kind, value.track_kind) {
        (SeenKind::Channels, _) => value
            .value
            .parse::<u32>()
            .is_ok_and(|n| !rules.naming.channels.iter().any(|(c, _)| *c == n)),
        (SeenKind::Codec, TrackKind::Subtitles) => !rules
            .subtitle_duplicates
            .formats
            .iter()
            .any(|(codec, _)| codec.eq_ignore_ascii_case(&value.value)),
        _ => false,
    }
}

/// Saved rules, brought to the current form (`rules::migrate_stored`) and checked like rules from
/// the editor; the reason when they cannot be used.
fn read_rules(json: &str) -> Result<RuleSet, String> {
    let mut value: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    crate::rules::migrate_stored(&mut value);
    let rules: RuleSet = serde_json::from_value(value).map_err(|e| e.to_string())?;
    rules.checked().map_err(|e| e.to_string())
}

/// True if an analysis failed for a reason outside the file (tool missing, crashed or too slow,
/// file busy), so another try may succeed. `UnsupportedFile` means mkvmerge read the file and
/// rejected it; that only changes when the file does.
fn is_environment_failure(error: &AppError) -> bool {
    !matches!(error, AppError::UnsupportedFile(_))
}

/// Locks the library. A panic while it was held leaves plain data behind, so the lock is reused.
pub fn lock(library: &Mutex<Library>) -> std::sync::MutexGuard<'_, Library> {
    library
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Resets the files `candidates` picks from the shared list (e.g.
/// [`Library::reanalyze_candidates`]) like [`Library::reanalyze`], but asks the disk without
/// holding the list (D114): a file on a server that is off would hold it, and everything waiting
/// for it, until the system gives up. Asked with [`reach::exist_all`]; `offline_server` names a
/// server the online check found off. `allowed` is asked once more after the disk, without the
/// list held, and drops a file that may no longer be reset (e.g. a remux started meanwhile).
/// Returns the files set to pending. Blocks for up to a few seconds per server: not on the main
/// thread.
pub fn reset_unlocked(
    library: &Mutex<Library>,
    candidates: impl FnOnce(&Library) -> Vec<PathBuf>,
    offline_server: impl Fn(&Path) -> Option<String>,
    allowed: impl Fn(&Path) -> bool,
) -> Result<Vec<PathBuf>, AppError> {
    let candidates = candidates(&lock(library));
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let found = reach::exist_all(&candidates, offline_server)?;
    let (candidates, found): (Vec<PathBuf>, Vec<bool>) = candidates
        .into_iter()
        .zip(found)
        .filter(|(path, _)| allowed(path))
        .unzip();
    Ok(lock(library).apply_reset(&candidates, &found))
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}
