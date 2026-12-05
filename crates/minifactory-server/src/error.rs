//! Why the server could not open or keep its files. A refused request is a
//! `minifactory_protocol::Refusal`, not one of these.

use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("{}: {source}", .path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("{}: {source}", .path.display())]
    Sqlite {
        path: PathBuf,
        #[source]
        source: rusqlite::Error,
    },
    /// A database whose schema this server does not run: before release 1 a project is
    /// not migrated, it is exported and created again (DEC-0109).
    #[error(
        "{}: schema version {found}, this server runs {expected}; export the project and create it again",
        .path.display()
    )]
    Schema {
        path: PathBuf,
        found: i64,
        expected: i64,
    },
    /// DuckDB's error, as text: its type is not the server's to expose.
    #[error("{}: {message}", .path.display())]
    Warehouse { path: PathBuf, message: String },
    #[error("{0}")]
    Refused(String),
}

impl ServerError {
    pub(crate) fn io(path: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.into();
        move |source| ServerError::Io { path, source }
    }

    pub(crate) fn sqlite(path: impl Into<PathBuf>) -> impl FnOnce(rusqlite::Error) -> Self {
        let path = path.into();
        move |source| ServerError::Sqlite { path, source }
    }
}
