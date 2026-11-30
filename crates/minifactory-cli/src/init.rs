//! `minifactory init`: records the authority remote, and says where the CLI writes.

use anyhow::Result;
use minifactory_store::{Store, StoreError};
use serde_json::json;

use crate::failure::Failure;
use crate::output::Output;

/// The remote taken as the authority when none is named, if it exists.
const DEFAULT_AUTHORITY: &str = "origin";

/// Opens the repository that holds the current directory.
pub fn open() -> Result<Store> {
    let dir = std::env::current_dir()
        .map_err(|err| Failure::new("cannot read the current directory", err, None))?;
    Store::discover(&dir)
        .map_err(|err| Failure::store("cannot open the git repository", &err).into())
}

pub fn run(authority: Option<&str>) -> Result<Output> {
    let store = open()?;
    let remotes = store.remotes();
    let chosen = match authority {
        Some(name) => Some(name.to_owned()),
        None => remotes
            .iter()
            .find(|name| *name == DEFAULT_AUTHORITY)
            .cloned(),
    };
    if let Some(name) = &chosen {
        store
            .set_authority(name)
            .map_err(|err| refused(name, &err))?;
    }
    // The drives' folders are materialized in the working tree, never in its history.
    store
        .exclude_local_dir()
        .map_err(|err| Failure::store("cannot exclude .minifactory/ from the code", &err))?;
    let dir = store.common_dir().display().to_string();
    let authority_word = chosen.clone().unwrap_or_else(|| "none".to_owned());
    let line = format!("init {authority_word} {dir}");
    let mut human = vec![
        crate::ui::ok(&format!("initialised  refs/minifactory/ in {dir}")),
        crate::ui::note(&match &chosen {
            Some(name) => format!("synced with remote {name}"),
            None => "no authority: sync does nothing until minifactory init --authority <remote>"
                .to_owned(),
        }),
    ];
    // `merge` reads the checks file from the merged result, and the exclusion above hides
    // the folder it lives in: git tracks it only when it is added by force.
    let checks = format!("{}/checks.toml", minifactory_store::layout::LOCAL_DIR);
    let checks_tracked = if store.workdir().is_some() {
        Some(store.is_tracked(&checks).map_err(|err| {
            Failure::store(format!("cannot tell whether {checks} is tracked"), &err)
        })?)
    } else {
        None
    };
    let mut lines = vec![line];
    if checks_tracked == Some(false) {
        let note = format!(
            "merge reads {checks}, which this exclusion hides: once it exists, git add -f {checks}"
        );
        human.push(crate::ui::note(&note));
        lines.push(format!("note {note}"));
    }
    Ok(Output::new(
        lines,
        json!({
            "dir": dir,
            "refs": minifactory_store::layout::ROOT,
            "authority": chosen,
            "excluded": format!("/{}/", minifactory_store::layout::LOCAL_DIR),
            "checks_tracked": checks_tracked,
        }),
    )
    .with_human(human))
}

/// Why a name cannot be the authority, saying that a URL or a path is not a remote name.
fn refused(name: &str, err: &StoreError) -> anyhow::Error {
    let failure = match err {
        StoreError::NotARemote { remotes, .. } => Failure::new(
            format!("cannot record {name:?} as the authority"),
            format!(
                "it is not a configured remote name, and a URL or a path is not one either, since \
                 the store names its tracking refs after the remote (remotes here: {})",
                if remotes.is_empty() {
                    "none".to_owned()
                } else {
                    remotes.join(", ")
                }
            ),
            Some(
                "git remote add <name> <url>, then minifactory init --authority <name>".to_owned(),
            ),
        ),
        StoreError::Git { .. }
        | StoreError::Corrupt { .. }
        | StoreError::Invalid { .. }
        | StoreError::Missing { .. }
        | StoreError::Board(_)
        | StoreError::Refused(_)
        | StoreError::Conflict { .. }
        | StoreError::Exhausted(_)
        | StoreError::Transport { .. }
        | StoreError::Rejected { .. }
        | StoreError::WorktreeHeld { .. }
        | StoreError::WorktreeDirty { .. }
        | StoreError::MergeDetached
        | StoreError::MergeOntoMissionBranch { .. }
        | StoreError::MissionBranchMissing { .. }
        | StoreError::MergeConflict { .. }
        | StoreError::BaseDirty { .. }
        | StoreError::BaseMoved { .. }
        | StoreError::NeedsGroup { .. }
        | StoreError::CounterLowered { .. }
        | StoreError::NotAllocated { .. }
        | StoreError::Locked { .. }
        | StoreError::NoRepository { .. }
        | StoreError::WrongRecord { .. }
        | StoreError::Unhashable { .. }
        | StoreError::UnreadableItem { .. }
        | StoreError::DriveRefused { .. }
        | StoreError::DriveContent { .. }
        | StoreError::DriveMoved { .. }
        | StoreError::DriveFolder { .. }
        | StoreError::NoSuchSave { .. }
        | StoreError::DriveCleaned { .. }
        | StoreError::NotCleanable(_)
        | StoreError::CleanNotPushed { .. } => {
            Failure::store(format!("cannot record {name:?} as the authority"), err)
        }
    };
    failure.into()
}
