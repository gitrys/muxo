//! Undo and redo of the user's changes (D63, issue #14), as in the old app: one history across all
//! files, kept in memory only (the changes themselves are saved; the steps end with the app). A
//! step holds the state of its files before the change: the user's changes to the tracks and the
//! original language set by hand, and for a series language the series' language. Changes to
//! several files at once (applying to other files, a series language, reverting several files) are
//! one step. Adding and removing subtitle files are not steps: removing deletes Muxo's copy.

use super::*;
use crate::scan::SkippedPath;

/// At most this many steps back; the oldest go first.
pub const MAX_STEPS: usize = 100;

/// What a file looks like to the history.
#[derive(Debug, Clone, PartialEq)]
struct FileState {
    path: String,
    edits: FileEdits,
    original_language: Option<LanguageTag>,
}

/// One step: the state before (on the undo side) or after (on the redo side) a change.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Step {
    label: String,
    files: Vec<FileState>,
    /// The series whose language was set, with its language at that time.
    series: Option<(String, Option<LanguageTag>)>,
}

impl Step {
    /// The same step under another name, once the change knows what it did.
    pub(super) fn with_label(self, label: String) -> Step {
        Step { label, ..self }
    }
}

/// The steps back and forth.
#[derive(Debug, Default)]
pub(super) struct History {
    undo: Vec<Step>,
    redo: Vec<Step>,
}

/// What the buttons say: the change an undo or a redo would take back or make again.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HistoryState {
    pub undo: Option<String>,
    pub redo: Option<String>,
}

/// What an undo or a redo did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HistoryStepped {
    /// The change taken back or made again.
    pub label: String,
    /// The files it changed, in the order of the step.
    pub paths: Vec<String>,
    /// Files it left out, with the reason (no longer listed, other tracks now).
    pub skipped: Vec<SkippedPath>,
}

/// Which way to go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Undo,
    Redo,
}

/// "audio track 2": a track by its kind and its place among the tracks of that kind.
pub(super) fn track_words(tracks: &[Track], id: u32) -> String {
    let Some(track) = tracks.iter().find(|t| t.id == id) else {
        return format!("track {id}");
    };
    let n = tracks
        .iter()
        .filter(|t| t.kind == track.kind)
        .position(|t| t.id == id)
        .map_or(1, |i| i + 1);
    let kind = match track.kind {
        TrackKind::Video => "video",
        TrackKind::Audio => "audio",
        TrackKind::Subtitles => "subtitle",
        TrackKind::Other => "other",
    };
    format!("{kind} track {n}")
}

/// "a.mkv", or "3 files".
pub(super) fn files_words(names: &[String]) -> String {
    match names {
        [one] => one.clone(),
        many => format!("{} files", many.len()),
    }
}

impl History {
    pub(super) fn state(&self) -> HistoryState {
        HistoryState {
            undo: self.undo.last().map(|s| s.label.clone()),
            redo: self.redo.last().map(|s| s.label.clone()),
        }
    }
}

impl Library {
    /// The state of the listed files among `paths` (and of the series `series`) before a change by
    /// hand. Refused while one of them, or an episode of `series`, waits for or is in a remux,
    /// Quick-Edit or audio merge (ta09 B2): every change by hand takes its step of the history
    /// here, so none can pass the lock.
    pub(super) fn before_change(
        &self,
        label: String,
        paths: &[String],
        series: Option<&str>,
    ) -> Result<Step, AppError> {
        match series {
            Some(key) => {
                let mut all = paths.to_vec();
                all.extend(self.series_paths(key));
                self.ensure_all_free(&all)?;
            }
            None => self.ensure_all_free(paths)?,
        }
        Ok(self.state_of(label, paths, series))
    }

    /// The state of the listed files among `paths` (and of the series `series`), unchecked.
    fn state_of(&self, label: String, paths: &[String], series: Option<&str>) -> Step {
        Step {
            label,
            files: self
                .files
                .iter()
                .filter(|f| paths.contains(&f.path))
                .map(|f| FileState {
                    path: f.path.clone(),
                    edits: f.edits.clone(),
                    original_language: f.original_language.clone(),
                })
                .collect(),
            series: series.map(|key| (key.to_owned(), self.series_languages.get(key).cloned())),
        }
    }

    /// The state of the listed file `path` before a change to it, named "Change audio track 2 ·
    /// a.mkv" (`verb` and track `id`) or "Revert all changes · a.mkv" (no track).
    pub(super) fn before_file_change(
        &self,
        path: &str,
        verb: &str,
        id: Option<u32>,
    ) -> Result<Step, AppError> {
        let label = match self.file(path) {
            Some(file) => {
                let what = match (id, &file.status) {
                    (Some(id), FileStatus::Ready { tracks, .. }) => {
                        format!("{verb} {}", track_words(tracks, id))
                    }
                    (Some(id), _) => format!("{verb} track {id}"),
                    (None, _) => verb.to_owned(),
                };
                format!("{what} · {}", file.name)
            }
            None => verb.to_owned(),
        };
        self.before_change(label, &[path.to_owned()], None)
    }

    /// The same files and series as `step`, as they are now.
    fn now_of(&self, step: &Step) -> Step {
        let paths: Vec<String> = step.files.iter().map(|f| f.path.clone()).collect();
        self.state_of(
            step.label.clone(),
            &paths,
            step.series.as_ref().map(|(key, _)| key.as_str()),
        )
    }

    /// Keeps `before` as a step back if the change made a difference; a new change ends the
    /// steps forward, as in every editor.
    pub(super) fn record(&mut self, before: Step) {
        if self.now_of(&before) == before {
            return;
        }
        self.history.redo.clear();
        self.history.undo.push(before);
        if self.history.undo.len() > MAX_STEPS {
            self.history.undo.remove(0);
        }
    }

    /// What the next undo or redo would change.
    pub fn history(&self) -> HistoryState {
        self.history.state()
    }

    /// Takes the last change back (undo) or makes the last one taken back again (redo). A file no
    /// longer listed, or whose tracks changed since, is left out; the others go the way of a change
    /// by hand: new proposal, no longer remuxed, saved together.
    pub fn step_history(&mut self, direction: Direction) -> Result<HistoryStepped, AppError> {
        // Like a change by hand, refused while one of its files, or an episode of its series,
        // waits for or is in a remux (ta09 B2).
        let next = match direction {
            Direction::Undo => self.history.undo.last(),
            Direction::Redo => self.history.redo.last(),
        };
        if let Some(step) = next {
            let mut paths: Vec<String> = step.files.iter().map(|f| f.path.clone()).collect();
            if let Some((key, _)) = &step.series {
                paths.extend(self.series_paths(key));
            }
            self.ensure_all_free(&paths)?;
        }
        let popped = match direction {
            Direction::Undo => self.history.undo.pop(),
            Direction::Redo => self.history.redo.pop(),
        };
        let Some(step) = popped else {
            return Err(AppError::InvalidState(match direction {
                Direction::Undo => "Nothing to undo.".to_owned(),
                Direction::Redo => "Nothing to redo.".to_owned(),
            }));
        };
        let counter = self.now_of(&step);
        match direction {
            Direction::Undo => self.history.redo.push(counter),
            Direction::Redo => self.history.undo.push(counter),
        }

        let rules = Arc::clone(&self.rules);
        let mut paths = Vec::new();
        let mut skipped = Vec::new();
        let mut saved: Vec<(String, Option<String>, Option<String>)> = Vec::new();
        for state in &step.files {
            let Some(file) = self.files.iter_mut().find(|f| f.path == state.path) else {
                skipped.push(SkippedPath {
                    path: state.path.clone(),
                    reason: "No longer in the list".to_owned(),
                });
                continue;
            };
            let mut edits = state.edits.clone();
            if edits != file.edits {
                let FileStatus::Ready { tracks, .. } = &file.status else {
                    skipped.push(SkippedPath {
                        path: state.path.clone(),
                        reason: "Not analysed now".to_owned(),
                    });
                    continue;
                };
                if !edits.fits(tracks) {
                    skipped.push(SkippedPath {
                        path: state.path.clone(),
                        reason: "Its tracks changed since".to_owned(),
                    });
                    continue;
                }
                // An added subtitle removed since takes its changes with it.
                edits.keep_known(tracks);
            }
            file.edits = edits;
            file.original_language = state.original_language.clone();
            file.notice = None;
            file.remuxed = None;
            file.tidy_order(&rules);
            file.refresh_proposal(&rules);
            paths.push(file.path.clone());
            saved.push((
                file.path.clone(),
                file.edits.to_json(),
                file.original_language
                    .as_ref()
                    .map(|l| l.as_str().to_owned()),
            ));
        }
        // A series step holds no files: the episodes' own changes stay as they are.
        if let Some((key, language)) = &step.series {
            paths.extend(self.apply_series_language(key, language.clone()));
        }
        if !saved.is_empty() {
            self.save(move |t| {
                for (path, edits, language) in &saved {
                    t.execute(
                        "UPDATE library_files SET edits = ?2, original_language = ?3, remuxed = NULL
                         WHERE path = ?1",
                        params![path, edits, language],
                    )?;
                }
                Ok(())
            });
        }
        Ok(HistoryStepped {
            label: step.label,
            paths,
            skipped,
        })
    }
}
