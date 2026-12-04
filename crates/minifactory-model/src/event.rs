//! The envelope every event of the warehouse is written in (DEC-0090): CloudEvents 1.0
//! with Minifactory's extensions, its validation, and the registry of Minifactory's own
//! types. Writing, scrubbing and reading are the `minifactory-events` crate's.

pub mod registry;
pub mod time;
pub mod ulid;

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use registry::{REGISTRY, RegisteredType, registered};
pub use ulid::{Ulid, UlidError};

/// The only CloudEvents version written and read.
pub const SPEC_VERSION: &str = "1.0";

/// Every `source` Minifactory itself produces starts with this; an event from such a
/// source must have a registered type, while another producer's type stays its own.
pub const MINIFACTORY_SCHEME: &str = "minifactory://";

/// Who produced an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Actor {
    Human,
    Agent,
    Ci,
    Cli,
}

impl Actor {
    pub const fn as_str(self) -> &'static str {
        match self {
            Actor::Human => "human",
            Actor::Agent => "agent",
            Actor::Ci => "ci",
            Actor::Cli => "cli",
        }
    }
}

impl fmt::Display for Actor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One event, as one JSON object on one line. `D` is the payload: the model has no JSON
/// type of its own, and the payload stays as its producer wrote it.
///
/// The four required attributes default to empty when absent, so that a line missing one
/// still parses and [`Envelope::validate`] can name it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Envelope<D> {
    #[serde(default)]
    pub specversion: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub source: String,
    #[serde(default, rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub time: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recordedtime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub datacontenttype: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dataschema: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dataref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<Actor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cliversion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrversion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default)]
    pub scrubbed: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<D>,
}

/// Why an envelope is refused.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EnvelopeIssue {
    #[error("the event has no `{attribute}`")]
    Missing { attribute: &'static str },
    #[error("`specversion` is {found:?}, only {SPEC_VERSION:?} is read")]
    SpecVersion { found: String },
    #[error("`id` {found:?} is not a ULID: {cause}")]
    Id { found: String, cause: UlidError },
    #[error("`{attribute}` {found:?} is not an RFC 3339 time")]
    Time {
        attribute: &'static str,
        found: String,
    },
    #[error("`type` {found:?} is not registered, and the source {source_name:?} is Minifactory's")]
    Unregistered { found: String, source_name: String },
}

impl<D> Envelope<D> {
    /// A valid envelope with the four required attributes and nothing else.
    pub fn new(id: Ulid, source: &str, kind: &str, time: &str) -> Self {
        Self {
            specversion: SPEC_VERSION.to_owned(),
            id: id.to_string(),
            source: source.to_owned(),
            kind: kind.to_owned(),
            time: time.to_owned(),
            recordedtime: None,
            subject: None,
            datacontenttype: None,
            dataschema: None,
            dataref: None,
            project: None,
            mission: None,
            session: None,
            role: None,
            actor: None,
            cliversion: None,
            instrversion: None,
            model: None,
            scrubbed: 0,
            data: None,
        }
    }

    /// Checks the required attributes, the times and, for an event from a Minifactory
    /// source, that its type is registered.
    pub fn validate(&self) -> Result<(), EnvelopeIssue> {
        for (attribute, value) in [
            ("specversion", &self.specversion),
            ("id", &self.id),
            ("source", &self.source),
            ("type", &self.kind),
            ("time", &self.time),
        ] {
            if value.trim().is_empty() {
                return Err(EnvelopeIssue::Missing { attribute });
            }
        }
        if self.specversion != SPEC_VERSION {
            return Err(EnvelopeIssue::SpecVersion {
                found: self.specversion.clone(),
            });
        }
        Ulid::parse(&self.id).map_err(|cause| EnvelopeIssue::Id {
            found: self.id.clone(),
            cause,
        })?;
        check_time("time", &self.time)?;
        if let Some(recorded) = &self.recordedtime {
            check_time("recordedtime", recorded)?;
        }
        if self.source.starts_with(MINIFACTORY_SCHEME) && registered(&self.kind).is_none() {
            return Err(EnvelopeIssue::Unregistered {
                found: self.kind.clone(),
                source_name: self.source.clone(),
            });
        }
        Ok(())
    }
}

fn check_time(attribute: &'static str, value: &str) -> Result<(), EnvelopeIssue> {
    time::parse_rfc3339(value)
        .map(|_| ())
        .ok_or_else(|| EnvelopeIssue::Time {
            attribute,
            found: value.to_owned(),
        })
}

#[cfg(test)]
mod tests;
