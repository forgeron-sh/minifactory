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
        Ok(config)
    }
}
