//! Subtitle files added to a video (D34); a loose subtitle (D116) takes the same changes.

use super::*;

/// The ID the next added subtitle gets: one more than the highest, from 1000 on (D34).
fn next_external_id(external: &[ExternalSubtitle]) -> u32 {
    external
        .iter()
        .map(|e| e.id.saturating_add(1))
        .max()
        .unwrap_or(external::FIRST_ID)
        .max(external::FIRST_ID)
}

impl Library {
    /// The subtitles added to the listed file `path` and the ID the next one gets (D34): one more
    /// than the highest, from 1000 on.
    pub fn externals_of(&self, path: &str) -> Result<(Vec<ExternalSubtitle>, u32), AppError> {
        let file =
            self.files.iter().find(|f| f.path == path).ok_or_else(|| {
                AppError::InvalidState(format!("{path} is not in the file list."))
            })?;
        Ok((file.external.clone(), next_external_id(&file.external)))
    }

    /// Adds subtitle files to the listed file `path` (D34); their tracks join the proposal, a
    /// remux is no longer the last word. The ID came from [`Library::externals_of`] before the
    /// copy was read without the list: one another subtitle took meanwhile is replaced by the next
    /// free one (DS B4, D34 addendum). Returns those skipped because their user file is added
    /// already; the caller deletes their copies.
    pub fn add_external(
        &mut self,
        path: &str,
        added: Vec<ExternalSubtitle>,
    ) -> Result<Vec<ExternalSubtitle>, AppError> {
        let file = self.listed_mut(path)?;
        let mut skipped = Vec::new();
        let mut count = 0;
        for mut subtitle in added {
            if file
                .external
                .iter()
                .any(|e| e.original == subtitle.original)
            {
                skipped.push(subtitle);
                continue;
            }
            if file.external.iter().any(|e| e.id == subtitle.id) {
                let id = next_external_id(&file.external);
                subtitle.id = id;
                subtitle.track.id = id;
            }
            file.external.push(subtitle);
            count += 1;
        }
        if count > 0 {
            self.after_external_change(path);
        }
        Ok(skipped)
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

    /// After a sync (D68) or the HI removal of the Subtitles tab (D74) replaced Muxo's copy of the
    /// added subtitle `id` of `path`: its cues as they are now, UTF-8 (both write that), no longer
    /// remuxed; saved.
    pub fn external_synced(&mut self, path: &str, id: u32, cues: usize) -> Result<(), AppError> {
        if self.is_loose(path, id) {
            return self.loose_synced(path, cues, true);
        }
        let file = self.listed_mut(path)?;
        let subtitle = file
            .external
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or_else(|| AppError::InvalidState(format!("Track {id} is no added subtitle.")))?;
        subtitle.track.cues = Some(u32::try_from(cues).unwrap_or(u32::MAX));
        if let Some(external) = &mut subtitle.track.external {
            external.charset = Some("UTF-8".to_owned());
        }
        subtitle.changed = true;
        file.notice = None;
        self.after_external_change(path);
        Ok(())
    }

    /// After "Restore original" put the added subtitle `id` of `path` back as it was added
    /// (D103): its cues and character set as then, no longer changed.
    pub fn external_restored(
        &mut self,
        path: &str,
        id: u32,
        restored: external::Restored,
    ) -> Result<(), AppError> {
        if self.is_loose(path, id) {
            return self.loose_restored(path, restored);
        }
        let file = self.listed_mut(path)?;
        let subtitle = file
            .external
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or_else(|| AppError::InvalidState(format!("Track {id} is no added subtitle.")))?;
        subtitle.track.cues = Some(restored.cues);
        if let Some(external) = &mut subtitle.track.external {
            external.charset = restored.charset;
        }
        subtitle.changed = false;
        file.notice = None;
        self.after_external_change(path);
        Ok(())
    }

    /// `path` and `id` name a loose subtitle (D116), not a listed file.
    fn is_loose(&self, path: &str, id: u32) -> bool {
        id == LOOSE_ID && self.file(path).is_none() && self.loose(path).is_some()
    }

    /// A notice shown with the listed file `path` until its next change, e.g. subtitles next to
    /// it that could not be added. Not saved: it belongs to what just happened.
    pub fn note(&mut self, path: &str, text: String) {
        if let Some(file) = self.files.iter_mut().find(|f| f.path == path) {
            file.notice = Some(text);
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
        let path = path.to_owned();
        self.save(move |t| {
            t.execute(
                "UPDATE library_files SET external_subtitles = ?2, edits = ?3, remuxed = NULL
                 WHERE path = ?1",
                params![path, external, edits],
            )
        });
    }
}
