//! `server.toml`: where `serve` listens, and the certificate it serves HTTPS with.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use thiserror::Error;

use std::time::Duration;

use crate::checks_flow::ChecksSettings;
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
    /// Per project, by slug.
    #[serde(default)]
    pub projects: BTreeMap<String, ProjectSection>,
    #[serde(default)]
    pub sweep: SweepSection,
}

/// How often each project's server writes what has come due (MIS-0251).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SweepSection {
    /// Seconds between two sweeps: at least 5.
    #[serde(default = "default_every")]
    pub every: u64,
}

impl Default for SweepSection {
    fn default() -> Self {
        Self {
            every: default_every(),
        }
    }
}

fn default_every() -> u64 {
    crate::sweep::DEFAULT_EVERY.as_secs()
}

/// What `server.toml` says of one project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectSection {
    /// The jobs of the host's checks that gate the project's changes; without any, every
    /// job does. It moves into Settings with MIS-0128.
    #[serde(default)]
    pub gate: Vec<String>,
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
    /// The secret the webhook at `/p/<slug>/github` is signed with. Without one the
    /// route is off.
    #[serde(default)]
    pub webhook_secret: Option<String>,
    /// Seconds between reads of the checks of every open change, for a server the host
    /// cannot reach. Without it only webhooks are heard.
    #[serde(default)]
    pub poll: Option<u64>,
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
    #[error("{CONFIG}: sweep.every is {0} seconds, and must be at least 5")]
    SweepTooOften(u64),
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
        if self.sweep.every < crate::sweep::MIN_EVERY.as_secs() {
            return Err(ConfigError::SweepTooOften(self.sweep.every));
        }
        Ok(())
    }

    /// The time between two sweeps.
    pub fn sweep_every(&self) -> Duration {
        Duration::from_secs(self.sweep.every)
    }

    /// What the server needs to read checks.
    pub fn checks(&self) -> ChecksSettings {
        ChecksSettings {
            secret: self
                .github
                .as_ref()
                .and_then(|github| github.webhook_secret.clone()),
            poll: self
                .github
                .as_ref()
                .and_then(|github| github.poll)
                .filter(|seconds| *seconds > 0)
                .map(Duration::from_secs),
            gates: self
                .projects
                .iter()
                .map(|(slug, section)| (slug.clone(), section.gate.clone()))
                .collect(),
        }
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
