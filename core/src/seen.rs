//! Track values seen in analysed files (D46): channel counts of audio tracks and codecs, per file
//! path. The settings list the ones the rules have no name for, with the number of files they were
//! in; a value seen for the first time can be told to the user. Kept when a file leaves the list,
//! until the user forgets them.

use std::collections::BTreeSet;

use rusqlite::{Connection, Transaction, params};
use serde::Serialize;
use specta::Type;

use crate::db::TableMigrations;
use crate::mkvmerge::{Track, TrackKind};

pub const MIGRATIONS: TableMigrations = TableMigrations {
    table: "seen_track_values",
    steps: &["CREATE TABLE seen_track_values (
        kind TEXT NOT NULL,
        track_kind TEXT NOT NULL,
        value TEXT NOT NULL,
        path TEXT NOT NULL,
        PRIMARY KEY (kind, track_kind, value, path)
    );"],
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SeenKind {
    /// The channel count of an audio track, as text ("6").
    Channels,
    /// The track's format: mkvmerge's codec name, with Atmos or DTS:X from ffprobe (D178).
    Codec,
}

/// One value and the number of files it was seen in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SeenValue {
    pub kind: SeenKind,
    pub track_kind: TrackKind,
    pub value: String,
    pub files: u32,
}

type Key = (SeenKind, &'static str, String);

fn kind_text(kind: SeenKind) -> &'static str {
    match kind {
        SeenKind::Channels => "channels",
        SeenKind::Codec => "codec",
    }
}

fn track_kind_text(kind: TrackKind) -> &'static str {
    match kind {
        TrackKind::Video => "video",
        TrackKind::Audio => "audio",
        TrackKind::Subtitles => "subtitles",
        TrackKind::Other => "other",
    }
}

fn track_kind_of(text: &str) -> TrackKind {
    match text {
        "video" => TrackKind::Video,
        "audio" => TrackKind::Audio,
        "subtitles" => TrackKind::Subtitles,
        _ => TrackKind::Other,
    }
}

/// The values of a file's own tracks: every codec, and the channel count of audio tracks.
fn keys_of(tracks: &[Track]) -> BTreeSet<Key> {
    let mut keys = BTreeSet::new();
    for track in tracks
        .iter()
        .filter(|t| t.is_own() && t.kind != TrackKind::Other)
    {
        let kind = track_kind_text(track.kind);
        keys.insert((SeenKind::Codec, kind, track.format()));
        if let (TrackKind::Audio, Some(channels)) = (track.kind, track.channels) {
            keys.insert((SeenKind::Channels, kind, channels.to_string()));
        }
    }
    keys
}

fn insert(tx: &Transaction<'_>, path: &str, keys: &BTreeSet<Key>) -> rusqlite::Result<()> {
    for (kind, track_kind, value) in keys {
        tx.execute(
            "INSERT OR IGNORE INTO seen_track_values (kind, track_kind, value, path)
             VALUES (?1, ?2, ?3, ?4)",
            params![kind_text(*kind), track_kind, value, path],
        )?;
    }
    Ok(())
}

/// Records what an analysis of `path` found, in place of what it had before (the file may have
/// changed). Returns the values no file had shown before, each with `files` 1.
pub fn record(
    tx: &Transaction<'_>,
    path: &str,
    tracks: &[Track],
) -> rusqlite::Result<Vec<SeenValue>> {
    let keys = keys_of(tracks);
    let mut new = Vec::new();
    for (kind, track_kind, value) in &keys {
        // Asked before this file's old values go, so a new analysis of the same file is no news.
        let known: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM seen_track_values
             WHERE kind = ?1 AND track_kind = ?2 AND value = ?3)",
            params![kind_text(*kind), track_kind, value],
            |row| row.get(0),
        )?;
        if !known {
            new.push(SeenValue {
                kind: *kind,
                track_kind: track_kind_of(track_kind),
                value: value.clone(),
                files: 1,
            });
        }
    }
    tx.execute("DELETE FROM seen_track_values WHERE path = ?1", [path])?;
    insert(tx, path, &keys)?;
    Ok(new)
}

/// Adds the values of a file analysed before this table existed, without news.
pub fn record_known(tx: &Transaction<'_>, path: &str, tracks: &[Track]) -> rusqlite::Result<()> {
    insert(tx, path, &keys_of(tracks))
}

/// Every value seen, with the number of files: channels by count, then codecs by name.
pub fn list(connection: &Connection) -> rusqlite::Result<Vec<SeenValue>> {
    let mut statement = connection.prepare(
        "SELECT kind, track_kind, value, COUNT(DISTINCT path) FROM seen_track_values
         GROUP BY kind, track_kind, value",
    )?;
    let mut values = statement
        .query_map([], |row| {
            let kind: String = row.get(0)?;
            let track_kind: String = row.get(1)?;
            Ok(SeenValue {
                kind: if kind == "channels" {
                    SeenKind::Channels
                } else {
                    SeenKind::Codec
                },
                track_kind: track_kind_of(&track_kind),
                value: row.get(2)?,
                files: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    values.sort_by(|a, b| {
        let number = |v: &SeenValue| v.value.parse::<u32>().unwrap_or(u32::MAX);
        a.kind
            .cmp(&b.kind)
            .then_with(|| number(a).cmp(&number(b)))
            .then_with(|| a.value.to_lowercase().cmp(&b.value.to_lowercase()))
    });
    Ok(values)
}

/// Forgets every value seen.
pub fn forget(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    tx.execute("DELETE FROM seen_track_values", []).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mkvmerge::TrackFlags;

    fn track(kind: TrackKind, codec: &str, channels: Option<u32>) -> Track {
        Track {
            id: 0,
            kind,
            codec: codec.to_owned(),
            language: None,
            language_ietf: None,
            name: None,
            channels,
            flags: TrackFlags {
                default: false,
                forced: false,
                enabled: true,
                hearing_impaired: false,
                visual_impaired: false,
                commentary: false,
                original: false,
            },
            cues: None,
            cues_estimated: false,
            frame_duration_ns: None,
            audio_profile: None,
            number: None,
            external: None,
        }
    }

    fn db() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(MIGRATIONS.steps[0]).unwrap();
        connection
    }

    fn values(connection: &Connection) -> Vec<(SeenKind, String, u32)> {
        list(connection)
            .unwrap()
            .into_iter()
            .map(|v| (v.kind, v.value, v.files))
            .collect()
    }

    #[test]
    fn values_are_counted_per_file_and_only_new_ones_are_news() {
        let mut connection = db();
        let film = [
            track(TrackKind::Video, "AVC/H.264/MPEG-4p10", None),
            track(TrackKind::Audio, "AC-3", Some(6)),
            track(TrackKind::Audio, "AC-3", Some(2)),
            track(TrackKind::Subtitles, "HDMV PGS", None),
        ];
        let tx = connection.transaction().unwrap();
        let news = record(&tx, "/a.mkv", &film).unwrap();
        assert_eq!(news.len(), 5, "{news:?}");
        // The same file again (a new analysis) and another file with the same values: no news.
        assert!(record(&tx, "/a.mkv", &film).unwrap().is_empty());
        assert!(record(&tx, "/b.mkv", &film[..2]).unwrap().is_empty());
        let news = record(&tx, "/c.mkv", &[track(TrackKind::Audio, "AC-3", Some(14))]).unwrap();
        assert_eq!(
            news.iter()
                .map(|v| (v.kind, v.value.as_str()))
                .collect::<Vec<_>>(),
            [(SeenKind::Channels, "14")]
        );
        tx.commit().unwrap();
        assert_eq!(
            values(&connection),
            [
                (SeenKind::Channels, "2".to_owned(), 1),
                (SeenKind::Channels, "6".to_owned(), 2),
                (SeenKind::Channels, "14".to_owned(), 1),
                (SeenKind::Codec, "AC-3".to_owned(), 3),
                (SeenKind::Codec, "AVC/H.264/MPEG-4p10".to_owned(), 2),
                (SeenKind::Codec, "HDMV PGS".to_owned(), 1),
            ]
        );
    }

    #[test]
    fn a_new_analysis_replaces_what_the_file_showed_and_forget_empties_the_list() {
        let mut connection = db();
        let tx = connection.transaction().unwrap();
        record(&tx, "/a.mkv", &[track(TrackKind::Audio, "DTS", Some(6))]).unwrap();
        record(&tx, "/a.mkv", &[track(TrackKind::Audio, "AC-3", Some(6))]).unwrap();
        record_known(&tx, "/b.mkv", &[track(TrackKind::Audio, "AC-3", Some(6))]).unwrap();
        tx.commit().unwrap();
        assert_eq!(
            values(&connection),
            [
                (SeenKind::Channels, "6".to_owned(), 2),
                (SeenKind::Codec, "AC-3".to_owned(), 2),
            ]
        );
        let tx = connection.transaction().unwrap();
        forget(&tx).unwrap();
        tx.commit().unwrap();
        assert!(values(&connection).is_empty());
    }
}
