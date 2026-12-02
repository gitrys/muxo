//! Whether a folder can be reached, asked so that a server that is off cannot hold Muxo up
//! (D112). Asking the system whether a folder on such a server exists blocks until Windows gives
//! up, often 20 to 60 seconds. So the computer is asked first, by a short TCP connection to its
//! file sharing (SMB), and the folder itself only with a time limit.

use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::servers::monitor;
use crate::{AppError, platform};

/// The port of Windows file sharing (SMB); a server that does not take a connection there has
/// no share to offer.
pub const SMB_PORT: u16 = 445;

/// How long a server may take to accept the connection to its file sharing.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(1);

/// How long looking up the name and connecting may take in all: a name may stand for more than
/// one address, each tried with [`PROBE_TIMEOUT`].
const PROBE_LIMIT: Duration = Duration::from_secs(2);

/// How long the system may take to say whether a folder exists; as long as the sidebar waits for
/// a folder (D37).
pub const FOLDER_TIMEOUT: Duration = crate::folders::listing::LIST_TIMEOUT;

/// Runs `work` on a thread of its own and waits for it at most `timeout`: `None` when it took
/// longer. A late thread runs on until the system answers it; its result is dropped.
pub fn within<T: Send + 'static>(
    timeout: Duration,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<Option<T>, AppError> {
    let (sender, answer) = mpsc::channel();
    thread::Builder::new()
        .name("reach".to_owned())
        .spawn(move || {
            // The receiver is gone when the answer came too late.
            let _ = sender.send(work());
        })
        .map_err(|e| AppError::Internal(format!("A check could not start: {e}.")))?;
    Ok(answer.recv_timeout(timeout).ok())
}

/// Whether the computer that holds `path` answers, without touching `path`: `Ok` for a local
/// path. Refused at once when `offline_server` names the server the online check (D50) found
/// off; else refused when the computer takes no connection to its file sharing.
pub fn check_host(path: &Path, offline_server: Option<String>) -> Result<(), AppError> {
    check_host_on(path, offline_server, SMB_PORT)
}

/// [`check_host`] with the port to try, for the tests (Windows itself listens on 445).
pub fn check_host_on(
    path: &Path,
    offline_server: Option<String>,
    port: u16,
) -> Result<(), AppError> {
    let Some(host) = platform::network_host(path) else {
        return Ok(());
    };
    if let Some(server) = offline_server {
        return Err(AppError::Io(format!(
            "The server {server} is off, so {} cannot be reached. Wake it up or choose another folder.",
            path.display()
        )));
    }
    // A WebDAV share (\\server@SSL\…) does not use SMB; the folder check alone decides.
    if host.contains('@') {
        return Ok(());
    }
    let probe = host.clone();
    let answered = within(PROBE_LIMIT, move || {
        monitor::reachable(&probe, port, PROBE_TIMEOUT)
    })?;
    if answered == Some(true) {
        Ok(())
    } else {
        Err(AppError::Io(format!(
            "{host} does not answer, so {} cannot be reached. Is the server on?",
            path.display()
        )))
    }
}

/// Whether `folder` is an existing folder, asked without stalling: [`check_host`] first, then the
/// system with [`FOLDER_TIMEOUT`].
pub fn check_folder(folder: &Path, offline_server: Option<String>) -> Result<(), AppError> {
    check_host(folder, offline_server)?;
    let asked = folder.to_path_buf();
    match within(FOLDER_TIMEOUT, move || asked.is_dir())? {
        Some(true) => Ok(()),
        Some(false) => Err(AppError::Io(format!(
            "The folder {} does not exist.",
            folder.display()
        ))),
        None => Err(AppError::Io(format!(
            "The folder {} did not answer within {} seconds. Is the drive or server on?",
            folder.display(),
            FOLDER_TIMEOUT.as_secs()
        ))),
    }
}
