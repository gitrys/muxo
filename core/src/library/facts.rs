//! What the window shows about a file that follows from the list alone (D84): whether it needs a
//! look before the remux, whether TMDB's match is uncertain, where its original language comes
//! from, and to which files an added subtitle went. Made once per snapshot, so the window
//! decides none of it.

use serde::Serialize;
use specta::Type;

use super::{FileStatus, LibraryFile};
use crate::external::ExternalSubtitle;
use crate::language::LanguageTag;
use crate::mkvmerge::TrackKind;
use crate::{extract, subtitle_process, sync};

/// Filled in for each snapshot ([`super::Library::snapshot`]); in the list itself it is not kept
/// up to date, so the backend asks the methods below instead of reading it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FileFacts {
    /// Worth a look before the remux (ta_01): a kept audio or subtitle track has no language
    /// (Inventar 6.6), the original language is unknown and audio tracks stay only for that (D227),
    /// or TMDB's match is uncertain.
    pub needs_review: bool,
    /// TMDB's match (the series' for an episode) is uncertain and was not chosen by hand.
    pub tmdb_uncertain: bool,
    /// The original language the file has now and where it comes from (D40); `None` before the
    /// analysis when nothing gives one.
    pub original: Option<OriginalSource>,
    /// What each subtitle track of the analysed file allows (D85).
    pub subtitles: Vec<SubtitleCheck>,
}

/// What one subtitle track allows (D65, D66, D68).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleCheck {
    pub track: u32,
    /// An added SRT subtitle: the cue list can show it.
    pub srt: bool,
    /// Why HI removal and sync cannot work on it; `None` when they can.
    pub process_blocked: Option<String>,
    /// Why "Save as SRT" cannot take it; `None` when it can.
    pub save_blocked: Option<String>,
    /// Why "View cues…" cannot show it (D97); `None` when it can.
    pub cues_blocked: Option<String>,
    /// Why "Restore original" cannot put it back as added (D103); `None` when it can.
    pub restore_blocked: Option<String>,
    /// The audio track a sync of it takes when none is chosen ([`sync::default_audio`], D85,
    /// D120); `None` without an audio track.
    pub sync_audio: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OriginalSource {
    /// `None` when the analysed file has none.
    pub code: Option<LanguageTag>,
    /// E.g. "TMDB: Inception (2010)" or "Set by you for this file".
    pub reason: String,
    /// Comes with an uncertain TMDB match.
    pub uncertain: bool,
}

/// An added subtitle file by its name and the files it went to (D44, D55).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AddedSubtitle {
    /// The file name in lower case: the sidebar finds subtitles by their name without case, as
    /// the old app did.
    pub name_key: String,
    /// The titles of the files it was added to, in list order, each once.
    pub titles: Vec<String>,
}

impl LibraryFile {
    /// See [`FileFacts::tmdb_uncertain`].
    pub fn tmdb_uncertain(&self) -> bool {
        let answer = if self.series.is_some() {
            &self.series_tmdb
        } else {
            &self.tmdb
        };
        answer.as_ref().is_some_and(|answer| {
            !answer.by_hand && answer.found.as_ref().is_some_and(|found| found.uncertain)
        })
    }

    /// See [`FileFacts::needs_review`].
    pub fn needs_review(&self) -> bool {
        match &self.status {
            FileStatus::Ready { proposal, .. } => {
                !proposal.unknown_languages.is_empty()
                    || !proposal.maybe_original.is_empty()
                    || self.tmdb_uncertain()
            }
            _ => false,
        }
    }

    /// See [`FileFacts::original`]. Analysed: what the proposal uses and why. Before: what is
    /// given from outside the file (by hand, for the series, TMDB), as the proposal will take it.
    pub fn original_source(&self) -> Option<OriginalSource> {
        let uncertain = self.tmdb_uncertain();
        if let FileStatus::Ready { proposal, .. } = &self.status {
            return Some(OriginalSource {
                code: proposal.original_language.clone(),
                reason: proposal.original_language_reason.clone(),
                uncertain,
            });
        }
        let given = self.given_original()?;
        // Only the TMDB answer can be uncertain; a language set by hand is not.
        let by_hand = self.original_language.is_some()
            || (self.series.is_some() && self.series_language.is_some());
        Some(OriginalSource {
            code: Some(given.language),
            reason: given.reason,
            uncertain: uncertain && !by_hand,
        })
    }

    pub(super) fn facts(&self) -> FileFacts {
        let subtitles = match &self.status {
            FileStatus::Ready { tracks, proposal } => tracks
                .iter()
                .filter(|t| t.kind == TrackKind::Subtitles)
                .map(|t| SubtitleCheck {
                    track: t.id,
                    srt: subtitle_process::is_added_srt(t),
                    process_blocked: subtitle_process::process_blocked(t),
                    save_blocked: extract::extractable(tracks, t.id)
                        .err()
                        .map(|e| e.to_string()),
                    cues_blocked: crate::track_cues::cues_blocked(tracks, t.id),
                    restore_blocked: self.external.iter().find(|e| e.id == t.id).map_or_else(
                        || Some("Only an added subtitle can be restored.".to_owned()),
                        ExternalSubtitle::restore_blocked,
                    ),
                    sync_audio: sync::default_audio(tracks, proposal, t.id),
                })
                .collect(),
            _ => Vec::new(),
        };
        FileFacts {
            needs_review: self.needs_review(),
            tmdb_uncertain: self.tmdb_uncertain(),
            original: self.original_source(),
            subtitles,
        }
    }
}

/// The added subtitles of the analysed `files` by their name without case, as the sidebar marks
/// them ("Already added to …").
pub fn added_subtitles(files: &[LibraryFile]) -> Vec<AddedSubtitle> {
    let mut added: Vec<AddedSubtitle> = Vec::new();
    for file in files {
        let FileStatus::Ready { tracks, .. } = &file.status else {
            continue;
        };
        let title = if file.title.title.is_empty() {
            file.name.clone()
        } else {
            file.title.title.clone()
        };
        for external in tracks.iter().filter_map(|t| t.external.as_ref()) {
            let key = external.file_name.to_lowercase();
            match added.iter_mut().find(|a| a.name_key == key) {
                Some(entry) => {
                    if !entry.titles.contains(&title) {
                        entry.titles.push(title.clone());
                    }
                }
                None => added.push(AddedSubtitle {
                    name_key: key,
                    titles: vec![title.clone()],
                }),
            }
        }
    }
    added
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edits::FileEdits;
    use crate::mkvmerge::Track;
    use crate::proposal::{Proposal, QuickEdit};
    use crate::series::SeriesInfo;
    use crate::tmdb::{TmdbFound, TmdbMatch, TmdbType};

    fn tag(code: &str) -> LanguageTag {
        LanguageTag::parse(code).unwrap()
    }

    fn file(path: &str) -> LibraryFile {
        LibraryFile {
            path: path.to_owned(),
            name: path.to_owned(),
            status: FileStatus::Pending,
            series: None,
            original_language: None,
            series_language: None,
            edits: FileEdits::default(),
            notice: None,
            remuxed: None,
            tmdb: None,
            series_tmdb: None,
            title: crate::title::TitleYear {
                title: String::new(),
                year: None,
            },
            size: None,
            external: Vec::new(),
            facts: FileFacts::default(),
        }
    }

    fn ready(path: &str, unknown_languages: Vec<u32>, tracks: Vec<Track>) -> LibraryFile {
        LibraryFile {
            status: FileStatus::Ready {
                tracks,
                proposal: Box::new(Proposal {
                    profile: None,
                    profile_index: None,
                    profile_reason: String::new(),
                    original_language: Some(tag("en")),
                    original_language_reason: "TMDB: Inception (2010)".to_owned(),
                    edit_count: 0,
                    warnings: Vec::new(),
                    unknown_languages,
                    maybe_original: Vec::new(),
                    quick_edit: QuickEdit {
                        changed: 0,
                        blocker: None,
                    },
                    tracks: Vec::new(),
                }),
            },
            ..file(path)
        }
    }

    fn found(uncertain: bool, by_hand: bool) -> Option<TmdbFound> {
        Some(TmdbFound {
            found: Some(TmdbMatch {
                id: 1,
                kind: TmdbType::Movie,
                title: "The Intern".to_owned(),
                year: Some(2015),
                original_language: Some(tag("en")),
                uncertain,
                original_title: None,
                local_title: None,
            }),
            at_ms: 0,
            by_hand,
        })
    }

    fn episode(path: &str) -> LibraryFile {
        LibraryFile {
            series: Some(SeriesInfo {
                name: "Dark".to_owned(),
                key: "dark".to_owned(),
                season: 1,
                episode: Some(1),
                last_episode: None,
            }),
            ..file(path)
        }
    }

    /// The cases of the window's `remux-jobs.test.ts` (needsReview) before D84.
    #[test]
    fn a_file_needs_review_for_a_track_without_language_or_an_uncertain_match() {
        assert!(ready("a", vec![3], Vec::new()).needs_review());
        assert!(!ready("a", Vec::new(), Vec::new()).needs_review());
        assert!(!file("a").needs_review());
        let mut undecided = ready("a", Vec::new(), Vec::new());
        if let FileStatus::Ready { proposal, .. } = &mut undecided.status {
            proposal.maybe_original = vec![1];
        }
        assert!(undecided.needs_review());
        let with = |tmdb| LibraryFile {
            tmdb,
            ..ready("a", Vec::new(), Vec::new())
        };
        assert!(with(found(true, false)).needs_review());
        assert!(!with(found(false, false)).needs_review());
        assert!(!with(found(true, true)).needs_review());
        // An episode goes by its series' match.
        let ep = |tmdb, series_tmdb| LibraryFile {
            tmdb,
            series_tmdb,
            status: ready("e", Vec::new(), Vec::new()).status,
            ..episode("e")
        };
        assert!(!ep(found(true, false), None).needs_review());
        assert!(ep(None, found(true, false)).needs_review());
    }

    #[test]
    fn the_original_language_comes_from_the_proposal_else_from_what_is_given() {
        let analysed = ready("a", Vec::new(), Vec::new())
            .original_source()
            .unwrap();
        assert_eq!(analysed.code, Some(tag("en")));
        assert_eq!(analysed.reason, "TMDB: Inception (2010)");

        assert_eq!(file("p").original_source(), None);
        let by_hand = LibraryFile {
            original_language: Some(tag("de")),
            tmdb: found(true, false),
            ..file("p")
        };
        let source = by_hand.original_source().unwrap();
        assert_eq!(source.code, Some(tag("de")));
        assert!(!source.uncertain, "a language set by hand is not uncertain");
        let from_tmdb = LibraryFile {
            tmdb: found(true, false),
            ..file("p")
        }
        .original_source()
        .unwrap();
        assert!(from_tmdb.uncertain);
        assert!(from_tmdb.reason.starts_with("TMDB"), "{}", from_tmdb.reason);
    }

    fn track(id: u32, kind: &str, codec: &str, external: Option<(&str, bool)>) -> Track {
        serde_json::from_value(serde_json::json!({
            "id": id, "kind": kind, "codec": codec, "language": null,
            "languageIetf": null, "name": null, "channels": null,
            "flags": { "default": false, "enabled": true, "forced": false,
                       "hearingImpaired": false, "commentary": false, "original": false,
                       "visualImpaired": false },
            "cues": null, "cuesEstimated": false, "number": null,
            "external": external.map(|(path, missing)| serde_json::json!({
                "path": path, "fileName": path, "sourceId": 0, "missing": missing
            }))
        }))
        .unwrap()
    }

    /// The cases of the window's `subtitle-sync.test.ts` (defaultAudio) before D85, and the
    /// subtitle's language before them (D120).
    #[test]
    fn a_sync_takes_audio_in_the_subtitles_language_else_the_first_kept_else_the_first_removed() {
        let tracks = vec![
            track(0, "video", "AVC/H.264/MPEG-4p10", None),
            track(1, "audio", "AC-3", None),
            track(2, "audio", "AC-3", None),
            track(1000, "subtitles", "SubRip/SRT", Some(("a.srt", false))),
        ];
        // The audio tracks 1 and 2 in `order`, kept or not, with the languages of 1, 2 and 1000.
        let proposal = |order: [u32; 2], kept: [bool; 2], languages: [Option<&str>; 3]| {
            let mut proposal = crate::proposal::propose(&tracks, &crate::rules::RuleSet::default());
            let mut audio: Vec<_> = proposal
                .tracks
                .iter()
                .filter(|p| p.id == 1 || p.id == 2)
                .cloned()
                .collect();
            proposal.tracks.retain(|p| p.id != 1 && p.id != 2);
            audio.sort_by_key(|p| order.iter().position(|id| *id == p.id));
            for (p, keep) in audio.iter_mut().zip(kept) {
                p.keep = keep;
            }
            proposal.tracks.splice(1..1, audio);
            for (id, language) in [1, 2, 1000].into_iter().zip(languages) {
                let p = proposal.tracks.iter_mut().find(|p| p.id == id).unwrap();
                p.language.value = language.map(str::to_owned);
            }
            proposal
        };
        let audio = |order, kept, languages| {
            sync::default_audio(&tracks, &proposal(order, kept, languages), 1000)
        };
        // Without languages: kept tracks in the proposed order come first.
        assert_eq!(audio([2, 1], [true, true], [None; 3]), Some(2));
        assert_eq!(audio([1, 2], [false, true], [None; 3]), Some(2));
        // All removed: the first of them.
        assert_eq!(audio([2, 1], [false, false], [None; 3]), Some(2));
        // No audio at all.
        let none = proposal([1, 2], [true, true], [None; 3]);
        assert_eq!(sync::default_audio(&tracks[..1], &none, 1000), None);

        let german = [Some("en"), Some("de"), Some("de")];
        // A German subtitle takes the German track, even a removed one before a kept other.
        assert_eq!(audio([1, 2], [true, true], german), Some(2));
        assert_eq!(audio([1, 2], [true, false], german), Some(2));
        // Of two German tracks the kept one, then the proposed order.
        let both = [Some("de"), Some("de"), Some("de")];
        assert_eq!(audio([1, 2], [false, true], both), Some(2));
        assert_eq!(audio([2, 1], [true, true], both), Some(2));
        // The base language counts: Swiss German matches German.
        assert_eq!(
            audio(
                [1, 2],
                [true, true],
                [Some("en"), Some("de"), Some("de-CH")]
            ),
            Some(2)
        );
        // No track in the language: the first kept one.
        assert_eq!(
            audio([1, 2], [true, true], [Some("en"), Some("de"), Some("fr")]),
            Some(1)
        );
        // A subtitle without a language does not match a track without one.
        assert_eq!(
            audio([1, 2], [false, true], [None, Some("en"), None]),
            Some(2)
        );

        let file = LibraryFile {
            status: FileStatus::Ready {
                proposal: Box::new(proposal([1, 2], [true, true], german)),
                tracks: tracks.clone(),
            },
            ..file("a")
        };
        let facts = file.facts();
        let added = facts.subtitles.iter().find(|c| c.track == 1000).unwrap();
        assert!(added.srt && added.process_blocked.is_none());
        assert_eq!(
            added.save_blocked.as_deref(),
            Some("An added subtitle is a file already.")
        );
        assert_eq!(
            added.sync_audio,
            Some(2),
            "each subtitle says its own audio"
        );
    }

    /// The cases of the window's `subtitle-batch.test.ts` / `subtitle-extract.test.ts`
    /// (blockedReason, saveBlocked) before D85.
    #[test]
    fn each_subtitle_says_what_it_allows() {
        let tracks = vec![
            track(3, "subtitles", "SubRip/SRT", None),
            track(4, "subtitles", "HDMV PGS", None),
            track(1000, "subtitles", "SubStationAlpha", Some(("b.ass", false))),
            track(1001, "subtitles", "SubRip/SRT", Some(("c.srt", true))),
        ];
        let checks = ready("a", Vec::new(), tracks).facts().subtitles;
        let of = |id: u32| checks.iter().find(|c| c.track == id).unwrap();
        // Own text track: can be saved, not processed (it is no file yet).
        assert_eq!(of(3).save_blocked, None);
        assert!(
            of(3)
                .process_blocked
                .as_deref()
                .unwrap()
                .starts_with("Only added subtitles")
        );
        assert!(!of(3).srt);
        assert_eq!(
            of(4).save_blocked.as_deref(),
            Some("HDMV PGS is an image subtitle; it cannot become text.")
        );
        // "View cues…" (D97) takes own text tracks only, as the export does.
        assert_eq!(of(3).cues_blocked, None);
        assert_eq!(of(4).cues_blocked, of(4).save_blocked);
        assert_eq!(
            of(1000).process_blocked.as_deref(),
            Some("Remove HI and sync work on SRT subtitles only.")
        );
        assert!(!of(1000).srt);
        assert!(
            of(1001)
                .process_blocked
                .as_deref()
                .unwrap()
                .contains("is missing")
        );
        // Before the analysis there is nothing to tell.
        assert!(file("p").facts().subtitles.is_empty());
    }

    #[test]
    fn added_subtitles_are_found_by_name_without_case() {
        let subtitle = |name: &str| -> Track {
            serde_json::from_value(serde_json::json!({
                "id": 1000, "kind": "subtitles", "codec": "SubRip/SRT", "language": null,
                "languageIetf": null, "name": null, "channels": null,
                "flags": { "default": false, "enabled": true, "forced": false,
                           "hearingImpaired": false, "commentary": false, "original": false, "visualImpaired": false },
                "cues": null, "cuesEstimated": false, "number": null,
                "external": { "path": "copy.srt", "fileName": name, "sourceId": 0 }
            }))
            .unwrap()
        };
        let a = LibraryFile {
            title: crate::title::TitleYear {
                title: "Film A".to_owned(),
                year: None,
            },
            ..ready("D:/a.mkv", Vec::new(), vec![subtitle("Film.de.srt")])
        };
        let b = ready("D:/b.mkv", Vec::new(), vec![subtitle("film.DE.srt")]);
        assert_eq!(
            added_subtitles(&[a, b, file("D:/c.mkv")]),
            vec![AddedSubtitle {
                name_key: "film.de.srt".to_owned(),
                titles: vec!["Film A".to_owned(), "D:/b.mkv".to_owned()],
            }]
        );
    }
}
