//! The sync engines as descriptions: options, command line, progress; and what is installed.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::platform;
use crate::python_env;
use crate::tools::{self, ToolLocator, ToolPackage};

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

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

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
