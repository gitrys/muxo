//! Everything that differs between Windows and Linux (AGENTS.md: platform module).

use std::ffi::OsStr;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::AppError;

/// An external program the app runs.
#[derive(Debug, Clone, Copy)]
pub struct Tool {
    /// Program name without extension, e.g. `mkvmerge`.
    pub name: &'static str,
    /// Folder below `tools/` where the portable app keeps it, e.g. `mkvtoolnix`.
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

/// Finds a tool: first the environment variable, then `<root>/tools/<folder>/` for each root,
/// then the `PATH`.
pub fn find_tool(tool: &Tool, roots: &[PathBuf]) -> Result<PathBuf, AppError> {
    if let Some(path) = std::env::var_os(tool.env_var).map(PathBuf::from)
        && path.is_file()
    {
        return Ok(path);
    }

    let file_name = executable_name(tool.name);
    let in_roots = roots
        .iter()
        .map(|root| root.join("tools").join(tool.folder).join(&file_name));
    let on_path = std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .map(|dir| dir.join(&file_name));

    in_roots
        .chain(on_path)
        .find(|path| path.is_file())
        .ok_or_else(|| {
            AppError::ToolNotFound(format!(
                "{} was not found. Put it into tools/{}/, add it to the PATH or set {}.",
                tool.name, tool.folder, tool.env_var
            ))
        })
}

/// Exit code and captured output of a finished program.
#[derive(Debug)]
pub struct ProcessOutput {
    /// `None` if the program was ended by a signal.
    pub exit_code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Runs a program without a shell and without a console window, and stops it after `timeout`.
pub fn run<I, S>(program: &Path, args: I, timeout: Duration) -> Result<ProcessOutput, AppError>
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

    let mut child = command
        .spawn()
        .map_err(|e| AppError::ToolFailed(format!("{display} could not be started: {e}.")))?;

    // Read both pipes on their own threads so a full pipe cannot block the program.
    let stdout = child.stdout.take().map(read_to_end_on_thread);
    let stderr = child.stderr.take().map(read_to_end_on_thread);

    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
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

    Ok(ProcessOutput {
        exit_code: status.code(),
        stdout: stdout.map(join_reader).unwrap_or_default(),
        stderr: stderr.map(join_reader).unwrap_or_default(),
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
