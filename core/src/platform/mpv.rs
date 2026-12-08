//! Talking to an mpv that Muxo started: its channel (named pipe or socket), commands and answers.

use super::*;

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
