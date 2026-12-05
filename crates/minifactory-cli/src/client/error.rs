//! Why a request to the server failed, on one line.

use minifactory_protocol::Refusal;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ClientError {
    /// Nothing answered at the address, or the answer was cut.
    #[error("cannot reach {url}: {cause}")]
    Unreachable { url: String, cause: String },
    /// Something answered, and it is not a Minifactory server.
    #[error("{url} is not a Minifactory server: {cause}")]
    NotAServer { url: String, cause: String },
    /// The server refused the request; nothing was written.
    #[error(transparent)]
    Refused(#[from] Refusal),
    /// An answer or a request this client cannot make sense of.
    #[error("{0}")]
    Bad(String),
}

impl ClientError {
    pub(crate) fn bad(message: impl Into<String>) -> Self {
        ClientError::Bad(message.into())
    }

    pub(crate) fn not_found(message: impl Into<String>) -> Self {
        ClientError::Refused(Refusal::not_found(message))
    }

    /// Whether the server answered that the entity or the log asked for does not exist.
    /// A project that does not exist is not that: it is an error to report.
    pub fn is_not_found(&self) -> bool {
        matches!(
            self,
            ClientError::Refused(Refusal::NotFound { message }) if !message.starts_with("project ")
        )
    }
}
