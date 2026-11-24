//! Whether a sync moved the cues plausibly (D68, ported from the old app's `analyzeSrtTimingDrift`
//! and `evaluateSyncedSubtitle`): one even shift is plausible; cues moved by very different
//! amounts, or many cues lost, mean the engine went wrong, and the subtitle stays as it was.
//!
//! Unlike the old app, the cues compared are those the engine got (empty cues already removed), so
//! removing them does not shift the pairs.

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

/// How the cues moved.
#[derive(Debug, Clone, PartialEq)]
pub struct Drift {
    pub pairs: usize,
    pub median_ms: i64,
    /// `None` when too many cues were lost to compare.
    pub spread_ms: Option<i64>,
    pub max_deviation_ms: Option<i64>,
    pub uniform: bool,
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
}

/// `HH:MM:SS,mmm` (or `.`) in ms; 0 when unreadable, as in the old app.
pub fn timestamp_ms(ts: &str) -> i64 {
    let ts = ts.trim();
    let parts: Vec<&str> = ts.split([':', ',', '.']).collect();
    match parts.as_slice() {
        [h, m, s, ms] if h.len() == 2 && m.len() == 2 && s.len() == 2 && ms.len() == 3 => {
            let n = |p: &str| p.parse::<i64>().ok();
            match (n(h), n(m), n(s), n(ms)) {
                (Some(h), Some(m), Some(s), Some(ms)) => ((h * 60 + m) * 60 + s) * 1000 + ms,
                _ => 0,
            }
        }
        _ => 0,
    }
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
pub fn timing_drift(before: &[Cue], after: &[Cue]) -> Option<Drift> {
    if before.len() < MIN_PAIRS || after.len() < MIN_PAIRS {
        return None;
    }
    let pairs = before.len().min(after.len());
    if (after.len() as f64) < before.len() as f64 * (1.0 - MAX_LOST) {
        return Some(Drift {
            pairs,
            median_ms: 0,
            spread_ms: None,
            max_deviation_ms: None,
            uniform: false,
        });
    }
    let deltas: Vec<i64> = before
        .iter()
        .zip(after)
        .map(|(b, a)| timestamp_ms(&a.start) - timestamp_ms(&b.start))
        .collect();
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
    })
}

/// Whether to take a sync's result: always without the check, else unless the shift is uneven.
pub fn evaluate(before: &[Cue], after: &[Cue], reject_implausible: bool) -> Verdict {
    let offset_ms = match (before.first(), after.first()) {
        (Some(b), Some(a)) => Some(timestamp_ms(&a.start) - timestamp_ms(&b.start)),
        _ => None,
    };
    if !reject_implausible {
        return Verdict {
            applied: true,
            offset_ms,
            spread_ms: None,
        };
    }
    match timing_drift(before, after) {
        None => Verdict {
            applied: true,
            offset_ms,
            spread_ms: None,
        },
        Some(drift) if !drift.uniform => Verdict {
            applied: false,
            offset_ms,
            spread_ms: drift.spread_ms,
        },
        Some(drift) => Verdict {
            applied: true,
            offset_ms: offset_ms.or(Some(drift.median_ms)),
            spread_ms: drift.spread_ms,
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
        assert_eq!(timestamp_ms("01:02:03,456"), 3_723_456);
        assert_eq!(timestamp_ms("00:00:01.500"), 1500);
        assert_eq!(timestamp_ms("garbage"), 0);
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
