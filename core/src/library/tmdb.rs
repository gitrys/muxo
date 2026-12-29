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
                let path = path.clone();
                self.save(move |t| {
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
                let key = key.clone();
                self.save(move |t| {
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

    /// Settings › File names (D127) as the app gave them.
    pub fn file_naming(&self) -> &FileNaming {
        &self.file_naming
    }

    /// Takes Settings › File names (D127): at the start and after every save.
    pub fn set_file_naming(&mut self, naming: FileNaming) {
        self.file_naming = naming;
    }

    /// The matches whose titles the file names still need (D127), each film or series once:
    /// target, type and TMDB id.
    pub fn title_targets(&self) -> Vec<(Target, TmdbType, u32)> {
        let mut targets: Vec<(Target, TmdbType, u32)> = Vec::new();
        for file in &self.files {
            let (target, found) = match &file.series {
                Some(series) => (Target::Series(series.key.clone()), &file.series_tmdb),
                None => (Target::File(file.path.clone()), &file.tmdb),
            };
            if let Some(found) = found.as_ref().and_then(|f| f.found.as_ref())
                && self.file_naming.needs_title(found)
                && !targets.iter().any(|(t, _, _)| *t == target)
            {
                targets.push((target, found.kind, found.id));
            }
        }
        targets
    }

    /// Stores the titles TMDB gave for the match `id` of `target` (D127). Nothing happens when
    /// the target has another match by now (the user chose one meanwhile) or none.
    pub fn set_tmdb_titles(
        &mut self,
        target: &Target,
        id: u32,
        original_title: String,
        local: Option<LocalTitle>,
    ) {
        let Some(mut answer) = self.tmdb_of(target).cloned() else {
            return;
        };
        let Some(found) = answer.found.as_mut().filter(|f| f.id == id) else {
            return;
        };
        found.original_title = Some(original_title);
        if local.is_some() {
            found.local_title = local;
        }
        self.set_tmdb(target, answer);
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
                let path = path.clone();
                self.save(move |t| {
                    t.execute(
                        "UPDATE library_files SET tmdb = NULL WHERE path = ?1",
                        [&path],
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
                let key = key.clone();
                self.save(move |t| {
                    t.execute("DELETE FROM series_tmdb WHERE series_key = ?1", [&key])
                });
            }
        }
    }

    /// Takes the stored match of each listed file in `paths` (its series for an episode) as
    /// right, by the user (D185): no longer uncertain, kept like a match chosen by hand. Each
    /// film or series once; an answer without a match stays as it is. All paths are checked
    /// before anything changes.
    pub fn confirm_tmdb(&mut self, paths: &[String]) -> Result<(), AppError> {
        let mut targets: Vec<Target> = Vec::new();
        for path in paths {
            let target = self.tmdb_target_of(path)?;
            if !targets.contains(&target) {
                targets.push(target);
            }
        }
        for target in targets {
            let Some(mut answer) = self.tmdb_of(&target).cloned() else {
                continue;
            };
            let Some(found) = answer.found.as_mut() else {
                continue;
            };
            found.uncertain = false;
            answer.by_hand = true;
            self.set_tmdb(&target, answer);
        }
        Ok(())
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
