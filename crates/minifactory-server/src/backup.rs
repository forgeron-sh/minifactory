//! The online backup of a data directory (DEC-0104). Restoring is copying the directory
//! back, so a backup is a data directory of its own, plus a manifest.
//!
//! Each database is copied with SQLite's backup API in a single step, which holds one
//! read transaction for the whole copy: the copy is one consistent state while the
//! writers go on. The `syncId` a project's manifest records is read from that copy, not
//! from the live database. Blobs are copied after the database: a save's files are
//! renamed into place before its transaction commits, so every save the copy lists is on
//! disk when its files are copied, and a log can only be longer than when the copy was
//! taken, which is harmless since a log takes no `syncId`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use rusqlite::Connection;
use rusqlite::backup::{Backup, StepResult};
use serde::{Deserialize, Serialize};

use crate::db;
use crate::error::ServerError;
use crate::server::CONFIG;

/// Written beside the copy, naming what it holds.
pub const MANIFEST: &str = "backup.json";

/// What a backup holds: the `syncId` each project's copy is consistent at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub projects: BTreeMap<String, u64>,
}

/// How many times a busy source is tried, 10 ms apart, before the backup gives up.
const RETRIES: u32 = 3000;

/// Copies one database into `to`, whole, from a connection of its own.
fn copy_database(from: &Path, to: &Path) -> Result<(), ServerError> {
    let source = db::open_reader(from)?;
    let mut target = Connection::open(to).map_err(ServerError::sqlite(to))?;
    let backup = Backup::new(&source, &mut target).map_err(ServerError::sqlite(from))?;
    // -1 copies every page in one step, so concurrent writes cannot restart the copy; a
    // step that finds the source busy is tried again.
    for _ in 0..RETRIES {
        match backup.step(-1).map_err(ServerError::sqlite(from))? {
            StepResult::Done => return Ok(()),
            StepResult::More | StepResult::Busy | StepResult::Locked => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            other => {
                return Err(ServerError::Refused(format!(
                    "{}: backup stopped at {other:?}",
                    from.display()
                )));
            }
        }
    }
    Err(ServerError::Refused(format!(
        "{} stayed locked: nothing was copied",
        from.display()
    )))
}

/// Entries of `blobs/drives/<DRV>/` are at this depth under `blobs/`.
const DRIVE_DEPTH: u32 = 2;

fn copy_tree(from: &Path, to: &Path, depth: u32) -> Result<(), ServerError> {
    fs::create_dir_all(to).map_err(ServerError::io(to))?;
    for entry in fs::read_dir(from).map_err(ServerError::io(from))? {
        let entry = entry.map_err(ServerError::io(from))?;
        let name = entry.file_name();
        // A save being written lives in `.partial-<n>` beside the saves of its drive and
        // is not a save yet; a file of a save may carry that name, and is kept.
        if depth == DRIVE_DEPTH && name.to_string_lossy().starts_with(".partial-") {
            continue;
        }
        let source = entry.path();
        let target = to.join(&name);
        let kind = entry.file_type().map_err(ServerError::io(&source))?;
        if kind.is_dir() {
            copy_tree(&source, &target, depth + 1)?;
        } else if kind.is_file() {
            fs::copy(&source, &target).map_err(ServerError::io(&source))?;
        }
    }
    Ok(())
}

fn copy_project(from: &Path, to: &Path) -> Result<u64, ServerError> {
    fs::create_dir_all(to).map_err(ServerError::io(to))?;
    let state = to.join("state.sqlite");
    copy_database(&from.join("state.sqlite"), &state)?;
    // Journal mode DELETE folds any WAL into the file, so the copy stands alone and
    // restoring it can never replay a stale `-wal` onto it; `serve` turns WAL back on.
    let copy = Connection::open(&state).map_err(ServerError::sqlite(&state))?;
    copy.pragma_update(None, "journal_mode", "DELETE")
        .map_err(ServerError::sqlite(&state))?;
    let sync_id: u64 = copy
        .query_row("SELECT last FROM sync WHERE one = 1", [], |row| row.get(0))
        .map_err(ServerError::sqlite(&state))?;
    drop(copy);
    let blobs = from.join("blobs");
    if blobs.is_dir() {
        copy_tree(&blobs, &to.join("blobs"), 0)?;
    }
    Ok(sync_id)
}

/// Copies every project of the data directory `data`, running or not, into the empty
/// directory `to`, and writes its manifest.
pub fn backup(data: &Path, to: &Path) -> Result<Manifest, ServerError> {
    if to.exists()
        && fs::read_dir(to)
            .map_err(ServerError::io(to))?
            .next()
            .is_some()
    {
        return Err(ServerError::Refused(format!(
            "{} is not empty: a backup writes nothing there",
            to.display()
        )));
    }
    copy_all(data, to).map_err(|err| {
        ServerError::Refused(format!(
            "{err}; {} may be half written, empty it before trying again",
            to.display()
        ))
    })
}

fn copy_all(data: &Path, to: &Path) -> Result<Manifest, ServerError> {
    fs::create_dir_all(to.join("projects")).map_err(ServerError::io(to))?;
    let database = to.join("server.sqlite");
    copy_database(&data.join("server.sqlite"), &database)?;
    // The projects are those the copy lists, so a project created during the backup is
    // either wholly in it or not at all.
    let slugs = {
        let copy = db::open_reader(&database)?;
        let mut statement = copy
            .prepare("SELECT slug FROM projects ORDER BY slug")
            .map_err(ServerError::sqlite(&database))?;
        statement
            .query_map([], |row| row.get::<_, String>(0))
            .and_then(|rows| rows.collect::<Result<Vec<_>, _>>())
            .map_err(ServerError::sqlite(&database))?
    };
    let mut manifest = Manifest {
        projects: BTreeMap::new(),
    };
    for slug in slugs {
        let sync_id = copy_project(
            &data.join("projects").join(&slug),
            &to.join("projects").join(&slug),
        )?;
        manifest.projects.insert(slug, sync_id);
    }
    let config = data.join(CONFIG);
    if config.is_file() {
        fs::copy(&config, to.join(CONFIG)).map_err(ServerError::io(&config))?;
    }
    let text = serde_json::to_string_pretty(&manifest)
        .map_err(|err| ServerError::Refused(format!("manifest: {err}")))?;
    let path = to.join(MANIFEST);
    fs::write(&path, text).map_err(ServerError::io(&path))?;
    Ok(manifest)
}
