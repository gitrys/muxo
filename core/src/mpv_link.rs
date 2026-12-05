//! A lasting connection to one mpv (D146): for commands that must reach two mpv at the same
//! moment, where opening a connection per command ([`platform::mpv_command`]) takes too long and
//! varies too much. Audio sync no longer uses it (D155, Muxo plays the sound itself); it is kept
//! for Muxo's own mpv control bar (TODO, Plan 4b).
//!
//! One thread owns the connection and does each exchange in turn: it writes a command and reads
//! until its answer. Reading and writing at the same time from two threads would not help on
//! Windows, where the I/O of a pipe opened for synchronous use is done one after the other. The
//! caller waits for the answer with a time limit, as a named pipe has no read timeout without
//! unsafe code; an mpv that hangs leaves the thread waiting, and the link counts as broken.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use crate::AppError;
use crate::platform;

/// How long a command waits for mpv's answer.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(3);

struct Request {
    command: Vec<Value>,
    answer: mpsc::Sender<Result<Value, AppError>>,
}

/// A lasting connection to the mpv listening at an IPC channel. Usable from several threads; their
/// commands are sent one after the other.
pub struct MpvLink {
    requests: mpsc::Sender<Request>,
}

impl MpvLink {
    /// Connects to the mpv at `ipc`; `Ok(None)`: nobody listens there (yet). mpv's events are
    /// switched off for this connection: nobody reads them.
    pub fn connect(ipc: &Path) -> Result<Option<Self>, AppError> {
        let Some(stream) = platform::mpv_connect(ipc)? else {
            return Ok(None);
        };
        let (requests, received) = mpsc::channel::<Request>();
        thread::Builder::new()
            .name("mpv-link".to_owned())
            .spawn(move || serve(stream, &received))
            .map_err(|e| AppError::Internal(format!("Talking to mpv could not start: {e}.")))?;
        let link = Self { requests };
        link.command(&[json!("disable_event"), json!("all")])?;
        Ok(Some(link))
    }

    /// [`connect`](Self::connect) to an mpv just started: tries until it has opened its channel,
    /// at most for `timeout`.
    pub fn connect_within(ipc: &Path, timeout: Duration) -> Result<Self, AppError> {
        let deadline = std::time::Instant::now() + timeout;
        loop {
            if let Some(link) = Self::connect(ipc)? {
                return Ok(link);
            }
            if std::time::Instant::now() > deadline {
                return Err(AppError::ToolFailed(
                    "mpv did not open its channel in time.".to_owned(),
                ));
            }
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// Sends `command` (mpv's JSON IPC, e.g. `["seek", 12.5, "absolute"]`) and returns the
    /// answer's `data` (`Null` if it has none). An error when mpv refuses it, does not answer in
    /// time or is gone.
    pub fn command(&self, command: &[Value]) -> Result<Value, AppError> {
        let (answer, receiver) = mpsc::channel();
        self.requests
            .send(Request {
                command: command.to_vec(),
                answer,
            })
            .map_err(|_| gone())?;
        receiver.recv_timeout(ANSWER_TIMEOUT).map_err(|e| match e {
            mpsc::RecvTimeoutError::Timeout => {
                AppError::ToolFailed("mpv did not answer.".to_owned())
            }
            mpsc::RecvTimeoutError::Disconnected => gone(),
        })?
    }

    /// mpv's property `name`; `Null` while it has none (e.g. `time-pos` before a file is loaded).
    pub fn get(&self, name: &str) -> Result<Value, AppError> {
        match self.command(&[json!("get_property"), json!(name)]) {
            // mpv's answer for a property without a value now.
            Err(AppError::ToolFailed(text)) if text.contains("property unavailable") => {
                Ok(Value::Null)
            }
            other => other,
        }
    }

    /// Sets mpv's property `name` to `value`.
    pub fn set(&self, name: &str, value: Value) -> Result<(), AppError> {
        self.command(&[json!("set_property"), json!(name), value])
            .map(|_| ())
    }
}

fn gone() -> AppError {
    AppError::ToolFailed("mpv closed the connection.".to_owned())
}

/// The link's thread: each request is written and its answer read before the next one.
fn serve<S: Read + Write>(stream: S, requests: &mpsc::Receiver<Request>) {
    let mut reader = BufReader::new(stream);
    let mut id: u64 = 0;
    for request in requests {
        id += 1;
        // The caller may have stopped waiting; then nobody needs the answer.
        match exchange(&mut reader, id, &request.command) {
            Ok(answer) => {
                let _ = request.answer.send(answer);
            }
            Err(broken) => {
                let _ = request.answer.send(Err(broken));
                return;
            }
        }
    }
}

/// Writes the command and reads until its answer. The outer error: the connection broke; the
/// inner one: mpv refused the command.
fn exchange<S: Read + Write>(
    reader: &mut BufReader<S>,
    id: u64,
    command: &[Value],
) -> Result<Result<Value, AppError>, AppError> {
    let io = |e: std::io::Error| AppError::ToolFailed(format!("Talking to mpv failed: {e}."));
    let line = format!("{}\n", json!({ "command": command, "request_id": id }));
    let stream = reader.get_mut();
    stream.write_all(line.as_bytes()).map_err(io)?;
    stream.flush().map_err(io)?;
    let mut text = String::new();
    loop {
        text.clear();
        if reader.read_line(&mut text).map_err(io)? == 0 {
            return Err(gone());
        }
        // Events sent before they were switched off, and answers to commands whose caller gave
        // up waiting, are passed over.
        let Ok(answer) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        if answer.get("request_id").and_then(Value::as_u64) != Some(id) {
            continue;
        }
        return Ok(match answer.get("error").and_then(Value::as_str) {
            Some("success") => Ok(answer.get("data").cloned().unwrap_or(Value::Null)),
            error => Err(AppError::ToolFailed(format!(
                "mpv refused the command: {}.",
                error.unwrap_or("no answer")
            ))),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// A fake mpv: what it "sends" is read from `incoming`, what is written to it is kept.
    struct Fake {
        incoming: Cursor<Vec<u8>>,
        written: Vec<u8>,
    }

    impl Read for Fake {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.incoming.read(buf)
        }
    }

    impl Write for Fake {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.written.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn fake(incoming: &str) -> BufReader<Fake> {
        BufReader::new(Fake {
            incoming: Cursor::new(incoming.as_bytes().to_vec()),
            written: Vec::new(),
        })
    }

    #[test]
    fn the_answer_to_the_command_is_found_past_events_and_old_answers() {
        let mut reader = fake(concat!(
            "{\"event\":\"pause\"}\n",
            "{\"request_id\":3,\"error\":\"success\",\"data\":1.0}\n",
            "{\"request_id\":4,\"error\":\"success\",\"data\":12.5}\n",
        ));
        let data = exchange(&mut reader, 4, &[json!("get_property"), json!("time-pos")]);
        assert_eq!(data.ok().and_then(Result::ok), Some(json!(12.5)));
        let written = String::from_utf8(reader.get_ref().written.clone()).unwrap_or_default();
        assert_eq!(
            written,
            "{\"command\":[\"get_property\",\"time-pos\"],\"request_id\":4}\n"
        );
    }

    #[test]
    fn a_refused_command_and_a_closed_connection_are_errors() {
        let mut reader = fake("{\"request_id\":1,\"error\":\"property unavailable\"}\n");
        // Refused: the connection holds, the command failed.
        let refused = exchange(&mut reader, 1, &[json!("get_property"), json!("x")]);
        assert!(
            matches!(&refused, Ok(Err(AppError::ToolFailed(t))) if t.contains("property unavailable")),
            "{refused:?}"
        );
        // Closed: the connection is broken.
        let mut reader = fake("");
        let closed = exchange(&mut reader, 1, &[json!("quit")]);
        assert!(
            matches!(&closed, Err(AppError::ToolFailed(t)) if t.contains("closed")),
            "{closed:?}"
        );
    }

    #[test]
    fn a_command_without_data_answers_null() {
        let mut reader = fake("{\"request_id\":1,\"error\":\"success\"}\n");
        let answer = exchange(&mut reader, 1, &[json!("seek"), json!(1)]);
        assert_eq!(answer.ok().and_then(Result::ok), Some(Value::Null));
    }
}
