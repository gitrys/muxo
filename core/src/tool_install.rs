//! Downloads, installs and updates MKVToolNix, ffmpeg (Windows, D15 stage 2b), mpv (Windows, D115)
//! and alass (Windows and Linux, D67) into `tools/`, as a job. An update is the same job: it replaces the
//! programs with the newest release and keeps the old ones until the new ones answered.
//!
//! Order, modelled on the old app (`electron/tool-updates/`): look up the latest version and its
//! published SHA-256 → download → verify → unpack only the needed programs → back up the files that
//! will be replaced and write a marker → copy → probe (every program must report the version) →
//! drop marker and backup. Any failure after the marker restores the backup; a marker left by a
//! crash is restored before the next install and when the interrupted job is recovered.
//!
//! Network access goes only to the hosts in [`ALLOWED_HOSTS`], over HTTPS, checked again on every
//! redirect. Paths from the archive or the marker are never used as targets without checking.

use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::AppError;
use crate::jobs::{JobContext, JobKind, JobManager, Lane};
use crate::platform;
use crate::python_env;
use crate::tools::{self, InstallSpec, ToolPackage};

/// The only hosts Muxo contacts for tools, and for the search for a newer Muxo (D177).
pub const ALLOWED_HOSTS: &[&str] = &[
    "mkvtoolnix.download",
    "www.gyan.dev",
    // alass (D67) and mpv (D115): the release list, the download, and where GitHub redirects it.
    "api.github.com",
    "github.com",
    "release-assets.githubusercontent.com",
    "objects.githubusercontent.com",
];

pub const JOB_KIND: &str = "tool-install";

const MAX_REDIRECTS: usize = 5;
/// Version files and checksum lists are tiny; a larger answer means something is wrong.
const MAX_TEXT_BYTES: u64 = 8 * 1024 * 1024;
/// Both archives are about 100–120 MB (checked 2026-11-21).
const MAX_DOWNLOAD_BYTES: u64 = 1024 * 1024 * 1024;
const NETWORK_TIMEOUT: Duration = Duration::from_secs(30);
const MARKER_FILE: &str = "install.json";
const BACKUP_DIR: &str = "_backup";

const MKVTOOLNIX_LATEST_URL: &str = "https://mkvtoolnix.download/latest-release.xml";
const MKVTOOLNIX_RELEASES_URL: &str = "https://mkvtoolnix.download/windows/releases";
const FFMPEG_VERSION_URL: &str = "https://www.gyan.dev/ffmpeg/builds/release-version";
const FFMPEG_ARCHIVE_URL: &str = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";
const ALASS_LATEST_URL: &str = "https://api.github.com/repos/kaegi/alass/releases/latest";
/// mpv's own releases; `latest` leaves out the pre-release of nightly builds (D115).
const MPV_LATEST_URL: &str = "https://api.github.com/repos/mpv-player/mpv/releases/latest";
/// LAPSE's releases (D121).
const LAPSE_LATEST_URL: &str = "https://api.github.com/repos/Schwponaco-org/lapse/releases/latest";

/// The LAPSE release archive for this system: the program with onnxruntime and the Silero model.
/// (The bare program it also publishes lacks them and would fall back to libfvad.)
const LAPSE_ASSET: &str = if cfg!(windows) {
    "lapse-windows-x64.zip"
} else {
    "lapse-linux-amd64.tar.gz"
};

/// SHA-256 of alass releases GitHub publishes none for (assets uploaded before it computed them),
/// taken from the downloads on 2026-11-24: (version, asset, hash).
const ALASS_KNOWN_SHA256: &[(&str, &str, &str)] = &[
    (
        "2.0.0",
        "alass-windows64.zip",
        "e81a72f97f592910e909a2352d6b8c0de0801c51ac1383bad4ebf3f2ecdd2fd8",
    ),
    (
        "2.0.0",
        "alass-linux64",
        "7bd0b9ae7e035d3ba940eacffb21243614df36231d47f21f0b4ce42001ab7fcd",
    ),
];

/// The alass release file for this system: a zip on Windows, the program itself on Linux.
fn alass_asset() -> &'static str {
    if cfg!(windows) {
        "alass-windows64.zip"
    } else {
        "alass-linux64"
    }
}

// --- Network -------------------------------------------------------------------------------------

/// Fetches update sources. The app uses [`HttpTransport`]; tests answer from local files.
pub trait Transport: Send + Sync {
    /// A small text resource (version file, checksum list).
    fn text(&self, url: &str) -> Result<String, AppError>;

    /// Streams `url` into `destination`. Calls `progress(received, total)` and stops with
    /// `AppError::Cancelled` once `cancel` is set.
    fn download(
        &self,
        url: &str,
        destination: &Path,
        cancel: &AtomicBool,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<(), AppError>;
}

pub struct HttpTransport {
    agent: ureq::Agent,
}

impl Default for HttpTransport {
    fn default() -> Self {
        let config = ureq::Agent::config_builder()
            // Redirects are followed by hand, so every hop is checked against ALLOWED_HOSTS.
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_connect(Some(NETWORK_TIMEOUT))
            .timeout_recv_response(Some(NETWORK_TIMEOUT))
            // Per read, so a stalled download stops but a slow large one does not.
            .timeout_per_read(Some(NETWORK_TIMEOUT))
            .user_agent(concat!("Muxo/", env!("CARGO_PKG_VERSION")))
            .build();
        HttpTransport {
            agent: ureq::Agent::new_with_config(config),
        }
    }
}

impl HttpTransport {
    /// GET with redirects followed by hand; returns the final URL and its 200 response.
    fn get(&self, url: &str) -> Result<(String, ureq::http::Response<ureq::Body>), AppError> {
        let mut current = url.to_owned();
        for _ in 0..=MAX_REDIRECTS {
            check_url(&current)?;
            let response = self
                .agent
                .get(&current)
                .call()
                .map_err(|e| network_error(&current, &e.to_string()))?;
            let status = response.status();
            if status.is_redirection() {
                let location = response
                    .headers()
                    .get("location")
                    .and_then(|value| value.to_str().ok())
                    .ok_or_else(|| network_error(&current, "redirect without a target"))?;
                current = resolve_redirect(&current, location)?;
                continue;
            }
            if status != ureq::http::StatusCode::OK {
                return Err(network_error(&current, &format!("answered HTTP {status}")));
            }
            return Ok((current, response));
        }
        Err(network_error(url, "too many redirects"))
    }
}

impl Transport for HttpTransport {
    fn text(&self, url: &str) -> Result<String, AppError> {
        let (url, response) = self.get(url)?;
        response
            .into_body()
            .with_config()
            .limit(MAX_TEXT_BYTES)
            .read_to_string()
            .map_err(|e| network_error(&url, &e.to_string()))
    }

    fn download(
        &self,
        url: &str,
        destination: &Path,
        cancel: &AtomicBool,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<(), AppError> {
        let (url, response) = self.get(url)?;
        let body = response.into_body();
        let total = body.content_length();
        let mut reader = body.into_with_config().limit(MAX_DOWNLOAD_BYTES).reader();
        let mut file = File::create(destination).map_err(|e| io_error(destination, e))?;
        let mut buffer = vec![0; 64 * 1024];
        let mut received = 0u64;
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(cancelled());
            }
            let read = reader
                .read(&mut buffer)
                .map_err(|e| network_error(&url, &e.to_string()))?;
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read])
                .map_err(|e| io_error(destination, e))?;
            received += read as u64;
            progress(received, total);
        }
        file.flush().map_err(|e| io_error(destination, e))?;
        if let Some(total) = total
            && received != total
        {
            return Err(network_error(
                &url,
                &format!("the download ended early ({received} of {total} bytes)"),
            ));
        }
        Ok(())
    }
}

/// Accepts only `https://<allowed host>/…` (no user info, no other port).
pub fn check_url(url: &str) -> Result<(), AppError> {
    let refused = || {
        AppError::ToolFailed(format!(
            "Muxo refused to contact {url}: it is not one of the download sources for tools."
        ))
    };
    let rest = url
        .get(..8)
        .filter(|scheme| scheme.eq_ignore_ascii_case("https://"))
        .map(|_| &url[8..])
        .ok_or_else(refused)?;
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if ALLOWED_HOSTS.contains(&host.as_str()) {
        Ok(())
    } else {
        Err(refused())
    }
}

/// The URL a redirect points to: absolute, scheme-relative (`//host/…`) or host-relative (`/…`).
pub fn resolve_redirect(current: &str, location: &str) -> Result<String, AppError> {
    if location.starts_with("https://") || location.starts_with("http://") {
        return Ok(location.to_owned());
    }
    if let Some(rest) = location.strip_prefix("//") {
        return Ok(format!("https://{rest}"));
    }
    if location.starts_with('/') {
        let after_scheme = current.split_once("://").map(|(_, r)| r).unwrap_or(current);
        let host = after_scheme
            .split(['/', '?', '#'])
            .next()
            .unwrap_or_default();
        return Ok(format!("https://{host}{location}"));
    }
    Err(network_error(
        current,
        &format!("unsupported redirect target {location}"),
    ))
}

fn network_error(url: &str, reason: &str) -> AppError {
    AppError::ToolFailed(format!("Downloading from {url} failed: {reason}."))
}

pub(crate) fn io_error(path: &Path, e: io::Error) -> AppError {
    AppError::Io(format!("{}: {e}.", path.display()))
}

pub(crate) fn cancelled() -> AppError {
    AppError::Cancelled("The installation was cancelled.".to_owned())
}

// --- Sources -------------------------------------------------------------------------------------

/// What to download for a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub archive_url: String,
    /// File name for the download.
    pub archive_name: String,
    /// Lower-case hex SHA-256 as published by the source.
    pub sha256: String,
    /// The download is the program itself, not an archive (alass on Linux).
    pub binary: bool,
}

/// Looks up the newest release of `package` and its published checksum.
pub fn latest_release(
    package: ToolPackage,
    transport: &dyn Transport,
) -> Result<Release, AppError> {
    let unreadable = |what: &str, url: &str| {
        AppError::ToolFailed(format!(
            "The {what} at {url} could not be read; the download source may have changed."
        ))
    };
    match package {
        ToolPackage::MkvToolNix => {
            let xml = transport.text(MKVTOOLNIX_LATEST_URL)?;
            let version = parse_mkvtoolnix_latest(&xml)
                .ok_or_else(|| unreadable("version", MKVTOOLNIX_LATEST_URL))?;
            let archive_name = format!("mkvtoolnix-64-bit-{version}.zip");
            let base = format!("{MKVTOOLNIX_RELEASES_URL}/{version}");
            let sums_url = format!("{base}/sha256sums.txt");
            let sums = transport.text(&sums_url)?;
            let sha256 = parse_sha256_sums(&sums, &archive_name)
                .ok_or_else(|| unreadable("checksum", &sums_url))?;
            Ok(Release {
                archive_url: format!("{base}/{archive_name}"),
                archive_name,
                version,
                sha256,
                binary: false,
            })
        }
        ToolPackage::Ffmpeg => {
            let version = parse_plain_version(&transport.text(FFMPEG_VERSION_URL)?)
                .ok_or_else(|| unreadable("version", FFMPEG_VERSION_URL))?;
            let sha_url = format!("{FFMPEG_ARCHIVE_URL}.sha256");
            let sha256 = parse_bare_sha256(&transport.text(&sha_url)?)
                .ok_or_else(|| unreadable("checksum", &sha_url))?;
            Ok(Release {
                version,
                archive_url: FFMPEG_ARCHIVE_URL.to_owned(),
                archive_name: "ffmpeg-release-essentials.zip".to_owned(),
                sha256,
                binary: false,
            })
        }
        ToolPackage::Alass => {
            let json = transport.text(ALASS_LATEST_URL)?;
            parse_alass_latest(&json, alass_asset())
                .ok_or_else(|| unreadable("release list", ALASS_LATEST_URL))?
        }
        ToolPackage::Python => python_env::latest_release(transport),
        ToolPackage::Mpv => {
            let json = transport.text(MPV_LATEST_URL)?;
            parse_mpv_latest(&json).ok_or_else(|| unreadable("release list", MPV_LATEST_URL))?
        }
        ToolPackage::Lapse => {
            let json = transport.text(LAPSE_LATEST_URL)?;
            parse_lapse_latest(&json, LAPSE_ASSET)
                .ok_or_else(|| unreadable("release list", LAPSE_LATEST_URL))?
        }
    }
}

/// The archive `asset` of LAPSE's latest release (D121), only with GitHub's checksum.
pub fn parse_lapse_latest(json: &str, asset: &str) -> Option<Result<Release, AppError>> {
    let latest: GithubLatest = serde_json::from_str(json).ok()?;
    let version = latest.tag_name.strip_prefix('v')?.to_owned();
    if !is_version(&version) {
        return None;
    }
    let file = latest.assets.into_iter().find(|a| a.name == asset)?;
    let Some(sha256) = file.sha256() else {
        return Some(Err(AppError::ToolFailed(format!(
            "LAPSE {version} has no checksum to verify the download with, so Muxo does not install it."
        ))));
    };
    Some(Ok(Release {
        version,
        archive_url: file.browser_download_url,
        archive_name: file.name,
        sha256,
        binary: false,
    }))
}

/// GitHub's answer for a repository's latest release, as far as Muxo reads it.
#[derive(Deserialize)]
struct GithubLatest {
    tag_name: String,
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    /// `sha256:<hex>`; missing for files uploaded before GitHub computed it.
    digest: Option<String>,
}

impl GithubAsset {
    fn sha256(&self) -> Option<String> {
        self.digest
            .as_deref()
            .and_then(|d| d.strip_prefix("sha256:"))
            .and_then(parse_bare_sha256)
    }
}

/// The official Windows build of mpv's latest release (D115): the static 64-bit mingw build,
/// named `mpv-v<version>-x86_64-w64-mingw32-full.zip` (since 0.42.0) or `…-w64-mingw32.zip`
/// (0.41.0). It is one `mpv.exe` at the top of the zip. Only with GitHub's checksum.
pub fn parse_mpv_latest(json: &str) -> Option<Result<Release, AppError>> {
    let latest: GithubLatest = serde_json::from_str(json).ok()?;
    let version = latest.tag_name.strip_prefix('v')?.to_owned();
    if !is_version(&version) {
        return None;
    }
    let file = [
        format!("mpv-v{version}-x86_64-w64-mingw32-full.zip"),
        format!("mpv-v{version}-x86_64-w64-mingw32.zip"),
    ]
    .iter()
    .find_map(|name| latest.assets.iter().find(|a| &a.name == name))?;
    let Some(sha256) = file.sha256() else {
        return Some(Err(AppError::ToolFailed(format!(
            "mpv {version} has no checksum to verify the download with, so Muxo does not install it."
        ))));
    };
    Some(Ok(Release {
        version,
        archive_url: file.browser_download_url.clone(),
        archive_name: file.name.clone(),
        sha256,
        binary: false,
    }))
}

/// The release of `asset` in GitHub's answer for alass' latest release, with its checksum: the
/// known one, else the one GitHub publishes (`"digest": "sha256:…"`); without one, an error.
pub fn parse_alass_latest(json: &str, asset: &str) -> Option<Result<Release, AppError>> {
    let latest: GithubLatest = serde_json::from_str(json).ok()?;
    let version = latest.tag_name.trim_start_matches('v').to_owned();
    if !is_version(&version) {
        return None;
    }
    let file = latest.assets.into_iter().find(|a| a.name == asset)?;
    let known = ALASS_KNOWN_SHA256
        .iter()
        .find(|(v, name, _)| *v == version && *name == asset)
        .map(|(_, _, hash)| (*hash).to_owned());
    let Some(sha256) = known.or_else(|| file.sha256()) else {
        return Some(Err(AppError::ToolFailed(format!(
            "alass {version} has no checksum to verify the download with, so Muxo does not install it."
        ))));
    };
    Some(Ok(Release {
        version,
        archive_url: file.browser_download_url,
        archive_name: asset.to_owned(),
        sha256,
        binary: !asset.ends_with(".zip"),
    }))
}

/// `103.0`, `9.1`: digits separated by single dots. Guards the version before it goes into a URL.
fn is_version(text: &str) -> bool {
    !text.is_empty()
        && text
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

/// The version in the `<latest-source>` block of MKVToolNix's `latest-release.xml` (the Windows
/// builds share that number).
pub fn parse_mkvtoolnix_latest(xml: &str) -> Option<String> {
    let start = xml.find("<latest-source>")?;
    let block = &xml[start..];
    let block = &block[..block.find("</latest-source>")?];
    let version_start = block.find("<version>")? + "<version>".len();
    let version = block[version_start..].split("</version>").next()?.trim();
    is_version(version).then(|| version.to_owned())
}

/// The SHA-256 for `file_name` from a `sha256sums.txt` (`<hash>  <file>` per line).
pub fn parse_sha256_sums(text: &str, file_name: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (hash, name) = line.trim().split_once(char::is_whitespace)?;
        let name = name.trim().trim_start_matches('*');
        (name == file_name).then(|| parse_bare_sha256(hash))?
    })
}

/// A file that holds only a version, e.g. gyan.dev's `release-version`.
pub fn parse_plain_version(text: &str) -> Option<String> {
    let version = text.trim();
    is_version(version).then(|| version.to_owned())
}

/// A file that holds only a hex SHA-256, e.g. gyan.dev's `.sha256`.
pub fn parse_bare_sha256(text: &str) -> Option<String> {
    let hash = text.trim();
    (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| hash.to_ascii_lowercase())
}

// --- Installation --------------------------------------------------------------------------------

/// Where and how an installation runs.
pub struct InstallEnv<'a> {
    pub transport: &'a dyn Transport,
    /// `tools/`; programs go to `tools/<folder>/`.
    pub tools_root: &'a Path,
    /// Working folder for the download; emptied before and removed after.
    pub work_dir: &'a Path,
    pub cancel: &'a AtomicBool,
    /// Overall progress (0.0 to 1.0, `None` when unknown) and what is happening.
    pub progress: &'a dyn Fn(Option<f64>, &str),
}

/// One program file: where it sits in the archive and where it goes.
struct PlannedFile {
    /// Inside the archive, below its top folder, e.g. `bin/ffprobe.exe`.
    archive_path: String,
    /// Relative to the tools root with `/`, e.g. `ffmpeg/bin/ffprobe.exe`.
    target: String,
    /// A program (made executable on Linux), not a file it needs.
    program: bool,
}

/// Files the installation replaced (saved in the backup) and added (removed on rollback),
/// relative to the tools root.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Marker {
    overwritten: Vec<String>,
    created: Vec<String>,
}

fn planned_files(spec: &InstallSpec) -> Vec<PlannedFile> {
    let in_archive = |file: &str| {
        if spec.archive_dir.is_empty() {
            file.to_owned()
        } else {
            format!("{}/{file}", spec.archive_dir)
        }
    };
    let programs = spec.programs.iter().map(|program| {
        let file = platform::executable_name(program.tool.name);
        PlannedFile {
            archive_path: in_archive(&file),
            target: format!("{}/{file}", program.tool.folder),
            program: true,
        }
    });
    // Files the programs need go next to the first one (LAPSE: onnxruntime, its speech model).
    let folder = spec.programs.first().map(|p| p.tool.folder).unwrap_or("");
    let extras = spec.extra_files.iter().map(|file| PlannedFile {
        archive_path: in_archive(file),
        target: format!("{folder}/{file}"),
        program: false,
    });
    programs.chain(extras).collect()
}

/// `root` joined with a relative `/`-path; refuses anything that could leave `root`.
fn safe_join(root: &Path, relative: &str) -> Result<PathBuf, AppError> {
    let mut path = root.to_path_buf();
    for part in relative.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.contains(['\\', ':']) {
            return Err(AppError::Internal(format!(
                "Refused the path {relative}: it is not a plain relative path."
            )));
        }
        path.push(part);
    }
    Ok(path)
}

pub(crate) fn backup_dir(tools_root: &Path, package: ToolPackage) -> PathBuf {
    tools_root.join(BACKUP_DIR).join(package.key())
}

/// Removes `tools/_backup` once no package has a backup in it. `remove_dir` only removes an empty
/// folder, so failing here means another backup is still there and must stay.
pub(crate) fn remove_empty_backup_root(tools_root: &Path) {
    let _ = fs::remove_dir(tools_root.join(BACKUP_DIR));
}

/// Installs `release` of the package described by `spec`. On error, files are as before.
pub fn install(
    spec: &InstallSpec,
    release: &Release,
    env: &InstallEnv<'_>,
) -> Result<(), AppError> {
    // A marker left by a crash: put the previous files back before touching anything.
    restore_pending(env.tools_root, spec.package)?;

    let _ = fs::remove_dir_all(env.work_dir);
    fs::create_dir_all(env.work_dir).map_err(|e| io_error(env.work_dir, e))?;
    let result = install_in(spec, release, env);
    // Only the download and unpacked copies live here; failing to remove them changes nothing.
    let _ = fs::remove_dir_all(env.work_dir);
    result
}

/// Downloads `release` into the work folder and checks it against its published SHA-256. The
/// download takes the progress from 0 to `share`; returns the downloaded file.
pub(crate) fn download_verified(
    name: &str,
    release: &Release,
    env: &InstallEnv<'_>,
    share: f64,
) -> Result<PathBuf, AppError> {
    let version = &release.version;
    let archive = safe_join(env.work_dir, &release.archive_name)?;
    let mut last_percent = None;
    (env.progress)(Some(0.0), &format!("Downloading {name} {version}…"));
    env.transport.download(
        &release.archive_url,
        &archive,
        env.cancel,
        &mut |received, total| {
            if let Some(total) = total.filter(|t| *t > 0) {
                let percent = received * 100 / total;
                if last_percent != Some(percent) {
                    last_percent = Some(percent);
                    (env.progress)(
                        Some(share * received as f64 / total as f64),
                        &format!("Downloading {name} {version}… {percent} %"),
                    );
                }
            }
        },
    )?;
    check_cancel(env.cancel)?;

    (env.progress)(Some(share + 0.02), "Checking the download…");
    let actual = sha256_of(&archive)?;
    if actual != release.sha256 {
        return Err(AppError::ToolFailed(format!(
            "The download of {name} {version} does not match its published checksum (expected {}, got {actual}). Nothing was installed.",
            release.sha256
        )));
    }
    check_cancel(env.cancel)?;
    Ok(archive)
}

pub(crate) fn check_cancel(cancel: &AtomicBool) -> Result<(), AppError> {
    if cancel.load(Ordering::Relaxed) {
        Err(cancelled())
    } else {
        Ok(())
    }
}

fn install_in(spec: &InstallSpec, release: &Release, env: &InstallEnv<'_>) -> Result<(), AppError> {
    let name = &spec.display_name;
    let version = &release.version;
    let check_cancel = || check_cancel(env.cancel);

    // Download: 0 to 80 %.
    let archive = download_verified(name, release, env, 0.8)?;

    (env.progress)(Some(0.86), "Unpacking…");
    let files = planned_files(spec);
    let unpacked = env.work_dir.join("unpacked");
    if release.binary {
        // The download is the program (one per package, e.g. alass-linux64 → alass/alass-cli).
        let [file] = files.as_slice() else {
            return Err(AppError::Internal(format!(
                "{name} comes as one program file but has {} programs.",
                files.len()
            )));
        };
        let target = safe_join(&unpacked, &file.target)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| io_error(parent, e))?;
        }
        fs::copy(&archive, &target).map_err(|e| io_error(&target, e))?;
    } else {
        extract(&archive, &files, &unpacked, env.cancel)?;
    }

    (env.progress)(Some(0.9), "Saving the current files…");
    let backup = backup_dir(env.tools_root, spec.package);
    let marker = back_up(env.tools_root, &backup, &files)?;

    // From here on the tools folder changes: any error restores the backup.
    let applied = (|| {
        (env.progress)(Some(0.93), &format!("Installing {name} {version}…"));
        for file in &files {
            check_cancel()?;
            let target = safe_join(env.tools_root, &file.target)?;
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|e| io_error(parent, e))?;
            }
            let source = safe_join(&unpacked, &file.target)?;
            fs::copy(&source, &target).map_err(|e| io_error(&target, e))?;
            if file.program {
                platform::make_executable(&target)?;
            }
        }

        (env.progress)(Some(0.97), "Testing the installed programs…");
        for program in &spec.programs {
            let file = platform::executable_name(program.tool.name);
            let target = safe_join(env.tools_root, &format!("{}/{file}", program.tool.folder))?;
            let reported = tools::read_version(program, &target)?;
            if reported.as_deref() != Some(version.as_str()) {
                return Err(AppError::ToolFailed(format!(
                    "After installing, {} reports version {} instead of {version}.",
                    program.tool.name,
                    reported.as_deref().unwrap_or("none")
                )));
            }
        }
        Ok(())
    })();

    match applied {
        Ok(()) => {
            // Success: the backup is no longer needed (choosing older versions comes later).
            fs::remove_dir_all(&backup).map_err(|e| io_error(&backup, e))?;
            remove_empty_backup_root(env.tools_root);
            Ok(())
        }
        Err(error) => match restore(env.tools_root, &backup, &marker) {
            Ok(()) => {
                let _ = fs::remove_dir_all(&backup);
                remove_empty_backup_root(env.tools_root);
                Err(with_note(error, "The previous files were restored."))
            }
            Err(restore_error) => Err(AppError::ToolFailed(format!(
                "{error} Restoring the previous files also failed ({restore_error}); Muxo tries again before the next installation of {name}. Backup: {}",
                backup.display()
            ))),
        },
    }
}

fn with_note(error: AppError, note: &str) -> AppError {
    match error {
        AppError::Cancelled(m) => AppError::Cancelled(format!("{m} {note}")),
        AppError::ToolFailed(m) => AppError::ToolFailed(format!("{m} {note}")),
        AppError::Io(m) => AppError::Io(format!("{m} {note}")),
        other => AppError::ToolFailed(format!("{other} {note}")),
    }
}

fn sha256_of(path: &Path) -> Result<String, AppError> {
    let mut reader = BufReader::new(File::open(path).map_err(|e| io_error(path, e))?);
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let read = reader.read(&mut buffer).map_err(|e| io_error(path, e))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Copies the planned files out of the archive (zip, or `.tar.gz` for LAPSE on Linux) into
/// `destination/<target>`. An entry matches when its name is the archive path, alone or below
/// exactly one top folder; it must match once.
fn extract(
    archive: &Path,
    files: &[PlannedFile],
    destination: &Path,
    cancel: &AtomicBool,
) -> Result<(), AppError> {
    let name = archive
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        extract_tar_gz(archive, files, destination, cancel)
    } else {
        extract_zip(archive, files, destination, cancel)
    }
}

/// Whether the archive entry `name` is `archive_path`, alone or below exactly one top folder.
fn entry_matches(name: &str, archive_path: &str) -> bool {
    let name = name.replace('\\', "/");
    let name = name.strip_prefix("./").unwrap_or(&name);
    name == archive_path
        || name
            .split_once('/')
            .is_some_and(|(_, rest)| rest == archive_path)
}

fn missing_in_archive(file: &PlannedFile) -> AppError {
    AppError::ToolFailed(format!("The archive contains no {}.", file.archive_path))
}

fn twice_in_archive(file: &PlannedFile) -> AppError {
    AppError::ToolFailed(format!(
        "The archive contains {} more than once.",
        file.archive_path
    ))
}

/// A tar archive is read front to back once, so each planned file is written when its entry
/// comes; a second entry for it is refused like in a zip.
fn extract_tar_gz(
    archive: &Path,
    files: &[PlannedFile],
    destination: &Path,
    cancel: &AtomicBool,
) -> Result<(), AppError> {
    let unreadable = |e: io::Error| {
        AppError::ToolFailed(format!(
            "The archive {} could not be read: {e}.",
            archive.display()
        ))
    };
    let file = File::open(archive).map_err(|e| io_error(archive, e))?;
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(BufReader::new(file)));
    let mut taken = vec![false; files.len()];
    for entry in tar.entries().map_err(unreadable)? {
        check_cancel(cancel)?;
        let mut entry = entry.map_err(unreadable)?;
        if !matches!(
            entry.header().entry_type(),
            tar::EntryType::Regular | tar::EntryType::Continuous
        ) {
            continue;
        }
        let name = entry
            .path()
            .map_err(unreadable)?
            .to_string_lossy()
            .into_owned();
        let Some(index) = files
            .iter()
            .position(|f| entry_matches(&name, &f.archive_path))
        else {
            continue;
        };
        if taken[index] {
            return Err(twice_in_archive(&files[index]));
        }
        taken[index] = true;
        let target = safe_join(destination, &files[index].target)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| io_error(parent, e))?;
        }
        let mut out = File::create(&target).map_err(|e| io_error(&target, e))?;
        io::copy(&mut entry, &mut out).map_err(|e| io_error(&target, e))?;
    }
    match files.iter().zip(&taken).find(|(_, taken)| !**taken) {
        Some((file, _)) => Err(missing_in_archive(file)),
        None => Ok(()),
    }
}

fn extract_zip(
    archive: &Path,
    files: &[PlannedFile],
    destination: &Path,
    cancel: &AtomicBool,
) -> Result<(), AppError> {
    let unreadable = |e: zip::result::ZipError| {
        AppError::ToolFailed(format!(
            "The archive {} could not be read: {e}.",
            archive.display()
        ))
    };
    let mut zip = zip::ZipArchive::new(File::open(archive).map_err(|e| io_error(archive, e))?)
        .map_err(unreadable)?;
    let names: Vec<String> = zip
        .file_names()
        .map(|name| name.map(|n| n.into_owned()))
        .collect::<Result<_, _>>()
        .map_err(unreadable)?;

    for file in files {
        if cancel.load(Ordering::Relaxed) {
            return Err(cancelled());
        }
        let matches: Vec<&String> = names
            .iter()
            .filter(|name| entry_matches(name, &file.archive_path))
            .collect();
        let entry = match matches.as_slice() {
            [single] => (*single).clone(),
            [] => return Err(missing_in_archive(file)),
            _ => return Err(twice_in_archive(file)),
        };
        let target = safe_join(destination, &file.target)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| io_error(parent, e))?;
        }
        let mut reader = zip.by_name(&entry).map_err(unreadable)?;
        let mut out = File::create(&target).map_err(|e| io_error(&target, e))?;
        io::copy(&mut reader, &mut out).map_err(|e| io_error(&target, e))?;
    }
    Ok(())
}

/// Saves the files that the installation will replace into `backup` and writes the marker last,
/// so a marker always describes a complete backup.
fn back_up(tools_root: &Path, backup: &Path, files: &[PlannedFile]) -> Result<Marker, AppError> {
    if backup.exists() {
        fs::remove_dir_all(backup).map_err(|e| io_error(backup, e))?;
    }
    fs::create_dir_all(backup).map_err(|e| io_error(backup, e))?;
    let mut marker = Marker::default();
    for file in files {
        let current = safe_join(tools_root, &file.target)?;
        if current.exists() {
            let saved = safe_join(backup, &file.target)?;
            if let Some(parent) = saved.parent() {
                fs::create_dir_all(parent).map_err(|e| io_error(parent, e))?;
            }
            fs::copy(&current, &saved).map_err(|e| io_error(&saved, e))?;
            marker.overwritten.push(file.target.clone());
        } else {
            marker.created.push(file.target.clone());
        }
    }
    let json = serde_json::to_string_pretty(&marker).map_err(|e| {
        AppError::Internal(format!("The install marker could not be written: {e}."))
    })?;
    let marker_path = backup.join(MARKER_FILE);
    fs::write(&marker_path, json).map_err(|e| io_error(&marker_path, e))?;
    Ok(marker)
}

/// Puts the saved files back and removes the added ones, then drops the marker.
fn restore(tools_root: &Path, backup: &Path, marker: &Marker) -> Result<(), AppError> {
    for relative in &marker.overwritten {
        let target = safe_join(tools_root, relative)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| io_error(parent, e))?;
        }
        let saved = safe_join(backup, relative)?;
        fs::copy(&saved, &target).map_err(|e| io_error(&target, e))?;
    }
    for relative in &marker.created {
        let target = safe_join(tools_root, relative)?;
        if target.exists() {
            fs::remove_file(&target).map_err(|e| io_error(&target, e))?;
        }
    }
    let marker_path = backup.join(MARKER_FILE);
    fs::remove_file(&marker_path).map_err(|e| io_error(&marker_path, e))
}

/// Restores an installation of `package` that stopped half way (its marker is still there).
/// Returns whether there was one. Without a marker, a leftover backup folder is only removed.
/// Python is swapped as a whole folder and restored by [`python_env::restore_pending`].
pub fn restore_pending(tools_root: &Path, package: ToolPackage) -> Result<bool, AppError> {
    if package == ToolPackage::Python {
        return python_env::restore_pending(tools_root);
    }
    let backup = backup_dir(tools_root, package);
    let marker_path = backup.join(MARKER_FILE);
    if !marker_path.is_file() {
        if backup.exists() {
            fs::remove_dir_all(&backup).map_err(|e| io_error(&backup, e))?;
            remove_empty_backup_root(tools_root);
        }
        return Ok(false);
    }
    let text = fs::read_to_string(&marker_path).map_err(|e| io_error(&marker_path, e))?;
    let marker: Marker = serde_json::from_str(&text).map_err(|e| {
        AppError::ToolFailed(format!(
            "The install marker {} is unreadable ({e}); the backup was left untouched.",
            marker_path.display()
        ))
    })?;
    restore(tools_root, &backup, &marker)?;
    fs::remove_dir_all(&backup).map_err(|e| io_error(&backup, e))?;
    remove_empty_backup_root(tools_root);
    Ok(true)
}

// --- Job -----------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct InstallParams {
    pub package: ToolPackage,
}

/// Called after a package was installed successfully, on the job's thread (e.g. to analyse files
/// again that failed because the tool was missing).
pub type OnInstalled = Arc<dyn Fn(ToolPackage) + Send + Sync>;

/// The `tool-install` job kind.
pub struct ToolInstallKind {
    transport: Arc<dyn Transport>,
    tools_root: PathBuf,
    /// Downloads go to `<temp_dir>/<package>/`.
    temp_dir: PathBuf,
    on_installed: OnInstalled,
}

impl ToolInstallKind {
    pub fn new(
        transport: Arc<dyn Transport>,
        tools_root: PathBuf,
        temp_dir: PathBuf,
        on_installed: OnInstalled,
    ) -> Self {
        ToolInstallKind {
            transport,
            tools_root,
            temp_dir,
            on_installed,
        }
    }
}

fn parse_install_params(params: &serde_json::Value) -> Result<InstallParams, AppError> {
    serde_json::from_value(params.clone())
        .map_err(|e| AppError::Internal(format!("Invalid tool installation parameters: {e}.")))
}

impl JobKind for ToolInstallKind {
    fn kind(&self) -> &'static str {
        JOB_KIND
    }

    /// It replaces programs other jobs run (D132).
    fn lane(&self) -> Lane {
        Lane::Exclusive
    }

    fn run(&self, params: &serde_json::Value, context: &JobContext<'_>) -> Result<(), AppError> {
        let package = parse_install_params(params)?.package;
        let spec = tools::install_spec(package);
        let progress = |fraction: Option<f64>, message: &str| {
            if let Err(e) = context.progress(fraction, message) {
                // Progress is informative; the installation itself goes on.
                log::warn!("Storing the progress of job {} failed: {e}", context.id());
            }
        };
        progress(
            None,
            &format!("Looking up the latest {}…", spec.display_name),
        );
        let release = latest_release(package, self.transport.as_ref())?;
        context.check_cancelled()?;
        let work_dir = self.temp_dir.join(package.key());
        let env = InstallEnv {
            transport: self.transport.as_ref(),
            tools_root: &self.tools_root,
            work_dir: &work_dir,
            cancel: context.cancel_flag(),
            progress: &progress,
        };
        if package == ToolPackage::Python {
            python_env::install(&release, &env)?;
        } else {
            install(&spec, &release, &env)?;
        }
        (self.on_installed)(package);
        Ok(())
    }

    fn recover(&self, params: &serde_json::Value) -> Result<(), AppError> {
        let package = parse_install_params(params)?.package;
        let _ = fs::remove_dir_all(self.temp_dir.join(package.key()));
        restore_pending(&self.tools_root, package).map(|_| ())
    }
}

/// Queues the installation of `package`. Refused where Muxo does not install it itself (Linux,
/// except for packages it installs everywhere) and while one of the same package is queued or
/// running.
pub fn enqueue_install(jobs: &JobManager, package: ToolPackage) -> Result<u32, AppError> {
    enqueue(jobs, package, "Install")
}

/// Queues an update of `package` to its newest release (D67): the same job as an installation,
/// which keeps the current programs until the new ones answered.
pub fn enqueue_update(jobs: &JobManager, package: ToolPackage) -> Result<u32, AppError> {
    enqueue(jobs, package, "Update")
}

fn enqueue(jobs: &JobManager, package: ToolPackage, verb: &str) -> Result<u32, AppError> {
    let name = package.display_name();
    if platform::install_route() != platform::InstallRoute::ToolsFolder
        && !tools::installs_everywhere(package)
    {
        return Err(AppError::InvalidState(format!(
            "Muxo installs {name} itself only on Windows. Use the install command shown in the Tools view."
        )));
    }
    if let Some(id) = jobs.find_active(JOB_KIND, package.key())? {
        return Err(AppError::InvalidState(format!(
            "{name} is already being installed or updated (job {id})."
        )));
    }
    jobs.enqueue(
        JOB_KIND,
        &format!("{verb} {name}"),
        Some(package.key()),
        &InstallParams { package },
    )
}

/// The newest release of a package Muxo can install, against the one that is there (D67).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolUpdate {
    pub package: ToolPackage,
    /// The newest version; `None` when it could not be looked up (`error` says why).
    pub latest: Option<String>,
    /// The version found, if any.
    pub installed: Option<String>,
    /// A newer version than the one found is out.
    pub newer: bool,
    pub error: Option<String>,
}

/// The version found of the package's first program, if any.
fn installed_version(package: &tools::PackageStatus) -> Option<String> {
    package.programs.first().and_then(|p| match &p.state {
        tools::ProgramState::Found { version, .. } => version.clone(),
        _ => None,
    })
}

/// The version to update `package` to (D67, D84): the last check found a newer release, Muxo
/// can install it, and the package does not have it yet (after an update the check's answer is
/// stale, the status is not).
pub fn pending_update(package: &tools::PackageStatus, updates: &[ToolUpdate]) -> Option<String> {
    let update = updates.iter().find(|u| u.package == package.package)?;
    let latest = update.latest.as_ref()?;
    (update.newer && package.installable && installed_version(package).as_ref() != Some(latest))
        .then(|| latest.clone())
}

/// Fills in `pending_update` of every package from the last check.
pub fn apply_pending_updates(status: &mut tools::ToolsStatus, updates: &[ToolUpdate]) {
    for package in &mut status.packages {
        package.pending_update = pending_update(package, updates);
    }
}

/// Looks up the newest release of every package in `status` Muxo can install (on demand only: it
/// goes to the internet). A package that fails to answer does not stop the others.
pub fn check_updates(transport: &dyn Transport, status: &tools::ToolsStatus) -> Vec<ToolUpdate> {
    status
        .packages
        .iter()
        .filter(|package| package.installable)
        .map(|package| {
            let installed = installed_version(package);
            match latest_release(package.package, transport) {
                Ok(release) => ToolUpdate {
                    package: package.package,
                    newer: installed
                        .as_deref()
                        .is_some_and(|installed| tools::is_newer(&release.version, installed)),
                    latest: Some(release.version),
                    installed,
                    error: None,
                },
                Err(e) => ToolUpdate {
                    package: package.package,
                    latest: None,
                    installed,
                    newer: false,
                    error: Some(e.to_string()),
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Answers of the real sources, fetched on 2026-11-21 (shortened where noted).
    const LATEST_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<mkvtoolnix-releases><latest-source><source-code-url>https://mkvtoolnix.download/sources/mkvtoolnix-103.0.tar.xz</source-code-url><url>https://mkvtoolnix.download/downloads.html</url><version>103.0</version></latest-source><latest-windows-binary><installer-url><amd64>https://mkvtoolnix.download/downloads.html#windows</amd64></installer-url></latest-windows-binary></mkvtoolnix-releases>"#;
    const SHA256_SUMS: &str = "d872cb78fef2e9d9831a7465d0e98a808a47847548cea44a41de53dc850a6aba  mkvtoolnix-32-bit-103.0-setup.exe
3bb4b6efe464c8b852a9813f6be4093fa61bb79229ea755b3a70c5fa42489421  mkvtoolnix-64-bit-103.0-setup.exe
1c3dd85e7e2e4412eb2f85d3c10731b4574de10bb7bc51e020ae90ab4b86dc88  mkvtoolnix-32-bit-103.0.zip
c860a10c707cb1ee587d1464f6171842f2ada3bb6f031dfff55fec75542f0417  mkvtoolnix-64-bit-103.0.zip
";

    /// GitHub's answer for alass' latest release, shortened to what Muxo reads (2026-11-24).
    fn alass_latest(tag: &str, digest: Option<&str>) -> String {
        let digest = digest.map_or("null".to_owned(), |d| format!("\"{d}\""));
        format!(
            r#"{{"tag_name":"{tag}","assets":[
              {{"name":"alass-linux64","browser_download_url":"https://github.com/kaegi/alass/releases/download/{tag}/alass-linux64","digest":{digest}}},
              {{"name":"alass-windows64.zip","browser_download_url":"https://github.com/kaegi/alass/releases/download/{tag}/alass-windows64.zip","digest":{digest}}}]}}"#
        )
    }

    #[test]
    fn alass_releases_need_a_checksum() {
        // 2.0.0 has none at GitHub: the one Muxo knows is used.
        let release = parse_alass_latest(&alass_latest("v2.0.0", None), "alass-linux64")
            .unwrap()
            .unwrap();
        assert_eq!(release.version, "2.0.0");
        assert!(release.binary);
        assert!(release.sha256.starts_with("7bd0b9ae"));
        let zip = parse_alass_latest(&alass_latest("v2.0.0", None), "alass-windows64.zip")
            .unwrap()
            .unwrap();
        assert!(!zip.binary && zip.sha256.starts_with("e81a72f9"));
        // A newer release: GitHub's own checksum, or none at all.
        let hash = "a".repeat(64);
        let newer = parse_alass_latest(
            &alass_latest("v2.1.0", Some(&format!("sha256:{hash}"))),
            "alass-linux64",
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            (newer.version.as_str(), newer.sha256.as_str()),
            ("2.1.0", hash.as_str())
        );
        assert!(matches!(
            parse_alass_latest(&alass_latest("v2.1.0", None), "alass-linux64"),
            Some(Err(AppError::ToolFailed(_)))
        ));
        // A tag that could change the URL, or no file for this system.
        assert!(parse_alass_latest(&alass_latest("v../x", None), "alass-linux64").is_none());
        assert!(parse_alass_latest(&alass_latest("v2.0.0", None), "alass-mac").is_none());
    }

    /// GitHub's answer for mpv's latest release, shortened to some of its assets (2026-12-02).
    fn mpv_latest(tag: &str, assets: &[(&str, Option<&str>)]) -> String {
        let assets: Vec<String> = assets
            .iter()
            .map(|(name, digest)| {
                let digest = digest.map_or("null".to_owned(), |d| format!("\"{d}\""));
                format!(
                    r#"{{"name":"{name}","browser_download_url":"https://github.com/mpv-player/mpv/releases/download/{tag}/{name}","digest":{digest}}}"#
                )
            })
            .collect();
        format!(r#"{{"tag_name":"{tag}","assets":[{}]}}"#, assets.join(","))
    }

    #[test]
    fn mpv_takes_the_static_mingw_build_with_its_checksum() {
        let full = "sha256:c7d4ff6a67dd33659f71d81efa56335fea2213c7522fd67235f3abf0d9ea1dbd";
        let other = Some("sha256:8dd69cbab079086765fa5d873c09513b2834b85d146c1301718a757e8c0595ef");
        let json = mpv_latest(
            "v0.42.0",
            &[
                ("libmpv-v0.42.0-x86_64-w64-mingw32-gpl.zip", other),
                ("mpv-v0.42.0-aarch64-w64-mingw32-full.zip", other),
                ("mpv-v0.42.0-x86_64-pc-windows-msvc-pdb.zip", other),
                ("mpv-v0.42.0-x86_64-pc-windows-msvc.zip", other),
                ("mpv-v0.42.0-x86_64-w64-mingw32-full.zip", Some(full)),
                ("mpv-v0.42.0-x86_64-w64-mingw32-full.zip.asc", other),
            ],
        );
        let release = parse_mpv_latest(&json).unwrap().unwrap();
        assert_eq!(release.version, "0.42.0");
        assert_eq!(
            release.archive_name,
            "mpv-v0.42.0-x86_64-w64-mingw32-full.zip"
        );
        assert_eq!(
            release.archive_url,
            "https://github.com/mpv-player/mpv/releases/download/v0.42.0/mpv-v0.42.0-x86_64-w64-mingw32-full.zip"
        );
        assert_eq!(release.sha256, full.trim_start_matches("sha256:"));
        assert!(!release.binary);
        assert!(check_url(&release.archive_url).is_ok());

        // 0.41.0 named the same build without "-full".
        let older = mpv_latest("v0.41.0", &[("mpv-v0.41.0-x86_64-w64-mingw32.zip", other)]);
        assert_eq!(
            parse_mpv_latest(&older).unwrap().unwrap().archive_name,
            "mpv-v0.41.0-x86_64-w64-mingw32.zip"
        );
        // Without GitHub's checksum Muxo does not install it.
        let unchecked = mpv_latest(
            "v0.42.0",
            &[("mpv-v0.42.0-x86_64-w64-mingw32-full.zip", None)],
        );
        assert!(matches!(
            parse_mpv_latest(&unchecked),
            Some(Err(AppError::ToolFailed(_)))
        ));
        // Only other builds, a tag that is no version, or one that could change the name.
        let msvc_only = mpv_latest(
            "v0.42.0",
            &[("mpv-v0.42.0-x86_64-pc-windows-msvc.zip", other)],
        );
        assert!(parse_mpv_latest(&msvc_only).is_none());
        let nightly = mpv_latest(
            "git-release",
            &[("mpv-v0.42.0-x86_64-w64-mingw32-full.zip", other)],
        );
        assert!(parse_mpv_latest(&nightly).is_none());
        let traversal = mpv_latest("v../x", &[("mpv-v../x-x86_64-w64-mingw32-full.zip", other)]);
        assert!(parse_mpv_latest(&traversal).is_none());
    }

    #[test]
    fn planned_files_of_mpv_are_its_program_at_the_top_of_the_zip() {
        let files = planned_files(&tools::install_spec(ToolPackage::Mpv));
        let exe = platform::executable_name("mpv");
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].archive_path, exe);
        assert_eq!(files[0].target, format!("mpv/{exe}"));
    }

    /// GitHub's answer for LAPSE's latest release, shortened to what Muxo reads (2026-12-03).
    fn lapse_latest(tag: &str, digest: Option<&str>) -> String {
        let digest = digest.map_or("null".to_owned(), |d| format!("\"{d}\""));
        format!(
            r#"{{"tag_name":"{tag}","assets":[
              {{"name":"lapse-linux-amd64","browser_download_url":"https://github.com/Schwponaco-org/lapse/releases/download/{tag}/lapse-linux-amd64","digest":{digest}}},
              {{"name":"lapse-linux-amd64.tar.gz","browser_download_url":"https://github.com/Schwponaco-org/lapse/releases/download/{tag}/lapse-linux-amd64.tar.gz","digest":{digest}}},
              {{"name":"lapse-windows-x64.zip","browser_download_url":"https://github.com/Schwponaco-org/lapse/releases/download/{tag}/lapse-windows-x64.zip","digest":{digest}}}]}}"#
        )
    }

    #[test]
    fn lapse_takes_its_archive_with_github_s_checksum() {
        let hash = "61d1c9a4c2d91bcfb6cc8ce61ce520d876045d82b2cd690b757efab6e5d19401";
        let json = lapse_latest("v2.5.1", Some(&format!("sha256:{hash}")));
        for asset in ["lapse-windows-x64.zip", "lapse-linux-amd64.tar.gz"] {
            let release = parse_lapse_latest(&json, asset).unwrap().unwrap();
            assert_eq!(release.version, "2.5.1");
            assert_eq!(release.archive_name, asset);
            assert!(release.archive_url.ends_with(&format!("/v2.5.1/{asset}")));
            assert_eq!(release.sha256, hash);
            assert!(!release.binary, "an archive, with the speech model");
            assert!(check_url(&release.archive_url).is_ok());
        }
        assert!(LAPSE_ASSET.ends_with(".zip") || LAPSE_ASSET.ends_with(".tar.gz"));
        assert!(matches!(
            parse_lapse_latest(&lapse_latest("v2.5.1", None), LAPSE_ASSET),
            Some(Err(AppError::ToolFailed(_)))
        ));
        // A tag that is no version, or a missing archive.
        assert!(parse_lapse_latest(&lapse_latest("v../x", None), LAPSE_ASSET).is_none());
        assert!(parse_lapse_latest(&lapse_latest("2.5.1", None), LAPSE_ASSET).is_none());
        assert!(parse_lapse_latest(&json, "lapse-macos-arm64.tar.gz").is_none());
    }

    #[test]
    fn planned_files_of_lapse_are_its_program_and_the_files_it_needs() {
        let files = planned_files(&tools::install_spec(ToolPackage::Lapse));
        let exe = platform::executable_name("lapse");
        let layout: Vec<_> = files
            .iter()
            .map(|f| (f.archive_path.as_str(), f.target.as_str(), f.program))
            .collect();
        let onnxruntime = if cfg!(windows) {
            "onnxruntime.dll"
        } else {
            "libonnxruntime.so"
        };
        assert_eq!(
            layout,
            [
                (exe.as_str(), format!("lapse/{exe}").as_str(), true),
                (onnxruntime, format!("lapse/{onnxruntime}").as_str(), false),
                ("silero_vad.onnx", "lapse/silero_vad.onnx", false),
            ]
        );
    }

    /// The Linux archive of LAPSE is a `.tar.gz` with one top folder (its package.sh), here also
    /// with `./` before the names as some tar programs write them.
    #[test]
    fn a_tar_gz_gives_the_planned_files_from_below_its_top_folder() {
        let dir = std::env::temp_dir().join(format!("muxo-test-tar-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let files = planned_files(&tools::install_spec(ToolPackage::Lapse));
        let build = |name: &str, entries: &[(String, &[u8])]| {
            let path = dir.join(name);
            let gz = flate2::write::GzEncoder::new(
                File::create(&path).unwrap(),
                flate2::Compression::fast(),
            );
            let mut tar = tar::Builder::new(gz);
            for (entry, content) in entries {
                let mut header = tar::Header::new_gnu();
                header.set_size(content.len() as u64);
                header.set_mode(0o755);
                header.set_cksum();
                tar.append_data(&mut header, entry, *content).unwrap();
            }
            tar.into_inner().unwrap().finish().unwrap();
            path
        };
        let top = "./lapse-linux-amd64";
        let mut entries: Vec<(String, &[u8])> = files
            .iter()
            .map(|f| (format!("{top}/{}", f.archive_path), f.target.as_bytes()))
            .collect();
        entries.push((format!("{top}/LICENSE"), b"GPL"));
        let archive = build("lapse.tar.gz", &entries);

        let out = dir.join("out");
        extract(&archive, &files, &out, &AtomicBool::new(false)).unwrap();
        for file in &files {
            let written = fs::read(out.join(&file.target)).unwrap();
            assert_eq!(written, file.target.as_bytes());
        }
        assert!(
            !out.join("lapse").join("LICENSE").exists(),
            "only planned files"
        );

        // A file twice, or one missing: refused like in a zip.
        let mut twice = entries.clone();
        twice.push((format!("{top}/silero_vad.onnx"), b"again"));
        let error = extract(
            &build("twice.tar.gz", &twice),
            &files,
            &out,
            &AtomicBool::new(false),
        );
        assert!(matches!(error, Err(AppError::ToolFailed(m)) if m.contains("more than once")));
        let missing = &entries[..1];
        let error = extract(
            &build("missing.tar.gz", missing),
            &files,
            &out,
            &AtomicBool::new(false),
        );
        assert!(matches!(error, Err(AppError::ToolFailed(m)) if m.contains("contains no")));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn github_hosts_are_allowed_for_alass() {
        for url in [
            "https://api.github.com/repos/kaegi/alass/releases/latest",
            "https://github.com/kaegi/alass/releases/download/v2.0.0/alass-linux64",
            "https://release-assets.githubusercontent.com/x",
        ] {
            assert!(check_url(url).is_ok(), "{url}");
        }
        assert!(check_url("https://gist.github.com/x").is_err());
    }

    #[test]
    fn parses_the_mkvtoolnix_sources() {
        assert_eq!(
            parse_mkvtoolnix_latest(LATEST_XML).as_deref(),
            Some("103.0")
        );
        assert_eq!(
            parse_sha256_sums(SHA256_SUMS, "mkvtoolnix-64-bit-103.0.zip").as_deref(),
            Some("c860a10c707cb1ee587d1464f6171842f2ada3bb6f031dfff55fec75542f0417")
        );
        assert_eq!(
            parse_sha256_sums(SHA256_SUMS, "mkvtoolnix-64-bit-103.0.7z"),
            None
        );
        // A version that could change the URL is refused.
        assert_eq!(
            parse_mkvtoolnix_latest("<latest-source><version>../x</version></latest-source>"),
            None
        );
    }

    #[test]
    fn parses_the_ffmpeg_sources() {
        assert_eq!(parse_plain_version("9.1\n").as_deref(), Some("9.1"));
        assert_eq!(parse_plain_version("9.1-beta"), None);
        assert_eq!(
            parse_bare_sha256("b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd\n")
                .as_deref(),
            Some("b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd")
        );
        assert_eq!(parse_bare_sha256("not a hash"), None);
    }

    #[test]
    fn only_https_urls_to_the_tool_hosts_are_allowed() {
        assert!(check_url("https://mkvtoolnix.download/latest-release.xml").is_ok());
        assert!(check_url("HTTPS://WWW.GYAN.DEV/ffmpeg/builds/release-version").is_ok());
        assert!(check_url("http://www.gyan.dev/ffmpeg").is_err());
        assert!(check_url("https://evil.example/www.gyan.dev").is_err());
        assert!(check_url("https://www.gyan.dev.evil.example/").is_err());
        assert!(check_url("https://user@www.gyan.dev/").is_err());
        assert!(check_url("https://www.gyan.dev:8443/").is_err());
        assert!(check_url("ftp://www.gyan.dev/").is_err());
    }

    #[test]
    fn redirects_are_resolved_and_then_checked() {
        let current = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";
        // As observed: an absolute redirect to the versioned package on the same host.
        let next = resolve_redirect(
            current,
            "https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-9.1-essentials_build.zip",
        )
        .unwrap();
        assert!(check_url(&next).is_ok());
        assert_eq!(
            resolve_redirect(current, "/ffmpeg/builds/packages/x.zip").unwrap(),
            "https://www.gyan.dev/ffmpeg/builds/packages/x.zip"
        );
        // A redirect to another host resolves, but the next request refuses it.
        let elsewhere = resolve_redirect(current, "https://downloads.example/x.zip").unwrap();
        assert!(check_url(&elsewhere).is_err());
        let downgrade = resolve_redirect(current, "http://www.gyan.dev/x.zip").unwrap();
        assert!(check_url(&downgrade).is_err());
        assert!(resolve_redirect(current, "x.zip").is_err());
    }

    #[test]
    fn safe_join_refuses_paths_that_leave_the_root() {
        let root = Path::new("tools");
        assert_eq!(
            safe_join(root, "ffmpeg/bin/ffprobe.exe").unwrap(),
            root.join("ffmpeg").join("bin").join("ffprobe.exe")
        );
        for bad in ["../x", "a/../../x", "/x", "", "a//b", "C:/x", "a\\..\\x"] {
            assert!(safe_join(root, bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn planned_files_follow_the_archive_layout() {
        let files = planned_files(&tools::install_spec(ToolPackage::Ffmpeg));
        let exe = platform::executable_name("ffprobe");
        assert_eq!(files[0].archive_path, format!("bin/{exe}"));
        assert_eq!(files[0].target, format!("ffmpeg/bin/{exe}"));
        let files = planned_files(&tools::install_spec(ToolPackage::MkvToolNix));
        let exe = platform::executable_name("mkvmerge");
        assert_eq!(files[0].archive_path, exe);
        assert_eq!(files[0].target, format!("mkvtoolnix/{exe}"));
    }
}
