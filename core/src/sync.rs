//! Syncs an added subtitle (D34) to an audio track of its file (D68, issue #11 part 3a, inventory
//! 7.6). The engines are descriptions ([`Engine`]): name, licence, the package that brings them
//! (D67), their options with type and default, what they can do, how they are called and how their
//! progress reads. Everything else is shared, so a new engine needs only its description: the
//! audio cut out as WAV, the copy read as UTF-8, empty cues left out, the engine writing to a
//! temporary file, the check whether the cues moved plausibly ([`drift`]), and only then Muxo's
//! copy replaced. The user's own file is never touched.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::file_cache;
use crate::jobs::{JobContext, JobKind, JobOutcome};
use crate::language::LanguageTag;
use crate::library::{self, FileStatus, Library, LibrarySnapshot};
use crate::mkvmerge::{Track, TrackKind};
use crate::platform;
use crate::proposal::{Proposal, TrackProposal};
use crate::python_env;
use crate::subtitles::{drift, srt};
use crate::tools::{self, ToolLocator, ToolPackage};

pub const JOB_KIND: &str = "subtitle-sync";

/// Reading the length of a video from its header, for the percentage of cutting out the audio.
const LENGTH_TIMEOUT: Duration = Duration::from_secs(60);
/// The part of the bar for cutting out the audio; the engine fills it from there to 95 % (D123).
/// Cutting out reads the whole file, on a network drive often the slowest part.
const AUDIO_SHARE: f64 = 0.3;
/// The folder of Muxo's temp folder where cut-out audio is kept for the next sync (D101).
pub const AUDIO_CACHE: &str = "subtitle-audio";
/// How many cut-out audio tracks are kept, the last used ones: about 115 MB per hour of film.
const AUDIO_KEPT: usize = 3;

// --- Engines ---------------------------------------------------------------------------------------

/// The type of an engine option, with its default; the settings and the dialog are made from it.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OptionKind {
    Toggle {
        default: bool,
    },
    Number {
        min: f64,
        max: f64,
        step: f64,
        default: f64,
    },
    Choice {
        choices: Vec<OptionChoice>,
        default: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OptionChoice {
    pub value: String,
    pub label: String,
}

/// One option of an engine.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EngineOption {
    pub key: String,
    pub label: String,
    pub hint: Option<String>,
    #[serde(flatten)]
    pub kind: OptionKind,
}

/// A value of an option as stored: a switch, a number or a choice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(untagged)]
pub enum OptionValue {
    Toggle(bool),
    Number(f64),
    Choice(String),
}

pub type OptionValues = BTreeMap<String, OptionValue>;

/// What an engine is given.
pub struct EngineInput<'a> {
    /// The audio, as WAV.
    pub reference: &'a Path,
    /// The subtitle to sync, as UTF-8 SRT.
    pub subtitle: &'a Path,
    /// Where the engine writes the synced SRT.
    pub output: &'a Path,
    pub tools: &'a ToolLocator,
}

/// How an engine is run.
pub struct EngineCommand {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub env: Vec<(&'static str, OsString)>,
}

/// One sync engine (D68). Adding an engine means adding one of these to [`ENGINES`].
pub struct Engine {
    /// Stable, stored with settings and jobs.
    pub id: &'static str,
    pub name: &'static str,
    pub license: &'static str,
    /// The package that installs it (D67).
    pub package: ToolPackage,
    /// One sentence on how it works, shown with the choice of engine.
    pub summary: &'static str,
    /// Things worth knowing when choosing it, shown in the dialog.
    pub notes: &'static [&'static str],
    pub options: fn() -> Vec<EngineOption>,
    /// The engine reports a progress Muxo can read.
    pub reports_progress: bool,
    pub command: fn(&EngineInput<'_>, &OptionValues) -> Result<EngineCommand, AppError>,
    /// The progress (0 to 1) in a line the engine printed, if it has one.
    pub progress: fn(&str) -> Option<f64>,
    /// Where it prints that progress.
    pub streams: platform::Streams,
    /// The exit code with which it says its own check found no good fit, though it wrote a
    /// result (autosubsync: 1, LAPSE: 3). Treated like an implausible result.
    pub doubt_exit_code: Option<i32>,
    /// Where it writes a result it doubts: the output with this extension in place of `srt`
    /// (LAPSE: `output.lapse-unsure.srt`); `None`: to the output itself.
    pub doubt_extension: Option<&'static str>,
    /// Where Muxo looks for it, to tell whether it is there.
    pub program: platform::Tool,
}

fn option(key: &str, label: &str, hint: Option<&str>, kind: OptionKind) -> EngineOption {
    EngineOption {
        key: key.to_owned(),
        label: label.to_owned(),
        hint: hint.map(str::to_owned),
        kind,
    }
}

fn alass_options() -> Vec<EngineOption> {
    vec![
        option(
            "splitPenalty",
            "Split penalty",
            Some(
                "How eagerly alass keeps all cues together: 1000 shifts them all by one amount, \
                 low values allow parts with their own shift (e.g. a missing ad break).",
            ),
            // Minimum 3, not alass's 0: in the sync bench (one film, 27 distorted copies) 0 moved
            // every cue ~400 s even on an unchanged copy, and 1 broke several copies outright;
            // from 3 up no copy broke on the full mix.
            OptionKind::Number {
                min: 3.0,
                max: 1000.0,
                step: 1.0,
                default: 7.0,
            },
        ),
        option(
            "noSplit",
            "Without splits",
            Some("One shift for all cues; misses drift that is not a frame rate change."),
            OptionKind::Toggle { default: false },
        ),
        option(
            "guessFps",
            "Guess frame rate",
            Some("Corrects subtitles made for another frame rate (e.g. 25 vs 23.976)."),
            OptionKind::Toggle { default: true },
        ),
        option(
            "speedOptimization",
            "Speed optimization",
            Some(
                "Much faster at a small cost in accuracy; switch it off when a sync is slightly \
                 off.",
            ),
            OptionKind::Toggle { default: true },
        ),
    ]
}

fn alass_command(
    input: &EngineInput<'_>,
    values: &OptionValues,
) -> Result<EngineCommand, AppError> {
    let program = input.tools.find(&tools::ALASS)?;
    let ffmpeg = input.tools.find(&tools::FFMPEG)?;
    let ffprobe = input.tools.find(&tools::FFPROBE)?;
    let mut args: Vec<OsString> = Vec::new();
    if let Some(OptionValue::Number(penalty)) = values.get("splitPenalty")
        && (*penalty - 7.0).abs() > f64::EPSILON
    {
        args.push("--split-penalty".into());
        args.push(penalty.to_string().into());
    }
    if values.get("noSplit") == Some(&OptionValue::Toggle(true)) {
        args.push("--no-split".into());
    }
    if values.get("guessFps") == Some(&OptionValue::Toggle(false)) {
        args.push("--disable-fps-guessing".into());
    }
    // alass speeds up by default (`-O 1`); 0 switches that off.
    if values.get("speedOptimization") == Some(&OptionValue::Toggle(false)) {
        args.extend(["--speed-optimization".into(), "0".into()]);
    }
    args.extend([
        input.reference.as_os_str().to_owned(),
        input.subtitle.as_os_str().to_owned(),
        input.output.as_os_str().to_owned(),
    ]);
    Ok(EngineCommand {
        program,
        args,
        // alass runs ffmpeg itself; Muxo's own, not one from the PATH (D68).
        env: vec![
            ("ALASS_FFMPEG_PATH", ffmpeg.into_os_string()),
            ("ALASS_FFPROBE_PATH", ffprobe.into_os_string()),
        ],
    })
}

/// alass draws "  3 / 30 [===>   ] 10.00 % …" for each of its steps.
fn alass_progress(line: &str) -> Option<f64> {
    let mut words = line.split_whitespace();
    let done: f64 = words.next()?.parse().ok()?;
    (words.next()? == "/").then_some(())?;
    let total: f64 = words.next()?.parse().ok()?;
    (total > 0.0).then(|| (done / total).clamp(0.0, 1.0))
}

/// A number option as a whole number for an argument ("3", not "3.0").
fn whole(values: &OptionValues, key: &str, default: f64) -> OsString {
    let n = match values.get(key) {
        Some(OptionValue::Number(n)) => *n,
        _ => default,
    };
    format!("{n:.0}").into()
}

/// The folder of Muxo's ffmpeg (the engines also need ffprobe, which sits next to it).
fn ffmpeg_dir(tools: &ToolLocator) -> Result<PathBuf, AppError> {
    let ffmpeg = tools.find(&tools::FFMPEG)?;
    ffmpeg
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| AppError::Internal(format!("{} has no folder.", ffmpeg.display())))
}

/// A run of an engine in Muxo's Python (D69): its entry point by `-c`, so the launchers pip
/// writes (with the folder's path inside) are not needed and a moved `tools/` still works.
fn python_command(
    input: &EngineInput<'_>,
    entry: &str,
    args: Vec<OsString>,
) -> Result<EngineCommand, AppError> {
    let program = input.tools.find(&tools::PYTHON)?;
    let mut all: Vec<OsString> = vec!["-c".into(), entry.into()];
    all.extend(args);
    let env = python_env::run_env(&program);
    Ok(EngineCommand {
        program,
        args: all,
        env,
    })
}

/// ffsubsync's speech detection with silero (D70), offered only while silero is switched on and
/// set up in Muxo's Python.
pub const SILERO_VAD: &str = "silero";

/// ffsubsync's speech detections that combine WebRTC and silero; they need silero too.
const FUSED_VADS: [(&str, &str); 4] = [
    ("fused", "WebRTC + silero"),
    ("fused:weighted", "WebRTC + silero, weighted"),
    ("fused:intersection", "WebRTC + silero, both agree"),
    ("fused:union", "WebRTC + silero, either"),
];

/// A choice that only works with silero set up (D70): silero itself and the fused detections.
fn needs_silero(choice: &str) -> bool {
    choice == SILERO_VAD || FUSED_VADS.iter().any(|(value, _)| *value == choice)
}

/// ffsubsync's largest shift in seconds by default.
const FFSUBSYNC_MAX_OFFSET: f64 = 120.0;

fn ffsubsync_options() -> Vec<EngineOption> {
    let mut vads = vec![
        OptionChoice {
            value: "webrtc".to_owned(),
            label: "WebRTC".to_owned(),
        },
        OptionChoice {
            value: "auditok".to_owned(),
            label: "auditok".to_owned(),
        },
        OptionChoice {
            value: SILERO_VAD.to_owned(),
            label: "silero".to_owned(),
        },
    ];
    vads.extend(FUSED_VADS.iter().map(|(value, label)| OptionChoice {
        value: (*value).to_owned(),
        label: (*label).to_owned(),
    }));
    vec![
        option(
            "vad",
            "Speech detection",
            Some(
                "How ffsubsync finds speech in the audio; auditok is an alternative when WebRTC \
                 finds too little. With silero set up, it can also be combined with WebRTC.",
            ),
            OptionKind::Choice {
                choices: vads,
                default: "webrtc".to_owned(),
            },
        ),
        option(
            "maxOffset",
            "Largest shift (s)",
            Some("Shifts beyond this are not considered."),
            // 120, not ffsubsync's 60 (D119): a subtitle 90 s off was only found with more.
            OptionKind::Number {
                min: 1.0,
                max: 3600.0,
                step: 1.0,
                default: FFSUBSYNC_MAX_OFFSET,
            },
        ),
        option(
            "guessFps",
            "Guess frame rate",
            Some("Corrects subtitles made for another frame rate (e.g. 25 vs 23.976)."),
            OptionKind::Toggle { default: true },
        ),
        option(
            "fineFps",
            "Fine frame rate search",
            Some(
                "Searches the frame rate ratio more finely (golden-section search), so it also \
                 finds a drift that is no common frame rate change; a little slower.",
            ),
            // On by default (D119): same result on every other case, the odd drift right.
            OptionKind::Toggle { default: true },
        ),
        option(
            "splitPenalty",
            "Split penalty",
            Some(
                "0: one shift for all cues. Above 0, parts may get their own shift (e.g. a missing \
                 ad break or another cut); lower values split more eagerly, 4 to 20 is typical.",
            ),
            OptionKind::Number {
                min: 0.0,
                max: 100.0,
                step: 1.0,
                default: 0.0,
            },
        ),
    ]
}

fn ffsubsync_command(
    input: &EngineInput<'_>,
    values: &OptionValues,
) -> Result<EngineCommand, AppError> {
    let vad = match values.get("vad") {
        Some(OptionValue::Choice(vad)) => vad.clone(),
        _ => "webrtc".to_owned(),
    };
    let mut args: Vec<OsString> = vec![
        input.reference.as_os_str().to_owned(),
        "-i".into(),
        input.subtitle.as_os_str().to_owned(),
        "-o".into(),
        input.output.as_os_str().to_owned(),
        "--ffmpeg-path".into(),
        ffmpeg_dir(input.tools)?.into_os_string(),
        "--vad".into(),
        vad.into(),
        "--max-offset-seconds".into(),
        whole(values, "maxOffset", FFSUBSYNC_MAX_OFFSET),
    ];
    if values.get("guessFps") == Some(&OptionValue::Toggle(false)) {
        args.push("--no-fix-framerate".into());
    }
    // On unless switched off, as its default (D119).
    if values.get("fineFps") != Some(&OptionValue::Toggle(false)) {
        args.push("--gss".into());
    }
    // Without the flag ffsubsync uses one shift for all cues; 0 stands for that.
    if let Some(OptionValue::Number(penalty)) = values.get("splitPenalty")
        && *penalty > 0.0
    {
        args.push("--split-penalty".into());
        args.push(penalty.to_string().into());
    }
    python_command(
        input,
        "import sys; from ffsubsync import main; sys.exit(main())",
        args,
    )
}

/// ffsubsync draws " 45%|####      | 97/215.0 [00:00<00:00, …]" on stderr.
fn ffsubsync_progress(line: &str) -> Option<f64> {
    let (percent, _) = line.split_once("%|")?;
    let percent: f64 = percent.trim().parse().ok()?;
    (0.0..=100.0).contains(&percent).then_some(percent / 100.0)
}

fn autosubsync_options() -> Vec<EngineOption> {
    vec![
        option(
            "maxShift",
            "Largest shift (s)",
            Some("Shifts beyond this are not considered."),
            OptionKind::Number {
                min: 1.0,
                max: 600.0,
                step: 1.0,
                default: 20.0,
            },
        ),
        option(
            "guessFps",
            "Guess frame rate",
            Some("Corrects subtitles made for another frame rate (e.g. 25 vs 23.976)."),
            OptionKind::Toggle { default: true },
        ),
        option(
            "parallelism",
            "Parallel processes",
            None,
            OptionKind::Number {
                min: 1.0,
                max: 16.0,
                step: 1.0,
                default: 3.0,
            },
        ),
    ]
}

fn autosubsync_command(
    input: &EngineInput<'_>,
    values: &OptionValues,
) -> Result<EngineCommand, AppError> {
    let mut args: Vec<OsString> = vec![
        input.reference.as_os_str().to_owned(),
        input.subtitle.as_os_str().to_owned(),
        input.output.as_os_str().to_owned(),
        "--max_shift_secs".into(),
        whole(values, "maxShift", 20.0),
        "--parallelism".into(),
        whole(values, "parallelism", 3.0),
    ];
    if values.get("guessFps") == Some(&OptionValue::Toggle(false)) {
        args.extend(["--fixed_skew".into(), "1".into()]);
    }
    let mut command = python_command(
        input,
        "import sys; from autosubsync.main import cli_packaged; sys.exit(cli_packaged())",
        args,
    )?;
    // autosubsync runs "ffmpeg" from the PATH: Muxo's own goes first.
    let mut paths = vec![ffmpeg_dir(input.tools)?];
    if let Some(existing) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&existing));
    }
    let path = std::env::join_paths(paths)
        .map_err(|e| AppError::Internal(format!("The PATH for autosubsync: {e}.")))?;
    command.env.push(("PATH", path));
    // Its steps would come only at the end through a pipe (D124).
    command.env.push(("PYTHONUNBUFFERED", "1".into()));
    Ok(command)
}

/// autosubsync names its steps on stdout, without a percentage of its own (D124). Each step stands
/// for where it begins, measured on a film of 2 h with Muxo's defaults (frame rate guess on, 3
/// processes): reading 0 s, features 2.2 s, speech detection 6.7 s, best fit 7.4 s of 28.7 s. The
/// best fit is the longest step and prints nothing until it is done.
fn autosubsync_progress(line: &str) -> Option<f64> {
    let line = line.trim();
    if line.starts_with("Extracting audio") {
        Some(0.0)
    } else if line.starts_with("computing features") {
        Some(0.08)
    } else if line.ends_with("performing speech detection") {
        Some(0.23)
    } else if line.starts_with("computing best fit") {
        Some(0.26)
    } else if line.starts_with("Fit complete") {
        Some(1.0)
    } else {
        None
    }
}

/// LAPSE's own default for `--confidence` (D121).
const LAPSE_CONFIDENCE: f64 = 8.0;

fn lapse_options() -> Vec<EngineOption> {
    vec![option(
        "confidence",
        "Confidence",
        Some(
            "How clearly the fit must stand out before LAPSE calls it sure; a fit below that \
             counts as doubtful. Lower takes more fits, higher fewer.",
        ),
        OptionKind::Number {
            min: 1.0,
            max: 50.0,
            step: 1.0,
            default: LAPSE_CONFIDENCE,
        },
    )]
}

fn lapse_command(
    input: &EngineInput<'_>,
    values: &OptionValues,
) -> Result<EngineCommand, AppError> {
    let program = input.tools.find(&tools::LAPSE)?;
    let mut args: Vec<OsString> = vec![
        input.reference.as_os_str().to_owned(),
        input.subtitle.as_os_str().to_owned(),
        "--output".into(),
        input.output.as_os_str().to_owned(),
        // Muxo's input is a work copy: no `.bak` beside it.
        "--no-backup".into(),
        // Its cache belongs to the audio file by its time, which Muxo sets on every reuse (D101),
        // so it would never be found again; without it LAPSE would write to the user's profile.
        "--no-cache".into(),
    ];
    if let Some(OptionValue::Number(confidence)) = values.get("confidence")
        && (*confidence - LAPSE_CONFIDENCE).abs() > f64::EPSILON
    {
        args.push("--confidence".into());
        args.push(confidence.to_string().into());
    }
    Ok(EngineCommand {
        program,
        args,
        env: vec![("LAPSE_PROGRESS", "1".into())],
    })
}

/// LAPSE prints "Listening to the audio 40%" and later steps the same way, which start again at
/// 0 % and may come twice. Listening takes about the first half of a run (D121), so it fills the
/// bar to 60 %; the later steps hold it there.
fn lapse_progress(line: &str) -> Option<f64> {
    let (step, percent) = line.trim().rsplit_once(' ')?;
    let percent: f64 = percent.strip_suffix('%')?.parse().ok()?;
    if step.is_empty() || !(0.0..=100.0).contains(&percent) {
        return None;
    }
    Some(if step == "Listening to the audio" {
        0.6 * percent / 100.0
    } else {
        0.6
    })
}

/// The engines Muxo offers, in the order of the settings; the first is the default (LAPSE since
/// D121).
pub const ENGINES: &[Engine] = &[
    Engine {
        id: "lapse",
        name: "LAPSE",
        license: "GPL-3.0",
        package: ToolPackage::Lapse,
        summary: "Finds speech with a trained model and fits the shift, a frame rate change and \
                  parts with their own shift; says how sure it is.",
        notes: &[
            "Checks its own result: when it is not sure, the subtitle stays as it was, unless \
             \"Reject implausible sync\" is off.",
        ],
        options: lapse_options,
        reports_progress: true,
        command: lapse_command,
        progress: lapse_progress,
        streams: platform::Streams::StdoutAndStderr,
        doubt_exit_code: Some(3),
        doubt_extension: Some("lapse-unsure.srt"),
        program: tools::LAPSE,
    },
    Engine {
        id: "alass",
        name: "alass",
        license: "GPL-3.0",
        package: ToolPackage::Alass,
        summary: "Lines the cues up with where speech is in the audio, in any language; can give \
                  parts their own shift.",
        notes: &[],
        options: alass_options,
        reports_progress: true,
        command: alass_command,
        progress: alass_progress,
        streams: platform::Streams::Stdout,
        doubt_exit_code: None,
        doubt_extension: None,
        program: tools::ALASS,
    },
    Engine {
        id: "ffsubsync",
        name: "ffsubsync",
        license: "MIT",
        package: ToolPackage::Python,
        summary: "Finds speech in the audio and shifts the cues to line up with it.",
        notes: &[],
        options: ffsubsync_options,
        reports_progress: true,
        command: ffsubsync_command,
        progress: ffsubsync_progress,
        streams: platform::Streams::StdoutAndStderr,
        doubt_exit_code: None,
        doubt_extension: None,
        program: tools::PYTHON,
    },
    Engine {
        id: "autosubsync",
        name: "autosubsync",
        license: "MIT",
        package: ToolPackage::Python,
        summary: "Detects speech with a trained model and fits both shift and frame rate.",
        notes: &[
            "Checks its own result: when it finds no good fit, the subtitle stays as it was, \
             unless \"Reject implausible sync\" is off.",
        ],
        options: autosubsync_options,
        reports_progress: true,
        command: autosubsync_command,
        progress: autosubsync_progress,
        streams: platform::Streams::Stdout,
        doubt_exit_code: Some(1),
        doubt_extension: None,
        program: tools::PYTHON,
    },
];

pub fn engine(id: &str) -> Result<&'static Engine, AppError> {
    ENGINES
        .iter()
        .find(|e| e.id == id)
        .ok_or_else(|| AppError::InvalidInput(format!("There is no sync engine \"{id}\".")))
}

/// The values for `engine`: each option's stored value if it has the right type and range, else
/// its default. Unknown keys are dropped.
pub fn resolved_values(engine: &Engine, stored: Option<&OptionValues>) -> OptionValues {
    (engine.options)()
        .into_iter()
        .map(|option| {
            let stored = stored.and_then(|values| values.get(&option.key));
            let value = match (&option.kind, stored) {
                (OptionKind::Toggle { .. }, Some(OptionValue::Toggle(on))) => {
                    OptionValue::Toggle(*on)
                }
                (OptionKind::Number { min, max, .. }, Some(OptionValue::Number(n)))
                    if n.is_finite() && (*min..=*max).contains(n) =>
                {
                    OptionValue::Number(*n)
                }
                (OptionKind::Choice { choices, .. }, Some(OptionValue::Choice(c)))
                    if choices.iter().any(|choice| &choice.value == c) =>
                {
                    OptionValue::Choice(c.clone())
                }
                (OptionKind::Toggle { default }, _) => OptionValue::Toggle(*default),
                (OptionKind::Number { default, .. }, _) => OptionValue::Number(*default),
                (OptionKind::Choice { default, .. }, _) => OptionValue::Choice(default.clone()),
            };
            (option.key, value)
        })
        .collect()
}

/// An engine as the window sees it: its description and whether it is there.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EngineInfo {
    pub id: String,
    pub name: String,
    pub license: String,
    pub package: ToolPackage,
    pub summary: String,
    /// Some of its choices need silero (D70), so the settings show silero's switch with its options.
    pub uses_silero: bool,
    pub notes: Vec<String>,
    pub options: Vec<EngineOption>,
    pub reports_progress: bool,
    /// `None`: ready; else why not (e.g. "alass is not installed").
    pub missing: Option<String>,
}

/// The engines as the window sees them; choices that need silero only when `silero` (usable, D70).
pub fn engine_infos(locator: &ToolLocator, silero: bool) -> Vec<EngineInfo> {
    ENGINES
        .iter()
        .map(|engine| EngineInfo {
            id: engine.id.to_owned(),
            name: engine.name.to_owned(),
            license: engine.license.to_owned(),
            package: engine.package,
            summary: engine.summary.to_owned(),
            // From its full options, before the choices that need silero are left out below.
            uses_silero: (engine.options)().iter().any(|option| {
                matches!(&option.kind, OptionKind::Choice { choices, .. }
                    if choices.iter().any(|choice| needs_silero(&choice.value)))
            }),
            notes: engine.notes.iter().map(|n| (*n).to_owned()).collect(),
            options: (engine.options)()
                .into_iter()
                .map(|mut option| {
                    if let OptionKind::Choice { choices, .. } = &mut option.kind
                        && !silero
                    {
                        choices.retain(|choice| !needs_silero(&choice.value));
                    }
                    option
                })
                .collect(),
            reports_progress: engine.reports_progress,
            missing: locator.find(&engine.program).err().map(|_| {
                let package = engine.package.display_name();
                if package == engine.name {
                    format!("{package} is not installed; install it in the Tools view.")
                } else {
                    format!(
                        "{} needs \"{package}\"; install it in the Tools view.",
                        engine.name
                    )
                }
            }),
        })
        .collect()
}

/// `values` for a run: a choice that is not usable now (silero or a fused detection while silero
/// is off or missing, D70) falls back to the option's default.
pub fn usable_values(engine: &Engine, mut values: OptionValues, silero: bool) -> OptionValues {
    if silero {
        return values;
    }
    for option in (engine.options)() {
        if let OptionKind::Choice { default, .. } = option.kind
            && matches!(values.get(&option.key), Some(OptionValue::Choice(c)) if needs_silero(c))
        {
            values.insert(option.key, OptionValue::Choice(default));
        }
    }
    values
}

/// silero for ffsubsync (D70) as the settings show it.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SileroStatus {
    /// The switch is on.
    pub enabled: bool,
    /// Set up in Muxo's Python.
    pub installed: bool,
    /// Why it cannot be set up now (no Muxo Python), if so.
    pub unavailable: Option<String>,
}

impl SileroStatus {
    /// ffsubsync may use silero: switched on and set up.
    pub fn usable(&self) -> bool {
        self.enabled && self.installed
    }
}

pub fn silero_status(locator: &ToolLocator, enabled: bool) -> SileroStatus {
    match python_env::own_python(locator) {
        Ok(python) => SileroStatus {
            enabled,
            installed: python_env::silero_ready(&python),
            unavailable: None,
        },
        Err(e) => SileroStatus {
            enabled,
            installed: false,
            unavailable: Some(e.to_string()),
        },
    }
}

// --- Settings --------------------------------------------------------------------------------------

/// The sync settings (Settings › Subtitle files › Sync): the engine chosen by default, the check,
/// the options of every engine by its id (so a new engine needs no migration), and whether silero
/// is switched on (D70).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct SyncSettings {
    pub engine: String,
    /// Keep the subtitle as it was when the cues moved unevenly (as in the old app).
    pub reject_implausible: bool,
    pub options: BTreeMap<String, OptionValues>,
    /// silero for ffsubsync; switching it on sets it up (`set_silero`).
    pub silero: bool,
    /// The lines Visual sync starts its scenes on (D105 addendum). Missing in settings saved
    /// before: the 5th and the 5th from the end.
    pub visual_lines: VisualLines,
    /// How long "Play … and back" of Visual sync plays for scene A, in ms (D106 addendum): from
    /// [`VISUAL_PLAY_MIN_MS`] to [`VISUAL_PLAY_MAX_MS`] in steps of [`VISUAL_PLAY_STEP_MS`]. Takes
    /// the one length saved before there was one per scene; missing: 2 s.
    #[serde(alias = "visualPlayMs")]
    pub visual_play_a_ms: u32,
    /// The same for scene B; missing: 2 s.
    pub visual_play_b_ms: u32,
    /// How long the audio a sync cut out is kept (D122). Missing in settings saved before: until
    /// the file is done, up to 5 GB.
    pub keep_audio: AudioKeeping,
}

/// How long the audio a sync cut out is kept (D122).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum KeepAudio {
    /// Until the file is remuxed or edited in place, or leaves the list; also across starts.
    #[default]
    UntilDone,
    /// The last three used, until Muxo starts again (D101).
    UntilClosed,
}

/// How long cut-out audio is kept, and while that is until the file is done, how much of it at
/// most (D122).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct AudioKeeping {
    pub until: KeepAudio,
    /// From [`AUDIO_LIMIT_MIN_GB`] to [`AUDIO_LIMIT_MAX_GB`].
    pub limit_gb: u32,
}

pub const AUDIO_LIMIT_MIN_GB: u32 = 1;
pub const AUDIO_LIMIT_MAX_GB: u32 = 500;

impl Default for AudioKeeping {
    fn default() -> Self {
        AudioKeeping {
            until: KeepAudio::UntilDone,
            // About 20 films of two hours (115 MB per hour, D101).
            limit_gb: 5,
        }
    }
}

pub const VISUAL_PLAY_MIN_MS: u32 = 500;
pub const VISUAL_PLAY_MAX_MS: u32 = 10_000;
pub const VISUAL_PLAY_STEP_MS: u32 = 500;
const VISUAL_PLAY_DEFAULT_MS: u32 = 2000;

impl Default for SyncSettings {
    fn default() -> Self {
        SyncSettings {
            engine: ENGINES[0].id.to_owned(),
            // Off by default (D119): with the full mix it only threw away good results.
            reject_implausible: false,
            options: BTreeMap::new(),
            silero: false,
            visual_lines: VisualLines::default(),
            visual_play_a_ms: VISUAL_PLAY_DEFAULT_MS,
            visual_play_b_ms: VISUAL_PLAY_DEFAULT_MS,
            keep_audio: AudioKeeping::default(),
        }
    }
}

/// Largest line number Visual sync starts a scene on; more is a typing slip.
pub const VISUAL_LINE_MAX: u32 = 99;

/// The lines Visual sync starts its two scenes on (D105 addendum): scene A on the `from_start`-th
/// line, scene B on the `from_end`-th from the end. Not the first and last: those are often notes
/// like "Subtitles by …" that nobody speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct VisualLines {
    pub from_start: u32,
    pub from_end: u32,
}

impl Default for VisualLines {
    fn default() -> Self {
        VisualLines {
            from_start: 5,
            from_end: 5,
        }
    }
}

impl SyncSettings {
    /// The settings with an unknown engine replaced by the default and every value checked.
    pub fn checked(mut self) -> SyncSettings {
        if engine(&self.engine).is_err() {
            self.engine = ENGINES[0].id.to_owned();
        }
        let line = |n: u32| n.clamp(1, VISUAL_LINE_MAX);
        self.visual_lines = VisualLines {
            from_start: line(self.visual_lines.from_start),
            from_end: line(self.visual_lines.from_end),
        };
        let play = |ms: u32| {
            let steps = (ms + VISUAL_PLAY_STEP_MS / 2) / VISUAL_PLAY_STEP_MS;
            (steps * VISUAL_PLAY_STEP_MS).clamp(VISUAL_PLAY_MIN_MS, VISUAL_PLAY_MAX_MS)
        };
        self.visual_play_a_ms = play(self.visual_play_a_ms);
        self.visual_play_b_ms = play(self.visual_play_b_ms);
        self.keep_audio.limit_gb = self
            .keep_audio
            .limit_gb
            .clamp(AUDIO_LIMIT_MIN_GB, AUDIO_LIMIT_MAX_GB);
        self.options = ENGINES
            .iter()
            .map(|engine| {
                (
                    engine.id.to_owned(),
                    resolved_values(engine, self.options.get(engine.id)),
                )
            })
            .collect();
        self
    }

    pub fn values(&self, engine: &Engine) -> OptionValues {
        resolved_values(engine, self.options.get(engine.id))
    }
}

// --- Text ------------------------------------------------------------------------------------------

/// windows-1252 bytes 0x80–0x9F; the others are the same as in Latin-1.
const CP1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{81}', '\u{201A}', '\u{192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{2C6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\u{8D}', '\u{17D}', '\u{8F}',
    '\u{90}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{2DC}', '\u{2122}', '\u{161}', '\u{203A}', '\u{153}', '\u{9D}', '\u{17E}', '\u{178}',
];

/// The text of a subtitle copy in the character set Muxo noted for it (D34): UTF-8 (also with a
/// byte order mark), windows-1252, or UTF-16 with a byte order mark (`None`).
pub fn decode(bytes: &[u8], charset: Option<&str>) -> String {
    let utf16 = |bytes: &[u8], le: bool| {
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| {
                if le {
                    u16::from_le_bytes(*pair)
                } else {
                    u16::from_be_bytes(*pair)
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return utf16(rest, true);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return utf16(rest, false);
    }
    match charset {
        Some(cs) if cs.eq_ignore_ascii_case("windows-1252") => bytes
            .iter()
            .map(|&b| match b {
                0x80..=0x9F => CP1252_HIGH[usize::from(b - 0x80)],
                _ => char::from(b),
            })
            .collect(),
        _ => {
            let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
            String::from_utf8_lossy(bytes).into_owned()
        }
    }
}

// --- Syncing ---------------------------------------------------------------------------------------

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

/// The folder of cut-out audio in Muxo's temp folder `temp_dir` (D101).
pub fn audio_cache_dir(temp_dir: &Path) -> PathBuf {
    temp_dir.join(AUDIO_CACHE)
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
    let part = input.subtitle.with_extension("srt.muxo-part");
    fs::write(&part, srt::serialize(&after)).map_err(|e| io(&part, e))?;
    fs::rename(&part, input.subtitle).map_err(|e| {
        let _ = fs::remove_file(&part);
        io(input.subtitle, e)
    })?;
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

/// The audio track of `input` as mono 16 kHz WAV, which every engine reads: the one cut out by an
/// earlier sync of the same track if the video has not changed since (D101), else cut out now with
/// ffmpeg. Written under another name and renamed when whole, so a cancel or a crash never leaves
/// half a track that a later sync would take; what goes beyond `input.keep_audio` is removed
/// ([`prune_audio`]).
fn cut_out_audio(
    input: &SyncInput<'_>,
    locator: &ToolLocator,
    cancel: Option<&AtomicBool>,
    progress: &dyn Fn(Option<f64>, &str),
) -> Result<PathBuf, AppError> {
    let io = |path: &Path, e: std::io::Error| AppError::Io(format!("{}: {e}.", path.display()));
    // "<video>-<track>": the video's part finds all its audio when it is done (D122).
    let key = format!(
        "{}-{}",
        file_cache::video_key(input.video),
        file_cache::key(input.video, input.audio_id)?
    );
    let wav = input.audio_cache.join(format!("{key}.wav"));
    if wav.is_file() {
        progress(Some(0.0), "Using the audio cut out before…");
        mark_used(&wav);
        prune_audio(input.audio_cache, &wav, input.keep_audio);
        return Ok(wav);
    }
    progress(Some(0.0), "Cutting out the audio…");
    fs::create_dir_all(input.audio_cache).map_err(|e| io(input.audio_cache, e))?;
    let part = input.audio_cache.join(format!("{key}.wav.muxo-part"));
    decode_audio(
        &AudioDecode {
            video: input.video,
            audio_id: input.audio_id,
            sample_rate: 16_000,
            // The name does not end in .wav while it is written.
            format: "wav",
            output: &part,
            on_timeline: false,
            also: None,
        },
        locator,
        cancel,
        &|done| {
            progress(
                Some(AUDIO_SHARE * done),
                &format!("Cutting out the audio… {:.0} %", done * 100.0),
            );
        },
    )?;
    fs::rename(&part, &wav).map_err(|e| {
        let _ = fs::remove_file(&part);
        io(&wav, e)
    })?;
    prune_audio(input.audio_cache, &wav, input.keep_audio);
    Ok(wav)
}

/// One audio track decoded to mono 16-bit PCM by [`decode_audio`].
pub(crate) struct AudioDecode<'a> {
    pub video: &'a Path,
    /// mkvmerge's track ID = ffmpeg's stream index (D19); 0 for a bare audio file.
    pub audio_id: u32,
    pub sample_rate: u32,
    /// ffmpeg's output format: "wav", or "s16le" for bare samples (D141).
    pub format: &'a str,
    pub output: &'a Path,
    /// Sample 0 is the file's time 0: a track that starts later is preceded by silence, one
    /// that starts before 0 is cut (D141). Off, the samples start with the track's first.
    pub on_timeline: bool,
    /// A second output written in the same run, at its own rate (same format, channels and time
    /// line): the track to hear beside the one measured (D155). The input is decoded once.
    pub also: Option<(u32, &'a Path)>,
}

/// Decodes `decode.audio_id` of `decode.video` with ffmpeg into `decode.output`, reporting how far
/// it is (0 to 1) when ffprobe knows the length (D123). Any failure or a cancel removes the output
/// (both, with [`AudioDecode::also`]), so a half-written file never stays.
pub(crate) fn decode_audio(
    decode: &AudioDecode<'_>,
    locator: &ToolLocator,
    cancel: Option<&AtomicBool>,
    done: &dyn Fn(f64),
) -> Result<(), AppError> {
    let ffmpeg = locator.find(&tools::FFMPEG)?;
    let length_us = video_length_us(decode.video, locator, cancel)?;
    let parts: Vec<&Path> = std::iter::once(decode.output)
        .chain(decode.also.map(|(_, path)| path))
        .collect();
    let remove_parts = || {
        for part in &parts {
            let _ = fs::remove_file(part);
        }
    };
    let map = format!("0:{}", decode.audio_id);
    let rates: Vec<(String, &Path)> = std::iter::once((decode.sample_rate, decode.output))
        .chain(decode.also)
        .map(|(rate, path)| (rate.to_string(), path))
        .collect();
    let mut args: Vec<&std::ffi::OsStr> = vec![
        "-nostdin".as_ref(),
        "-v".as_ref(),
        "error".as_ref(),
        // How far it is, as `key=value` lines on stdout; errors stay alone on stderr.
        "-nostats".as_ref(),
        "-progress".as_ref(),
        "pipe:1".as_ref(),
        "-y".as_ref(),
        "-i".as_ref(),
        decode.video.as_os_str(),
    ];
    // Each output names all its options again; ffmpeg decodes the input once for all of them.
    for (rate, output) in &rates {
        args.extend::<[&std::ffi::OsStr; 3]>(["-map".as_ref(), map.as_ref(), "-vn".as_ref()]);
        if decode.on_timeline {
            // Pads or trims the start to the track's first timestamp; gaps are filled with silence.
            args.extend([
                std::ffi::OsStr::new("-af"),
                std::ffi::OsStr::new("aresample=async=1:first_pts=0"),
            ]);
        }
        args.extend::<[&std::ffi::OsStr; 9]>([
            "-ac".as_ref(),
            "1".as_ref(),
            "-ar".as_ref(),
            rate.as_ref(),
            "-c:a".as_ref(),
            "pcm_s16le".as_ref(),
            "-f".as_ref(),
            decode.format.as_ref(),
            output.as_os_str(),
        ]);
    }
    // No time limit: a cancel ends it, and the percentage shows that it goes on (D123).
    let output = platform::run_streaming_with(
        &ffmpeg,
        &args,
        &[],
        platform::Streams::Stdout,
        cancel,
        |line| {
            if let Some(fraction) = length_us.and_then(|length| cut_progress(line, length)) {
                done(fraction);
            }
        },
    );
    let output = match output {
        Ok(output) => output,
        Err(e) => {
            remove_parts();
            return Err(e);
        }
    };
    if output.exit_code != Some(0) || !parts.iter().all(|part| part.is_file()) {
        remove_parts();
        // Without the progress lines on stdout.
        let errors = platform::ProcessOutput {
            stdout: Vec::new(),
            ..output
        };
        return Err(AppError::ToolFailed(format!(
            "ffmpeg could not cut out audio track {}: {}",
            decode.audio_id,
            errors.messages()
        )));
    }
    Ok(())
}

/// The length of `video` in microseconds, from its header with ffprobe, for the percentage of
/// cutting out the audio (D123). `None` when ffprobe is missing or gives no length: the audio is
/// cut out all the same, only without a percentage. A cancel ends the sync.
pub(crate) fn video_length_us(
    video: &Path,
    locator: &ToolLocator,
    cancel: Option<&AtomicBool>,
) -> Result<Option<f64>, AppError> {
    let ffprobe = match locator.find(&tools::FFPROBE) {
        Ok(ffprobe) => ffprobe,
        Err(e) => {
            log::warn!("Cutting out the audio shows no percentage: {e}");
            return Ok(None);
        }
    };
    let output = platform::run_cancellable(
        &ffprobe,
        [
            "-v".as_ref(),
            "error".as_ref(),
            "-show_entries".as_ref(),
            "format=duration".as_ref(),
            "-of".as_ref(),
            "default=noprint_wrappers=1:nokey=1".as_ref(),
            video.as_os_str(),
        ],
        LENGTH_TIMEOUT,
        cancel,
    );
    let output = match output {
        Ok(output) => output,
        Err(e @ AppError::Cancelled(_)) => return Err(e),
        Err(e) => {
            log::warn!("Cutting out the audio shows no percentage: {e}");
            return Ok(None);
        }
    };
    let length = (output.exit_code == Some(0))
        .then(|| parse_length_us(&String::from_utf8_lossy(&output.stdout)))
        .flatten();
    if length.is_none() {
        log::warn!(
            "Cutting out the audio shows no percentage: ffprobe gave no length for {} ({})",
            video.display(),
            output.messages()
        );
    }
    Ok(length)
}

/// ffprobe's `format=duration` in seconds ("7253.504000") as microseconds; `None` for "N/A",
/// nothing or no positive length.
fn parse_length_us(text: &str) -> Option<f64> {
    let seconds: f64 = text.trim().parse().ok()?;
    (seconds.is_finite() && seconds > 0.0).then_some(seconds * 1_000_000.0)
}

/// How far ffmpeg is, from its `-progress` line `out_time_us=…` and the video's length in
/// microseconds: 0 to 1. Other lines, "N/A" and the negative times at the start give `None`.
pub(crate) fn cut_progress(line: &str, length_us: f64) -> Option<f64> {
    let done: f64 = line.trim().strip_prefix("out_time_us=")?.parse().ok()?;
    (done.is_finite() && done >= 0.0).then(|| (done / length_us).min(1.0))
}

/// Marks cut-out audio as just used, so it is among the last ones kept.
fn mark_used(wav: &Path) {
    let touched = fs::OpenOptions::new()
        .write(true)
        .open(wav)
        .and_then(|file| file.set_modified(SystemTime::now()));
    if let Err(e) = touched {
        log::warn!("{} could not be marked as used: {e}", wav.display());
    }
}

/// Removes cut-out audio in `dir` beyond what `keep` allows, the least recently used first:
/// [`KeepAudio::UntilClosed`] keeps the [`AUDIO_KEPT`] last used ones (D101),
/// [`KeepAudio::UntilDone`] as many as fit into its limit (D122). `current`, which the sync uses
/// now, always stays, even when it alone is larger.
fn prune_audio(dir: &Path, current: &Path, keep: AudioKeeping) {
    let limit = u64::from(keep.limit_gb) * 1_000_000_000;
    prune_audio_to(dir, current, keep.until, limit);
}

/// [`prune_audio`] with the limit in bytes.
fn prune_audio_to(dir: &Path, current: &Path, until: KeepAudio, limit: u64) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    // Newest first, with their sizes.
    let mut others: Vec<(SystemTime, u64, PathBuf)> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path != current && is_audio(path))
        .map(|path| {
            let meta = fs::metadata(&path).ok();
            let used = meta
                .as_ref()
                .and_then(|m| m.modified().ok())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            (used, meta.map_or(0, |m| m.len()), path)
        })
        .collect();
    others.sort_by_key(|(used, _, _)| std::cmp::Reverse(*used));
    let old: Vec<PathBuf> = match until {
        KeepAudio::UntilClosed => others
            .into_iter()
            .skip(AUDIO_KEPT.saturating_sub(1))
            .map(|(_, _, path)| path)
            .collect(),
        KeepAudio::UntilDone => {
            let mut total = fs::metadata(current).map_or(0, |m| m.len());
            others
                .into_iter()
                .filter_map(|(_, size, path)| {
                    total = total.saturating_add(size);
                    (total > limit).then_some(path)
                })
                .collect()
        }
    };
    for path in old {
        remove_audio(&path);
    }
}

/// Cut-out audio: a whole `.wav`, not one still being written.
fn is_audio(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "wav")
}

fn remove_audio(path: &Path) {
    if let Err(e) = fs::remove_file(path) {
        log::warn!("{} could not be removed: {e}", path.display());
    }
}

/// Removes the audio cut out of `video` from `dir`, all its tracks (D122): the file is done or
/// left the list. Only whole files: one being written belongs to a running sync, and a start
/// removes it if it is left over. Returns how many went.
pub fn forget_audio(dir: &Path, video: &Path) -> usize {
    let prefix = format!("{}-", file_cache::video_key(video));
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0;
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        let ours = path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(&prefix));
        if ours && is_audio(&path) {
            remove_audio(&path);
            removed += 1;
        }
    }
    removed
}

/// At the start, with [`KeepAudio::UntilDone`] (D122): keeps in `dir` only the audio of `videos`
/// (the listed files that are not done) and removes everything else, also what a crash left half
/// written and audio named before D122. Returns how many went.
pub fn keep_audio_of(dir: &Path, videos: &[PathBuf]) -> usize {
    let prefixes: Vec<String> = videos
        .iter()
        .map(|video| format!("{}-", file_cache::video_key(video)))
        .collect();
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0;
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let listed = prefixes.iter().any(|prefix| name.starts_with(prefix));
        if path.is_file() && !(listed && is_audio(&path)) {
            remove_audio(&path);
            removed += 1;
        }
    }
    removed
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

// --- The job ---------------------------------------------------------------------------------------

/// What the window asks to sync (D68): the added subtitle of a file, to which audio track, with which
/// engine.
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SyncRequest {
    pub path: String,
    pub track_id: u32,
    /// `None`: the default audio track ([`default_audio`], D85).
    pub audio_track_id: Option<u32>,
    pub engine: String,
}

/// What one sync does; the engine's values and the check are those set when it was asked for, so
/// a retry does the same.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncParams {
    pub path: String,
    /// The added subtitle's track ID.
    pub track_id: u32,
    pub audio_track_id: u32,
    pub engine: String,
    pub values: OptionValues,
    pub reject_implausible: bool,
    /// How long the cut-out audio is kept (D122); missing in jobs queued before: the default.
    #[serde(default)]
    pub keep_audio: AudioKeeping,
}

/// The added subtitle `track_id` of `tracks` whose copy is there; else why not.
pub fn check_added(tracks: &[Track], track_id: u32) -> Result<&Track, AppError> {
    let subtitle = tracks
        .iter()
        .find(|t| t.id == track_id)
        .ok_or_else(|| AppError::InvalidState(format!("The file has no track {track_id}.")))?;
    let Some(external) = &subtitle.external else {
        return Err(AppError::InvalidInput(
            "Only added subtitles can be synced; save a track as SRT and add it first.".to_owned(),
        ));
    };
    if external.missing || !Path::new(&external.path).is_file() {
        return Err(AppError::InvalidState(format!(
            "Muxo's copy of {} is missing; add the subtitle again.",
            external.file_name
        )));
    }
    Ok(subtitle)
}

/// The audio track a sync of the subtitle `subtitle_id` takes when none is chosen (D68, D85,
/// D120), among the audio tracks of the file itself in the proposed order (the proposal puts the
/// original first): the first kept one in the subtitle's language, else the first removed one in
/// it, else the first kept one, else the first removed one; `None` without an audio track. The
/// languages are the proposal's (set by hand or by the rules), compared by their primary language
/// (`de-CH` matches `de`); a subtitle without a language skips the first two.
pub fn default_audio(tracks: &[Track], proposal: &Proposal, subtitle_id: u32) -> Option<u32> {
    let own_audio = |id: u32| {
        tracks
            .iter()
            .any(|t| t.id == id && t.kind == TrackKind::Audio && t.is_own())
    };
    let primary = |p: &TrackProposal| {
        p.language
            .value
            .as_deref()
            .and_then(LanguageTag::parse)
            .map(|tag| tag.primary().to_owned())
    };
    let language = proposal
        .tracks
        .iter()
        .find(|p| p.id == subtitle_id)
        .and_then(primary);
    let first = |keep: bool, same_language: bool| {
        proposal
            .tracks
            .iter()
            .filter(|p| p.keep == keep && own_audio(p.id))
            .find(|p| !same_language || (language.is_some() && primary(p) == language))
            .map(|p| p.id)
    };
    first(true, true)
        .or_else(|| first(false, true))
        .or_else(|| first(true, false))
        .or_else(|| first(false, false))
}

/// The added subtitle `track_id` of `tracks` and its copy, and that `audio_id` is an audio track
/// of the file itself; else why not.
pub fn check_tracks(tracks: &[Track], track_id: u32, audio_id: u32) -> Result<&Track, AppError> {
    let subtitle = check_added(tracks, track_id)?;
    if !tracks
        .iter()
        .any(|t| t.id == audio_id && t.kind == TrackKind::Audio && t.is_own())
    {
        return Err(AppError::InvalidInput(format!(
            "Track {audio_id} is no audio track of the file."
        )));
    }
    Ok(subtitle)
}

/// The `subtitle-sync` job kind: one subtitle per job. Its last message says what happened.
pub struct SyncKind {
    library: Arc<Mutex<Library>>,
    tools: Arc<ToolLocator>,
    /// The work folder goes to `<temp_dir>/subtitle-sync/`.
    temp_dir: PathBuf,
    notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync>,
}

impl SyncKind {
    pub fn new(
        library: Arc<Mutex<Library>>,
        tools: Arc<ToolLocator>,
        temp_dir: PathBuf,
        notify: Arc<dyn Fn(LibrarySnapshot) + Send + Sync>,
    ) -> Self {
        SyncKind {
            library,
            tools,
            temp_dir,
            notify,
        }
    }

    fn work_dir(&self) -> PathBuf {
        self.temp_dir.join("subtitle-sync")
    }
}

impl JobKind for SyncKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let params: SyncParams = serde_json::from_value(params.clone())
            .map_err(|e| AppError::Internal(format!("Invalid sync parameters: {e}.")))?;
        context.check_cancelled()?;
        let engine = engine(&params.engine)?;
        let (file_name, copy, charset, subtitle_name) = {
            let library = library::lock(&self.library);
            let file = library.file(&params.path).ok_or_else(|| {
                AppError::InvalidState(format!("{} is no longer in the file list.", params.path))
            })?;
            let FileStatus::Ready { tracks, .. } = &file.status else {
                return Err(AppError::InvalidState(format!(
                    "{} is not analysed.",
                    file.name
                )));
            };
            let subtitle = check_tracks(tracks, params.track_id, params.audio_track_id)?;
            let external = subtitle
                .external
                .as_ref()
                .ok_or_else(|| AppError::Internal("The added subtitle has no copy.".to_owned()))?;
            (
                file.name.clone(),
                PathBuf::from(&external.path),
                external.charset.clone(),
                external.file_name.clone(),
            )
        };
        let progress = |fraction: Option<f64>, message: &str| {
            if let Err(e) = context.progress(fraction, message) {
                log::warn!("Storing the progress of job {} failed: {e}", context.id());
            }
        };
        let outcome = sync(
            engine,
            &params.values,
            &SyncInput {
                video: Path::new(&params.path),
                audio_id: params.audio_track_id,
                subtitle: &copy,
                charset: charset.as_deref(),
                work_dir: &self.work_dir(),
                audio_cache: &audio_cache_dir(&self.temp_dir),
                keep_audio: params.keep_audio,
            },
            &self.tools,
            params.reject_implausible,
            Some(context.cancel_flag()),
            &progress,
        )?;
        if outcome.applied {
            let snapshot = {
                let mut library = library::lock(&self.library);
                library.external_synced(&params.path, params.track_id, outcome.cues)?;
                library.snapshot()
            };
            (self.notify)(snapshot);
        }
        context.finish(
            &outcome_message(engine, &outcome, &subtitle_name, &file_name),
            Some(JobOutcome::SyncEnded {
                applied: outcome.applied,
            }),
        )
    }

    /// A work folder left by a crash goes; the copy is replaced in one step, so it is whole.
    fn recover(&self, _params: &serde_json::Value) -> Result<(), AppError> {
        let _ = fs::remove_dir_all(self.work_dir());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ffprobe's length and ffmpeg's `-progress` lines give the percentage of cutting out (D123).
    #[test]
    fn cutting_out_reads_the_length_and_ffmpeg_s_progress() {
        assert_eq!(parse_length_us("7253.504000\r\n"), Some(7_253_504_000.0));
        assert_eq!(parse_length_us("N/A"), None);
        assert_eq!(parse_length_us(""), None);
        assert_eq!(parse_length_us("0.000000"), None);

        let length = 10_000_000.0;
        assert_eq!(cut_progress("out_time_us=2500000", length), Some(0.25));
        // A last block past the header's length still means done, not more.
        assert_eq!(cut_progress("out_time_us=10040000", length), Some(1.0));
        assert_eq!(cut_progress("out_time_us=N/A", length), None);
        assert_eq!(cut_progress("out_time_us=-23220", length), None);
        assert_eq!(cut_progress("out_time=00:00:02.500000", length), None);
        assert_eq!(cut_progress("progress=continue", length), None);
    }

    #[test]
    fn alass_progress_reads_its_bar() {
        assert_eq!(
            alass_progress("3 / 30 [==>    ] 10.00 % 52798.31/s 0s"),
            Some(0.1)
        );
        assert_eq!(alass_progress("30 / 30 [=====] 100.00 %"), Some(1.0));
        assert_eq!(alass_progress("Guessing framerate ratio..."), None);
        assert_eq!(alass_progress("shifted block of 30 subtitles"), None);
    }

    #[test]
    fn defaults_follow_the_sync_bench() {
        // D119: the check off, ffsubsync with a largest shift of 120 s and the fine search on.
        assert!(!SyncSettings::default().reject_implausible);
        let saved_before: SyncSettings = serde_json::from_str(r#"{"engine":"alass"}"#).unwrap();
        assert!(!saved_before.reject_implausible);
        let values = resolved_values(engine("ffsubsync").unwrap(), None);
        assert_eq!(values.get("maxOffset"), Some(&OptionValue::Number(120.0)));
        assert_eq!(values.get("fineFps"), Some(&OptionValue::Toggle(true)));
        assert_eq!(
            values.get("vad"),
            Some(&OptionValue::Choice("webrtc".to_owned()))
        );
        assert_eq!(values.get("splitPenalty"), Some(&OptionValue::Number(0.0)));
    }

    #[test]
    fn alass_split_penalty_below_3_falls_back_to_the_default() {
        let alass = engine("alass").unwrap();
        for (stored_penalty, expected) in [(0.0, 7.0), (1.0, 7.0), (2.0, 7.0), (3.0, 3.0)] {
            let mut stored = OptionValues::new();
            stored.insert(
                "splitPenalty".to_owned(),
                OptionValue::Number(stored_penalty),
            );
            let values = resolved_values(alass, Some(&stored));
            assert_eq!(
                values.get("splitPenalty"),
                Some(&OptionValue::Number(expected)),
                "stored {stored_penalty}"
            );
        }
    }

    #[test]
    fn stored_values_are_checked_against_the_options() {
        let alass = engine("alass").unwrap();
        let mut stored = OptionValues::new();
        stored.insert("splitPenalty".to_owned(), OptionValue::Number(5000.0));
        stored.insert("noSplit".to_owned(), OptionValue::Toggle(true));
        stored.insert("guessFps".to_owned(), OptionValue::Number(1.0));
        stored.insert("gone".to_owned(), OptionValue::Toggle(true));
        let values = resolved_values(alass, Some(&stored));
        assert_eq!(values.get("splitPenalty"), Some(&OptionValue::Number(7.0)));
        assert_eq!(values.get("noSplit"), Some(&OptionValue::Toggle(true)));
        assert_eq!(values.get("guessFps"), Some(&OptionValue::Toggle(true)));
        assert!(!values.contains_key("gone"));
        let settings = SyncSettings {
            engine: "nothing".to_owned(),
            ..SyncSettings::default()
        }
        .checked();
        // An unknown engine falls back to the default, LAPSE since D121.
        assert_eq!(settings.engine, "lapse");
        assert_eq!(settings.values(alass), resolved_values(alass, None));
    }

    #[test]
    fn visual_sync_starts_on_the_fifth_lines_unless_set_and_within_its_range() {
        // Saved before the setting (D105 addendum): the 5th and the 5th from the end.
        let before: SyncSettings =
            serde_json::from_str(r#"{"engine":"alass","rejectImplausible":true}"#).unwrap();
        assert_eq!(
            before.visual_lines,
            VisualLines {
                from_start: 5,
                from_end: 5
            }
        );
        let checked = SyncSettings {
            visual_lines: VisualLines {
                from_start: 0,
                from_end: 500,
            },
            ..SyncSettings::default()
        }
        .checked();
        assert_eq!(
            checked.visual_lines,
            VisualLines {
                from_start: 1,
                from_end: VISUAL_LINE_MAX
            }
        );
    }

    #[test]
    fn play_and_back_plays_two_seconds_per_scene_unless_set_in_half_seconds_within_its_range() {
        // Saved before the setting (D106): 2 s for both scenes.
        let before: SyncSettings = serde_json::from_str(r#"{"engine":"alass"}"#).unwrap();
        assert_eq!(
            (before.visual_play_a_ms, before.visual_play_b_ms),
            (2000, 2000)
        );
        // Saved with one length for both (D106): scene A keeps it, B starts at 2 s (addendum).
        let one: SyncSettings =
            serde_json::from_str(r#"{"engine":"alass","visualPlayMs":3500}"#).unwrap();
        assert_eq!((one.visual_play_a_ms, one.visual_play_b_ms), (3500, 2000));
        let with = |a: u32, b: u32| {
            let checked = SyncSettings {
                visual_play_a_ms: a,
                visual_play_b_ms: b,
                ..SyncSettings::default()
            }
            .checked();
            (checked.visual_play_a_ms, checked.visual_play_b_ms)
        };
        assert_eq!(with(2600, 2750), (2500, 3000));
        assert_eq!(with(0, 60_000), (VISUAL_PLAY_MIN_MS, VISUAL_PLAY_MAX_MS));
    }

    #[test]
    fn every_engine_description_is_complete() {
        for engine in ENGINES {
            assert!(!engine.summary.is_empty(), "{}", engine.id);
            let options = (engine.options)();
            let defaults = resolved_values(engine, None);
            assert_eq!(defaults.len(), options.len(), "{}", engine.id);
            for option in options {
                if let OptionKind::Number {
                    min,
                    max,
                    default,
                    step,
                } = option.kind
                {
                    assert!(
                        min <= default && default <= max && step > 0.0,
                        "{}",
                        option.key
                    );
                }
                if let OptionKind::Choice { choices, default } = &option.kind {
                    assert!(
                        choices.iter().any(|c| &c.value == default),
                        "{}",
                        option.key
                    );
                }
            }
        }
    }

    #[test]
    fn the_copy_is_read_in_its_character_set() {
        assert_eq!(
            decode(b"\xEF\xBB\xBFGr\xC3\xBC\xC3\x9Fe", Some("UTF-8")),
            "Grüße"
        );
        assert_eq!(
            decode(b"Gr\xFC\xDFe \x80 \x93x\x94", Some("windows-1252")),
            "Grüße € “x”"
        );
        assert_eq!(decode(&[0xFF, 0xFE, b'H', 0, b'i', 0], None), "Hi");
        assert_eq!(decode(&[0xFE, 0xFF, 0, b'H', 0, b'i'], None), "Hi");
    }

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
    fn ffsubsync_progress_reads_its_bar() {
        assert_eq!(
            ffsubsync_progress(" 45%|####5     | 97/215.0 [00:00<00:00, 1723.57it/s]"),
            Some(0.45)
        );
        assert_eq!(
            ffsubsync_progress("100%|##########| 215.0/215.0 [00:00<00:00]"),
            Some(1.0)
        );
        assert_eq!(ffsubsync_progress("INFO     computing alignments..."), None);
    }

    /// A tools folder with empty stand-ins for Python and ffmpeg, enough to build the commands.
    fn fake_tools(name: &str) -> (PathBuf, ToolLocator) {
        let root =
            std::env::temp_dir().join(format!("muxo-test-engines-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let ffmpeg = root.join("tools").join("ffmpeg").join("bin");
        fs::create_dir_all(&ffmpeg).unwrap();
        fs::write(ffmpeg.join(platform::executable_name("ffmpeg")), "").unwrap();
        // Muxo's Python is the one tools/python/current.txt names (D69).
        let python = python_env::python_in(&root.join("tools").join("python").join("test"));
        fs::create_dir_all(python.parent().unwrap()).unwrap();
        fs::write(&python, "").unwrap();
        fs::write(
            root.join("tools").join("python").join("current.txt"),
            "test
",
        )
        .unwrap();
        let locator = ToolLocator::new(vec![root.clone()]);
        // Chosen for their packages, so a MUXO_FFMPEG or MUXO_PYTHON of the test run does not win
        // over the stand-ins (D30).
        let folder = |path: &Path| Some(path.to_string_lossy().into_owned());
        locator.set_folders(tools::ToolFolders {
            ffmpeg: folder(&ffmpeg),
            python: python.parent().and_then(folder),
            ..Default::default()
        });
        (root, locator)
    }

    fn args_of(command: &EngineCommand) -> Vec<String> {
        command
            .args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn the_python_engines_run_their_entry_point_with_the_options() {
        let (root, locator) = fake_tools("commands");
        let input = EngineInput {
            reference: Path::new("audio.wav"),
            subtitle: Path::new("input.srt"),
            output: Path::new("output.srt"),
            tools: &locator,
        };
        let ffmpeg_dir = root.join("tools").join("ffmpeg").join("bin");

        let ffsubsync = engine("ffsubsync").unwrap();
        let mut values = resolved_values(ffsubsync, None);
        let command = (ffsubsync.command)(&input, &values).unwrap();
        assert!(
            command
                .program
                .starts_with(root.join("tools").join("python"))
        );
        let args = args_of(&command);
        assert_eq!(args[0], "-c");
        assert!(args[1].contains("from ffsubsync import main"));
        assert_eq!(
            args[2..],
            [
                "audio.wav".to_owned(),
                "-i".to_owned(),
                "input.srt".to_owned(),
                "-o".to_owned(),
                "output.srt".to_owned(),
                "--ffmpeg-path".to_owned(),
                ffmpeg_dir.to_string_lossy().into_owned(),
                "--vad".to_owned(),
                "webrtc".to_owned(),
                "--max-offset-seconds".to_owned(),
                "120".to_owned(),
                "--gss".to_owned(),
            ]
        );
        assert!(
            command
                .env
                .iter()
                .any(|(k, v)| *k == "PYTHONNOUSERSITE" && v == "1")
        );
        values.insert("vad".to_owned(), OptionValue::Choice("auditok".to_owned()));
        values.insert("guessFps".to_owned(), OptionValue::Toggle(false));
        values.insert("fineFps".to_owned(), OptionValue::Toggle(false));
        let args = args_of(&(ffsubsync.command)(&input, &values).unwrap());
        assert!(args.contains(&"auditok".to_owned()));
        assert!(args.contains(&"--no-fix-framerate".to_owned()));
        assert!(!args.contains(&"--gss".to_owned()));
        // A split penalty above 0 splits; 0 (the default, checked above) adds nothing.
        values.insert("splitPenalty".to_owned(), OptionValue::Number(8.0));
        let args = args_of(&(ffsubsync.command)(&input, &values).unwrap());
        let at = args.iter().position(|a| a == "--split-penalty").unwrap();
        assert_eq!(args[at + 1], "8");

        let autosubsync = engine("autosubsync").unwrap();
        let mut values = resolved_values(autosubsync, None);
        values.insert("parallelism".to_owned(), OptionValue::Number(2.0));
        values.insert("guessFps".to_owned(), OptionValue::Toggle(false));
        let command = (autosubsync.command)(&input, &values).unwrap();
        let args = args_of(&command);
        assert!(args[1].contains("from autosubsync.main import cli_packaged"));
        assert_eq!(
            args[2..],
            [
                "audio.wav",
                "input.srt",
                "output.srt",
                "--max_shift_secs",
                "20",
                "--parallelism",
                "2",
                "--fixed_skew",
                "1",
            ]
            .map(str::to_owned)
        );
        // Its "ffmpeg" comes from the PATH: Muxo's own is first there.
        let path = command
            .env
            .iter()
            .find(|(k, _)| *k == "PATH")
            .map(|(_, v)| v.clone())
            .unwrap();
        assert_eq!(std::env::split_paths(&path).next(), Some(ffmpeg_dir));
        // Its steps come while it runs, not all at the end (D124).
        assert!(
            command
                .env
                .iter()
                .any(|(k, v)| *k == "PYTHONUNBUFFERED" && v == "1")
        );
        assert_eq!(autosubsync.doubt_exit_code, Some(1));
        let _ = fs::remove_dir_all(&root);
    }

    /// autosubsync's steps as autosubsync 1.0.2 prints them, at where each begins (D124).
    #[test]
    fn autosubsync_progress_reads_its_steps() {
        let steps = [
            (
                "Extracting audio using ffmpeg and reading subtitles...",
                0.0,
            ),
            (
                "computing features for 116653739 audio samples using 3 parallel process(es)",
                0.08,
            ),
            (
                "extracted features of size (145817, 50), performing speech detection",
                0.23,
            ),
            ("computing best fit with 145817 frames", 0.26),
            ("Fit complete. Performing resync, writing to out.srt", 1.0),
        ];
        for (line, at) in steps {
            assert_eq!(autosubsync_progress(line), Some(at), "{line}");
        }
        for line in [
            "max shift 20s, test increments 0.05s",
            "testing with skews: 1.0",
            "0.05\t0.511\t0.909\t1/1",
            "optimal shift: 0.15 seconds, skew: 1/1",
            "quality of fit: 0.909091, threshold 0.75",
            "success!",
            "WARNING: low quality of fit. Wrong subtitle file?",
        ] {
            assert_eq!(autosubsync_progress(line), None, "{line}");
        }
    }

    #[test]
    fn alass_runs_with_its_options() {
        let (root, locator) = fake_tools("alass");
        let alass = root.join("tools").join("alass");
        fs::create_dir_all(&alass).unwrap();
        fs::write(alass.join(platform::executable_name("alass-cli")), "").unwrap();
        let ffmpeg_dir = root.join("tools").join("ffmpeg").join("bin");
        fs::write(ffmpeg_dir.join(platform::executable_name("ffprobe")), "").unwrap();
        let input = EngineInput {
            reference: Path::new("audio.wav"),
            subtitle: Path::new("input.srt"),
            output: Path::new("output.srt"),
            tools: &locator,
        };
        let engine = engine("alass").unwrap();

        // The defaults are alass's own: only the files.
        let mut values = resolved_values(engine, None);
        let command = (engine.command)(&input, &values).unwrap();
        assert_eq!(
            args_of(&command),
            ["audio.wav", "input.srt", "output.srt"].map(str::to_owned)
        );
        assert!(command.env.iter().any(|(k, _)| *k == "ALASS_FFMPEG_PATH"));

        // Speed optimization off is `-O 0`; the files stay last.
        values.insert("speedOptimization".to_owned(), OptionValue::Toggle(false));
        values.insert("splitPenalty".to_owned(), OptionValue::Number(12.0));
        let args = args_of(&(engine.command)(&input, &values).unwrap());
        assert_eq!(
            args,
            [
                "--split-penalty",
                "12",
                "--speed-optimization",
                "0",
                "audio.wav",
                "input.srt",
                "output.srt"
            ]
            .map(str::to_owned)
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn lapse_is_the_default_and_a_saved_engine_stays() {
        assert_eq!(ENGINES[0].id, "lapse");
        assert_eq!(SyncSettings::default().engine, "lapse");
        let saved: SyncSettings = serde_json::from_str(r#"{"engine":"alass"}"#).unwrap();
        assert_eq!(saved.checked().engine, "alass");
    }

    #[test]
    fn lapse_runs_on_the_work_copy_with_its_options() {
        let (root, locator) = fake_tools("lapse");
        let lapse = root.join("tools").join("lapse");
        fs::create_dir_all(&lapse).unwrap();
        fs::write(lapse.join(platform::executable_name("lapse")), "").unwrap();
        // Chosen for its package, so a MUXO_LAPSE of the test run does not win (D30).
        locator.set_folders(tools::ToolFolders {
            lapse: Some(lapse.to_string_lossy().into_owned()),
            ..locator.folders()
        });
        let input = EngineInput {
            reference: Path::new("audio.wav"),
            subtitle: Path::new("input.srt"),
            output: Path::new("output.srt"),
            tools: &locator,
        };
        let engine = engine("lapse").unwrap();

        // The default confidence is LAPSE's own: not passed.
        let mut values = resolved_values(engine, None);
        assert_eq!(values.get("confidence"), Some(&OptionValue::Number(8.0)));
        let command = (engine.command)(&input, &values).unwrap();
        assert!(command.program.starts_with(&lapse));
        let files = [
            "audio.wav",
            "input.srt",
            "--output",
            "output.srt",
            "--no-backup",
            "--no-cache",
        ]
        .map(str::to_owned);
        assert_eq!(args_of(&command), files);
        assert!(
            command
                .env
                .iter()
                .any(|(k, v)| *k == "LAPSE_PROGRESS" && v == "1")
        );

        values.insert("confidence".to_owned(), OptionValue::Number(4.0));
        let args = args_of(&(engine.command)(&input, &values).unwrap());
        assert_eq!(args[..files.len()], files);
        assert_eq!(
            args[files.len()..],
            ["--confidence", "4"].map(str::to_owned)
        );

        // "Unsure" and "nothing" exit with 3 and write `output.lapse-unsure.srt` instead.
        assert_eq!(engine.doubt_exit_code, Some(3));
        assert_eq!(
            Path::new("work/output.srt").with_extension(engine.doubt_extension.unwrap()),
            Path::new("work/output.lapse-unsure.srt")
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn lapse_progress_fills_the_bar_while_listening_and_then_holds() {
        assert_eq!(lapse_progress("Listening to the audio 2%"), Some(0.012));
        assert_eq!(lapse_progress("Listening to the audio 100%"), Some(0.6));
        // Later steps start again at 0 % and may come twice: the bar does not go back.
        assert_eq!(lapse_progress("Checking the file in slices 12%"), Some(0.6));
        assert_eq!(lapse_progress("Looking for cuts 91%\r"), Some(0.6));
        assert_eq!(
            lapse_progress("Lining up 1322 cues against 1086 stretches"),
            None
        );
        assert_eq!(
            lapse_progress("Only 5 cues in a.srt, that is not enough."),
            None
        );
        assert_eq!(lapse_progress("150%"), None);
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

    /// An empty folder for one test.
    fn audio_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("muxo-test-audio-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// `name` in `dir` with `size` bytes, last used `hours_ago`.
    fn kept(dir: &Path, name: &str, size: usize, hours_ago: u64) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, vec![0u8; size]).unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(SystemTime::now() - Duration::from_secs(hours_ago * 3600))
            .unwrap();
        path
    }

    fn names_in(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn keeping_audio_until_done_is_the_default_within_its_limit() {
        // Settings saved before D122: until done, 5 GB.
        let before: SyncSettings = serde_json::from_str(r#"{"engine":"alass"}"#).unwrap();
        assert_eq!(before.keep_audio, AudioKeeping::default());
        assert_eq!(
            AudioKeeping::default(),
            AudioKeeping {
                until: KeepAudio::UntilDone,
                limit_gb: 5
            }
        );
        let saved: SyncSettings = serde_json::from_str(
            r#"{"engine":"alass","keepAudio":{"until":"untilClosed","limitGb":0}}"#,
        )
        .unwrap();
        let checked = saved.checked();
        assert_eq!(checked.keep_audio.until, KeepAudio::UntilClosed);
        assert_eq!(checked.keep_audio.limit_gb, AUDIO_LIMIT_MIN_GB);
        let huge = SyncSettings {
            keep_audio: AudioKeeping {
                until: KeepAudio::UntilDone,
                limit_gb: 100_000,
            },
            ..SyncSettings::default()
        }
        .checked();
        assert_eq!(huge.keep_audio.limit_gb, AUDIO_LIMIT_MAX_GB);
    }

    #[test]
    fn until_done_keeps_the_last_used_audio_that_fits_into_the_limit() {
        let dir = audio_dir("limit");
        kept(&dir, "a-1.wav", 40, 4);
        kept(&dir, "b-1.wav", 40, 3);
        kept(&dir, "c-1.wav", 40, 2);
        kept(&dir, "d-1.wav.muxo-part", 500, 0);
        let current = kept(&dir, "e-1.wav", 30, 0);
        // 30 + 40 (c) + 40 (b) = 110 fit into 120; a would make 150.
        prune_audio_to(&dir, &current, KeepAudio::UntilDone, 120);
        assert_eq!(
            names_in(&dir),
            ["b-1.wav", "c-1.wav", "d-1.wav.muxo-part", "e-1.wav"]
        );
        // The one in use stays, even alone above the limit; a part being written is not counted.
        prune_audio_to(&dir, &current, KeepAudio::UntilDone, 10);
        assert_eq!(names_in(&dir), ["d-1.wav.muxo-part", "e-1.wav"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_done_or_removed_file_takes_all_its_audio_and_only_its_own() {
        let dir = audio_dir("forget");
        let film = Path::new("/media/Film.mkv");
        let other = Path::new("/media/Other.mkv");
        let ours = file_cache::video_key(film);
        let theirs = file_cache::video_key(other);
        assert_ne!(ours, theirs);
        kept(&dir, &format!("{ours}-track1.wav"), 1, 0);
        kept(&dir, &format!("{ours}-track2.wav"), 1, 0);
        kept(&dir, &format!("{ours}-track3.wav.muxo-part"), 1, 0);
        kept(&dir, &format!("{theirs}-track1.wav"), 1, 0);
        assert_eq!(forget_audio(&dir, film), 2);
        assert_eq!(
            names_in(&dir),
            [
                format!("{ours}-track3.wav.muxo-part"),
                format!("{theirs}-track1.wav")
            ]
        );
        assert_eq!(forget_audio(&dir.join("missing"), film), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn at_the_start_only_audio_of_open_files_stays() {
        let dir = audio_dir("start");
        let open = PathBuf::from("/media/Open.mkv");
        let done = PathBuf::from("/media/Done.mkv");
        let key = |video: &Path| file_cache::video_key(video);
        kept(&dir, &format!("{}-t.wav", key(&open)), 1, 0);
        kept(&dir, &format!("{}-t.wav.muxo-part", key(&open)), 1, 0);
        kept(&dir, &format!("{}-t.wav", key(&done)), 1, 0);
        // Named before D122, without the video's part.
        kept(&dir, "0123456789abcdef01234567.wav", 1, 0);
        assert_eq!(keep_audio_of(&dir, std::slice::from_ref(&open)), 3);
        assert_eq!(names_in(&dir), [format!("{}-t.wav", key(&open))]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_python_names_the_package() {
        let empty = std::env::temp_dir().join("muxo-test-no-tools");
        let locator = ToolLocator::new(vec![empty.clone()]);
        // An empty folder chosen for Python, so a MUXO_PYTHON of the test run does not find one.
        locator.set_folders(tools::ToolFolders {
            python: Some(empty.join("python").to_string_lossy().into_owned()),
            ..Default::default()
        });
        let infos = engine_infos(&locator, false);
        let ffsubsync = infos.iter().find(|e| e.id == "ffsubsync").unwrap();
        assert_eq!(
            ffsubsync.missing.as_deref(),
            Some("ffsubsync needs \"Python (sync engines)\"; install it in the Tools view.")
        );
    }

    #[test]
    fn silero_is_offered_and_used_only_when_usable() {
        let locator = ToolLocator::new(vec![std::env::temp_dir().join("muxo-test-no-tools")]);
        let vad_choices = |silero: bool| -> Vec<String> {
            let infos = engine_infos(&locator, silero);
            let ffsubsync = infos.iter().find(|e| e.id == "ffsubsync").unwrap();
            let vad = ffsubsync.options.iter().find(|o| o.key == "vad").unwrap();
            match &vad.kind {
                OptionKind::Choice { choices, .. } => {
                    choices.iter().map(|c| c.value.clone()).collect()
                }
                other => panic!("{other:?}"),
            }
        };
        // Only ffsubsync shows silero's switch, whether silero is usable or not.
        for silero in [false, true] {
            let using: Vec<String> = engine_infos(&locator, silero)
                .into_iter()
                .filter(|e| e.uses_silero)
                .map(|e| e.id)
                .collect();
            assert_eq!(using, ["ffsubsync"], "silero usable: {silero}");
        }
        assert_eq!(vad_choices(false), ["webrtc", "auditok"]);
        assert_eq!(
            vad_choices(true),
            [
                "webrtc",
                "auditok",
                "silero",
                "fused",
                "fused:weighted",
                "fused:intersection",
                "fused:union"
            ]
        );

        // A stored "silero" is kept as a setting, but a run without silero takes WebRTC.
        let ffsubsync = engine("ffsubsync").unwrap();
        let mut stored = resolved_values(ffsubsync, None);
        stored.insert("vad".to_owned(), OptionValue::Choice("silero".to_owned()));
        assert_eq!(resolved_values(ffsubsync, Some(&stored)), stored);
        let run = usable_values(ffsubsync, stored.clone(), false);
        assert_eq!(
            run.get("vad"),
            Some(&OptionValue::Choice("webrtc".to_owned()))
        );
        assert_eq!(usable_values(ffsubsync, stored.clone(), true), stored);

        // A fused detection needs silero as well.
        stored.insert(
            "vad".to_owned(),
            OptionValue::Choice("fused:union".to_owned()),
        );
        assert_eq!(resolved_values(ffsubsync, Some(&stored)), stored);
        assert_eq!(
            usable_values(ffsubsync, stored.clone(), false).get("vad"),
            Some(&OptionValue::Choice("webrtc".to_owned()))
        );
        assert_eq!(usable_values(ffsubsync, stored.clone(), true), stored);

        // Without Muxo's Python silero cannot be set up, and says why.
        let status = silero_status(&locator, true);
        assert!(!status.installed && !status.usable());
        assert!(
            status
                .unavailable
                .unwrap()
                .contains("Python (sync engines)")
        );
    }
}
