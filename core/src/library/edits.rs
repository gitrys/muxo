//! The user's changes to the tracks of a file (D23).

use super::*;
use crate::scan::SkippedPath;

impl Library {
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

    /// After the changes of a listed file changed: new proposal, notice cleared, no longer
    /// remuxed (a change by hand asks for a new remux, D27), saved.
    fn after_edit(&mut self, path: &str) {
        let Some(file) = self.files.iter_mut().find(|f| f.path == path) else {
            return;
        };
        file.notice = None;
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
        let rules = Arc::clone(&self.rules);
        let mut saved: Vec<(String, Option<String>)> = Vec::new();
        let mut skipped: Vec<SkippedPath> = Vec::new();
        for target in targets.iter().filter(|t| t.as_str() != source) {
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
        if !saved.is_empty() {
            self.save(|t| {
                for (path, edits) in &saved {
                    t.execute(
                        "UPDATE library_files SET edits = ?2, remuxed = NULL WHERE path = ?1",
                        params![path, edits],
                    )?;
                }
                Ok(())
            });
        }
        Ok(EditsApplied {
            applied: u32::try_from(saved.len()).unwrap_or(u32::MAX),
            skipped,
        })
    }
}

impl LibraryFile {
    /// Drops the values the rules (or the file) give anyway, as `edit_track` does for each value
    /// typed by hand: changes copied from another file (D62) count only where they change this one.
    fn drop_edits_the_rules_give(&mut self, rules: &RuleSet) {
        let FileStatus::Ready { tracks, .. } = &self.status else {
            return;
        };
        let given = self.given_original();
        let title = self.title_stem();
        for (id, change) in self.edits.changes() {
            let mut without = self.edits.clone();
            without.change(tracks, id, change.cleared());
            let proposal = proposal::propose_with(tracks, rules, given.clone(), &without, &title);
            let by_rules = proposal.tracks.iter().find(|t| t.id == id);
            if by_rules.is_some_and(|t| t.shows(&change)) {
                self.edits = without;
            }
        }
    }
}
