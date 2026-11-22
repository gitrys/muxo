//! The user's changes to the tracks of a file (D23).

use super::*;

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
