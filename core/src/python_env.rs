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
//! anew, so it also brings the newest engines.
//!
//! The Python archive comes over the hosts of [`crate::tool_install::ALLOWED_HOSTS`] (GitHub, like
//! alass); pip loads the engines from PyPI over HTTPS and checks them itself.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use flate2::read::GzDecoder;
use serde::Deserialize;

use crate::AppError;
use crate::platform::{self, Streams, Tool, ToolSource};
use crate::tool_install::{self, InstallEnv, Release};
use crate::tools::{self, Program, ToolPackage, VersionStyle};

/// The release list of python-build-standalone (astral-sh, MPL-2.0).
pub const LATEST_URL: &str =
    "https://api.github.com/repos/astral-sh/python-build-standalone/releases/latest";
/// The Python line Muxo installs; ffsubsync's and autosubsync's dependencies have wheels for it.
pub const MINOR: &str = "3.12";
/// What pip installs into the environment (both MIT).
pub const ENGINE_PACKAGES: &[&str] = &["ffsubsync", "autosubsync"];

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

/// Environment variables for every run of Muxo's Python: no packages from the user's own
/// site-packages, no pip configuration of the user's, UTF-8 output (ffsubsync prints with `rich`).
pub fn run_env() -> Vec<(&'static str, OsString)> {
    let devnull = if cfg!(windows) { "nul" } else { "/dev/null" };
    vec![
        ("PYTHONNOUSERSITE", "1".into()),
        ("PYTHONUTF8", "1".into()),
        ("PYTHONIOENCODING", "utf-8".into()),
        ("PIP_CONFIG_FILE", devnull.into()),
    ]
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
    let current = python_dir.join(CURRENT);
    fs::rename(&part, &current).map_err(|e| {
        let _ = fs::remove_file(&part);
        tool_install::io_error(&current, e)
    })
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
    let result = install_in(release, env, &python_dir, &name);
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
) -> Result<(), AppError> {
    let display = ToolPackage::Python.display_name();
    let version = &release.version;
    // Download: 0 to 40 %.
    let archive = tool_install::download_verified(display, release, env, 0.4)?;

    (env.progress)(Some(0.44), "Unpacking Python…");
    let folder = python_dir.join(name);
    extract_tree(&archive, &folder, env.cancel)?;
    let python = python_in(&folder);

    // pip: 50 to 90 %, by the packages it collects (about 22 with their dependencies).
    let engines = ENGINE_PACKAGES.join(" and ");
    (env.progress)(Some(0.5), &format!("Installing {engines}…"));
    let mut collected = 0_u32;
    let mut args: Vec<OsString> = [
        "-m",
        "pip",
        "install",
        "--disable-pip-version-check",
        "--no-input",
        "--no-cache-dir",
        "--no-warn-script-location",
    ]
    .iter()
    .map(OsString::from)
    .collect();
    args.extend(ENGINE_PACKAGES.iter().map(OsString::from));
    let vars = run_env();
    let vars: Vec<(&str, &std::ffi::OsStr)> =
        vars.iter().map(|(k, v)| (*k, v.as_os_str())).collect();
    let pip = platform::run_streaming_with(
        &python,
        &args,
        &vars,
        Streams::StdoutAndStderr,
        Some(env.cancel),
        |line| {
            let line = line.trim();
            if let Some(package) = line.strip_prefix("Collecting ") {
                collected += 1;
                let done = (f64::from(collected) / 22.0).min(1.0);
                (env.progress)(
                    Some(0.5 + 0.35 * done),
                    &format!("Installing {engines}… {package}"),
                );
            } else if line.starts_with("Installing collected packages") {
                (env.progress)(Some(0.86), &format!("Installing {engines}…"));
            }
        },
    )?;
    if pip.exit_code != Some(0) {
        return Err(AppError::ToolFailed(format!(
            "pip could not install {engines}; nothing was changed. {}",
            tail(&pip.stderr, &pip.stdout)
        )));
    }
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
            tar::EntryType::Symlink if cfg!(unix) => {
                let link = entry
                    .link_name()
                    .map_err(unreadable)?
                    .ok_or_else(|| refused(&path, "a link without a target"))?;
                check_link(&relative, &link).map_err(|reason| refused(&path, &reason))?;
                parent_ready(&target)?;
                make_symlink(&link, &target)?;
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

#[cfg(unix)]
fn make_symlink(link: &Path, target: &Path) -> Result<(), AppError> {
    std::os::unix::fs::symlink(link, target).map_err(|e| tool_install::io_error(target, e))
}

#[cfg(not(unix))]
fn make_symlink(_link: &Path, target: &Path) -> Result<(), AppError> {
    Err(refused(target, "a link, which Muxo does not create here"))
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn the_python_current_txt_names_is_the_one_found() {
        let dir = TempDir::new("locate");
        let python_dir = dir.0.join("tools").join(FOLDER);
        let older = fake_environment(&dir.0, "3.12.15-1");
        let newer = fake_environment(&dir.0, "3.12.16-2");
        let roots = vec![dir.0.clone()];
        // Without a pointer: none, and never one from the PATH.
        assert!(matches!(
            locate(&tools::PYTHON, &roots),
            Err(AppError::ToolNotFound(_))
        ));
        set_current(&python_dir, "3.12.15-1").unwrap();
        assert_eq!(locate(&tools::PYTHON, &roots).unwrap().0, older);
        set_current(&python_dir, "3.12.16-2").unwrap();
        let (found, source) = locate(&tools::PYTHON, &roots).unwrap();
        assert_eq!((found, source), (newer, ToolSource::ToolsFolder));
        assert!(!python_dir.join(CURRENT_PART).exists());
        // A pointer that is no plain name counts as none.
        fs::write(python_dir.join(CURRENT), "../3.12.16-2\n").unwrap();
        assert!(locate(&tools::PYTHON, &roots).is_err());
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
}
