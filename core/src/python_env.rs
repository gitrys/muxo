//! Muxo's own Python for the sync engines ffsubsync and autosubsync (D69, issue #11 part 3b): a
//! python-build-standalone build (the same Python on Windows and Linux, relocatable, with pip)
//! below `tools/python/`, the engines installed into it with pip.
//!
//! Each installation goes into a folder of its own, `tools/python/<version>-<time>/`, and the file
//! `tools/python/current.txt` names the one in use. Installing and updating are one job (D67):
//! look up the newest Python 3.12 build and GitHub's SHA-256 of it → download → verify → unpack
//! into the new folder (only files, folders and links that stay inside) → `pip install` the engines
//! → probe (the version, and that both engines import) → point `current.txt` at the new folder
//! (one file replaced in one step) → delete the previous folder. Until the pointer moves, the
//! previous Python stays in use; a failed or cancelled installation only leaves a folder that the
//! next one deletes. Folders are never renamed: Windows refuses that for a folder with subfolders
//! while some other program watches them (seen in the project folder, D69). An update installs
//! anew, so it also brings the engines this Muxo names.
//!
//! The Python archive comes over the hosts of [`crate::tool_install::ALLOWED_HOSTS`] (GitHub, like
//! alass); pip loads the engines from PyPI and takes only the versions and files of Muxo's lock
//! files (`core/python/*.txt`, D252).

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use flate2::read::GzDecoder;
use serde::Deserialize;

use crate::AppError;
use crate::jobs::{JobContext, JobKind, JobManager, Lane};
use crate::platform::{self, Streams, Tool, ToolSource};
use crate::tool_install::{self, InstallEnv, Release};
use crate::tools::{self, Program, ToolLocator, ToolPackage, VersionStyle};
use crate::whole_file;

/// The release list of python-build-standalone (astral-sh, MPL-2.0).
pub const LATEST_URL: &str =
    "https://api.github.com/repos/astral-sh/python-build-standalone/releases/latest";
/// The Python line Muxo installs; ffsubsync's and autosubsync's dependencies have wheels for it.
pub const MINOR: &str = "3.12";
/// The engines in the environment (both MIT).
pub const ENGINE_PACKAGES: &[&str] = &["ffsubsync", "autosubsync"];

/// What pip may install for one step: every package with its version and the SHA-256 of its files,
/// so an installation is the same everywhere and a changed file on PyPI is refused (D252). Written
/// by the `uv` command at the top of the file, from the `.in` file beside it.
struct Lock {
    name: &'static str,
    text: &'static str,
}

/// Builds the packages of [`ENGINES`] that PyPI has only as source; otherwise pip would fetch the
/// newest setuptools for it, without a checksum.
const BUILD: Lock = Lock {
    name: "build",
    text: include_str!("../python/build.txt"),
};
const ENGINES: Lock = Lock {
    name: "engines",
    text: include_str!("../python/engines.txt"),
};

impl Lock {
    /// "name==version" of every package.
    fn packages(&self) -> impl Iterator<Item = &'static str> {
        self.text
            .lines()
            .filter(|line| !line.starts_with([' ', '#']))
            .filter_map(|line| line.split_whitespace().next())
    }
}

/// The folder below `tools/`, the pointer in it, the archive's top folder.
const FOLDER: &str = "python";
const CURRENT: &str = "current.txt";
const CURRENT_PART: &str = "current.txt.part";
const ARCHIVE_ROOT: &str = "python";
const PROBE_TIMEOUT: Duration = Duration::from_secs(120);
/// The last part of pip's output that goes into an error message.
const PIP_ERROR_CHARS: usize = 800;

/// The build's target for this system; `None` where Muxo has no Python to offer.
fn target() -> Option<&'static str> {
    if cfg!(all(windows, target_arch = "x86_64")) {
        Some("x86_64-pc-windows-msvc")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("x86_64-unknown-linux-gnu")
    } else {
        None
    }
}

/// The program inside an environment folder (`python.exe`, `bin/python3`).
pub fn python_in(root: &Path) -> PathBuf {
    let file = platform::executable_name(tools::PYTHON.name);
    if cfg!(windows) {
        root.join(file)
    } else {
        root.join("bin").join(file)
    }
}

/// The environment folder of a Python program (`<env>/python.exe`, `<env>/bin/python3`).
pub fn env_root(python: &Path) -> Option<PathBuf> {
    let parent = python.parent()?;
    if cfg!(windows) {
        Some(parent.to_path_buf())
    } else {
        parent.parent().map(Path::to_path_buf)
    }
}

/// Environment variables for every run of Muxo's Python: no packages from the user's own
/// site-packages, none from the working directory (`-c` and `-m` would put it first on
/// `sys.path`), no pip configuration of the user's, UTF-8 output (ffsubsync prints with `rich`),
/// and torch's cache inside the environment (silero, D70) instead of the user's home.
pub fn run_env(python: &Path) -> Vec<(&'static str, OsString)> {
    let mut vars: Vec<(&'static str, OsString)> = vec![
        ("PYTHONNOUSERSITE", "1".into()),
        ("PYTHONSAFEPATH", "1".into()),
        ("PYTHONUTF8", "1".into()),
        ("PYTHONIOENCODING", "utf-8".into()),
        ("PIP_CONFIG_FILE", platform::NULL_DEVICE.into()),
    ];
    if let Some(root) = env_root(python) {
        vars.push(("TORCH_HOME", root.join(TORCH_HOME).into_os_string()));
    }
    vars
}

/// Runs `pip install` for the packages of `lock` in the environment of `python`; `on_collect`
/// hears each package ("rich 15.0.0") with the share collected so far. `what` names them in the
/// error. The lock file stays in the environment and tells what was installed.
fn pip_install(
    python: &Path,
    lock: &Lock,
    index: Option<&str>,
    what: &str,
    cancel: &AtomicBool,
    mut on_collect: impl FnMut(f64, &str),
) -> Result<(), AppError> {
    let root = env_root(python)
        .ok_or_else(|| AppError::Internal(format!("{} has no folder.", python.display())))?;
    let file = root.join(format!("muxo-{}.txt", lock.name));
    whole_file::write(&file, lock.text)?;
    let mut args: Vec<OsString> = [
        "-m",
        "pip",
        "install",
        "--disable-pip-version-check",
        "--no-input",
        "--no-cache-dir",
        "--no-warn-script-location",
        "--require-hashes",
        "--no-build-isolation",
        "-r",
    ]
    .iter()
    .map(OsString::from)
    .collect();
    args.push(file.into_os_string());
    if let Some(index) = index {
        args.extend(["--extra-index-url".into(), index.into()]);
    }
    let vars = run_env(python);
    let vars: Vec<(&str, &std::ffi::OsStr)> =
        vars.iter().map(|(k, v)| (*k, v.as_os_str())).collect();
    let total = lock.packages().count().max(1) as f64;
    let mut collected = 0.0_f64;
    let pip = platform::run_streaming_with(
        python,
        &args,
        &vars,
        Streams::StdoutAndStderr,
        Some(cancel),
        |line| {
            if let Some(package) = line.trim().strip_prefix("Collecting ") {
                collected += 1.0;
                // "rich==15.0.0 (from -r …)"
                let package = package.split_whitespace().next().unwrap_or_default();
                on_collect((collected / total).min(1.0), &package.replace("==", " "));
            }
        },
    )?;
    if pip.exit_code == Some(0) {
        Ok(())
    } else {
        Err(AppError::ToolFailed(format!(
            "pip could not install {what}. {}",
            tail(&pip.stderr, &pip.stdout)
        )))
    }
}

// --- silero (D70) -----------------------------------------------------------------------------------

/// The job that adds silero to Muxo's Python.
pub const SILERO_JOB_KIND: &str = "silero-install";
const SILERO_SUBJECT: &str = "silero";
/// PyTorch for the CPU: PyPI's Linux build would bring CUDA (several GB).
const TORCH_INDEX: &str = "https://download.pytorch.org/whl/cpu";
/// silero's model and code (MIT) from PyPI, with PyTorch.
const SILERO: Lock = Lock {
    name: "silero",
    text: include_str!("../python/silero.txt"),
};
/// torch's cache inside the environment, and the hub entry ffsubsync asks for.
const TORCH_HOME: &str = "torch";
const HUB_REPO: &str = "snakers4_silero-vad";
/// Muxo's answer to ffsubsync's `torch.hub.load`, with the adapter to silero's chunk size.
pub const SILERO_SHIM: &str = include_str!("silero_hubconf.py");
const SILERO_PROBE: &str = "import torch\n\
m, _ = torch.hub.load('snakers4/silero-vad', 'silero_vad', force_reload=False, onnx=False)\n\
for _ in range(8):\n    m(torch.zeros(480), 48000).item()\n\
print('silero ok')";

/// `<env>/torch/hub`.
fn hub_dir(python: &Path) -> Result<PathBuf, AppError> {
    env_root(python)
        .map(|root| root.join(TORCH_HOME).join("hub"))
        .ok_or_else(|| AppError::Internal(format!("{} has no folder.", python.display())))
}

/// The hub folders torch looks in: it asks GitHub for the default branch and falls back to the
/// cached `main` or `master` offline, so both answer.
fn shim_paths(hub: &Path) -> [PathBuf; 2] {
    ["main", "master"].map(|branch| hub.join(format!("{HUB_REPO}_{branch}")).join("hubconf.py"))
}

/// silero is set up for ffsubsync in the environment of `python`: Muxo's shim is in place, as this
/// Muxo writes it (written after the packages, so it marks a finished installation).
pub fn silero_ready(python: &Path) -> bool {
    hub_dir(python).is_ok_and(|hub| {
        shim_paths(&hub)
            .iter()
            .all(|path| fs::read_to_string(path).is_ok_and(|text| text == SILERO_SHIM))
    })
}

/// Adds PyTorch (CPU) and silero to the environment of `python` and sets up the shim; probes that
/// ffsubsync's way of loading it works. On error the shim is gone, so silero counts as missing.
pub fn install_silero(
    python: &Path,
    cancel: &AtomicBool,
    progress: &dyn Fn(Option<f64>, &str),
) -> Result<(), AppError> {
    let hub = hub_dir(python)?;
    progress(Some(0.0), "Installing PyTorch (CPU) and silero…");
    pip_install(
        python,
        &SILERO,
        Some(TORCH_INDEX),
        "PyTorch and silero",
        cancel,
        |done, package| {
            // The download of torch itself is the bulk.
            progress(
                Some(0.8 * done),
                &format!("Installing PyTorch (CPU) and silero… {package}"),
            );
        },
    )?;
    tool_install::check_cancel(cancel)?;

    progress(Some(0.85), "Setting up silero for ffsubsync…");
    let result = write_shim(&hub).and_then(|()| {
        progress(Some(0.9), "Testing silero…");
        probe_silero(python, cancel)
    });
    if result.is_err() {
        for path in shim_paths(&hub) {
            let _ = fs::remove_file(path);
        }
    }
    result
}

/// Writes the shim for both branches and marks the repository as trusted, so torch neither
/// downloads it nor asks on stdin.
fn write_shim(hub: &Path) -> Result<(), AppError> {
    for path in shim_paths(hub) {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(|e| tool_install::io_error(folder, e))?;
        }
        fs::write(&path, SILERO_SHIM).map_err(|e| tool_install::io_error(&path, e))?;
    }
    let trusted = hub.join("trusted_list");
    let list = fs::read_to_string(&trusted).unwrap_or_default();
    if !list.lines().any(|line| line.trim() == HUB_REPO) {
        let separator = if list.is_empty() || list.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        fs::write(&trusted, format!("{list}{separator}{HUB_REPO}\n"))
            .map_err(|e| tool_install::io_error(&trusted, e))?;
    }
    Ok(())
}

/// Loads silero the way ffsubsync does and runs it on ffsubsync's 10 ms windows.
fn probe_silero(python: &Path, cancel: &AtomicBool) -> Result<(), AppError> {
    let vars = run_env(python);
    let vars: Vec<(&str, &std::ffi::OsStr)> =
        vars.iter().map(|(k, v)| (*k, v.as_os_str())).collect();
    let output = platform::run_streaming_with(
        python,
        ["-c", SILERO_PROBE],
        &vars,
        Streams::Stdout,
        Some(cancel),
        |_| {},
    )?;
    if output.exit_code == Some(0) && String::from_utf8_lossy(&output.stdout).contains("silero ok")
    {
        Ok(())
    } else {
        Err(AppError::ToolFailed(format!(
            "silero does not start for ffsubsync. {}",
            tail(&output.stderr, &output.stdout)
        )))
    }
}

/// Queues adding silero to Muxo's Python; refused while one is queued or running.
pub fn enqueue_silero(jobs: &JobManager) -> Result<u32, AppError> {
    if let Some(id) = jobs.find_active(SILERO_JOB_KIND, SILERO_SUBJECT)? {
        return Err(AppError::InvalidState(format!(
            "silero is already being installed (job {id})."
        )));
    }
    jobs.enqueue(
        SILERO_JOB_KIND,
        "Install silero for ffsubsync",
        Some(SILERO_SUBJECT),
        &serde_json::json!({}),
    )
}

/// The `silero-install` job kind (D70): adds PyTorch (CPU) and silero to Muxo's own Python.
pub struct SileroInstallKind {
    tools: Arc<ToolLocator>,
}

impl SileroInstallKind {
    pub fn new(tools: Arc<ToolLocator>) -> Self {
        SileroInstallKind { tools }
    }
}

/// Muxo's own Python, the one silero may be added to; else why not.
pub fn own_python(tools: &ToolLocator) -> Result<PathBuf, AppError> {
    let (python, source) = tools.locate(&tools::PYTHON).map_err(|_| {
        AppError::ToolNotFound(
            "silero needs \"Python (sync engines)\"; install it in the Tools view first."
                .to_owned(),
        )
    })?;
    if source == ToolSource::ToolsFolder {
        Ok(python)
    } else {
        Err(AppError::InvalidState(
            "silero is added only to Muxo's own Python (Tools view › Python (sync engines)), not \
             to one chosen in the settings or set by MUXO_PYTHON."
                .to_owned(),
        ))
    }
}

impl JobKind for SileroInstallKind {
    fn kind(&self) -> &'static str {
        SILERO_JOB_KIND
    }

    /// It replaces the Python environment the sync jobs run (D132).
    fn lane(&self) -> Lane {
        Lane::Exclusive
    }

    fn run(&self, _params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let python = own_python(&self.tools)?;
        if !silero_ready(&python) {
            let progress = |fraction: Option<f64>, message: &str| {
                if let Err(e) = context.progress(fraction, message) {
                    log::warn!("Storing the progress of job {} failed: {e}", context.id());
                }
            };
            install_silero(&python, context.cancel_flag(), &progress)?;
        }
        context.progress(Some(1.0), "silero is ready for ffsubsync.")
    }

    /// pip leaves either a package or none; without the shim silero counts as missing, and the
    /// next installation finishes it.
    fn recover(&self, _params: &serde_json::Value) -> Result<(), AppError> {
        Ok(())
    }
}

// --- Where it is ---------------------------------------------------------------------------------

/// Muxo's Python: `MUXO_PYTHON`, else the one `tools/python/current.txt` names below the roots.
/// Never one from the `PATH`, which would lack the engines.
pub fn locate(tool: &Tool, roots: &[PathBuf]) -> Result<(PathBuf, ToolSource), AppError> {
    if let Some(path) = std::env::var_os(tool.env_var).map(PathBuf::from)
        && path.is_file()
    {
        return Ok((path, ToolSource::EnvVar));
    }
    roots
        .iter()
        .find_map(|root| current_python(&root.join("tools").join(FOLDER)))
        .map(|path| (path, ToolSource::ToolsFolder))
        .ok_or_else(|| {
            AppError::ToolNotFound(format!(
                "Python for the sync engines was not found. Install it in the Tools view, or set \
                 {}.",
                tool.env_var
            ))
        })
}

/// The program of the environment `current.txt` in `python_dir` names, if it is there.
fn current_python(python_dir: &Path) -> Option<PathBuf> {
    let path = python_in(&python_dir.join(read_current(python_dir)?));
    path.is_file().then_some(path)
}

/// The folder name in `current.txt`; only a plain name counts.
fn read_current(python_dir: &Path) -> Option<String> {
    let text = fs::read_to_string(python_dir.join(CURRENT)).ok()?;
    let name = text.trim();
    let plain = !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', ':']);
    plain.then(|| name.to_owned())
}

/// Points `current.txt` at `name`, replacing the file in one step.
fn set_current(python_dir: &Path, name: &str) -> Result<(), AppError> {
    let part = python_dir.join(CURRENT_PART);
    fs::write(&part, format!("{name}\n")).map_err(|e| tool_install::io_error(&part, e))?;
    whole_file::take_place(&part, &python_dir.join(CURRENT))
}

/// Deletes what is not in use below `python_dir`: folders other than the current one (a previous
/// Python, or one an installation left when it failed or Muxo closed) and a half-written pointer.
/// Best effort: a folder that cannot go now goes next time.
pub fn clean_up(python_dir: &Path) {
    let current = read_current(python_dir);
    let Ok(entries) = fs::read_dir(python_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let result = if path.is_dir() {
            if current.as_deref() == Some(name.as_str()) {
                continue;
            }
            fs::remove_dir_all(&path)
        } else if name == CURRENT_PART {
            fs::remove_file(&path)
        } else {
            continue;
        };
        if let Err(e) = result {
            log::warn!("Removing {} failed: {e}", path.display());
        }
    }
}

/// What an installation that stopped half way left: nothing to put back (the pointer moves in one
/// step), only folders to delete. Returns false, as nothing was restored.
pub fn restore_pending(tools_root: &Path) -> Result<bool, AppError> {
    clean_up(&tools_root.join(FOLDER));
    Ok(false)
}

// --- Release ---------------------------------------------------------------------------------------

/// Looks up the newest Python 3.12 build for this system and its checksum.
pub fn latest_release(transport: &dyn tool_install::Transport) -> Result<Release, AppError> {
    let target = target().ok_or_else(|| {
        AppError::ToolFailed(
            "Muxo has no Python for the sync engines on this system (only for x86-64 Windows and \
             Linux)."
                .to_owned(),
        )
    })?;
    parse_latest(&transport.text(LATEST_URL)?, target)
}

/// The newest `cpython-3.12.<n>+<build>-<target>-install_only.tar.gz` in GitHub's answer for the
/// latest release, with GitHub's SHA-256 (`"digest": "sha256:…"`); without one, an error.
pub fn parse_latest(json: &str, target: &str) -> Result<Release, AppError> {
    #[derive(Deserialize)]
    struct Latest {
        assets: Vec<Asset>,
    }
    #[derive(Deserialize)]
    struct Asset {
        name: String,
        browser_download_url: String,
        digest: Option<String>,
    }
    let latest: Latest = serde_json::from_str(json).map_err(|e| {
        AppError::ToolFailed(format!(
            "The release list at {LATEST_URL} could not be read ({e}); the download source may \
             have changed."
        ))
    })?;
    let prefix = format!("cpython-{MINOR}.");
    let suffix = format!("-{target}-install_only.tar.gz");
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (patch, asset) = latest
        .assets
        .into_iter()
        .filter_map(|asset| {
            let rest = asset.name.strip_prefix(&prefix)?.strip_suffix(&suffix)?;
            let (patch, build) = rest.split_once('+')?;
            (digits(patch) && digits(build)).then_some(())?;
            Some((patch.parse::<u32>().ok()?, asset))
        })
        .max_by_key(|(patch, _)| *patch)
        .ok_or_else(|| {
            AppError::ToolFailed(format!(
                "The latest python-build-standalone release has no Python {MINOR} for this \
                 system ({target})."
            ))
        })?;
    let version = format!("{MINOR}.{patch}");
    let sha256 = asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .and_then(tool_install::parse_bare_sha256)
        .ok_or_else(|| {
            AppError::ToolFailed(format!(
                "Python {version} has no checksum to verify the download with, so Muxo does not \
                 install it."
            ))
        })?;
    Ok(Release {
        version,
        archive_url: asset.browser_download_url,
        archive_name: asset.name,
        sha256,
        binary: false,
    })
}

// --- Installation --------------------------------------------------------------------------------

/// Installs `release` with the engines. On error, the Python in use stays as it was.
pub fn install(release: &Release, env: &InstallEnv<'_>) -> Result<(), AppError> {
    let python_dir = env.tools_root.join(FOLDER);
    clean_up(&python_dir);
    let _ = fs::remove_dir_all(env.work_dir);
    fs::create_dir_all(env.work_dir).map_err(|e| tool_install::io_error(env.work_dir, e))?;
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default();
    let name = format!("{}-{millis}", release.version);
    // silero (D70) comes along into the new Python if the current one has it.
    let silero = current_python(&python_dir).is_some_and(|python| silero_ready(&python));
    let result = install_in(release, env, &python_dir, &name, silero);
    // Only the download lives here; failing to remove it changes nothing.
    let _ = fs::remove_dir_all(env.work_dir);
    // On success the previous Python goes; on failure the new folder does.
    clean_up(&python_dir);
    result
}

fn install_in(
    release: &Release,
    env: &InstallEnv<'_>,
    python_dir: &Path,
    name: &str,
    silero: bool,
) -> Result<(), AppError> {
    let display = ToolPackage::Python.display_name();
    let version = &release.version;
    // Download: 0 to 40 %.
    let archive = tool_install::download_verified(display, release, env, 0.4)?;

    (env.progress)(Some(0.44), "Unpacking Python…");
    let folder = python_dir.join(name);
    extract_tree(&archive, &folder, env.cancel)?;
    let python = python_in(&folder);

    // pip: 50 to 90 %, by the packages it collects.
    let engines = ENGINE_PACKAGES.join(" and ");
    (env.progress)(Some(0.5), &format!("Installing {engines}…"));
    let what = format!("{engines}; nothing was changed");
    pip_install(&python, &BUILD, None, &what, env.cancel, |_, _| {})?;
    pip_install(
        &python,
        &ENGINES,
        None,
        &what,
        env.cancel,
        |done, package| {
            (env.progress)(
                Some(0.5 + 0.35 * done),
                &format!("Installing {engines}… {package}"),
            );
        },
    )?;
    tool_install::check_cancel(env.cancel)?;

    (env.progress)(Some(0.92), "Testing the installed Python…");
    let program = Program {
        tool: tools::PYTHON,
        style: VersionStyle::Python,
    };
    let reported = tools::read_version(&program, &python)?;
    if reported.as_deref() != Some(version.as_str()) {
        return Err(AppError::ToolFailed(format!(
            "After installing, Python reports version {} instead of {version}; nothing was changed.",
            reported.as_deref().unwrap_or("none")
        )));
    }
    probe_engines(&python)?;
    tool_install::check_cancel(env.cancel)?;
    if silero {
        install_silero(&python, env.cancel, &|_, message| {
            (env.progress)(Some(0.94), message);
        })?;
    }

    (env.progress)(Some(0.97), &format!("Installing {display} {version}…"));
    set_current(python_dir, name)
}

/// The engines import in the environment at `python`; else why not.
pub fn probe_engines(python: &Path) -> Result<(), AppError> {
    let import = format!("import {}", ENGINE_PACKAGES.join(", "));
    let output = platform::run(python, ["-I", "-c", import.as_str()], PROBE_TIMEOUT)?;
    if output.exit_code == Some(0) {
        Ok(())
    } else {
        Err(AppError::ToolFailed(format!(
            "The sync engines do not start in the new Python; nothing was changed. {}",
            tail(&output.stderr, &output.stdout)
        )))
    }
}

/// The end of a program's output (the error is there), stderr first.
fn tail(stderr: &[u8], stdout: &[u8]) -> String {
    let text = String::from_utf8_lossy(if stderr.trim_ascii().is_empty() {
        stdout
    } else {
        stderr
    })
    .trim()
    .to_owned();
    let count = text.chars().count();
    if count <= PIP_ERROR_CHARS {
        return text;
    }
    let rest: String = text.chars().skip(count - PIP_ERROR_CHARS).collect();
    format!("… {rest}")
}

/// Unpacks the archive's `python/` folder into `destination`. Only files, folders and (on Linux)
/// links that stay inside are taken; anything else stops the unpacking. Returns the entries taken.
pub fn extract_tree(
    archive: &Path,
    destination: &Path,
    cancel: &AtomicBool,
) -> Result<usize, AppError> {
    let unreadable = |e: io::Error| {
        AppError::ToolFailed(format!(
            "The Python archive {} could not be read: {e}.",
            archive.display()
        ))
    };
    let file = File::open(archive).map_err(|e| tool_install::io_error(archive, e))?;
    let mut tar = tar::Archive::new(GzDecoder::new(BufReader::new(file)));
    fs::create_dir_all(destination).map_err(|e| tool_install::io_error(destination, e))?;
    let mut taken = 0;
    for entry in tar.entries().map_err(unreadable)? {
        tool_install::check_cancel(cancel)?;
        let mut entry = entry.map_err(unreadable)?;
        let path = entry.path().map_err(unreadable)?.into_owned();
        let Some(relative) = below_root(&path)? else {
            continue;
        };
        let target = destination.join(&relative);
        let parent_ready = |target: &Path| match target.parent() {
            Some(parent) => {
                fs::create_dir_all(parent).map_err(|e| tool_install::io_error(parent, e))
            }
            None => Ok(()),
        };
        match entry.header().entry_type() {
            tar::EntryType::Directory => {
                fs::create_dir_all(&target).map_err(|e| tool_install::io_error(&target, e))?;
            }
            tar::EntryType::Regular | tar::EntryType::Continuous => {
                parent_ready(&target)?;
                entry
                    .unpack(&target)
                    .map_err(|e| tool_install::io_error(&target, e))?;
            }
            tar::EntryType::Symlink if platform::SYMLINKS => {
                let points_to = entry
                    .link_name()
                    .map_err(unreadable)?
                    .ok_or_else(|| refused(&path, "a link without a target"))?;
                check_link(&relative, &points_to).map_err(|reason| refused(&path, &reason))?;
                parent_ready(&target)?;
                platform::make_symlink(&points_to, &target)
                    .map_err(|e| tool_install::io_error(&target, e))?;
            }
            other => {
                return Err(refused(&path, &format!("an entry of kind {other:?}")));
            }
        }
        taken += 1;
    }
    Ok(taken)
}

fn refused(path: &Path, what: &str) -> AppError {
    AppError::ToolFailed(format!(
        "The Python archive contains {what} ({}); nothing was installed.",
        path.display()
    ))
}

/// The part of an archive path below its `python/` folder; `None` for the folder itself. A path
/// elsewhere, absolute, or with `..` is refused.
fn below_root(path: &Path) -> Result<Option<PathBuf>, AppError> {
    let mut components = path.components();
    match components.next() {
        Some(Component::Normal(first)) if first == ARCHIVE_ROOT => {}
        _ => return Err(refused(path, "a path outside its python folder")),
    }
    let mut relative = PathBuf::new();
    for component in components {
        match component {
            Component::Normal(part) => relative.push(part),
            Component::CurDir => {}
            _ => return Err(refused(path, "a path that leaves its folder")),
        }
    }
    Ok((!relative.as_os_str().is_empty()).then_some(relative))
}

/// A link at `link` (relative to the environment) to `target` must be relative and stay inside.
fn check_link(link: &Path, target: &Path) -> Result<(), String> {
    let mut depth: Vec<&std::ffi::OsStr> = link
        .parent()
        .map(|parent| {
            parent
                .components()
                .filter_map(|c| match c {
                    Component::Normal(part) => Some(part),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    for component in target.components() {
        match component {
            Component::Normal(part) => depth.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                if depth.pop().is_none() {
                    return Err("a link that points outside its folder".to_owned());
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err("a link with an absolute target".to_owned());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D252: pip takes only named versions with a checksum; without one for each package it would
    /// refuse the whole installation.
    #[test]
    fn every_package_has_its_version_and_checksums() {
        for lock in [BUILD, ENGINES, SILERO] {
            let mut package = "";
            let mut hashes = 1;
            for line in lock.text.lines().filter(|line| !line.starts_with('#')) {
                if let Some(hash) = line.trim().strip_prefix("--hash=sha256:") {
                    assert_eq!(hash.trim_end_matches(" \\").len(), 64, "{line}");
                    hashes += 1;
                } else {
                    assert!(hashes > 0, "{package} has no checksum");
                    package = line.split_whitespace().next().unwrap();
                    assert!(package.contains("=="), "{line}");
                    hashes = 0;
                }
            }
            assert!(hashes > 0, "{package} has no checksum");
        }
        let names: Vec<&str> = ENGINES
            .packages()
            .filter_map(|package| package.split("==").next())
            .collect();
        assert!(ENGINE_PACKAGES.iter().all(|engine| names.contains(engine)));
        // PyPI's own torch brings CUDA on Linux, several GB (D70).
        assert!(
            SILERO
                .packages()
                .any(|p| p.starts_with("torch==") && p.ends_with("+cpu"))
        );
        // silero must not change a package the engines came with.
        for package in SILERO.packages() {
            let name = package.split("==").next().unwrap();
            assert!(
                !names.contains(&name) || ENGINES.packages().any(|p| p == package),
                "{package}"
            );
        }
    }

    /// The shim is built in with LF in every checkout (`.gitattributes`): `silero_ready` compares
    /// it byte for byte with the file a Muxo wrote, so a build from a CRLF checkout took a
    /// finished silero for unfinished (T1).
    #[test]
    fn the_silero_shim_has_the_same_bytes_in_every_checkout() {
        assert!(
            !SILERO_SHIM.contains(char::from(13)),
            "silero_hubconf.py was checked out with CRLF"
        );
    }

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> TempDir {
            let dir = std::env::temp_dir()
                .join(format!("muxo-test-python-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const TARGET: &str = "x86_64-unknown-linux-gnu";

    fn asset(name: &str, digest: Option<&str>) -> String {
        let digest = digest.map_or("null".to_owned(), |d| format!("\"sha256:{d}\""));
        format!(
            r#"{{"name":"{name}","browser_download_url":"https://github.com/x/{name}","digest":{digest}}}"#
        )
    }

    #[test]
    fn the_newest_3_12_build_for_the_system_is_taken_with_its_checksum() {
        let hash = "ab".repeat(32);
        let json = format!(
            r#"{{"tag_name":"20261124","assets":[{},{},{},{},{}]}}"#,
            asset(
                &format!("cpython-3.12.9+20261124-{TARGET}-install_only.tar.gz"),
                Some(&hash)
            ),
            asset(
                &format!("cpython-3.12.16+20261124-{TARGET}-install_only.tar.gz"),
                Some(&hash)
            ),
            asset(
                &format!("cpython-3.13.9+20261124-{TARGET}-install_only.tar.gz"),
                Some(&hash)
            ),
            asset(
                "cpython-3.12.17+20261124-x86_64-pc-windows-msvc-install_only.tar.gz",
                Some(&hash)
            ),
            asset(
                &format!("cpython-3.12.18+20261124-{TARGET}-install_only_stripped.tar.gz"),
                Some(&hash)
            ),
        );
        let release = parse_latest(&json, TARGET).unwrap();
        assert_eq!(release.version, "3.12.16");
        assert_eq!(
            release.archive_name,
            format!("cpython-3.12.16+20261124-{TARGET}-install_only.tar.gz")
        );
        assert_eq!(release.sha256, hash);
        assert!(!release.binary);
    }

    #[test]
    fn a_build_without_checksum_or_none_at_all_is_refused() {
        let json = format!(
            r#"{{"assets":[{}]}}"#,
            asset(
                &format!("cpython-3.12.16+20261124-{TARGET}-install_only.tar.gz"),
                None
            )
        );
        let error = parse_latest(&json, TARGET).unwrap_err().to_string();
        assert!(error.contains("no checksum"), "{error}");
        let error = parse_latest(r#"{"assets":[]}"#, TARGET)
            .unwrap_err()
            .to_string();
        assert!(error.contains("has no Python 3.12"), "{error}");
        assert!(parse_latest("<html>", TARGET).is_err());
    }

    /// A gzipped tar with the given entries; a raw name skips the tar crate's own path checks.
    fn archive(dir: &Path, entries: &[(&str, tar::EntryType, &str)]) -> PathBuf {
        let path = dir.join("python.tar.gz");
        let file = File::create(&path).unwrap();
        let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(
            file,
            flate2::Compression::fast(),
        ));
        for (name, kind, content) in entries {
            let mut header = tar::Header::new_gnu();
            header.as_old_mut().name[..name.len()].copy_from_slice(name.as_bytes());
            header.set_entry_type(*kind);
            header.set_mode(0o755);
            if *kind == tar::EntryType::Symlink {
                header.set_link_name(content).unwrap();
                header.set_size(0);
                header.set_cksum();
                builder.append(&header, io::empty()).unwrap();
            } else {
                header.set_size(content.len() as u64);
                header.set_cksum();
                builder.append(&header, content.as_bytes()).unwrap();
            }
        }
        builder.into_inner().unwrap().finish().unwrap();
        path
    }

    #[test]
    fn the_python_folder_is_unpacked_below_the_destination() {
        let dir = TempDir::new("unpack");
        let file = archive(
            &dir.0,
            &[
                ("python/", tar::EntryType::Directory, ""),
                ("python/lib/os.py", tar::EntryType::Regular, "import sys"),
                ("python/python.exe", tar::EntryType::Regular, "MZ"),
            ],
        );
        let out = dir.0.join("3.12.16-1");
        let taken = extract_tree(&file, &out, &AtomicBool::new(false)).unwrap();
        assert_eq!(taken, 2);
        assert_eq!(
            fs::read_to_string(out.join("lib/os.py")).unwrap(),
            "import sys"
        );
        assert!(out.join("python.exe").is_file());
    }

    #[test]
    fn paths_that_leave_the_folder_are_refused() {
        for name in ["other/file", "python/../evil", "/python/abs"] {
            let dir = TempDir::new("leave");
            let file = archive(&dir.0, &[(name, tar::EntryType::Regular, "x")]);
            let error = extract_tree(&file, &dir.0.join("out"), &AtomicBool::new(false))
                .unwrap_err()
                .to_string();
            assert!(error.contains("nothing was installed"), "{name}: {error}");
            assert!(!dir.0.join("evil").exists());
        }
    }

    #[test]
    fn links_inside_are_kept_and_others_refused() {
        let dir = TempDir::new("links");
        let file = archive(
            &dir.0,
            &[
                ("python/bin/python3.12", tar::EntryType::Regular, "#!"),
                ("python/bin/python3", tar::EntryType::Symlink, "python3.12"),
                (
                    "python/share/t/z50",
                    tar::EntryType::Symlink,
                    "../../bin/python3.12",
                ),
            ],
        );
        let result = extract_tree(&file, &dir.0.join("out"), &AtomicBool::new(false));
        if cfg!(unix) {
            assert_eq!(result.unwrap(), 3);
            assert!(dir.0.join("out/bin/python3").exists());
        } else {
            // The Windows build has no links; one there is unexpected.
            assert!(result.unwrap_err().to_string().contains("link"));
        }
        assert!(check_link(Path::new("bin/x"), Path::new("../../etc/passwd")).is_err());
        assert!(check_link(Path::new("bin/x"), Path::new("/etc/passwd")).is_err());
        assert!(check_link(Path::new("a/b/x"), Path::new("../../c")).is_ok());
    }

    #[test]
    fn a_hard_link_is_refused() {
        let dir = TempDir::new("hard");
        let file = archive(&dir.0, &[("python/x", tar::EntryType::Link, "python/y")]);
        let error = extract_tree(&file, &dir.0.join("out"), &AtomicBool::new(false))
            .unwrap_err()
            .to_string();
        assert!(error.contains("Link"), "{error}");
    }

    #[test]
    fn a_cancel_stops_the_unpacking() {
        let dir = TempDir::new("cancel");
        let file = archive(&dir.0, &[("python/a", tar::EntryType::Regular, "x")]);
        let error = extract_tree(&file, &dir.0.join("out"), &AtomicBool::new(true)).unwrap_err();
        assert!(matches!(error, AppError::Cancelled(_)));
    }

    /// A stand-in environment `name` below `<root>/tools/python/`.
    fn fake_environment(root: &Path, name: &str) -> PathBuf {
        let python = python_in(&root.join("tools").join(FOLDER).join(name));
        fs::create_dir_all(python.parent().unwrap()).unwrap();
        fs::write(&python, "").unwrap();
        python
    }

    /// Muxo's Python without its environment variable, so a MUXO_PYTHON of the test run does not
    /// replace the search under test.
    const PYTHON_UNSET: crate::platform::Tool = crate::platform::Tool {
        env_var: "MUXO_TEST_NEVER_SET",
        ..tools::PYTHON
    };

    #[test]
    fn the_python_current_txt_names_is_the_one_found() {
        let dir = TempDir::new("locate");
        let python_dir = dir.0.join("tools").join(FOLDER);
        let older = fake_environment(&dir.0, "3.12.15-1");
        let newer = fake_environment(&dir.0, "3.12.16-2");
        let roots = vec![dir.0.clone()];
        // Without a pointer: none, and never one from the PATH.
        assert!(matches!(
            locate(&PYTHON_UNSET, &roots),
            Err(AppError::ToolNotFound(_))
        ));
        set_current(&python_dir, "3.12.15-1").unwrap();
        assert_eq!(locate(&PYTHON_UNSET, &roots).unwrap().0, older);
        set_current(&python_dir, "3.12.16-2").unwrap();
        let (found, source) = locate(&PYTHON_UNSET, &roots).unwrap();
        assert_eq!((found, source), (newer, ToolSource::ToolsFolder));
        assert!(!python_dir.join(CURRENT_PART).exists());
        // A pointer that is no plain name counts as none.
        fs::write(python_dir.join(CURRENT), "../3.12.16-2\n").unwrap();
        assert!(locate(&PYTHON_UNSET, &roots).is_err());
    }

    #[test]
    fn what_is_not_in_use_is_cleaned_up() {
        let dir = TempDir::new("clean");
        let python_dir = dir.0.join("tools").join(FOLDER);
        fake_environment(&dir.0, "3.12.15-1");
        fake_environment(&dir.0, "3.12.16-2");
        fs::write(python_dir.join(CURRENT_PART), "half").unwrap();
        set_current(&python_dir, "3.12.16-2").unwrap();
        fs::write(python_dir.join(CURRENT_PART), "half").unwrap();
        assert!(!restore_pending(&dir.0.join("tools")).unwrap());
        assert!(!python_dir.join("3.12.15-1").exists());
        assert!(python_dir.join("3.12.16-2").exists());
        assert!(!python_dir.join(CURRENT_PART).exists());
        assert!(python_dir.join(CURRENT).is_file());
        // Nothing there at all: nothing to do.
        assert!(!restore_pending(&dir.0.join("nothing")).unwrap());
    }

    #[test]
    fn the_end_of_the_output_goes_into_the_message() {
        let long = format!("{}ERROR: no matching distribution", "x".repeat(2000));
        let text = tail(long.as_bytes(), b"");
        assert!(text.starts_with("… ") && text.ends_with("no matching distribution"));
        assert_eq!(tail(b"  ", b"from stdout"), "from stdout");
    }

    #[test]
    fn the_shim_marks_silero_as_set_up_and_trusted() {
        let dir = TempDir::new("silero");
        let python = fake_environment(&dir.0, "3.12.16-1");
        let root = env_root(&python).unwrap();
        assert_eq!(root, dir.0.join("tools").join(FOLDER).join("3.12.16-1"));
        assert!(!silero_ready(&python));
        let torch = run_env(&python)
            .into_iter()
            .find(|(k, _)| *k == "TORCH_HOME")
            .map(|(_, v)| PathBuf::from(v));
        assert_eq!(torch, Some(root.join("torch")));

        let hub = hub_dir(&python).unwrap();
        fs::create_dir_all(&hub).unwrap();
        fs::write(hub.join("trusted_list"), "pytorch_vision").unwrap();
        write_shim(&hub).unwrap();
        write_shim(&hub).unwrap();
        assert!(silero_ready(&python));
        assert_eq!(
            fs::read_to_string(hub.join("trusted_list")).unwrap(),
            "pytorch_vision
snakers4_silero-vad
"
        );
        // An older shim (another Muxo) counts as not set up, so it is written again.
        fs::write(&shim_paths(&hub)[1], "old").unwrap();
        assert!(!silero_ready(&python));
        assert!(SILERO_SHIM.contains("class MuxoChunked"));
    }
}
