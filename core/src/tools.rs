//! The external programs Muxo needs (D15): where they are, which version they report and what the
//! user can do when one is missing.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::mkvmerge;
use crate::platform::{self, InstallRoute, Tool, ToolSource};

const VERSION_TIMEOUT: Duration = Duration::from_secs(10);

/// MKVToolNix releases below this one lack security fixes (101.0 and 102.0, recorded by the old app
/// from MKVToolNix's NEWS.md). Older versions still work; Muxo only warns.
const MKVTOOLNIX_SECURE_FROM: [u32; 2] = [102, 0];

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

/// A package of programs that is installed as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum ToolPackage {
    #[serde(rename = "mkvtoolnix")]
    MkvToolNix,
    #[serde(rename = "ffmpeg")]
    Ffmpeg,
}

impl ToolPackage {
    /// Stable name for folders and job subjects, the same as its JSON form.
    pub fn key(self) -> &'static str {
        match self {
            ToolPackage::MkvToolNix => "mkvtoolnix",
            ToolPackage::Ffmpeg => "ffmpeg",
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
}

impl VersionStyle {
    fn argument(self) -> &'static str {
        match self {
            VersionStyle::MkvToolNix => "--version",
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
}

const PACKAGES: [PackageInfo; 2] = [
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

/// What installing a package means: which programs, where they sit in the archive.
#[derive(Debug, Clone)]
pub struct InstallSpec {
    pub package: ToolPackage,
    pub display_name: String,
    pub programs: Vec<Program>,
    /// Folder of the programs inside the archive, below its top folder ("" or "bin").
    pub archive_dir: String,
}

pub fn install_spec(package: ToolPackage) -> InstallSpec {
    let info = package_info(package);
    InstallSpec {
        package,
        display_name: info.display_name.to_owned(),
        programs: info.programs.to_vec(),
        archive_dir: info.archive_dir.to_owned(),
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
    /// Muxo can download and install it itself (Windows, D15).
    pub installable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolsStatus {
    pub packages: Vec<PackageStatus>,
}

/// Checks every program Muxo needs. Runs each found program once to read its version, so it takes
/// a moment; call it off the UI thread.
pub fn check_tools(roots: &[PathBuf]) -> ToolsStatus {
    let route = platform::install_route();
    ToolsStatus {
        packages: PACKAGES
            .iter()
            .map(|info| check_package(info, roots, route))
            .collect(),
    }
}

fn check_package(info: &PackageInfo, roots: &[PathBuf], route: InstallRoute) -> PackageStatus {
    let programs: Vec<ProgramStatus> = info
        .programs
        .iter()
        .map(|program| check_program(program, roots))
        .collect();
    let ready = programs
        .iter()
        .all(|p| matches!(p.state, ProgramState::Found { .. }));
    let warning = match info.package {
        ToolPackage::MkvToolNix => mkvtoolnix_warning(&programs),
        ToolPackage::Ffmpeg => None,
    };
    PackageStatus {
        package: info.package,
        display_name: info.display_name.to_owned(),
        ready,
        hint: (!ready).then(|| install_hint(info, route)),
        warning,
        installable: route == InstallRoute::ToolsFolder,
        programs,
    }
}

/// Finds one program and asks it for its version.
pub fn check_program(program: &Program, roots: &[PathBuf]) -> ProgramStatus {
    let name = program.tool.name.to_owned();
    let Ok((path, source)) = platform::locate_tool(&program.tool, roots) else {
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
    };
    let start = output.find(&marker)? + marker.len();
    let version: String = output[start..]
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

fn install_hint(info: &PackageInfo, route: InstallRoute) -> String {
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
    fn every_tool_package_has_its_entry() {
        for package in [ToolPackage::MkvToolNix, ToolPackage::Ffmpeg] {
            // Exhaustive on purpose: a new ToolPackage does not compile until it is listed above.
            match package {
                ToolPackage::MkvToolNix | ToolPackage::Ffmpeg => {}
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
