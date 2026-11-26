//! `minifactory worktree`: a mission's branch and worktree, with its drives restored there
//! (DEC-0022).

use std::path::Path;

use anyhow::Result;
use minifactory_model::{Drive, DriveId, EntityKind, Mission, MissionId, MissionSnapshot};
use minifactory_store::{Store, StoreError};
use serde_json::json;

use crate::actor::{Actor, require_human};
use crate::drive;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;

pub fn run(input: &str, remove: bool) -> Result<Output> {
    require_human(Actor::from_env()?, "worktree")?;
    let id: MissionId = shown::parse(input, EntityKind::Mission)?;
    let store = crate::init::open()?;
    let drives = drives_of(&shown::read::<MissionSnapshot>(&store, id)?.mission);
    if remove {
        removal(&store, id, &drives)
    } else {
        addition(&store, id, &drives)
    }
}

/// The mission's own drive first, then each declared one, once each.
fn drives_of(mission: &Mission) -> Vec<DriveId> {
    let mut seen: Vec<DriveId> = Vec::new();
    for id in mission.drive.iter().chain(&mission.drives) {
        if !seen.contains(id) {
            seen.push(*id);
        }
    }
    seen
}

/// The drive, or why it is skipped: it does not exist, cannot be read, or was cleaned.
fn usable(store: &Store, id: DriveId) -> Result<Drive, String> {
    match store.read::<Drive>(id) {
        Ok(Some(entry)) if entry.snapshot.cleaned.is_some() => Err(format!(
            "{id} is not restored in the worktree: it was cleaned, and its content is gone"
        )),
        Ok(Some(entry)) => Ok(entry.snapshot),
        Ok(None) => Err(format!(
            "{id} is not restored in the worktree: it does not exist"
        )),
        Err(err) => Err(format!(
            "{id} is not restored in the worktree: cannot read it: {err}"
        )),
    }
}

fn addition(store: &Store, id: MissionId, drives: &[DriveId]) -> Result<Output> {
    let what = format!("cannot create the worktree of {id}");
    let added = store
        .add_mission_worktree(id)
        .map_err(|err| Failure::store(&what, &err))?;
    // The drives are restored through a store opened in the worktree, so that its folders
    // and markers are the worktree's own.
    let inside = Store::discover(&added.path).map_err(|err| Failure::store(&what, &err))?;
    let role = drive::role_of(Actor::Human);
    let mut warnings = Vec::new();
    let mut lines = vec![format!(
        "{id} worktree {} at {}",
        if added.created { "created" } else { "exists" },
        added.path.display()
    )];
    let mut restored = Vec::new();
    for &drive_id in drives {
        let drive = match usable(&inside, drive_id) {
            Ok(drive) => drive,
            Err(warning) => {
                warnings.push(warning);
                continue;
            }
        };
        let folder = drive::folder(&inside, drive_id)?;
        // A folder that is there may hold files never saved, which a restore would drop.
        if folder.exists() {
            lines.push(format!("{drive_id} kept in {}", folder.display()));
            restored.push(json!({
                "id": drive_id.to_string(),
                "folder": folder.display().to_string(),
                "restored": false,
            }));
            continue;
        }
        let drive_what = format!("cannot restore {drive_id} in the worktree of {id}");
        let head = inside
            .restore_drive(drive_id, &folder, role, !drive.may_save(role))
            .map_err(|err| restore_failure(&drive_what, drive_id, &err))?;
        drive::record(&inside, drive_id, head)?;
        lines.push(format!("{drive_id} restored in {}", folder.display()));
        restored.push(json!({
            "id": drive_id.to_string(),
            "folder": folder.display().to_string(),
            "restored": true,
        }));
    }
    let mut output = Output::new(
        lines,
        json!({
            "mission": id.to_string(),
            "path": added.path.display().to_string(),
            "created": added.created,
            "drives": restored,
        }),
    );
    for warning in warnings {
        output.warn(warning);
    }
    Ok(output)
}

fn restore_failure(what: &str, id: DriveId, err: &StoreError) -> Failure {
    Failure::store_or(what, err, format!("minifactory show {id}"))
}

/// The files of the drives' folders in the worktree that were never saved, as a failure
/// that names the first drive and the fix.
fn unsaved_drive(
    inside: &Store,
    what: &str,
    path: &Path,
    drives: &[DriveId],
) -> Result<(), Failure> {
    for &drive_id in drives {
        if usable(inside, drive_id).is_err() {
            continue;
        }
        let folder = drive::folder(inside, drive_id)?;
        let since = drive::restored_at(inside, drive_id)?;
        let changes =
            drive::unsaved(inside, &folder, since).map_err(|err| Failure::store(what, &err))?;
        if !changes.is_empty() {
            return Err(Failure::new(
                what,
                format!(
                    "the folder of {drive_id} holds changes that were never saved: {}",
                    changes.join(", ")
                ),
                Some(format!(
                    "run minifactory drive save {drive_id} in {}",
                    path.display()
                )),
            ));
        }
    }
    Ok(())
}

fn removal(store: &Store, id: MissionId, drives: &[DriveId]) -> Result<Output> {
    let what = format!("cannot remove the worktree of {id}");
    let found = store
        .mission_worktree(id)
        .map_err(|err| Failure::store(&what, &err))?;
    if let Some(path) = &found {
        let inside = Store::discover(path).map_err(|err| Failure::store(&what, &err))?;
        unsaved_drive(&inside, &what, path, drives)?;
    }
    let removal = store
        .remove_mission_worktree(id)
        .map_err(|err| Failure::store(&what, &err))?;
    let line = if removal.removed {
        format!("{id} worktree removed at {}", removal.path.display())
    } else {
        format!("{id} has no worktree at {}", removal.path.display())
    };
    Ok(Output::new(
        vec![line],
        json!({
            "mission": id.to_string(),
            "path": removal.path.display().to_string(),
            "removed": removal.removed,
        }),
    ))
}
