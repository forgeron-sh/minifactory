//! `minifactory init`: sets a repository up for Minifactory: it records the authority
//! remote, excludes `/.minifactory/` from the code, writes `.minifactory/rules.toml` when
//! it is missing and creates the project drive. It says where the CLI writes.

use std::io::Write;
use std::path::Path;

use anyhow::Result;
use minifactory_model::{Drive, DriveId, Layout, Role, Scope};
use minifactory_store::{Fetched, Record, Store, StoreError};
use serde_json::{Value, json};

use crate::actor::Actor;
use crate::failure::Failure;
use crate::output::Output;

/// The remote taken as the authority when none is named, if it exists.
const DEFAULT_AUTHORITY: &str = "origin";

/// The example rules of DEC-0050, written commented out: the values are each repository's to
/// set, and written active they would act in every repository `init` touches.
const EXAMPLE_RULES: &str = r##"## Rules of this repository (DEC-0050): `minifactory rules check` lists what each would do,
## and they run after a note, a question or a review verdict. They only propose work.
## These are examples to set for this repository: take the "# " off a rule to use it.

## A steward (DEC-0051): `minifactory orchestrate` launches one session of it every `every` done missions.
# [steward]
# every = 20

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

/// What `init` did about the project drive (DEC-0052).
struct ProjectDrive {
    /// The drive created or kept, and whether it reached the authority.
    placed: Option<Placed>,
    /// The lines that follow the `init` line, in the plain form.
    plain: Vec<String>,
    /// The same, in the human form.
    human: Vec<String>,
    /// Why the drive was not created, or not sent.
    error: Option<String>,
    /// What the fetch moved and flagged: `init` reports the flags as `sync` does, since its
    /// fetch forwards the refs a later `sync` would have reported.
    fetched: Fetched,
}

struct Placed {
    id: DriveId,
    created: bool,
    /// `None` without an authority, or when the drive was already there.
    sent: Option<bool>,
}

impl ProjectDrive {
    fn note(&mut self, text: &str) {
        self.plain.push(format!("note {text}"));
        self.human.push(crate::ui::note(text));
    }

    /// The lines of what the fetch flagged, after the drive's own.
    fn report_flags(&mut self) {
        for line in crate::sync::flag_lines(&self.fetched) {
            self.human.push(crate::sync::human_line(&line));
            self.plain.push(line);
        }
    }

    fn json(&self) -> Value {
        match &self.placed {
            Some(placed) => json!({
                "id": placed.id.to_string(),
                "state": if placed.created { "created" } else { "kept" },
                "sent": placed.sent,
            }),
            None => Value::Null,
        }
    }
}

/// A cause on one line, whatever its source printed.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Creates the project drive unless the repository, or its authority, already has one.
/// With an authority it first fetches, so a clone that comes after another finds that
/// one's drive, and then sends what it created. Nothing here fails the command: the
/// rest of `init` is done, and a later `init` creates the drive.
fn project_drive(store: &Store, authority: Option<String>, role: Role) -> ProjectDrive {
    let mut outcome = ProjectDrive {
        placed: None,
        plain: Vec::new(),
        human: Vec::new(),
        error: None,
        fetched: Fetched::default(),
    };
    if let Some(remote) = &authority {
        match store.fetch(remote) {
            Ok(fetched) => outcome.fetched = fetched,
            Err(err) => {
                let cause = format!("cannot fetch from {remote}: {}", flat(&err.to_string()));
                outcome.note(&format!("project drive not created: {cause}"));
                outcome.error = Some(cause);
                return outcome;
            }
        }
    }
    let drive = match keep_or_create(store, role) {
        Ok(found) => found,
        Err(cause) => {
            outcome.note(&format!("project drive not created: {cause}"));
            outcome.error = Some(cause);
            outcome.report_flags();
            return outcome;
        }
    };
    let mut placed = Placed {
        id: drive.drive.id,
        created: drive.created,
        sent: None,
    };
    let id = placed.id;
    if drive.created {
        let writers = drive
            .drive
            .writers
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",");
        // The line `drive create` prints for a drive it created.
        outcome.plain.push(format!(
            "drive {id} created {} {} {} {writers} everyone {}",
            drive.drive.scope, drive.drive.lifetime, drive.drive.layout, drive.drive.name
        ));
        outcome
            .human
            .push(crate::ui::ok(&format!("project drive {id} created")));
    } else {
        outcome.plain.push(format!(
            "drive {id} kept {} {}",
            drive.drive.scope, drive.drive.name
        ));
        outcome
            .human
            .push(crate::ui::note(&format!("project drive {id} kept")));
    }
    if let (true, Some(remote)) = (drive.created, &authority) {
        match store.push_drive(remote, id) {
            Ok(()) => placed.sent = Some(true),
            Err(err) => {
                placed.sent = Some(false);
                let cause = flat(&err.to_string());
                outcome.note(&format!(
                    "{id} not sent to {remote}: {cause}; minifactory sync sends it"
                ));
                outcome.error = Some(cause);
            }
        }
    }
    outcome.placed = Some(placed);
    outcome.report_flags();
    outcome
}

/// The project drive found, or created, under one store writer, so two `init` at once
/// create one.
struct Found {
    drive: Drive,
    created: bool,
}

fn keep_or_create(store: &Store, role: Role) -> Result<Found, String> {
    let writer = crate::write::writer(store).map_err(|failure| flat(&failure.to_string()))?;
    let cause = |err: StoreError| flat(&err.to_string());
    if let Some(id) = writer.store().project_drive().map_err(cause)? {
        let entry = writer
            .store()
            .read::<Drive>(id)
            .map_err(cause)?
            .ok_or_else(|| format!("{id} does not exist"))?;
        return Ok(Found {
            drive: entry.snapshot,
            created: false,
        });
    }
    let id = writer.allocate::<DriveId>(role).map_err(cause)?;
    let mut drive = Drive::new(id, "project", Scope::Project, Layout::Free);
    drive.writers = Scope::Project.default_writers();
    writer
        .append::<Drive>(id, None, &Record::Created(drive.clone()), role)
        .map_err(cause)?;
    Ok(Found {
        drive,
        created: true,
    })
}

/// Opens the repository that holds the current directory.
pub fn open() -> Result<Store> {
    let dir = std::env::current_dir()
        .map_err(|err| Failure::new("cannot read the current directory", err, None))?;
    Store::discover(&dir)
        .map_err(|err| Failure::store("cannot open the git repository", &err).into())
}

/// Opens the repository that holds the current directory when it is a configured project
/// (DEC-0052: its store holds the project drive), else the refusal of `no_project`. Only
/// the view asks for it: every other command opens any repository.
pub fn open_project() -> Result<Store> {
    let dir = std::env::current_dir()
        .map_err(|err| Failure::new("cannot read the current directory", err, None))?;
    let store = match Store::discover(&dir) {
        Ok(store) => store,
        // Any other error is a repository that cannot be read, not a missing one.
        Err(StoreError::NoRepository { .. }) => {
            return Err(no_project(NoProject::NoRepository, projects_listed()).into());
        }
        Err(err) => return Err(Failure::store("cannot open the git repository", &err).into()),
    };
    match store.project_drive() {
        Ok(Some(_)) => Ok(store),
        Ok(None) => Err(no_project(NoProject::NoProjectDrive, projects_listed()).into()),
        Err(err) => Err(Failure::store("cannot read the project drive", &err).into()),
    }
}

/// Whether `projects.toml` lists a project. A file that is missing, unreadable or invalid
/// says nothing here: the refusal is about this repository.
fn projects_listed() -> bool {
    crate::overview::projects::path()
        .and_then(|file| crate::overview::projects::load(&file))
        .is_ok_and(|projects| !projects.is_empty())
}

/// Why there is no project to open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoProject {
    NoRepository,
    NoProjectDrive,
}

/// The refusal of a command that needs a configured project. `listed` is whether
/// `projects.toml` lists at least one project, which `view --all` opens.
pub fn no_project(why: NoProject, listed: bool) -> Failure {
    let failure = match why {
        NoProject::NoRepository => Failure::new(
            "no project here",
            "not a git repository",
            Some("cd into a project, or git init then minifactory init".to_owned()),
        ),
        NoProject::NoProjectDrive => Failure::new(
            "no project configured here",
            "this repository has no project drive",
            Some("minifactory init".to_owned()),
        ),
    };
    if listed {
        failure.with_also("minifactory view --all")
    } else {
        failure
    }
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
    // After the rest of the work, whose lines it precedes: the drive lines come right after
    // the `init` line, and in the human form after the two lines that say what `init` did.
    // The store was opened before the authority was recorded, so it reads the one named
    // here, or else the one recorded before.
    let authority = chosen.clone().or_else(|| store.authority());
    let drive = project_drive(&store, authority, crate::drive::role_of(Actor::from_env()?));
    lines.splice(1..1, drive.plain.iter().cloned());
    human.splice(2..2, drive.human.iter().cloned());
    let flags = crate::sync::flags_json(&drive.fetched);
    Ok(Output::new(
        lines,
        json!({
            "dir": dir,
            "refs": minifactory_store::layout::ROOT,
            "authority": chosen,
            "excluded": format!("/{}/", minifactory_store::layout::LOCAL_DIR),
            "checks_tracked": checks_tracked,
            "rules": rules.map(Rules::as_str),
            "drive": drive.json(),
            "drive_error": drive.error,
            "tampered": flags[0].1,
            "boards": flags[1].1,
            "contents": flags[2].1,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_repository_and_no_project_listed() {
        let failure = no_project(NoProject::NoRepository, false);
        assert_eq!(
            failure.plain(),
            "minifactory: no project here: not a git repository; fix: cd into a project, or git init then minifactory init"
        );
        assert_eq!(failure.code(), 1);
    }

    #[test]
    fn no_repository_and_a_project_listed() {
        let failure = no_project(NoProject::NoRepository, true);
        assert_eq!(
            failure.plain(),
            "minifactory: no project here: not a git repository; fix: cd into a project, or git init then minifactory init; also: minifactory view --all"
        );
        assert_eq!(failure.code(), 1);
    }

    #[test]
    fn no_project_drive_and_no_project_listed() {
        let failure = no_project(NoProject::NoProjectDrive, false);
        assert_eq!(
            failure.plain(),
            "minifactory: no project configured here: this repository has no project drive; fix: minifactory init"
        );
        assert_eq!(failure.code(), 1);
    }

    #[test]
    fn no_project_drive_and_a_project_listed() {
        let failure = no_project(NoProject::NoProjectDrive, true);
        assert_eq!(
            failure.plain(),
            "minifactory: no project configured here: this repository has no project drive; fix: minifactory init; also: minifactory view --all"
        );
        assert_eq!(failure.code(), 1);
    }
}
