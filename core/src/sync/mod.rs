//! Syncs an added subtitle (D34) to an audio track of its file (D68, issue #11 part 3a, inventory
//! 7.6). The engines are descriptions ([`Engine`]): name, licence, the package that brings them
//! (D67), their options with type and default, what they can do, how they are called and how their
//! progress reads. Everything else is shared, so a new engine needs only its description: the
//! audio cut out as WAV, the copy read as UTF-8, empty cues left out, the engine writing to a
//! temporary file, the check whether the cues moved plausibly ([`drift`]), and only then Muxo's
//! copy replaced. The user's own file is never touched.
//!
//! `engines` holds the descriptions, `settings` what the user set, `audio` the audio cut out for
//! the engines, `text` the reading of the copy, `job` the job; the sync itself is here.

mod audio;
mod engines;
mod job;
mod settings;
mod text;

pub use audio::*;
pub use engines::*;
pub use job::*;
pub use settings::*;
pub use text::*;

use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::AppError;
use crate::platform;
use crate::subtitles::{drift, srt};
use crate::tools::ToolLocator;
use crate::whole_file;

pub const JOB_KIND: &str = "subtitle-sync";

/// The part of the bar for cutting out the audio; the engine fills it from there to 95 % (D123).
/// Cutting out reads the whole file, on a network drive often the slowest part.
const AUDIO_SHARE: f64 = 0.3;

/// What a sync did.
#[derive(Debug, Clone, PartialEq)]
pub struct SyncOutcome {
    /// The copy was replaced.
    pub applied: bool,
    /// How far the first cue moved, in ms.
    pub offset_ms: Option<i64>,
    /// When refused: the spread of the shifts.
    pub spread_ms: Option<i64>,
    /// The cues the synced subtitle has.
    pub cues: usize,
    /// The engine's own check found no good fit (autosubsync, LAPSE).
    pub engine_doubted: bool,
    /// The cues were stretched from one frame rate to another: (the subtitle's, the video's) (D102).
    pub frame_rate: Option<(f64, f64)>,
}

/// What a sync works on.
pub struct SyncInput<'a> {
    pub video: &'a Path,
    /// The audio track (mkvmerge's ID = ffmpeg's stream index, D19).
    pub audio_id: u32,
    /// Muxo's copy of the added subtitle and its character set.
    pub subtitle: &'a Path,
    pub charset: Option<&'a str>,
    /// Emptied before and removed after.
    pub work_dir: &'a Path,
    /// Where the cut-out audio is kept for the next sync of the same track (D101).
    pub audio_cache: &'a Path,
    /// How long it is kept (D122).
    pub keep_audio: AudioKeeping,
}

/// Syncs `input.subtitle` to the audio with `engine` and replaces the copy if the result is
/// plausible (or the check is off). Any failure or a cancel leaves the copy as it was.
pub fn sync(
    engine: &Engine,
    values: &OptionValues,
    input: &SyncInput<'_>,
    locator: &ToolLocator,
    reject_implausible: bool,
    cancel: Option<&AtomicBool>,
    progress: &dyn Fn(Option<f64>, &str),
) -> Result<SyncOutcome, AppError> {
    let _ = fs::remove_dir_all(input.work_dir);
    fs::create_dir_all(input.work_dir)
        .map_err(|e| AppError::Io(format!("{}: {e}.", input.work_dir.display())))?;
    let result = sync_in(
        engine,
        values,
        input,
        locator,
        reject_implausible,
        cancel,
        progress,
    );
    let _ = fs::remove_dir_all(input.work_dir);
    result
}

fn sync_in(
    engine: &Engine,
    values: &OptionValues,
    input: &SyncInput<'_>,
    locator: &ToolLocator,
    reject_implausible: bool,
    cancel: Option<&AtomicBool>,
    progress: &dyn Fn(Option<f64>, &str),
) -> Result<SyncOutcome, AppError> {
    let io = |path: &Path, e: std::io::Error| AppError::Io(format!("{}: {e}.", path.display()));
    if !input
        .subtitle
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("srt"))
    {
        return Err(AppError::InvalidInput(
            "Only SRT subtitles can be synced.".to_owned(),
        ));
    }
    let bytes = fs::read(input.subtitle).map_err(|e| io(input.subtitle, e))?;
    let cues: Vec<srt::Cue> = srt::parse(&decode(&bytes, input.charset))
        .into_iter()
        .filter(|cue| !srt::is_empty_text(&cue.text))
        .collect();
    if cues.is_empty() {
        return Err(AppError::InvalidInput(
            "The subtitle has no cues to sync.".to_owned(),
        ));
    }
    let subtitle = input.work_dir.join("input.srt");
    fs::write(&subtitle, srt::serialize(&cues)).map_err(|e| io(&subtitle, e))?;

    let wav = cut_out_audio(input, locator, cancel, progress)?;

    let synced = input.work_dir.join("output.srt");
    let command = (engine.command)(
        &EngineInput {
            reference: &wav,
            subtitle: &subtitle,
            output: &synced,
            tools: locator,
        },
        values,
    )?;
    let name = engine.name;
    progress(Some(AUDIO_SHARE), &format!("Syncing with {name}…"));
    let env: Vec<(&str, &std::ffi::OsStr)> = command
        .env
        .iter()
        .map(|(key, value)| (*key, value.as_os_str()))
        .collect();
    let ran = platform::run_streaming_with(
        &command.program,
        &command.args,
        &env,
        engine.streams,
        cancel,
        |line| {
            if let Some(done) = (engine.progress)(line) {
                progress(
                    Some(AUDIO_SHARE + (0.95 - AUDIO_SHARE) * done),
                    &format!("Syncing with {name}… {:.0} %", done * 100.0),
                );
            }
        },
    )?;
    let doubt_code = engine.doubt_exit_code.is_some() && ran.exit_code == engine.doubt_exit_code;
    // A doubted result may sit beside the output (LAPSE); the work folder goes after the sync.
    let result = match engine.doubt_extension {
        Some(extension) if doubt_code => synced.with_extension(extension),
        _ => synced.clone(),
    };
    let doubted = doubt_code && result.is_file();
    if !doubted && (ran.exit_code != Some(0) || !result.is_file()) {
        return Err(AppError::ToolFailed(format!(
            "{name} could not sync the subtitle: {}",
            engine_messages(engine, &ran)
        )));
    }

    let text =
        String::from_utf8_lossy(&fs::read(&result).map_err(|e| io(&result, e))?).into_owned();
    let after = srt::parse(&text);
    let verdict = drift::evaluate(&cues, &after, reject_implausible);
    if !verdict.applied || (doubted && reject_implausible) {
        return Ok(SyncOutcome {
            applied: false,
            offset_ms: verdict.offset_ms,
            spread_ms: verdict.spread_ms,
            cues: after.len(),
            engine_doubted: doubted,
            frame_rate: verdict.frame_rate,
        });
    }
    // Replaced in one step: a crash leaves the old copy or the new one, not half of either.
    whole_file::write(input.subtitle, srt::serialize(&after))?;
    Ok(SyncOutcome {
        applied: true,
        offset_ms: verdict.offset_ms,
        spread_ms: verdict.spread_ms,
        cues: after.len(),
        engine_doubted: doubted,
        frame_rate: verdict.frame_rate,
    })
}

/// Longest engine text taken into an error message.
const MAX_ENGINE_MESSAGE_CHARS: usize = 500;

/// What `engine` printed, for an error message: without the lines its progress reads (LAPSE
/// prints dozens before its log), and when too long its end, where engines say what went wrong.
fn engine_messages(engine: &Engine, ran: &platform::ProcessOutput) -> String {
    let text = [&ran.stdout, &ran.stderr]
        .iter()
        .flat_map(|bytes| {
            String::from_utf8_lossy(bytes)
                .split(['\r', '\n'])
                .map(str::trim)
                .filter(|line| !line.is_empty() && (engine.progress)(line).is_none())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
        .join(" ");
    let count = text.chars().count();
    if count <= MAX_ENGINE_MESSAGE_CHARS {
        return text;
    }
    let end: String = text
        .chars()
        .skip(count - MAX_ENGINE_MESSAGE_CHARS)
        .collect();
    format!("… {end}")
}

/// What the window says after a sync: the shift, or why the result was not taken ("Not applied:
/// …", which the window shows as a warning).
pub fn outcome_message(
    engine: &Engine,
    outcome: &SyncOutcome,
    subtitle_name: &str,
    file_name: &str,
) -> String {
    if outcome.applied {
        // "from 24 to 23.976 fps": the subtitle's frame rate, then the video's (D102).
        let stretched = outcome
            .frame_rate
            .map(|(from, to)| format!("frame rate adjusted from {from} to {to} fps"));
        let shifted = outcome
            .offset_ms
            .map(|ms| format!("shifted by {}", shift_words(ms)));
        let what: Vec<String> = [shifted, stretched].into_iter().flatten().collect();
        if what.is_empty() {
            format!(
                "Synced {subtitle_name} of {file_name} with {}.",
                engine.name
            )
        } else {
            format!(
                "Synced {subtitle_name} of {file_name} with {}: {}.",
                engine.name,
                what.join(", ")
            )
        }
    } else if outcome.engine_doubted {
        format!(
            "Not applied: {} found no good fit for {subtitle_name}, so the subtitle stays as it \
             was. Turn off \"Reject implausible sync\" to take its result anyway.",
            engine.name
        )
    } else {
        format!(
            "Not applied: {} moved the cues of {subtitle_name} unevenly{}, so the subtitle stays \
             as it was. Turn off \"Reject implausible sync\" to take such a result.",
            engine.name,
            outcome
                .spread_ms
                .map(|s| format!(" (by up to {:.1} s apart)", s as f64 / 1000.0))
                .unwrap_or_default()
        )
    }
}

/// "+1.2 s", "−0.5 s".
pub fn shift_words(ms: i64) -> String {
    let sign = if ms < 0 { "−" } else { "+" };
    format!("{sign}{:.1} s", ms.unsigned_abs() as f64 / 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_message_names_a_frame_rate_adjustment() {
        let engine = engine("ffsubsync").unwrap();
        let outcome = SyncOutcome {
            applied: true,
            offset_ms: Some(3068),
            spread_ms: None,
            cues: 1137,
            engine_doubted: false,
            frame_rate: Some((24.0, 23.976)),
        };
        assert_eq!(
            outcome_message(engine, &outcome, "Film.en.srt", "Film.mkv"),
            "Synced Film.en.srt of Film.mkv with ffsubsync: shifted by +3.1 s, frame rate adjusted from 24 to 23.976 fps."
        );
        let even = SyncOutcome {
            frame_rate: None,
            ..outcome
        };
        assert_eq!(
            outcome_message(engine, &even, "Film.en.srt", "Film.mkv"),
            "Synced Film.en.srt of Film.mkv with ffsubsync: shifted by +3.1 s."
        );
    }

    #[test]
    fn shifts_read_with_a_sign() {
        assert_eq!(shift_words(1234), "+1.2 s");
        assert_eq!(shift_words(-500), "−0.5 s");
    }

    #[test]
    fn an_error_message_leaves_out_progress_and_keeps_the_end() {
        let lapse = engine("lapse").unwrap();
        let ran = platform::ProcessOutput {
            exit_code: Some(1),
            stdout: Vec::new(),
            stderr: b"Listening to the audio 2%\r\nListening to the audio 11%\r\nCould not write \
                      out.srt\r\n"
                .to_vec(),
        };
        assert_eq!(engine_messages(lapse, &ran), "Could not write out.srt");

        let long = platform::ProcessOutput {
            exit_code: Some(1),
            stdout: "x".repeat(800).into_bytes(),
            stderr: b"the real error".to_vec(),
        };
        let message = engine_messages(lapse, &long);
        assert!(message.starts_with("… x"), "{message}");
        assert!(message.ends_with(" the real error"), "{message}");
        assert_eq!(message.chars().count(), 2 + MAX_ENGINE_MESSAGE_CHARS);
    }
}
