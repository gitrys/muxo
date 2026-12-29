//! Subtitles in the Subtitles tab without a video (D116): a stack of subtitle files whose HI is
//! to go, with no film to add them to. Each is copied into Muxo's data folder like an added
//! subtitle (D34, `loose-subtitles/` instead of `subtitles/`), worked on there, and the result is
//! saved next to the user's file (`subtitle_process::loose_target`). The user's file is the key:
//! every command that names an added subtitle by (video, track) names a loose one by (its file,
//! [`LOOSE_ID`]).

use super::facts::SubtitleCheck;
use super::*;

use crate::subtitle_process;
use crate::track_cues;

/// The track ID of every loose subtitle: it is alone, its file is its key.
pub const LOOSE_ID: u32 = external::FIRST_ID;

/// Loose subtitles in the order they were added (D116), with Muxo's copy and where the result was
/// last saved.
pub const LOOSE_MIGRATIONS: TableMigrations = TableMigrations {
    table: "loose_subtitles",
    steps: &["CREATE TABLE loose_subtitles (
        original TEXT PRIMARY KEY NOT NULL,
        position INTEGER NOT NULL,
        subtitle TEXT NOT NULL,
        saved_to TEXT,
        added_at INTEGER NOT NULL
    );"],
};

/// A subtitle in the Subtitles tab without a video (D116).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LooseSubtitle {
    /// Muxo's copy, read like an added subtitle; `original` is the user's file and the key.
    pub subtitle: ExternalSubtitle,
    /// The file the last processing saved; the next one replaces it, never another file.
    pub saved_to: Option<String>,
}

/// A loose subtitle as the window shows it (D116).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LooseRow {
    /// The user's file: what the commands take as `path`, with [`LOOSE_ID`] as the track.
    pub path: String,
    /// The copy as a track: name, language, cues, and whether the copy is missing.
    pub track: Track,
    /// What it allows, as for an added subtitle.
    pub check: SubtitleCheck,
    /// Where its result was last saved.
    pub saved_to: Option<String>,
}

impl LooseSubtitle {
    fn row(&self) -> LooseRow {
        let track = self.subtitle.current_track();
        let check = SubtitleCheck {
            track: track.id,
            srt: subtitle_process::is_added_srt(&track),
            process_blocked: subtitle_process::process_blocked(&track),
            save_blocked: Some("A subtitle without a video is a file already.".to_owned()),
            cues_blocked: track_cues::cues_blocked(std::slice::from_ref(&track), track.id),
            restore_blocked: self.subtitle.restore_blocked(),
            // No video, so no audio track to sync to.
            sync_audio: None,
        };
        LooseRow {
            path: self.subtitle.original.clone(),
            track,
            check,
            saved_to: self.saved_to.clone(),
        }
    }
}

/// A stored row: the user's file, the copy as JSON, where the result went.
pub(super) struct StoredLoose {
    pub original: String,
    pub subtitle: String,
    pub saved_to: Option<String>,
}

/// The stored loose subtitles in their order; those that cannot be read are named in the second
/// list (their copies go with the tidy-up on start, the user's files stay).
pub(super) fn read_stored(rows: Vec<StoredLoose>) -> (Vec<LooseSubtitle>, Vec<String>) {
    let mut loose = Vec::with_capacity(rows.len());
    let mut unreadable = Vec::new();
    for row in rows {
        match serde_json::from_str::<ExternalSubtitle>(&row.subtitle) {
            Ok(subtitle) if subtitle.original == row.original => loose.push(LooseSubtitle {
                subtitle,
                saved_to: row.saved_to,
            }),
            _ => unreadable.push(row.original),
        }
    }
    (loose, unreadable)
}

impl Library {
    /// The loose subtitles as the window shows them (D116).
    pub(super) fn loose_rows(&self) -> Vec<LooseRow> {
        self.loose.iter().map(LooseSubtitle::row).collect()
    }

    /// The user's files of the loose subtitles, in list order: their copies' folders are kept
    /// when the others are tidied up on start.
    pub fn loose_paths(&self) -> Vec<PathBuf> {
        self.loose
            .iter()
            .map(|l| PathBuf::from(&l.subtitle.original))
            .collect()
    }

    /// The loose subtitle of the user's file `path`.
    pub fn loose(&self, path: &str) -> Option<&LooseSubtitle> {
        self.loose.iter().find(|l| l.subtitle.original == path)
    }

    fn loose_mut(&mut self, path: &str) -> Result<&mut LooseSubtitle, AppError> {
        self.loose
            .iter_mut()
            .find(|l| l.subtitle.original == path)
            .ok_or_else(|| AppError::InvalidState(format!("{path} is not in the list.")))
    }

    /// Adds loose subtitles (D116) at the end; one whose user file is there already is skipped
    /// (the caller deletes its copy). Returns those taken.
    pub fn add_loose(&mut self, added: Vec<ExternalSubtitle>) -> Vec<ExternalSubtitle> {
        let mut taken = Vec::new();
        for subtitle in added {
            if self.loose(&subtitle.original).is_some() {
                continue;
            }
            let json = serde_json::to_string(&subtitle).ok();
            let original = subtitle.original.clone();
            self.loose.push(LooseSubtitle {
                subtitle: subtitle.clone(),
                saved_to: None,
            });
            taken.push(subtitle);
            let Some(json) = json else {
                continue;
            };
            let added_at = now_ms();
            self.save(move |t| {
                let position: i64 = t.query_row(
                    "SELECT COALESCE(MAX(position), -1) + 1 FROM loose_subtitles",
                    [],
                    |r| r.get(0),
                )?;
                t.execute(
                    "INSERT OR REPLACE INTO loose_subtitles
                     (original, position, subtitle, saved_to, added_at)
                     VALUES (?1, ?2, ?3, NULL, ?4)",
                    params![original, position, json, added_at],
                )
            });
        }
        taken
    }

    /// Takes the loose subtitle of `path` from the list; returns it, so the caller deletes the
    /// copy (never the user's file, nor a result saved next to it).
    pub fn remove_loose(&mut self, path: &str) -> Result<ExternalSubtitle, AppError> {
        let index = self
            .loose
            .iter()
            .position(|l| l.subtitle.original == path)
            .ok_or_else(|| AppError::InvalidState(format!("{path} is not in the list.")))?;
        let removed = self.loose.remove(index);
        let path = path.to_owned();
        self.save(move |t| {
            t.execute(
                "DELETE FROM loose_subtitles WHERE original = ?1",
                params![path],
            )
        });
        Ok(removed.subtitle)
    }

    /// After the processing saved the loose subtitle of `path` to `saved_to` (D116).
    pub fn loose_saved(&mut self, path: &str, saved_to: String) -> Result<(), AppError> {
        self.loose_mut(path)?.saved_to = Some(saved_to);
        self.store_loose(path);
        Ok(())
    }

    /// HI removal rewrote the copy of the loose subtitle `path`: its cues as now, UTF-8; changed
    /// from the file as added only when `changed` (a rewrite that removed nothing is no change,
    /// so there is nothing to save, D116).
    pub fn loose_synced(&mut self, path: &str, cues: usize, changed: bool) -> Result<(), AppError> {
        let subtitle = &mut self.loose_mut(path)?.subtitle;
        subtitle.track.cues = Some(u32::try_from(cues).unwrap_or(u32::MAX));
        if let Some(external) = &mut subtitle.track.external {
            external.charset = Some("UTF-8".to_owned());
        }
        subtitle.changed |= changed;
        self.store_loose(path);
        Ok(())
    }

    /// "Restore original" put the copy of the loose subtitle `path` back as it was added.
    pub(super) fn loose_restored(
        &mut self,
        path: &str,
        restored: external::Restored,
    ) -> Result<(), AppError> {
        let subtitle = &mut self.loose_mut(path)?.subtitle;
        subtitle.track.cues = Some(restored.cues);
        if let Some(external) = &mut subtitle.track.external {
            external.charset = restored.charset;
        }
        subtitle.changed = false;
        self.store_loose(path);
        Ok(())
    }

    fn store_loose(&mut self, path: &str) {
        let Some(loose) = self.loose(path) else {
            return;
        };
        let Ok(json) = serde_json::to_string(&loose.subtitle) else {
            return;
        };
        let saved_to = loose.saved_to.clone();
        let path = path.to_owned();
        self.save(move |t| {
            t.execute(
                "UPDATE loose_subtitles SET subtitle = ?2, saved_to = ?3 WHERE original = ?1",
                params![path, json, saved_to],
            )
        });
    }

    /// The added subtitle `track_id` of the listed file `path`, or the loose subtitle of the user's
    /// file `path` (D116): what "Restore original" works on.
    pub fn subtitle_of(&self, path: &str, track_id: u32) -> Result<ExternalSubtitle, AppError> {
        if self.file(path).is_none()
            && let Some(loose) = self.loose(path)
        {
            if track_id != LOOSE_ID {
                return Err(AppError::InvalidState(format!(
                    "Track {track_id} is no added subtitle."
                )));
            }
            return Ok(loose.subtitle.clone());
        }
        let (known, _) = self.externals_of(path)?;
        known.into_iter().find(|e| e.id == track_id).ok_or_else(|| {
            AppError::InvalidState(format!("Track {track_id} is no added subtitle."))
        })
    }

    /// Muxo's copy of the added subtitle `track_id` of the listed file `path`, or of the loose
    /// subtitle of the user's file `path` (D116), and its character set; refused while the file is
    /// not analysed or the copy is missing.
    pub fn subtitle_copy(
        &self,
        path: &str,
        track_id: u32,
    ) -> Result<(PathBuf, Option<String>), AppError> {
        let track = match (self.file(path), self.loose(path)) {
            (Some(file), _) => {
                let FileStatus::Ready { tracks, .. } = &file.status else {
                    return Err(AppError::InvalidState(format!(
                        "{} is not analysed yet.",
                        file.name
                    )));
                };
                crate::sync::check_added(tracks, track_id)?.clone()
            }
            (None, Some(loose)) => {
                let track = loose.subtitle.current_track();
                crate::sync::check_added(std::slice::from_ref(&track), track_id)?.clone()
            }
            (None, None) => {
                return Err(AppError::InvalidState(format!(
                    "{path} is not in the file list."
                )));
            }
        };
        let external = track
            .external
            .ok_or_else(|| AppError::Internal("The added subtitle has no copy.".to_owned()))?;
        Ok((PathBuf::from(external.path), external.charset))
    }
}
