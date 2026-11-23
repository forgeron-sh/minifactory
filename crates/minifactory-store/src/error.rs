use minifactory_model::{BoardError, SnapshotIssue};
use thiserror::Error;

/// Why the store could not read or write. Messages are one line.
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("{context}: {source}")]
    Git {
        context: &'static str,
        #[source]
        source: gix::Error,
    },
    /// What a ref holds is not what the store writes.
    #[error("{reference}: {reason}")]
    Corrupt { reference: String, reason: String },
    /// A snapshot read from a ref is not one the fold of its events could produce.
    #[error("{reference}: {issue}")]
    Invalid {
        reference: String,
        issue: SnapshotIssue,
    },
    #[error("{reference} does not exist")]
    Missing { reference: String },
    #[error(transparent)]
    Board(#[from] BoardError),
}

impl StoreError {
    pub(crate) fn git(context: &'static str) -> impl FnOnce(gix::Error) -> Self {
        move |source| StoreError::Git { context, source }
    }

    pub(crate) fn corrupt(reference: &str, reason: impl Into<String>) -> Self {
        StoreError::Corrupt {
            reference: reference.to_owned(),
            reason: reason.into(),
        }
    }
}
