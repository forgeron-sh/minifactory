//! `server.toml`: where `serve` listens, and the certificate it serves HTTPS with.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use thiserror::Error;

use crate::server::CONFIG;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub listen: SocketAddr,
    #[serde(default)]
    pub tls: Option<Tls>,
    /// The code host the server opens changes on. Without it the server opens none and
    /// missions keep their local flow.
    #[serde(default)]
    pub github: Option<GithubApp>,
}

/// The GitHub App the server acts as (DEC-0102, DEC-0107). Whoever controls the server
/// can merge on the repository through it: the key is a file, never in this one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GithubApp {
    pub app_id: u64,
    pub installation_id: u64,
    /// The App's private key, PEM, relative to the data directory unless absolute.
    pub private_key: PathBuf,
    /// The API's address; only a GitHub Enterprise server or a test changes it.
    #[serde(default = "default_api")]
    pub api: String,
}

fn default_api() -> String {
    "https://api.github.com".to_owned()
}

/// PEM files, relative to the data directory unless absolute.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tls {
    pub cert: PathBuf,
    pub key: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConfigError {
    #[error("{CONFIG}: {0}")]
    Unreadable(String),
    /// Tokens travel in every request, so they never cross a network in clear (DEC-0104).
    #[error(
        "refusing plain HTTP on {0}: it is not a loopback address; set tls.cert and tls.key in {CONFIG}, or listen on 127.0.0.1 behind a reverse proxy"
    )]
    PlainOutsideLoopback(SocketAddr),
}

impl Config {
    /// Reads and checks a configuration's text.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        let config: Self = toml::from_str(text)
            .map_err(|err| ConfigError::Unreadable(err.message().replace('\n', " ")))?;
        config.check()?;
        Ok(config)
    }

    /// Refuses plain HTTP on any address that is not loopback.
    pub fn check(&self) -> Result<(), ConfigError> {
        if self.tls.is_none() && !self.listen.ip().is_loopback() {
            return Err(ConfigError::PlainOutsideLoopback(self.listen));
        }
        Ok(())
    }

    /// The configuration of a data directory, with its TLS paths made absolute.
    pub fn read(data: &Path) -> Result<Self, ConfigError> {
        let path = data.join(CONFIG);
        let text = std::fs::read_to_string(&path)
            .map_err(|err| ConfigError::Unreadable(err.to_string()))?;
        let mut config = Self::parse(&text)?;
        if let Some(tls) = &mut config.tls {
            tls.cert = data.join(&tls.cert);
            tls.key = data.join(&tls.key);
        }
        if let Some(github) = &mut config.github {
            github.private_key = data.join(&github.private_key);
        }
        Ok(config)
    }
}
