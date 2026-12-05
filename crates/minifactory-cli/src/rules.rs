//! `minifactory rules` and the run of the rules of DEC-0050 after a note or a verdict.
//! A rule only proposes: what it writes is a draft mission, a raised alert or an open
//! question that blocks nothing, each of which waits on a human.

use std::path::Path;

use crate::state::{Store, Writer};
use anyhow::Result;
use minifactory_model::alert::Alert;
use minifactory_model::debt::Debt;
use minifactory_model::defect::Defect;
use minifactory_model::note::NoteAuthor;
use minifactory_model::plain_note::Note;
use minifactory_model::risk::Risk;
use minifactory_model::rule::{
    self, Action, Facts, MissionFacts, NoteFacts, Proposal, RuleSet, Steward, StewardDue,
};
use minifactory_model::trap::Trap;
use minifactory_model::{
    AlertId, MissionId, MissionSnapshot, MissionState, Question, QuestionId, Role, SessionId,
    Snapshot, Timestamp,
};
use minifactory_store::Record;
use serde_json::{Value, json};

use crate::actor::Actor;
use crate::drive::role_of;
use crate::failure::Failure;
use crate::mission;
use crate::output::Output;
use crate::plan::Plan;
use crate::question::{FromSession, session_of_env};
use crate::read::{self, Listed};
use crate::write::{now, retried};

/// Where the rules are declared, from the root of a worktree.
pub(crate) const FILE: &str = ".minifactory/rules.toml";

/// What a fix for a refused file points at.
const FORMAT: &str = "[[rule]] tables with name, types, status, at_least and one action table, [rule.propose], [rule.alert] or [rule.inbox]: see docs/getting-started.md";

/// The rules of the worktree at `root`, none when it has no file: a repository without
/// one has no rules (DEC-0050).
pub(crate) fn read_set(root: &Path) -> Result<Option<RuleSet>, Failure> {
    let path = root.join(FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => {
            return Err(Failure::new(
                format!("cannot read the rules in {FILE}"),
                format!("{}: {err}", path.display()),
                None,
            ));
        }
    };
    rule::parse(&text).map(Some).map_err(|err| {
        Failure::new(
            format!("cannot use the rules in {FILE}"),
            err,
            Some(FORMAT.to_owned()),
        )
    })
}

/// The notes of the seven types and the missions, as the rules count them.
fn facts(store: &Store) -> Result<Facts, Failure> {
    let mut notes = Vec::new();
    notes.extend(
        read::listed::<Debt>(store)?
            .snapshots
            .iter()
            .map(NoteFacts::of_debt),
    );
    notes.extend(
        read::listed::<Defect>(store)?
            .snapshots
            .iter()
            .map(NoteFacts::of_defect),
    );
    notes.extend(
        read::listed::<Risk>(store)?
            .snapshots
            .iter()
            .map(NoteFacts::of_risk),
    );
    notes.extend(
        read::listed::<Note>(store)?
            .snapshots
            .iter()
            .map(NoteFacts::of_note),
    );
    notes.extend(
        read::listed::<Trap>(store)?
            .snapshots
            .iter()
            .map(NoteFacts::of_trap),
    );
    notes.extend(
        read::listed::<Alert>(store)?
            .snapshots
            .iter()
            .map(NoteFacts::of_alert),
    );
    notes.extend(
        read::listed::<Question>(store)?
            .snapshots
            .iter()
            .map(NoteFacts::of_question),
    );
    let Listed { snapshots, .. } = read::listed::<MissionSnapshot>(store)?;
    let mut missions = Vec::new();
    for snapshot in &snapshots {
        let done_at = match snapshot.state {
            MissionState::Done => done_time(store, snapshot.mission.id)?,
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Running
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Problem
            | MissionState::Held
            | MissionState::Abandoned => None,
        };
        missions.push(MissionFacts::new(snapshot, done_at));
    }
    Ok(Facts { notes, missions })
}

/// When the mission first was `done`: the time of the first record of its log that leaves
/// it there, found by replaying the log.
fn done_time(store: &Store, id: MissionId) -> Result<Option<Timestamp>, Failure> {
    let what = format!("cannot read the history of {id}");
    let log = store
        .log::<MissionSnapshot>(id)
        .map_err(|err| Failure::store(&what, &err))?;
    let mut snapshot: Option<MissionSnapshot> = None;
    for logged in log {
        snapshot = match (snapshot, logged.record) {
            (_, Record::Created(definition)) => Some(MissionSnapshot::new(definition)),
            (Some(before), Record::Event(event)) => Some(
                before
                    .apply(&event)
                    .map_err(|refusal| Failure::new(&what, refusal, None))?,
            ),
            (None, Record::Event(_)) => None,
        };
        // Only `done` answers here: any other state is not the time asked for.
        if snapshot
            .as_ref()
            .is_some_and(|snapshot| snapshot.state == MissionState::Done)
        {
            return Ok(Some(logged.at));
        }
    }
    Ok(None)
}

/// The word a rule's action goes by in the output.
const fn word(action: &Action) -> &'static str {
    match action {
        Action::Propose { .. } => "mission",
        Action::Alert { .. } => "alert",
        Action::Inbox { .. } => "inbox",
    }
}

/// What one rule does now: the proposals the facts give it, none when it has no say.
pub(crate) struct Outcome<'a> {
    pub rule: &'a rule::Rule,
    pub action: &'static str,
    pub proposals: Vec<&'a Proposal>,
}

/// What each rule of `set` does of `proposals`, in the file's order: the one answer
/// `rules check` and the view's Project page print from.
pub(crate) fn outcomes<'a>(set: &'a RuleSet, proposals: &'a [Proposal]) -> Vec<Outcome<'a>> {
    set.rules()
        .iter()
        .map(|rule| Outcome {
            rule,
            action: word(rule.action()),
            proposals: proposals
                .iter()
                .filter(|proposal| proposal.rule == *rule.name())
                .collect(),
        })
        .collect()
}

/// What a rule that acts would do, in words, from the notes it counts.
fn would(action: &Action, ids: &[String]) -> String {
    let what = match action {
        Action::Propose { .. } => "propose a mission",
        Action::Alert { .. } => "raise an alert",
        Action::Inbox { .. } => "ask a question",
    };
    format!("would {what} from {}", ids.join(" "))
}

/// What the rules of `set` would do now and where the steward's schedule stands, for the
/// view's Project page: the same facts, the same evaluation and the same due count as
/// `rules check`.
pub(crate) struct Judged {
    /// For each rule, its name and a sentence for each proposal, none when it has no say.
    pub rules: Vec<(String, Vec<String>)>,
    pub steward: Option<(Steward, StewardDue)>,
}

pub(crate) fn judged(store: &Store, set: &RuleSet) -> Result<Judged, Failure> {
    let proposals = rule::evaluate(set, &facts(store)?);
    let rules = outcomes(set, &proposals)
        .into_iter()
        .map(|outcome| {
            let says = outcome
                .proposals
                .iter()
                .map(|proposal| {
                    let ids: Vec<String> = proposal.notes.iter().map(ToString::to_string).collect();
                    would(outcome.rule.action(), &ids)
                })
                .collect();
            (outcome.rule.name().to_string(), says)
        })
        .collect();
    let steward = match set.steward() {
        Some(steward) => Some((steward, steward_due_now(store, steward)?)),
        None => None,
    };
    Ok(Judged { rules, steward })
}

/// `minifactory rules check`: what each rule would do, one line for each proposal.
pub fn check() -> Result<Output> {
    let store = crate::init::open()?;
    let root = store.workdir().ok_or_else(|| {
        Failure::new(
            "cannot check the rules",
            "this is a bare repository, which has no worktree to read the rules from",
            Some("run minifactory rules check in a worktree".to_owned()),
        )
    })?;
    let checkpoints = crate::checkpoints::check(root, &crate::events::known_views())?;
    let mut output = check_rules(&store, root)?;
    output.add_checkpoints(checkpoints);
    Ok(output)
}

fn check_rules(store: &Store, root: &Path) -> Result<Output> {
    let Some(set) = read_set(root)? else {
        return Ok(Output::new(
            vec![
                "rules none".to_owned(),
                format!("note no {FILE}: this repository has no rules"),
            ],
            json!({ "rules": [] }),
        ));
    };
    let proposals = rule::evaluate(&set, &facts(store)?);
    let mut text = Vec::new();
    let mut rules = Vec::new();
    for Outcome {
        rule,
        action,
        proposals: own,
    } in outcomes(&set, &proposals)
    {
        if own.is_empty() {
            text.push(format!("rule {} none", rule.name()));
        }
        for proposal in &own {
            let ids: Vec<String> = proposal.notes.iter().map(ToString::to_string).collect();
            let mut line = format!("rule {} {action} {}", rule.name(), ids.join(" "));
            if let Some(file) = &proposal.file {
                line.push_str(&format!(" file {file}"));
            }
            text.push(line);
        }
        rules.push(json!({
            "name": rule.name().as_str(),
            "action": action,
            "proposals": own
                .iter()
                .map(|proposal| json!({
                    "notes": proposal.notes.iter().map(ToString::to_string).collect::<Vec<_>>(),
                    "title": proposal.title,
                    "file": proposal.file,
                }))
                .collect::<Vec<_>>(),
        }));
    }
    if text.is_empty() {
        text.push("rules none".to_owned());
    }
    let mut value = json!({ "rules": rules });
    if let Some(steward) = set.steward() {
        let due = steward_due_now(store, steward)?;
        text.push(steward_line(steward, &due));
        if let Value::Object(map) = &mut value {
            map.insert(
                "steward".to_owned(),
                json!({
                    "every": steward.every.get(),
                    "done": due.done,
                    "launch": due.launch,
                    "running": due.running.map(|id| id.to_string()),
                }),
            );
        }
    }
    Ok(Output::new(text, value))
}

/// Whether a steward is due now, over every mission and session of the store: the answer
/// of `rules check` and of `orchestrate` between two missions.
pub(crate) fn steward_due_now(store: &Store, steward: Steward) -> Result<StewardDue, Failure> {
    let missions = facts(store)?.missions;
    let sessions = crate::run::sessions(store)
        .map_err(|err| Failure::store("cannot read the steward sessions", &err))?;
    Ok(rule::steward_due(&steward, &missions, &sessions, now()))
}

/// The `steward` line of `rules check`.
fn steward_line(steward: Steward, due: &StewardDue) -> String {
    let mut line = format!(
        "steward every {} done {} launch {}",
        steward.every,
        due.done,
        if due.launch { "yes" } else { "no" }
    );
    if let Some(running) = due.running {
        line.push_str(&format!(" running {running}"));
    }
    line
}

/// What one run of the rules wrote, or why it stopped.
#[derive(Debug, Default)]
pub struct Ran {
    written: Vec<Written>,
    error: Option<Stopped>,
}

#[derive(Debug)]
struct Written {
    rule: String,
    action: &'static str,
    id: String,
    notes: Vec<String>,
}

#[derive(Debug)]
struct Stopped {
    /// The rule whose proposal failed, none when no rule ran.
    rule: Option<String>,
    cause: String,
}

impl Ran {
    fn not_run(cause: &Failure) -> Self {
        Self {
            written: Vec::new(),
            error: Some(Stopped {
                rule: None,
                cause: cause.to_string(),
            }),
        }
    }

    /// Adds what the run wrote to the output of the command that ran it: a line for each
    /// entity and for the failure, and the JSON values. Nothing is added when the rules
    /// wrote nothing and stopped on nothing, so a repository without rules prints what it
    /// always did. `human` is whether the output has a human form of its own, which then
    /// takes the lines too.
    pub fn add_to(self, output: &mut Output, human: bool) {
        let mut say = |plain: String, human_line: String| {
            if human {
                output.push_both(plain, human_line);
            } else {
                output.push_line(plain);
            }
        };
        for written in &self.written {
            let line = format!(
                "rule {} {} {} {} notes",
                written.rule,
                written.action,
                written.id,
                written.notes.len()
            );
            say(line.clone(), crate::ui::ok(&line));
        }
        if let Some(stopped) = &self.error {
            let line = match &stopped.rule {
                None => format!("note rules not run: {}", stopped.cause),
                Some(rule) => format!("note rule {rule} failed: {}", stopped.cause),
            };
            say(line.clone(), crate::ui::note(&line));
        }
        if !self.written.is_empty() {
            output.insert(
                "rules",
                Value::Array(
                    self.written
                        .iter()
                        .map(|written| {
                            json!({
                                "rule": written.rule,
                                "action": written.action,
                                "id": written.id,
                                "notes": written.notes,
                            })
                        })
                        .collect(),
                ),
            );
        }
        if let Some(stopped) = self.error {
            output.insert(
                "rules_error",
                json!({ "rule": stopped.rule, "cause": stopped.cause }),
            );
        }
    }
}

/// Runs the rules once, under the lock `writer` holds and after the command's own write:
/// the file and the facts are read now, so a note written just before counts. Each
/// proposal is written in turn; the first that cannot be written ends the run, with the
/// earlier ones standing. The author is the command's actor: an agent's session is the
/// one given, or the environment's.
pub fn run_after(
    writer: &Writer<'_>,
    actor: Actor,
    session: Option<SessionId>,
    from: &FromSession,
) -> Ran {
    let store = writer.store();
    let proposals = match proposals(store) {
        Ok(proposals) => proposals,
        Err(failure) => return Ran::not_run(&failure),
    };
    if proposals.is_empty() {
        return Ran::default();
    }
    let role = role_of(actor);
    let author = match author_of(actor, role, session, from) {
        Ok(author) => author,
        Err(failure) => return Ran::not_run(&failure),
    };
    let mut ran = Ran::default();
    for proposal in &proposals {
        match write_one(writer, proposal, role, author) {
            Ok(written) => ran.written.push(written),
            Err(failure) => {
                ran.error = Some(Stopped {
                    rule: Some(proposal.rule.to_string()),
                    cause: failure.to_string(),
                });
                break;
            }
        }
    }
    ran
}

/// What the rules propose now, none when there is no file or it holds no rule.
fn proposals(store: &Store) -> Result<Vec<Proposal>, Failure> {
    let Some(root) = store.workdir() else {
        return Ok(Vec::new());
    };
    let Some(set) = read_set(root)? else {
        return Ok(Vec::new());
    };
    if set.rules().is_empty() {
        return Ok(Vec::new());
    }
    Ok(rule::evaluate(&set, &facts(store)?))
}

/// A human has no session; an agent's is the one given or the one `run` named.
fn author_of(
    actor: Actor,
    role: Role,
    session: Option<SessionId>,
    from: &FromSession,
) -> Result<NoteAuthor, Failure> {
    let session = match (actor, session) {
        (Actor::Human, _) => None,
        (Actor::Agent(_), Some(session)) => Some(session),
        (Actor::Agent(_), None) => Some(session_of_env(from)?),
    };
    Ok(NoteAuthor { role, session })
}

/// Writes one proposal through the store paths the commands use.
fn write_one(
    writer: &Writer<'_>,
    proposal: &Proposal,
    role: Role,
    author: NoteAuthor,
) -> Result<Written, Failure> {
    let rule = proposal.rule.to_string();
    let notes: Vec<String> = proposal.notes.iter().map(ToString::to_string).collect();
    let (action, id) = match &proposal.action {
        Action::Propose { .. } => {
            let what = "cannot write the mission the rule proposed";
            let plan = Plan::of_proposal(proposal)?;
            let created = retried(what, "minifactory status", || {
                mission::create(writer, &plan, role)
            })?;
            ("mission", created.id().to_string())
        }
        Action::Alert { .. } => {
            let what = "cannot write the alert the rule proposed";
            let alert = retried(what, "minifactory status", || {
                let id = writer.allocate::<AlertId>(role)?;
                let alert = Alert::raise_by_rule(id, proposal, author, now())
                    .map_err(|err| Failure::new(what, err, None))?;
                writer.append::<Alert>(id, None, &Record::Created(alert.clone()), role)?;
                Ok(alert)
            })?;
            ("alert", alert.id.to_string())
        }
        Action::Inbox { .. } => {
            let what = "cannot write the question the rule proposed";
            let question = retried(what, "minifactory status", || {
                let id = writer.allocate::<QuestionId>(role)?;
                let question = Question::ask_by_rule(id, proposal, author, now())
                    .map_err(|err| Failure::new(what, err, None))?;
                writer.append::<Question>(id, None, &Record::Created(question.clone()), role)?;
                Ok(question)
            })?;
            ("inbox", question.id.to_string())
        }
    };
    Ok(Written {
        rule,
        action,
        id,
        notes,
    })
}
