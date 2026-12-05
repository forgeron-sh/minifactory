//! `minifactory notes`: the notes of the six types of DEC-0046 and the questions of
//! DEC-0049, read from the store, the live ones by default. It writes nothing and takes no lock.

use crate::state::Store;
use anyhow::Result;
use clap::ValueEnum;
use minifactory_model::note::{Actor, Effort, Evidence, Level, Priority, Severity};
use minifactory_model::note::{NoteAuthor, NoteBase, NoteLink, NoteScope};
use minifactory_model::plain_note::{Note, NoteStatus};
use minifactory_model::trap::{Trap, TrapStatus};
use minifactory_model::{
    EntityId, EntityKind, MissionId, MissionSnapshot, NumberedId, Properties, Question,
    QuestionState, Ticket, TicketStatus, Timestamp, glob,
};
use serde_json::{Value, json};
use std::str::FromStr;

use crate::cli::{ListedType, NoteType, NotesArgs};
use crate::failure::Failure;
use crate::output::Output;
use crate::read::{self, Listed};
use crate::shown::{self, Row, Shown};
use crate::time::utc;

const WHAT: &str = "cannot list notes";
const FIX: &str = "minifactory notes --help";

/// A refusal of the command line: exit 2.
fn usage(why: impl std::fmt::Display) -> Failure {
    Failure::new(WHAT, why, Some(FIX.to_owned())).usage_error()
}

/// A note of any of the six types, or a question, as `notes` lists it.
pub(crate) struct Entry {
    kind: EntityKind,
    number: u32,
    pub(crate) id: String,
    pub(crate) word: &'static str,
    pub(crate) status: &'static str,
    pub(crate) title: String,
    pub(crate) scope: NoteScope,
    pub(crate) author: NoteAuthor,
    pub(crate) written_at: Timestamp,
    links: Vec<NoteLink>,
    /// The type's properties in the order of DEC-0046, none when the stored note has no value.
    properties: Vec<(&'static str, Option<&'static str>)>,
}

/// A note type as `notes` reads it.
pub(crate) trait Noted: Shown {
    fn entry(&self) -> Entry;
}

fn entry<I: NumberedId>(
    id: I,
    word: &'static str,
    status: &'static str,
    base: &NoteBase,
    properties: Vec<(&'static str, Option<&'static str>)>,
) -> Entry {
    Entry {
        kind: I::KIND,
        number: id.to_number(),
        id: id.to_string(),
        word,
        status,
        title: base.title.clone(),
        scope: base.scope,
        author: base.author,
        written_at: base.written_at,
        links: base.links.clone(),
        properties,
    }
}

impl Entry {
    /// The value of the property `name` the type has, none when the type has no such
    /// property or the stored note has no value.
    pub(crate) fn property(&self, name: &str) -> Option<&'static str> {
        self.properties
            .iter()
            .find(|(property, _)| *property == name)
            .and_then(|(_, value)| *value)
    }

    /// The type's properties, in the order of DEC-0046 after the priority of a ticket.
    pub(crate) fn properties(&self) -> Vec<(&'static str, Option<&'static str>)> {
        self.properties.clone()
    }

    /// The entities the note links to, in the order of its links.
    pub(crate) fn entity_links(&self) -> Vec<EntityId> {
        self.links
            .iter()
            .filter_map(|link| match link {
                NoteLink::Entity(entity) => Some(*entity),
                NoteLink::Code { .. } | NoteLink::Drive { .. } => None,
            })
            .collect()
    }

    /// What `show` prints of a note beside its title and body: a field for each of its
    /// stored fields but the identifier, the status, the title and the body (which have a
    /// place of their own), and `paths` for the links that are no entity (those are `link`
    /// lines). The text is the human form's.
    pub(crate) fn detail<S: Noted>(
        &self,
        snapshot: &S,
    ) -> (String, serde_json::Map<String, Value>) {
        let mut fields = match serde_json::to_value(snapshot) {
            Ok(Value::Object(fields)) => fields,
            Ok(_) | Err(_) => serde_json::Map::new(),
        };
        fields.remove("id");
        fields.remove("status");
        if let Some(Value::Object(base)) = fields.remove("base") {
            for (key, value) in base {
                if !matches!(key.as_str(), "title" | "body" | "links") {
                    fields.insert(key, value);
                }
            }
        }
        fields.insert(
            "scope".to_owned(),
            json!(crate::note::scope_text(self.scope)),
        );
        let paths: Vec<String> = self
            .links
            .iter()
            .filter(|link| !matches!(link, NoteLink::Entity(_)))
            .map(ToString::to_string)
            .collect();
        let mut text = format!(
            "{} at {} by {} on {}",
            self.word,
            crate::note::scope_text(self.scope),
            self.author.role.as_str(),
            utc(self.written_at)
        );
        let properties: Vec<String> = self
            .properties
            .iter()
            .map(|(name, value)| format!("{name} {}", value.unwrap_or("none")))
            .collect();
        if !properties.is_empty() {
            text.push('\n');
            text.push_str(&properties.join("  "));
        }
        for path in &paths {
            text.push_str(&format!("\npath {path}"));
        }
        fields.insert("paths".to_owned(), json!(paths));
        (text, fields)
    }
}

impl Noted for Ticket {
    fn entry(&self) -> Entry {
        let priority = ("priority", Some(self.priority.as_str()));
        let mut properties = vec![priority];
        match &self.properties {
            Properties::Bug {
                severity,
                effort,
                evidence,
                actor,
            } => properties.extend([
                ("severity", Some(severity.as_str())),
                ("effort", Some(effort.as_str())),
                ("evidence", Some(evidence.as_str())),
                ("actor", Some(actor.as_str())),
            ]),
            Properties::Incident { level } => properties.push(("level", Some(level.as_str()))),
            Properties::Risk { severity, actor } => properties.extend([
                ("severity", Some(severity.as_str())),
                ("actor", Some(actor.as_str())),
            ]),
            Properties::Debt { effort } | Properties::Task { effort } => {
                properties.push(("effort", Some(effort.as_str())));
            }
            Properties::Request => {}
        }
        entry(
            self.id,
            word_of_ticket(self.properties.ticket_type()),
            self.status.as_str(),
            &self.base,
            properties,
        )
    }
}

/// The word `notes` and `note write` say a ticket type with.
pub(crate) const fn word_of_ticket(ticket_type: minifactory_model::TicketType) -> &'static str {
    match ticket_type {
        minifactory_model::TicketType::Bug => "defect",
        minifactory_model::TicketType::Incident => "alert",
        minifactory_model::TicketType::Risk => "risk",
        minifactory_model::TicketType::Debt => "debt",
        minifactory_model::TicketType::Task => "task",
        minifactory_model::TicketType::Request => "request",
    }
}

impl Noted for Note {
    fn entry(&self) -> Entry {
        entry(
            self.id,
            "note",
            self.status.as_str(),
            &self.base,
            Vec::new(),
        )
    }
}

impl Noted for Trap {
    fn entry(&self) -> Entry {
        entry(
            self.id,
            "trap",
            self.status.as_str(),
            &self.base,
            Vec::new(),
        )
    }
}

impl Noted for Question {
    fn entry(&self) -> Entry {
        Entry {
            kind: EntityKind::Question,
            number: self.id.to_number(),
            id: self.id.to_string(),
            word: "question",
            status: self.state().as_str(),
            title: self.first_line().to_owned(),
            scope: self.scope(),
            author: self.author(),
            written_at: self.asked_at,
            links: self.links.clone(),
            properties: vec![(
                "blocking",
                Some(if self.blocking { "true" } else { "false" }),
            )],
        }
    }
}

/// The word of a type, as `note write` and `notes` say it.
fn word(kind: ListedType) -> &'static str {
    kind.note().map_or("question", crate::note::word_of)
}

/// The statuses of a type, in the order of its life.
fn statuses(kind: ListedType) -> Vec<&'static str> {
    match kind {
        ListedType::Debt
        | ListedType::Defect
        | ListedType::Risk
        | ListedType::Alert
        | ListedType::Task
        | ListedType::Request => TicketStatus::ALL.map(TicketStatus::as_str).to_vec(),
        ListedType::Note => NoteStatus::ALL.map(NoteStatus::as_str).to_vec(),
        ListedType::Trap => TrapStatus::ALL.map(TrapStatus::as_str).to_vec(),
        ListedType::Question => QuestionState::ALL.map(QuestionState::as_str).to_vec(),
    }
}

/// The statuses a note can still leave: what a reader acts on (DEC-0046).
pub(crate) fn live(status: &str) -> bool {
    matches!(
        status,
        "open" | "active" | "triage" | "backlog" | "shaping" | "planned" | "in_progress"
    )
}

/// The properties of a type in the order of DEC-0046, as the options that filter by them.
const fn property_names(kind: ListedType) -> &'static [&'static str] {
    match kind {
        ListedType::Debt | ListedType::Task => &["priority", "effort"],
        ListedType::Defect => &["priority", "severity", "effort", "evidence", "actor"],
        ListedType::Risk => &["priority", "severity", "actor"],
        ListedType::Note | ListedType::Trap => &[],
        ListedType::Alert => &["priority", "level"],
        ListedType::Request => &["priority"],
        ListedType::Question => &["blocking"],
    }
}

/// What `notes` keeps. A note is listed when it passes each.
struct Filters {
    kind: Option<ListedType>,
    status: Status,
    scope: Option<NoteScope>,
    /// Each property option given: its name and the value as the model writes it.
    properties: Vec<(&'static str, &'static str)>,
    mission: Option<MissionId>,
}

enum Status {
    /// The statuses a note can still leave.
    Live,
    All,
    Only(&'static str),
}

/// A mission's touches, which the notes are matched against.
struct Touches {
    mission: MissionId,
    globs: Vec<String>,
}

impl Touches {
    /// A note is kept by a mission without touches, as `notebook` keeps its notes: the
    /// mission says nothing to match.
    fn keeps(&self, entry: &Entry) -> bool {
        self.globs.is_empty()
            || entry.links.iter().any(|link| match link {
                NoteLink::Code { path, .. } => {
                    self.globs.iter().any(|touch| glob::matches(touch, path))
                }
                NoteLink::Drive { .. } | NoteLink::Entity(_) => false,
            })
    }
}

impl Filters {
    fn parse(args: &NotesArgs) -> Result<Self, Failure> {
        let status = match (&args.status, args.all) {
            (Some(text), _) => Status::Only(checked_status(args.kind, text)?),
            (None, true) => Status::All,
            (None, false) => Status::Live,
        };
        let scope = args
            .scope
            .as_deref()
            .map(|input| crate::note::parse_scope(WHAT, FIX, input))
            .transpose()?;
        let mut properties = Vec::new();
        for (name, value) in [
            ("priority", &args.priority),
            ("effort", &args.effort),
            ("severity", &args.severity),
            ("evidence", &args.evidence),
            ("actor", &args.actor),
            ("level", &args.level),
            ("blocking", &args.blocking),
        ] {
            if let Some(text) = value {
                properties.push((name, checked_property(args.kind, name, text)?));
            }
        }
        let mission = args
            .mission
            .as_deref()
            .map(|input| {
                shown::parse::<MissionId>(input, EntityKind::Mission).map_err(Failure::usage_error)
            })
            .transpose()?;
        Ok(Self {
            kind: args.kind,
            status,
            scope,
            properties,
            mission,
        })
    }

    fn keeps(&self, entry: &Entry, touches: Option<&Touches>) -> bool {
        let status = match self.status {
            Status::Live => live(entry.status),
            Status::All => true,
            Status::Only(status) => entry.status == status,
        };
        status
            && self.scope.is_none_or(|scope| entry.scope == scope)
            && self.properties.iter().all(|(name, value)| {
                entry
                    .properties
                    .iter()
                    .any(|(own, have)| own == name && *have == Some(*value))
            })
            && touches.is_none_or(|touches| touches.keeps(entry))
    }
}

/// A property option's value as the model writes it, for a type that has the property.
fn checked_property(
    kind: Option<ListedType>,
    name: &'static str,
    text: &str,
) -> Result<&'static str, Failure> {
    let value = match name {
        "priority" => Priority::from_str(text)
            .map(Priority::as_str)
            .map_err(|err| err.to_string()),
        "effort" => Effort::from_str(text)
            .map(Effort::as_str)
            .map_err(|err| err.to_string()),
        "severity" => Severity::from_str(text)
            .map(Severity::as_str)
            .map_err(|err| err.to_string()),
        "evidence" => Evidence::from_str(text)
            .map(Evidence::as_str)
            .map_err(|err| err.to_string()),
        "actor" => Actor::from_str(text)
            .map(Actor::as_str)
            .map_err(|err| err.to_string()),
        "blocking" => match text {
            "true" => Ok("true"),
            "false" => Ok("false"),
            other => Err(format!("{other:?} is neither true nor false")),
        },
        _ => Level::from_str(text)
            .map(Level::as_str)
            .map_err(|err| err.to_string()),
    }
    .map_err(|err| usage(format!("--{name}: {err}")))?;
    if let Some(kind) = kind {
        let own = property_names(kind);
        if !own.contains(&name) {
            let word = word(kind);
            return Err(usage(if own.is_empty() {
                format!("--{name}: a {word} has no properties")
            } else {
                format!(
                    "--{name}: a {word} has no such property; its properties are {}",
                    own.join(", ")
                )
            }));
        }
    }
    Ok(value)
}

/// The status named, if the type given (or any of the six) has it.
fn checked_status(kind: Option<ListedType>, text: &str) -> Result<&'static str, Failure> {
    let types: Vec<ListedType> = match kind {
        Some(kind) => vec![kind],
        None => ListedType::value_variants().to_vec(),
    };
    let mut all: Vec<&'static str> = Vec::new();
    for kind in &types {
        for status in statuses(*kind) {
            if !all.contains(&status) {
                all.push(status);
            }
        }
    }
    match all.iter().find(|status| **status == text) {
        Some(status) => Ok(*status),
        None => Err(usage(match kind {
            Some(kind) => format!(
                "--status {text}: a {} has no such status; its statuses are {}",
                word(kind),
                all.join(", ")
            ),
            None => format!(
                "--status {text}: none of the note types has it; the statuses are {}",
                all.join(", ")
            ),
        })),
    }
}

/// The notes of one type, read, and the refs that could not be.
fn collect<S: Noted>(
    store: &Store,
    entries: &mut Vec<Entry>,
    strays: &mut Vec<(String, String)>,
) -> Result<(), Failure> {
    let Listed {
        snapshots,
        strays: more,
    } = read::listed::<S>(store)?;
    entries.extend(snapshots.iter().map(Noted::entry));
    strays.extend(more);
    Ok(())
}

/// The tickets of the type given, or of every type, read once: a ticket type is a field of
/// one entity kind, so the type filters what was read.
fn collect_tickets(
    store: &Store,
    only: Option<ListedType>,
    entries: &mut Vec<Entry>,
    strays: &mut Vec<(String, String)>,
) -> Result<(), Failure> {
    let mut found = Vec::new();
    collect::<Ticket>(store, &mut found, strays)?;
    entries.extend(
        found
            .into_iter()
            .filter(|entry| only.is_none_or(|kind| entry.word == word(kind))),
    );
    Ok(())
}

/// The plain fields of a row after its status: `<scope> <author> <written> <property>...`.
fn fields(entry: &Entry) -> Vec<String> {
    let mut fields = vec![
        crate::note::scope_text(entry.scope),
        entry.author.role.as_str().to_owned(),
        utc(entry.written_at),
    ];
    fields.extend(
        entry
            .properties
            .iter()
            .map(|(_, value)| shown::field(value.unwrap_or(""))),
    );
    fields
}

fn json_of(entry: &Entry) -> Value {
    let mut object = serde_json::Map::new();
    object.insert("id".to_owned(), json!(entry.id));
    object.insert("type".to_owned(), json!(entry.word));
    object.insert("title".to_owned(), json!(entry.title));
    object.insert("status".to_owned(), json!(entry.status));
    object.insert(
        "scope".to_owned(),
        json!(crate::note::scope_text(entry.scope)),
    );
    object.insert("author".to_owned(), json!(entry.author.role.as_str()));
    object.insert(
        "session".to_owned(),
        json!(entry.author.session.map(|session| session.to_string())),
    );
    object.insert(
        "written_at".to_owned(),
        json!(entry.written_at.as_unix_seconds()),
    );
    for (name, value) in &entry.properties {
        // The question's property is a boolean.
        if *name == "blocking" {
            object.insert((*name).to_owned(), json!(*value == Some("true")));
        } else {
            object.insert((*name).to_owned(), json!(value));
        }
    }
    object.insert(
        "links".to_owned(),
        json!(
            entry
                .links
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        ),
    );
    Value::Object(object)
}

/// The refs `notes` could not read: each with its reason.
type Strays = Vec<(String, String)>;

/// Every note and question of the type given, or of all, and the refs that could not be read.
fn gather(store: &Store, only: Option<ListedType>) -> Result<(Vec<Entry>, Strays), Failure> {
    gather_in(store, only, false)
}

/// [`gather`], or only the tickets of the type given, or of every type.
fn gather_in(
    store: &Store,
    only: Option<ListedType>,
    tickets_only: bool,
) -> Result<(Vec<Entry>, Strays), Failure> {
    let mut entries = Vec::new();
    let mut strays = Vec::new();
    if tickets_only {
        collect_tickets(store, only, &mut entries, &mut strays)?;
        return Ok((entries, strays));
    }
    for kind in ListedType::value_variants() {
        if only.is_some_and(|only| only != *kind) {
            continue;
        }
        match kind {
            // The tickets are read once, below.
            ListedType::Debt
            | ListedType::Defect
            | ListedType::Risk
            | ListedType::Alert
            | ListedType::Task
            | ListedType::Request => {}
            ListedType::Note => collect::<Note>(store, &mut entries, &mut strays)?,
            ListedType::Trap => collect::<Trap>(store, &mut entries, &mut strays)?,
            ListedType::Question => collect::<Question>(store, &mut entries, &mut strays)?,
        }
    }
    if only.is_none_or(|only| {
        only.note()
            .is_some_and(|note| !matches!(note, NoteType::Note | NoteType::Trap))
    }) {
        collect_tickets(store, only, &mut entries, &mut strays)?;
    }
    Ok((entries, strays))
}

/// Oldest written first; notes written in the same second by type, then by number.
fn sort(entries: &mut [Entry]) {
    entries.sort_by_key(|entry| {
        (
            entry.written_at,
            EntityKind::ALL
                .iter()
                .position(|kind| *kind == entry.kind)
                .unwrap_or(usize::MAX),
            entry.number,
        )
    });
}

/// The live notes and open questions at `scope`, in the order of `notes`: what `show` of an
/// delivery lists. A ref that cannot be read is left to `notes`, which names it.
pub(crate) fn live_at(store: &Store, scope: NoteScope) -> Result<Vec<Entry>, Failure> {
    let (mut entries, _) = gather(store, None)?;
    entries.retain(|entry| entry.scope == scope && live(entry.status));
    sort(&mut entries);
    Ok(entries)
}

/// Every note of the six types, not the questions, in the order of `notes`: what the
/// Notes page of the view lists. A ref that cannot be read is left to `notes`, which
/// names it.
pub(crate) fn typed(store: &Store) -> Result<Vec<Entry>, Failure> {
    let mut entries = Vec::new();
    let mut strays = Vec::new();
    for kind in ListedType::value_variants() {
        match kind {
            ListedType::Note => collect::<Note>(store, &mut entries, &mut strays)?,
            ListedType::Trap => collect::<Trap>(store, &mut entries, &mut strays)?,
            // The tickets are read once, below; the questions have their own page.
            ListedType::Debt
            | ListedType::Defect
            | ListedType::Risk
            | ListedType::Alert
            | ListedType::Task
            | ListedType::Request
            | ListedType::Question => {}
        }
    }
    collect_tickets(store, None, &mut entries, &mut strays)?;
    sort(&mut entries);
    Ok(entries)
}

impl Entry {
    /// The row `show` gives an delivery for this note: its type word, and its status
    /// and title as a mission's row has its state and title.
    pub(crate) fn row(&self) -> (&'static str, Row) {
        (
            self.word,
            Row {
                id: self.id.clone(),
                title: self.title.clone(),
                state: Some(self.status),
                detail: None,
                fields: Vec::new(),
            },
        )
    }
}

pub fn run(args: &NotesArgs, json: bool) -> Result<Output> {
    listed(args, json, false)
}

/// `ticket list`: `notes` on the tickets alone.
pub fn tickets(args: &NotesArgs, json: bool) -> Result<Output> {
    listed(args, json, true)
}

fn listed(args: &NotesArgs, json: bool, tickets_only: bool) -> Result<Output> {
    let filters = Filters::parse(args)?;
    let store = crate::init::open()?;
    let touches = filters
        .mission
        .map(|mission| {
            shown::read::<MissionSnapshot>(&store, mission).map(|snapshot| Touches {
                mission,
                globs: snapshot.mission.touches,
            })
        })
        .transpose()?;
    let (mut entries, strays) = gather_in(&store, filters.kind, tickets_only)?;
    entries.retain(|entry| filters.keeps(entry, touches.as_ref()));
    sort(&mut entries);
    let rows: Vec<Row> = entries
        .iter()
        .map(|entry| {
            let fields = fields(entry);
            Row {
                id: entry.id.clone(),
                title: entry.title.clone(),
                state: Some(entry.status),
                detail: Some((fields.join(" "), serde_json::Map::new())),
                fields,
            }
        })
        .collect();
    let mut text: Vec<String> = rows.iter().map(Row::plain_line).collect();
    let mut human = shown::human_lines(&rows);
    if rows.is_empty() {
        text.push("none notes".to_owned());
        human.push(crate::ui::paint(crate::ui::Tone::Dim, "no notes"));
    }
    // Said before the rows: a mission without touches does not narrow the listing.
    let untouched = touches
        .as_ref()
        .filter(|touches| touches.globs.is_empty())
        .map(|touches| format!("{} has no touches: every note is listed", touches.mission));
    let notes: Vec<String> = strays
        .iter()
        .map(|(reference, reason)| format!("stray {reference}: {reason}"))
        .collect();
    let objects: Vec<Value> = entries.iter().map(json_of).collect();
    let json_value = json!({ "entities": objects.clone() });
    if json {
        // The notes are the result, one object each; the strays are stderr's.
        let mut output = Output::new(Vec::new(), json_value).with_json_lines(objects);
        for note in untouched.into_iter().chain(notes) {
            output.warn(note);
        }
        return Ok(output);
    }
    if let Some(line) = untouched {
        text.insert(0, line.clone());
        human.insert(0, line);
    }
    human.extend(notes.iter().cloned());
    text.extend(notes);
    Ok(Output::new(text, json_value).with_human(human))
}
