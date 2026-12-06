use std::path::PathBuf;

use minifactory_model::event::EnvelopeIssue;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EventsError {
    #[error("cannot {action} {}: {cause}", path.display())]
    Io {
        action: &'static str,
        path: PathBuf,
        cause: std::io::Error,
    },
    #[error("the event is refused: {0}")]
    Invalid(#[from] EnvelopeIssue),
    #[error("cannot write an event as JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("the query failed: {0}")]
    Query(String),
    #[error("the query ran past its limit of {0:?} and was stopped")]
    Timeout(std::time::Duration),
    #[error("{}: {cause}", path.display())]
    Config { path: PathBuf, cause: String },
    #[error("no view `{name}` in {}", dir.display())]
    UnknownView { name: String, dir: PathBuf },
    #[error("the input of source `{source_name}` cannot be read: {cause}")]
    Input { source_name: String, cause: String },
    #[error("the duckdb binary is not on PATH: {}", crate::engine::INSTALL)]
    NoDuckDb,
    #[error("no random bytes: {0}")]
    Random(String),
}

impl EventsError {
    pub(crate) fn io(
        action: &'static str,
        path: &std::path::Path,
    ) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.to_path_buf();
        move |cause| Self::Io {
            action,
            path,
            cause,
        }
    }
}
