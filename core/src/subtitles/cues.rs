//! The cues of an added subtitle for the Subtitles tab (D75): the cue list with the time each
//! starts (inventory 7.8), and what the HI removal would change in them (inventory 7.7), decided
//! by the same [`hi::cue_outcome`] the removal uses.

use std::fs;
use std::path::Path;

use serde::Serialize;
use specta::Type;

use super::hi::{self, Dropped, HiRules};
use super::{drift, srt};
use crate::AppError;
use crate::sync;

/// One cue of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CueRow {
    /// 1-based, in file order.
    pub index: u32,
    /// As written ("00:01:02,500").
    pub start: String,
    pub start_ms: u32,
    /// When it ends; for comparing two tracks (D159).
    pub end_ms: u32,
    pub text: String,
}

/// A cue the HI removal changes or leaves out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HiChange {
    pub index: u32,
    pub start: String,
    pub start_ms: u32,
    pub before: String,
    pub after: String,
    pub dropped: Option<Dropped>,
}

/// What the HI removal would do to a subtitle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HiPreview {
    /// All cues of the subtitle.
    pub total: u32,
    pub changes: Vec<HiChange>,
}

/// The text of Muxo's copy of an added subtitle, in its character set (D34); SRT only.
pub fn read_copy(copy: &Path, charset: Option<&str>) -> Result<String, AppError> {
    if !copy
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("srt"))
    {
        return Err(AppError::InvalidInput(
            "Only SRT subtitles can be listed and previewed.".to_owned(),
        ));
    }
    let bytes = fs::read(copy).map_err(|e| AppError::Io(format!("{}: {e}.", copy.display())))?;
    Ok(sync::decode(&bytes, charset))
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// A time that cannot be read is 0 here: the list shows it as written, and moving the subtitle
/// refuses it (D220).
fn ms(start: &str) -> u32 {
    u32::try_from(drift::timestamp_ms(start).unwrap_or(0)).unwrap_or(u32::MAX)
}

/// The cues of an SRT text.
pub fn cue_rows(content: &str) -> Vec<CueRow> {
    srt::parse(content)
        .into_iter()
        .enumerate()
        .map(|(i, cue)| CueRow {
            index: count(i + 1),
            start_ms: ms(&cue.start),
            end_ms: ms(&cue.end),
            start: cue.start,
            text: cue.text,
        })
        .collect()
}

/// The cues `rules` would change or leave out, as [`hi::remove_counted`] does them.
pub fn hi_preview(content: &str, rules: &HiRules) -> HiPreview {
    let cues = srt::parse(content);
    let total = count(cues.len());
    let changes = cues
        .into_iter()
        .enumerate()
        .filter_map(|(i, cue)| {
            let (after, dropped) = hi::cue_outcome(&cue.text, rules);
            (dropped.is_some() || after != cue.text).then(|| HiChange {
                index: count(i + 1),
                start_ms: ms(&cue.start),
                start: cue.start,
                before: cue.text,
                after,
                dropped,
            })
        })
        .collect();
    HiPreview { total, changes }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRT: &str = "1\n00:00:01,000 --> 00:00:02,000\n[door creaks] Hello.\n\n\
                       2\n00:01:02,500 --> 00:01:04,000\nPlain line\n\n\
                       3\n00:02:00,000 --> 00:02:01,000\n(sighs)\n\n\
                       4\n00:03:00,000 --> 00:03:01,000\n♪ [music] ♪\n";

    #[test]
    fn the_rows_have_their_number_start_and_end() {
        let rows = cue_rows(SRT);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[1].index, 2);
        assert_eq!(rows[1].start, "00:01:02,500");
        assert_eq!(rows[1].start_ms, 62_500);
        assert_eq!(rows[1].end_ms, 64_000);
        assert_eq!(rows[1].text, "Plain line");
    }

    #[test]
    fn the_preview_matches_the_removal() {
        let rules = HiRules::default();
        let preview = hi_preview(SRT, &rules);
        let removed = hi::remove_counted(SRT, &rules);
        assert_eq!(preview.total, 4);
        assert_eq!(usize::try_from(preview.total).unwrap(), removed.cues_before);
        assert_eq!(preview.changes.len(), removed.changed);
        let dropped = preview
            .changes
            .iter()
            .filter(|c| c.dropped.is_some())
            .count();
        assert_eq!(dropped, removed.cues_before - removed.cues_after);
        assert_eq!(preview.changes[0].before, "[door creaks] Hello.");
        assert_eq!(preview.changes[0].after, "Hello.");
        assert_eq!(preview.changes[0].dropped, None);
        assert!(
            preview.changes.iter().all(|c| c.index != 2),
            "unchanged cues are left out"
        );
    }
}
