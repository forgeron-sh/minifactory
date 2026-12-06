//! The transport: blocking HTTP with the bearer token and the protocol version on every
//! request, and the server's refusals read back as [`Refusal`].

use std::time::Duration;

use minifactory_protocol::{PROTOCOL_VERSION, Refusal, VERSION_HEADER};
use serde::de::DeserializeOwned;

use super::ClientError;

/// How long a connection waits to be made before the server is reported as unreachable.
const CONNECT: Duration = Duration::from_secs(10);

/// How long a whole request may take. Long, since a drive save of 50 MB is one request
/// and a client that gave up after the server committed would save it twice.
const REQUEST: Duration = Duration::from_secs(600);

#[derive(Clone)]
pub struct Http {
    agent: ureq::Agent,
    url: String,
    authorization: String,
}

/// Makes ring the process's TLS provider. Another part of the process may have installed
/// it first, which is as good.
#[expect(
    deprecated,
    reason = "ring builds without a C toolchain and keeps the licence set of deny.toml; the client needs no post-quantum key exchange yet"
)]
fn install_ring() {
    rustls::crypto::ring::default_provider()
        .install_default()
        .ok();
}

impl Http {
    pub fn new(url: &str, token: &str) -> Result<Self, ClientError> {
        install_ring();
        let url = url.trim_end_matches('/').to_owned();
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(ClientError::bad(format!(
                "{url} is not an http or https address"
            )));
        }
        let agent: ureq::Agent = ureq::Agent::config_builder()
            // A refusal is an answer to read, not an error of the transport.
            .http_status_as_error(false)
            .timeout_connect(Some(CONNECT))
            .timeout_global(Some(REQUEST))
            .build()
            .into();
        Ok(Self {
            agent,
            url,
            authorization: format!("Bearer {token}"),
        })
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    /// The bearer token, for the WebSocket of the files link, which opens its own stream.
    pub fn token(&self) -> &str {
        self.authorization
            .strip_prefix("Bearer ")
            .unwrap_or(&self.authorization)
    }

    /// One request: a GET without a body, a POST with one. The answer's bytes when the
    /// status is 2xx, else the server's refusal.
    pub fn bytes(&self, path: &str, body: Option<Vec<u8>>) -> Result<Vec<u8>, ClientError> {
        let address = format!("{}{path}", self.url);
        let unreachable = |err: ureq::Error| ClientError::Unreachable {
            url: self.url.clone(),
            cause: err.to_string(),
        };
        let mut response = match body {
            None => self
                .agent
                .get(&address)
                .header("authorization", &self.authorization)
                .header(VERSION_HEADER, PROTOCOL_VERSION.to_string())
                .call(),
            Some(body) => self
                .agent
                .post(&address)
                .header("authorization", &self.authorization)
                .header(VERSION_HEADER, PROTOCOL_VERSION.to_string())
                .send(&body[..]),
        }
        .map_err(unreachable)?;
        let status = response.status().as_u16();
        let bytes = response
            .body_mut()
            .with_config()
            .limit(256 * 1024 * 1024)
            .read_to_vec()
            .map_err(|err| ClientError::Unreachable {
                url: self.url.clone(),
                cause: err.to_string(),
            })?;
        if (200..300).contains(&status) {
            return Ok(bytes);
        }
        match serde_json::from_slice::<Refusal>(&bytes) {
            Ok(refusal) => Err(ClientError::Refused(refusal)),
            Err(_) => Err(ClientError::NotAServer {
                url: self.url.clone(),
                cause: format!("it answered {status} to {path}"),
            }),
        }
    }

    pub fn json<T: DeserializeOwned>(
        &self,
        path: &str,
        body: Option<Vec<u8>>,
    ) -> Result<T, ClientError> {
        let bytes = self.bytes(path, body)?;
        serde_json::from_slice(&bytes).map_err(|err| ClientError::NotAServer {
            url: self.url.clone(),
            cause: format!("its answer to {path} does not parse: {err}"),
        })
    }
}

/// `text` as a query value: every byte but an unreserved one as `%XX`.
pub fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

impl std::fmt::Debug for Http {
    /// Without the authorization header: a token must not reach a log or a panic message.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Http")
            .field("url", &self.url)
            .finish_non_exhaustive()
    }
}
