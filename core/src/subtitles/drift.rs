//! Whether a sync moved the cues plausibly (D68, ported from the old app's `analyzeSrtTimingDrift`
//! and `evaluateSyncedSubtitle`): one even shift is plausible; cues moved by very different
//! amounts, or many cues lost, mean the engine went wrong, and the subtitle stays as it was.
//!
//! Unlike the old app, the cues compared are those the engine got (empty cues already removed), so
//! removing them does not shift the pairs.
//!
//! A subtitle made for another frame rate (24 instead of 23.976 fps, say) is stretched by the
//! engines ("guess FPS"): every cue moves by the same factor, so the shift grows evenly along the
//! film. When the shifts lie on such a line, the check measures them against it instead of against
//! one fixed shift (D102).

use super::srt::Cue;

/// Fewer cue pairs than this say too little to judge.
const MIN_PAIRS: usize = 5;
/// Largest spread of the sampled shifts that still counts as one shift.
const MAX_SPREAD_MS: i64 = 3000;
/// Largest distance of any shift from the median.
const MAX_DEVIATION_MS: i64 = 1500;
/// More cues lost than this share is no plausible sync.
const MAX_LOST: f64 = 0.05;
/// Where the shifts are sampled for the spread.
const SAMPLES: [f64; 7] = [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0];
/// The frame rates the engines convert between (ffsubsync's ratios; alass guesses among them too).
const FRAME_RATES: [f64; 3] = [23.976, 24.0, 25.0];
/// How close the stretch has to be to a ratio of two frame rates: the nearest two ratios
/// (25/24 and 25/23.976) are 0.001 apart.
const RATIO_TOLERANCE: f64 = 0.0002;

/// How the cues moved.
#[derive(Debug, Clone, PartialEq)]
pub struct Drift {
    pub pairs: usize,
    pub median_ms: i64,
    /// `None` when too many cues were lost to compare.
    pub spread_ms: Option<i64>,
    pub max_deviation_ms: Option<i64>,
    pub uniform: bool,
    /// The cues were stretched from one frame rate to another: (the subtitle's, the video's).
    pub frame_rate: Option<(f64, f64)>,
}

/// What a sync's result means.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    /// Take the result.
    pub applied: bool,
    /// How far the first cue moved (after − before), in ms.
    pub offset_ms: Option<i64>,
    /// Set when the result is refused: the spread of the shifts, if known.
    pub spread_ms: Option<i64>,
    /// The cues were stretched from one frame rate to another: (the subtitle's, the video's).
    pub frame_rate: Option<(f64, f64)>,
}

/// The time of an SRT line in ms; `None` when it cannot be read (D220). Read as mkvmerge does:
/// `HH:MM:SS,mmm`, also with `.`, with one digit ("0:00:05,000"), more hours, or another number of
/// decimals (",5" is half a second, none is 0).
pub fn timestamp_ms(ts: &str) -> Option<i64> {
    let number = |digits: &str, most: usize| -> Option<i64> {
        let fits = (1..=most).contains(&digits.len());
        (fits && digits.bytes().all(|b| b.is_ascii_digit()))
            .then(|| digits.parse().ok())
            .flatten()
    };
    let (clock, decimals) = match ts.trim().split_once([',', '.']) {
        Some((clock, decimals)) => (clock, Some(decimals)),
        None => (ts.trim(), None),
    };
    let parts: Vec<&str> = clock.split(':').collect();
    let [h, m, s] = parts.as_slice() else {
        return None;
    };
    let ms = match decimals {
        None => 0,
        Some(digits) => {
            number(digits, 9)?;
            digits
                .bytes()
                .chain(std::iter::repeat(b'0'))
                .take(3)
                .fold(0, |ms, digit| ms * 10 + i64::from(digit - b'0'))
        }
    };
    Some(((number(h, 4)? * 60 + number(m, 2)?) * 60 + number(s, 2)?) * 1000 + ms)
}

fn median(values: &[i64]) -> i64 {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let mid = sorted.len() / 2;
    if sorted.is_empty() {
        0
    } else if sorted.len().is_multiple_of(2) {
        (sorted[mid - 1] + sorted[mid]) / 2
    } else {
        sorted[mid]
    }
}

/// How the cues of `before` moved in `after`, pairing them by position; `None` with too few cues.
/// A pair with a time that cannot be read says nothing and is left out.
pub fn timing_drift(before: &[Cue], after: &[Cue]) -> Option<Drift> {
    if before.len() < MIN_PAIRS || after.len() < MIN_PAIRS {
        return None;
    }
    let (times, shifts): (Vec<i64>, Vec<i64>) = before
        .iter()
        .zip(after)
        .filter_map(|(b, a)| {
            let time = timestamp_ms(&b.start)?;
            Some((time, timestamp_ms(&a.start)? - time))
        })
        .unzip();
    let pairs = times.len();
    if (after.len() as f64) < before.len() as f64 * (1.0 - MAX_LOST) {
        return Some(Drift {
            pairs,
            median_ms: 0,
            spread_ms: None,
            max_deviation_ms: None,
            uniform: false,
            frame_rate: None,
        });
    }
    if pairs < MIN_PAIRS {
        return None;
    }
    // Stretched for another frame rate: what is left beyond the stretch must be one even shift.
    let frame_rate = frame_rate(&times, &shifts);
    let deltas: Vec<i64> = match frame_rate {
        Some((from, to)) => {
            let stretch = from / to - 1.0;
            times
                .iter()
                .zip(&shifts)
                .map(|(t, d)| d - (*t as f64 * stretch).round() as i64)
                .collect()
        }
        None => shifts,
    };
    let median_ms = median(&deltas);
    let sampled: Vec<i64> = SAMPLES
        .iter()
        .map(|p| deltas[(p * (pairs - 1) as f64).round() as usize])
        .collect();
    let spread =
        sampled.iter().max().copied().unwrap_or(0) - sampled.iter().min().copied().unwrap_or(0);
    let deviation = deltas
        .iter()
        .map(|d| (d - median_ms).abs())
        .max()
        .unwrap_or(0);
    Some(Drift {
        pairs,
        median_ms,
        spread_ms: Some(spread),
        max_deviation_ms: Some(deviation),
        uniform: spread <= MAX_SPREAD_MS && deviation <= MAX_DEVIATION_MS,
        frame_rate,
    })
}

/// The frame rates (the subtitle's, the video's) whose ratio the shifts grow by along the film,
/// if they grow by one: the slope of the line through the shifts (least squares) is compared with
/// each ratio of two of [`FRAME_RATES`].
fn frame_rate(times: &[i64], shifts: &[i64]) -> Option<(f64, f64)> {
    let n = times.len() as f64;
    let mean_t = times.iter().sum::<i64>() as f64 / n;
    let mean_d = shifts.iter().sum::<i64>() as f64 / n;
    let (mut covariance, mut variance) = (0.0, 0.0);
    for (t, d) in times.iter().zip(shifts) {
        let t = *t as f64 - mean_t;
        covariance += t * (*d as f64 - mean_d);
        variance += t * t;
    }
    if variance <= 0.0 {
        return None;
    }
    frame_rates_for(1.0 + covariance / variance)
}

/// The frame rates (the subtitle's, the video's) whose ratio is `ratio`, the factor every cue's
/// time is stretched by, within [`RATIO_TOLERANCE`]; `None` for no ratio of two of
/// [`FRAME_RATES`]. The check (D102) and a stretch by hand (D104) name it the same way.
pub fn frame_rates_for(ratio: f64) -> Option<(f64, f64)> {
    FRAME_RATES
        .iter()
        .flat_map(|from| FRAME_RATES.iter().map(move |to| (*from, *to)))
        .filter(|(from, to)| from != to)
        .find(|(from, to)| (from / to - ratio).abs() <= RATIO_TOLERANCE)
}

/// Whether to take a sync's result: always without the check, else unless the shift is uneven.
pub fn evaluate(before: &[Cue], after: &[Cue], reject_implausible: bool) -> Verdict {
    let offset_ms = match (before.first(), after.first()) {
        (Some(b), Some(a)) => timestamp_ms(&a.start)
            .zip(timestamp_ms(&b.start))
            .map(|(after, before)| after - before),
        _ => None,
    };
    let drift = timing_drift(before, after);
    let frame_rate = drift.as_ref().and_then(|d| d.frame_rate);
    if !reject_implausible {
        return Verdict {
            applied: true,
            offset_ms,
            spread_ms: None,
            frame_rate,
        };
    }
    match drift {
        None => Verdict {
            applied: true,
            offset_ms,
            spread_ms: None,
            frame_rate,
        },
        Some(drift) if !drift.uniform => Verdict {
            applied: false,
            offset_ms,
            spread_ms: drift.spread_ms,
            frame_rate,
        },
        Some(drift) => Verdict {
            applied: true,
            offset_ms: offset_ms.or(Some(drift.median_ms)),
            spread_ms: drift.spread_ms,
            frame_rate,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(ms: i64) -> String {
        format!(
            "{:02}:{:02}:{:02},{:03}",
            ms / 3_600_000,
            ms % 3_600_000 / 60_000,
            ms % 60_000 / 1000,
            ms % 1000
        )
    }

    /// Cues at the given starts (ms), as the old app's `buildTestSrtFromStartMs`.
    fn cues(starts: &[i64]) -> Vec<Cue> {
        starts
            .iter()
            .enumerate()
            .map(|(i, s)| Cue {
                start: ts(*s),
                end: ts(s + 2000),
                text: format!("Cue {}", i + 1),
            })
            .collect()
    }

    fn starts(n: usize) -> Vec<i64> {
        (0..n as i64).map(|i| 10_000 + i * 5000).collect()
    }

    #[test]
    fn timestamps_read_as_ms() {
        assert_eq!(timestamp_ms("01:02:03,456"), Some(3_723_456));
        assert_eq!(timestamp_ms("00:00:01.500"), Some(1500));
        assert_eq!(timestamp_ms("00:00:00,000"), Some(0));
        // As mkvmerge reads them (tried with v82).
        assert_eq!(timestamp_ms("0:00:05,000"), Some(5000));
        assert_eq!(timestamp_ms("1:2:13,000"), Some(3_733_000));
        assert_eq!(timestamp_ms("100:00:01,000"), Some(360_001_000));
        assert_eq!(timestamp_ms("00:00:07,5"), Some(7500));
        assert_eq!(timestamp_ms("00:00:08,05"), Some(8050));
        assert_eq!(timestamp_ms("00:00:10.1239"), Some(10_123));
        assert_eq!(timestamp_ms("00:00:11"), Some(11_000));
    }

    #[test]
    fn a_time_that_cannot_be_read_is_none() {
        for ts in [
            "garbage",
            "",
            "00:05,000",
            "00:00:05,",
            "00:00:05,00x",
            "-00:00:05,000",
            "00:+1:05,000",
            "00::05,000",
            "1:00:00:05,000",
        ] {
            assert_eq!(timestamp_ms(ts), None, "{ts}");
        }
    }

    /// One unreadable time among even shifts counted as 0 and made the sync look uneven.
    #[test]
    fn an_unreadable_time_does_not_count_as_a_shift() {
        let mut before = cues(&starts(40));
        let moved: Vec<i64> = starts(40).iter().map(|s| s + 1500).collect();
        // One of the cues the spread is measured at: the last.
        before[39].start = "??:??".to_owned();
        let verdict = evaluate(&before, &cues(&moved), true);
        assert!(verdict.applied, "{verdict:?}");
        assert_eq!(verdict.offset_ms, Some(1500));
    }

    #[test]
    fn an_even_shift_is_plausible() {
        let before = cues(&starts(20));
        let after = cues(&starts(20).iter().map(|s| s + 2000).collect::<Vec<_>>());
        let drift = timing_drift(&before, &after).unwrap();
        assert!(drift.uniform);
        assert_eq!(drift.median_ms, 2000);
        let verdict = evaluate(&before, &after, true);
        assert!(verdict.applied);
        assert_eq!(verdict.offset_ms, Some(2000));
    }

    #[test]
    fn an_uneven_shift_is_refused_unless_the_check_is_off() {
        let before = cues(&starts(20));
        // The second half moved 10 s further than the first.
        let after = cues(
            &starts(20)
                .iter()
                .enumerate()
                .map(|(i, s)| if i < 10 { s + 1000 } else { s + 11_000 })
                .collect::<Vec<_>>(),
        );
        let verdict = evaluate(&before, &after, true);
        assert!(!verdict.applied);
        assert!(verdict.spread_ms.is_some_and(|s| s > MAX_SPREAD_MS));
        assert!(evaluate(&before, &after, false).applied);
    }

    /// Starts as in the film of the observation (D102): 1137 cues from 0:48 to 1:36:48.
    fn film_starts() -> Vec<i64> {
        (0..1137_i64).map(|i| 48_796 + i * 5_064).collect()
    }

    /// `starts` stretched by `ratio` and moved by `offset_ms`, as an engine stretches them.
    fn stretched(starts: &[i64], ratio: f64, offset_ms: i64) -> Vec<i64> {
        starts
            .iter()
            .map(|s| (*s as f64 * ratio).round() as i64 + offset_ms)
            .collect()
    }

    #[test]
    fn a_subtitle_stretched_for_another_frame_rate_is_plausible() {
        // ffsubsync on the film: offset 3.02 s, frame rate scale 1.001 (24 / 23.976); the shift
        // grows from 3.07 s to 8.83 s, far beyond one even shift.
        let starts = film_starts();
        let before = cues(&starts);
        let after = cues(&stretched(&starts, 24.0 / 23.976, 3020));
        let drift = timing_drift(&before, &after).unwrap();
        assert_eq!(drift.frame_rate, Some((24.0, 23.976)));
        assert!(drift.uniform, "{drift:?}");
        let verdict = evaluate(&before, &after, true);
        assert!(verdict.applied, "{verdict:?}");
        assert_eq!(verdict.frame_rate, Some((24.0, 23.976)));
        // The other way and between 25 and 24 fps as well.
        let slower = cues(&stretched(&starts, 23.976 / 25.0, -1500));
        assert_eq!(
            evaluate(&before, &slower, true).frame_rate,
            Some((23.976, 25.0))
        );
        assert!(evaluate(&before, &slower, true).applied);
        // An even shift is no stretch.
        let even = cues(&starts.iter().map(|s| s + 2000).collect::<Vec<_>>());
        assert_eq!(evaluate(&before, &even, true).frame_rate, None);
    }

    #[test]
    fn a_stretch_by_no_ratio_of_frame_rates_is_refused() {
        let starts = film_starts();
        let before = cues(&starts);
        let after = cues(&stretched(&starts, 1.02, 3000));
        let verdict = evaluate(&before, &after, true);
        assert!(!verdict.applied, "{verdict:?}");
        assert_eq!(verdict.frame_rate, None);
    }

    #[test]
    fn a_jump_under_a_frame_rate_stretch_is_still_refused() {
        // Stretched from 24 to 23.976 fps, and the second half moved 5 s further: a wrong split.
        let starts = film_starts();
        let before = cues(&starts);
        let mut moved = stretched(&starts, 24.0 / 23.976, 3000);
        for start in moved.iter_mut().skip(starts.len() / 2) {
            *start += 5000;
        }
        let verdict = evaluate(&before, &cues(&moved), true);
        assert!(!verdict.applied, "{verdict:?}");
    }

    #[test]
    fn many_lost_cues_are_refused_and_few_cues_say_nothing() {
        let before = cues(&starts(40));
        let after = cues(&starts(30));
        assert!(!evaluate(&before, &after, true).applied);
        let few = cues(&starts(4));
        assert_eq!(timing_drift(&few, &few), None);
        assert!(evaluate(&few, &cues(&[0, 99_000, 1, 2]), true).applied);
    }
}
