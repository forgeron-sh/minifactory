//! `agents`: `AGENTS.md`, the digest of the accepted decisions kept in the working tree.

use std::io::ErrorKind;
use std::num::NonZeroU32;
use std::path::Path;

use crate::state::Store;
use anyhow::Result;
use minifactory_model::rule::Steward;
use minifactory_model::stored::Stored;
use minifactory_model::{
    AgentDecl, AgentKind, AgentRole, Agents, Decision, DecisionStatus, Initiative, Question, Role,
    Session, SessionState, Settings, Timestamp,
};
use serde_json::{Value, json};

use crate::failure::Failure;
use crate::output::Output;
use crate::read::{self, Listed};
use crate::write::now;

/// `agents`: `file`, `list`, or one agent by name (DEC-0092).
pub fn run(check: bool, words: &[String]) -> Result<Output> {
    let Some((first, rest)) = words.split_first() else {
        // The former `minifactory agents`, which wrote the file, and its `--check`.
        return Err(Failure::new(
            "agents needs a word",
            "writing AGENTS.md moved to agents file",
            Some(
                if check {
                    "minifactory agents file --check"
                } else {
                    "minifactory agents file"
                }
                .to_owned(),
            ),
        )
        .into());
    };
    if first == "file" {
        if let Some(extra) = rest.first() {
            return Err(Failure::new(
                format!("unexpected {extra}"),
                "agents file takes nothing more",
                Some("minifactory agents file".to_owned()),
            )
            .into());
        }
        return file(check);
    }
    if check {
        return Err(Failure::new(
            "--check goes with the file alone",
            format!("agents {first} takes no --check"),
            Some("minifactory agents file --check".to_owned()),
        )
        .into());
    }
    let agents =
        Agents::declared().map_err(|err| Failure::new("cannot load the agents", err, None))?;
    if first == "list" {
        if let Some(extra) = rest.first() {
            return Err(unexpected(extra));
        }
        return list(&agents);
    }
    let Some(agent) = agents.get(first) else {
        return Err(Failure::new(
            format!("no agent named {first}"),
            "it is not declared",
            Some(format!("one of {}", names(&agents))),
        )
        .into());
    };
    match rest {
        [flag] if flag == "--help" || flag == "-h" => Ok(help(agent)),
        [] => Ok(help(agent)),
        [verb] if verb == "run" && agent.name == "bench" => Err(Failure::new(
            "cannot run agents bench",
            "it runs the next stage of one bench",
            Some("minifactory agents bench run <BEN-ID>".to_owned()),
        )
        .usage_error()
        .into()),
        [verb, id] if verb == "run" && agent.name == "bench" => crate::bench::run_agent(id),
        [verb] if verb == "run" => run_agent(agent),
        [verb] if verb == "instructions" => instructions_of(agent),
        [verb] if verb == "status" => status(agent),
        [verb] if verb == "history" => history(agent),
        [verb, ..] => Err(Failure::new(
            format!("cannot run agents {first} {verb}"),
            "the verbs of an agent are run, instructions, status and history",
            Some(format!("minifactory agents {first} --help")),
        )
        .into()),
    }
}

/// `agents <name> run` (DEC-0092, DEC-0110): a mission agent is launched by `run <MIS-ID>`,
/// an agent with no skill has nothing to start, and a factory agent is a job on the project
/// root, which only a runner executes. The server has no queue to take that job yet, so the
/// request is refused and nothing is written, here or on a worktree or a branch.
fn run_agent(agent: &AgentDecl) -> Result<Output> {
    let name = &agent.name;
    let what = format!("cannot run agents {name}");
    let failure = match agent.kind {
        AgentKind::Mission => Failure::new(
            what,
            "a mission agent works on a mission's branch and is launched with its mission",
            Some("minifactory run <MIS-ID>".to_owned()),
        ),
        AgentKind::Factory if !agent.has_skill => Failure::new(
            what,
            format!("{name} has no skill yet"),
            Some("minifactory agents list".to_owned()),
        ),
        AgentKind::Factory => Failure::new(
            what,
            "queue not available yet: the server takes no job for a factory agent",
            Some(format!("minifactory agents {name} --help")),
        ),
    };
    Err(failure.into())
}

/// `agents <name> instructions`: what `instructions <ROLE>` prints. An agent with no skill
/// has no method to print.
fn instructions_of(agent: &AgentDecl) -> Result<Output> {
    let name = &agent.name;
    let role = match name.parse::<AgentRole>() {
        Ok(role) => session_role(role),
        Err(_) => None,
    };
    match role {
        Some(role) if agent.has_skill => crate::instructions::run(role),
        Some(_) | None => Err(Failure::new(
            format!("cannot print the instructions of {name}"),
            format!("{name} has no skill yet"),
            Some("minifactory agents list".to_owned()),
        )
        .into()),
    }
}

/// The sessions an agent has had, newest first. An agent with no skill has had none.
fn sessions_of(store: &Store, agent: &AgentDecl) -> Result<Vec<Session>, Failure> {
    let Some(role) = agent.name.parse().ok().and_then(session_role) else {
        return Ok(Vec::new());
    };
    let mut sessions: Vec<Session> = store
        .read_all::<Session>()
        .map_err(|err| Failure::store("cannot read the sessions", &err))?
        .into_iter()
        .map(|entry| entry.snapshot)
        .filter(|session| session.role == role)
        .collect();
    sessions.sort_by_key(|session| std::cmp::Reverse(session.id));
    Ok(sessions)
}

/// What starts an agent next. The steward counts the missions done since its last session
/// ended against the Settings interval; the others name their trigger.
fn next_of(store: &Store, agent: &AgentDecl) -> Result<(String, Value), Failure> {
    if agent.name != "steward" {
        return Ok((
            agent.trigger.replace(' ', "-"),
            json!({ "trigger": agent.trigger }),
        ));
    }
    let settings = store
        .settings()
        .map_err(|err| Failure::store("cannot read the settings", &err))?;
    let every = NonZeroU32::new(settings.flow.steward_every).unwrap_or(NonZeroU32::MIN);
    let due = crate::rules::steward_due_now(store, Steward { every })?;
    let left = every.get().saturating_sub(due.done);
    Ok(if left == 0 {
        ("due-now".to_owned(), json!({ "due": true }))
    } else {
        (
            format!("in-{left}-missions"),
            json!({ "in_missions": left }),
        )
    })
}

/// `agents <name> status`: whether it runs now, when it ran last, and what starts it next.
fn status(agent: &AgentDecl) -> Result<Output> {
    let store = crate::init::open()?;
    let sessions = sessions_of(&store, agent)?;
    let at = now();
    let running = sessions
        .iter()
        .filter(|session| session.state(at) == SessionState::Running)
        .map(|session| session.id)
        .min();
    let last = sessions.iter().map(|session| session.started_at).max();
    let shown = last.map_or_else(|| "never".to_owned(), crate::time::utc);
    let (next, next_json) = next_of(&store, agent)?;
    let name = &agent.name;
    let state = running.map_or_else(|| "idle".to_owned(), |id| format!("running {id}"));
    let line = format!("status {name} {state} last {shown} next {next}");
    let human = format!(
        "{name}: {}, last run {shown}, starts {}",
        running.map_or_else(|| "idle".to_owned(), |id| format!("running as {id}")),
        next.replace('-', " ")
    );
    Ok(Output::new(
        vec![line],
        json!({
            "agent": name,
            "running": running.map(|id| id.to_string()),
            "last_run": last.map(crate::time::utc),
            "next": next_json,
        }),
    )
    .with_human(vec![human]))
}

/// The records a factory agent writes: initiatives and questions, found by the actor of
/// each write. A session owns the records written while it ran; a record written while
/// two ran belongs to the one that started last.
fn written_by(store: &Store, role: Role) -> Result<Vec<(String, Timestamp)>, Failure> {
    let mut written = records_by::<Initiative>(store, role)?;
    written.extend(records_by::<Question>(store, role)?);
    Ok(written)
}

fn records_by<S: Stored>(store: &Store, role: Role) -> Result<Vec<(String, Timestamp)>, Failure> {
    let mut found = Vec::new();
    let ids = store
        .list::<S::Id>()
        .map_err(|err| Failure::store("cannot list the records", &err))?
        .ids;
    for id in ids {
        let log = store
            .log::<S>(id)
            .map_err(|err| Failure::store(format!("cannot read the history of {id}"), &err))?;
        if let Some(first) = log.iter().find(|logged| logged.actor == Some(role)) {
            found.push((id.to_string(), first.at));
        }
    }
    Ok(found)
}

/// `agents <name> history`: its sessions, newest first, and for a factory agent the
/// records each wrote.
fn history(agent: &AgentDecl) -> Result<Output> {
    let store = crate::init::open()?;
    let sessions = sessions_of(&store, agent)?;
    let name = &agent.name;
    if sessions.is_empty() {
        return Ok(Output::new(
            vec![format!("history {name} none")],
            json!({ "agent": name, "sessions": [] }),
        )
        .with_human(vec![format!("{name} has no session yet")]));
    }
    let at = now();
    let role = agent.name.parse().ok().and_then(session_role);
    let written = match role {
        Some(role) if agent.kind == AgentKind::Factory => Some(written_by(&store, role)?),
        Some(_) | None => None,
    };
    let owner = |when: Timestamp| {
        sessions
            .iter()
            .filter(|session| {
                session.started_at <= when && session.end.is_none_or(|end| when <= end.at())
            })
            .max_by_key(|session| session.started_at)
            .map(|session| session.id)
    };
    let mut lines = Vec::new();
    let mut human = Vec::new();
    let mut rows = Vec::new();
    for session in &sessions {
        let mission = session
            .mission
            .map_or_else(|| "project".to_owned(), |mission| mission.to_string());
        let wrote: Option<Vec<String>> = written.as_ref().map(|written| {
            written
                .iter()
                .filter(|(_, when)| owner(*when) == Some(session.id))
                .map(|(id, _)| id.clone())
                .collect()
        });
        let started = crate::time::utc(session.started_at);
        let state = session.state(at);
        let mut line = format!("session {} {state} {mission} {started}", session.id);
        let mut text = format!("{} {state} on {mission}, started {started}", session.id);
        if let Some(wrote) = &wrote {
            let list = if wrote.is_empty() {
                "none".to_owned()
            } else {
                wrote.join(" ")
            };
            line.push_str(&format!(" wrote {list}"));
            text.push_str(&format!(", wrote {}", list.replace(' ', ", ")));
        }
        lines.push(line);
        human.push(text);
        rows.push(json!({
            "id": session.id.to_string(),
            "state": state.as_str(),
            "mission": session.mission.map(|mission| mission.to_string()),
            "started_at": started,
            "ended_at": session.end.map(|end| crate::time::utc(end.at())),
            "wrote": wrote,
        }));
    }
    Ok(Output::new(lines, json!({ "agent": name, "sessions": rows })).with_human(human))
}

fn unexpected(word: &str) -> anyhow::Error {
    Failure::new(
        format!("unexpected {word}"),
        "agents list takes nothing more",
        Some("minifactory agents list".to_owned()),
    )
    .into()
}

fn names(agents: &Agents) -> String {
    let all: Vec<&str> = agents.all().iter().map(|a| a.name.as_str()).collect();
    all.join(", ")
}

/// The session role an agent's runs are recorded under; the agents that have no skill yet
/// have never run.
fn session_role(role: AgentRole) -> Option<Role> {
    match role {
        AgentRole::Author => Some(Role::Author),
        AgentRole::Coder => Some(Role::Coder),
        AgentRole::Reviewer => Some(Role::Reviewer),
        AgentRole::Fixer => Some(Role::Fixer),
        AgentRole::Steward => Some(Role::Steward),
        AgentRole::Product | AgentRole::Bench | AgentRole::Inspection => None,
    }
}

fn last_run(agent: &AgentDecl, sessions: &[Session]) -> Option<Timestamp> {
    let role = session_role(agent.name.parse().ok()?)?;
    sessions
        .iter()
        .filter(|session| session.role == role)
        .map(|session| session.started_at)
        .max()
}

/// The model Settings gives an agent, or `default` for the machine's own choice.
fn model_of(settings: &Settings, agent: &AgentDecl) -> String {
    agent
        .name
        .parse::<AgentRole>()
        .ok()
        .and_then(|role| settings.agent(role).model)
        .map_or_else(|| "default".to_owned(), |model| model.to_string())
}

fn list(agents: &Agents) -> Result<Output> {
    let store = crate::init::open()?;
    let settings = store
        .settings()
        .map_err(|err| Failure::store("cannot read the settings", &err))?;
    let sessions: Vec<Session> = store
        .read_all::<Session>()
        .map_err(|err| Failure::store("cannot read the sessions", &err))?
        .into_iter()
        .map(|entry| entry.snapshot)
        .collect();
    let mut lines = Vec::new();
    let mut rows = Vec::new();
    for agent in agents.all() {
        let model = model_of(&settings, agent);
        let last = last_run(agent, &sessions);
        let shown = last.map_or_else(|| "never".to_owned(), crate::time::utc);
        lines.push(format!(
            "agent {} {} {} {model} {shown}",
            agent.name,
            agent.kind,
            agent.trigger.replace(' ', "-")
        ));
        rows.push(json!({
            "name": agent.name,
            "kind": agent.kind.as_str(),
            "trigger": agent.trigger,
            "model": model,
            "last_run": last.map(crate::time::utc),
        }));
    }
    let width = agents.all().iter().map(|a| a.name.len()).max().unwrap_or(0);
    let human = agents
        .all()
        .iter()
        .zip(&rows)
        .map(|(agent, row)| {
            format!(
                "{:<width$}  {:<7}  {}  {}  last run {}",
                agent.name,
                agent.kind,
                agent.trigger,
                row["model"].as_str().unwrap_or_default(),
                row["last_run"].as_str().unwrap_or("never"),
            )
        })
        .collect();
    Ok(Output::new(lines, json!({ "agents": rows })).with_human(human))
}

/// What one agent is for, when it runs, what it reads and writes, and its verbs.
fn help(agent: &AgentDecl) -> Output {
    let name = &agent.name;
    let run = match agent.kind {
        AgentKind::Mission => {
            "run            refused: a mission agent is launched by minifactory run <MIS-ID>"
                .to_owned()
        }
        AgentKind::Factory if agent.has_skill => {
            "run            ask for a job on the project root, run by a runner".to_owned()
        }
        AgentKind::Factory => "run            says it has no skill yet".to_owned(),
    };
    let text = vec![
        format!("{name}: {}", agent.purpose),
        format!("kind    {}", agent.kind),
        format!("starts  {}", agent.trigger),
        format!("reads   {}", agent.reads),
        format!("writes  {}", agent.writes),
        "verbs".to_owned(),
        format!("  {run}"),
        "  instructions   print its method".to_owned(),
        "  status         what it is doing now".to_owned(),
        "  history        its past sessions".to_owned(),
    ];
    Output::new(
        text.clone(),
        json!({
            "name": name,
            "kind": agent.kind.as_str(),
            "purpose": agent.purpose,
            "trigger": agent.trigger,
            "reads": agent.reads,
            "writes": agent.writes,
            "has_skill": agent.has_skill,
            "verbs": ["run", "instructions", "status", "history"],
        }),
    )
    .with_human(text)
}

/// The file, at the root of the working tree.
const FILE: &str = "AGENTS.md";

/// The first line of the file, so a hand edit is known to be lost at the next run.
const HEADER: &str =
    "<!-- Generated by minifactory agents from the accepted decisions. Do not edit. -->";

/// The text of `AGENTS.md` for these decisions: the accepted ones only, in identifier
/// order, whatever the order given, so the same decisions always give the same bytes.
pub fn digest(decisions: &[Decision]) -> String {
    let mut accepted: Vec<&Decision> = decisions
        .iter()
        .filter(|decision| is_accepted(decision.status))
        .collect();
    accepted.sort_by_key(|decision| decision.id);
    let mut text = format!("{HEADER}\n\n# Accepted decisions\n");
    if accepted.is_empty() {
        text.push_str("No decision is accepted yet.\n");
    }
    for decision in accepted {
        text.push_str(&format!("## {}: {}\n\n", decision.id, decision.title));
        if !decision.body.is_empty() {
            text.push_str(&decision.body);
            // Without it, the blank line below would end the body's last line instead.
            if !decision.body.ends_with('\n') {
                text.push('\n');
            }
            text.push('\n');
        }
    }
    // The blank line after the last section, and any a body ends with, would make the
    // file end with more than one line break.
    let kept = text.trim_end_matches('\n').len();
    text.truncate(kept);
    text.push('\n');
    text
}

/// Whether the file holds exactly `text`; a missing file does not.
fn is_current(path: &Path, text: &str) -> Result<bool, Failure> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(bytes == text.as_bytes()),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
        Err(err) => Err(Failure::new(
            format!("cannot read {}", path.display()),
            err,
            None,
        )),
    }
}

/// Writes `AGENTS.md` in the main working tree from the accepted decisions, as `run` does,
/// and says what to do with it. A failure is the caller's to report, never to fail on.
pub fn write_main(store: &Store) -> Result<Option<String>, Failure> {
    let what = format!("cannot write {FILE}");
    let root = store
        .main_root()
        .map_err(|err| Failure::store(&what, &err))?;
    let Listed {
        snapshots: decisions,
        ..
    } = read::listed::<Decision>(store)?;
    let text = digest(&decisions);
    let path = root.join(FILE);
    std::fs::write(&path, &text)
        .map_err(|err| Failure::new(format!("cannot write {}", path.display()), err, None))?;
    uncommitted_note(store, &text)
}

/// The line that says `AGENTS.md` is to be committed, when HEAD does not hold `text`: a
/// mission worktree starts from the base, so it sees the file only once the base holds it.
fn uncommitted_note(store: &Store, text: &str) -> Result<Option<String>, Failure> {
    let same = store
        .committed_text(FILE)
        .map_err(|err| Failure::store(format!("cannot read {FILE} in HEAD"), &err))?
        .is_some_and(|committed| committed == text);
    Ok((!same).then(|| {
        format!(
            "{FILE} is not committed: mission worktrees start from the base and see it once it is; git add {FILE}, then git commit"
        )
    }))
}

fn file(check: bool) -> Result<Output> {
    let store = crate::init::open()?;
    let Some(root) = store.workdir() else {
        return Err(Failure::new(
            format!("cannot write {FILE}"),
            "the repository has no working tree",
            Some("run minifactory agents file in a clone with a working tree".to_owned()),
        )
        .into());
    };
    let path = root.join(FILE);
    // Reported as `list` reports them, never a failure.
    let Listed {
        snapshots: decisions,
        strays,
    } = read::listed::<Decision>(&store)?;
    let text = digest(&decisions);
    let count = decisions
        .iter()
        .filter(|decision| is_accepted(decision.status))
        .count();
    let shown_path = path.display().to_string();
    let mut lines = Vec::new();
    let mut human = Vec::new();
    let mut failure = None;
    let mut committed = None;
    let current = if check {
        let current = is_current(&path, &text)?;
        if current {
            lines.push(format!("agents {shown_path} current {count}"));
            human.push(crate::ui::ok(&format!(
                "{shown_path} is current  {count} accepted decisions"
            )));
        } else {
            failure = Some(Failure::new(
                format!("{shown_path} is not current"),
                "it is missing or differs from the accepted decisions",
                Some("minifactory agents file".to_owned()),
            ));
        }
        Some(current)
    } else {
        std::fs::write(&path, &text)
            .map_err(|err| Failure::new(format!("cannot write {shown_path}"), err, None))?;
        lines.push(format!("agents {shown_path} wrote {count}"));
        human.push(crate::ui::ok(&format!(
            "{shown_path} written  {count} accepted decisions"
        )));
        let note = uncommitted_note(&store, &text)?;
        committed = Some(note.is_none());
        if let Some(note) = note {
            lines.push(format!("note {note}"));
            human.push(crate::ui::note(&note));
        }
        None
    };
    for (reference, reason) in &strays {
        lines.push(format!("stray {reference} {reason}"));
        human.push(crate::ui::warn(&format!("stray {reference}  {reason}")));
    }
    let mut output = Output::new(
        lines,
        json!({
            "path": shown_path,
            "decisions": count,
            "written": !check,
            "strays": strays
                .iter()
                .map(|(reference, reason)| json!({ "reference": reference, "reason": reason }))
                .collect::<Vec<_>>(),
        }),
    )
    .with_human(human);
    if let Some(current) = current {
        output.insert("current", json!(current));
    }
    if let Some(committed) = committed {
        output.insert("committed", json!(committed));
    }
    Ok(match failure {
        Some(failure) => output.failed(failure),
        None => output,
    })
}

const fn is_accepted(status: DecisionStatus) -> bool {
    match status {
        DecisionStatus::Accepted => true,
        DecisionStatus::Proposed
        | DecisionStatus::Draft
        | DecisionStatus::Rejected
        | DecisionStatus::Superseded => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minifactory_model::DecisionId;

    fn run_failure(name: &str) -> String {
        let words = [name.to_owned(), "run".to_owned()];
        match run(false, &words) {
            Ok(_) => String::new(),
            Err(err) => format!("{err:#}"),
        }
    }

    #[test]
    fn a_mission_agent_run_names_the_mission_command() {
        for name in ["author", "coder", "reviewer", "fixer"] {
            assert!(
                run_failure(name).contains("minifactory run <MIS-ID>"),
                "{name}"
            );
        }
    }

    #[test]
    fn a_factory_agent_without_a_skill_says_so() {
        for name in ["inspection", "product"] {
            assert!(run_failure(name).contains("has no skill yet"), "{name}");
        }
    }

    #[test]
    fn the_bench_run_names_its_bench() {
        assert!(run_failure("bench").contains("minifactory agents bench run <BEN-ID>"));
    }

    #[test]
    fn the_steward_run_waits_for_the_queue() {
        assert!(run_failure("steward").contains("queue not available yet"));
    }

    const HEADER: &str =
        "<!-- Generated by minifactory agents from the accepted decisions. Do not edit. -->\n";

    fn decision(number: u32, title: &str, status: DecisionStatus, body: &str) -> Decision {
        let mut decision = Decision::new(DecisionId::new(number), title).with_body(body);
        decision.status = status;
        decision
    }

    #[test]
    fn only_the_accepted_decision_appears() {
        let decisions = [
            decision(
                1,
                "Proposed one",
                DecisionStatus::Proposed,
                "proposed body\n",
            ),
            decision(
                2,
                "Accepted one",
                DecisionStatus::Accepted,
                "accepted body\n",
            ),
            decision(
                3,
                "Rejected one",
                DecisionStatus::Rejected,
                "rejected body\n",
            ),
            decision(
                4,
                "Superseded one",
                DecisionStatus::Superseded,
                "superseded body\n",
            ),
        ];
        let text = digest(&decisions);
        assert_eq!(
            text,
            format!("{HEADER}\n# Accepted decisions\n## DEC-0002: Accepted one\n\naccepted body\n")
        );
        for absent in [
            "DEC-0001",
            "DEC-0003",
            "DEC-0004",
            "Proposed one",
            "Rejected one",
            "Superseded one",
            "proposed body",
            "rejected body",
            "superseded body",
        ] {
            assert!(!text.contains(absent), "{absent} in:\n{text}");
        }
    }

    #[test]
    fn the_exact_text_of_two_sections() {
        let decisions = [
            decision(1, "First", DecisionStatus::Accepted, "## Context\n\nOne.\n"),
            decision(2, "Second", DecisionStatus::Accepted, "Two, no line break"),
        ];
        assert_eq!(
            digest(&decisions),
            format!(
                "{HEADER}\n# Accepted decisions\n\
                 ## DEC-0001: First\n\n## Context\n\nOne.\n\n\
                 ## DEC-0002: Second\n\nTwo, no line break\n"
            )
        );
    }

    #[test]
    fn accepted_decisions_come_out_in_identifier_order() {
        let decisions = [
            decision(12, "Twelfth", DecisionStatus::Accepted, "twelve\n"),
            decision(3, "Third", DecisionStatus::Accepted, "three\n"),
            decision(7, "Seventh", DecisionStatus::Proposed, "seven\n"),
        ];
        assert_eq!(
            digest(&decisions),
            format!(
                "{HEADER}\n# Accepted decisions\n\
                 ## DEC-0003: Third\n\nthree\n\n\
                 ## DEC-0012: Twelfth\n\ntwelve\n"
            )
        );
    }

    #[test]
    fn an_empty_body_gives_a_heading_and_a_blank_line() {
        let decisions = [
            decision(1, "Empty", DecisionStatus::Accepted, ""),
            decision(2, "Full", DecisionStatus::Accepted, "full\n"),
        ];
        assert_eq!(
            digest(&decisions),
            format!(
                "{HEADER}\n# Accepted decisions\n\
                 ## DEC-0001: Empty\n\n\
                 ## DEC-0002: Full\n\nfull\n"
            )
        );
        // Alone, its heading is the last line.
        assert_eq!(
            digest(&decisions[..1]),
            format!("{HEADER}\n# Accepted decisions\n## DEC-0001: Empty\n")
        );
    }

    #[test]
    fn no_accepted_decision_says_so() {
        let expected = format!("{HEADER}\n# Accepted decisions\nNo decision is accepted yet.\n");
        assert_eq!(digest(&[]), expected);
        let others = [
            decision(1, "Proposed one", DecisionStatus::Proposed, "body\n"),
            decision(2, "Rejected one", DecisionStatus::Rejected, "body\n"),
            decision(3, "Superseded one", DecisionStatus::Superseded, "body\n"),
        ];
        assert_eq!(digest(&others), expected);
    }

    #[test]
    fn the_text_ends_with_exactly_one_line_break() {
        for body in ["last", "last\n", "last\n\n", "last\n\n\n", ""] {
            let text = digest(&[decision(1, "One", DecisionStatus::Accepted, body)]);
            assert!(text.ends_with('\n'), "{body:?}: {text:?}");
            assert!(!text.ends_with("\n\n"), "{body:?}: {text:?}");
        }
        let text = digest(&[]);
        assert!(text.ends_with('\n') && !text.ends_with("\n\n"), "{text:?}");
    }

    #[test]
    fn the_same_decisions_give_the_same_bytes() {
        let decisions = [
            decision(2, "Second", DecisionStatus::Accepted, "two\n"),
            decision(1, "First", DecisionStatus::Accepted, "one\n"),
            decision(3, "Third", DecisionStatus::Proposed, "three\n"),
        ];
        let first = digest(&decisions);
        assert!(!first.is_empty());
        assert_eq!(first.as_bytes(), digest(&decisions).as_bytes());
        // A copy of the same decisions, as a second read of the store gives.
        assert_eq!(first.as_bytes(), digest(&decisions.clone()).as_bytes());
    }
}
