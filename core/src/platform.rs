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

/// Creates the symbolic link `target` pointing to `link`. Fails with `Unsupported` where
/// [`SYMLINKS`] is false.
pub fn make_symlink(link: &Path, target: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(link, target)
    }
    #[cfg(not(unix))]
    {
        let _ = (link, target);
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

/// Starts a program in its own window and leaves it running (mpv, D64): Muxo does not wait for
/// it, only reaps it once it ends. Started in its own folder, where a portable build keeps its
/// settings; on Windows without a console window.
pub fn spawn_detached<I, S>(program: &Path, args: I) -> Result<(), AppError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(folder) = program.parent().filter(|f| f.is_dir()) {
        command.current_dir(folder);
    }
    hide_console_window(&mut command);
    let mut child = command.spawn().map_err(|e| {
        AppError::ToolFailed(format!("{} could not be started: {e}.", program.display()))
    })?;
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// How long [`mpv_command`] waits for mpv's answer.
const MPV_ANSWER_TIMEOUT: Duration = Duration::from_secs(3);

/// Where an mpv started by Muxo listens for commands (`--input-ipc-server`, D75): a named pipe on
/// Windows, a socket in `temp_dir` elsewhere. `name` tells Muxo's channels apart.
pub fn mpv_ipc_path(name: &str, temp_dir: &Path) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(format!(r"\\.\pipe\{name}"))
    } else {
        temp_dir.join(format!("{name}.sock"))
    }
}

/// The mpv channels (as [`mpv_ipc_path`] names them) whose name is `prefix` followed by a process
/// id, with that id: the named pipes on Windows, the sockets in `temp_dir` elsewhere (D146
/// addendum). Empty, with a warning in the log, when the place cannot be listed.
pub fn mpv_channels(prefix: &str, temp_dir: &Path) -> Vec<(PathBuf, u32)> {
    let (dir, suffix) = if cfg!(windows) {
        (PathBuf::from(r"\\.\pipe\"), "")
    } else {
        (temp_dir.to_path_buf(), ".sock")
    };
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) => {
            log::warn!(
                "The mpv channels in {} could not be listed: {e}",
                dir.display()
            );
            return Vec::new();
        }
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let pid = channel_pid(entry.file_name().to_str()?, prefix, suffix)?;
            Some((dir.join(entry.file_name()), pid))
        })
        .collect()
}

/// The process id in a channel's name `<prefix><id><suffix>`; `None` for any other name.
pub fn channel_pid(name: &str, prefix: &str, suffix: &str) -> Option<u32> {
    let digits = name.strip_prefix(prefix)?.strip_suffix(suffix)?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// Whether a process with id `pid` runs. When that cannot be found out, it counts as running, so
/// nothing that may still be used is ended on a guess.
#[cfg(windows)]
pub fn process_running(pid: u32) -> bool {
    let filter = format!("PID eq {pid}");
    let args = ["/FI", filter.as_str(), "/FO", "CSV", "/NH"];
    match run(Path::new("tasklist"), args, Duration::from_secs(10)) {
        // A found process is a CSV line with its id in quotes; the "none found" text is localized.
        Ok(output) if output.exit_code == Some(0) => {
            String::from_utf8_lossy(&output.stdout).contains(&format!("\"{pid}\""))
        }
        Ok(output) => {
            log::warn!(
                "tasklist could not look for process {pid}: {}",
                output.messages()
            );
            true
        }
        Err(e) => {
            log::warn!("tasklist could not look for process {pid}: {e}");
            true
        }
    }
}

/// Whether a process with id `pid` runs.
#[cfg(not(windows))]
pub fn process_running(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

/// Removes the channel `ipc` nobody listens at any more: a socket file is left behind when mpv was
/// killed; a named pipe goes with its process by itself.
pub fn remove_dead_mpv_channel(ipc: &Path) {
    if cfg!(windows) {
        return;
    }
    if let Err(e) = std::fs::remove_file(ipc) {
        log::warn!(
            "The old mpv channel {} could not be removed: {e}",
            ipc.display()
        );
    }
}

/// Sends `command` (mpv's JSON IPC, e.g. `["seek", 12.5, "absolute"]`) to the mpv listening at
/// `ipc` and returns its answer's `data`. `Ok(None)`: nobody listens there (no mpv, or the user
/// closed it); an error when mpv refuses the command or does not answer in time.
pub fn mpv_command(
    ipc: &Path,
    command: &[serde_json::Value],
) -> Result<Option<serde_json::Value>, AppError> {
    let Some(stream) = mpv_connect(ipc)? else {
        return Ok(None);
    };
    let line = format!(
        "{}\n",
        serde_json::json!({ "command": command, "request_id": 1 })
    );
    let (sender, receiver) = std::sync::mpsc::channel();
    // The answer is read on a thread: a named pipe has no read timeout without unsafe code.
    thread::spawn(move || {
        let _ = sender.send(mpv_exchange(stream, &line));
    });
    let answer = receiver
        .recv_timeout(MPV_ANSWER_TIMEOUT)
        .map_err(|_| AppError::ToolFailed("mpv did not answer.".to_owned()))??;
    match answer.get("error").and_then(|e| e.as_str()) {
        Some("success") => Ok(Some(
            answer
                .get("data")
                .cloned()
                .unwrap_or(serde_json::Value::Null),
        )),
        error => Err(AppError::ToolFailed(format!(
            "mpv refused the command: {}.",
            error.unwrap_or("no answer")
        ))),
    }
}

/// Writes the command line and reads lines until the answer to it (mpv also sends events).
fn mpv_exchange<S: std::io::Read + std::io::Write>(
    mut stream: S,
    line: &str,
) -> Result<serde_json::Value, AppError> {
    use std::io::BufRead;
    let io = |e: std::io::Error| AppError::ToolFailed(format!("Talking to mpv failed: {e}."));
    stream.write_all(line.as_bytes()).map_err(io)?;
    stream.flush().map_err(io)?;
    let mut reader = std::io::BufReader::new(stream);
    let mut text = String::new();
    loop {
        text.clear();
        if reader.read_line(&mut text).map_err(io)? == 0 {
            return Err(AppError::ToolFailed(
                "mpv closed the connection.".to_owned(),
            ));
        }
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        if value.get("request_id").and_then(serde_json::Value::as_u64) == Some(1) {
            return Ok(value);
        }
    }
}

/// Opens a connection to the mpv listening at `ipc`; `Ok(None)`: nobody listens there.
#[cfg(windows)]
pub(crate) fn mpv_connect(ipc: &Path) -> Result<Option<std::fs::File>, AppError> {
    match std::fs::OpenOptions::new().read(true).write(true).open(ipc) {
        Ok(pipe) => Ok(Some(pipe)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(AppError::ToolFailed(format!(
            "mpv's channel could not be opened: {e}."
        ))),
    }
}

/// Opens a connection to the mpv listening at `ipc`; `Ok(None)`: nobody listens there.
#[cfg(not(windows))]
pub(crate) fn mpv_connect(ipc: &Path) -> Result<Option<std::os::unix::net::UnixStream>, AppError> {
    use std::io::ErrorKind;
    match std::os::unix::net::UnixStream::connect(ipc) {
        Ok(socket) => Ok(Some(socket)),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) => {
            Ok(None)
        }
        Err(e) => Err(AppError::ToolFailed(format!(
            "mpv's channel could not be opened: {e}."
        ))),
    }
}

fn launch_file_manager(mut command: Command) -> Result<(), AppError> {
    let mut child = command.spawn().map_err(|e| {
        AppError::ToolFailed(if e.kind() == std::io::ErrorKind::NotFound {
            "The file manager could not be opened: xdg-open is not installed.".to_owned()
        } else {
            format!("The file manager could not be opened: {e}.")
        })
    })?;
    // The file manager keeps running on its own; only reap the launcher (Explorer even ends with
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

/// Exit code and captured output of a finished program.
#[derive(Debug)]
pub struct ProcessOutput {
    /// `None` if the program was ended by a signal.
    pub exit_code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Longest tool text taken into an error message; a broken-off JSON can be hundreds of KB.
const MAX_MESSAGE_CHARS: usize = 500;

impl ProcessOutput {
    /// What the program printed on stdout and stderr, trimmed and shortened for an error message.
    pub fn messages(&self) -> String {
        let text = [&self.stdout, &self.stderr]
            .iter()
            .map(|bytes| String::from_utf8_lossy(bytes).trim().to_owned())
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if text.chars().count() <= MAX_MESSAGE_CHARS {
            return text;
        }
        let shortened: String = text.chars().take(MAX_MESSAGE_CHARS).collect();
        format!("{shortened} …")
    }
}

/// Runs a program without a shell and without a console window, and stops it after `timeout`.
pub fn run<I, S>(program: &Path, args: I, timeout: Duration) -> Result<ProcessOutput, AppError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    run_cancellable(program, args, timeout, None)
}

/// Like [`run`], and also stops the program as soon as `cancel` is set (`AppError::Cancelled`).
pub fn run_cancellable<I, S>(
    program: &Path,
    args: I,
    timeout: Duration,
    cancel: Option<&AtomicBool>,
) -> Result<ProcessOutput, AppError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    run_with(program, args, timeout, cancel, None)
}

/// Like [`run`], but reads at most `max_stdout` bytes of what the program writes: one that writes
/// more is stopped and refused (`AppError::InvalidInput`), e.g. 7-Zip unpacking a zip bomb (D61).
pub fn run_capped<I, S>(
    program: &Path,
    args: I,
    timeout: Duration,
    max_stdout: u64,
) -> Result<ProcessOutput, AppError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    run_with(program, args, timeout, None, Some(max_stdout))
}

fn run_with<I, S>(
    program: &Path,
    args: I,
    timeout: Duration,
    cancel: Option<&AtomicBool>,
    max_stdout: Option<u64>,
) -> Result<ProcessOutput, AppError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let display = program.display().to_string();
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_console_window(&mut command);

    let mut child = spawn_when_not_busy(&mut command, cancel)
        .map_err(|e| AppError::ToolFailed(format!("{display} could not be started: {e}.")))?;

    // Read both pipes on their own threads so a full pipe cannot block the program.
    let over = std::sync::Arc::new(AtomicBool::new(false));
    let stdout = child
        .stdout
        .take()
        .map(|out| read_limited_on_thread(out, max_stdout, std::sync::Arc::clone(&over)));
    let stderr = child.stderr.take().map(read_to_end_on_thread);

    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) => {
                // As with the timeout: ending a child that just finished can fail; cancel wins.
                let _ = child.kill();
                let _ = child.wait();
                return Err(AppError::Cancelled(format!("{display} was cancelled.")));
            }
            Ok(None) if over.load(Ordering::Relaxed) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(AppError::InvalidInput(format!(
                    "{display} wrote more than {} MB.",
                    max_stdout.unwrap_or(0) / (1024 * 1024)
                )));
            }
            Ok(None) if started.elapsed() >= timeout => {
                // Ending an already finished child can fail; the timeout error is what matters.
                let _ = child.kill();
                let _ = child.wait();
                return Err(AppError::ToolFailed(format!(
                    "{display} did not finish within {} seconds.",
                    timeout.as_secs()
                )));
            }
            Ok(None) => thread::sleep(Duration::from_millis(5)),
            Err(e) => {
                return Err(AppError::ToolFailed(format!(
                    "Waiting for {display} failed: {e}."
                )));
            }
        }
    };
    // It may have ended right after writing too much.
    if over.load(Ordering::Relaxed) {
        return Err(AppError::InvalidInput(format!(
            "{display} wrote more than {} MB.",
            max_stdout.unwrap_or(0) / (1024 * 1024)
        )));
    }
    log::debug!(
        "{display} ended with exit code {:?} after {} ms",
        status.code(),
        started.elapsed().as_millis()
    );

    Ok(ProcessOutput {
        exit_code: status.code(),
        stdout: stdout.map(join_reader).unwrap_or_default(),
        stderr: stderr.map(join_reader).unwrap_or_default(),
    })
}

/// Runs a program without a shell and without a console window and hands each line it prints on
/// stdout to `on_line` while it runs (e.g. mkvmerge's `#GUI#progress 45%`). No time limit, for
/// work that takes minutes; a set `cancel` ends the program (`AppError::Cancelled`). The whole
/// output is returned as well.
pub fn run_streaming<I, S>(
    program: &Path,
    args: I,
    cancel: Option<&AtomicBool>,
    on_line: impl FnMut(&str),
) -> Result<ProcessOutput, AppError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    run_streaming_with(program, args, &[], Streams::Stdout, cancel, on_line)
}

/// Which output of a program [`run_streaming_with`] hands over line by line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Streams {
    Stdout,
    /// Also stderr, where e.g. ffsubsync draws its progress bar (D69).
    StdoutAndStderr,
}

/// Like [`run_streaming`], with environment variables for the program (e.g. where alass finds
/// ffmpeg, D68) and the choice of the streams read. A carriage return ends a line too, so a
/// progress bar that redraws itself (alass: `\r 3 / 30 [==>  ]`) arrives while it changes; empty
/// pieces are skipped.
pub fn run_streaming_with<I, S>(
    program: &Path,
    args: I,
    env: &[(&str, &OsStr)],
    streams: Streams,
    cancel: Option<&AtomicBool>,
    mut on_line: impl FnMut(&str),
) -> Result<ProcessOutput, AppError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    use std::sync::mpsc;

    let display = program.display().to_string();
    let mut command = Command::new(program);
    command.envs(env.iter().map(|(key, value)| (*key, *value)));
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_console_window(&mut command);
    let mut child = spawn_when_not_busy(&mut command, cancel)
        .map_err(|e| AppError::ToolFailed(format!("{display} could not be started: {e}.")))?;

    // The lines come over a channel, so waiting for one never stops the cancel check.
    let (lines, received) = mpsc::channel::<String>();
    let stderr = child.stderr.take().map(|err| match streams {
        Streams::Stdout => read_to_end_on_thread(err),
        Streams::StdoutAndStderr => read_lines_on_thread(err, lines.clone()),
    });
    let stdout = child
        .stdout
        .take()
        .map(|out| read_lines_on_thread(out, lines));

    let status = loop {
        while let Ok(line) = received.try_recv() {
            on_line(&line);
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) => {
                // Ending a child that just finished can fail; cancel wins.
                let _ = child.kill();
                let _ = child.wait();
                return Err(AppError::Cancelled(format!("{display} was cancelled.")));
            }
            Ok(None) => {
                if let Ok(line) = received.recv_timeout(Duration::from_millis(50)) {
                    on_line(&line);
                }
            }
            Err(e) => {
                return Err(AppError::ToolFailed(format!(
                    "Waiting for {display} failed: {e}."
                )));
            }
        }
    };

    log::debug!("{display} ended with exit code {:?}", status.code());
    let stdout = stdout.map(join_reader).unwrap_or_default();
    let stderr = stderr.map(join_reader).unwrap_or_default();
    // The readers have ended, so every line they sent is in the channel now.
    for line in received.try_iter() {
        on_line(&line);
    }
    Ok(ProcessOutput {
        exit_code: status.code(),
        stdout,
        stderr,
    })
}

/// Reads `reader` as it comes, not line by line, and sends each line: a line ends at "\n" or
/// "\r", so a progress bar that redraws itself with "\r" is seen while it changes. Returns all
/// that was read. A read error ends the reading; the exit code still tells success or failure.
fn read_lines_on_thread<R: Read + Send + 'static>(
    mut reader: R,
    lines: std::sync::mpsc::Sender<String>,
) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut all = Vec::new();
        let mut pending = Vec::new();
        let mut chunk = [0u8; 4096];
        while let Ok(n) = reader.read(&mut chunk) {
            if n == 0 {
                break;
            }
            all.extend_from_slice(&chunk[..n]);
            for &byte in &chunk[..n] {
                if byte == b'\n' || byte == b'\r' {
                    if !pending.is_empty() {
                        let _ = lines.send(String::from_utf8_lossy(&pending).into_owned());
                        pending.clear();
                    }
                } else {
                    pending.push(byte);
                }
            }
        }
        if !pending.is_empty() {
            let _ = lines.send(String::from_utf8_lossy(&pending).into_owned());
        }
        all
    })
}

/// Pauses between tries to start a program that is busy, about 1 s in all.
const BUSY_RETRY_DELAYS_MS: [u64; 6] = [10, 30, 60, 120, 250, 500];

/// Starts the command. Linux refuses to start a program while some process has it open for
/// writing (`ExecutableFileBusy`, ETXTBSY); a program the installer has just written can be for a
/// moment, when another thread forks a child that inherits the handle until it execs. Such a
/// start is tried again for about a second; any other error is returned at once. A set `cancel`
/// stops the waiting.
fn spawn_when_not_busy(
    command: &mut Command,
    cancel: Option<&AtomicBool>,
) -> std::io::Result<std::process::Child> {
    let mut delays = BUSY_RETRY_DELAYS_MS.iter();
    loop {
        match command.spawn() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                let cancelled = cancel.is_some_and(|flag| flag.load(Ordering::Relaxed));
                match delays.next() {
                    Some(ms) if !cancelled => thread::sleep(Duration::from_millis(*ms)),
                    _ => return Err(e),
                }
            }
            result => return result,
        }
    }
}

/// Reads at most `limit` bytes (all without one); one more than that sets `over` and stops.
fn read_limited_on_thread<R: Read + Send + 'static>(
    reader: R,
    limit: Option<u64>,
    over: std::sync::Arc<AtomicBool>,
) -> thread::JoinHandle<Vec<u8>> {
    let Some(limit) = limit else {
        return read_to_end_on_thread(reader);
    };
    thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = reader.take(limit + 1).read_to_end(&mut buffer);
        if buffer.len() as u64 > limit {
            over.store(true, Ordering::Relaxed);
            buffer.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
        }
        buffer
    })
}

fn read_to_end_on_thread<R: Read + Send + 'static>(mut reader: R) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut buffer = Vec::new();
        // A read error leaves what was read so far; the exit code still tells success or failure.
        let _ = reader.read_to_end(&mut buffer);
        buffer
    })
}

fn join_reader(handle: thread::JoinHandle<Vec<u8>>) -> Vec<u8> {
    handle.join().unwrap_or_default()
}

#[cfg(windows)]
fn hide_console_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    // CREATE_NO_WINDOW: a GUI app starting a console program would otherwise flash a console.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console_window(_command: &mut Command) {}

// --- Network drives (D58) --------------------------------------------------------------------

/// Win32_LogicalDisk.DriveType of a network drive.
#[cfg(windows)]
const NETWORK_DRIVE_TYPE: u32 = 4;

/// File system types of network mounts on Linux; WSL's Windows drives (9p, drvfs) count too, as
/// they have no Recycle Bin of their own.
const NETWORK_FILE_SYSTEMS: &[&str] = &[
    "nfs",
    "nfs4",
    "cifs",
    "smb3",
    "smbfs",
    "fuse.sshfs",
    "9p",
    "drvfs",
    "afs",
    "ncpfs",
];

/// Whether `path` lies on a network drive, where deleting is final: no Recycle Bin (D58). In
/// doubt (the question failed) it counts as one, so the Recycle Bin is refused there, never risked.
pub fn is_network_path(path: &Path) -> bool {
    network_path(path)
}

#[cfg(windows)]
fn network_path(path: &Path) -> bool {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock, PoisonError};

    static DRIVES: OnceLock<Mutex<HashMap<char, bool>>> = OnceLock::new();
    let Some(letter) = drive_letter(path) else {
        // A UNC path (\\server\share) or something else that is no local drive.
        return true;
    };
    let drives = DRIVES.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(known) = drives
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&letter)
    {
        return *known;
    }
    // As the old app did (drive-type.ts): PowerShell knows the drive type without unsafe code.
    // `letter` is a single A–Z, so it cannot inject anything into the command.
    let command =
        format!("(Get-CimInstance Win32_LogicalDisk -Filter \"DeviceID='{letter}:'\").DriveType");
    let answer = run(
        Path::new("powershell.exe"),
        ["-NoProfile", "-NonInteractive", "-Command", &command],
        Duration::from_secs(10),
    );
    let Some(drive_type) = answer.ok().and_then(|out| drive_type_of(&out.stdout)) else {
        // Not remembered: the next question may get an answer.
        return true;
    };
    let network = drive_type == NETWORK_DRIVE_TYPE;
    drives
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(letter, network);
    network
}

#[cfg(not(windows))]
fn network_path(path: &Path) -> bool {
    std::fs::read_to_string("/proc/mounts").map_or(true, |mounts| mount_is_network(&mounts, path))
}

/// The drive letter of a local Windows path ("D:\\films" → 'D'), also behind `\\?\`;
/// `None` for a UNC path and anything else.
pub fn drive_letter(path: &Path) -> Option<char> {
    let text = path.to_string_lossy();
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(letter), Some(':')) if letter.is_ascii_alphabetic() => {
            Some(letter.to_ascii_uppercase())
        }
        _ => None,
    }
}

/// The computer that holds `path`, without asking it (D112): on Windows "server" for
/// `\\server\share\…`, also behind `\\?\UNC\`, and for a mapped drive letter (`Z:\…`) the server
/// of its share (D113). `None` for a local drive, on Linux (a network share there is a mount
/// point, its server is not in the path) and for anything else.
pub fn network_host(path: &Path) -> Option<String> {
    if !cfg!(windows) {
        return None;
    }
    if let Some(host) = unc_host(&path.to_string_lossy()) {
        return Some(host);
    }
    unc_host(&mapped_share(drive_letter(path)?)?)
}

/// The share a mapped drive letter stands for (D113), e.g. 'Z' → `\\server\share`, also while it
/// is not connected (a remembered mapping whose server is off). `None` for a local drive and for
/// anything Windows does not list as a network connection. Asks only Windows' own list of
/// connections, never the server, so it answers at once.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to read the share of a mapped drive, and PowerShell may hang on \
              a drive whose server is off; the call gets a static-length string and a buffer \
              with its length (D113)"
)]
pub fn mapped_share(letter: char) -> Option<String> {
    use windows_sys::Win32::Foundation::{ERROR_CONNECTION_UNAVAIL, NO_ERROR};
    use windows_sys::Win32::NetworkManagement::WNet::WNetGetConnectionW;
    if !letter.is_ascii_alphabetic() {
        return None;
    }
    let local: Vec<u16> = format!("{letter}:\0").encode_utf16().collect();
    // Far more than a share name needs; a longer one fails with ERROR_MORE_DATA and counts as
    // unknown.
    let mut remote = vec![0u16; 1024];
    let mut length = u32::try_from(remote.len()).ok()?;
    // SAFETY: `local` is a NUL-terminated UTF-16 string that lives through the call. `remote` is a
    // buffer of `length` UTF-16 units that lives through the call; Windows writes at most
    // `length` units into it and says ERROR_MORE_DATA otherwise. `length` is a valid u32 that
    // Windows may overwrite.
    let result = unsafe { WNetGetConnectionW(local.as_ptr(), remote.as_mut_ptr(), &mut length) };
    // ERROR_CONNECTION_UNAVAIL: a remembered mapping that is not connected now, with its share.
    if result != NO_ERROR && result != ERROR_CONNECTION_UNAVAIL {
        return None;
    }
    let end = remote.iter().position(|c| *c == 0).unwrap_or(remote.len());
    let share = String::from_utf16(remote.get(..end)?).ok()?;
    (!share.is_empty()).then_some(share)
}

/// Not under Linux: no drive letters there.
#[cfg(not(windows))]
pub fn mapped_share(_letter: char) -> Option<String> {
    None
}

/// The server of a UNC path in `text` (see [`network_host`]), on any system for the tests.
/// `\\?\C:\…` and devices like `\\.\pipe\…` have none.
pub fn unc_host(text: &str) -> Option<String> {
    let text = text.replace('/', "\\");
    let rest = match text.strip_prefix(r"\\?\") {
        Some(verbatim) => verbatim.strip_prefix(r"UNC\")?,
        None => text.strip_prefix(r"\\").filter(|r| !r.starts_with('.'))?,
    };
    let host = rest.split('\\').next().unwrap_or_default();
    (!host.is_empty()).then(|| host.to_owned())
}

/// The drive type PowerShell printed, e.g. "3" (local disk) or "4" (network).
pub fn drive_type_of(stdout: &[u8]) -> Option<u32> {
    String::from_utf8_lossy(stdout).trim().parse().ok()
}

/// Whether `path` lies on a network mount, by `/proc/mounts` (`mounts`): the mount with the
/// longest matching mount point decides.
pub fn mount_is_network(mounts: &str, path: &Path) -> bool {
    mounts
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let (_, point, fs_type) = (fields.next()?, fields.next()?, fields.next()?);
            Some((unescape_mount(point), fs_type))
        })
        .filter(|(point, _)| path.starts_with(point))
        .max_by_key(|(point, _)| point.len())
        .is_some_and(|(_, fs_type)| NETWORK_FILE_SYSTEMS.contains(&fs_type))
}

/// `/proc/mounts` writes a space in a mount point as `\040` (octal), a tab as `\011`.
fn unescape_mount(point: &str) -> String {
    let mut out = String::new();
    let mut rest = point;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        let code = rest
            .get(at + 1..at + 4)
            .and_then(|o| u8::from_str_radix(o, 8).ok());
        match code {
            Some(byte) => {
                out.push(char::from(byte));
                rest = &rest[at + 4..];
            }
            None => {
                out.push('\\');
                rest = &rest[at + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Whether this system can show mpv in a child window of Muxo's (D109): Windows. Under Linux mpv
/// stays a window of its own (Wayland has no such windows; X11 could, not done).
pub const CHILD_WINDOWS: bool = cfg!(windows);

/// Where a child window sits inside its parent, in physical pixels from the top left of the
/// parent's inside; `None` hides it.
pub type ChildPlace = Option<(i32, i32, i32, i32)>;

/// mpv in the editor (D109), Windows: a native child window inside the window
/// `parent` (its HWND as a number), for mpv to draw into (`--wid`). It moves, hides and stays
/// behind other apps with its parent, as Windows does for child windows. Black and hidden until
/// placed; Windows destroys it with its parent. Call it on the thread of the parent's window
/// (Tauri's main thread): a window belongs to the thread that made it.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to make a child window; the call gets only constants, a \
              static string and the parent's handle (D109)"
)]
pub fn child_window(parent: isize) -> Result<isize, AppError> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, WS_CHILD, WS_CLIPSIBLINGS};
    // The system's "STATIC" class: no window procedure of Muxo's own. SS_BLACKRECT (0x4, in the
    // Controls part of the API) paints it black until mpv draws.
    const SS_BLACKRECT: u32 = 0x4;
    let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
    // SAFETY: `class` is a NUL-terminated UTF-16 string that lives through the call; the title is
    // null (none); `parent` is a window handle from Tauri, and an invalid one makes the call fail
    // (null), it reads no memory through it; menu, instance and extra data are null, allowed for
    // a system class.
    let child = unsafe {
        CreateWindowExW(
            0,
            class.as_ptr(),
            std::ptr::null(),
            WS_CHILD | WS_CLIPSIBLINGS | SS_BLACKRECT,
            0,
            0,
            1,
            1,
            parent as _,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null(),
        )
    };
    if child.is_null() {
        return Err(AppError::Internal(format!(
            "The window for mpv could not be made: {}.",
            std::io::Error::last_os_error()
        )));
    }
    Ok(child as isize)
}

/// Not under Linux (D109): mpv stays a window of its own there.
#[cfg(not(windows))]
pub fn child_window(_parent: isize) -> Result<isize, AppError> {
    Err(AppError::InvalidState(
        "mpv in the editor works under Windows only.".to_owned(),
    ))
}

/// Puts the child window `child` (from [`child_window`]) at `place` above its siblings (the page's
/// WebView2), or hides it. Call it on the thread of the window, as [`child_window`].
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to move a window; the call gets only numbers and handles \
              (D109)"
)]
pub fn place_child_window(child: isize, place: ChildPlace) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HWND_TOP, SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
        SWP_SHOWWINDOW, SetWindowPos,
    };
    let (x, y, width, height, flags) = match place {
        Some((x, y, width, height)) => (
            x,
            y,
            width.max(1),
            height.max(1),
            SWP_SHOWWINDOW | SWP_NOACTIVATE,
        ),
        None => (
            0,
            0,
            0,
            0,
            SWP_HIDEWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        ),
    };
    // SAFETY: only numbers and window handles; a handle that is no window (any more) makes the
    // call fail, it reads no memory through it.
    let done = unsafe { SetWindowPos(child as _, HWND_TOP, x, y, width, height, flags) };
    if done == 0 {
        log::warn!(
            "The window for mpv could not be placed: {}.",
            std::io::Error::last_os_error()
        );
    }
}

#[cfg(not(windows))]
pub fn place_child_window(_child: isize, _place: ChildPlace) {}

/// Lets mpv in the child window `child` (from [`child_window`]) take the mouse (D109 addendum).
/// mpv makes the window it draws into a disabled one (`--wid`), so Windows hands the mouse past it
/// to the window behind, and mpv's own controls (OSC) never show. Enables those windows inside
/// `child` that are disabled; returns whether there was one. Any thread: mpv's windows belong to
/// mpv, the call only tells them.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to walk or enable windows; the calls get only window handles \
              (D109 addendum)"
)]
pub fn enable_child_input(child: isize) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, IsWindowEnabled};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GW_CHILD, GW_HWNDNEXT, GetWindow};
    // mpv makes one window; the bound only keeps a list that changes meanwhile from going on.
    const AT_MOST: usize = 16;
    let mut enabled = false;
    // SAFETY: only window handles; a handle that is no window (any more) makes a call fail or
    // give null, none of them reads memory through it.
    let mut window = unsafe { GetWindow(child as _, GW_CHILD) };
    for _ in 0..AT_MOST {
        if window.is_null() {
            break;
        }
        // SAFETY: as above.
        unsafe {
            if IsWindowEnabled(window) == 0 {
                EnableWindow(window, 1);
                enabled = true;
            }
            window = GetWindow(window, GW_HWNDNEXT);
        }
    }
    enabled
}

#[cfg(not(windows))]
pub fn enable_child_input(_child: isize) -> bool {
    false
}

/// Keeps the system from sleeping while it lives (D133); the screen may still turn off. Dropping it
/// lets the system sleep again.
///
/// Windows: a thread of its own asks with `SetThreadExecutionState`, which holds only for the
/// thread that asked, and waits there until the guard drops. Linux: `systemd-inhibit` holds a
/// sleep lock while `cat` reads Muxo's pipe, so the lock also ends when Muxo ends unexpectedly.
#[derive(Debug)]
pub struct KeepAwake {
    #[cfg(windows)]
    stop: Option<std::sync::mpsc::Sender<()>>,
    #[cfg(windows)]
    thread: Option<thread::JoinHandle<()>>,
    #[cfg(not(windows))]
    child: std::process::Child,
}

/// The system's state for the calling thread (Windows); returns the state before, 0 on failure.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to keep the system awake; the call gets only flags (D133)"
)]
fn set_thread_execution_state(flags: u32) -> u32 {
    // SAFETY: the call takes a number and returns one; it reads or writes no memory of Muxo's.
    unsafe { windows_sys::Win32::System::Power::SetThreadExecutionState(flags) }
}

/// Keeps the system awake until the returned guard drops (D133). `why` is shown by the system
/// where it lists who keeps it awake (Linux: `systemd-inhibit --list`).
#[cfg(windows)]
pub fn keep_awake(_why: &str) -> Result<KeepAwake, AppError> {
    use std::sync::mpsc;
    use windows_sys::Win32::System::Power::{ES_CONTINUOUS, ES_SYSTEM_REQUIRED};
    let (stop, stopped) = mpsc::channel::<()>();
    let (ready, started) = mpsc::channel::<bool>();
    let thread = thread::Builder::new()
        .name("muxo-keep-awake".to_owned())
        .spawn(move || {
            let held = set_thread_execution_state(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) != 0;
            let _ = ready.send(held);
            if held {
                // Until the guard drops its sender.
                let _ = stopped.recv();
                set_thread_execution_state(ES_CONTINUOUS);
            }
        })
        .map_err(|e| AppError::Internal(format!("Keeping the PC awake failed: {e}.")))?;
    if started.recv().unwrap_or(false) {
        Ok(KeepAwake {
            stop: Some(stop),
            thread: Some(thread),
        })
    } else {
        let _ = thread.join();
        Err(AppError::Internal(
            "Windows did not take the request to keep the PC awake.".to_owned(),
        ))
    }
}

/// Keeps the system awake until the returned guard drops (D133). `why` is shown by the system
/// where it lists who keeps it awake (Linux: `systemd-inhibit --list`).
#[cfg(not(windows))]
pub fn keep_awake(why: &str) -> Result<KeepAwake, AppError> {
    let mut child = Command::new("systemd-inhibit")
        .args([
            "--what=sleep",
            "--mode=block",
            "--who=Muxo",
            &format!("--why={why}"),
            "cat",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        // Says why when it fails; nothing while the lock holds, so the pipe never fills.
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            AppError::ToolFailed(format!(
                "systemd-inhibit could not be started ({e}); the PC may sleep while jobs run."
            ))
        })?;
    // Without logind, or when polkit refuses (a session that is not the active one, as under
    // WSL), it ends at once; a lock that holds never ends by itself.
    let until = Instant::now() + Duration::from_millis(300);
    while Instant::now() < until {
        if let Ok(Some(status)) = child.try_wait() {
            let mut reason = String::new();
            if let Some(mut stderr) = child.stderr.take() {
                let _ = stderr.read_to_string(&mut reason);
            }
            let reason = reason.lines().next().unwrap_or("").trim();
            let reason = if reason.is_empty() {
                status.to_string()
            } else {
                reason.to_owned()
            };
            return Err(AppError::ToolFailed(format!(
                "systemd-inhibit refused ({reason}); the PC may sleep while jobs run."
            )));
        }
        thread::sleep(Duration::from_millis(30));
    }
    Ok(KeepAwake { child })
}

impl Drop for KeepAwake {
    #[cfg(windows)]
    fn drop(&mut self) {
        self.stop.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }

    #[cfg(not(windows))]
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What the PC does when all jobs are done (D134).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerOff {
    ShutDown,
    Hibernate,
    Sleep,
}

/// Puts Windows to sleep (`hibernate` false) or into hibernation; returns after the PC wakes.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to put the PC to sleep; the call gets only three booleans \
              (D134)"
)]
fn set_suspend_state(hibernate: bool) -> Result<(), AppError> {
    // SAFETY: the call takes three booleans and returns one; it reads or writes no memory of
    // Muxo's.
    let done =
        unsafe { windows_sys::Win32::System::Power::SetSuspendState(hibernate, false, false) };
    if done {
        Ok(())
    } else {
        Err(AppError::ToolFailed(format!(
            "Windows did not {}: {}.",
            if hibernate {
                "hibernate"
            } else {
                "go to sleep"
            },
            std::io::Error::last_os_error()
        )))
    }
}

/// Shuts the PC down, or puts it to sleep or into hibernation (D134). Sleep and hibernation
/// return once the PC is awake again.
#[cfg(windows)]
pub fn power_off(how: PowerOff) -> Result<(), AppError> {
    match how {
        PowerOff::Sleep => set_suspend_state(false),
        PowerOff::Hibernate => set_suspend_state(true),
        PowerOff::ShutDown => {
            // From System32, not from the PATH.
            let program = std::env::var_os("SystemRoot")
                .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
                .join("System32")
                .join("shutdown.exe");
            let output = run(&program, ["/s", "/t", "0"], Duration::from_secs(60))?;
            if output.exit_code == Some(0) {
                Ok(())
            } else {
                Err(AppError::ToolFailed(format!(
                    "Windows did not shut down: {}",
                    output.messages()
                )))
            }
        }
    }
}

/// Shuts the PC down, or puts it to sleep or into hibernation (D134), through logind
/// (`systemctl`); polkit decides whether the user may.
#[cfg(not(windows))]
pub fn power_off(how: PowerOff) -> Result<(), AppError> {
    let verb = match how {
        PowerOff::ShutDown => "poweroff",
        PowerOff::Hibernate => "hibernate",
        PowerOff::Sleep => "suspend",
    };
    let output = run(Path::new("systemctl"), [verb], Duration::from_secs(60))?;
    if output.exit_code == Some(0) {
        Ok(())
    } else {
        Err(AppError::ToolFailed(format!(
            "systemctl {verb} failed: {}",
            output.messages()
        )))
    }
}

/// Whether the system offers one of the actions after the jobs (D134 addendum 2). Says what the
/// system allows in principle; whether the call goes through shows only when it runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum Offer {
    Available,
    /// Linux: polkit asks for a password first, which nobody answers once the user has left.
    AskFirst,
    Unavailable {
        reason: String,
    },
    /// The system could not be asked; the action stays choosable.
    Unknown {
        reason: String,
    },
}

/// What the system offers of [`PowerOff`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PowerOffers {
    pub shut_down: Offer,
    pub hibernate: Offer,
    pub sleep: Offer,
}

impl PowerOffers {
    pub fn of(&self, how: PowerOff) -> &Offer {
        match how {
            PowerOff::ShutDown => &self.shut_down,
            PowerOff::Hibernate => &self.hibernate,
            PowerOff::Sleep => &self.sleep,
        }
    }
}

/// Whether Windows allows shutting down, hibernating and sleeping (S1 to S3).
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to ask which power states the PC offers; the calls take \
              nothing and return a boolean (D134)"
)]
fn power_allowed() -> (bool, bool, bool) {
    use windows_sys::Win32::System::Power::{
        IsPwrHibernateAllowed, IsPwrShutdownAllowed, IsPwrSuspendAllowed,
    };
    // SAFETY: the calls take no arguments and return a boolean; they read or write no memory of
    // Muxo's.
    unsafe {
        (
            IsPwrShutdownAllowed(),
            IsPwrHibernateAllowed(),
            IsPwrSuspendAllowed(),
        )
    }
}

/// What this PC offers of [`PowerOff`] now (D134 addendum 2); hibernation can be turned off while
/// Muxo runs, so ask again before it counts.
#[cfg(windows)]
pub fn power_offers() -> PowerOffers {
    let (shut_down, hibernate, sleep) = power_allowed();
    let offer = |allowed: bool, reason: &str| {
        if allowed {
            Offer::Available
        } else {
            Offer::Unavailable {
                reason: reason.to_owned(),
            }
        }
    };
    PowerOffers {
        shut_down: offer(shut_down, "Windows does not allow shutting down this PC."),
        hibernate: offer(
            hibernate,
            "Hibernation is turned off on this PC (an administrator can turn it on with \
             \"powercfg /h on\").",
        ),
        sleep: offer(
            sleep,
            "This PC has no sleep state Muxo can start (S1 to S3); Modern Standby is not started \
             this way.",
        ),
    }
}

/// What this system offers of [`PowerOff`] now (D134 addendum 2), as logind answers
/// (`busctl call … CanPowerOff`, `CanHibernate`, `CanSuspend`).
#[cfg(not(windows))]
pub fn power_offers() -> PowerOffers {
    let ask = |method: &str, what: &str| -> Offer {
        let output = run(
            Path::new("busctl"),
            [
                "call",
                "org.freedesktop.login1",
                "/org/freedesktop/login1",
                "org.freedesktop.login1.Manager",
                method,
            ],
            Duration::from_secs(5),
        );
        match output {
            Ok(output) if output.exit_code == Some(0) => {
                offer_from_logind(&String::from_utf8_lossy(&output.stdout), what)
            }
            Ok(output) => Offer::Unknown {
                reason: format!("logind gave no answer: {}", output.messages()),
            },
            Err(e) => Offer::Unknown {
                reason: format!("logind could not be asked: {e}"),
            },
        }
    };
    PowerOffers {
        shut_down: ask("CanPowerOff", "shut down"),
        hibernate: ask("CanHibernate", "hibernate"),
        sleep: ask("CanSuspend", "sleep"),
    }
}

/// logind's answer to `Can…` as busctl prints it (`s "yes"`): yes, challenge (polkit asks
/// first), no, na (the system cannot). `what` names the action for the reason, e.g. "sleep".
pub fn offer_from_logind(answer: &str, what: &str) -> Offer {
    let word = answer.split('"').nth(1).unwrap_or("").trim();
    match word {
        "yes" => Offer::Available,
        "challenge" => Offer::AskFirst,
        "no" => Offer::Unavailable {
            reason: format!("This user may not {what} the system (logind: no)."),
        },
        "na" => Offer::Unavailable {
            reason: format!("This system cannot {what} (logind: na)."),
        },
        _ => Offer::Unknown {
            reason: format!("logind answered \"{}\".", answer.trim()),
        },
    }
}

/// Why Muxo cannot keep its window above all others here (D135), or `None` when it can. Windows
/// and X11 let a program do that; Wayland does not (GTK ignores "keep above" there).
pub fn on_top_blocked() -> Option<String> {
    if cfg!(windows) {
        return None;
    }
    wayland_blocks_on_top(
        std::env::var_os("WAYLAND_DISPLAY").as_deref(),
        std::env::var_os("GDK_BACKEND").as_deref(),
    )
}

/// [`on_top_blocked`] for this environment: GTK draws on Wayland when `WAYLAND_DISPLAY` is set,
/// unless the first entry of `GDK_BACKEND` names another backend (e.g. `x11`, then XWayland).
fn wayland_blocks_on_top(
    wayland_display: Option<&OsStr>,
    gdk_backend: Option<&OsStr>,
) -> Option<String> {
    let on_wayland = wayland_display.is_some_and(|d| !d.is_empty());
    let first_backend = gdk_backend
        .and_then(OsStr::to_str)
        .and_then(|list| list.split(',').next())
        .map(str::trim)
        .unwrap_or_default();
    let gtk_takes_wayland = matches!(first_backend, "" | "*" | "wayland");
    (on_wayland && gtk_takes_wayland).then(|| {
        "Wayland does not let Muxo keep its window on top; the desktop may offer it in the \
         window menu."
            .to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_wayland_blocks_keeping_the_window_on_top() {
        let os = |s: &'static str| Some(OsStr::new(s));
        assert!(wayland_blocks_on_top(os("wayland-0"), None).is_some());
        assert!(wayland_blocks_on_top(os("wayland-0"), os("wayland,x11")).is_some());
        assert!(wayland_blocks_on_top(os("wayland-0"), os("*")).is_some());
        // XWayland, or an X11 session without Wayland.
        assert!(wayland_blocks_on_top(os("wayland-0"), os("x11")).is_none());
        assert!(wayland_blocks_on_top(os("wayland-0"), os(" x11 ,wayland")).is_none());
        assert!(wayland_blocks_on_top(None, None).is_none());
        assert!(wayland_blocks_on_top(os(""), None).is_none());
    }

    #[test]
    fn only_a_channel_named_with_a_process_id_counts() {
        assert_eq!(
            channel_pid("muxo-mpv-add-1234", "muxo-mpv-add-", ""),
            Some(1234)
        );
        assert_eq!(
            channel_pid("muxo-mpv-add-1234.sock", "muxo-mpv-add-", ".sock"),
            Some(1234)
        );
        assert_eq!(channel_pid("muxo-mpv-add-x", "muxo-mpv-add-", ""), None);
        assert_eq!(channel_pid("muxo-mpv-add-", "muxo-mpv-add-", ""), None);
        assert_eq!(channel_pid("muxo-mpv-add--5", "muxo-mpv-add-", ""), None);
        // A's channel, not B's; and a file that only starts like one.
        assert_eq!(channel_pid("muxo-mpv-1234", "muxo-mpv-add-", ""), None);
        assert_eq!(
            channel_pid("muxo-mpv-add-1234.sock.bak", "muxo-mpv-add-", ".sock"),
            None
        );
        assert_eq!(
            channel_pid("muxo-mpv-add-99999999999", "muxo-mpv-add-", ""),
            None
        );
    }

    #[test]
    fn logind_answers_become_offers() {
        assert_eq!(offer_from_logind("s \"yes\"\n", "sleep"), Offer::Available);
        assert_eq!(
            offer_from_logind("s \"challenge\"\n", "sleep"),
            Offer::AskFirst
        );
        assert_eq!(
            offer_from_logind("s \"na\"\n", "hibernate"),
            Offer::Unavailable {
                reason: "This system cannot hibernate (logind: na).".to_owned()
            }
        );
        assert!(matches!(
            offer_from_logind("s \"no\"", "shut down"),
            Offer::Unavailable { reason } if reason.contains("may not shut down")
        ));
        assert!(matches!(
            offer_from_logind("", "sleep"),
            Offer::Unknown { .. }
        ));
    }

    /// The system answers (D134 addendum 2). What it offers depends on the PC, so this checks
    /// only that it answers and prints it; shutting down is offered everywhere Muxo runs.
    #[cfg(windows)]
    #[test]
    fn windows_says_what_it_offers() {
        let offers = power_offers();
        eprintln!("{offers:?}");
        assert_eq!(offers.shut_down, Offer::Available);
    }

    /// logind answers for each action (D134 addendum 2); under WSL hibernation is "na".
    #[cfg(not(windows))]
    #[test]
    fn logind_says_what_it_offers() {
        let offers = power_offers();
        eprintln!("{offers:?}");
        for how in [PowerOff::ShutDown, PowerOff::Hibernate, PowerOff::Sleep] {
            assert!(
                !matches!(offers.of(how), Offer::Unknown { .. }),
                "{how:?}: {offers:?}"
            );
        }
    }

    /// Windows takes the request and the guard's thread ends when it drops (D133). Whether the
    /// system really stays awake only shows in `powercfg /requests`, which needs admin rights.
    #[cfg(windows)]
    #[test]
    fn keep_awake_is_taken_and_let_go() {
        let guard = keep_awake("test").unwrap();
        assert!(guard.thread.as_ref().is_some_and(|t| !t.is_finished()));
        drop(guard);
        let again = keep_awake("test").unwrap();
        drop(again);
    }

    /// Never a hold that is not one (D133): a guard means the lock shows in
    /// `systemd-inhibit --list` until it drops; a refusal (as under WSL, where polkit asks for a
    /// password) comes back as an error with the reason.
    #[cfg(not(windows))]
    #[test]
    fn keep_awake_holds_a_sleep_lock_or_says_why_not() {
        let listed = || {
            let out = Command::new("systemd-inhibit")
                .arg("--list")
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout).contains("muxo-test-keep-awake")
        };
        match keep_awake("muxo-test-keep-awake") {
            Ok(guard) => {
                assert!(listed(), "the lock is listed");
                drop(guard);
                assert!(!listed(), "the lock is gone");
            }
            Err(e) => {
                eprintln!("No sleep lock here: {e}");
                assert!(!listed());
                assert!(e.to_string().contains("refused"), "{e}");
            }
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
    fn drive_letters_and_types_are_read() {
        assert_eq!(drive_letter(Path::new(r"d:\films")), Some('D'));
        assert_eq!(drive_letter(Path::new(r"\\?\E:\films")), Some('E'));
        assert_eq!(drive_letter(Path::new(r"\\server\share")), None);
        assert_eq!(drive_letter(Path::new("/home/films")), None);
        assert_eq!(drive_type_of(b"4\r\n"), Some(4));
        assert_eq!(drive_type_of(b""), None);
    }

    #[test]
    fn the_server_of_a_unc_path_is_read_from_the_path() {
        let host = |text: &str| unc_host(text);
        assert_eq!(host(r"\\192.168.178.3\20tb1"), Some("192.168.178.3".into()));
        assert_eq!(host(r"\\NAS\films\a.mkv"), Some("NAS".into()));
        assert_eq!(host("//nas/films"), Some("nas".into()));
        assert_eq!(host(r"\\?\UNC\nas\films"), Some("nas".into()));
        assert_eq!(host(r"\\nas@SSL\DavWWWRoot"), Some("nas@SSL".into()));
        for none in [
            r"\\?\C:\films",
            r"\\.\pipe\muxo",
            r"\\",
            r"C:\films",
            "/home/films",
            "",
        ] {
            assert_eq!(host(none), None, "{none:?}");
        }
        // Only Windows reads the server from the path.
        let expected = cfg!(windows).then(|| "nas".to_owned());
        assert_eq!(network_host(Path::new(r"\\nas\films")), expected);
        assert_eq!(network_host(&std::env::temp_dir()), None);
    }

    #[cfg(windows)]
    #[test]
    fn a_mapped_drive_names_its_share_as_windows_lists_it() {
        // Asks the system for real (D113): each drive PowerShell lists with a network root must
        // give that share. Without mapped drives only the local cases are checked.
        let listed = run(
            Path::new("powershell.exe"),
            [
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                r"Get-PSDrive -PSProvider FileSystem | Where-Object { $_.DisplayRoot -like '\\*' } | ForEach-Object { $_.Name + '=' + $_.DisplayRoot }",
            ],
            Duration::from_secs(30),
        )
        .unwrap();
        for line in String::from_utf8_lossy(&listed.stdout).lines() {
            let Some((name, root)) = line.trim().split_once('=') else {
                continue;
            };
            let letter = name.chars().next().unwrap();
            assert_eq!(
                mapped_share(letter).map(|s| s.to_lowercase()),
                Some(root.to_lowercase()),
                "{letter}:"
            );
            assert_eq!(
                network_host(Path::new(&format!(r"{letter}:\films"))),
                unc_host(root),
                "{letter}:"
            );
        }
        let local = drive_letter(&std::env::temp_dir()).unwrap();
        assert_eq!(mapped_share(local), None);
        assert_eq!(network_host(&std::env::temp_dir()), None);
        assert_eq!(mapped_share('1'), None);
    }

    #[test]
    fn the_local_temp_folder_is_no_network_drive() {
        // Asks the system for real: PowerShell on Windows, /proc/mounts on Linux.
        assert!(!is_network_path(&std::env::temp_dir()));
    }

    #[test]
    fn the_longest_mount_point_decides_whether_a_path_is_on_the_network() {
        let mounts = "/dev/sda1 / ext4 rw 0 0\n\
                      server:/films /mnt/films nfs4 rw 0 0\n\
                      /dev/sdb1 /mnt/films/local ext4 rw 0 0\n\
                      //nas/my\\040share /mnt/my\\040share cifs rw 0 0\n\
                      C:\\134 /mnt/c 9p rw 0 0\n";
        assert!(!mount_is_network(mounts, Path::new("/home/me/films")));
        assert!(mount_is_network(mounts, Path::new("/mnt/films/Season 1")));
        assert!(!mount_is_network(
            mounts,
            Path::new("/mnt/films/local/a.mkv")
        ));
        assert!(mount_is_network(mounts, Path::new("/mnt/my share/a.mkv")));
        assert!(mount_is_network(mounts, Path::new("/mnt/c/Users")));
        // Only whole path parts: "/mnt/films2" is not inside "/mnt/films".
        assert!(!mount_is_network(mounts, Path::new("/mnt/films2")));
    }

    fn output(stdout: &str, stderr: &str) -> ProcessOutput {
        ProcessOutput {
            exit_code: Some(2),
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        }
    }

    #[test]
    fn messages_joins_stdout_and_stderr_and_skips_empty_parts() {
        assert_eq!(
            output("Error: unknown option.\n", "").messages(),
            "Error: unknown option."
        );
        assert_eq!(output(" a ", " b ").messages(), "a b");
        assert_eq!(output("", "").messages(), "");
    }

    #[test]
    fn messages_shortens_long_output_on_a_character_boundary() {
        let long = "ü".repeat(MAX_MESSAGE_CHARS + 10);
        assert_eq!(
            output(&long, "").messages(),
            format!("{} …", "ü".repeat(MAX_MESSAGE_CHARS))
        );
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

    /// A shell command: `cmd /C` on Windows, `sh -c` elsewhere.
    fn shell(script_windows: &str, script_unix: &str) -> (PathBuf, Vec<String>) {
        if cfg!(windows) {
            (
                PathBuf::from("cmd"),
                vec!["/C".to_owned(), script_windows.to_owned()],
            )
        } else {
            (
                PathBuf::from("sh"),
                vec!["-c".to_owned(), script_unix.to_owned()],
            )
        }
    }

    #[test]
    fn streamed_lines_arrive_while_the_program_runs() {
        let (program, args) = shell(
            "echo first& ping -n 3 127.0.0.1 >nul& echo second",
            "echo first; sleep 1; echo second",
        );
        let mut seen: Vec<(String, Instant)> = Vec::new();
        let output = run_streaming(&program, &args, None, |line| {
            seen.push((line.to_owned(), Instant::now()));
        })
        .unwrap();
        assert_eq!(output.exit_code, Some(0));
        let lines: Vec<&str> = seen.iter().map(|(l, _)| l.trim()).collect();
        assert_eq!(lines, ["first", "second"]);
        // The first line came before the program ended, not all at once at the end.
        assert!(seen[1].1 - seen[0].1 >= Duration::from_millis(500));
        assert!(String::from_utf8_lossy(&output.stdout).contains("second"));
    }

    #[test]
    fn a_streamed_program_ends_on_cancel_and_passes_its_exit_code() {
        let (program, args) = shell("ping -n 30 127.0.0.1 >nul", "sleep 30");
        let cancel = AtomicBool::new(false);
        let started = Instant::now();
        let result = thread::scope(|scope| {
            scope.spawn(|| {
                thread::sleep(Duration::from_millis(200));
                cancel.store(true, Ordering::Relaxed);
            });
            run_streaming(&program, &args, Some(&cancel), |_| {})
        });
        assert!(matches!(result, Err(AppError::Cancelled(_))), "{result:?}");
        assert!(started.elapsed() < Duration::from_secs(5));

        let (program, args) = shell("exit 3", "exit 3");
        let output = run_streaming(&program, &args, None, |_| {}).unwrap();
        assert_eq!(output.exit_code, Some(3));
    }

    /// Linux refuses to start a program that is open for writing somewhere (ETXTBSY). A program
    /// the installer just wrote can be, for a moment: a child that another thread forks at that
    /// time inherits the handle until it execs. Seen once in WSL in the install test; here the
    /// handle is held on purpose and closed a little later.
    #[cfg(unix)]
    #[test]
    fn a_program_still_open_for_writing_is_started_once_it_is_closed() {
        use std::fs::{self, OpenOptions};
        use std::io::Write;

        let dir = std::env::temp_dir().join(format!("muxo-test-busy-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let script = dir.join("busy.sh");
        fs::write(&script, "#!/bin/sh\necho started\n").unwrap();
        make_executable(&script).unwrap();
        let mut writer = OpenOptions::new().append(true).open(&script).unwrap();
        writer.write_all(b"\n").unwrap();
        let closer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(150));
            drop(writer);
        });

        let output = run(&script, [] as [&str; 0], Duration::from_secs(10));
        closer.join().unwrap();
        let _ = fs::remove_dir_all(&dir);
        let output = output.unwrap();
        assert_eq!(output.exit_code, Some(0));
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "started");
    }
}
