//! The user's changes to the tracks of a file (D23).

use super::*;
use crate::scan::SkippedPath;

impl Library {
    /// Applies one change of the user to track `id` of the listed, analysed file `path` and makes
    /// its proposal again.
    pub fn edit_track(&mut self, path: &str, id: u32, change: TrackChange) -> Result<(), AppError> {
        let change = checked_change(change)?;
        let before = self.before_file_change(path, "Change", Some(id))?;
        self.change_track(path, id, change)?;
        self.after_edit(path);
        self.record(before);
        Ok(())
    }

    /// Applies several changes of the user, to tracks of several listed files, as one step of the
    /// history and saved together (D128): the bulk editor of a season or series. Each goes the way
    /// of [`Library::edit_track`]; a change that cannot be made (file not analysed, track gone)
    /// leaves its file out with the reason, the others still apply; so does a file in a remux
    /// (ta09 B2).
    pub fn edit_tracks(&mut self, edits: &[TrackEdit]) -> Result<EditsApplied, AppError> {
        let mut paths: Vec<String> = Vec::new();
        for edit in edits {
            if !paths.contains(&edit.path) {
                paths.push(edit.path.clone());
            }
        }
        let (paths, locked) = self.split_free(paths);
        let edits: Vec<TrackEdit> = edits
            .iter()
            .filter(|e| paths.contains(&e.path))
            .cloned()
            .collect();
        // The step is named after the files that can take a change: analysed ones.
        let ready = |path: &str| {
            self.file(path)
                .is_some_and(|f| matches!(f.status, FileStatus::Ready { .. }))
        };
        let paths: Vec<String> = paths.into_iter().filter(|p| ready(p)).collect();
        let names: Vec<String> = paths
            .iter()
            .filter_map(|p| self.file(p).map(|f| f.name.clone()))
            .collect();
        let named: Vec<&TrackEdit> = edits.iter().filter(|e| ready(&e.path)).collect();
        let verb = if named
            .iter()
            .all(|e| e.change == TrackChange::Keep(Some(false)))
        {
            "Remove"
        } else if named
            .iter()
            .all(|e| e.change == TrackChange::Keep(Some(true)))
        {
            "Keep"
        } else {
            "Change"
        };
        let tracks = match named.len() {
            1 => "1 track".to_owned(),
            n => format!("{n} tracks"),
        };
        let label = format!("{verb} {tracks} · {}", history::files_words(&names));
        let before = self.before_change(label, &paths, None)?;

        let mut changed: Vec<String> = Vec::new();
        let mut skipped: Vec<SkippedPath> = Vec::new();
        for edit in &edits {
            let done = checked_change(edit.change.clone())
                .and_then(|change| self.change_track(&edit.path, edit.track_id, change));
            match done {
                Ok(()) => {
                    if !changed.contains(&edit.path) {
                        changed.push(edit.path.clone());
                    }
                }
                Err(e) => {
                    if !skipped.iter().any(|s| s.path == edit.path) {
                        skipped.push(SkippedPath {
                            path: edit.path.clone(),
                            reason: e.to_string(),
                        });
                    }
                }
            }
        }
        let saved: Vec<(String, Option<String>)> = changed
            .iter()
            .filter_map(|path| self.refresh_edited(path).map(|edits| (path.clone(), edits)))
            .collect();
        let count = saved.len();
        if !saved.is_empty() {
            self.save(move |t| {
                for (path, edits) in &saved {
                    t.execute(
                        "UPDATE library_files SET edits = ?2, remuxed = NULL WHERE path = ?1",
                        params![path, edits],
                    )?;
                }
                Ok(())
            });
        }
        self.record(before);
        skipped.extend(locked);
        Ok(EditsApplied {
            applied: u32::try_from(count).unwrap_or(u32::MAX),
            skipped,
        })
    }

    /// One change of the user to track `id` of `path`, without a step of the history and not
    /// saved yet: the caller does both ([`Library::edit_track`], [`Library::edit_tracks`]).
    fn change_track(&mut self, path: &str, id: u32, change: TrackChange) -> Result<(), AppError> {
        let rules = Arc::clone(&self.rules);
        let file = self.listed_mut(path)?;
        let FileStatus::Ready { tracks, proposal } = &file.status else {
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
        // Default, Original or Enabled only count in the remuxed file: switched on at a removed
        // track, they ask for the track (D97 addendum). Forced, SDH and Commentary say what the
        // track is, so the rules place it again.
        let removed = proposal.tracks.iter().any(|t| t.id == id && !t.keep);
        let keeps = removed && change.asks_for_the_track();
        // Switching on Forced, SDH or Commentary switches the others off: a track is one of them
        // at most (D98).
        let kind = tracks.iter().find(|t| t.id == id).map(|t| t.kind);
        let others = kind.map(|k| change.other_kinds(k)).unwrap_or_default();
        file.edits.change(tracks, id, change.clone());
        if keeps {
            file.edits.keep_for_flag(tracks, id);
        }
        for other in &others {
            file.edits.change(tracks, id, other.clone());
        }
        // A value the rules set there anyway (or the file has) is no change of the user's:
        // switching or typing back to it returns to the proposal instead of fixing the value. Not
        // for a flag that keeps the track: the rules' value of a removed track says nothing there,
        // and the keep lasts only as long as the flag (D97 addendum 2).
        if change.is_set() && !keeps {
            file.drop_if_rules_give(&rules, id, &change);
        }
        for other in &others {
            file.drop_if_rules_give(&rules, id, other);
        }
        // A flag switched off (here, or a default taken by another track) lets its keep go.
        file.edits.release_flag_keeps();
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
        let before = self.before_file_change(path, "Move", Some(id))?;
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
        self.record(before);
        Ok(())
    }

    /// Drops the user's changes to track `id` of `path`, or to the whole file (`None`).
    pub fn revert_edits(&mut self, path: &str, id: Option<u32>) -> Result<(), AppError> {
        let before = match id {
            Some(id) => self.before_file_change(path, "Revert", Some(id))?,
            None => self.before_file_change(path, "Revert all changes", None)?,
        };
        let file = self.listed_mut(path)?;
        match id {
            Some(id) => file.edits.revert_track(id),
            None => file.edits = FileEdits::default(),
        }
        self.after_edit(path);
        self.record(before);
        Ok(())
    }

    /// Drops the user's changes to each listed file among `paths`, as one step of the history
    /// (D63); saved together. `applied`: how many files had changes; a file in a remux is left
    /// out with the reason (ta09 B2).
    pub fn revert_all_edits(&mut self, paths: &[String]) -> Result<EditsApplied, AppError> {
        let (paths, locked) = self.split_free(paths.to_vec());
        let paths = paths.as_slice();
        let rules = Arc::clone(&self.rules);
        let names: Vec<String> = self
            .files
            .iter()
            .filter(|f| paths.contains(&f.path) && !f.edits.is_empty())
            .map(|f| f.name.clone())
            .collect();
        let before = self.before_change(
            format!("Revert all changes · {}", history::files_words(&names)),
            paths,
            None,
        )?;
        let mut saved = Vec::new();
        for file in self
            .files
            .iter_mut()
            .filter(|f| paths.contains(&f.path) && !f.edits.is_empty())
        {
            file.edits = FileEdits::default();
            file.notice = None;
            file.remuxed = None;
            file.tidy_order(&rules);
            file.refresh_proposal(&rules);
            saved.push(file.path.clone());
        }
        let count = saved.len();
        if !saved.is_empty() {
            self.save(move |t| {
                for path in &saved {
                    t.execute(
                        "UPDATE library_files SET edits = NULL, remuxed = NULL WHERE path = ?1",
                        [path],
                    )?;
                }
                Ok(())
            });
        }
        self.record(before);
        Ok(EditsApplied {
            applied: u32::try_from(count).unwrap_or(u32::MAX),
            skipped: locked,
        })
    }

    /// After the changes of a listed file changed: new proposal, notice cleared, no longer
    /// remuxed (a change by hand asks for a new remux, D27), saved.
    fn after_edit(&mut self, path: &str) {
        let Some(edits) = self.refresh_edited(path) else {
            return;
        };
        let path = path.to_owned();
        self.save(move |t| {
            t.execute(
                "UPDATE library_files SET edits = ?2, remuxed = NULL WHERE path = ?1",
                params![path, edits],
            )
        });
    }

    /// The part of [`Library::after_edit`] before saving: new proposal, notice cleared, no longer
    /// remuxed. Returns the changes to save; `None` when `path` is not listed.
    fn refresh_edited(&mut self, path: &str) -> Option<Option<String>> {
        let file = self.files.iter_mut().find(|f| f.path == path)?;
        file.notice = None;
        file.remuxed = None;
        file.tidy_order(&self.rules);
        file.refresh_proposal(&self.rules);
        Some(file.edits.to_json())
    }
}

/// Typed values come from the frontend: checked here, stored in canonical form.
fn checked_change(change: TrackChange) -> Result<TrackChange, AppError> {
    Ok(match change {
        TrackChange::Language(Some(language)) => {
            TrackChange::Language(Some(LanguageTag::from_input_to_write(language.as_str())?))
        }
        TrackChange::Name(Some(name)) => TrackChange::Name(Some(checked_name(&name)?)),
        other => other,
    })
}

/// One change of the user to one track of a listed file, as the bulk editor sends several at once
/// (D128).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackEdit {
    pub path: String,
    pub track_id: u32,
    pub change: TrackChange,
}

/// Whether another listed file has the same tracks as the one whose changes are applied (D62).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LayoutCheck {
    pub path: String,
    /// Why the changes cannot be applied there; `None` when the tracks are the same.
    pub difference: Option<String>,
}

/// What applying changes to other files did (D62).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EditsApplied {
    pub applied: u32,
    /// Files left out, with the reason.
    pub skipped: Vec<SkippedPath>,
}

/// Why a file without known tracks cannot take changes.
fn not_ready(status: &FileStatus) -> String {
    match status {
        FileStatus::Pending => "Not analysed yet".to_owned(),
        FileStatus::Failed { .. } => "Could not be analysed".to_owned(),
        FileStatus::Missing => "The file is missing".to_owned(),
        FileStatus::Ready { .. } => String::new(),
    }
}

impl Library {
    /// The tracks and changes of `source`, which must be analysed and have changes by the user.
    fn edits_to_apply(&self, source: &str) -> Result<(Vec<Track>, FileEdits), AppError> {
        let file = self
            .file(source)
            .ok_or_else(|| AppError::InvalidState(format!("{source} is not in the list.")))?;
        let FileStatus::Ready { tracks, .. } = &file.status else {
            return Err(AppError::InvalidState(format!(
                "{} is not analysed yet.",
                file.name
            )));
        };
        if file.edits.is_empty() {
            return Err(AppError::InvalidState(format!(
                "{} has no changes by you to apply.",
                file.name
            )));
        }
        Ok((tracks.clone(), file.edits.clone()))
    }

    /// Every other listed file and whether it has the same tracks as `source` (D62).
    pub fn same_tracks(&self, source: &str) -> Result<Vec<LayoutCheck>, AppError> {
        let (tracks, _) = self.edits_to_apply(source)?;
        Ok(self
            .files
            .iter()
            .filter(|f| f.path != source)
            .map(|f| LayoutCheck {
                path: f.path.clone(),
                difference: match &f.status {
                    FileStatus::Ready { tracks: other, .. } => {
                        crate::edits::layout_difference(&tracks, other)
                    }
                    status => Some(not_ready(status)),
                },
            })
            .collect())
    }

    /// Applies the changes of `source` to the `targets` with the same tracks (D62); they replace
    /// the changes made there. Each target then goes the way of a change by hand: values the
    /// rules give there anyway are dropped, new proposal, no longer remuxed. Saved at once.
    pub fn apply_edits(
        &mut self,
        source: &str,
        targets: &[String],
    ) -> Result<EditsApplied, AppError> {
        let (tracks, edits) = self.edits_to_apply(source)?;
        let others: Vec<String> = targets
            .iter()
            .filter(|t| t.as_str() != source)
            .cloned()
            .collect();
        // A target in a remux is left out, like every other that no longer fits (ta09 B2).
        let (others, locked) = self.split_free(others);
        let before = self.before_change(String::new(), &others, None)?;
        let rules = Arc::clone(&self.rules);
        let mut saved: Vec<(String, Option<String>)> = Vec::new();
        let mut skipped: Vec<SkippedPath> = Vec::new();
        for target in &others {
            let skip = |reason: String| SkippedPath {
                path: target.clone(),
                reason,
            };
            let Some(file) = self.files.iter_mut().find(|f| f.path == *target) else {
                skipped.push(skip("No longer in the list".to_owned()));
                continue;
            };
            let copy = match &file.status {
                FileStatus::Ready { tracks: other, .. } => edits.copy_to(&tracks, other),
                status => Err(not_ready(status)),
            };
            match copy {
                Ok(copy) => {
                    file.edits = copy;
                    file.drop_edits_the_rules_give(&rules);
                    file.notice = None;
                    file.remuxed = None;
                    file.tidy_order(&rules);
                    file.refresh_proposal(&rules);
                    saved.push((file.path.clone(), file.edits.to_json()));
                }
                Err(reason) => skipped.push(skip(reason)),
            }
        }
        let count = saved.len();
        if !saved.is_empty() {
            self.save(move |t| {
                for (path, edits) in &saved {
                    t.execute(
                        "UPDATE library_files SET edits = ?2, remuxed = NULL WHERE path = ?1",
                        params![path, edits],
                    )?;
                }
                Ok(())
            });
        }
        let changes = edits.count();
        let label = format!(
            "Apply {changes} {} to {}",
            if changes == 1 { "change" } else { "changes" },
            if count == 1 {
                "1 file".to_owned()
            } else {
                format!("{count} files")
            },
        );
        self.record(before.with_label(label));
        skipped.extend(locked);
        Ok(EditsApplied {
            applied: u32::try_from(count).unwrap_or(u32::MAX),
            skipped,
        })
    }
}

impl LibraryFile {
    /// Drops the values the rules (or the file) give anyway, as `edit_track` does for each value
    /// typed by hand: changes copied from another file (D62) count only where they change this one.
    fn drop_edits_the_rules_give(&mut self, rules: &RuleSet) {
        for (id, change) in self.edits.changes() {
            self.drop_if_rules_give(rules, id, &change);
        }
        self.edits.release_flag_keeps();
    }

    /// Drops the user's `change` to track `id` when the rules (or the file) give that value
    /// anyway: it is no change of the user's then.
    fn drop_if_rules_give(&mut self, rules: &RuleSet, id: u32, change: &TrackChange) {
        let FileStatus::Ready { tracks, .. } = &self.status else {
            return;
        };
        let mut without = self.edits.clone();
        without.change(tracks, id, change.cleared());
        let proposal = proposal::propose_with(
            tracks,
            rules,
            self.given_original(),
            &without,
            &self.title_stem(),
        );
        let by_rules = proposal.tracks.iter().find(|t| t.id == id);
        if by_rules.is_some_and(|t| t.shows(change)) {
            self.edits = without;
        }
    }
}
