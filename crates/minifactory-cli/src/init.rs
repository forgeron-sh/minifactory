//! `minifactory init`: records the authority remote, and says where the CLI writes.

use std::io::Write;
use std::path::Path;

use anyhow::Result;
use minifactory_store::{Store, StoreError};
use serde_json::json;

use crate::failure::Failure;
use crate::output::Output;

/// The remote taken as the authority when none is named, if it exists.
const DEFAULT_AUTHORITY: &str = "origin";

/// The example rules of DEC-0050, written commented out: the values are each repository's to
/// set, and written active they would act in every repository `init` touches.
const EXAMPLE_RULES: &str = r##"## Rules of this repository (DEC-0050): `minifactory rules check` lists what each would do,
## and they run after a note, a question or a review verdict. They only propose work.
## These are examples to set for this repository: take the "# " off a rule to use it.

# [[rule]]
# name = "small-debts-on-one-file"
# types = ["debt"]
# status = ["open"]
# effort = ["XS", "S"]
# group = "file"
# at_least = 5
#
# [rule.propose]
# title = "Harden a file where small debts gather"
# lane = "light"
# difficulty = "low"
# model = "sonnet"

# [[rule]]
# name = "critical-defect-or-risk"
# types = ["defect", "risk"]
# status = ["open"]
# severity = ["critical"]
# at_least = 1
#
# [rule.alert]
# title = "A critical defect or risk is open"
# level = "critical"

# [[rule]]
# name = "question-left-open"
# types = ["question"]
# status = ["open"]
# blocking = false
# missions_since = 10
# at_least = 1
#
# [rule.inbox]
# title = "A question has waited ten missions"
"##;

/// What `init` did with the rules file.
#[derive(Clone, Copy)]
enum Rules {
    Written,
    Kept,
}

impl Rules {
    const fn as_str(self) -> &'static str {
        match self {
            Rules::Written => "written",
            Rules::Kept => "kept",
        }
    }
}

/// Writes the example rules to `root` unless a file is there, whatever it holds.
fn write_rules(root: &Path) -> Result<Rules, Failure> {
    let path = root.join(crate::rules::FILE);
    let what = format!("cannot write {}", crate::rules::FILE);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|err| Failure::new(&what, err, None))?;
    }
    // `create_new` leaves a file another process wrote between the check and the write.
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(mut file) => {
            file.write_all(EXAMPLE_RULES.as_bytes())
                .map_err(|err| Failure::new(&what, err, None))?;
            Ok(Rules::Written)
        }
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => Ok(Rules::Kept),
        Err(err) => Err(Failure::new(&what, err, None)),
    }
}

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
    // Rules are read from the worktree a command runs in, so a mission's worktree has them
    // only when git tracks the file.
    let rules = match store.workdir() {
        Some(root) => Some(write_rules(root)?),
        None => None,
    };
    if let Some(rules) = rules {
        let file = crate::rules::FILE;
        lines.push(format!("rules {} {file}", rules.as_str()));
        human.push(crate::ui::ok(&format!("rules {}  {file}", rules.as_str())));
        let tracked = store.is_tracked(file).map_err(|err| {
            Failure::store(format!("cannot tell whether {file} is tracked"), &err)
        })?;
        if !tracked {
            let note = format!(
                "rules are read from {file} in each worktree, which this exclusion hides: to share them, git add -f {file}"
            );
            human.push(crate::ui::note(&note));
            lines.push(format!("note {note}"));
        }
    }
    Ok(Output::new(
        lines,
        json!({
            "dir": dir,
            "refs": minifactory_store::layout::ROOT,
            "authority": chosen,
            "excluded": format!("/{}/", minifactory_store::layout::LOCAL_DIR),
            "checks_tracked": checks_tracked,
            "rules": rules.map(Rules::as_str),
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
