//! What the SubDL tab needs of the listed files (D71): the search to start with, the subtitle
//! languages a file keeps and the ones the rules want but it lacks.

use super::*;
use crate::proposal::Proposal;
use crate::rules::{LanguageRef, SubtitleKind, SubtitleSlot};
use crate::subdl::{
    ListedEpisode, MissingLanguage, Reference, SeasonReference, SubdlFile, SubdlQuery, SubdlType,
    SubtitleLanguage, subdl_code,
};
use crate::tmdb::{TmdbMatch, TmdbType};

impl Library {
    /// Every listed file as the SubDL tab shows it.
    pub fn subdl_files(&self) -> Vec<SubdlFile> {
        self.files
            .iter()
            .map(|file| self.subdl_file(file))
            .collect()
    }

    /// The listed file `path` as reference of a search (D71).
    pub fn subdl_reference(&self, path: &str) -> Result<Reference, AppError> {
        let file =
            self.files.iter().find(|f| f.path == path).ok_or_else(|| {
                AppError::InvalidState(format!("{path} is not in the file list."))
            })?;
        Ok(Reference {
            file_name: file.name.clone(),
            name_query: name_query(file, Vec::new()),
            tmdb_id: tmdb_match(file).map(|m| m.id),
        })
    }

    /// The listed episodes `paths` of one season as reference of a search for it (P7a). Files
    /// without an episode number are left out; files of another show or season are refused.
    pub fn subdl_season_reference(&self, paths: &[String]) -> Result<SeasonReference, AppError> {
        let mut first: Option<&LibraryFile> = None;
        let mut episodes = Vec::new();
        for path in paths {
            let file = self.files.iter().find(|f| &f.path == path).ok_or_else(|| {
                AppError::InvalidState(format!("{path} is not in the file list."))
            })?;
            let series = file.series.as_ref().ok_or_else(|| {
                AppError::InvalidInput(format!("{} is no episode of a series.", file.name))
            })?;
            match first.and_then(|f| f.series.as_ref()) {
                Some(seen) if seen.key != series.key || seen.season != series.season => {
                    return Err(AppError::InvalidInput(
                        "These files are not one season of one show.".to_owned(),
                    ));
                }
                Some(_) => {}
                None => first = Some(file),
            }
            if let Some(episode) = series.episode {
                episodes.push(ListedEpisode {
                    path: file.path.clone(),
                    file_name: file.name.clone(),
                    episode,
                    last_episode: series.last_episode,
                });
            }
        }
        let (Some(file), Some(series)) = (first, first.and_then(|f| f.series.as_ref())) else {
            return Err(AppError::InvalidInput(
                "Choose the episodes of a season.".to_owned(),
            ));
        };
        episodes.sort_by_key(|e| e.episode);
        Ok(SeasonReference {
            season: series.season,
            episodes,
            name_query: SubdlQuery {
                episode: None,
                ..name_query(file, Vec::new())
            },
            tmdb_id: tmdb_match(file).map(|m| m.id),
        })
    }

    fn subdl_file(&self, file: &LibraryFile) -> SubdlFile {
        let proposal = match &file.status {
            FileStatus::Ready { proposal, .. } => Some(proposal),
            _ => None,
        };
        let wanted = proposal
            .map(|p| wanted_languages(&self.rules, p))
            .unwrap_or_default();
        let mut languages: Vec<String> = Vec::new();
        for (language, _) in &wanted {
            if let Some(code) = subdl_code(language)
                && !languages.contains(&code)
            {
                languages.push(code);
            }
        }
        languages.truncate(crate::subdl::MAX_LANGUAGES);
        let kept = proposal.map(kept_subtitles).unwrap_or_default();

        let (query, search_text, tmdb_label) = match tmdb_match(file) {
            Some(found) => {
                let kind = match found.kind {
                    TmdbType::Movie => SubdlType::Movie,
                    TmdbType::Tv => SubdlType::Tv,
                };
                let episode = file.series.as_ref().filter(|_| kind == SubdlType::Tv);
                let query = SubdlQuery {
                    tmdb_id: Some(found.id),
                    kind: Some(kind),
                    season: episode.map(|s| s.season),
                    episode: episode.and_then(|s| s.episode),
                    languages,
                    ..SubdlQuery::default()
                };
                let year = found.year.map(|y| format!(" ({y})")).unwrap_or_default();
                (
                    query,
                    format!("tmdb:{}", found.id),
                    Some(format!("{}{year}", found.title)),
                )
            }
            None => {
                let query = name_query(file, languages);
                let text = query.title.clone().unwrap_or_default();
                (query, text, None)
            }
        };

        SubdlFile {
            path: file.path.clone(),
            name: file.name.clone(),
            label: label_of(file),
            query,
            search_text,
            tmdb_label,
            subtitle_languages: present_languages(&kept),
            missing: missing_languages(&wanted, &kept),
        }
    }
}

/// The TMDB match of a film, or of the series of an episode.
fn tmdb_match(file: &LibraryFile) -> Option<&TmdbMatch> {
    let found = if file.series.is_some() {
        file.series_tmdb.as_ref()
    } else {
        file.tmdb.as_ref()
    };
    found.and_then(|f| f.found.as_ref())
}

/// The search by name: the show with season and episode, or the film's title and year from the
/// file name (as the TMDB lookup reads them, D29).
fn name_query(file: &LibraryFile, languages: Vec<String>) -> SubdlQuery {
    match &file.series {
        Some(series) => {
            let name = title::title_and_year(&series.name);
            SubdlQuery {
                title: Some(name.title),
                year: name.year,
                kind: Some(SubdlType::Tv),
                season: Some(series.season),
                episode: series.episode,
                languages,
                ..SubdlQuery::default()
            }
        }
        None => {
            let name = title::title_and_year(&file.title_stem());
            SubdlQuery {
                title: Some(name.title),
                year: name.year,
                kind: Some(SubdlType::Movie),
                languages,
                ..SubdlQuery::default()
            }
        }
    }
}

fn label_of(file: &LibraryFile) -> String {
    match &file.series {
        Some(series) => match series.episode {
            Some(episode) => format!("{} · S{:02}E{episode:02}", series.name, series.season),
            None => format!("{} · S{:02}", series.name, series.season),
        },
        None => "Movie".to_owned(),
    }
}

/// The subtitle languages of the profile that applies, with the kind each slot wants; the
/// original language resolved, commentary and switched-off slots left out (D139), and slots left
/// out whose condition the kept subtitles meet (D137): such a slot keeps nothing that plays, so
/// nothing is missing for it.
fn wanted_languages(rules: &RuleSet, proposal: &Proposal) -> Vec<(LanguageTag, SubtitleKind)> {
    let Some(profile) = proposal
        .profile_index
        .and_then(|i| rules.profiles.get(usize::try_from(i).ok()?))
    else {
        return Vec::new();
    };
    let kept = kept_subtitles(proposal);
    let original = proposal.original_language.as_ref();
    profile
        .subtitles
        .iter()
        .filter(|slot| slot.enabled && slot.kind != SubtitleKind::Commentary)
        .filter(|slot| !condition_met(slot, original, &kept))
        .filter_map(|slot| {
            let language = match &slot.language {
                LanguageRef::Code(tag) => Some(tag.clone()),
                LanguageRef::Original => proposal.original_language.clone(),
            }?;
            Some((language, slot.kind))
        })
        .collect()
}

/// True if `kept` has a subtitle one of the slot's conditions names (D137), as the rules count it:
/// language covered, kind matching. A condition on the original language counts for nothing while
/// that is unknown, as in the rules.
fn condition_met(
    slot: &SubtitleSlot,
    original: Option<&LanguageTag>,
    kept: &[(LanguageTag, SubtitleKind)],
) -> bool {
    slot.conditions.iter().any(|condition| {
        let language = match condition.language.resolve(&slot.language) {
            LanguageRef::Code(tag) => Some(tag),
            LanguageRef::Original => original.cloned(),
        };
        language.is_some_and(|language| {
            kept.iter()
                .any(|(track, kind)| language.covers(track) && condition.kind.matches(*kind))
        })
    })
}

/// Kept subtitle tracks that stay switched on, with a language and the kind Muxo takes them for.
/// A track kept but switched off (D138, D139) plays nowhere, so it counts as missing.
fn kept_subtitles(proposal: &Proposal) -> Vec<(LanguageTag, SubtitleKind)> {
    proposal
        .tracks
        .iter()
        .filter(|t| t.keep && t.enabled.value)
        .filter_map(|t| {
            let kind = t.subtitle_kind?;
            let language = LanguageTag::parse(t.language.value.as_deref()?)?;
            Some((language, kind))
        })
        .collect()
}

fn present_languages(kept: &[(LanguageTag, SubtitleKind)]) -> Vec<SubtitleLanguage> {
    let mut out: Vec<SubtitleLanguage> = Vec::new();
    for (language, kind) in kept {
        let code = language.as_str().to_ascii_uppercase();
        let forced = *kind == SubtitleKind::Forced;
        if !out.iter().any(|l| l.code == code && l.forced == forced) {
            out.push(SubtitleLanguage {
                code,
                name: language.display_name(),
                forced,
            });
        }
    }
    out
}

/// Every language a Full or SDH slot wants without such a kept track (a forced one is no full
/// subtitle; `de` is met by `de-CH`).
fn missing_languages(
    wanted: &[(LanguageTag, SubtitleKind)],
    kept: &[(LanguageTag, SubtitleKind)],
) -> Vec<MissingLanguage> {
    let full = |kind: SubtitleKind| matches!(kind, SubtitleKind::Full | SubtitleKind::Sdh);
    let mut out: Vec<MissingLanguage> = Vec::new();
    for (language, kind) in wanted {
        let code = language.as_str().to_ascii_uppercase();
        if !full(*kind) || out.iter().any(|m| m.code == code) {
            continue;
        }
        let of_language: Vec<SubtitleKind> = kept
            .iter()
            .filter(|(track, _)| language.covers(track))
            .map(|(_, kind)| *kind)
            .collect();
        if of_language.iter().any(|k| full(*k)) {
            continue;
        }
        let wants_full = wanted.iter().any(|(other, kind)| {
            *kind == SubtitleKind::Full && other.as_str().eq_ignore_ascii_case(language.as_str())
        });
        out.push(MissingLanguage {
            code,
            name: language.display_name(),
            only_forced: of_language.contains(&SubtitleKind::Forced),
            sdh: !wants_full,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mkvmerge::{Track, TrackFlags, TrackKind};

    fn tag(code: &str) -> LanguageTag {
        LanguageTag::parse(code).unwrap()
    }

    /// P7b-2: the best result per episode follows the slot; SDH only when no Full slot wants it.
    #[test]
    fn a_missing_language_says_whether_only_sdh_is_wanted() {
        let wanted = vec![
            (tag("en"), SubtitleKind::Sdh),
            (tag("en"), SubtitleKind::Full),
            (tag("fr"), SubtitleKind::Sdh),
            (tag("de"), SubtitleKind::Full),
        ];
        let missing = missing_languages(&wanted, &[]);
        let sdh: Vec<(&str, bool)> = missing.iter().map(|m| (m.code.as_str(), m.sdh)).collect();
        assert_eq!(sdh, [("EN", false), ("FR", true), ("DE", false)]);
    }

    #[test]
    fn missing_means_no_full_subtitle_of_a_wanted_language() {
        let wanted = vec![
            (tag("de"), SubtitleKind::Forced),
            (tag("de"), SubtitleKind::Full),
            (tag("en"), SubtitleKind::Full),
            (tag("en"), SubtitleKind::Sdh),
            (tag("fr"), SubtitleKind::Sdh),
            (tag("es"), SubtitleKind::Forced),
        ];
        let kept = vec![
            (tag("de"), SubtitleKind::Forced),
            (tag("fr-CA"), SubtitleKind::Full),
        ];
        let missing = missing_languages(&wanted, &kept);
        let codes: Vec<(&str, bool)> = missing
            .iter()
            .map(|m| (m.code.as_str(), m.only_forced))
            .collect();
        // German only forced, English not at all; French is met by fr-CA; a forced-only slot
        // (Spanish) is never missing.
        assert_eq!(codes, [("DE", true), ("EN", false)]);
        assert_eq!(missing[0].name, "German");
    }

    #[test]
    fn a_slot_whose_condition_is_met_wants_nothing() {
        use crate::rules::{ConditionKind, ConditionLanguage, SubtitleCondition, WhenMet};
        // English Full only without German Full or SDH (D137).
        let slot = SubtitleSlot {
            language: LanguageRef::Code(tag("en")),
            kind: SubtitleKind::Full,
            default: false,
            conditions: vec![SubtitleCondition {
                language: ConditionLanguage::Code(tag("de")),
                kind: ConditionKind::FullOrSdh,
            }],
            enabled: true,
            when_met: WhenMet::Remove,
        };
        assert!(condition_met(
            &slot,
            None,
            &[(tag("de-CH"), SubtitleKind::Sdh)]
        ));
        assert!(!condition_met(
            &slot,
            None,
            &[(tag("de"), SubtitleKind::Forced)]
        ));
        assert!(!condition_met(&slot, None, &[]));
        // On the original language: nothing while it is unknown.
        let slot = SubtitleSlot {
            conditions: vec![SubtitleCondition {
                language: ConditionLanguage::Original,
                kind: ConditionKind::Full,
            }],
            ..slot
        };
        let kept = [(tag("ja"), SubtitleKind::Full)];
        assert!(!condition_met(&slot, None, &kept));
        assert!(condition_met(&slot, Some(&tag("ja")), &kept));
    }

    fn track(id: u32, kind: TrackKind, language: &str) -> Track {
        Track {
            id,
            kind,
            codec: if kind == TrackKind::Audio {
                "AC-3"
            } else {
                "SubRip/SRT"
            }
            .to_owned(),
            language: None,
            language_ietf: Some(language.to_owned()),
            name: None,
            channels: (kind == TrackKind::Audio).then_some(2),
            flags: TrackFlags {
                default: false,
                forced: false,
                enabled: true,
                hearing_impaired: false,
                visual_impaired: false,
                commentary: false,
                original: kind == TrackKind::Audio,
            },
            cues: None,
            cues_estimated: false,
            frame_duration_ns: None,
            audio_profile: None,
            number: None,
            external: None,
        }
    }

    #[test]
    fn switched_off_slots_and_tracks_count_for_nothing() {
        // English original; the English Full and SDH slots switched off (D139). The English
        // subtitle stays in the file, switched off: it is not present, and since no English slot
        // that plays wants a full subtitle, it is not missing either.
        let mut rules = RuleSet::default();
        rules.profiles[0].subtitles[3].enabled = false;
        rules.profiles[0].subtitles[6].enabled = false;
        let tracks = [
            track(1, TrackKind::Audio, "en"),
            track(2, TrackKind::Subtitles, "en"),
            track(3, TrackKind::Subtitles, "de"),
        ];
        let proposal = crate::proposal::propose(&tracks, &rules);
        let english = proposal.tracks.iter().find(|t| t.id == 2).unwrap();
        assert!(english.keep && !english.enabled.value);

        let kept = kept_subtitles(&proposal);
        assert_eq!(kept, [(tag("de"), SubtitleKind::Full)]);
        let wanted = wanted_languages(&rules, &proposal);
        assert!(
            !wanted.iter().any(|(language, kind)| language == &tag("en")
                && matches!(kind, SubtitleKind::Full | SubtitleKind::Sdh)),
            "{wanted:?}"
        );
        assert!(wanted.contains(&(tag("de"), SubtitleKind::Full)));
        assert!(missing_languages(&wanted, &kept).is_empty());

        // With the slots on, the same track plays and counts.
        let on = crate::proposal::propose(&tracks, &RuleSet::default());
        assert!(kept_subtitles(&on).contains(&(tag("en"), SubtitleKind::Full)));
    }

    #[test]
    fn present_languages_once_per_language_and_forced() {
        let kept = vec![
            (tag("de"), SubtitleKind::Full),
            (tag("de"), SubtitleKind::Forced),
            (tag("de"), SubtitleKind::Sdh),
            (tag("en"), SubtitleKind::Full),
        ];
        let present: Vec<(String, bool)> = present_languages(&kept)
            .into_iter()
            .map(|l| (l.code, l.forced))
            .collect();
        assert_eq!(
            present,
            [
                ("DE".to_owned(), false),
                ("DE".to_owned(), true),
                ("EN".to_owned(), false)
            ]
        );
    }
}
