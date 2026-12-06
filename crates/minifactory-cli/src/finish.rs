//! `minifactory finish`: ends a session (DEC-0117). It flushes the watcher, then refuses,
//! one reason per line, while something the role owes is not done; the rules are
//! `minifactory_model::finish`, shared with the runner.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use anyhow::Result;
use minifactory_model::{
    Branch, Ending, FinishFacts, MilestoneSnapshot, MissionId, Report, Role, Session, SessionEvent,
    check_finish,
};
use serde_json::json;

use crate::failure::Failure;
use crate::output::Output;
use crate::write::now;

/// How long the watcher gets to send what is waiting.
const PATIENCE: Duration = Duration::from_secs(15);

pub fn run(session: Option<&str>) -> Result<Output> {
    let what = "cannot finish the session";
    let id = crate::watch::session_of(session)?.ok_or_else(|| {
        Failure::new(
            what,
            "no session: pass --session SES-ID, or run it where the runner set MINIFACTORY_SESSION",
            None,
        )
    })?;
    let store = crate::init::open()?;
    let found = store
        .read::<Session>(id)
        .map_err(|err| Failure::store(what, &err))?
        .ok_or_else(|| Failure::new(what, format!("{id} does not exist"), None))?;
    let (head, record) = (found.head, found.snapshot);
    if record.end.is_some() {
        return Err(Failure::new(what, format!("{id} has already ended"), None).into());
    }
    // An agent ends its own session only; a human may end any.
    if let crate::actor::Actor::Agent(caller) = crate::actor::Actor::from_env()?
        && caller != record.role
    {
        return Err(Failure::new(
            what,
            format!("{id} is a {} session and this is a {caller}", record.role),
            None,
        )
        .refused()
        .into());
    }
    let root = crate::start::worktree_root(what)?;
    let folder = root.join(crate::start::FOLDER);
    let role = record.role;
    let (unsynced, conflicts) = crate::watch::left_after_flush(&store, &folder, id, role, PATIENCE)
        .map_err(|err| Failure::new(what, format!("the drives: {err}"), None))?;
    let facts = facts_of(&store, &root, role, record.mission, unsynced, conflicts)
        .map_err(|err| Failure::store(what, &err))?;
    let reasons = check_finish(&facts);
    if !reasons.is_empty() {
        for reason in &reasons {
            crate::output::say(&format!("{id}: {reason}"));
        }
        return Err(Failure::new(
            format!("cannot finish {id}"),
            format!("{} things are left, listed above", reasons.len()),
            Some("do them, then run `minifactory finish` again".to_owned()),
        )
        .refused()
        .into());
    }
    // The log stays with the runner, which keeps it: a path that is not there keeps none.
    store
        .end_session_with_log(
            id,
            head,
            SessionEvent::Ended {
                at: now(),
                how: Ending::Exited { code: 0 },
            },
            &folder.join("no-log"),
            role,
            role,
        )
        .map_err(|err| Failure::store(what, &err))?;
    // After the end is written: a failed end leaves the session loaded and alive.
    crate::start::unload_method(&root, role, what)?;
    Ok(Output::new(
        vec![format!("{id} finished")],
        json!({ "session": id.to_string(), "finished": true }),
    ))
}

/// What the rules of `check_finish` read for a session of `role`, whose worktree is `root`.
/// The runner calls it for a session that ended without `finish`, with what its own watcher
/// left.
pub(crate) fn facts_of(
    store: &crate::state::Store,
    root: &Path,
    role: Role,
    mission: Option<MissionId>,
    unsynced: Vec<String>,
    conflicts: Vec<String>,
) -> Result<FinishFacts, crate::state::StoreError> {
    let milestones = match mission {
        Some(mission) => store
            .client()
            .and_then(|client| Ok(client.read_all::<MilestoneSnapshot>()?))?
            .into_iter()
            .map(|entry| entry.snapshot)
            .filter(|snapshot| snapshot.milestone.mission == mission)
            .map(|snapshot| (snapshot.milestone.id, snapshot.state))
            .collect(),
        None => Vec::new(),
    };
    Ok(FinishFacts {
        role,
        unsynced,
        conflicts,
        milestones,
        branch: branch_of(root, role),
        report: report_of(root, role, mission),
    })
}

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The roles that push their work to a branch.
const fn pushes(role: Role) -> bool {
    match role {
        Role::Coder | Role::Fixer => true,
        Role::Author | Role::Reviewer | Role::Triage | Role::Human(_) | Role::Policy => false,
    }
}

/// Pushed means `origin` holds the branch at the commit the worktree is on.
fn branch_of(root: &Path, role: Role) -> Branch {
    if !pushes(role) {
        return Branch::NotRequired;
    }
    let name = git(root, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_default();
    let local = git(root, &["rev-parse", "HEAD"]);
    let remote = git(
        root,
        &["ls-remote", "origin", &format!("refs/heads/{name}")],
    )
    .and_then(|line| line.split_whitespace().next().map(str::to_owned));
    if local.is_some() && local == remote {
        Branch::Pushed
    } else {
        Branch::NotPushed { name }
    }
}

/// The coder's `report.md` in the mission's folder under `work/missions/`, where the
/// project keeps one. A project with no such folder asks for no report.
fn report_of(root: &Path, role: Role, mission: Option<MissionId>) -> Report {
    let (Role::Coder, Some(mission)) = (role, mission) else {
        return Report::NotRequired;
    };
    let missions = root.join("work/missions");
    let prefix = format!("{mission}-");
    let Ok(entries) = std::fs::read_dir(&missions) else {
        return Report::NotRequired;
    };
    let Some(folder) = entries
        .flatten()
        .find(|entry| entry.file_name().to_string_lossy().starts_with(&prefix))
    else {
        return Report::NotRequired;
    };
    if folder.path().join("report.md").is_file() {
        Report::Present
    } else {
        Report::Missing {
            path: format!(
                "work/missions/{}/report.md",
                folder.file_name().to_string_lossy()
            ),
        }
    }
}
