//! `minifactory notes`: the notes of the six types of DEC-0046, read from the store, the
//! live ones by default. It writes nothing and takes no lock.

use anyhow::Result;
use clap::ValueEnum;
use minifactory_model::alert::{Alert, AlertStatus};
use minifactory_model::debt::{Debt, DebtStatus};
use minifactory_model::defect::{Defect, DefectStatus};
use minifactory_model::note::{NoteAuthor, NoteBase, NoteLink, NoteScope};
use minifactory_model::plain_note::{Note, NoteStatus};
use minifactory_model::risk::{Risk, RiskStatus};
use minifactory_model::trap::{Trap, TrapStatus};
use minifactory_model::{EntityKind, NumberedId, Timestamp};
use minifactory_store::Store;
use serde_json::{Value, json};

use crate::cli::{NoteType, NotesArgs};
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

/// A note of any of the six types, as `notes` lists it.
struct Entry {
    kind: EntityKind,
    number: u32,
    id: String,
    word: &'static str,
    status: &'static str,
    title: String,
    scope: NoteScope,
    author: NoteAuthor,
    written_at: Timestamp,
    links: Vec<NoteLink>,
    /// The type's properties in the order of DEC-0046, none when the stored note has no value.
    properties: Vec<(&'static str, Option<&'static str>)>,
}

/// A note type as `notes` reads it.
trait Noted: Shown {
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

impl Noted for Debt {
    fn entry(&self) -> Entry {
        entry(
            self.id,
            "debt",
            self.status.as_str(),
            &self.base,
            vec![
                ("priority", self.priority.map(|value| value.as_str())),
                ("effort", self.effort.map(|value| value.as_str())),
            ],
        )
    }
}

impl Noted for Defect {
    fn entry(&self) -> Entry {
        entry(
            self.id,
            "defect",
            self.status.as_str(),
            &self.base,
            vec![
                ("severity", self.severity.map(|value| value.as_str())),
                ("effort", self.effort.map(|value| value.as_str())),
                ("evidence", self.evidence.map(|value| value.as_str())),
                ("actor", self.actor.map(|value| value.as_str())),
            ],
        )
    }
}

impl Noted for Risk {
    fn entry(&self) -> Entry {
        entry(
            self.id,
            "risk",
            self.status.as_str(),
            &self.base,
            vec![
                ("severity", self.severity.map(|value| value.as_str())),
                ("actor", self.actor.map(|value| value.as_str())),
            ],
        )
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

impl Noted for Alert {
    fn entry(&self) -> Entry {
        entry(
            self.id,
            "alert",
            self.status.as_str(),
            &self.base,
            vec![("level", Some(self.level.as_str()))],
        )
    }
}

/// The statuses of a type, in the order of its life.
fn statuses(kind: NoteType) -> Vec<&'static str> {
    match kind {
        NoteType::Debt => DebtStatus::ALL.map(DebtStatus::as_str).to_vec(),
        NoteType::Defect => DefectStatus::ALL.map(DefectStatus::as_str).to_vec(),
        NoteType::Risk => RiskStatus::ALL.map(RiskStatus::as_str).to_vec(),
        NoteType::Note => NoteStatus::ALL.map(NoteStatus::as_str).to_vec(),
        NoteType::Trap => TrapStatus::ALL.map(TrapStatus::as_str).to_vec(),
        NoteType::Alert => AlertStatus::ALL.map(AlertStatus::as_str).to_vec(),
    }
}

/// The statuses a note can still leave: what a reader acts on (DEC-0046).
fn live(status: &str) -> bool {
    matches!(status, "open" | "active" | "raised" | "acknowledged")
}

/// What `notes` keeps.
struct Filters {
    kind: Option<NoteType>,
    /// `None` keeps the live statuses; the whole set when `all`.
    status: Status,
}

enum Status {
    Live,
    All,
    Only(&'static str),
}

impl Filters {
    fn parse(args: &NotesArgs) -> Result<Self, Failure> {
        let status = match (&args.status, args.all) {
            (Some(text), _) => Status::Only(checked_status(args.kind, text)?),
            (None, true) => Status::All,
            (None, false) => Status::Live,
        };
        Ok(Self {
            kind: args.kind,
            status,
        })
    }

    fn keeps(&self, entry: &Entry) -> bool {
        match self.status {
            Status::Live => live(entry.status),
            Status::All => true,
            Status::Only(status) => entry.status == status,
        }
    }
}

/// The status named, if the type given (or any of the six) has it.
fn checked_status(kind: Option<NoteType>, text: &str) -> Result<&'static str, Failure> {
    let types: Vec<NoteType> = match kind {
        Some(kind) => vec![kind],
        None => NoteType::value_variants().to_vec(),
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
                crate::note::word_of(kind),
                all.join(", ")
            ),
            None => format!(
                "--status {text}: none of the six note types has it; the statuses are {}",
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
        object.insert((*name).to_owned(), json!(value));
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

pub fn run(args: &NotesArgs, json: bool) -> Result<Output> {
    let filters = Filters::parse(args)?;
    let store = crate::init::open()?;
    let mut entries = Vec::new();
    let mut strays = Vec::new();
    for kind in NoteType::value_variants() {
        if filters.kind.is_some_and(|only| only != *kind) {
            continue;
        }
        match kind {
            NoteType::Debt => collect::<Debt>(&store, &mut entries, &mut strays)?,
            NoteType::Defect => collect::<Defect>(&store, &mut entries, &mut strays)?,
            NoteType::Risk => collect::<Risk>(&store, &mut entries, &mut strays)?,
            NoteType::Note => collect::<Note>(&store, &mut entries, &mut strays)?,
            NoteType::Trap => collect::<Trap>(&store, &mut entries, &mut strays)?,
            NoteType::Alert => collect::<Alert>(&store, &mut entries, &mut strays)?,
        }
    }
    entries.retain(|entry| filters.keeps(entry));
    // Oldest written first; notes written in the same second by type, then by number.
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
    let notes: Vec<String> = strays
        .iter()
        .map(|(reference, reason)| format!("stray {reference}: {reason}"))
        .collect();
    let objects: Vec<Value> = entries.iter().map(json_of).collect();
    let json_value = json!({ "entities": objects.clone() });
    if json {
        // The notes are the result, one object each; the strays are stderr's.
        let mut output = Output::new(Vec::new(), json_value).with_json_lines(objects);
        for note in notes {
            output.warn(note);
        }
        return Ok(output);
    }
    human.extend(notes.iter().cloned());
    text.extend(notes);
    Ok(Output::new(text, json_value).with_human(human))
}
