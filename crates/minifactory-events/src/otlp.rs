//! A loopback OTLP/HTTP receiver for one agent session (DEC-0090).
//!
//! The CLI starts it with the session's id before it launches Claude Code, points the
//! agent's OpenTelemetry export at it with [`Receiver::env`], and collects the events
//! with [`Receiver::finish`] once the agent has stopped. It speaks only what Claude Code
//! sends: `POST /v1/logs` with a JSON body and a `Content-Length`. Other signals are
//! acknowledged and dropped, since the counts come from the events.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::claude_code_source::ClaudeCodeAdapter;
use crate::source::Adapter;
use crate::{Event, EventsError};

/// What an agent's export may weigh: a batch of five seconds of events is far below it.
const MAX_BODY: usize = 16 * 1024 * 1024;
const MAX_HEAD: usize = 16 * 1024;
/// A request that is not whole after this long is dropped, however slowly it trickles.
const WHOLE: Duration = Duration::from_secs(10);
/// A client that goes quiet holds the receiver for no longer than this.
const IDLE: Duration = Duration::from_secs(5);
const POLL: Duration = Duration::from_millis(10);

/// Whether the agent launched as `program` is Claude Code, the only agent that exports
/// what this receiver reads.
pub fn wants_receiver(program: &str) -> bool {
    Path::new(program)
        .file_stem()
        .is_some_and(|name| name == "claude")
}

/// Whether a connection from `peer` is served. The listener is bound to loopback, so this
/// holds the same line if the binding ever changes.
pub fn allowed(peer: SocketAddr) -> bool {
    peer.ip().is_loopback()
}

/// What the receiver heard once it stopped.
#[derive(Debug, Default)]
pub struct Received {
    pub events: Vec<Event>,
    /// One line per export that could not be read, naming why.
    pub refused: Vec<String>,
}

#[derive(Debug)]
pub struct Receiver {
    address: SocketAddr,
    stop: Arc<AtomicBool>,
    worker: JoinHandle<Received>,
}

impl Receiver {
    /// Listens on a free loopback port for the session `session`.
    pub fn start(session: &str) -> Result<Self, EventsError> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .map_err(EventsError::io("listen on", Path::new("127.0.0.1")))?;
        listener
            .set_nonblocking(true)
            .map_err(EventsError::io("configure", Path::new("127.0.0.1")))?;
        let address = listener.local_addr().map_err(EventsError::io(
            "read the address of",
            Path::new("127.0.0.1"),
        ))?;
        let stop = Arc::new(AtomicBool::new(false));
        let adapter = ClaudeCodeAdapter::new(Some(session.to_owned()));
        let worker = {
            let stop = Arc::clone(&stop);
            thread::spawn(move || serve(&listener, &adapter, &stop))
        };
        Ok(Self {
            address,
            stop,
            worker,
        })
    }

    pub const fn address(&self) -> SocketAddr {
        self.address
    }

    /// The environment that makes Claude Code export its events here, with prompt text
    /// off. Traces and metrics stay off: the events carry every count that is kept.
    pub fn env(&self) -> Vec<(&'static str, String)> {
        vec![
            ("CLAUDE_CODE_ENABLE_TELEMETRY", "1".to_owned()),
            ("OTEL_LOGS_EXPORTER", "otlp".to_owned()),
            ("OTEL_METRICS_EXPORTER", "none".to_owned()),
            ("OTEL_TRACES_EXPORTER", "none".to_owned()),
            ("OTEL_EXPORTER_OTLP_PROTOCOL", "http/json".to_owned()),
            (
                "OTEL_EXPORTER_OTLP_ENDPOINT",
                format!("http://{}", self.address),
            ),
            ("OTEL_LOG_USER_PROMPTS", "0".to_owned()),
        ]
    }

    /// Stops listening and hands over what was heard. Call it after the agent has exited,
    /// so its last flush is in.
    pub fn finish(self) -> Received {
        self.stop.store(true, Ordering::SeqCst);
        match self.worker.join() {
            Ok(received) => received,
            Err(_) => Received {
                events: Vec::new(),
                refused: vec!["the receiver stopped unexpectedly".to_owned()],
            },
        }
    }
}

fn serve(listener: &TcpListener, adapter: &ClaudeCodeAdapter, stop: &AtomicBool) -> Received {
    let mut received = Received::default();
    loop {
        match listener.accept() {
            Ok((stream, peer)) => {
                if allowed(peer) {
                    handle(stream, adapter, &mut received);
                }
            }
            Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                if stop.load(Ordering::SeqCst) {
                    return received;
                }
                thread::sleep(POLL);
            }
            Err(err) => {
                received
                    .refused
                    .push(format!("cannot accept a connection: {err}"));
                return received;
            }
        }
    }
}

struct Request {
    method: String,
    path: String,
    body: Vec<u8>,
}

enum Bad {
    /// Answered with this status and reason.
    Status(u16, &'static str),
    /// The client left or went quiet: nothing to answer.
    Gone,
}

fn handle(mut stream: TcpStream, adapter: &ClaudeCodeAdapter, received: &mut Received) {
    let answer = match read_request(&mut stream) {
        Ok(request) => route(&request, adapter, received),
        Err(Bad::Status(code, reason)) => (code, reason),
        Err(Bad::Gone) => return,
    };
    // A client that left before the answer lost nothing the receiver kept.
    if write!(
        stream,
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}",
        answer.0, answer.1
    )
    .is_err()
    {
        // Nothing to retry: the export is kept, the client only misses the answer.
    }
}

fn route(
    request: &Request,
    adapter: &ClaudeCodeAdapter,
    received: &mut Received,
) -> (u16, &'static str) {
    if request.method != "POST" {
        return (405, "Method Not Allowed");
    }
    match request.path.as_str() {
        "/v1/logs" => match adapter.parse(&request.body) {
            Ok(events) => {
                received.events.extend(events);
                (200, "OK")
            }
            Err(why) => {
                received.refused.push(why);
                (400, "Bad Request")
            }
        },
        "/v1/metrics" | "/v1/traces" => (200, "OK"),
        _ => (404, "Not Found"),
    }
}

fn read_request(stream: &mut TcpStream) -> Result<Request, Bad> {
    // The accepted socket of a non-blocking listener may inherit its mode.
    stream.set_nonblocking(false).map_err(|_| Bad::Gone)?;
    stream.set_read_timeout(Some(IDLE)).map_err(|_| Bad::Gone)?;
    let started = Instant::now();
    let mut buffer = Vec::new();
    let mut chunk = [0_u8; 4096];
    let end = loop {
        if let Some(at) = find(&buffer, b"\r\n\r\n") {
            break at;
        }
        if buffer.len() > MAX_HEAD {
            return Err(Bad::Status(431, "Request Header Fields Too Large"));
        }
        if started.elapsed() > WHOLE {
            return Err(Bad::Status(408, "Request Timeout"));
        }
        let read = stream.read(&mut chunk).map_err(|_| Bad::Gone)?;
        if read == 0 {
            return Err(Bad::Gone);
        }
        buffer.extend_from_slice(chunk.get(..read).ok_or(Bad::Gone)?);
    };
    let head = std::str::from_utf8(buffer.get(..end).ok_or(Bad::Gone)?)
        .map_err(|_| Bad::Status(400, "Bad Request"))?
        .to_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or("").split_whitespace();
    let (Some(method), Some(path)) = (first.next(), first.next()) else {
        return Err(Bad::Status(400, "Bad Request"));
    };
    let mut length = None;
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match name.trim().to_ascii_lowercase().as_str() {
            "content-length" => {
                length = Some(
                    value
                        .parse::<usize>()
                        .map_err(|_| Bad::Status(400, "Bad Request"))?,
                );
            }
            "transfer-encoding" => return Err(Bad::Status(411, "Length Required")),
            "content-encoding" if !value.eq_ignore_ascii_case("identity") => {
                return Err(Bad::Status(415, "Unsupported Media Type"));
            }
            _ => {}
        }
    }
    let length = length.unwrap_or(0);
    if length > MAX_BODY {
        return Err(Bad::Status(413, "Payload Too Large"));
    }
    let mut body = buffer.get(end + 4..).unwrap_or(&[]).to_vec();
    while body.len() < length {
        if started.elapsed() > WHOLE {
            return Err(Bad::Status(408, "Request Timeout"));
        }
        let read = stream.read(&mut chunk).map_err(|_| Bad::Gone)?;
        if read == 0 {
            return Err(Bad::Gone);
        }
        body.extend_from_slice(chunk.get(..read).ok_or(Bad::Gone)?);
    }
    body.truncate(length);
    Ok(Request {
        method: method.to_owned(),
        path: path.to_owned(),
        body,
    })
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}
