//! The one refusal every route answers with.

use minifactory_model::EntityId;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Why the server refused a request. Nothing was written. Messages are one line.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
#[serde(tag = "refusal", rename_all = "snake_case")]
pub enum Refusal {
    /// The model refuses the write, with its message.
    #[error("{message}")]
    Model { message: String },
    /// The entity moved since the client read it.
    #[error("{id} moved: read at sequence {expected}, now at {current}")]
    Moved {
        id: EntityId,
        expected: u64,
        current: u64,
    },
    /// No token, or one the server does not know or has revoked.
    #[error("{message}")]
    Unauthorized { message: String },
    /// A token that may not do this.
    #[error("{message}")]
    Forbidden { message: String },
    #[error("{message}")]
    NotFound { message: String },
    /// A request the server cannot read.
    #[error("{message}")]
    BadRequest { message: String },
    #[error("the client speaks protocol {client}, this server speaks {server}")]
    Version { client: String, server: u32 },
    /// The server failed; the cause is in its log.
    #[error("{message}")]
    Internal { message: String },
}

impl Refusal {
    pub fn model(message: impl Into<String>) -> Self {
        Refusal::Model {
            message: message.into(),
        }
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Refusal::Unauthorized {
            message: message.into(),
        }
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Refusal::Forbidden {
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Refusal::NotFound {
            message: message.into(),
        }
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Refusal::BadRequest {
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Refusal::Internal {
            message: message.into(),
        }
    }
}
