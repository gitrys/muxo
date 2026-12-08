//! Running programs: with a time limit, cancellable, capped or streamed, and left running.

use super::*;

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

#[cfg(test)]
mod tests {
    use super::*;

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
