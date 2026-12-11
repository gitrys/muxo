//! The external programs Muxo needs (D15): where they are, which version they report and what the
//! user can do when one is missing.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::mkvmerge;
use crate::platform::{self, InstallRoute, Tool, ToolSource};
use crate::python_env;

const VERSION_TIMEOUT: Duration = Duration::from_secs(10);

/// MKVToolNix releases below this one lack security fixes (101.0 and 102.0, recorded by the old app
/// from MKVToolNix's NEWS.md). Older versions still work; Muxo only warns.
const MKVTOOLNIX_SECURE_FROM: [u32; 2] = [102, 0];

/// The oldest 7-Zip that gets archives from others (Jimaku, D197): 25.00 fixes CVE-2025-53816
/// (RAR5) after 24.07 fixed CVE-2024-11477 (Zstandard), both memory errors while reading a crafted
/// archive (audit 2026-12-11 ta08 N1, D204). An older or unknown version (p7zip) does not.
pub const SEVEN_ZIP_SAFE_FROM: [u32; 2] = [25, 0];

/// Whether the 7-Zip of this version may open archives from others (D204); an unknown version
/// may not.
pub fn seven_zip_safe(version: Option<&str>) -> bool {
    version.and_then(|v| version_at_least(v, &SEVEN_ZIP_SAFE_FROM)) == Some(true)
}

/// The 7-Zip for an archive downloaded from others (D204), or why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SevenZipForDownloads {
    Ready(PathBuf),
    Missing,
    /// Found, but older than [`SEVEN_ZIP_SAFE_FROM`]; the version it named, if any.
    TooOld(Option<String>),
}

pub const MKVPROPEDIT: Tool = Tool {
    name: "mkvpropedit",
    folder: "mkvtoolnix",
    env_var: "MUXO_MKVPROPEDIT",
};

/// The gyan.dev package keeps its programs in `bin/`.
pub const FFPROBE: Tool = Tool {
    name: "ffprobe",
    folder: "ffmpeg/bin",
    env_var: "MUXO_FFPROBE",
};

pub const FFMPEG: Tool = Tool {
    name: "ffmpeg",
    folder: "ffmpeg/bin",
    env_var: "MUXO_FFMPEG",
};

/// 7-Zip, optional (D61): opens RAR and 7z archives in the folder sidebar and from Jimaku (D197). Not installed by
/// Muxo: the full 7-Zip with RAR support comes as an installer; Muxo looks for it.
pub const SEVEN_ZIP: Tool = Tool {
    name: "7z",
    folder: "7zip",
    env_var: "MUXO_7ZIP",
};

/// The name of 7-Zip's own Linux build (`7zip` package: `7zz`).
const SEVEN_ZIP_LINUX: Tool = Tool {
    name: "7zz",
    folder: "7zip",
    env_var: "MUXO_7ZIP",
};

/// mpv, optional (D64): plays a film with a chosen subtitle track in its own window (D6). On
/// Windows Muxo installs and updates it from mpv's own GitHub releases (D115); on Linux it comes
/// from the distribution.
pub const MPV: Tool = Tool {
    name: "mpv",
    folder: "mpv",
    env_var: "MUXO_MPV",
};

/// alass, optional (D67): syncs subtitles to the audio. Muxo installs and updates it itself, on
/// Windows and Linux, from its GitHub releases (3a-0).
pub const ALASS: Tool = Tool {
    name: "alass-cli",
    folder: "alass",
    env_var: "MUXO_ALASS",
};

/// LAPSE, optional (D121): syncs subtitles to the audio. Muxo installs and updates it itself, on
/// Windows and Linux, from its GitHub releases, with the speech model and onnxruntime it ships.
pub const LAPSE: Tool = Tool {
    name: "lapse",
    folder: "lapse",
    env_var: "MUXO_LAPSE",
};

/// The onnxruntime library LAPSE loads from its own folder for the Silero speech model; without
/// it LAPSE falls back to a weaker detector (libfvad).
const LAPSE_ONNXRUNTIME: &str = if cfg!(windows) {
    "onnxruntime.dll"
} else {
    "libonnxruntime.so"
};

/// Python with the sync engines ffsubsync and autosubsync, optional (D69): Muxo's own environment
/// below `tools/python/` (python-build-standalone), found by [`python_env::locate`], never one
/// from the `PATH`, which would lack them.
pub const PYTHON: Tool = Tool {
    name: if cfg!(windows) { "python" } else { "python3" },
    folder: "python",
    env_var: "MUXO_PYTHON",
};

/// Whether an optional program Muxo does not install (7-Zip, D61) is there and which; missing it
/// is no warning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OptionalToolStatus {
    pub display_name: String,
    /// What it adds, e.g. "Opens RAR and 7z archives in the folder sidebar".
    pub purpose: String,
    pub state: ProgramState,
    /// Where to get it, while it is missing or too old.
    pub hint: Option<String>,
    /// Found, but too old for files from others (7-Zip and Jimaku, D204); it still opens the
    /// user's own archives.
    pub too_old: bool,
}

/// A package of programs that is installed as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum ToolPackage {
    #[serde(rename = "mkvtoolnix")]
    MkvToolNix,
    #[serde(rename = "ffmpeg")]
    Ffmpeg,
    #[serde(rename = "alass")]
    Alass,
    #[serde(rename = "python")]
    Python,
    #[serde(rename = "mpv")]
    Mpv,
    #[serde(rename = "lapse")]
    Lapse,
}

impl ToolPackage {
    /// Stable name for folders and job subjects, the same as its JSON form.
    pub fn key(self) -> &'static str {
        match self {
            ToolPackage::MkvToolNix => "mkvtoolnix",
            ToolPackage::Ffmpeg => "ffmpeg",
            ToolPackage::Alass => "alass",
            ToolPackage::Python => "python",
            ToolPackage::Mpv => "mpv",
            ToolPackage::Lapse => "lapse",
        }
    }

    pub fn display_name(self) -> &'static str {
        package_info(self).display_name
    }
}

/// How a program prints its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionStyle {
    /// `mkvmerge --version` prints `mkvmerge v103.0 ('The Darkness') 64-bit`.
    MkvToolNix,
    /// `ffprobe -version` prints `ffprobe version 9.0.2-essentials_build-www.gyan.dev …`.
    Ffmpeg,
    /// `alass-cli --version` prints `alass-cli 2.0.0`.
    Alass,
    /// `python --version` prints `Python 3.12.16`.
    Python,
    /// `mpv --version` prints `mpv v0.42.0 Copyright …` (release), `mpv v0.42.0-38-gbcde6b93c …`
    /// (git build) or `mpv 0.40.0 …` (Debian/Ubuntu).
    Mpv,
    /// `lapse --version` prints only `2.5.1`.
    Lapse,
}

impl VersionStyle {
    fn argument(self) -> &'static str {
        match self {
            VersionStyle::MkvToolNix
            | VersionStyle::Alass
            | VersionStyle::Python
            | VersionStyle::Mpv
            | VersionStyle::Lapse => "--version",
            VersionStyle::Ffmpeg => "-version",
        }
    }
}

/// A program Muxo runs and how to ask it for its version.
#[derive(Debug, Clone, Copy)]
pub struct Program {
    pub tool: Tool,
    pub style: VersionStyle,
}

struct PackageInfo {
    package: ToolPackage,
    display_name: &'static str,
    programs: &'static [Program],
    /// Debian/Ubuntu package that contains the programs.
    apt_package: &'static str,
    /// Folder of the programs inside the Windows archive, below its top folder ("" or "bin").
    archive_dir: &'static str,
    /// Other files the programs need, installed next to them (LAPSE: its speech model).
    extra_files: &'static [&'static str],
    /// Muxo works without it (a feature needs it); missing it is no warning.
    optional: bool,
    /// Muxo installs it on Linux too (no distribution has it), not only on Windows.
    everywhere: bool,
}

const PACKAGES: [PackageInfo; 6] = [
    PackageInfo {
        package: ToolPackage::MkvToolNix,
        display_name: "MKVToolNix",
        programs: &[
            Program {
                tool: mkvmerge::TOOL,
                style: VersionStyle::MkvToolNix,
            },
            Program {
                tool: MKVPROPEDIT,
                style: VersionStyle::MkvToolNix,
            },
        ],
        apt_package: "mkvtoolnix",
        archive_dir: "",
        extra_files: &[],
        optional: false,
        everywhere: false,
    },
    PackageInfo {
        package: ToolPackage::Ffmpeg,
        display_name: "ffmpeg",
        programs: &[
            Program {
                tool: FFPROBE,
                style: VersionStyle::Ffmpeg,
            },
            Program {
                tool: FFMPEG,
                style: VersionStyle::Ffmpeg,
            },
        ],
        apt_package: "ffmpeg",
        archive_dir: "bin",
        extra_files: &[],
        optional: false,
        everywhere: false,
    },
    PackageInfo {
        package: ToolPackage::Alass,
        display_name: "alass",
        programs: &[Program {
            tool: ALASS,
            style: VersionStyle::Alass,
        }],
        apt_package: "",
        archive_dir: "bin",
        extra_files: &[],
        optional: true,
        everywhere: true,
    },
    PackageInfo {
        package: ToolPackage::Python,
        display_name: "Python (sync engines)",
        programs: &[Program {
            tool: PYTHON,
            style: VersionStyle::Python,
        }],
        apt_package: "",
        // Installed as a whole tree by `python_env`, not program by program.
        archive_dir: "",
        extra_files: &[],
        optional: true,
        everywhere: true,
    },
    PackageInfo {
        package: ToolPackage::Mpv,
        display_name: "mpv",
        programs: &[Program {
            tool: MPV,
            style: VersionStyle::Mpv,
        }],
        apt_package: "mpv",
        // The official Windows build is one static mpv.exe at the top of the zip (D115).
        archive_dir: "",
        extra_files: &[],
        optional: true,
        everywhere: false,
    },
    PackageInfo {
        package: ToolPackage::Lapse,
        display_name: "LAPSE",
        programs: &[Program {
            tool: LAPSE,
            style: VersionStyle::Lapse,
        }],
        apt_package: "",
        // lapse-windows-x64.zip and lapse-linux-amd64.tar.gz: one top folder with the program,
        // onnxruntime and the Silero model (its release script, package.sh, 2.5.1).
        archive_dir: "",
        extra_files: &[LAPSE_ONNXRUNTIME, "silero_vad.onnx"],
        optional: true,
        everywhere: true,
    },
];

#[expect(
    clippy::expect_used,
    reason = "PACKAGES is a constant with an entry for every ToolPackage; \
              see the test every_tool_package_has_its_entry"
)]
fn package_info(package: ToolPackage) -> &'static PackageInfo {
    PACKAGES
        .iter()
        .find(|info| info.package == package)
        .expect("every ToolPackage has an entry in PACKAGES")
}

/// Every package, in the order of the Tools page.
pub fn packages() -> impl Iterator<Item = ToolPackage> {
    PACKAGES.iter().map(|info| info.package)
}

/// True if Muxo installs `package` on Linux too (D67), not only on Windows.
pub fn installs_everywhere(package: ToolPackage) -> bool {
    package_info(package).everywhere
}

/// What installing a package means: which programs, where they sit in the archive.
#[derive(Debug, Clone)]
pub struct InstallSpec {
    pub package: ToolPackage,
    pub display_name: String,
    pub programs: Vec<Program>,
    /// Folder of the programs inside the archive, below its top folder ("" or "bin").
    pub archive_dir: String,
    /// Other files from the same archive folder, installed next to the first program.
    pub extra_files: Vec<String>,
}

pub fn install_spec(package: ToolPackage) -> InstallSpec {
    let info = package_info(package);
    InstallSpec {
        package,
        display_name: info.display_name.to_owned(),
        programs: info.programs.to_vec(),
        archive_dir: info.archive_dir.to_owned(),
        extra_files: info.extra_files.iter().map(|f| (*f).to_owned()).collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ProgramState {
    /// The program started and answered. `version` is `None` when its output holds no version
    /// number (e.g. development builds of ffmpeg).
    Found {
        path: String,
        source: ToolSource,
        version: Option<String>,
    },
    Missing,
    /// The program exists but could not be started or ended with an error.
    Broken {
        path: String,
        error: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProgramStatus {
    pub name: String,
    pub state: ProgramState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PackageStatus {
    pub package: ToolPackage,
    pub display_name: String,
    /// Every program of the package was found and answered.
    pub ready: bool,
    pub programs: Vec<ProgramStatus>,
    /// What the user can do; set when a program is missing or broken.
    pub hint: Option<String>,
    /// Set when the package works but should be updated.
    pub warning: Option<String>,
    /// Muxo can download and install it itself (Windows, D15; alass also on Linux, D67); not while
    /// a folder is chosen.
    pub installable: bool,
    /// Muxo works without it; missing it is no warning ("Not installed").
    pub optional: bool,
    /// The folder chosen for the package under Settings › Tools (D30); `None` for the automatic
    /// search.
    pub folder: Option<String>,
    /// The version to update to, from the last update check (D67, D84); `None` without one.
    /// Filled in by `tool_install::apply_pending_updates`.
    pub pending_update: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolsStatus {
    pub packages: Vec<PackageStatus>,
    /// 7-Zip for RAR and 7z (D61). mpv is a package since D115.
    pub seven_zip: OptionalToolStatus,
}

/// The folder the user chose for each package (D30); `None` means the automatic search.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolFolders {
    pub mkvtoolnix: Option<String>,
    pub ffmpeg: Option<String>,
    /// Missing in settings saved before D67.
    #[serde(default)]
    pub alass: Option<String>,
    /// Missing in settings saved before D69.
    #[serde(default)]
    pub python: Option<String>,
    /// Missing in settings saved before D115.
    #[serde(default)]
    pub mpv: Option<String>,
    /// Missing in settings saved before D121.
    #[serde(default)]
    pub lapse: Option<String>,
}

impl ToolFolders {
    pub fn get(&self, package: ToolPackage) -> Option<&str> {
        match package {
            ToolPackage::MkvToolNix => self.mkvtoolnix.as_deref(),
            ToolPackage::Ffmpeg => self.ffmpeg.as_deref(),
            ToolPackage::Alass => self.alass.as_deref(),
            ToolPackage::Python => self.python.as_deref(),
            ToolPackage::Mpv => self.mpv.as_deref(),
            ToolPackage::Lapse => self.lapse.as_deref(),
        }
    }

    pub fn set(&mut self, package: ToolPackage, folder: Option<String>) {
        match package {
            ToolPackage::MkvToolNix => self.mkvtoolnix = folder,
            ToolPackage::Ffmpeg => self.ffmpeg = folder,
            ToolPackage::Alass => self.alass = folder,
            ToolPackage::Python => self.python = folder,
            ToolPackage::Mpv => self.mpv = folder,
            ToolPackage::Lapse => self.lapse = folder,
        }
    }
}

/// Where Muxo looks for its programs (D15, D30): in the folder the user chose for the program's
/// package, else the automatic search (environment variable, `tools/`, `PATH`). Shared by the
/// jobs, so a change in the settings applies from their next run on.
#[derive(Debug, Default)]
pub struct ToolLocator {
    roots: Vec<PathBuf>,
    folders: Mutex<ToolFolders>,
}

impl ToolLocator {
    /// The automatic search below `roots` (see [`platform::locate_tool`]), no folder chosen.
    pub fn new(roots: Vec<PathBuf>) -> ToolLocator {
        ToolLocator {
            roots,
            folders: Mutex::default(),
        }
    }

    pub fn folders(&self) -> ToolFolders {
        self.folders
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn set_folders(&self, folders: ToolFolders) {
        *self.folders.lock().unwrap_or_else(PoisonError::into_inner) = folders;
    }

    pub fn find(&self, tool: &Tool) -> Result<PathBuf, AppError> {
        self.locate(tool).map(|(path, _)| path)
    }

    /// 7-Zip (D61): `MUXO_7ZIP`, `tools/7zip/`, the `PATH`, and on Windows its usual install
    /// folder, where the installer puts it without touching the `PATH`. On Linux `7zz` (7-Zip's
    /// own build) comes before `7z`, which on many systems is still the unmaintained p7zip 16.02
    /// (D204).
    pub fn seven_zip(&self) -> Option<(PathBuf, ToolSource)> {
        if !cfg!(windows)
            && let Ok(found) = platform::locate_tool(&SEVEN_ZIP_LINUX, &self.roots)
        {
            return Some(found);
        }
        if let Ok(found) = platform::locate_tool(&SEVEN_ZIP, &self.roots) {
            return Some(found);
        }
        ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"]
            .iter()
            .filter(|_| cfg!(windows))
            .filter_map(std::env::var_os)
            .map(|dir| PathBuf::from(dir).join("7-Zip").join("7z.exe"))
            .find(|path| path.is_file())
            .map(|path| (path, ToolSource::Installed))
    }

    /// The 7-Zip for archives from others (D204): only one of at least [`SEVEN_ZIP_SAFE_FROM`],
    /// asked for its version each time (a short `7z i`), so an update counts at once.
    pub fn seven_zip_for_downloads(&self) -> SevenZipForDownloads {
        let Some((path, _)) = self.seven_zip() else {
            return SevenZipForDownloads::Missing;
        };
        let version = platform::run(&path, ["i"], VERSION_TIMEOUT)
            .ok()
            .filter(|output| output.exit_code == Some(0))
            .and_then(|output| seven_zip_version(&String::from_utf8_lossy(&output.stdout)));
        if seven_zip_safe(version.as_deref()) {
            SevenZipForDownloads::Ready(path)
        } else {
            SevenZipForDownloads::TooOld(version)
        }
    }

    /// mpv (D64): the folder chosen for it, else `MUXO_MPV`, `tools/mpv/`, the `PATH` (D115).
    pub fn mpv(&self) -> Option<(PathBuf, ToolSource)> {
        self.locate(&MPV).ok()
    }

    /// Like [`ToolLocator::find`], and also tells where the tool was found. A chosen folder is the
    /// only place looked at: a program missing there is missing, so a wrong folder shows.
    pub fn locate(&self, tool: &Tool) -> Result<(PathBuf, ToolSource), AppError> {
        let chosen = package_of(tool).and_then(|package| {
            self.folders()
                .get(package)
                .map(|folder| (package, PathBuf::from(folder)))
        });
        let Some((package, folder)) = chosen else {
            // Python only from Muxo's own environment (D69): one from the PATH lacks the engines.
            if package_of(tool) == Some(ToolPackage::Python) {
                return python_env::locate(tool, &self.roots);
            }
            return platform::locate_tool(tool, &self.roots);
        };
        let path = folder.join(platform::executable_name(tool.name));
        if path.is_file() {
            Ok((path, ToolSource::Setting))
        } else {
            Err(AppError::ToolNotFound(format!(
                "{} is not in the folder chosen for {} ({}). Choose another folder or the \
                 automatic search under Settings › Tools.",
                tool.name,
                package.display_name(),
                folder.display()
            )))
        }
    }
}

/// The package a program belongs to; `None` for a program of no package.
fn package_of(tool: &Tool) -> Option<ToolPackage> {
    PACKAGES
        .iter()
        .find(|info| info.programs.iter().any(|p| p.tool.name == tool.name))
        .map(|info| info.package)
}

/// The file names of the package's programs that are not in `folder`, e.g. `["mkvpropedit.exe"]`.
pub fn missing_in_folder(package: ToolPackage, folder: &Path) -> Vec<String> {
    package_info(package)
        .programs
        .iter()
        .map(|p| platform::executable_name(p.tool.name))
        .filter(|file| !folder.join(file).is_file())
        .collect()
}

/// Checks every program Muxo needs. Runs each found program once to read its version, so it takes
/// a moment; call it off the UI thread.
pub fn check_tools(locator: &ToolLocator) -> ToolsStatus {
    let route = platform::install_route();
    let folders = locator.folders();
    ToolsStatus {
        packages: PACKAGES
            .iter()
            .map(|info| check_package(info, locator, folders.get(info.package), route))
            .collect(),
        seven_zip: check_seven_zip(locator),
    }
}

/// Runs an optional program found at `found` with `args` and reads its version from what it
/// prints; a failing run makes it "broken" with the reason.
fn check_optional(
    display_name: &str,
    found: Option<(PathBuf, ToolSource)>,
    args: &[&str],
    version: fn(&str) -> Option<String>,
) -> ProgramState {
    match found {
        None => ProgramState::Missing,
        Some((path, source)) => match platform::run(&path, args, VERSION_TIMEOUT) {
            Ok(output) if output.exit_code == Some(0) => ProgramState::Found {
                path: path.to_string_lossy().into_owned(),
                source,
                version: version(&String::from_utf8_lossy(&output.stdout)),
            },
            Ok(output) => ProgramState::Broken {
                path: path.to_string_lossy().into_owned(),
                error: format!(
                    "{display_name} ended with exit code {:?}.",
                    output.exit_code
                ),
            },
            Err(e) => ProgramState::Broken {
                path: path.to_string_lossy().into_owned(),
                error: e.to_string(),
            },
        },
    }
}

/// Finds 7-Zip and reads its version from the banner it prints for `i`.
fn check_seven_zip(locator: &ToolLocator) -> OptionalToolStatus {
    let state = check_optional("7-Zip", locator.seven_zip(), &["i"], seven_zip_version);
    let get = if cfg!(windows) {
        "Install 7-Zip from 7-zip.org, or put 7z.exe and 7z.dll into tools/7zip/."
    } else {
        "Install 7-Zip (Debian/Ubuntu: the packages 7zip and, for RAR, 7zip-rar)."
    };
    let minimum = SEVEN_ZIP_SAFE_FROM.map(|n| format!("{n:02}")).join(".");
    let too_old = matches!(&state, ProgramState::Found { version, .. } if !seven_zip_safe(version.as_deref()));
    let hint = match &state {
        ProgramState::Missing => Some(get.to_owned()),
        ProgramState::Found { version, .. } if too_old => Some(format!(
            "{} is too old for RAR and 7z from Jimaku: older versions have known security holes when reading such archives. Update to 7-Zip {minimum} or newer. {get}",
            version
                .as_deref()
                .map_or_else(|| "This 7-Zip".to_owned(), |v| format!("7-Zip {v}")),
        )),
        _ => None,
    };
    OptionalToolStatus {
        display_name: "7-Zip".to_owned(),
        purpose: "Opens RAR and 7z archives in the folder sidebar and from Jimaku".to_owned(),
        state,
        hint,
        too_old,
    }
}

/// The version in 7-Zip's banner ("7-Zip 24.08 (x64) : Copyright …", "7-Zip (z) 26.00 …").
pub fn seven_zip_version(output: &str) -> Option<String> {
    let line = output
        .lines()
        .find(|l| l.trim_start().starts_with("7-Zip"))?;
    line.split_whitespace()
        .find(|word| word.starts_with(|c: char| c.is_ascii_digit()) && word.contains('.'))
        .map(str::to_owned)
}

fn check_package(
    info: &PackageInfo,
    locator: &ToolLocator,
    chosen: Option<&str>,
    route: InstallRoute,
) -> PackageStatus {
    let programs: Vec<ProgramStatus> = info
        .programs
        .iter()
        .map(|program| check_program(program, locator))
        .collect();
    let ready = programs
        .iter()
        .all(|p| matches!(p.state, ProgramState::Found { .. }));
    let warning = match info.package {
        ToolPackage::MkvToolNix => mkvtoolnix_warning(&programs),
        ToolPackage::Ffmpeg
        | ToolPackage::Alass
        | ToolPackage::Python
        | ToolPackage::Mpv
        | ToolPackage::Lapse => None,
    };
    let hint = (!ready).then(|| match chosen {
        // Installing does not help while a folder is chosen: Muxo looks only there.
        Some(folder) => format!(
            "Muxo looks only in the folder chosen for {} ({folder}). Choose the folder that holds \
             its programs, or the automatic search under Settings › Tools.",
            info.display_name
        ),
        None => install_hint(info, route),
    });
    PackageStatus {
        package: info.package,
        display_name: info.display_name.to_owned(),
        ready,
        hint,
        warning,
        installable: (route == InstallRoute::ToolsFolder || info.everywhere) && chosen.is_none(),
        optional: info.optional,
        programs,
        folder: chosen.map(str::to_owned),
        pending_update: None,
    }
}

/// Finds one program and asks it for its version.
pub fn check_program(program: &Program, locator: &ToolLocator) -> ProgramStatus {
    let name = program.tool.name.to_owned();
    let Ok((path, source)) = locator.locate(&program.tool) else {
        return ProgramStatus {
            name,
            state: ProgramState::Missing,
        };
    };
    let shown_path = path.display().to_string();
    let state = match read_version(program, &path) {
        Ok(version) => ProgramState::Found {
            path: shown_path,
            source,
            version,
        },
        Err(error) => ProgramState::Broken {
            path: shown_path,
            error: error.to_string(),
        },
    };
    ProgramStatus { name, state }
}

/// Runs the program at `path` with its version argument. `Ok(None)` when it answered without a
/// version number; an error when it did not start or ended with an error.
pub fn read_version(program: &Program, path: &Path) -> Result<Option<String>, AppError> {
    let name = program.tool.name;
    let argument = program.style.argument();
    let output = platform::run(path, [argument], VERSION_TIMEOUT)?;
    if output.exit_code != Some(0) {
        return Err(AppError::ToolFailed(
            format!(
                "{name} {argument} ended with exit code {:?}. {}",
                output.exit_code,
                output.messages()
            )
            .trim_end()
            .to_owned(),
        ));
    }
    Ok(parse_version(
        program.style,
        name,
        &String::from_utf8_lossy(&output.stdout),
    ))
}

/// Reads the version number from a program's version output, e.g. `103.0` or `9.0.2`.
pub fn parse_version(style: VersionStyle, name: &str, output: &str) -> Option<String> {
    let marker = match style {
        VersionStyle::MkvToolNix => format!("{name} v"),
        VersionStyle::Ffmpeg => format!("{name} version "),
        VersionStyle::Alass => format!("{name} "),
        VersionStyle::Python => "Python ".to_owned(),
        VersionStyle::Mpv => "mpv ".to_owned(),
        // The output is the number alone.
        VersionStyle::Lapse => String::new(),
    };
    let start = output.find(&marker)? + marker.len();
    let rest = output[start..].trim_start();
    // mpv writes `v0.42.0` in its own builds, `0.40.0` in Debian's.
    let rest = match style {
        VersionStyle::Mpv => rest.strip_prefix('v').unwrap_or(rest),
        _ => rest,
    };
    let version: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let version = version.trim_end_matches('.');
    version
        .starts_with(|c: char| c.is_ascii_digit())
        .then(|| version.to_owned())
}

/// True if `version` (`103.0`) is at least `minimum` (`[102, 0]`). `None` when the version has
/// parts that are not numbers.
fn version_at_least(version: &str, minimum: &[u32]) -> Option<bool> {
    let parts: Vec<u32> = version
        .split('.')
        .map(|part| part.parse().ok())
        .collect::<Option<_>>()?;
    let length = parts.len().max(minimum.len());
    let padded = |list: &[u32]| {
        (0..length)
            .map(|i| list.get(i).copied().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    Some(padded(&parts) >= padded(minimum))
}

fn mkvtoolnix_warning(programs: &[ProgramStatus]) -> Option<String> {
    let version = programs.iter().find_map(|p| match &p.state {
        ProgramState::Found {
            version: Some(version),
            ..
        } if p.name == mkvmerge::TOOL.name => Some(version),
        _ => None,
    })?;
    let secure_from = MKVTOOLNIX_SECURE_FROM.map(|n| n.to_string()).join(".");
    (version_at_least(version, &MKVTOOLNIX_SECURE_FROM) == Some(false)).then(|| {
        format!(
            "MKVToolNix {version} is older than {secure_from}, which fixes known security issues. \
             Updating is recommended."
        )
    })
}

/// True if `latest` is a higher version than `installed` (`9.1` < `9.10`); false when either
/// has parts that are not numbers, so no update is offered on a guess.
pub fn is_newer(latest: &str, installed: &str) -> bool {
    let parts = |v: &str| -> Option<Vec<u32>> { v.split('.').map(|p| p.parse().ok()).collect() };
    let (Some(latest), Some(installed)) = (parts(latest), parts(installed)) else {
        return false;
    };
    let length = latest.len().max(installed.len());
    let padded = |list: &[u32]| {
        (0..length)
            .map(|i| list.get(i).copied().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    padded(&latest) > padded(&installed)
}

fn install_hint(info: &PackageInfo, route: InstallRoute) -> String {
    if info.package == ToolPackage::Python {
        return "Optional, for the sync engines ffsubsync and autosubsync. Install it with the \
                button: Muxo sets up its own Python in tools/python/ (about 250–330 MB)."
            .to_owned();
    }
    if info.package == ToolPackage::Mpv && route == InstallRoute::ToolsFolder {
        return "Optional, plays a file with a chosen subtitle track. Install it with the button:                 Muxo puts the official Windows build (about 66 MB download) into tools/mpv/. Or put                 mpv.exe there yourself, or install mpv so that it is on the PATH."
            .to_owned();
    }
    if info.everywhere {
        return format!(
            "Optional. Install it with the button, or put {} into tools/{}/ next to Muxo.",
            platform::executable_name(info.programs[0].tool.name),
            info.programs[0].tool.folder
        );
    }
    let env_vars = info
        .programs
        .iter()
        .map(|p| p.tool.env_var)
        .collect::<Vec<_>>()
        .join(", ");
    match route {
        InstallRoute::ToolsFolder => {
            let files = info
                .programs
                .iter()
                .map(|p| platform::executable_name(p.tool.name))
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "Put {files} into tools/{}/ next to Muxo, add their folder to the PATH or set {env_vars}.",
                info.programs[0].tool.folder
            )
        }
        InstallRoute::Apt => format!(
            "Install {} with: sudo apt install {}",
            info.display_name, info.apt_package
        ),
        InstallRoute::PackageManager => format!(
            "Install {} with your distribution's package manager, or set {env_vars}.",
            info.display_name
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alass_gives_its_version_and_updates_compare_by_number() {
        assert_eq!(
            parse_version(VersionStyle::Alass, "alass-cli", "alass-cli 2.0.0\n"),
            Some("2.0.0".to_owned())
        );
        assert!(is_newer("2.0.1", "2.0.0"));
        assert!(is_newer("9.10", "9.9"));
        assert!(is_newer("104.0", "103"));
        assert!(!is_newer("103.0", "103"));
        assert!(!is_newer("2.0.0", "2.0.0"));
        assert!(!is_newer("1.9", "2.0"));
        assert!(!is_newer("2.0-beta", "1.0"));
        let alass = package_info(ToolPackage::Alass);
        assert!(alass.optional && alass.everywhere);
        assert!(install_hint(alass, InstallRoute::Apt).contains("tools/alass/"));
    }

    /// Checked output of `lapse --version` (2.5.1, Windows build).
    #[test]
    fn lapse_gives_its_version_and_comes_with_its_speech_model() {
        assert_eq!(
            parse_version(VersionStyle::Lapse, "lapse", "2.5.1\r\n"),
            Some("2.5.1".to_owned())
        );
        assert_eq!(parse_version(VersionStyle::Lapse, "lapse", "usage"), None);
        let lapse = package_info(ToolPackage::Lapse);
        assert!(lapse.optional && lapse.everywhere);
        assert!(install_hint(lapse, InstallRoute::Apt).contains("tools/lapse/"));
        let spec = install_spec(ToolPackage::Lapse);
        assert_eq!(spec.extra_files, [LAPSE_ONNXRUNTIME, "silero_vad.onnx"]);
        // Settings saved before D121 have no folder for it.
        let folders: ToolFolders =
            serde_json::from_str(r#"{"mkvtoolnix":null,"ffmpeg":null}"#).unwrap();
        assert_eq!(folders.get(ToolPackage::Lapse), None);
    }

    #[test]
    fn python_gives_its_version_and_is_never_taken_from_the_path() {
        // Checked output of python-build-standalone 3.12.16 (Windows and Linux).
        assert_eq!(
            parse_version(VersionStyle::Python, "python", "Python 3.12.16\r\n"),
            Some("3.12.16".to_owned())
        );
        let python = package_info(ToolPackage::Python);
        assert!(python.optional && python.everywhere);
        assert!(install_hint(python, InstallRoute::Apt).contains("tools/python/"));
        // Only below the roots: a Python on the PATH lacks the engines (D69).
        let locator = ToolLocator::new(vec![std::env::temp_dir().join("muxo-test-no-python")]);
        // Without its environment variable, so a MUXO_PYTHON of the test run does not answer.
        let unset = Tool {
            env_var: "MUXO_TEST_NEVER_SET",
            ..PYTHON
        };
        match locator.locate(&unset) {
            Err(AppError::ToolNotFound(message)) => {
                assert!(
                    message.contains("Install it in the Tools view"),
                    "{message}"
                );
            }
            other => panic!("expected ToolNotFound, got {other:?}"),
        }
    }

    #[test]
    fn mpv_gives_its_version_and_is_a_package_muxo_installs_on_windows() {
        let mpv = |output: &str| parse_version(VersionStyle::Mpv, "mpv", output);
        // Checked output of the official 0.42.0 build (D115), a shinchiro git build and Debian's.
        assert_eq!(
            mpv(
                "mpv v0.42.0 Copyright © 2000-2026 mpv/MPlayer/mplayer2 projects
 built on Nov  5 2026 00:07:39
"
            ),
            Some("0.42.0".to_owned())
        );
        assert_eq!(
            mpv(
                "mpv v0.42.0-38-gbcde6b93c Copyright © 2000-2026 mpv/MPlayer/mplayer2 projects
 built on …"
            ),
            Some("0.42.0".to_owned())
        );
        assert_eq!(
            mpv("mpv 0.40.0 Copyright © 2000-2025 mpv/MPlayer/mplayer2 projects"),
            Some("0.40.0".to_owned())
        );
        assert_eq!(mpv("mpv unknown"), None);
        assert_eq!(mpv("something else"), None);

        let info = package_info(ToolPackage::Mpv);
        assert!(info.optional && !info.everywhere);
        assert!(
            install_hint(info, InstallRoute::ToolsFolder).contains("Install it with the button")
        );
        assert_eq!(
            install_hint(info, InstallRoute::Apt),
            "Install mpv with: sudo apt install mpv"
        );
        assert_eq!(package_of(&MPV), Some(ToolPackage::Mpv));
    }

    #[test]
    fn tool_folders_saved_before_mpv_was_a_package_still_load() {
        let folders: ToolFolders =
            serde_json::from_str(r#"{"mkvtoolnix":"/opt/mkv","ffmpeg":null}"#).unwrap();
        assert_eq!(folders.get(ToolPackage::MkvToolNix), Some("/opt/mkv"));
        assert_eq!(folders.get(ToolPackage::Mpv), None);
    }

    #[test]
    fn the_7_zip_banner_gives_the_version() {
        assert_eq!(
            seven_zip_version(
                "\n7-Zip 26.06 (x64) : Copyright (c) 1999-2026 Igor Pavlov : 2026-11-06\n"
            ),
            Some("26.06".to_owned())
        );
        assert_eq!(
            seven_zip_version("7-Zip (z) 26.00 (x64) : Copyright (c) 1999-2026 Igor Pavlov"),
            Some("26.00".to_owned())
        );
        assert_eq!(seven_zip_version("something else"), None);
    }

    #[test]
    fn every_tool_package_has_its_entry() {
        for package in [
            ToolPackage::MkvToolNix,
            ToolPackage::Ffmpeg,
            ToolPackage::Alass,
            ToolPackage::Python,
            ToolPackage::Mpv,
            ToolPackage::Lapse,
        ] {
            // Exhaustive on purpose: a new ToolPackage does not compile until it is listed above.
            match package {
                ToolPackage::MkvToolNix
                | ToolPackage::Ffmpeg
                | ToolPackage::Alass
                | ToolPackage::Python
                | ToolPackage::Mpv
                | ToolPackage::Lapse => {}
            }
            assert_eq!(package_info(package).package, package);
        }
    }

    #[test]
    fn parse_version_reads_mkvtoolnix_output() {
        // Checked output of mkvmerge v103.0 (Windows) and mkvpropedit v97.0 (Ubuntu 26.04).
        assert_eq!(
            parse_version(
                VersionStyle::MkvToolNix,
                "mkvmerge",
                "mkvmerge v103.0 ('The Darkness') 64-bit\r\n"
            ),
            Some("103.0".to_owned())
        );
        assert_eq!(
            parse_version(
                VersionStyle::MkvToolNix,
                "mkvpropedit",
                "mkvpropedit v97.0 ('You Don't Have A Clue') 64-bit\n"
            ),
            Some("97.0".to_owned())
        );
    }

    #[test]
    fn parse_version_reads_ffmpeg_output() {
        // Checked output of the gyan.dev build 9.0.2.
        assert_eq!(
            parse_version(
                VersionStyle::Ffmpeg,
                "ffprobe",
                "ffprobe version 9.0.2-essentials_build-www.gyan.dev Copyright (c) 2007-2026 the FFmpeg developers\r\n"
            ),
            Some("9.0.2".to_owned())
        );
    }

    #[test]
    fn parse_version_returns_none_without_a_version_number() {
        assert_eq!(
            parse_version(
                VersionStyle::Ffmpeg,
                "ffmpeg",
                "ffmpeg version N-12345-gabcdef Copyright"
            ),
            None
        );
        assert_eq!(
            parse_version(VersionStyle::MkvToolNix, "mkvmerge", "something else"),
            None
        );
    }

    #[test]
    fn only_a_recent_7_zip_opens_archives_from_others() {
        let version = |banner: &str| seven_zip_version(banner);
        // p7zip, still the `7z` of many Linux systems, and a 7-Zip before the fixes (D204).
        let p7zip = version("7-Zip [64] 16.02 : Copyright (c) 1999-2016 Igor Pavlov : 2016-05-21");
        assert_eq!(p7zip.as_deref(), Some("16.02"));
        assert!(!seven_zip_safe(p7zip.as_deref()));
        assert!(!seven_zip_safe(Some("24.09")));
        assert!(seven_zip_safe(Some("25.00")));
        assert!(seven_zip_safe(
            version("7-Zip 26.06 (x64) : Copyright (c) 1999-2026 Igor Pavlov").as_deref()
        ));
        // No version read: not trusted.
        assert!(!seven_zip_safe(None));
    }

    #[test]
    fn version_at_least_compares_numerically() {
        assert_eq!(version_at_least("103.0", &[102, 0]), Some(true));
        assert_eq!(version_at_least("102", &[102, 0]), Some(true));
        assert_eq!(version_at_least("97.0", &[102, 0]), Some(false));
        assert_eq!(version_at_least("101.9.9", &[102, 0]), Some(false));
        assert_eq!(version_at_least("1x.0", &[102, 0]), None);
    }

    fn found(name: &str, version: &str) -> ProgramStatus {
        ProgramStatus {
            name: name.to_owned(),
            state: ProgramState::Found {
                path: format!("/usr/bin/{name}"),
                source: ToolSource::Path,
                version: Some(version.to_owned()),
            },
        }
    }

    #[test]
    fn mkvtoolnix_warning_only_for_old_mkvmerge() {
        assert!(mkvtoolnix_warning(&[found("mkvmerge", "97.0")]).is_some());
        assert!(mkvtoolnix_warning(&[found("mkvmerge", "103.0")]).is_none());
        // Only mkvmerge's version counts.
        assert!(mkvtoolnix_warning(&[found("mkvpropedit", "97.0")]).is_none());
    }

    #[test]
    fn install_hint_follows_the_route() {
        let mkvtoolnix = &PACKAGES[0];
        let folder = install_hint(mkvtoolnix, InstallRoute::ToolsFolder);
        assert!(folder.contains("tools/mkvtoolnix/"), "{folder}");
        assert!(folder.contains("MUXO_MKVPROPEDIT"), "{folder}");
        assert_eq!(
            install_hint(mkvtoolnix, InstallRoute::Apt),
            "Install MKVToolNix with: sudo apt install mkvtoolnix"
        );
        assert!(
            install_hint(&PACKAGES[1], InstallRoute::PackageManager)
                .starts_with("Install ffmpeg with your distribution's package manager")
        );
    }
}
