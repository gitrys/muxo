//! TMDB's answers for films and series (D29).

use super::*;

impl Library {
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
}
