//! `minifactory note`: the six note types of DEC-0046 (debt, defect, risk, note, trap and
//! alert), written from an agent session or by the human, and moved through their
//! statuses. Every subcommand writes under the store lock (DEC-0034) and after the role
//! marker check (DEC-0035); the human gates (accept, acknowledge and close) run
//! `require_human` before the store is opened (DEC-0010).

use crate::state::{Store, Writer};
use anyhow::Result;
use minifactory_model::alert::{Alert, AlertEvent};
use minifactory_model::debt::{Debt, DebtEvent};
use minifactory_model::defect::{Defect, DefectEvent};
use minifactory_model::note::{
    Actor as NoteActor, Effort, Evidence, Level, NoteAuthor, NoteError, NoteLink, NoteScope,
    Priority, SessionPlace, Severity,
};
use minifactory_model::plain_note::{Note, NoteEvent};
use minifactory_model::risk::{Risk, RiskEvent};
use minifactory_model::trap::{Trap, TrapEvent};
use minifactory_model::{
    Decision, Drive, DriveId, EntityId, FixSnapshot, Initiative, InitiativeId, InitiativeStatus,
    MilestoneSnapshot, MissionId, MissionSnapshot, NumberedId, Question, Refusal, Role, Session,
    SessionId, Timestamp,
};
use minifactory_store::{Record, StoreError, Stored};
use serde_json::json;
use std::str::FromStr;

use crate::actor::{Actor, require_human};
use crate::cli::{NoteType, NoteWrite};
use crate::drive::role_of;
use crate::failure::Failure;
use crate::notes::Noted;
use crate::output::Output;
use crate::question::{FromSession, live_session, session_of_env};
use crate::rules::{self, Ran};
use crate::shown;
use crate::write::{Fault, now, retried, writer};

const WRITE: &str = "cannot write a note";
const WRITE_FIX: &str = "minifactory note write --help";

/// The status moves of DEC-0046, one per subcommand.
enum Move {
    Claim(NoteLink),
    Fix,
    Mitigate,
    Obsolete(String),
    Archive,
    ToProject,
    Accept,
    Acknowledge,
    Close,
}

impl Move {
    /// The subcommand that makes the move.
    const fn name(&self) -> &'static str {
        match self {
            Move::Claim(_) => "claim",
            Move::Fix => "fix",
            Move::Mitigate => "mitigate",
            Move::Obsolete(_) => "obsolete",
            Move::Archive => "archive",
            Move::ToProject => "move-to-project",
            Move::Accept => "accept",
            Move::Acknowledge => "acknowledge",
            Move::Close => "close",
        }
    }
}

/// What a note prints after a write: the same for every type.
struct View {
    word: &'static str,
    id: String,
    status: String,
    scope: NoteScope,
    title: String,
    author: NoteAuthor,
}

pub(crate) fn scope_text(scope: NoteScope) -> String {
    match scope {
        NoteScope::Project => "project".to_owned(),
        NoteScope::Mission(mission) => mission.to_string(),
        NoteScope::Initiative(initiative) => initiative.to_string(),
    }
}

impl View {
    fn output(&self) -> Output {
        let scope = scope_text(self.scope);
        Output::new(
            vec![format!(
                "{} {} {} {scope} {}",
                self.word, self.id, self.status, self.title
            )],
            json!({
                "id": self.id,
                "type": self.word,
                "status": self.status,
                "scope": scope,
                "author": self.author.role.as_str(),
                "session": self.author.session.map(|session| session.to_string()),
            }),
        )
        .with_human(vec![
            crate::ui::ok(&format!("{} {}  {scope}", self.id, self.status)),
            crate::ui::note(&self.title),
        ])
    }
}

/// A note type the subcommands move.
trait Kind: Stored<Definition = Self> + Noted + Sized {
    const WORD: &'static str;
    /// The subcommands this type takes, for the message of a move it does not have.
    const TAKES: &'static [&'static str];

    /// What a write or a move prints, from the entry `notes` reads the type with.
    fn view(&self) -> View {
        let entry = self.entry();
        View {
            word: entry.word,
            id: entry.id,
            status: entry.status.to_owned(),
            scope: entry.scope,
            title: entry.title,
            author: entry.author,
        }
    }

    /// The event of `mv` by `by` at `at`, or `None` when the type has no such move.
    fn event(mv: &Move, by: Role, at: Timestamp) -> Option<Self::Event>;
}

impl Kind for Debt {
    const WORD: &'static str = "debt";
    const TAKES: &'static [&'static str] = &["claim", "fix", "obsolete", "move-to-project"];

    fn event(mv: &Move, by: Role, at: Timestamp) -> Option<DebtEvent> {
        match mv {
            Move::Claim(link) => Some(DebtEvent::FixClaimed {
                by,
                at,
                link: link.clone(),
            }),
            Move::Fix => Some(DebtEvent::Fixed { by, at }),
            Move::Obsolete(reason) => Some(DebtEvent::Obsoleted {
                by,
                at,
                reason: reason.clone(),
            }),
            Move::ToProject => Some(DebtEvent::MovedToProject { by, at }),
            Move::Mitigate | Move::Archive | Move::Accept | Move::Acknowledge | Move::Close => None,
        }
    }
}

impl Kind for Defect {
    const WORD: &'static str = "defect";
    const TAKES: &'static [&'static str] = &["claim", "fix", "obsolete", "move-to-project"];

    fn event(mv: &Move, by: Role, at: Timestamp) -> Option<DefectEvent> {
        match mv {
            Move::Claim(link) => Some(DefectEvent::FixClaimed {
                by,
                at,
                link: link.clone(),
            }),
            Move::Fix => Some(DefectEvent::Fixed { by, at }),
            Move::Obsolete(reason) => Some(DefectEvent::Obsoleted {
                by,
                at,
                reason: reason.clone(),
            }),
            Move::ToProject => Some(DefectEvent::MovedToProject { by, at }),
            Move::Mitigate | Move::Archive | Move::Accept | Move::Acknowledge | Move::Close => None,
        }
    }
}

impl Kind for Risk {
    const WORD: &'static str = "risk";
    const TAKES: &'static [&'static str] = &["mitigate", "accept", "obsolete", "move-to-project"];

    fn event(mv: &Move, by: Role, at: Timestamp) -> Option<RiskEvent> {
        match mv {
            Move::Mitigate => Some(RiskEvent::Mitigated { by, at }),
            Move::Accept => Some(RiskEvent::Accepted { by, at }),
            Move::Obsolete(reason) => Some(RiskEvent::Obsoleted {
                by,
                at,
                reason: reason.clone(),
            }),
            Move::ToProject => Some(RiskEvent::MovedToProject { by, at }),
            Move::Claim(_) | Move::Fix | Move::Archive | Move::Acknowledge | Move::Close => None,
        }
    }
}

impl Kind for Note {
    const WORD: &'static str = "note";
    const TAKES: &'static [&'static str] = &["archive", "move-to-project"];

    fn event(mv: &Move, by: Role, at: Timestamp) -> Option<NoteEvent> {
        match mv {
            Move::Archive => Some(NoteEvent::Archived { by, at }),
            Move::ToProject => Some(NoteEvent::MovedToProject { by, at }),
            Move::Claim(_)
            | Move::Fix
            | Move::Mitigate
            | Move::Obsolete(_)
            | Move::Accept
            | Move::Acknowledge
            | Move::Close => None,
        }
    }
}

impl Kind for Trap {
    const WORD: &'static str = "trap";
    const TAKES: &'static [&'static str] = &["obsolete", "move-to-project"];

    fn event(mv: &Move, by: Role, at: Timestamp) -> Option<TrapEvent> {
        match mv {
            Move::Obsolete(reason) => Some(TrapEvent::Obsoleted {
                by,
                at,
                reason: reason.clone(),
            }),
            Move::ToProject => Some(TrapEvent::MovedToProject { by, at }),
            Move::Claim(_)
            | Move::Fix
            | Move::Mitigate
            | Move::Archive
            | Move::Accept
            | Move::Acknowledge
            | Move::Close => None,
        }
    }
}

impl Kind for Alert {
    const WORD: &'static str = "alert";
    const TAKES: &'static [&'static str] = &["acknowledge", "close", "move-to-project"];

    fn event(mv: &Move, by: Role, at: Timestamp) -> Option<AlertEvent> {
        match mv {
            Move::Acknowledge => Some(AlertEvent::Acknowledged { by, at }),
            Move::Close => Some(AlertEvent::Closed { by, at }),
            Move::ToProject => Some(AlertEvent::MovedToProject { by, at }),
            Move::Claim(_)
            | Move::Fix
            | Move::Mitigate
            | Move::Obsolete(_)
            | Move::Archive
            | Move::Accept => None,
        }
    }
}

// Reading the command line: what makes no sense is exit 2, before anything is read.

fn usage(what: &str, why: impl std::fmt::Display) -> Failure {
    usage_with(what, why, WRITE_FIX)
}

/// A usage error for a command other than `note write`, which says its own fix.
pub(crate) fn usage_with(what: &str, why: impl std::fmt::Display, fix: &str) -> Failure {
    Failure::new(what, why, Some(fix.to_owned())).usage_error()
}

/// A link as written: an identifier, `<DRV-ID>:<PATH>` or `<PATH>@<COMMIT>`, tried in
/// that order. Whether its path and commit are well formed is the model's to say.
pub(crate) fn parse_link(what: &str, fix: &str, input: &str) -> Result<NoteLink, Failure> {
    if let Ok(entity) = input.parse::<EntityId>() {
        return Ok(NoteLink::Entity(entity));
    }
    if let Some((drive, path)) = input.split_once(':')
        && let Ok(drive) = drive.parse::<DriveId>()
    {
        return Ok(NoteLink::Drive {
            drive,
            path: path.to_owned(),
        });
    }
    if let Some((path, commit)) = input.rsplit_once('@') {
        return Ok(NoteLink::Code {
            path: path.to_owned(),
            commit: commit.to_owned(),
        });
    }
    Err(usage_with(
        what,
        format!(
            "link {input:?} is none of an identifier such as MIS-0001, <DRV-ID>:<PATH> or <PATH>@<COMMIT>"
        ),
        fix,
    ))
}

pub(crate) fn parse_scope(what: &str, fix: &str, input: &str) -> Result<NoteScope, Failure> {
    if input == "project" {
        return Ok(NoteScope::Project);
    }
    if let Ok(mission) = input.parse::<MissionId>() {
        return Ok(NoteScope::Mission(mission));
    }
    input
        .parse::<InitiativeId>()
        .map(NoteScope::Initiative)
        .map_err(|_| {
            usage_with(
                what,
                format!(
                    "scope {input:?} is none of project, a mission identifier such as MIS-0001 or an initiative identifier such as INI-0001"
                ),
                fix,
            )
        })
}

/// The mission of a live session and the initiative that mission names, read from the
/// stored mission under the lock: an agent cannot claim an initiative its mission lacks.
pub(crate) fn place_of(store: &Store, mission: MissionId) -> Result<SessionPlace, Fault> {
    let initiative = store
        .read::<MissionSnapshot>(mission)?
        .and_then(|entry| entry.snapshot.mission.initiative);
    Ok(SessionPlace {
        mission,
        initiative,
    })
}

/// The value of a property option the type requires.
fn required<T: FromStr>(kind: NoteType, option: &str, value: &Option<String>) -> Result<T, Failure>
where
    T::Err: std::fmt::Display,
{
    let word = word_of(kind);
    let Some(text) = value else {
        return Err(usage(WRITE, format!("a {word} requires --{option}")));
    };
    text.parse::<T>()
        .map_err(|err| usage(WRITE, format!("--{option}: {err}")))
}

pub(crate) fn word_of(kind: NoteType) -> &'static str {
    match kind {
        NoteType::Debt => Debt::WORD,
        NoteType::Defect => Defect::WORD,
        NoteType::Risk => Risk::WORD,
        NoteType::Note => Note::WORD,
        NoteType::Trap => Trap::WORD,
        NoteType::Alert => Alert::WORD,
    }
}

/// A type's own properties, parsed by the model's types.
enum Properties {
    Debt {
        priority: Priority,
        effort: Effort,
    },
    Defect {
        severity: Severity,
        effort: Effort,
        evidence: Evidence,
        actor: NoteActor,
    },
    Risk {
        severity: Severity,
        actor: NoteActor,
    },
    Note,
    Trap,
    Alert {
        level: Level,
    },
}

impl Properties {
    /// The properties `args` holds, each type requiring exactly its own.
    fn parse(args: &NoteWrite) -> Result<Self, Failure> {
        let kind = args.kind;
        let own: &[&str] = match kind {
            NoteType::Debt => &["priority", "effort"],
            NoteType::Defect => &["severity", "effort", "evidence", "actor"],
            NoteType::Risk => &["severity", "actor"],
            NoteType::Note | NoteType::Trap => &[],
            NoteType::Alert => &["level"],
        };
        let given = [
            ("priority", &args.priority),
            ("effort", &args.effort),
            ("severity", &args.severity),
            ("evidence", &args.evidence),
            ("actor", &args.actor),
            ("level", &args.level),
        ];
        for (option, value) in given {
            if value.is_some() && !own.contains(&option) {
                return Err(usage(
                    WRITE,
                    format!("a {} takes no --{option}", word_of(kind)),
                ));
            }
        }
        Ok(match kind {
            NoteType::Debt => Properties::Debt {
                priority: required(kind, "priority", &args.priority)?,
                effort: required(kind, "effort", &args.effort)?,
            },
            NoteType::Defect => Properties::Defect {
                severity: required(kind, "severity", &args.severity)?,
                effort: required(kind, "effort", &args.effort)?,
                evidence: required(kind, "evidence", &args.evidence)?,
                actor: required(kind, "actor", &args.actor)?,
            },
            NoteType::Risk => Properties::Risk {
                severity: required(kind, "severity", &args.severity)?,
                actor: required(kind, "actor", &args.actor)?,
            },
            NoteType::Note => Properties::Note,
            NoteType::Trap => Properties::Trap,
            NoteType::Alert => Properties::Alert {
                level: required(kind, "level", &args.level)?,
            },
        })
    }
}

/// What every type is written with.
struct Draft {
    title: String,
    body: String,
    scope: NoteScope,
    links: Vec<NoteLink>,
    properties: Properties,
}

/// A refusal of the model at writing: of who you are is exit 3, the rest exit 1.
fn write_refusal(store: &Store, error: NoteError) -> Failure {
    scope_refusal(store, WRITE, WRITE_FIX, error)
}

/// A refusal of the model at a note's scope, for `what`: of who you are is exit 3, the
/// rest exit 1. At an initiative that is not the agent's, the line also says whether that
/// initiative exists and is active, since the model's words only say whose it is not
/// (DEC-0053).
pub(crate) fn scope_refusal(store: &Store, what: &str, fix: &str, error: NoteError) -> Failure {
    let refused = matches!(
        error,
        NoteError::NotItsMission { .. }
            | NoteError::NotItsInitiative { .. }
            | NoteError::ProjectScope { .. }
    );
    let state = match &error {
        NoteError::NotItsInitiative { initiative, .. } => initiative_state(store, *initiative),
        _ => None,
    };
    let failure = match state {
        Some((cause, fix_here)) => Failure::new(
            what,
            format!("{error}; {cause}"),
            Some(fix_here.unwrap_or_else(|| fix.to_owned())),
        ),
        None => Failure::new(what, error, Some(fix.to_owned())),
    };
    if refused { failure.refused() } else { failure }
}

/// What is wrong with the initiative an agent was refused, and the command that shows
/// it, when it is missing, draft, done or abandoned. An active one, or one that cannot
/// be read, says nothing more: the refusal stands as the model words it.
fn initiative_state(store: &Store, initiative: InitiativeId) -> Option<(String, Option<String>)> {
    match store.read::<Initiative>(initiative) {
        Ok(None) => Some((
            format!("{initiative} does not exist in this repository"),
            Some("minifactory list initiatives".to_owned()),
        )),
        Ok(Some(entry)) => match entry.snapshot.status {
            InitiativeStatus::Active => None,
            status @ (InitiativeStatus::Draft
            | InitiativeStatus::Done
            | InitiativeStatus::Abandoned) => Some((format!("{initiative} is {status}"), None)),
        },
        Err(_) => None,
    }
}

/// A refusal of the model at a move: a role that may not is exit 3, the rest exit 1.
fn move_refusal(what: &str, refusal: &Refusal, fix: &str) -> Failure {
    let failure = Failure::new(what, refusal, Some(fix.to_owned()));
    match refusal {
        Refusal::NoteRole { .. } => failure.refused(),
        _ => failure,
    }
}

pub(crate) fn present<S: Stored>(store: &Store, id: S::Id) -> Result<bool, StoreError> {
    Ok(store.read::<S>(id)?.is_some())
}

/// Whether the entity exists in this clone.
fn exists(store: &Store, entity: EntityId) -> Result<bool, StoreError> {
    match entity {
        EntityId::Mission(id) => present::<MissionSnapshot>(store, id),
        EntityId::Milestone(id) => present::<MilestoneSnapshot>(store, id),
        EntityId::Fix(id) => present::<FixSnapshot>(store, id),
        EntityId::Decision(id) => present::<Decision>(store, id),
        EntityId::Drive(id) => present::<Drive>(store, id),
        EntityId::Session(id) => present::<Session>(store, id),
        EntityId::Question(id) => present::<Question>(store, id),
        EntityId::Debt(id) => present::<Debt>(store, id),
        EntityId::Defect(id) => present::<Defect>(store, id),
        EntityId::Risk(id) => present::<Risk>(store, id),
        EntityId::Note(id) => present::<Note>(store, id),
        EntityId::Trap(id) => present::<Trap>(store, id),
        EntityId::Alert(id) => present::<Alert>(store, id),
        EntityId::Initiative(id) => present::<Initiative>(store, id),
        EntityId::Delivery(id) => present::<minifactory_model::Delivery>(store, id),
        EntityId::StrategicInitiative(id) => {
            present::<minifactory_model::StrategicInitiative>(store, id)
        }
        EntityId::Ticket(id) => present::<minifactory_model::Ticket>(store, id),
        EntityId::Product(id) => present::<minifactory_model::product::Product>(store, id),
        EntityId::Research(id) => present::<minifactory_model::research::Research>(store, id),
        EntityId::Bench(id) => present::<minifactory_model::bench::Bench>(store, id),
        EntityId::Architecture(id) => {
            present::<minifactory_model::architecture::Architecture>(store, id)
        }
    }
}

/// Fails when what a link points at is not in this clone: a note that points at nothing
/// defeats the entity link of DEC-0046. A code link is checked for its form only, by the
/// model. The fix lists the kind of the target, whoever asks.
pub(crate) fn point_at(what: &str, store: &Store, link: &NoteLink) -> Result<(), Fault> {
    let target = match link {
        NoteLink::Entity(entity) => *entity,
        NoteLink::Drive { drive, .. } => EntityId::Drive(*drive),
        NoteLink::Code { .. } => return Ok(()),
    };
    if exists(store, target)? {
        return Ok(());
    }
    let why = match link {
        NoteLink::Entity(_) => format!("{target} does not exist in this repository"),
        NoteLink::Drive { .. } | NoteLink::Code { .. } => {
            format!("{link} names {target}, which does not exist in this repository")
        }
    };
    Err(Failure::new(what, why, Some(shown::list_command(target.kind()))).into())
}

/// Fails when the mission or initiative a scope names is not in this clone, or when the
/// initiative is not `active`: DEC-0048 gives notes to an active initiative, so a draft,
/// done or abandoned one takes none, whoever writes. The project always exists.
pub(crate) fn check_scope_exists(what: &str, store: &Store, scope: NoteScope) -> Result<(), Fault> {
    match scope {
        NoteScope::Project => Ok(()),
        NoteScope::Mission(mission) => {
            if present::<MissionSnapshot>(store, mission)? {
                Ok(())
            } else {
                Err(Failure::new(
                    what,
                    format!("scope {mission} does not exist in this repository"),
                    Some("minifactory list missions".to_owned()),
                )
                .into())
            }
        }
        NoteScope::Initiative(initiative) => match store.read::<Initiative>(initiative)? {
            None => Err(Failure::new(
                what,
                format!("scope {initiative} does not exist in this repository"),
                Some("minifactory list initiatives".to_owned()),
            )
            .into()),
            Some(entry) => match entry.snapshot.status {
                InitiativeStatus::Active => Ok(()),
                status @ (InitiativeStatus::Draft
                | InitiativeStatus::Done
                | InitiativeStatus::Abandoned) => Err(Failure::new(
                    what,
                    format!(
                        "scope {initiative} is {status}: only an active initiative takes notes"
                    ),
                    Some(format!("minifactory show {initiative}")),
                )
                .into()),
            },
        },
    }
}

/// Writes one note of type `K` for `actor`, which `make` builds from its identifier.
fn create<K: Kind>(
    store: &Store,
    actor: Actor,
    session: Option<SessionId>,
    draft: &Draft,
    make: impl Fn(K::Id, NoteAuthor, Option<SessionPlace>) -> Result<K, NoteError>,
) -> Result<(View, Ran), Failure> {
    let role = role_of(actor);
    let from = FromSession {
        what: WRITE.to_owned(),
        subject: "a note",
        verb: "write",
    };
    let writer = writer(store)?;
    let view = retried(WRITE, "minifactory", || {
        let (author, place) = match session {
            Some(id) => {
                let live = live_session(writer.store(), id, role, &from)?;
                (
                    NoteAuthor {
                        role,
                        session: Some(id),
                    },
                    live.mission
                        .map(|mission| place_of(writer.store(), mission))
                        .transpose()?,
                )
            }
            None => (
                NoteAuthor {
                    role,
                    session: None,
                },
                None,
            ),
        };
        // Everything the model checks, before the counter moves. The identifier is not
        // known yet: the only check it changes is a link to the note itself, which names
        // an identifier no clone holds, so the existence checks below refuse it first.
        make(K::Id::from_number(u32::MAX), author, place)
            .map_err(|error| write_refusal(writer.store(), error))?;
        check_scope_exists(WRITE, writer.store(), draft.scope)?;
        for link in &draft.links {
            point_at(WRITE, writer.store(), link)?;
        }
        let id = writer.allocate::<K::Id>(role)?;
        let note = make(id, author, place).map_err(|error| write_refusal(writer.store(), error))?;
        writer.append::<K>(id, None, &Record::Created(note.clone()), role)?;
        Ok(note.view())
    })?;
    // The rules run once, under the same lock, after the note is written (DEC-0050).
    let ran = rules::run_after(&writer, actor, session, &from);
    Ok((view, ran))
}

pub fn write(args: &NoteWrite) -> Result<Output> {
    let actor = Actor::from_env()?;
    let properties = Properties::parse(args)?;
    let scope = parse_scope(WRITE, WRITE_FIX, &args.scope)?;
    let links = args
        .links
        .iter()
        .map(|link| parse_link(WRITE, WRITE_FIX, link))
        .collect::<Result<Vec<_>, _>>()?;
    let draft = Draft {
        title: args.title.clone(),
        body: args.body.clone().unwrap_or_default(),
        scope,
        links,
        properties,
    };
    // An agent writes from the session `run` launched; the human has none.
    let session = match actor {
        Actor::Human => None,
        Actor::Agent(_) => Some(session_of_env(&FromSession {
            what: WRITE.to_owned(),
            subject: "a note",
            verb: "write",
        })?),
    };
    let store = crate::init::open()?;
    let written_at = now();
    let (title, body, scope, links) = (&draft.title, &draft.body, draft.scope, draft.links.clone());
    let (view, ran) = match &draft.properties {
        Properties::Debt { priority, effort } => {
            create::<Debt>(&store, actor, session, &draft, |id, author, place| {
                Debt::write(
                    id,
                    title,
                    body,
                    scope,
                    author,
                    place,
                    links.clone(),
                    *priority,
                    *effort,
                    written_at,
                )
            })
        }
        Properties::Defect {
            severity,
            effort,
            evidence,
            actor: danger,
        } => create::<Defect>(&store, actor, session, &draft, |id, author, place| {
            Defect::write(
                id,
                title,
                body,
                scope,
                author,
                place,
                links.clone(),
                *severity,
                *effort,
                *evidence,
                *danger,
                written_at,
            )
        }),
        Properties::Risk {
            severity,
            actor: danger,
        } => create::<Risk>(&store, actor, session, &draft, |id, author, place| {
            Risk::write(
                id,
                title,
                body,
                scope,
                author,
                place,
                links.clone(),
                *severity,
                *danger,
                written_at,
            )
        }),
        Properties::Note => create::<Note>(&store, actor, session, &draft, |id, author, place| {
            Note::write(
                id,
                title,
                body,
                scope,
                author,
                place,
                links.clone(),
                written_at,
            )
        }),
        Properties::Trap => create::<Trap>(&store, actor, session, &draft, |id, author, place| {
            Trap::write(
                id,
                title,
                body,
                scope,
                author,
                place,
                links.clone(),
                written_at,
            )
        }),
        Properties::Alert { level } => {
            create::<Alert>(&store, actor, session, &draft, |id, author, place| {
                Alert::write(
                    id,
                    title,
                    body,
                    scope,
                    author,
                    place,
                    links.clone(),
                    *level,
                    written_at,
                )
            })
        }
    }?;
    let mut output = view.output();
    ran.add_to(&mut output, true);
    Ok(output)
}

// The moves.

/// Moves note `id` of type `K` by `mv` as `actor`, under the lock, after the head it read.
fn apply<K: Kind>(store: &Store, actor: Actor, id: K::Id, mv: &Move) -> Result<View, Failure> {
    apply_in::<K>(&writer(store)?, actor, id, mv)
}

/// [`apply`] under a lock already held, for a command that moves notes beside its own work.
fn apply_in<K: Kind>(
    writer: &Writer<'_>,
    actor: Actor,
    id: K::Id,
    mv: &Move,
) -> Result<View, Failure> {
    let what = format!("cannot {} {id}", mv.name());
    let fix = format!("minifactory show {id}");
    let role = role_of(actor);
    retried(&what, &fix, || {
        let Some(entry) = writer.store().read::<K>(id)? else {
            return Err(shown::missing(&id, K::Id::KIND).into());
        };
        let Some(event) = K::event(mv, role, now()) else {
            return Err(Failure::new(
                &what,
                format!("{id} is a {}, which takes {}", K::WORD, K::TAKES.join(", ")),
                Some(fix.clone()),
            )
            .into());
        };
        let after = match entry.snapshot.apply(&event) {
            Ok(after) => after,
            Err(refusal) => {
                // A link the model takes for no claim may also name nothing: that is the
                // more useful thing to say, and it comes after the refusals of who you
                // are and of the note's status, which the model gives first.
                if let (Move::Claim(link), Refusal::NoteClaimLink { .. }) = (mv, &refusal) {
                    point_at(&what, writer.store(), link)?;
                }
                return Err(move_refusal(&what, &refusal, &fix).into());
            }
        };
        if let Move::Claim(link) = mv {
            point_at(&what, writer.store(), link)?;
        }
        writer.append::<K>(id, Some(entry.head), &Record::Event(event), role)?;
        Ok(after.view())
    })
}

/// The identifier a move names, which must be one of the six note types.
fn note_of(what: &str, input: &str) -> Result<EntityId, Failure> {
    let entity = shown::parse_any(input)?;
    match entity {
        EntityId::Debt(_)
        | EntityId::Defect(_)
        | EntityId::Risk(_)
        | EntityId::Note(_)
        | EntityId::Trap(_)
        | EntityId::Alert(_) => Ok(entity),
        EntityId::Mission(_)
        | EntityId::Milestone(_)
        | EntityId::Fix(_)
        | EntityId::Decision(_)
        | EntityId::Drive(_)
        | EntityId::Session(_)
        | EntityId::Question(_)
        | EntityId::Initiative(_)
        | EntityId::Delivery(_)
        | EntityId::StrategicInitiative(_)
        | EntityId::Ticket(_)
        | EntityId::Product(_)
        | EntityId::Research(_)
        | EntityId::Bench(_)
        | EntityId::Architecture(_) => Err(Failure::new(
            format!("{what} {entity}"),
            "it is not a note: a note is a debt, a defect, a risk, a note, a trap or an alert",
            Some("minifactory note --help".to_owned()),
        )),
    }
}

fn moved(input: &str, mv: &Move, gate: bool) -> Result<Output> {
    let actor = Actor::from_env()?;
    let entity = checked(actor, input, mv, gate)?;
    let output = applied(&crate::init::open()?, actor, entity, mv)?;
    Ok(output)
}

/// A human gate on a note on an opened store, for `actor`: what `minifactory view` calls
/// for `note accept`, `acknowledge` and `close`.
fn moved_in(store: &Store, actor: Actor, input: &str, mv: &Move) -> Result<Output> {
    let entity = checked(actor, input, mv, true)?;
    applied(store, actor, entity, mv)
}

/// The note a move names, once the gate is passed when `mv` is one.
fn checked(actor: Actor, input: &str, mv: &Move, gate: bool) -> Result<EntityId> {
    if gate {
        require_human(actor, &format!("note {}", mv.name()))?;
    }
    Ok(note_of(&format!("cannot {}", mv.name()), input)?)
}

fn applied(store: &Store, actor: Actor, entity: EntityId, mv: &Move) -> Result<Output> {
    let view = match entity {
        EntityId::Debt(id) => apply::<Debt>(store, actor, id, mv),
        EntityId::Defect(id) => apply::<Defect>(store, actor, id, mv),
        EntityId::Risk(id) => apply::<Risk>(store, actor, id, mv),
        EntityId::Note(id) => apply::<Note>(store, actor, id, mv),
        EntityId::Trap(id) => apply::<Trap>(store, actor, id, mv),
        EntityId::Alert(id) => apply::<Alert>(store, actor, id, mv),
        EntityId::Mission(_)
        | EntityId::Milestone(_)
        | EntityId::Fix(_)
        | EntityId::Decision(_)
        | EntityId::Drive(_)
        | EntityId::Session(_)
        | EntityId::Question(_)
        | EntityId::Initiative(_)
        | EntityId::Delivery(_)
        | EntityId::StrategicInitiative(_)
        | EntityId::Ticket(_)
        | EntityId::Product(_)
        | EntityId::Research(_)
        | EntityId::Bench(_)
        | EntityId::Architecture(_) => Err(Failure::new(
            format!("cannot {}", mv.name()),
            format!("{entity} is not a note"),
            None,
        )),
    }?;
    Ok(view.output())
}

/// Sets the debt or the defect `id` fixed as `note fix` does, under the lock `writer`
/// holds: what `review valid` does for the notes of a rule's mission (DEC-0050).
pub(crate) fn fix_in(writer: &Writer<'_>, actor: Actor, id: EntityId) -> Result<(), Failure> {
    match id {
        EntityId::Debt(id) => apply_in::<Debt>(writer, actor, id, &Move::Fix).map(drop),
        EntityId::Defect(id) => apply_in::<Defect>(writer, actor, id, &Move::Fix).map(drop),
        EntityId::Mission(_)
        | EntityId::Milestone(_)
        | EntityId::Fix(_)
        | EntityId::Decision(_)
        | EntityId::Drive(_)
        | EntityId::Session(_)
        | EntityId::Question(_)
        | EntityId::Risk(_)
        | EntityId::Note(_)
        | EntityId::Trap(_)
        | EntityId::Alert(_)
        | EntityId::Initiative(_)
        | EntityId::Delivery(_)
        | EntityId::StrategicInitiative(_)
        | EntityId::Ticket(_)
        | EntityId::Product(_)
        | EntityId::Research(_)
        | EntityId::Bench(_)
        | EntityId::Architecture(_) => Err(Failure::new(
            format!("cannot fix {id}"),
            "only a debt or a defect has the status fixed",
            Some(format!("minifactory show {id}")),
        )),
    }
}

pub fn claim(id: &str, link: &str) -> Result<Output> {
    let link = parse_link("cannot claim", WRITE_FIX, link)?;
    moved(id, &Move::Claim(link), false)
}

pub fn fix(id: &str) -> Result<Output> {
    moved(id, &Move::Fix, false)
}

pub fn mitigate(id: &str) -> Result<Output> {
    moved(id, &Move::Mitigate, false)
}

pub fn obsolete(id: &str, reason: &str) -> Result<Output> {
    moved(id, &Move::Obsolete(reason.to_owned()), false)
}

pub fn archive(id: &str) -> Result<Output> {
    moved(id, &Move::Archive, false)
}

pub fn move_to_project(id: &str) -> Result<Output> {
    moved(id, &Move::ToProject, false)
}

pub fn accept(id: &str) -> Result<Output> {
    moved(id, &Move::Accept, true)
}

/// [`accept`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn accept_in(store: &Store, actor: Actor, id: &str) -> Result<Output> {
    moved_in(store, actor, id, &Move::Accept)
}

pub fn acknowledge(id: &str) -> Result<Output> {
    moved(id, &Move::Acknowledge, true)
}

/// [`acknowledge`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn acknowledge_in(store: &Store, actor: Actor, id: &str) -> Result<Output> {
    moved_in(store, actor, id, &Move::Acknowledge)
}

pub fn close(id: &str) -> Result<Output> {
    moved(id, &Move::Close, true)
}

/// [`close`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn close_in(store: &Store, actor: Actor, id: &str) -> Result<Output> {
    moved_in(store, actor, id, &Move::Close)
}
