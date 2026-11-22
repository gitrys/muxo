//! The list of files the user works on. Owned by the backend; the frontend only shows snapshots
//! (AGENTS.md: the backend owns the state).
//!
//! Kept in memory and written through to the `library_files` table (D17), so the list and the
//! analysis results survive a restart. Without a database (D16) it works in memory only.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::db::{Db, TableMigrations};
use crate::edits::{FileEdits, MoveDirection, TrackChange};
use crate::external::{self, ExternalSubtitle};
use crate::ffprobe;
use crate::language::LanguageTag;
use crate::mkvmerge::{Track, TrackKind};
use crate::proposal::{self, GivenOriginal, Proposal};
use crate::remux::RemuxOutcome;
use crate::rules::RuleSet;
use crate::series::{self, SeriesInfo};
use crate::title;
use crate::tmdb::{Query, Target, TmdbFound};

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

/// Sets a file to a new status and drops its stored result, so it is analysed again.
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
        proposal: Proposal,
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
        FileStatus::Ready { tracks, proposal }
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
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
    /// Why the user's changes were dropped (the tracks changed); until the next change.
    pub edit_notice: Option<String>,
    /// Set once the file is remuxed (D27); dropped by a change by hand or a new analysis.
    pub remuxed: Option<Remuxed>,
    /// TMDB's answer for a film (D29); `None` while it was not looked up.
    pub tmdb: Option<TmdbFound>,
    /// TMDB's answer for the file's series, if it is an episode.
    pub series_tmdb: Option<TmdbFound>,
    /// Subtitle files added to the video (D34); their tracks follow the file's own in `status`.
    #[serde(skip)]
    pub(crate) external: Vec<ExternalSubtitle>,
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
        Path::new(&self.name).file_stem().map_or_else(
            || self.name.clone(),
            |stem| stem.to_string_lossy().into_owned(),
        )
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
            *proposal = proposal::propose_with(tracks, rules, given, &self.edits, &title);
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
    /// Edited in place by Quick-Edit (D28): `output` is the file itself. Missing in records
    /// saved before MVP 5, which are all remuxes.
    #[serde(default)]
    pub in_place: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub files: Vec<LibraryFile>,
    /// Set when the list could not be saved; it then only lives until the app closes.
    pub warning: Option<String>,
    /// Set when the saved rules could not be read; the defaults apply until rules are saved.
    pub rules_notice: Option<String>,
}

/// Size and modification time of a file when it was analysed; a different value on start means
/// the file changed and is analysed again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    /// Original languages set by hand for whole series, by series key.
    series_languages: HashMap<String, LanguageTag>,
    /// TMDB's answers for whole series, by series key (D29).
    series_tmdb: HashMap<String, TmdbFound>,
    db: Option<Arc<Db>>,
    /// Last failure to save; shown in every snapshot until a later save succeeds.
    warning: Option<String>,
    /// The rules proposals are made with (D26); shared so a change can borrow them while it
    /// changes a file.
    rules: Arc<RuleSet>,
    rules_notice: Option<String>,
}

impl Library {
    /// A list that is not saved (no database available).
    pub fn in_memory() -> Library {
        Library::default()
    }

    /// A list that is not saved because the saved one could not be opened; every snapshot says so.
    pub fn unsaved(reason: &AppError) -> Library {
        Library {
            warning: Some(format!(
                "The file list is not saved and is lost when Muxo closes: {reason}"
            )),
            ..Library::default()
        }
    }

    pub fn contains(&self, path: &str) -> bool {
        self.files.iter().any(|f| f.path == path)
    }

    /// True if the file is listed and waits for an analysis (`analysis::analyze` skips the rest).
    pub fn needs_analysis(&self, path: &Path) -> bool {
        let key = path_key(path);
        self.files
            .iter()
            .any(|f| f.path == key && f.status == FileStatus::Pending)
    }

    /// Loads the saved list. A stored result counts only if the file's size and modification time
    /// are unchanged and it is not a failure caused outside the file (a missing tool, say); other
    /// files are set to pending and returned for analysis. Files that no longer exist become
    /// `Missing`. The new states are saved.
    pub fn load(db: Arc<Db>) -> Result<(Library, Vec<PathBuf>), AppError> {
        let (rows, stored_series, stored_rules, stored_series_tmdb) = db.read(|c| {
            let mut statement = c.prepare(
                "SELECT path, name, status, tracks, error, file_size, file_modified,
                        original_language, edits, remuxed, tmdb, external_subtitles
                 FROM library_files ORDER BY position",
            )?;
            let rows = statement
                .query_map([], |r| {
                    Ok(StoredRow {
                        path: r.get(0)?,
                        name: r.get(1)?,
                        status: r.get(2)?,
                        tracks: r.get(3)?,
                        error: r.get(4)?,
                        size: r.get(5)?,
                        modified_ms: r.get(6)?,
                        original_language: r.get(7)?,
                        edits: r.get(8)?,
                        remuxed: r.get(9)?,
                        tmdb: r.get(10)?,
                        external: r.get(11)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let mut statement = c.prepare("SELECT series_key, language FROM series_languages")?;
            let series = statement
                .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let rules: Option<String> = c
                .query_row("SELECT rule_set FROM rules WHERE id = 1", [], |r| r.get(0))
                .optional()?;
            let mut statement = c.prepare("SELECT series_key, result FROM series_tmdb")?;
            let series_tmdb = statement
                .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok((rows, series, rules, series_tmdb))
        })?;
        // A TMDB answer that cannot be read counts as not looked up: it is asked again, nothing of
        // the user's is lost.
        let series_tmdb: HashMap<String, TmdbFound> = stored_series_tmdb
            .into_iter()
            .filter_map(|(key, json)| Some((key, serde_json::from_str(&json).ok()?)))
            .collect();

        // Rules that cannot be read give way to the defaults; the row stays until the user saves,
        // so nothing is lost by starting a version that does not understand it.
        let (rules, rules_notice) = match stored_rules.as_deref().map(read_rules) {
            None => (RuleSet::default(), None),
            Some(Ok(rules)) => (rules, None),
            Some(Err(reason)) => (
                RuleSet::default(),
                Some(format!(
                    "Your saved rules could not be read ({reason}); the default rules apply until \
                     you save rules."
                )),
            ),
        };

        // Stored languages were checked when set; one that no longer parses is reported.
        let mut unreadable = Vec::new();
        let mut series_languages = HashMap::new();
        for (key, code) in stored_series {
            match LanguageTag::parse(&code) {
                Some(language) => {
                    series_languages.insert(key, language);
                }
                None => unreadable.push(code),
            }
        }

        let mut files = Vec::with_capacity(rows.len());
        let mut to_analyze = Vec::new();
        let mut changed = Vec::new();
        let mut dropped_edits = Vec::new();
        let mut unreadable_remuxed = Vec::new();
        let mut unreadable_external = Vec::new();
        for row in rows {
            let path = PathBuf::from(&row.path);
            let series = series::detect(&path);
            // Changes that cannot be read are dropped and reported, never applied half.
            let edits = match row.edits.as_deref().map(FileEdits::from_json) {
                None => FileEdits::default(),
                Some(Ok(edits)) => edits,
                Some(Err(_)) => {
                    dropped_edits.push(row.name.clone());
                    FileEdits::default()
                }
            };
            let original_language = row.original_language.as_deref().and_then(|code| {
                let language = LanguageTag::parse(code);
                if language.is_none() {
                    unreadable.push(code.to_owned());
                }
                language
            });
            let series_language = series
                .as_ref()
                .and_then(|s| series_languages.get(&s.key).cloned());
            let mut file = LibraryFile {
                series,
                path: row.path.clone(),
                name: row.name.clone(),
                status: FileStatus::Pending,
                original_language,
                series_language,
                edits,
                edit_notice: None,
                remuxed: row.remuxed.as_deref().and_then(|json| {
                    let remuxed = serde_json::from_str(json).ok();
                    if remuxed.is_none() {
                        unreadable_remuxed.push(row.name.clone());
                    }
                    remuxed
                }),
                tmdb: row
                    .tmdb
                    .as_deref()
                    .and_then(|json| serde_json::from_str(json).ok()),
                series_tmdb: None,
                external: match row.external.as_deref().map(serde_json::from_str) {
                    None => Vec::new(),
                    Some(Ok(external)) => external,
                    Some(Err(_)) => {
                        unreadable_external.push(row.name.clone());
                        Vec::new()
                    }
                },
            };
            file.series_tmdb = file
                .series
                .as_ref()
                .and_then(|s| series_tmdb.get(&s.key).cloned());
            file.status = match FileStamp::of(&path) {
                None => FileStatus::Missing,
                Some(now) => match row.stored_status(
                    now,
                    &rules,
                    file.given_original(),
                    &file.edits,
                    &file.title_stem(),
                    &file.external,
                ) {
                    Some(status) => status,
                    None => {
                        to_analyze.push(path.clone());
                        FileStatus::Pending
                    }
                },
            };
            if file.status.key() != row.status {
                changed.push((row.path, file.status.clone()));
            }
            files.push(file);
        }

        db.write(|t| {
            for (path, status) in &changed {
                t.execute(RESET_STATUS, params![path, status.key()])?;
            }
            Ok(())
        })?;

        let mut warnings = Vec::new();
        if !unreadable.is_empty() {
            warnings.push(format!(
                "Stored original languages could not be read and are ignored: {}.",
                unreadable.join(", ")
            ));
        }
        if !dropped_edits.is_empty() {
            warnings.push(format!(
                "Your changes to these files could not be read and are ignored: {}.",
                dropped_edits.join(", ")
            ));
        }
        if !unreadable_remuxed.is_empty() {
            warnings.push(format!(
                "Muxo no longer knows whether these files were remuxed: {}.",
                unreadable_remuxed.join(", ")
            ));
        }
        if !unreadable_external.is_empty() {
            warnings.push(format!(
                "The added subtitles of these files could not be read; add them again: {}.",
                unreadable_external.join(", ")
            ));
        }
        let warning = (!warnings.is_empty()).then(|| warnings.join(" "));
        Ok((
            Library {
                files,
                series_languages,
                series_tmdb,
                db: Some(db),
                warning,
                rules: Arc::new(rules),
                rules_notice,
            },
            to_analyze,
        ))
    }

    /// The listed file `path`, without copying the list (ta_06 B4).
    pub fn file(&self, path: &str) -> Option<&LibraryFile> {
        self.files.iter().find(|f| f.path == path)
    }

    /// The listed files in list order.
    pub fn files(&self) -> &[LibraryFile] {
        &self.files
    }

    pub fn snapshot(&self) -> LibrarySnapshot {
        LibrarySnapshot {
            files: self.files.clone(),
            warning: self.warning.clone(),
            rules_notice: self.rules_notice.clone(),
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
                    reappeared.push(key);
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
                path: key.clone(),
                name: name.clone(),
                status: FileStatus::Pending,
                series,
                original_language: None,
                series_language,
                edits: FileEdits::default(),
                edit_notice: None,
                remuxed: None,
                tmdb: None,
                series_tmdb,
                external: Vec::new(),
            });
            new_rows.push((key, name));
            added.added += 1;
            added.to_analyze.push(path);
        }

        self.save(|t| {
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
        let Some(file) = self.files.iter_mut().find(|f| f.path == key) else {
            return false;
        };
        file.status = match result {
            Ok(tracks) => {
                // Changes made on other tracks would hit the wrong ones: drop them and say so.
                if !file.edits.fits(&tracks) {
                    file.edits = FileEdits::default();
                    file.edit_notice = Some(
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
        file.remuxed = None;
        let status = file.status.key();
        let edits = file.edits.to_json();
        self.save(|t| {
            t.execute(
                "UPDATE library_files SET status = ?2, tracks = ?3, error = ?4, file_size = ?5,
                 file_modified = ?6, edits = ?7, remuxed = NULL WHERE path = ?1",
                params![
                    key,
                    status,
                    tracks,
                    error,
                    stamp.map(|s| s.size as i64),
                    stamp.map(|s| s.modified_ms),
                    edits
                ],
            )
        });
        true
    }

    /// Applies one change of the user to track `id` of the listed, analysed file `path` and makes
    /// its proposal again.
    pub fn edit_track(&mut self, path: &str, id: u32, change: TrackChange) -> Result<(), AppError> {
        // Typed values come from the frontend: checked here, stored in canonical form.
        let change = match change {
            TrackChange::Language(Some(language)) => {
                TrackChange::Language(Some(LanguageTag::from_input(language.as_str())?))
            }
            TrackChange::Name(Some(name)) => TrackChange::Name(Some(checked_name(&name)?)),
            other => other,
        };
        let rules = Arc::clone(&self.rules);
        let file = self.listed_mut(path)?;
        let FileStatus::Ready { tracks, .. } = &file.status else {
            return Err(AppError::InvalidState(format!(
                "{} is not analysed yet; its tracks can be changed once they are known.",
                file.name
            )));
        };
        if !tracks.iter().any(|t| t.id == id) {
            return Err(AppError::InvalidState(format!(
                "{} has no track {id}.",
                file.name
            )));
        }
        file.edits.change(tracks, id, change.clone());
        // A value the rules set there anyway (or the file has) is no change of the user's:
        // switching or typing back to it returns to the proposal instead of fixing the value.
        if change.is_set() {
            let mut without = file.edits.clone();
            without.change(tracks, id, change.cleared());
            let proposal = proposal::propose_with(
                tracks,
                &rules,
                file.given_original(),
                &without,
                &file.title_stem(),
            );
            let by_rules = proposal.tracks.iter().find(|t| t.id == id);
            if by_rules.is_some_and(|t| t.shows(&change)) {
                file.edits = without;
            }
        }
        self.after_edit(path);
        Ok(())
    }

    /// Moves the kept track `id` of `path` one place up or down among the kept tracks of its kind
    /// (D23). At the edge of its kind nothing happens. An order the rules give anyway is no change
    /// of the user's: moving back to it drops the user's order for that kind.
    pub fn move_track(
        &mut self,
        path: &str,
        id: u32,
        direction: MoveDirection,
    ) -> Result<(), AppError> {
        let file = self.listed_mut(path)?;
        let FileStatus::Ready { tracks, proposal } = &file.status else {
            return Err(AppError::InvalidState(format!(
                "{} is not analysed yet; its tracks can be moved once they are known.",
                file.name
            )));
        };
        let Some(kind) = tracks.iter().find(|t| t.id == id).map(|t| t.kind) else {
            return Err(AppError::InvalidState(format!(
                "{} has no track {id}.",
                file.name
            )));
        };
        let mut ids = kept_of_kind(proposal, tracks, kind);
        let Some(from) = ids.iter().position(|other| *other == id) else {
            return Err(AppError::InvalidState(format!(
                "Track {id} is removed; keep it first to move it."
            )));
        };
        let to = match direction {
            MoveDirection::Up => from.checked_sub(1),
            MoveDirection::Down => (from + 1 < ids.len()).then_some(from + 1),
        };
        let Some(to) = to else {
            return Ok(());
        };
        ids.swap(from, to);
        file.edits.set_order(tracks, kind, ids);
        // `after_edit` drops the order again if the rules give it anyway.
        self.after_edit(path);
        Ok(())
    }

    /// Drops the user's changes to track `id` of `path`, or to the whole file (`None`).
    pub fn revert_edits(&mut self, path: &str, id: Option<u32>) -> Result<(), AppError> {
        let file = self.listed_mut(path)?;
        match id {
            Some(id) => file.edits.revert_track(id),
            None => file.edits = FileEdits::default(),
        }
        self.after_edit(path);
        Ok(())
    }

    fn listed_mut(&mut self, path: &str) -> Result<&mut LibraryFile, AppError> {
        self.files
            .iter_mut()
            .find(|f| f.path == path)
            .ok_or_else(|| AppError::InvalidState(format!("{path} is not in the file list.")))
    }

    /// After the changes of a listed file changed: new proposal, notice cleared, no longer
    /// remuxed (a change by hand asks for a new remux, D27), saved.
    fn after_edit(&mut self, path: &str) {
        let Some(file) = self.files.iter_mut().find(|f| f.path == path) else {
            return;
        };
        file.edit_notice = None;
        file.remuxed = None;
        file.tidy_order(&self.rules);
        file.refresh_proposal(&self.rules);
        let edits = file.edits.to_json();
        self.save(|t| {
            t.execute(
                "UPDATE library_files SET edits = ?2, remuxed = NULL WHERE path = ?1",
                params![path, edits],
            )
        });
    }

    /// The subtitles added to the listed file `path` and the ID the next one gets (D34): one more
    /// than the highest, from 1000 on.
    pub fn externals_of(&self, path: &str) -> Result<(Vec<ExternalSubtitle>, u32), AppError> {
        let file =
            self.files.iter().find(|f| f.path == path).ok_or_else(|| {
                AppError::InvalidState(format!("{path} is not in the file list."))
            })?;
        let next = file
            .external
            .iter()
            .map(|e| e.id.saturating_add(1))
            .max()
            .unwrap_or(external::FIRST_ID)
            .max(external::FIRST_ID);
        Ok((file.external.clone(), next))
    }

    /// Adds subtitle files to the listed file `path` (D34). One whose user file or ID is there
    /// already is skipped. Its tracks join the proposal; a remux is no longer the last word.
    pub fn add_external(
        &mut self,
        path: &str,
        added: Vec<ExternalSubtitle>,
    ) -> Result<usize, AppError> {
        let file = self.listed_mut(path)?;
        let mut count = 0;
        for subtitle in added {
            let known = file
                .external
                .iter()
                .any(|e| e.id == subtitle.id || e.original == subtitle.original);
            if !known {
                file.external.push(subtitle);
                count += 1;
            }
        }
        if count > 0 {
            self.after_external_change(path);
        }
        Ok(count)
    }

    /// Takes the added subtitle `id` from the listed file `path`, with the user's changes to its
    /// track; returns it, so the caller deletes the copy.
    pub fn remove_external(&mut self, path: &str, id: u32) -> Result<ExternalSubtitle, AppError> {
        let file = self.listed_mut(path)?;
        let index = file
            .external
            .iter()
            .position(|e| e.id == id)
            .ok_or_else(|| AppError::InvalidState(format!("Track {id} is no added subtitle.")))?;
        let removed = file.external.remove(index);
        file.edits.revert_track(id);
        self.after_external_change(path);
        Ok(removed)
    }

    /// A notice shown with the listed file `path` until its next change, e.g. subtitles next to
    /// it that could not be added. Not saved: it belongs to what just happened.
    pub fn note(&mut self, path: &str, text: String) {
        if let Some(file) = self.files.iter_mut().find(|f| f.path == path) {
            file.edit_notice = Some(text);
        }
    }

    /// After the added subtitles of a listed file changed: its tracks and proposal made again,
    /// no longer remuxed, saved.
    fn after_external_change(&mut self, path: &str) {
        let rules = Arc::clone(&self.rules);
        let Some(file) = self.files.iter_mut().find(|f| f.path == path) else {
            return;
        };
        if let FileStatus::Ready { tracks, .. } = &file.status {
            file.status = FileStatus::ready(
                with_external(tracks.clone(), &file.external),
                &rules,
                file.given_original(),
                &file.edits,
                &file.title_stem(),
            );
        }
        file.remuxed = None;
        file.tidy_order(&rules);
        file.refresh_proposal(&rules);
        let external = (!file.external.is_empty())
            .then(|| serde_json::to_string(&file.external).ok())
            .flatten();
        let edits = file.edits.to_json();
        self.save(|t| {
            t.execute(
                "UPDATE library_files SET external_subtitles = ?2, edits = ?3, remuxed = NULL
                 WHERE path = ?1",
                params![path, external, edits],
            )
        });
    }

    /// Records that `path` was remuxed to `outcome.output`. Returns false if the file is not
    /// listed (e.g. removed while it was remuxed); the new file stays all the same.
    pub fn mark_remuxed(&mut self, path: &str, outcome: &RemuxOutcome) -> bool {
        self.mark_done(
            path,
            Remuxed {
                output: outcome.output.to_string_lossy().into_owned(),
                at_ms: now_ms(),
                warnings: outcome.warnings.clone(),
                in_place: false,
            },
        )
    }

    /// Records that Quick-Edit wrote the proposal into `path` itself (D28): "Done · edited in
    /// place". Call it after the new analysis, which drops an older record.
    pub fn mark_edited_in_place(&mut self, path: &str, warnings: Option<String>) -> bool {
        self.mark_done(
            path,
            Remuxed {
                output: path.to_owned(),
                at_ms: now_ms(),
                warnings,
                in_place: true,
            },
        )
    }

    fn mark_done(&mut self, path: &str, remuxed: Remuxed) -> bool {
        let Some(file) = self.files.iter_mut().find(|f| f.path == path) else {
            return false;
        };
        let json = serde_json::to_string(&remuxed).ok();
        file.remuxed = Some(remuxed);
        self.save(|t| {
            t.execute(
                "UPDATE library_files SET remuxed = ?2 WHERE path = ?1",
                params![path, json],
            )
        });
        true
    }

    /// What TMDB still has to be asked (D29): each film without an answer, each series without
    /// one once, skipping files and series whose original language is set by hand.
    pub fn tmdb_targets(&self) -> Vec<(Target, Query)> {
        let mut targets: Vec<(Target, Query)> = Vec::new();
        for file in &self.files {
            if let Some((target, query)) = file.tmdb_query()
                && !targets.iter().any(|(t, _)| *t == target)
            {
                targets.push((target, query));
            }
        }
        targets
    }

    /// Takes TMDB's answer for a film or a whole series, makes the affected proposals again and
    /// saves it. An automatic answer never replaces one the user chose (6b): a lookup that was
    /// already running when the user chose leaves the choice alone. Returns false if nothing
    /// listed belongs to `target` (removed meanwhile) or the choice stays.
    pub fn set_tmdb(&mut self, target: &Target, found: TmdbFound) -> bool {
        if !found.by_hand && self.tmdb_of(target).is_some_and(|f| f.by_hand) {
            return false;
        }
        let json = serde_json::to_string(&found).ok();
        match target {
            Target::File(path) => {
                let Some(file) = self.files.iter_mut().find(|f| &f.path == path) else {
                    return false;
                };
                file.tmdb = Some(found);
                file.refresh_proposal(&self.rules);
                self.save(|t| {
                    t.execute(
                        "UPDATE library_files SET tmdb = ?2 WHERE path = ?1",
                        params![path, json],
                    )
                });
                true
            }
            Target::Series(key) => {
                self.series_tmdb.insert(key.clone(), found.clone());
                let mut listed = false;
                for file in &mut self.files {
                    if file.series.as_ref().is_some_and(|s| &s.key == key) {
                        file.series_tmdb = Some(found.clone());
                        file.refresh_proposal(&self.rules);
                        listed = true;
                    }
                }
                self.save(|t| {
                    t.execute(
                        "INSERT INTO series_tmdb (series_key, result) VALUES (?1, ?2)
                         ON CONFLICT(series_key) DO UPDATE SET result = excluded.result",
                        params![key, json],
                    )
                });
                listed
            }
        }
    }

    /// The answer stored for `target`.
    fn tmdb_of(&self, target: &Target) -> Option<&TmdbFound> {
        match target {
            Target::File(path) => self.files.iter().find(|f| &f.path == path)?.tmdb.as_ref(),
            Target::Series(key) => self.series_tmdb.get(key),
        }
    }

    /// Drops the answer for `target` (also one the user chose), so the next lookup asks TMDB
    /// again ("Look up again", 6b).
    pub fn clear_tmdb(&mut self, target: &Target) {
        match target {
            Target::File(path) => {
                if let Some(file) = self.files.iter_mut().find(|f| &f.path == path) {
                    file.tmdb = None;
                    file.refresh_proposal(&self.rules);
                }
                self.save(|t| {
                    t.execute(
                        "UPDATE library_files SET tmdb = NULL WHERE path = ?1",
                        [path],
                    )
                });
            }
            Target::Series(key) => {
                self.series_tmdb.remove(key);
                for file in &mut self.files {
                    if file.series.as_ref().is_some_and(|s| &s.key == key) {
                        file.series_tmdb = None;
                        file.refresh_proposal(&self.rules);
                    }
                }
                self.save(|t| t.execute("DELETE FROM series_tmdb WHERE series_key = ?1", [key]));
            }
        }
    }

    /// What the TMDB answer of the listed file `path` is kept for: its series if it is an
    /// episode, else the file itself. The path comes from the frontend and is checked here.
    pub fn tmdb_target_of(&self, path: &str) -> Result<Target, AppError> {
        let file =
            self.files.iter().find(|f| f.path == path).ok_or_else(|| {
                AppError::InvalidState(format!("{path} is not in the file list."))
            })?;
        Ok(match &file.series {
            Some(series) => Target::Series(series.key.clone()),
            None => Target::File(file.path.clone()),
        })
    }

    /// What Muxo searches TMDB for with the listed file `path`, for the search field (6b): the
    /// series name for an episode, else title and year from the file name.
    pub fn tmdb_query_of(&self, path: &str) -> Result<Query, AppError> {
        let file =
            self.files.iter().find(|f| f.path == path).ok_or_else(|| {
                AppError::InvalidState(format!("{path} is not in the file list."))
            })?;
        let (name, series) = match &file.series {
            Some(series) => (title::title_and_year(&series.name), true),
            None => (title::title_and_year(&file.title_stem()), false),
        };
        Ok(Query {
            title: name.title,
            year: name.year,
            series,
        })
    }

    /// True if a listed file belongs to the series with this key.
    pub fn has_series(&self, key: &str) -> bool {
        self.files
            .iter()
            .any(|f| f.series.as_ref().is_some_and(|s| s.key == key))
    }

    /// Sets (`Some`) or clears (`None`) the original language of the listed files among `paths`
    /// and makes their proposals again. Returns how many were listed.
    pub fn set_original_language(
        &mut self,
        paths: &[String],
        language: Option<LanguageTag>,
    ) -> usize {
        let paths: HashSet<&str> = paths.iter().map(String::as_str).collect();
        let mut changed = Vec::new();
        for file in self
            .files
            .iter_mut()
            .filter(|f| paths.contains(f.path.as_str()))
        {
            file.original_language = language.clone();
            // A change by hand to the file's proposal asks for a new remux (D27).
            file.remuxed = None;
            file.refresh_proposal(&self.rules);
            changed.push(file.path.clone());
        }
        let code = language.as_ref().map(LanguageTag::as_str);
        if !changed.is_empty() {
            self.save(|t| {
                for path in &changed {
                    t.execute(
                        "UPDATE library_files SET original_language = ?2, remuxed = NULL
                         WHERE path = ?1",
                        params![path, code],
                    )?;
                }
                Ok(())
            });
        }
        changed.len()
    }

    /// Sets (`Some`) or clears (`None`) the original language of a whole series (by series key).
    /// It applies to every listed episode without its own setting, and to episodes added later.
    /// Returns how many listed files belong to the series.
    pub fn set_series_language(&mut self, key: &str, language: Option<LanguageTag>) -> usize {
        match &language {
            Some(language) => {
                self.series_languages
                    .insert(key.to_owned(), language.clone());
            }
            None => {
                self.series_languages.remove(key);
            }
        }
        let mut episodes = Vec::new();
        for file in &mut self.files {
            if file.series.as_ref().is_some_and(|s| s.key == key) {
                file.series_language = language.clone();
                // A change by hand to the episode's proposal asks for a new remux (D27).
                file.remuxed = None;
                file.refresh_proposal(&self.rules);
                episodes.push(file.path.clone());
            }
        }
        let code = language.as_ref().map(LanguageTag::as_str);
        self.save(|t| {
            for path in &episodes {
                t.execute(
                    "UPDATE library_files SET remuxed = NULL WHERE path = ?1",
                    [path],
                )?;
            }
            match code {
                Some(code) => t.execute(
                    "INSERT INTO series_languages (series_key, language) VALUES (?1, ?2)
                     ON CONFLICT(series_key) DO UPDATE SET language = excluded.language",
                    params![key, code],
                )?,
                None => t.execute("DELETE FROM series_languages WHERE series_key = ?1", [key])?,
            };
            Ok(())
        });
        episodes.len()
    }

    /// Drops the results of the listed files among `paths` and returns those to analyse again, in
    /// list order. Pending files are skipped (they wait already); a file that is gone becomes
    /// `Missing`. Paths that are not listed are ignored.
    pub fn reanalyze(&mut self, paths: &[String]) -> Vec<PathBuf> {
        let paths: HashSet<&str> = paths.iter().map(String::as_str).collect();
        self.reset(|file| paths.contains(file.path.as_str()))
    }

    /// After a tool was installed: returns the files to analyse again, i.e. those that failed for a
    /// reason outside the file (anything but `UnsupportedFile`) and those whose subtitle counts are
    /// unknown (ffprobe was missing). Their results are dropped like with [`Library::reanalyze`].
    pub fn retry_after_tool_install(&mut self) -> Vec<PathBuf> {
        self.reset(|file| match &file.status {
            FileStatus::Failed { error } => is_environment_failure(error),
            FileStatus::Ready { tracks, .. } => ffprobe::needs_counting(tracks),
            FileStatus::Pending | FileStatus::Missing => false,
        })
    }

    /// Sets the selected files that are not pending to pending (or to `Missing` when they are gone)
    /// and saves that. Returns the files set to pending.
    fn reset(&mut self, select: impl Fn(&LibraryFile) -> bool) -> Vec<PathBuf> {
        let mut to_analyze = Vec::new();
        let mut changed = Vec::new();
        for file in self.files.iter_mut() {
            if file.status == FileStatus::Pending || !select(file) {
                continue;
            }
            let path = PathBuf::from(&file.path);
            if path.exists() {
                file.status = FileStatus::Pending;
                to_analyze.push(path);
            } else if file.status == FileStatus::Missing {
                continue;
            } else {
                file.status = FileStatus::Missing;
            }
            changed.push((file.path.clone(), file.status.key()));
        }
        if !changed.is_empty() {
            self.save(|t| {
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
        let removed = before - self.files.len();
        self.save(|t| {
            for path in paths {
                t.execute("DELETE FROM library_files WHERE path = ?1", [path])?;
            }
            Ok(())
        });
        removed
    }

    /// Runs a write against the database, if there is one. A failure keeps the change in memory
    /// and is shown as the snapshot's warning; the next successful save clears it.
    fn save<T>(&mut self, write: impl FnOnce(&rusqlite::Transaction<'_>) -> rusqlite::Result<T>) {
        let Some(db) = &self.db else {
            return;
        };
        match db.write(write) {
            Ok(_) => self.warning = None,
            // (An unsaved list has no database, so it never gets here and keeps its warning.)
            Err(e) => {
                self.warning = Some(format!(
                    "The file list could not be saved and is lost when Muxo closes: {e}"
                ))
            }
        }
    }
}

struct StoredRow {
    path: String,
    name: String,
    status: String,
    tracks: Option<String>,
    error: Option<String>,
    size: Option<i64>,
    modified_ms: Option<i64>,
    original_language: Option<String>,
    edits: Option<String>,
    remuxed: Option<String>,
    tmdb: Option<String>,
    external: Option<String>,
}

impl StoredRow {
    /// The stored result if it is complete, the file is unchanged and the result is not a failure
    /// worth another try; `None` means "analyse again".
    fn stored_status(
        &self,
        now: FileStamp,
        rules: &RuleSet,
        given: Option<GivenOriginal>,
        edits: &FileEdits,
        title: &str,
        external: &[ExternalSubtitle],
    ) -> Option<FileStatus> {
        let stored = FileStamp {
            size: u64::try_from(self.size?).ok()?,
            modified_ms: self.modified_ms?,
        };
        if stored != now {
            return None;
        }
        match self.status.as_str() {
            "ready" => Some(FileStatus::ready(
                with_external(
                    serde_json::from_str(self.tracks.as_deref()?).ok()?,
                    external,
                ),
                rules,
                given,
                edits,
                title,
            )),
            "failed" => {
                let error: AppError = serde_json::from_str(self.error.as_deref()?).ok()?;
                (!is_environment_failure(&error)).then_some(FileStatus::Failed { error })
            }
            _ => None,
        }
    }
}

/// True if an analysis failed for a reason outside the file (tool missing, crashed or too slow,
/// file busy), so another try may succeed. `UnsupportedFile` means mkvmerge read the file and
/// rejected it; that only changes when the file does.
/// The kept tracks of `kind` in the proposed order.
fn kept_of_kind(proposal: &Proposal, tracks: &[Track], kind: TrackKind) -> Vec<u32> {
    proposal
        .tracks
        .iter()
        .filter(|t| t.keep && tracks.iter().any(|s| s.id == t.id && s.kind == kind))
        .map(|t| t.id)
        .collect()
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

/// Saved rules, checked like rules from the editor; the reason when they cannot be used.
fn read_rules(json: &str) -> Result<RuleSet, String> {
    let rules: RuleSet = serde_json::from_str(json).map_err(|e| e.to_string())?;
    rules.checked().map_err(|e| e.to_string())
}

fn is_environment_failure(error: &AppError) -> bool {
    !matches!(error, AppError::UnsupportedFile(_))
}

/// Locks the library. A panic while it was held leaves plain data behind, so the lock is reused.
pub fn lock(library: &Mutex<Library>) -> std::sync::MutexGuard<'_, Library> {
    library
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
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
