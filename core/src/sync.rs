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
use std::time::Duration;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::jobs::{JobContext, JobKind};
use crate::library::{self, FileStatus, Library, LibrarySnapshot};
use crate::mkvmerge::{Track, TrackKind};
use crate::platform;
use crate::subtitles::{drift, srt};
use crate::tools::{self, ToolLocator, ToolPackage};

pub const JOB_KIND: &str = "subtitle-sync";

/// Cutting the audio out reads the whole file, also over a network.
const AUDIO_TIMEOUT: Duration = Duration::from_secs(2 * 60 * 60);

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
    /// Things worth knowing when choosing it, shown in the dialog.
    pub notes: &'static [&'static str],
    pub options: fn() -> Vec<EngineOption>,
    /// The engine reports a progress Muxo can read.
    pub reports_progress: bool,
    pub command: fn(&EngineInput<'_>, &OptionValues) -> Result<EngineCommand, AppError>,
    /// The progress (0 to 1) in a line the engine printed, if it has one.
    pub progress: fn(&str) -> Option<f64>,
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
            OptionKind::Number {
                min: 0.0,
                max: 1000.0,
                step: 1.0,
                default: 7.0,
            },
        ),
        option(
            "noSplit",
            "Without splits",
            Some("One shift for all cues; much faster."),
            OptionKind::Toggle { default: false },
        ),
        option(
            "guessFps",
            "Guess frame rate",
            Some("Corrects subtitles made for another frame rate (e.g. 25 vs 23.976)."),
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

/// The engines Muxo offers, in the order of the settings; the first is the default.
pub const ENGINES: &[Engine] = &[Engine {
    id: "alass",
    name: "alass",
    license: "GPL-3.0",
    package: ToolPackage::Alass,
    notes: &[],
    options: alass_options,
    reports_progress: true,
    command: alass_command,
    progress: alass_progress,
    program: tools::ALASS,
}];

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
    pub notes: Vec<String>,
    pub options: Vec<EngineOption>,
    pub reports_progress: bool,
    /// `None`: ready; else why not (e.g. "alass is not installed").
    pub missing: Option<String>,
}

pub fn engine_infos(locator: &ToolLocator) -> Vec<EngineInfo> {
    ENGINES
        .iter()
        .map(|engine| EngineInfo {
            id: engine.id.to_owned(),
            name: engine.name.to_owned(),
            license: engine.license.to_owned(),
            package: engine.package,
            notes: engine.notes.iter().map(|n| (*n).to_owned()).collect(),
            options: (engine.options)(),
            reports_progress: engine.reports_progress,
            missing: locator.find(&engine.program).err().map(|_| {
                format!(
                    "{} is not installed; install it in the Tools view.",
                    engine.name
                )
            }),
        })
        .collect()
}

// --- Settings --------------------------------------------------------------------------------------

/// The sync settings (Settings › Subtitle files › Sync): the engine chosen by default, the check,
/// and the options of every engine by its id, so a new engine needs no migration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct SyncSettings {
    pub engine: String,
    /// Keep the subtitle as it was when the cues moved unevenly (as in the old app).
    pub reject_implausible: bool,
    pub options: BTreeMap<String, OptionValues>,
}

impl Default for SyncSettings {
    fn default() -> Self {
        SyncSettings {
            engine: ENGINES[0].id.to_owned(),
            reject_implausible: true,
            options: BTreeMap::new(),
        }
    }
}

impl SyncSettings {
    /// The settings with an unknown engine replaced by the default and every value checked.
    pub fn checked(mut self) -> SyncSettings {
        if engine(&self.engine).is_err() {
            self.engine = ENGINES[0].id.to_owned();
        }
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

    progress(Some(0.0), "Cutting out the audio…");
    let ffmpeg = locator.find(&tools::FFMPEG)?;
    let wav = input.work_dir.join("audio.wav");
    let map = format!("0:{}", input.audio_id);
    let output = platform::run_cancellable(
        &ffmpeg,
        [
            "-nostdin".as_ref(),
            "-v".as_ref(),
            "error".as_ref(),
            "-y".as_ref(),
            "-i".as_ref(),
            input.video.as_os_str(),
            "-map".as_ref(),
            map.as_ref(),
            "-vn".as_ref(),
            "-ac".as_ref(),
            "1".as_ref(),
            "-ar".as_ref(),
            "16000".as_ref(),
            "-c:a".as_ref(),
            "pcm_s16le".as_ref(),
            wav.as_os_str(),
        ],
        AUDIO_TIMEOUT,
        cancel,
    )?;
    if output.exit_code != Some(0) || !wav.is_file() {
        return Err(AppError::ToolFailed(format!(
            "ffmpeg could not cut out audio track {}: {}",
            input.audio_id,
            output.messages()
        )));
    }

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
    progress(Some(0.1), &format!("Syncing with {name}…"));
    let env: Vec<(&str, &std::ffi::OsStr)> = command
        .env
        .iter()
        .map(|(key, value)| (*key, value.as_os_str()))
        .collect();
    let ran =
        platform::run_streaming_with(&command.program, &command.args, &env, cancel, |line| {
            if let Some(done) = (engine.progress)(line) {
                progress(
                    Some(0.1 + 0.85 * done),
                    &format!("Syncing with {name}… {:.0} %", done * 100.0),
                );
            }
        })?;
    if ran.exit_code != Some(0) || !synced.is_file() {
        return Err(AppError::ToolFailed(format!(
            "{name} could not sync the subtitle: {}",
            ran.messages()
        )));
    }

    let text =
        String::from_utf8_lossy(&fs::read(&synced).map_err(|e| io(&synced, e))?).into_owned();
    let after = srt::parse(&text);
    let verdict = drift::evaluate(&cues, &after, reject_implausible);
    if !verdict.applied {
        return Ok(SyncOutcome {
            applied: false,
            offset_ms: verdict.offset_ms,
            spread_ms: verdict.spread_ms,
            cues: after.len(),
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
    })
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
    pub audio_track_id: u32,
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
}

/// The added subtitle `track_id` of `tracks` and its copy, and that `audio_id` is an audio track
/// of the file itself; else why not.
pub fn check_tracks(tracks: &[Track], track_id: u32, audio_id: u32) -> Result<&Track, AppError> {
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
        let message = if outcome.applied {
            match outcome.offset_ms {
                Some(ms) => format!(
                    "Synced {subtitle_name} of {file_name} with {}: shifted by {}.",
                    engine.name,
                    shift_words(ms)
                ),
                None => format!(
                    "Synced {subtitle_name} of {file_name} with {}.",
                    engine.name
                ),
            }
        } else {
            format!(
                "Not applied: {} moved the cues of {subtitle_name} unevenly{}, so the subtitle \
                 stays as it was. Turn off \"Reject implausible sync\" to take such a result.",
                engine.name,
                outcome
                    .spread_ms
                    .map(|s| format!(" (by up to {:.1} s apart)", s as f64 / 1000.0))
                    .unwrap_or_default()
            )
        };
        context.progress(Some(1.0), &message)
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
        assert_eq!(settings.engine, "alass");
        assert_eq!(settings.values(alass), resolved_values(alass, None));
    }

    #[test]
    fn every_engine_description_is_complete() {
        for engine in ENGINES {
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
    fn shifts_read_with_a_sign() {
        assert_eq!(shift_words(1234), "+1.2 s");
        assert_eq!(shift_words(-500), "−0.5 s");
    }
}
