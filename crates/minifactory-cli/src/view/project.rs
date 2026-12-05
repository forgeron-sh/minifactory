//! How the project is set up, as data: what the warning line under the project row is
//! made of (DEC-0098). Every fact is read by
//! the code the commands use (`init`, `sync`, `run --dry-run`, `rules check`), so the page
//! and the commands cannot disagree. Pure of the screen, so it is tested without one.

use std::path::Path;

use crate::state::Store;
use minifactory_model::Role;

use crate::failure::Failure;

/// How an item stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Set up, or nothing to do.
    Done,
    /// Not there yet: the item says which command sets it up.
    Missing,
    /// There, and a command refuses it, or it could not be read.
    Refused,
    /// A fact with no state to judge.
    Plain,
}

/// One line of a section: what, its value, and the command that changes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub label: String,
    pub value: String,
    pub state: State,
    /// The command that changes it, shown as `→ <command>`.
    pub next: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub title: &'static str,
    pub items: Vec<Item>,
}

/// The four sections of the page, and what the warning line and the sidebar's count are
/// made of.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Project {
    pub sections: Vec<Section>,
    /// This clone is not a project of a server, or its server cannot be reached.
    pub no_server: bool,
    /// The roles `run` could not launch now.
    pub cannot_run: Vec<Role>,
}

impl Project {
    /// One per fault the warning line speaks of.
    pub fn count(&self) -> usize {
        usize::from(self.no_server) + self.cannot_run.len()
    }

    /// The warning line under the project selector, without its `! `: the
    /// first fault in the order server, roles, and how many more follow.
    pub fn warning(&self) -> Option<String> {
        let (first, size) = if self.no_server {
            ("no server".to_owned(), 1)
        } else {
            let roles = match self.cannot_run.as_slice() {
                [] => return None,
                [one] => format!("{one} cannot run"),
                many => format!("{} roles cannot run", many.len()),
            };
            (roles, self.cannot_run.len())
        };
        let more = self.count().saturating_sub(size);
        Some(if more == 0 {
            first
        } else {
            format!("{first} +{more}")
        })
    }
}

impl Item {
    fn new(label: &str, value: impl Into<String>, state: State, next: Option<&str>) -> Self {
        Self {
            label: label.to_owned(),
            value: value.into(),
            state,
            next: next.map(str::to_owned),
        }
    }

    /// An item whose reading failed: the error stands for its value, and the rest of the
    /// page goes on.
    fn unread(label: &str, cause: impl std::fmt::Display) -> Self {
        Self::new(label, format!("cannot read: {cause}"), State::Refused, None)
    }

    /// An item a command refuses, with the reason it gives.
    fn refused(label: &str, why: &str, fix: Option<&str>) -> Self {
        Self::new(label, format!("refused: {why}"), State::Refused, fix)
    }
}

/// The reason of a failure and its fix, without the words around them.
fn why_and_fix(failure: &Failure) -> (String, Option<String>) {
    let value = failure.json_value();
    let text = |key: &str| value.get(key).and_then(|v| v.as_str()).map(str::to_owned);
    (
        text("why").unwrap_or_else(|| failure.to_string()),
        text("fix"),
    )
}

const NO_WORKTREE: &str = "no worktree";
const INIT: &str = "minifactory init";
const ADD_CHECKS: &str = "git add -f .minifactory/checks.toml";

/// The project drive, `rules.toml`, the exclusion and `checks.toml`.
fn configuration(store: &Store) -> Section {
    let missing = |label: &str, next: &str| Item::new(label, "missing", State::Missing, Some(next));
    let no_worktree = |label: &str| Item::new(label, NO_WORKTREE, State::Plain, None);
    let drive = match store.project_drive() {
        Ok(Some(id)) => Item::new("Project drive", id.to_string(), State::Done, None),
        Ok(None) => missing("Project drive", INIT),
        Err(err) => Item::unread("Project drive", err),
    };
    let mut items = vec![drive];
    let Some(root) = store.workdir() else {
        items.extend(["rules.toml", "Exclusion", "checks.toml"].map(no_worktree));
        return Section {
            title: "Configuration",
            items,
        };
    };
    items.push(match crate::rules::read_set(root) {
        Ok(Some(set)) => {
            let n = set.rules().len();
            let value = match n {
                0 => "present, no rule".to_owned(),
                1 => "present, 1 rule".to_owned(),
                n => format!("present, {n} rules"),
            };
            Item::new("rules.toml", value, State::Done, None)
        }
        Ok(None) => missing("rules.toml", INIT),
        Err(failure) => {
            let (why, fix) = why_and_fix(&failure);
            Item::refused("rules.toml", &why, fix.as_deref())
        }
    });
    items.push(match store.excludes_local_dir() {
        Ok(true) => Item::new(
            "Exclusion",
            format!("/{}/ excluded", minifactory_store::layout::LOCAL_DIR),
            State::Done,
            None,
        ),
        Ok(false) => missing("Exclusion", INIT),
        Err(err) => Item::unread("Exclusion", err),
    });
    items.push(checks(store, root));
    Section {
        title: "Configuration",
        items,
    }
}

/// `checks.toml`, read by the parser `merge` uses, and whether git tracks it.
fn checks(store: &Store, root: &Path) -> Item {
    let label = "checks.toml";
    let text = match std::fs::read_to_string(root.join(crate::checks::FILE)) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Item::new(
                label,
                "missing",
                State::Missing,
                Some("create it, then git add -f .minifactory/checks.toml"),
            );
        }
        Err(err) => return Item::unread(label, err),
    };
    if let Err(failure) = crate::checks::parse(&text, crate::checks::FILE) {
        let (why, fix) = why_and_fix(&failure);
        return Item::refused(label, &why, fix.as_deref());
    }
    // The parser keeps the names to itself; the file it accepted is read again for them.
    let names: Vec<String> = text
        .parse::<toml::Table>()
        .ok()
        .and_then(|table| match table.get("check") {
            Some(toml::Value::Array(entries)) => Some(
                entries
                    .iter()
                    .filter_map(|entry| entry.get("name")?.as_str().map(str::to_owned))
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default();
    let value = match names.len() {
        0 => "no check".to_owned(),
        1 => format!("1 check: {}", names.join(", ")),
        n => format!("{n} checks: {}", names.join(", ")),
    };
    match store.is_tracked(crate::checks::FILE) {
        Ok(true) => Item::new(label, value, State::Done, None),
        Ok(false) => Item::new(label, value, State::Missing, Some(ADD_CHECKS)),
        Err(err) => Item::unread(label, err),
    }
}

/// The server of the project, and whether it answers. Also whether there is a problem.
fn server(store: &Store) -> (Section, bool) {
    let item = match store.client() {
        Err(_) => Item::new(
            "Server",
            "none",
            State::Missing,
            Some("minifactory project add <url>"),
        ),
        Ok(client) => match client.sync_id() {
            Ok(_) => Item::new("Server", client.url().to_owned(), State::Done, None),
            Err(err) => Item::unread("Server", crate::state::StoreError::from(err)),
        },
    };
    let failed = !matches!(item.state, State::Done);
    (
        Section {
            title: "Server",
            items: vec![item],
        },
        failed,
    )
}

/// `agent.toml` and whether `run` could launch each role now.
fn agent(store: &Store, file: Result<&Path, &str>) -> (Section, Vec<Role>) {
    let readiness = crate::run::agent_readiness(store, file);
    let place = match &readiness.file {
        Ok(path) => Item::new("agent.toml", path.display().to_string(), State::Plain, None),
        Err(why) => Item::new(
            "agent.toml",
            format!("cannot place agent.toml: {why}"),
            State::Refused,
            None,
        ),
    };
    let mut items = vec![place];
    let mut cannot_run = Vec::new();
    for (role, launch) in readiness.roles {
        let label = role.to_string();
        match launch {
            Ok(()) => items.push(Item::new(&label, "can run", State::Done, None)),
            Err(cannot) => {
                cannot_run.push(role);
                items.push(Item::new(
                    &label,
                    format!("cannot run: {}", cannot.why),
                    State::Missing,
                    cannot.fix.as_deref(),
                ));
            }
        }
    }
    (
        Section {
            title: "Agent",
            items,
        },
        cannot_run,
    )
}

/// Each rule of `rules.toml` and what `rules check` would do of it now, and the steward's
/// schedule.
fn rules(store: &Store) -> Section {
    let none = |label: &str, value: &str| Item::new(label, value, State::Plain, None);
    let no_schedule = || none("Steward", "no [steward] schedule");
    let mut items = Vec::new();
    let set = match store.workdir() {
        Some(root) => crate::rules::read_set(root),
        None => Ok(None),
    };
    // A missing or refused file has no rules: the Configuration section says which.
    let Ok(Some(set)) = set else {
        items.push(none("Rules", "no rules"));
        items.push(no_schedule());
        return Section {
            title: "Rules",
            items,
        };
    };
    match crate::rules::judged(store, &set) {
        Err(failure) => {
            items.push(Item::unread("Rules", why_and_fix(&failure).0));
            items.push(no_schedule());
        }
        Ok(judged) => {
            if judged.rules.is_empty() {
                items.push(none("Rules", "no rules"));
            }
            for (name, says) in judged.rules {
                let value = if says.is_empty() {
                    "nothing now".to_owned()
                } else {
                    says.join("; ")
                };
                items.push(none(&name, &value));
            }
            items.push(match judged.steward {
                None => no_schedule(),
                Some((steward, due)) => {
                    let when = match due.running {
                        Some(session) => format!("running {session}"),
                        None if due.launch => "due now".to_owned(),
                        None => format!(
                            "due after {} more done",
                            steward.every.get().saturating_sub(due.done)
                        ),
                    };
                    none(
                        "Steward",
                        &format!("every {} missions done · {when}", steward.every),
                    )
                }
            });
        }
    }
    Section {
        title: "Rules",
        items,
    }
}

/// Reads the page for `store`. `agent` is the place of `agent.toml`, resolved once by the
/// caller from the environment. An item that cannot be read says so and the others go on.
pub fn read(store: &Store, agent_file: Result<&Path, &str>) -> Project {
    let (server, no_server) = server(store);
    let (agent, cannot_run) = agent(store, agent_file);
    Project {
        sections: vec![configuration(store), server, agent, rules(store)],
        no_server,
        cannot_run,
    }
}
