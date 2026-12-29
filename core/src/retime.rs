//! Moving the cues of an added SRT subtitle by hand (D104), where the sync engines fail: every
//! cue by the same time ("Shift"), or so that two cues land where they are spoken ("Visual sync",
//! two points). Both are one line, `new = factor × old + offset`, applied to each start and end.
//! The copy is written in one step, so "Restore original" (D103) can always undo it; a preview for
//! mpv goes to its own file and leaves the copy alone.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::file_cache;
use crate::subtitles::{drift, srt};
use crate::sync;

/// A stretch outside this factor is no plausible sync: the points are wrong.
const FACTOR_LIMITS: std::ops::RangeInclusive<f64> = 0.5..=2.0;

/// One cue put where it is spoken: its start in the subtitle and in the film, in ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Point {
    pub from: u32,
    pub to: u32,
}

/// How the cues move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Retime {
    /// Every cue `ms` later (negative: earlier).
    Shift { ms: i32 },
    /// Two cues put where they are spoken; the rest follows the line through them.
    Points { a: Point, b: Point },
}

impl Retime {
    /// The line `new = factor × old + offset` (ms), or why the points make none.
    pub fn line(self) -> Result<(f64, f64), AppError> {
        match self {
            Retime::Shift { ms } => Ok((1.0, f64::from(ms))),
            Retime::Points { a, b } => {
                if b.from <= a.from || b.to <= a.to {
                    return Err(AppError::InvalidInput(
                        "Scene B has to come after scene A, in the subtitle and in the film."
                            .to_owned(),
                    ));
                }
                let factor =
                    (f64::from(b.to) - f64::from(a.to)) / (f64::from(b.from) - f64::from(a.from));
                if !FACTOR_LIMITS.contains(&factor) {
                    return Err(AppError::InvalidInput(format!(
                        "The two scenes would stretch the subtitle by ×{factor:.3}; check them."
                    )));
                }
                Ok((factor, f64::from(a.to) - factor * f64::from(a.from)))
            }
        }
    }

    /// The frame rates (the subtitle's, the video's) the stretch matches, if any (D102).
    pub fn frame_rates(self) -> Option<(f64, f64)> {
        let (factor, _) = self.line().ok()?;
        drift::frame_rates_for(factor)
    }
}

/// What a move does, for the window to say before it is applied (D105): the stretch and the frame
/// rates it matches.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RetimeCheck {
    /// 1 for an even shift.
    pub factor: f64,
    /// (the subtitle's, the video's), when the stretch is a ratio of two (D102).
    pub frame_rates: Option<(f64, f64)>,
}

/// The stretch of `retime` and its frame rates, or why the points make no line.
pub fn check(retime: Retime) -> Result<RetimeCheck, AppError> {
    let (factor, _) = retime.line()?;
    Ok(RetimeCheck {
        factor,
        frame_rates: drift::frame_rates_for(factor),
    })
}

/// `ms` as an SRT time, "HH:MM:SS,mmm".
pub fn timestamp(ms: u64) -> String {
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3_600_000,
        ms % 3_600_000 / 60_000,
        ms % 60_000 / 1000,
        ms % 1000
    )
}

/// The cues moved by `retime`: no time below 0, no cue ending before it starts; text and order as
/// they were. A time that cannot be read refuses the whole subtitle (D220): its line would land at
/// the start of the film.
pub fn apply(cues: &[srt::Cue], retime: Retime) -> Result<Vec<srt::Cue>, AppError> {
    let (factor, offset) = retime.line()?;
    let map = |ts: &str, line: usize| -> Result<u64, AppError> {
        let time = drift::timestamp_ms(ts).ok_or_else(|| {
            AppError::InvalidInput(format!(
                "Line {line} of the subtitle has a time Muxo cannot read (“{ts}”). Nothing was changed. Correct the time in the file and add the subtitle again."
            ))
        })?;
        let moved = factor * time as f64 + offset;
        Ok(if moved <= 0.0 {
            0
        } else {
            moved.round() as u64
        })
    };
    cues.iter()
        .enumerate()
        .map(|(index, cue)| {
            let start = map(&cue.start, index + 1)?;
            let end = map(&cue.end, index + 1)?.max(start);
            Ok(srt::Cue {
                start: timestamp(start),
                end: timestamp(end),
                text: cue.text.clone(),
            })
        })
        .collect()
}

/// The cues of the SRT `copy` (in `charset`, D34) moved by `retime`, as UTF-8 SRT.
fn moved_text(
    copy: &Path,
    charset: Option<&str>,
    retime: Retime,
) -> Result<(String, usize), AppError> {
    let bytes = fs::read(copy).map_err(|e| AppError::Io(format!("{}: {e}.", copy.display())))?;
    let cues = srt::parse(&sync::decode(&bytes, charset));
    if cues.is_empty() {
        return Err(AppError::InvalidInput(
            "The subtitle has no cues to move.".to_owned(),
        ));
    }
    let moved = apply(&cues, retime)?;
    Ok((srt::serialize(&moved), moved.len()))
}

/// Writes `text` to `target` in one step: a failure leaves the old file, never half a new one.
fn write_whole(target: &Path, text: &str) -> Result<(), AppError> {
    let io = |path: &Path, e: std::io::Error| AppError::Io(format!("{}: {e}.", path.display()));
    let mut part = target.as_os_str().to_owned();
    part.push(".muxo-part");
    let part = std::path::PathBuf::from(part);
    fs::write(&part, text).map_err(|e| io(&part, e))?;
    fs::rename(&part, target).map_err(|e| {
        let _ = fs::remove_file(&part);
        io(target, e)
    })
}

/// Moves the cues of Muxo's copy `copy` by `retime` and writes it back as UTF-8 (D104). Returns
/// how many cues it has; the library then marks it changed (`external_synced`), so "Restore
/// original" undoes it (D103).
pub fn retime_copy(copy: &Path, charset: Option<&str>, retime: Retime) -> Result<usize, AppError> {
    let (text, cues) = moved_text(copy, charset, retime)?;
    write_whole(copy, &text)?;
    Ok(cues)
}

/// Where the preview of track `track` of `video` goes in the folder `dir` (D104): one file per
/// track, so mpv reads it again after a change (`preview::reload_subtitle`).
pub fn preview_path(dir: &Path, video: &Path, track: u32) -> Result<std::path::PathBuf, AppError> {
    Ok(dir.join(format!("{}.srt", file_cache::key(video, track)?)))
}

/// Writes the copy moved by `retime` to `preview` for mpv to show (D104); the copy stays as it is.
pub fn write_preview(
    copy: &Path,
    charset: Option<&str>,
    retime: Retime,
    preview: &Path,
) -> Result<(), AppError> {
    let (text, _) = moved_text(copy, charset, retime)?;
    if let Some(dir) = preview.parent() {
        fs::create_dir_all(dir).map_err(|e| AppError::Io(format!("{}: {e}.", dir.display())))?;
    }
    write_whole(preview, &text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(start: &str, end: &str) -> srt::Cue {
        srt::Cue {
            start: start.to_owned(),
            end: end.to_owned(),
            text: "Hello".to_owned(),
        }
    }

    fn times(cues: &[srt::Cue]) -> Vec<(&str, &str)> {
        cues.iter()
            .map(|c| (c.start.as_str(), c.end.as_str()))
            .collect()
    }

    #[test]
    fn a_shift_moves_every_cue_and_stops_at_zero() {
        let cues = [
            cue("00:00:01,000", "00:00:02,500"),
            cue("01:59:58,040", "01:59:59,000"),
        ];
        let later = apply(&cues, Retime::Shift { ms: 1500 }).unwrap_or_default();
        assert_eq!(
            times(&later),
            [
                ("00:00:02,500", "00:00:04,000"),
                ("01:59:59,540", "02:00:00,500")
            ]
        );
        let earlier = apply(&cues, Retime::Shift { ms: -2000 }).unwrap_or_default();
        assert_eq!(times(&earlier)[0], ("00:00:00,000", "00:00:00,500"));
        assert_eq!(earlier[0].text, "Hello");
    }

    /// Times written in other ways were taken as 0, so their lines landed at the start (D220).
    #[test]
    fn times_written_in_other_ways_move_too() {
        let cues = [
            cue("0:00:05,000", "0:00:06,5"),
            cue("00:01:00", "00:01:02.25"),
        ];
        let moved = apply(&cues, Retime::Shift { ms: 1000 }).unwrap();
        assert_eq!(
            times(&moved),
            [
                ("00:00:06,000", "00:00:07,500"),
                ("00:01:01,000", "00:01:03,250")
            ]
        );
    }

    #[test]
    fn a_time_that_cannot_be_read_refuses_the_subtitle() {
        for broken in [
            cue("00:0O:05,000", "00:00:06,000"),
            cue("00:00:05,000", "??"),
        ] {
            let cues = [cue("00:00:01,000", "00:00:02,000"), broken];
            let refused = apply(&cues, Retime::Shift { ms: 1000 });
            assert!(
                matches!(&refused, Err(AppError::InvalidInput(m)) if m.starts_with("Line 2 of the subtitle")),
                "{refused:?}"
            );
        }
    }

    #[test]
    fn two_points_stretch_the_rest_along_their_line() {
        // A subtitle for 24 fps on a 23.976 fps film, 3 s late at the start (D102's film).
        let factor = 24.0 / 23.976;
        let at = |ms: f64| (factor * ms + 3000.0).round() as u32;
        let retime = Retime::Points {
            a: Point {
                from: 1_409_160,
                to: at(1_409_160.0),
            },
            b: Point {
                from: 5_180_520,
                to: at(5_180_520.0),
            },
        };
        assert_eq!(retime.frame_rates(), Some((24.0, 23.976)));
        let cues = [
            cue("00:23:29,160", "00:23:31,400"),
            cue("01:00:00,000", "01:00:02,000"),
        ];
        let moved = apply(&cues, retime).unwrap_or_default();
        let expected = |ms: f64| timestamp((factor * ms + 3000.0).round() as u64);
        assert_eq!(moved[0].start, expected(1_409_160.0));
        assert_eq!(moved[1].start, expected(3_600_000.0));
        assert_eq!(moved[1].end, expected(3_602_000.0));
        // An even shift is no stretch.
        let even = Retime::Points {
            a: Point {
                from: 10_000,
                to: 12_000,
            },
            b: Point {
                from: 50_000,
                to: 52_000,
            },
        };
        assert_eq!(even.line().ok(), Some((1.0, 2000.0)));
        assert_eq!(even.frame_rates(), None);
    }

    #[test]
    fn points_in_the_wrong_order_or_far_apart_make_no_line() {
        let wrong = Retime::Points {
            a: Point {
                from: 50_000,
                to: 52_000,
            },
            b: Point {
                from: 10_000,
                to: 12_000,
            },
        };
        assert!(matches!(wrong.line(), Err(AppError::InvalidInput(_))));
        let wild = Retime::Points {
            a: Point {
                from: 10_000,
                to: 10_000,
            },
            b: Point {
                from: 20_000,
                to: 60_000,
            },
        };
        assert!(matches!(apply(&[], wild), Err(AppError::InvalidInput(_))));
    }

    #[test]
    fn the_check_names_the_stretch_or_why_there_is_none() {
        let stretched = Retime::Points {
            a: Point { from: 0, to: 3000 },
            b: Point {
                from: 23_976_000,
                to: 24_003_000,
            },
        };
        let checked = check(stretched).ok();
        assert_eq!(checked.and_then(|c| c.frame_rates), Some((24.0, 23.976)));
        assert!(checked.is_some_and(|c| (c.factor - 24.0 / 23.976).abs() < 1e-6));
        assert_eq!(
            check(Retime::Shift { ms: 500 }).ok(),
            Some(RetimeCheck {
                factor: 1.0,
                frame_rates: None
            })
        );
        let backwards = Retime::Points {
            a: Point {
                from: 9000,
                to: 9000,
            },
            b: Point {
                from: 1000,
                to: 1000,
            },
        };
        assert!(matches!(check(backwards), Err(AppError::InvalidInput(_))));
    }

    #[test]
    fn times_are_written_as_srt_times() {
        assert_eq!(timestamp(0), "00:00:00,000");
        assert_eq!(timestamp(7_290_867), "02:01:30,867");
    }
}
