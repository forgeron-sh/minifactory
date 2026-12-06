//! Opening the databases: WAL with `synchronous = FULL` on every connection, since an
//! accepted write is a promise to the client and must survive a power loss (DEC-0108),
//! and numbered migrations tracked with `PRAGMA user_version`.

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};

use crate::error::ServerError;

/// A project's migrations, in order; the n-th brings the schema to version n.
pub(crate) const PROJECT: &[&str] = &[
    include_str!("../migrations/project/0001-events-and-snapshots.sql"),
    include_str!("../migrations/project/0002-mutations.sql"),
    include_str!("../migrations/project/0003-save-message.sql"),
    include_str!("../migrations/project/0004-settings.sql"),
    include_str!("../migrations/project/0005-import.sql"),
    include_str!("../migrations/project/0006-tickets-by-type.sql"),
    include_str!("../migrations/project/0007-initiative-names.sql"),
    include_str!("../migrations/project/0008-jobs.sql"),
    include_str!("../migrations/project/0009-pools.sql"),
    include_str!("../migrations/project/0010-released-jobs.sql"),
    include_str!("../migrations/project/0011-drive-files.sql"),
    include_str!("../migrations/project/0012-job-pool.sql"),
    include_str!("../migrations/project/0013-triage-jobs.sql"),
];

/// The server's own migrations.
pub(crate) const SERVER: &[&str] = &[
    include_str!("../migrations/server/0001-projects-and-tokens.sql"),
    include_str!("../migrations/server/0002-job-tokens.sql"),
];

/// How long a connection waits for another process's lock: the binary's commands write
/// `server.sqlite` while `serve` runs.
const BUSY: Duration = Duration::from_secs(5);

fn settings(connection: &Connection, path: &Path) -> Result<(), ServerError> {
    connection
        .busy_timeout(BUSY)
        .and_then(|()| connection.pragma_update(None, "journal_mode", "WAL"))
        .and_then(|()| connection.pragma_update(None, "synchronous", "FULL"))
        .and_then(|()| connection.pragma_update(None, "foreign_keys", "ON"))
        .map_err(ServerError::sqlite(path))
}

/// The one write connection of a database, created and migrated if new. A database at
/// another schema version is refused (DEC-0109).
pub(crate) fn open_writer(path: &Path, migrations: &[&str]) -> Result<Connection, ServerError> {
    let connection = Connection::open(path).map_err(ServerError::sqlite(path))?;
    settings(&connection, path)?;
    migrate(&connection, path, migrations)?;
    Ok(connection)
}

/// A read-only connection: it can never write, whatever a caller runs on it.
pub(crate) fn open_reader(path: &Path) -> Result<Connection, ServerError> {
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(ServerError::sqlite(path))?;
    connection
        .busy_timeout(BUSY)
        .and_then(|()| connection.pragma_update(None, "query_only", "ON"))
        .map_err(ServerError::sqlite(path))?;
    Ok(connection)
}

fn migrate(connection: &Connection, path: &Path, migrations: &[&str]) -> Result<(), ServerError> {
    let expected = i64::try_from(migrations.len()).unwrap_or(i64::MAX);
    let found: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(ServerError::sqlite(path))?;
    if found == expected {
        return Ok(());
    }
    if found != 0 {
        return Err(ServerError::Schema {
            path: path.to_owned(),
            found,
            expected,
        });
    }
    let mut script = String::from("BEGIN IMMEDIATE;\n");
    for migration in migrations {
        script.push_str(migration);
        script.push('\n');
    }
    script.push_str(&format!("PRAGMA user_version = {expected};\nCOMMIT;\n"));
    connection
        .execute_batch(&script)
        .map_err(ServerError::sqlite(path))
}
