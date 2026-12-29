//! Loading the saved list (D17): the stored rows, checked against the files on disk.

use super::*;

impl Library {
    /// Loads the saved list. A stored result counts only if the file's size and modification time
    /// are unchanged and it is not a failure caused outside the file (a missing tool, say); other
    /// files are set to pending and returned for analysis. Files that no longer exist become
    /// `Missing`; their stored result stays for when they are back (D229). The other new states are
    /// saved.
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
        let mut unanalysed_new = HashSet::new();
        let mut stamps = HashMap::new();
        let mut gone = HashMap::new();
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
                title: heading_of(&row.name, series.as_ref()),
                series,
                path: row.path.clone(),
                name: row.name.clone(),
                status: FileStatus::Pending,
                original_language,
                series_language,
                edits,
                notice: None,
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
                // The size of the last analysis; a changed file is analysed again and updates it.
                size: row.size.map(|bytes| bytes as f64),
                external: match row.external.as_deref().map(serde_json::from_str) {
                    None => Vec::new(),
                    Some(Ok(external)) => external,
                    Some(Err(_)) => {
                        unreadable_external.push(row.name.clone());
                        Vec::new()
                    }
                },
                facts: FileFacts::default(),
            };
            file.series_tmdb = file
                .series
                .as_ref()
                .and_then(|s| series_tmdb.get(&s.key).cloned());
            let stamp = FileStamp::of(&path);
            file.status = match stamp {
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
            // A stored result counts only at the stamp it was made at, so that is the one now.
            if let (Some(stamp), FileStatus::Ready { .. }) = (stamp, &file.status) {
                stamps.insert(row.path.clone(), stamp);
            }
            // Never analysed (still pending when Muxo closed): new, it takes its subtitles (D96).
            if row.status == FileStatus::Pending.key() && file.status == FileStatus::Pending {
                unanalysed_new.insert(row.path.clone());
            }
            if let (FileStatus::Missing, Some(stored)) = (&file.status, row.stamp()) {
                gone.insert(row.path, stored);
            } else if file.status.key() != row.status {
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
        // Loose subtitles (D116); one that cannot be read is named, its copy goes on start.
        let stored_loose = db.read(|c| {
            let mut statement = c.prepare(
                "SELECT original, subtitle, saved_to FROM loose_subtitles ORDER BY position",
            )?;
            let rows = statement
                .query_map([], |r| {
                    Ok(loose::StoredLoose {
                        original: r.get(0)?,
                        subtitle: r.get(1)?,
                        saved_to: r.get(2)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows)
        })?;
        let (loose, unreadable_loose) = loose::read_stored(stored_loose);
        if !unreadable_loose.is_empty() {
            warnings.push(format!(
                "These subtitles without a video could not be read; add them again: {}.",
                unreadable_loose.join(", ")
            ));
        }
        let warning = (!warnings.is_empty()).then(|| warnings.join(" "));
        // Files analysed before the seen values were noted (D46) fill the list without news;
        // for the others this adds nothing.
        let noted = db.write(|t| {
            for file in &files {
                if let FileStatus::Ready { tracks, .. } = &file.status {
                    seen::record_known(t, &file.path, tracks)?;
                }
            }
            Ok(())
        });
        if let Err(e) = noted {
            log::warn!("The track values of the listed files could not be noted: {e}");
        }
        Ok((
            Library {
                files,
                series_languages,
                series_tmdb,
                db: Some(db),
                lasting_warning: warning,
                save_warning: None,
                unsaved: super::UnsavedWrites::default(),
                rules: Arc::new(rules),
                rules_notice,
                new_unnamed: Vec::new(),
                // The steps end with the app (D63).
                history: history::History::default(),
                unanalysed_new,
                stamps,
                gone,
                loose,
                // The app gives Settings › File names right after loading (D127).
                file_naming: FileNaming::default(),
                // The app gives the job system once it has started.
                job_lock: None,
            },
            to_analyze,
        ))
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
    /// The stamp the stored result was made at.
    fn stamp(&self) -> Option<FileStamp> {
        Some(FileStamp {
            size: u64::try_from(self.size?).ok()?,
            modified_ms: self.modified_ms?,
        })
    }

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
        if self.stamp()? != now {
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
