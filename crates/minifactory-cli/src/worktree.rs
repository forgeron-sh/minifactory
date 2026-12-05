//! `minifactory worktree`: a mission's branch and worktree, with its drives restored there
//! (DEC-0022).

use std::path::Path;

use crate::state::Store;
use anyhow::Result;
use minifactory_model::{Drive, DriveId, EntityKind, Mission, MissionId, MissionSnapshot};
use minifactory_store::StoreError;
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
    let mission = shown::read::<MissionSnapshot>(&store, id)?.mission;
    let mut drives = drives_of(&mission);
    // The initiative's drive comes after the mission's own and declared ones, once.
    if let Some(initiative) = mission.initiative
        && let Some(drive) = store.initiative_drive(initiative).map_err(|err| {
            Failure::store(
                format!("cannot find the drive of {initiative} for {id}"),
                &err,
            )
        })?
        && !drives.contains(&drive)
    {
        drives.push(drive);
    }
    // The drives of the mission's sessions come after the initiative's, once each
    // (DEC-0052).
    for drive in store.session_drives(id).map_err(|err| {
        Failure::store(
            format!("cannot find the drives of the sessions of {id}"),
            &err,
        )
    })? {
        if !drives.contains(&drive) {
            drives.push(drive);
        }
    }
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
    let state = if added.created { "created" } else { "exists" };
    let mut lines = vec![format!("worktree {id} {state} {}", added.path.display())];
    let mut human = vec![
        crate::ui::ok(&format!("{id} worktree {state}")),
        crate::ui::note(&added.path.display().to_string()),
    ];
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
        // Without its marker it cannot be compared with anything: with an entry, it is the
        // human's own.
        let marker = drive::marker(&inside, drive_id)?.exists();
        if folder.exists() && (marker || has_entry(&folder)?) {
            lines.push(format!("drive {drive_id} kept {}", folder.display()));
            human.push(crate::ui::note(&format!(
                "{drive_id} kept in {}",
                folder.display()
            )));
            if !marker {
                warnings.push(format!(
                    "{drive_id} is kept as it is: its folder {} holds files and has no restore marker; minifactory drive restore {drive_id} in {} replaces it with the last save, after the files are saved or removed",
                    folder.display(),
                    added.path.display()
                ));
            }
            restored.push(json!({
                "id": drive_id.to_string(),
                "folder": folder.display().to_string(),
                "restored": false,
            }));
            continue;
        }
        let drive_what = format!("cannot restore {drive_id} in the worktree of {id}");
        drive::restore_folder(&inside, &drive, role, !drive.may_save(role), |err| {
            restore_failure(&drive_what, drive_id, &err)
        })?;
        lines.push(format!("drive {drive_id} restored {}", folder.display()));
        human.push(crate::ui::note(&format!(
            "{drive_id} restored in {}",
            folder.display()
        )));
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
    )
    .with_human(human);
    for warning in warnings {
        output.warn(warning);
    }
    Ok(output)
}

fn restore_failure(what: &str, id: DriveId, err: &StoreError) -> Failure {
    match drive::over_cap_fix(id, err) {
        Some(fix) => Failure::new(what, err, Some(fix)),
        None => Failure::store_or(what, err, format!("minifactory show {id}")),
    }
}

/// Whether the folder holds any entry at all. Something that is not a directory is an
/// entry itself, the human's own (DEC-0053).
fn has_entry(folder: &Path) -> Result<bool, Failure> {
    if !folder.is_dir() {
        return Ok(true);
    }
    let mut entries = std::fs::read_dir(folder)
        .map_err(|err| Failure::new(format!("cannot read {}", folder.display()), err, None))?;
    Ok(entries.next().is_some())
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
        let changes = drive::unsaved(inside, drive_id, &folder, since)
            .map_err(|err| Failure::store(what, &err))?;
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
    let (state, words) = if removal.removed {
        ("removed", "worktree removed")
    } else {
        ("none", "has no worktree")
    };
    let line = format!("worktree {id} {state} {}", removal.path.display());
    Ok(Output::new(
        vec![line],
        json!({
            "mission": id.to_string(),
            "path": removal.path.display().to_string(),
            "removed": removal.removed,
        }),
    )
    .with_human(vec![
        crate::ui::ok(&format!("{id} {words}")),
        crate::ui::note(&removal.path.display().to_string()),
    ]))
}
