//! Talking to a subtitle service: one agent for its API, one for files. A redirect is followed by
//! hand, so the key goes only where the request went first: an answer of the API that points to
//! another host is refused, a file elsewhere is fetched without the key.

use std::time::Duration;

use ureq::http::Response;
use ureq::{Agent, Body};

use super::Service;
use crate::AppError;
use crate::subdl::download::DOWNLOAD_TIMEOUT;

const NETWORK_TIMEOUT: Duration = Duration::from_secs(15);
/// Longest answer of an API read; a page of results is far below.
const MAX_ANSWER_BYTES: u64 = 4 * 1024 * 1024;
/// Redirects followed one after the other.
const MAX_REDIRECTS: u32 = 3;

/// The key (or a login) as a request carries it.
#[derive(Clone, Copy)]
pub struct Header<'a> {
    pub name: &'a str,
    pub value: &'a str,
}

/// A GET of a file.
pub struct FileRequest<'a> {
    /// What it is in an error ("download").
    pub what: &'a str,
    pub url: &'a str,
    pub query: &'a [(&'a str, &'a str)],
    pub key: Option<Header<'a>>,
    /// Texts no message may hold.
    pub secrets: &'a [&'a str],
    pub max_bytes: u64,
    /// The error for a longer file.
    pub too_large: fn() -> AppError,
    /// Whether the file may be fetched from this link the service sent instead (`https`, without
    /// the key).
    pub elsewhere: &'a dyn Fn(&str) -> bool,
}

pub struct Http {
    service: &'static Service,
    api: Agent,
    files: Agent,
    /// For a file elsewhere: no key goes there.
    elsewhere: Agent,
}

/// HTTP errors come back as answers and redirects are not followed.
fn config(user_agent: &str) -> ureq::config::ConfigBuilder<ureq::typestate::AgentScope> {
    Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .user_agent(user_agent)
}

/// Where `location`, sent for a request of `url`, leads on the same host (scheme, host and port);
/// `None` when it leads elsewhere.
fn same_host_target(url: &str, location: &str) -> Option<String> {
    let origin_of = |link: &str| -> Option<String> {
        let (scheme, rest) = link.split_once("://")?;
        let host = rest.split(['/', '?', '#', '\\']).next()?;
        Some(format!("{scheme}://{host}").to_ascii_lowercase())
    };
    let origin = origin_of(url)?;
    if location.starts_with('/') && !location.starts_with("//") && !location.starts_with("/\\") {
        return Some(format!("{origin}{location}"));
    }
    (origin_of(location)? == origin).then(|| location.to_owned())
}

/// The link of a redirect, `None` for any other answer.
fn redirect_of(response: &Response<Body>) -> Option<String> {
    if !matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
        return None;
    }
    let location = response.headers().get("location")?.to_str().ok()?;
    Some(location.to_owned())
}

impl Http {
    pub fn new(service: &'static Service, user_agent: &str) -> Http {
        let api = config(user_agent)
            .timeout_connect(Some(NETWORK_TIMEOUT))
            .timeout_recv_response(Some(NETWORK_TIMEOUT))
            .timeout_per_read(Some(NETWORK_TIMEOUT))
            .build();
        let files = config(user_agent)
            .timeout_global(Some(DOWNLOAD_TIMEOUT))
            .build();
        let elsewhere = config(user_agent)
            .max_redirects(MAX_REDIRECTS)
            .https_only(true)
            .timeout_global(Some(DOWNLOAD_TIMEOUT))
            .build();
        Http {
            service,
            api: Agent::new_with_config(api),
            files: Agent::new_with_config(files),
            elsewhere: Agent::new_with_config(elsewhere),
        }
    }

    /// GETs `url` with `query`; HTTP status and body. `what` names it in an error, `headers` carry
    /// the key, which goes on only to the same host.
    pub fn get(
        &self,
        what: &str,
        url: &str,
        query: &[(&str, &str)],
        headers: &[Header<'_>],
        secrets: &[&str],
    ) -> Result<(u16, String), AppError> {
        let failed = |e: ureq::Error| Err(self.service.unreachable(what, &e.to_string(), secrets));
        let mut target = url.to_owned();
        let mut query = query;
        let mut left = MAX_REDIRECTS;
        loop {
            let mut request = self.api.get(&target).header("Accept", "application/json");
            for header in headers {
                request = request.header(header.name, header.value);
            }
            for (name, value) in query {
                request = request.query(*name, *value);
            }
            let response = match request.call() {
                Ok(response) => response,
                Err(e) => return failed(e),
            };
            if let Some(location) = redirect_of(&response) {
                target = same_host_target(&target, &location)
                    .filter(|_| left > 0)
                    .ok_or_else(|| self.sent_elsewhere("request"))?;
                left -= 1;
                // The link it sent holds them already.
                query = &[];
                continue;
            }
            return self.read_text(what, response, secrets);
        }
    }

    /// POSTs `body` as JSON to `url`; HTTP status and answer. A redirect is not followed.
    pub fn post(
        &self,
        what: &str,
        url: &str,
        body: &serde_json::Value,
        headers: &[Header<'_>],
        secrets: &[&str],
    ) -> Result<(u16, String), AppError> {
        let mut request = self
            .api
            .post(url)
            .header("Accept", "application/json")
            .header("Content-Type", "application/json");
        for header in headers {
            request = request.header(header.name, header.value);
        }
        match request.send(body.to_string()) {
            Ok(response) => self.read_text(what, response, secrets),
            Err(e) => Err(self.service.unreachable(what, &e.to_string(), secrets)),
        }
    }

    /// GETs a file; HTTP status and content.
    pub fn file(&self, wanted: &FileRequest<'_>) -> Result<(u16, Vec<u8>), AppError> {
        let failed = |e: &str| self.service.unreachable(wanted.what, e, wanted.secrets);
        let mut request = self.files.get(wanted.url);
        if let Some(key) = &wanted.key {
            request = request.header(key.name, key.value);
        }
        for (name, value) in wanted.query {
            request = request.query(*name, *value);
        }
        let mut response = request.call().map_err(|e| failed(&e.to_string()))?;
        if let Some(location) = redirect_of(&response) {
            let link = same_host_target(wanted.url, &location).unwrap_or(location);
            let follow = link.starts_with("https://")
                && !wanted.secrets.iter().any(|s| link.contains(s))
                && (wanted.elsewhere)(&link);
            if !follow {
                return Err(self.sent_elsewhere("download"));
            }
            response = self
                .elsewhere
                .get(&link)
                .call()
                // The link can hold a one-time ticket.
                .map_err(|_| failed("the redirected request failed"))?;
        }
        let status = response.status().as_u16();
        let read = response
            .into_body()
            .with_config()
            .limit(wanted.max_bytes)
            .read_to_vec();
        match read {
            Ok(bytes) => Ok((status, bytes)),
            Err(ureq::Error::BodyExceedsLimit(_)) => Err((wanted.too_large)()),
            Err(e) => Err(failed(&e.to_string())),
        }
    }

    fn read_text(
        &self,
        what: &str,
        response: Response<Body>,
        secrets: &[&str],
    ) -> Result<(u16, String), AppError> {
        let status = response.status().as_u16();
        let body = response
            .into_body()
            .with_config()
            .limit(MAX_ANSWER_BYTES)
            .read_to_string()
            .map_err(|e| self.service.unreachable(what, &e.to_string(), secrets))?;
        Ok((status, body))
    }

    fn sent_elsewhere(&self, what: &str) -> AppError {
        AppError::ToolFailed(format!(
            "{} sent the {what} elsewhere; Muxo does not follow it.",
            self.service.name
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc::{Receiver, channel};
    use std::thread;

    use super::*;

    static SERVICE: Service = Service {
        name: "SubTest",
        table: "none",
        key_from: "",
        too_many: "",
    };

    /// A server on this computer that gives `answers` one after the other; its address and the
    /// requests it got.
    fn server(answers: Vec<String>) -> (String, Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let (send, requests) = channel();
        thread::spawn(move || {
            for answer in answers {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = Vec::new();
                let mut buffer = [0; 1024];
                while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                    let read = stream.read(&mut buffer).unwrap();
                    request.extend_from_slice(&buffer[..read]);
                }
                send.send(String::from_utf8(request).unwrap()).unwrap();
                stream.write_all(answer.as_bytes()).unwrap();
            }
        });
        (address, requests)
    }

    fn answer(status: &str, headers: &str, body: &str) -> String {
        format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n{body}",
            body.len()
        )
    }

    const KEY: Header<'static> = Header {
        name: "X-API-Key",
        value: "secret-key",
    };

    #[test]
    fn the_key_never_follows_a_redirect_to_another_host() {
        let (other, others) = server(vec![answer("200 OK", "", "{}")]);
        let moved = answer("302 Found", &format!("Location: {other}/take\r\n"), "");
        let (address, requests) = server(vec![moved]);
        let http = Http::new(&SERVICE, "Muxo test");
        let refused = http
            .get(
                "/search",
                &format!("{address}/search"),
                &[],
                &[KEY],
                &["secret-key"],
            )
            .unwrap_err();
        assert_eq!(
            refused.to_string(),
            "SubTest sent the request elsewhere; Muxo does not follow it."
        );
        assert!(
            requests
                .recv()
                .unwrap()
                .to_lowercase()
                .contains("x-api-key: secret-key")
        );
        assert!(others.try_recv().is_err(), "the other host was not asked");
    }

    #[test]
    fn a_redirect_on_the_same_host_is_followed_with_the_key() {
        let moved = answer("301 Moved", "Location: /search?q=a&page=1\r\n", "");
        let (address, requests) = server(vec![moved, answer("200 OK", "", "{\"a\":1}")]);
        let http = Http::new(&SERVICE, "Muxo test");
        let got = http
            .get(
                "/search",
                &format!("{address}/search"),
                &[("page", "1"), ("q", "a")],
                &[KEY],
                &["secret-key"],
            )
            .unwrap();
        assert_eq!(got, (200, "{\"a\":1}".to_owned()));
        assert!(
            requests
                .recv()
                .unwrap()
                .starts_with("GET /search?page=1&q=a ")
        );
        let second = requests.recv().unwrap();
        assert!(second.starts_with("GET /search?q=a&page=1 "));
        assert!(second.to_lowercase().contains("x-api-key: secret-key"));
    }

    #[test]
    fn a_file_elsewhere_needs_https_and_a_yes_and_never_the_key_in_its_link() {
        let http = Http::new(&SERVICE, "Muxo test");
        for (location, allowed) in [
            ("http://127.0.0.1:9/file", true),
            ("https://127.0.0.1:9/file", false),
            ("https://127.0.0.1:9/file?api_key=secret-key", true),
        ] {
            let moved = answer("302 Found", &format!("Location: {location}\r\n"), "");
            let (address, _requests) = server(vec![moved]);
            let refused = http
                .file(&FileRequest {
                    what: "download",
                    url: &format!("{address}/file"),
                    query: &[],
                    key: Some(KEY),
                    secrets: &["secret-key"],
                    max_bytes: 100,
                    too_large: || AppError::ToolFailed("too large".to_owned()),
                    elsewhere: &|_| allowed,
                })
                .unwrap_err();
            assert_eq!(
                refused.to_string(),
                "SubTest sent the download elsewhere; Muxo does not follow it.",
                "{location}"
            );
        }
    }

    #[test]
    fn a_file_is_read_up_to_its_limit() {
        let http = Http::new(&SERVICE, "Muxo test");
        let load = |max_bytes| {
            let (address, _requests) = server(vec![answer("200 OK", "", "12345")]);
            http.file(&FileRequest {
                what: "download",
                url: &address,
                query: &[],
                key: None,
                secrets: &[],
                max_bytes,
                too_large: || AppError::ToolFailed("too large".to_owned()),
                elsewhere: &|_| false,
            })
        };
        assert_eq!(load(5).unwrap(), (200, b"12345".to_vec()));
        assert_eq!(load(4).unwrap_err().to_string(), "too large");
    }

    #[test]
    fn the_same_host_is_the_same_scheme_name_and_port() {
        let url = "https://api.example.com/v1/search?q=a";
        let to = |location: &str| same_host_target(url, location);
        assert_eq!(
            to("/v1/other?b=1").as_deref(),
            Some("https://api.example.com/v1/other?b=1")
        );
        assert!(to("https://API.example.com/x").is_some());
        for elsewhere in [
            "https://example.com/x",
            "http://api.example.com/x",
            "https://api.example.com:8443/x",
            "https://api.example.com@evil.example/x",
            "https://api.example.com.evil.example/x",
            "//evil.example/x",
            "/\\evil.example/x",
            "https://evil.example\\@api.example.com/x",
            "other",
        ] {
            assert_eq!(to(elsewhere), None, "{elsewhere}");
        }
    }
}
