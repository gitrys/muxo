//! Original languages set by hand for a file or a series (D18, D22).

use super::*;

impl Library {
    /// True if a listed file belongs to the series with this key.
    pub fn has_series(&self, key: &str) -> bool {
        self.files
            .iter()
            .any(|f| f.series.as_ref().is_some_and(|s| s.key == key))
    }

    /// The paths of the listed files of the series with this key.
    pub fn series_paths(&self, key: &str) -> Vec<String> {
        self.files
            .iter()
            .filter(|f| f.series.as_ref().is_some_and(|s| s.key == key))
            .map(|f| f.path.clone())
            .collect()
    }

    /// Sets (`Some`) or clears (`None`) the original language of the listed files among `paths`
    /// and makes their proposals again. Returns how many were listed. Refused as a whole while one
    /// of them waits for or is in a remux (D27, ta09 B2).
    pub fn set_original_language(
        &mut self,
        paths: &[String],
        language: Option<LanguageTag>,
    ) -> Result<usize, AppError> {
        let names: Vec<String> = self
            .files
            .iter()
            .filter(|f| paths.contains(&f.path))
            .map(|f| f.name.clone())
            .collect();
        let before = self.before_change(
            format!(
                "Original language {} · {}",
                language_words(language.as_ref()),
                history::files_words(&names)
            ),
            paths,
            None,
        )?;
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
        let code = language.as_ref().map(|l| l.as_str().to_owned());
        let count = changed.len();
        if !changed.is_empty() {
            self.save(move |t| {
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
        self.record(before);
        Ok(count)
    }

    /// Sets (`Some`) or clears (`None`) the original language of a whole series (by series key).
    /// It applies to every listed episode without its own setting, and to episodes added later.
    /// Returns how many listed files belong to the series. Refused while one of them waits for or
    /// is in a remux (D27, ta09 B2).
    pub fn set_series_language(
        &mut self,
        key: &str,
        language: Option<LanguageTag>,
    ) -> Result<usize, AppError> {
        let name = self
            .files
            .iter()
            .find_map(|f| {
                f.series
                    .as_ref()
                    .filter(|s| s.key == key)
                    .map(|s| s.name.clone())
            })
            .unwrap_or_else(|| key.to_owned());
        let before = self.before_change(
            format!(
                "Series language {} · {name}",
                language_words(language.as_ref())
            ),
            &[],
            Some(key),
        )?;
        let count = self.apply_series_language(key, language).len();
        self.record(before);
        Ok(count)
    }

    /// Sets the series language without a step of the history (also for undo and redo, D63);
    /// returns the listed episodes.
    pub(super) fn apply_series_language(
        &mut self,
        key: &str,
        language: Option<LanguageTag>,
    ) -> Vec<String> {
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
        let code = language.as_ref().map(|l| l.as_str().to_owned());
        let key = key.to_owned();
        let changed = episodes.clone();
        self.save(move |t| {
            for path in &changed {
                t.execute(
                    "UPDATE library_files SET remuxed = NULL WHERE path = ?1",
                    [path],
                )?;
            }
            match &code {
                Some(code) => t.execute(
                    "INSERT INTO series_languages (series_key, language) VALUES (?1, ?2)
                     ON CONFLICT(series_key) DO UPDATE SET language = excluded.language",
                    params![key, code],
                )?,
                None => t.execute("DELETE FROM series_languages WHERE series_key = ?1", [&key])?,
            };
            Ok(())
        });
        episodes
    }
}

/// "EN", or "none" for a language cleared, in the name of a step (D63).
fn language_words(language: Option<&LanguageTag>) -> String {
    language.map_or_else(|| "none".to_owned(), |l| l.as_str().to_uppercase())
}
