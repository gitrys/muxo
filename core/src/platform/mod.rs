//! Everything that differs between Windows and Linux (AGENTS.md: platform module).

use std::ffi::OsStr;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use specta::Type;

use crate::AppError;

mod mpv;
mod network;
mod power;
mod process;
mod window;

pub use mpv::*;
pub use network::*;
pub use power::*;
pub use process::*;
pub use window::*;

/// An external program the app runs.
#[derive(Debug, Clone, Copy)]
pub struct Tool {
    /// Program name without extension, e.g. `mkvmerge`.
    pub name: &'static str,
    /// Folder below `tools/` where the portable app keeps it, e.g. `mkvtoolnix`; `/` separates
    /// subfolders (`ffmpeg/bin`).
    pub folder: &'static str,
    /// Environment variable that overrides the search, e.g. `MUXO_MKVMERGE`.
    pub env_var: &'static str,
}

/// File name of a program on this platform (`mkvmerge.exe` on Windows, `mkvmerge` elsewhere).
pub fn executable_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_owned()
    }
}

/// Value for `--ui-language` that makes MKVToolNix print English messages. The names of its
/// translations differ by platform, and each side rejects the other's name: on Windows they are
/// short codes (`en`), on Linux locale names (`en_US`). Checked with v103 on both and v97 on Linux.
pub fn mkvtoolnix_english() -> &'static str {
    if cfg!(windows) { "en" } else { "en_US" }
}

/// Folders searched for `tools/<folder>/`: the directory of the running binary and up to two
/// parents. That finds the portable layout (`tools/` next to the app) and, during development,
/// the repository's `tools/` from `target/debug/`.
pub fn default_tool_roots() -> Vec<PathBuf> {
    let Ok(exe) = std::env::current_exe() else {
        return Vec::new();
    };
    exe.parent()
        .map(|dir| dir.ancestors().take(3).map(Path::to_path_buf).collect())
        .unwrap_or_default()
}

/// Where a tool was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ToolSource {
    /// The folder chosen for its package under Settings › Tools (D30).
    Setting,
    /// The tool's environment variable, e.g. `MUXO_MKVMERGE`.
    EnvVar,
    /// `tools/<folder>/` next to the app (or the repository's `tools/` during development).
    ToolsFolder,
    /// A folder on the `PATH`.
    Path,
    /// Where the program's own installer puts it, e.g. `C:\Program Files\7-Zip` (D61).
    Installed,
}

/// Finds a tool: first the environment variable, then `<root>/tools/<folder>/` for each root,
/// then the `PATH`.
pub fn find_tool(tool: &Tool, roots: &[PathBuf]) -> Result<PathBuf, AppError> {
    locate_tool(tool, roots).map(|(path, _)| path)
}

/// Like [`find_tool`], and also tells where the tool was found.
pub fn locate_tool(tool: &Tool, roots: &[PathBuf]) -> Result<(PathBuf, ToolSource), AppError> {
    if let Some(path) = std::env::var_os(tool.env_var).map(PathBuf::from)
        && path.is_file()
    {
        return Ok((path, ToolSource::EnvVar));
    }

    let file_name = executable_name(tool.name);
    let in_roots = roots.iter().map(|root| {
        (
            tools_dir(root, tool).join(&file_name),
            ToolSource::ToolsFolder,
        )
    });
    let on_path = std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .map(|dir| (dir.join(&file_name), ToolSource::Path));

    in_roots
        .chain(on_path)
        .find(|(path, _)| path.is_file())
        .ok_or_else(|| {
            AppError::ToolNotFound(format!(
                "{} was not found. Put it into tools/{}/, add it to the PATH or set {}.",
                tool.name, tool.folder, tool.env_var
            ))
        })
}

/// `<root>/tools/<folder>`, with each part of `folder` joined on its own so the separators match
/// the platform.
fn tools_dir(root: &Path, tool: &Tool) -> PathBuf {
    tool.folder
        .split('/')
        .fold(root.join("tools"), |dir, part| dir.join(part))
}

/// Folder for the database and other runtime data (D16):
/// - `MUXO_DATA_DIR` if set;
/// - development builds: `portable_data/` in the repository, so `cargo clean` keeps it;
/// - Windows: `portable_data/` next to the executable (portable app);
/// - Linux: `$XDG_DATA_HOME/muxo`, else `~/.local/share/muxo` (an installed app cannot write
///   next to itself).
pub fn data_dir() -> Result<PathBuf, AppError> {
    if let Some(dir) = std::env::var_os("MUXO_DATA_DIR").filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    if cfg!(debug_assertions) {
        return Ok(Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("portable_data"));
    }
    if cfg!(windows) {
        let exe = std::env::current_exe().map_err(|e| {
            AppError::Io(format!("The folder of Muxo could not be determined: {e}."))
        })?;
        return exe
            .parent()
            .map(|dir| dir.join("portable_data"))
            .ok_or_else(|| AppError::Io("The folder of Muxo could not be determined.".to_owned()));
    }
    let xdg = std::env::var_os("XDG_DATA_HOME")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from);
    let home = || {
        std::env::var_os("HOME")
            .filter(|d| !d.is_empty())
            .map(|home| PathBuf::from(home).join(".local").join("share"))
    };
    xdg.or_else(home)
        .map(|dir| dir.join("muxo"))
        .ok_or_else(|| {
            AppError::Io(
                "Neither XDG_DATA_HOME nor HOME is set, so Muxo has no folder for its data. \
                 Set MUXO_DATA_DIR."
                    .to_owned(),
            )
        })
}

/// Where Muxo installs tools itself (Windows, D15): `tools/` next to the executable; in development
/// builds the repository's `tools/`. Both are found again by [`default_tool_roots`].
pub fn tools_root() -> Result<PathBuf, AppError> {
    if cfg!(debug_assertions) {
        return Ok(Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("tools"));
    }
    let exe = std::env::current_exe()
        .map_err(|e| AppError::Io(format!("The folder of Muxo could not be determined: {e}.")))?;
    exe.parent()
        .map(|dir| dir.join("tools"))
        .ok_or_else(|| AppError::Io("The folder of Muxo could not be determined.".to_owned()))
}

/// Lets an installed program run. On Unix a file written from an archive has no execute
/// permission; Windows has none to set.
pub fn make_executable(path: &Path) -> Result<(), AppError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let fail = |e: std::io::Error| {
            AppError::Io(format!(
                "{} cannot be made executable: {e}.",
                path.display()
            ))
        };
        let mut permissions = std::fs::metadata(path).map_err(fail)?.permissions();
        permissions.set_mode(permissions.mode() | 0o755);
        std::fs::set_permissions(path, permissions).map_err(fail)?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

/// A program and its arguments as one line to copy into the system's shell (D90): for
/// PowerShell on Windows (the program after the call operator `&`, so a path in quotes runs),
/// for a POSIX shell (bash) on Linux. Track and file names come from the files, so nothing in
/// them may act as shell code (D90 addendum).
pub fn command_line<S: AsRef<str>>(program: &str, args: &[S]) -> String {
    let (quote, start): (fn(&str) -> String, &str) = if cfg!(windows) {
        (quote_powershell, "& ")
    } else {
        (quote_posix, "")
    };
    let line = std::iter::once(quote(program))
        .chain(args.iter().map(|arg| quote(arg.as_ref())))
        .collect::<Vec<_>>()
        .join(" ");
    format!("{start}{line}")
}

/// One argument for PowerShell: as it is when it holds only characters PowerShell leaves alone,
/// else in single quotes, where nothing is expanded; a single quote (PowerShell also takes
/// U+2018 to U+201B as one) is written twice. An argument starting with `-` stays as it is only
/// with letters, digits and `-`: PowerShell splits forms like `-o.mkv` for programs.
pub fn quote_powershell(arg: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || r"_-./\:=+".contains(c);
    let option = |c: char| c.is_ascii_alphanumeric() || c == '-';
    let as_is = !arg.is_empty()
        && if arg.starts_with('-') {
            arg.chars().all(option)
        } else {
            arg.chars().all(plain)
        };
    if as_is {
        return arg.to_owned();
    }
    let mut quoted = String::from("'");
    for c in arg.chars() {
        if matches!(c, '\'' | '\u{2018}'..='\u{201b}') {
            quoted.push(c);
        }
        quoted.push(c);
    }
    quoted.push('\'');
    quoted
}

/// One argument for a POSIX shell: as it is when it holds only characters the shell leaves
/// alone, else in single quotes, with a single quote written as `'\''`.
pub fn quote_posix(arg: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c);
    if !arg.is_empty() && arg.chars().all(plain) {
        return arg.to_owned();
    }
    format!("'{}'", arg.replace('\'', r"'\''"))
}

/// True if both name the same folder or file as the system compares paths: on Windows without
/// regard to case, on Linux exactly; a separator at the end does not count (D88).
pub fn paths_equal(a: &str, b: &str) -> bool {
    let trim = |p: &str| p.trim_end_matches(['/', '\\']).to_owned();
    if cfg!(windows) {
        trim(a).to_lowercase() == trim(b).to_lowercase()
    } else {
        trim(a) == trim(b)
    }
}

/// The device that reads as empty, e.g. for a configuration file a program must not find.
pub const NULL_DEVICE: &str = if cfg!(windows) { "nul" } else { "/dev/null" };

/// Whether Muxo creates symbolic links (from archives of tools, D70). Only on Unix: on Windows
/// they need rights a user often lacks, and no tool Muxo installs there needs them.
pub const SYMLINKS: bool = cfg!(unix);

/// Creates a symbolic link at `at` that points to `points_to` (std calls them `original` and
/// `link`). Fails with `Unsupported` where [`SYMLINKS`] is false.
pub fn make_symlink(points_to: &Path, at: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(points_to, at)
    }
    #[cfg(not(unix))]
    {
        let _ = (points_to, at);
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Muxo creates no links on this system",
        ))
    }
}

/// Shows a file in the system's file manager (D17): on Windows the Explorer with the file
/// selected, on Linux its folder via `xdg-open` (there is no common way to select a file).
pub fn reveal_in_file_manager(path: &Path) -> Result<(), AppError> {
    if !path.exists() {
        return Err(AppError::Io(format!("{} does not exist.", path.display())));
    }
    launch_file_manager(reveal_command(path)?)
}

/// Opens a folder itself in the system's file manager (the remux output folder, D27): Explorer
/// on Windows, `xdg-open` on Linux.
pub fn open_folder(folder: &Path) -> Result<(), AppError> {
    if !folder.is_dir() {
        return Err(AppError::Io(format!(
            "The folder {} does not exist.",
            folder.display()
        )));
    }
    launch_file_manager(open_folder_command(folder))
}

/// Opens a web page in the system's browser (the page of a newer Muxo, D177): Explorer hands it
/// to the default browser on Windows, `xdg-open` on Linux.
pub fn open_web_page(url: &str) -> Result<(), AppError> {
    check_web_page(url)?;
    launch(web_page_command(url), "The browser")
}

/// Only `https://` addresses of visible ASCII without quotes, so an address cannot break out of
/// Explorer's command line or open a file or program.
fn check_web_page(url: &str) -> Result<(), AppError> {
    let safe =
        url.starts_with("https://") && url.bytes().all(|b| b.is_ascii_graphic() && b != b'"');
    if safe {
        Ok(())
    } else {
        Err(AppError::InvalidInput(format!(
            "\"{url}\" is not a web page Muxo opens."
        )))
    }
}

#[cfg(windows)]
fn web_page_command(url: &str) -> Command {
    use std::os::windows::process::CommandExt;
    // `check_web_page` let no quote or space through.
    let mut command = Command::new("explorer.exe");
    command.raw_arg(format!("\"{url}\""));
    command
}

#[cfg(not(windows))]
fn web_page_command(url: &str) -> Command {
    let mut command = Command::new("xdg-open");
    command
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

fn launch_file_manager(command: Command) -> Result<(), AppError> {
    launch(command, "The file manager")
}

/// Starts Explorer or `xdg-open` for `what` ("The file manager", "The browser").
fn launch(mut command: Command, what: &str) -> Result<(), AppError> {
    let mut child = command.spawn().map_err(|e| {
        AppError::ToolFailed(if e.kind() == std::io::ErrorKind::NotFound {
            format!("{what} could not be opened: xdg-open is not installed.")
        } else {
            format!("{what} could not be opened: {e}.")
        })
    })?;
    // The program keeps running on its own; only reap the launcher (Explorer even ends with
    // exit code 1 on success, so its code says nothing).
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(windows)]
fn open_folder_command(folder: &Path) -> Command {
    use std::os::windows::process::CommandExt;
    // As in `reveal_command`: Explorer parses its own command line; a Windows path cannot contain
    // a quote, so this cannot break out.
    let mut command = Command::new("explorer.exe");
    command.raw_arg(format!("\"{}\"", folder.display()));
    command
}

#[cfg(not(windows))]
fn open_folder_command(folder: &Path) -> Command {
    let mut command = Command::new("xdg-open");
    command
        .arg(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

#[cfg(windows)]
fn reveal_command(path: &Path) -> Result<Command, AppError> {
    use std::os::windows::process::CommandExt;
    // Explorer parses its own command line: the path must follow "/select," in quotes. Windows
    // paths cannot contain a quote, so this cannot break out.
    let mut command = Command::new("explorer.exe");
    command.raw_arg(format!("/select,\"{}\"", path.display()));
    Ok(command)
}

#[cfg(not(windows))]
fn reveal_command(path: &Path) -> Result<Command, AppError> {
    let folder = path
        .parent()
        .ok_or_else(|| AppError::Io(format!("{} has no folder.", path.display())))?;
    let mut command = Command::new("xdg-open");
    command
        .arg(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    Ok(command)
}

/// How the user gets a missing tool on this system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallRoute {
    /// Windows: the portable app keeps its tools in `tools/<folder>/`.
    ToolsFolder,
    /// Debian, Ubuntu and their derivatives: `sudo apt install …`.
    Apt,
    /// Any other Linux: the distribution's package manager, without a ready command.
    PackageManager,
}

/// The install route of this system. On Linux it reads `/etc/os-release`.
pub fn install_route() -> InstallRoute {
    if cfg!(windows) {
        return InstallRoute::ToolsFolder;
    }
    match std::fs::read_to_string("/etc/os-release") {
        Ok(text) if os_release_uses_apt(&text) => InstallRoute::Apt,
        _ => InstallRoute::PackageManager,
    }
}

/// True if `ID` or `ID_LIKE` in an os-release file names Debian or Ubuntu.
pub fn os_release_uses_apt(os_release: &str) -> bool {
    os_release
        .lines()
        .filter_map(|line| {
            line.strip_prefix("ID=")
                .or_else(|| line.strip_prefix("ID_LIKE="))
        })
        .flat_map(|value| value.trim_matches(['"', '\'']).split_whitespace())
        .any(|id| id == "debian" || id == "ubuntu")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_https_pages_are_opened() {
        assert!(check_web_page("https://github.com/gitrys/muxo/releases/tag/v0.8.0").is_ok());
        for url in [
            "http://github.com/gitrys/muxo",
            "file:///C:/Windows/System32/calc.exe",
            "C:\\Windows\\System32\\calc.exe",
            "https://example.org/\" & calc",
            "https://example.org/a b",
            "",
        ] {
            assert!(check_web_page(url).is_err(), "{url}");
        }
    }

    #[test]
    fn powershell_arguments_are_quoted_so_nothing_in_them_runs() {
        assert_eq!(quote_powershell("--gui-mode"), "--gui-mode");
        assert_eq!(quote_powershell("0:ger"), "0:ger");
        assert_eq!(quote_powershell(r"C:\Films\a.mkv"), r"C:\Films\a.mkv");
        assert_eq!(
            quote_powershell(r"C:\My Films\a.mkv"),
            r"'C:\My Films\a.mkv'"
        );
        assert_eq!(quote_powershell(""), "''");
        // A track name from a file must not end the quotes or start a command (D90 addendum).
        assert_eq!(
            quote_powershell(r#"2:Commentary" ; Start-Process calc #"#),
            r#"'2:Commentary" ; Start-Process calc #'"#
        );
        assert_eq!(
            quote_powershell("Film $(Start-Process calc).mkv"),
            "'Film $(Start-Process calc).mkv'"
        );
        assert_eq!(quote_powershell("a`b"), "'a`b'");
        assert_eq!(quote_powershell("a;b"), "'a;b'");
        // Single quotes, also the typographic ones PowerShell reads as such, are doubled.
        assert_eq!(quote_powershell("2:Director's cut"), "'2:Director''s cut'");
        assert_eq!(
            quote_powershell("2:Director\u{2019}s cut"),
            "'2:Director\u{2019}\u{2019}s cut'"
        );
        // PowerShell would split these for a program.
        assert_eq!(quote_powershell("-o.mkv"), "'-o.mkv'");
        assert_eq!(quote_powershell("-a:b"), "'-a:b'");
    }

    #[test]
    fn posix_arguments_are_quoted_for_the_shell() {
        assert_eq!(quote_posix("--gui-mode"), "--gui-mode");
        assert_eq!(quote_posix("/media/films/a.mkv"), "/media/films/a.mkv");
        assert_eq!(
            quote_posix("/media/My Films/a.mkv"),
            "'/media/My Films/a.mkv'"
        );
        assert_eq!(quote_posix(""), "''");
        assert_eq!(quote_posix("2:Director's cut"), r"'2:Director'\''s cut'");
        assert_eq!(quote_posix("$HOME"), "'$HOME'");
    }

    #[test]
    fn a_command_line_quotes_program_and_arguments_for_the_system() {
        let line = command_line("mkvmerge", &["-o", "a b.mkv"]);
        let expected = if cfg!(windows) {
            "& mkvmerge -o 'a b.mkv'"
        } else {
            "mkvmerge -o 'a b.mkv'"
        };
        assert_eq!(line, expected);
        // A program in a folder with blanks runs through the call operator.
        let line = command_line(
            r"C:\Program Files\MKVToolNix\mkvmerge.exe",
            &["-o", "a.mkv"],
        );
        let expected = if cfg!(windows) {
            r"& 'C:\Program Files\MKVToolNix\mkvmerge.exe' -o a.mkv"
        } else {
            r"'C:\Program Files\MKVToolNix\mkvmerge.exe' -o a.mkv"
        };
        assert_eq!(line, expected);
    }

    #[test]
    fn paths_compare_as_the_system_does() {
        assert!(paths_equal(r"D:\Films", r"D:\Films\"));
        assert!(paths_equal("/media/films/", "/media/films"));
        assert!(!paths_equal(r"D:\Films", r"D:\Films 2"));
        // Case counts only where the file system ignores it.
        assert_eq!(paths_equal(r"D:\Films", r"d:\films"), cfg!(windows));
        assert_eq!(paths_equal("/media/Films", "/media/films"), cfg!(windows));
    }

    #[test]
    fn the_null_device_and_links_fit_the_system() {
        assert_eq!(NULL_DEVICE, if cfg!(windows) { "nul" } else { "/dev/null" });
        assert_eq!(SYMLINKS, cfg!(unix));
        if !SYMLINKS {
            let refused = make_symlink(Path::new("a"), Path::new("b")).unwrap_err();
            assert_eq!(refused.kind(), std::io::ErrorKind::Unsupported);
        }
    }

    #[test]
    fn os_release_uses_apt_on_debian_and_ubuntu_families_only() {
        // Ubuntu 26.04 in WSL: ID=ubuntu, ID_LIKE=debian (checked with /etc/os-release).
        assert!(os_release_uses_apt(
            "NAME=\"Ubuntu\"\nID=ubuntu\nID_LIKE=debian\n"
        ));
        assert!(os_release_uses_apt(
            "ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n"
        ));
        assert!(os_release_uses_apt("ID=debian\n"));
        assert!(!os_release_uses_apt("ID=fedora\n"));
        assert!(!os_release_uses_apt("ID=arch\n"));
        assert!(!os_release_uses_apt("VERSION_ID=\"debian\"\n"));
        assert!(!os_release_uses_apt(""));
    }

    #[test]
    fn tools_dir_joins_each_part_of_the_folder() {
        let tool = Tool {
            name: "ffprobe",
            folder: "ffmpeg/bin",
            env_var: "MUXO_FFPROBE",
        };
        let root = Path::new("app");
        assert_eq!(
            tools_dir(root, &tool),
            root.join("tools").join("ffmpeg").join("bin")
        );
    }
}
