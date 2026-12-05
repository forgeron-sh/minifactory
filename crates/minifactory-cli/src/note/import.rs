//! `note import`: each file of the archive drive named `notebook` becomes one typed note
//! (DEC-0046). This module is the pure half: a file's bytes map to a planned note or to
//! the reason it is skipped, and nothing is read from or written to the store.

use std::collections::BTreeMap;

use anyhow::Result;
use minifactory_model::debt::{Debt, DebtStatus};
use minifactory_model::defect::{Defect, DefectStatus};
use minifactory_model::note::{
    Actor as NoteActor, Evidence, MAX_TITLE_CHARS, NoteAuthor, NoteBase, NoteLink, NoteScope,
    check_body, check_line, check_link,
};
use minifactory_model::plain_note::Note;
use minifactory_model::risk::{Risk, RiskStatus};
use minifactory_model::trap::Trap;
use minifactory_model::{DriveId, EntityId, NumberedId, Question, QuestionEvent, Role, Timestamp};
use minifactory_store::{Record, Stored};
use crate::state::{Store, Writer};
use serde_json::{Value, json};

use super::Kind;
use crate::actor::{Actor, require_human};
use crate::drive::role_of;
use crate::failure::Failure;
use crate::notebook::{self, Status, field, split};
use crate::output::Output;
use crate::shown::Shown;
use crate::write::{Fault, now, retried, writer};

const WHAT: &str = "cannot import the notebook";
const FIX: &str = "minifactory notes --all";

/// The keys an old note may hold; any other makes the file a skip, so that a field the
/// import does not know is never dropped silently.
const KEYS: [&str; 10] = [
    "id",
    "status",
    "source",
    "file",
    "commit",
    "kind",
    "actor",
    "evidence",
    "disposition",
    "fixed_by",
];

/// The type each old `kind` becomes; a note with no kind is a note.
const KINDS: [(&str, Type); 12] = [
    ("defect", Type::Defect),
    ("risk", Type::Risk),
    ("trap", Type::Trap),
    ("question", Type::Question),
    ("design", Type::Debt),
    ("refactor", Type::Debt),
    ("smell", Type::Debt),
    ("improvement", Type::Debt),
    ("wording", Type::Debt),
    ("gap", Type::Debt),
    ("test", Type::Debt),
    ("process", Type::Note),
];

/// The note types an old note can become: the six that have an `open` start, no alert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Type {
    Debt,
    Defect,
    Risk,
    Note,
    Trap,
    Question,
}

impl Type {
    /// The word `note write` and `notes` use for the type.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Type::Debt => "debt",
            Type::Defect => "defect",
            Type::Risk => "risk",
            Type::Note => "note",
            Type::Trap => "trap",
            Type::Question => "question",
        }
    }

    /// The status a note of this type is created in.
    const fn first_status(self) -> &'static str {
        match self {
            Type::Debt | Type::Defect | Type::Risk | Type::Note | Type::Question => "open",
            Type::Trap => "active",
        }
    }
}

/// The move that takes a note from its first status to its target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Move {
    Fix,
    Mitigate,
    Archive,
    Obsolete(String),
    Answer(String),
}

impl Move {
    /// The move as `note` makes it; a question's answer is not one of them.
    fn as_note_move(&self) -> Option<super::Move> {
        match self {
            Move::Fix => Some(super::Move::Fix),
            Move::Mitigate => Some(super::Move::Mitigate),
            Move::Archive => Some(super::Move::Archive),
            Move::Obsolete(reason) => Some(super::Move::Obsolete(reason.clone())),
            Move::Answer(_) => None,
        }
    }
}

/// A note as it will be written, before the store gives it an identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Plan {
    pub(crate) kind: Type,
    /// The old identifier, `NB-` and four digits.
    pub(crate) notebook_id: String,
    /// The status after the move, or the first status when there is none.
    pub(crate) status: &'static str,
    pub(crate) moved: Option<Move>,
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) links: Vec<NoteLink>,
    pub(crate) evidence: Option<Evidence>,
    pub(crate) actor: Option<NoteActor>,
}

/// The status a note ends in and the move that takes it there from its first status
/// (DEC-0046). `reason` is the line of an `obsolete` move and the default answer.
fn target(
    kind: Type,
    old: Status,
    reason: String,
    disposition: Option<&str>,
) -> (&'static str, Option<Move>) {
    match (kind, old) {
        (Type::Debt | Type::Defect | Type::Risk | Type::Note | Type::Question, Status::Open) => {
            ("open", None)
        }
        (Type::Trap, Status::Open) => ("active", None),
        (Type::Debt | Type::Defect, Status::Fixed) => ("fixed", Some(Move::Fix)),
        (Type::Risk, Status::Fixed) => ("mitigated", Some(Move::Mitigate)),
        (Type::Debt | Type::Defect | Type::Risk | Type::Trap, Status::Obsolete)
        | (Type::Trap, Status::Fixed) => ("obsolete", Some(Move::Obsolete(reason))),
        (Type::Note, Status::Fixed | Status::Obsolete) => ("archived", Some(Move::Archive)),
        (Type::Question, Status::Fixed | Status::Obsolete) => (
            "answered",
            Some(Move::Answer(disposition.map_or(reason, str::to_owned))),
        ),
    }
}

/// The title a file name gives: its slug, hyphens as spaces, first letter in upper case.
fn slug_title(path: &str) -> Option<String> {
    let name = path.rsplit('/').next()?.strip_suffix(".md")?;
    let rest = name.strip_prefix("NB-")?;
    let (digits, slug) = rest.split_at_checked(4)?;
    let slug = slug.strip_prefix('-')?;
    if slug.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let spaced = slug.replace('-', " ");
    let mut chars = spaced.chars();
    let first = chars.next()?;
    Some(first.to_uppercase().chain(chars).collect())
}

/// `line` as a title: cut with an ellipsis when over the limit.
fn cut(line: &str) -> String {
    if line.chars().count() > MAX_TITLE_CHARS {
        let kept: String = line.chars().take(MAX_TITLE_CHARS - 1).collect();
        format!("{kept}…")
    } else {
        line.to_owned()
    }
}

/// The note in the file `path` of drive `drive`, or the reason it is skipped.
pub(crate) fn plan(path: &str, bytes: &[u8], drive: DriveId) -> Result<Plan, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "it is not UTF-8 text".to_owned())?;
    let (front, after) = split(text)?;
    let table: toml::Table = toml::from_str(front).map_err(|err| {
        format!(
            "its front matter is not TOML: {}",
            err.message().lines().next().unwrap_or("")
        )
    })?;
    let id = field(&table, "id")?;
    let numbered = id
        .strip_prefix("NB-")
        .is_some_and(|digits| digits.len() == 4 && digits.bytes().all(|b| b.is_ascii_digit()));
    if !numbered {
        return Err(format!("its id {id:?} is not NB- and four digits"));
    }
    let old = field(&table, "status")?;
    let old = Status::parse(old)
        .ok_or_else(|| format!("its status {old:?} is not open, fixed or obsolete"))?;
    let kind = match table.get("kind") {
        Some(toml::Value::String(word)) => KINDS
            .iter()
            .find(|(name, _)| name == word)
            .map(|(_, kind)| *kind)
            .ok_or_else(|| {
                let names: Vec<&str> = KINDS.iter().map(|(name, _)| *name).collect();
                format!("its kind {word:?} is not one of {}", names.join(", "))
            })?,
        Some(_) | None => Type::Note,
    };
    if let Some(key) = table.keys().find(|key| !KEYS.contains(&key.as_str())) {
        return Err(format!("its key {key:?} is not one of {}", KEYS.join(", ")));
    }
    for (key, value) in &table {
        if !value.is_str() {
            return Err(format!("its {key} is not a string"));
        }
    }
    let get = |key: &str| table.get(key).and_then(toml::Value::as_str);

    let lines: Vec<&str> = after.lines().collect();
    let first = lines.iter().position(|line| !line.trim().is_empty());
    let last = lines.iter().rposition(|line| !line.trim().is_empty());
    let (Some(first), Some(last)) = (first, last) else {
        return Err("no text after its front matter".to_owned());
    };
    let text = lines.get(first..=last).unwrap_or_default().join("\n");

    let title = match slug_title(path) {
        Some(title) => title,
        None => cut(lines.get(first).map_or("", |line| line.trim())),
    };
    check_line("title", &title).map_err(|err| format!("its title is refused: {err}"))?;

    let disposition = get("disposition").filter(|text| *text != "none");
    let link = match (get("file"), get("commit")) {
        (Some(file), Some(commit)) if !file.contains(char::is_whitespace) => {
            let link = NoteLink::Code {
                path: file.to_owned(),
                commit: commit.to_owned(),
            };
            check_link(1, &link).is_ok().then_some(link)
        }
        _ => None,
    };
    let evidence = match kind {
        Type::Defect => get("evidence").and_then(|value| value.parse::<Evidence>().ok()),
        Type::Debt | Type::Risk | Type::Note | Type::Trap | Type::Question => None,
    };
    let actor = match kind {
        Type::Defect | Type::Risk => get("actor").and_then(|value| value.parse::<NoteActor>().ok()),
        Type::Debt | Type::Note | Type::Trap | Type::Question => None,
    };

    let mut extra = vec![format!("notebook: {id}")];
    let mut put = |label: &str, value: Option<&str>| {
        if let Some(value) = value {
            extra.push(format!("{label}: {value}"));
        }
    };
    put("source", get("source"));
    put("kind", get("kind"));
    if link.is_none() {
        put("file", get("file"));
        put("commit", get("commit"));
    }
    put("actor", get("actor").filter(|_| actor.is_none()));
    put("evidence", get("evidence").filter(|_| evidence.is_none()));
    put("fixed by", get("fixed_by"));
    put("disposition", disposition);
    let body = format!("{text}\n\n{}", extra.join("\n"));
    check_body(&body).map_err(|err| format!("its body is refused: {err}"))?;

    let reason = format!("{} in the notebook as {id}", old.as_str());
    let (status, moved) = target(kind, old, reason, disposition);
    let mut links = vec![NoteLink::Drive {
        drive,
        path: path.to_owned(),
    }];
    links.extend(link);
    Ok(Plan {
        kind,
        notebook_id: id.to_owned(),
        status,
        moved,
        title,
        body,
        links,
        evidence,
        actor,
    })
}

/// What the run did with one file.
enum Outcome {
    Imported {
        id: String,
        kind: Type,
        status: &'static str,
    },
    Completed {
        id: String,
        kind: Type,
        status: &'static str,
    },
    Already {
        id: String,
        kind: Type,
        status: String,
    },
    Skipped(String),
    WouldImport {
        kind: Type,
        status: &'static str,
    },
    WouldComplete {
        id: String,
        kind: Type,
        status: &'static str,
    },
}

impl Outcome {
    const fn word(&self) -> &'static str {
        match self {
            Outcome::Imported { .. } => "imported",
            Outcome::Completed { .. } => "completed",
            Outcome::Already { .. } => "already",
            Outcome::Skipped(_) => "skipped",
            Outcome::WouldImport { .. } => "would-import",
            Outcome::WouldComplete { .. } => "would-complete",
        }
    }

    /// The identifier, type and status the line names, none for a skip.
    fn note(&self) -> Option<(Option<&str>, Type, &str)> {
        match self {
            Outcome::Imported { id, kind, status } | Outcome::Completed { id, kind, status } => {
                Some((Some(id), *kind, status))
            }
            Outcome::WouldComplete { id, kind, status } => Some((Some(id), *kind, status)),
            Outcome::Already { id, kind, status } => Some((Some(id), *kind, status)),
            Outcome::WouldImport { kind, status } => Some((None, *kind, status)),
            Outcome::Skipped(_) => None,
        }
    }
}

/// One line of the report: a file and what became of it.
struct Line {
    path: String,
    outcome: Outcome,
}

impl Line {
    /// `<outcome> <path> <ID> <type> <status>`, `-` for the identifier a note not yet
    /// written has; `skipped <path> <reason>` for a skip.
    fn plain(&self) -> String {
        let word = self.outcome.word();
        match (&self.outcome, self.outcome.note()) {
            (Outcome::Skipped(reason), _) => format!("{word} {} {reason}", self.path),
            (_, Some((id, kind, status))) => format!(
                "{word} {} {} {} {status}",
                self.path,
                id.unwrap_or("-"),
                kind.word()
            ),
            (_, None) => format!("{word} {}", self.path),
        }
    }

    fn json(&self) -> Value {
        let note = self.outcome.note();
        let reason = match &self.outcome {
            Outcome::Skipped(reason) => Some(reason.as_str()),
            Outcome::Imported { .. }
            | Outcome::Completed { .. }
            | Outcome::Already { .. }
            | Outcome::WouldImport { .. }
            | Outcome::WouldComplete { .. } => None,
        };
        json!({
            "path": self.path,
            "outcome": self.outcome.word(),
            "id": note.and_then(|(id, _, _)| id),
            "type": note.map(|(_, kind, _)| kind.word()),
            "status": note.map(|(_, _, status)| status),
            "reason": reason,
        })
    }
}

/// What making a note came to: it was written, or the model refused it.
enum Made {
    Created(String),
    Refused(String),
}

/// Writes one note of type `K`, built by `make` from its identifier. What the model
/// refuses is checked before the counter moves, and is reported, not failed.
fn make_note<K: Stored<Definition = K>>(
    writer: &Writer<'_>,
    role: Role,
    make: impl Fn(K::Id) -> Result<K, String>,
) -> Result<Made, Fault> {
    if let Err(reason) = make(K::Id::from_number(u32::MAX)) {
        return Ok(Made::Refused(reason));
    }
    let id = writer.allocate::<K::Id>(role)?;
    let note = match make(id) {
        Ok(note) => note,
        Err(reason) => return Ok(Made::Refused(reason)),
    };
    writer.append::<K>(id, None, &Record::Created(note), role)?;
    Ok(Made::Created(id.to_string()))
}

/// The base every note shares, written by the human at the project scope.
fn base(plan: &Plan, role: Role, at: Timestamp) -> Result<NoteBase, String> {
    let author = NoteAuthor {
        role,
        session: None,
    };
    NoteBase::new(
        &plan.title,
        &plan.body,
        NoteScope::Project,
        author,
        None,
        plan.links.clone(),
        at,
    )
    .map_err(|err| err.to_string())
}

/// Creates the note of `plan`, in its first status, with the properties the old note
/// gave and none other (DEC-0046).
fn create(writer: &Writer<'_>, role: Role, plan: &Plan, at: Timestamp) -> Result<Made, Failure> {
    let what = WHAT;
    retried(what, FIX, || match plan.kind {
        Type::Debt => make_note::<Debt>(writer, role, |id| {
            Ok(Debt {
                id,
                base: base(plan, role, at)?,
                status: DebtStatus::Open,
                priority: None,
                effort: None,
                claims: Vec::new(),
                record: None,
            })
        }),
        Type::Defect => make_note::<Defect>(writer, role, |id| {
            Ok(Defect {
                id,
                base: base(plan, role, at)?,
                status: DefectStatus::Open,
                severity: None,
                effort: None,
                evidence: plan.evidence,
                actor: plan.actor,
                claims: Vec::new(),
                record: None,
            })
        }),
        Type::Risk => make_note::<Risk>(writer, role, |id| {
            Ok(Risk {
                id,
                base: base(plan, role, at)?,
                status: RiskStatus::Open,
                severity: None,
                actor: plan.actor,
                record: None,
            })
        }),
        Type::Note => make_note::<Note>(writer, role, |id| {
            let base = base(plan, role, at)?;
            Note::write(
                id,
                base.title,
                base.body,
                base.scope,
                base.author,
                None,
                base.links,
                at,
            )
            .map_err(|err| err.to_string())
        }),
        Type::Trap => make_note::<Trap>(writer, role, |id| {
            let base = base(plan, role, at)?;
            Trap::write(
                id,
                base.title,
                base.body,
                base.scope,
                base.author,
                None,
                base.links,
                at,
            )
            .map_err(|err| err.to_string())
        }),
        Type::Question => make_note::<Question>(writer, role, |id| {
            let author = NoteAuthor {
                role,
                session: None,
            };
            // A question has no title: its text is the title, then the body.
            Question::write(
                id,
                author,
                None,
                NoteScope::Project,
                false,
                plan.links.clone(),
                format!("{}\n\n{}", plan.title, plan.body),
                Vec::new(),
                at,
            )
            .map_err(|err| err.to_string())
        }),
    })
}

/// Appends `event` to note `id` of type `K` after the head it reads.
fn append_event<K: Stored<Definition = K>>(
    writer: &Writer<'_>,
    role: Role,
    id: K::Id,
    event: K::Event,
) -> Result<(), Fault> {
    let Some(entry) = writer.store().read::<K>(id)? else {
        return Err(Failure::new(WHAT, format!("{id} cannot be read back"), None).into());
    };
    entry.snapshot.apply(&event)?;
    writer.append::<K>(id, Some(entry.head), &Record::Event(event), role)?;
    Ok(())
}

/// The move of a note of type `K` that the plan asks for, as that type's event.
fn move_note<K: Kind + Stored<Definition = K>>(
    writer: &Writer<'_>,
    role: Role,
    id: K::Id,
    mv: &super::Move,
    at: Timestamp,
) -> Result<(), Fault> {
    let Some(event) = K::event(mv, role, at) else {
        return Err(Failure::new(
            WHAT,
            format!("{id} is a {}, which takes no {}", K::WORD, mv.name()),
            None,
        )
        .into());
    };
    append_event::<K>(writer, role, id, event)
}

/// Appends the move of `plan` to the note `id` it just created.
fn complete(
    writer: &Writer<'_>,
    role: Role,
    plan: &Plan,
    id: &str,
    at: Timestamp,
) -> Result<(), Failure> {
    let Some(planned) = &plan.moved else {
        return Ok(());
    };
    let unreadable = |err: minifactory_model::IdError| {
        Failure::new(WHAT, format!("{id} is not an identifier: {err}"), None)
    };
    retried(WHAT, FIX, || match (plan.kind, planned.as_note_move()) {
        (Type::Question, _) => {
            let question = id.parse().map_err(unreadable)?;
            let text = match planned {
                Move::Answer(text) => text.clone(),
                Move::Fix | Move::Mitigate | Move::Archive | Move::Obsolete(_) => {
                    return Err(
                        Failure::new(WHAT, "a question is answered, not moved", None).into(),
                    );
                }
            };
            append_event::<Question>(writer, role, question, QuestionEvent::Answered { at, text })
        }
        (Type::Debt, Some(mv)) => {
            move_note::<Debt>(writer, role, id.parse().map_err(unreadable)?, &mv, at)
        }
        (Type::Defect, Some(mv)) => {
            move_note::<Defect>(writer, role, id.parse().map_err(unreadable)?, &mv, at)
        }
        (Type::Risk, Some(mv)) => {
            move_note::<Risk>(writer, role, id.parse().map_err(unreadable)?, &mv, at)
        }
        (Type::Note, Some(mv)) => {
            move_note::<Note>(writer, role, id.parse().map_err(unreadable)?, &mv, at)
        }
        (Type::Trap, Some(mv)) => {
            move_note::<Trap>(writer, role, id.parse().map_err(unreadable)?, &mv, at)
        }
        (Type::Debt | Type::Defect | Type::Risk | Type::Note | Type::Trap, None) => {
            Err(Failure::new(WHAT, "a question's answer given to another type", None).into())
        }
    })
}

/// The lines, the counts and the forms of a run, or of a dry run.
fn report(drive: DriveId, dry_run: bool, lines: &[Line]) -> Output {
    // A dry run counts what it would do, under the words of the run.
    let count = |words: &[&str]| {
        lines
            .iter()
            .filter(|line| words.contains(&line.outcome.word()))
            .count()
    };
    let imported = count(&["imported", "would-import"]);
    let completed = count(&["completed", "would-complete"]);
    let already = count(&["already"]);
    let skipped = count(&["skipped"]);
    let done = if dry_run { "dry-run" } else { "done" };
    let summary = format!(
        "import {drive} {done} imported {imported} completed {completed} already {already} skipped {skipped}"
    );
    let mut text: Vec<String> = lines.iter().map(Line::plain).collect();
    text.push(summary.clone());
    let mut human = vec![crate::ui::ok(&summary)];
    human.extend(
        lines
            .iter()
            .filter(|line| matches!(line.outcome, Outcome::Skipped(_)))
            .map(|line| crate::ui::warn(&line.plain())),
    );
    human.push(crate::ui::next(FIX));
    Output::new(
        text,
        json!({
            "drive": drive.to_string(),
            "dry_run": dry_run,
            "imported": imported,
            "completed": completed,
            "already": already,
            "skipped": skipped,
            "files": lines.iter().map(Line::json).collect::<Vec<_>>(),
        }),
    )
    .with_human(human)
}

/// A stored note that an old file was imported as: its identifier, type and status.
struct Held {
    entity: EntityId,
    kind: Type,
    status: String,
}

/// A stored type that a drive link can name.
trait Linked: Shown {
    const KIND: Type;

    fn entity(&self) -> EntityId;

    fn links(&self) -> &[NoteLink];
}

impl Linked for Debt {
    const KIND: Type = Type::Debt;

    fn entity(&self) -> EntityId {
        EntityId::Debt(self.id)
    }

    fn links(&self) -> &[NoteLink] {
        &self.base.links
    }
}

impl Linked for Defect {
    const KIND: Type = Type::Defect;

    fn entity(&self) -> EntityId {
        EntityId::Defect(self.id)
    }

    fn links(&self) -> &[NoteLink] {
        &self.base.links
    }
}

impl Linked for Risk {
    const KIND: Type = Type::Risk;

    fn entity(&self) -> EntityId {
        EntityId::Risk(self.id)
    }

    fn links(&self) -> &[NoteLink] {
        &self.base.links
    }
}

impl Linked for Note {
    const KIND: Type = Type::Note;

    fn entity(&self) -> EntityId {
        EntityId::Note(self.id)
    }

    fn links(&self) -> &[NoteLink] {
        &self.base.links
    }
}

impl Linked for Trap {
    const KIND: Type = Type::Trap;

    fn entity(&self) -> EntityId {
        EntityId::Trap(self.id)
    }

    fn links(&self) -> &[NoteLink] {
        &self.base.links
    }
}

impl Linked for Question {
    const KIND: Type = Type::Question;

    fn entity(&self) -> EntityId {
        EntityId::Question(self.id)
    }

    fn links(&self) -> &[NoteLink] {
        &self.links
    }
}

/// Adds to `held` each note of type `S` that links a file of `drive`, keeping for a file
/// the first note in identifier order.
fn collect<S: Linked>(
    store: &Store,
    drive: DriveId,
    held: &mut BTreeMap<String, Held>,
) -> Result<(), Failure> {
    for note in crate::read::listed::<S>(store)?.snapshots {
        let entity = note.entity();
        for link in note.links() {
            let NoteLink::Drive { drive: of, path } = link else {
                continue;
            };
            if *of != drive {
                continue;
            }
            let found = Held {
                entity,
                kind: S::KIND,
                status: note.state().unwrap_or_default().to_owned(),
            };
            match held.get(path) {
                Some(first) if first.entity <= entity => {}
                Some(_) | None => {
                    held.insert(path.clone(), found);
                }
            }
        }
    }
    Ok(())
}

/// The stored notes of the six types and the questions that link a file of `drive`, by
/// the file's path.
fn held_by_path(store: &Store, drive: DriveId) -> Result<BTreeMap<String, Held>, Failure> {
    let mut held = BTreeMap::new();
    collect::<Debt>(store, drive, &mut held)?;
    collect::<Defect>(store, drive, &mut held)?;
    collect::<Risk>(store, drive, &mut held)?;
    collect::<Note>(store, drive, &mut held)?;
    collect::<Trap>(store, drive, &mut held)?;
    collect::<Question>(store, drive, &mut held)?;
    Ok(held)
}

/// What a file that plans to a note becomes: written, completed, or left as it is.
fn import_file(
    writer: Option<&Writer<'_>>,
    role: Role,
    plan: &Plan,
    held: Option<&Held>,
    at: Timestamp,
) -> Result<Outcome, Failure> {
    let first = |held: &Held| {
        // The move the plan asks for exists for the type that was found, and the note
        // has not left its first status.
        held.kind == plan.kind && plan.moved.is_some() && held.status == plan.kind.first_status()
    };
    let (Some(writer), held) = (writer, held) else {
        // A dry run: what the same run would do.
        return Ok(match held {
            Some(held) if first(held) => Outcome::WouldComplete {
                id: held.entity.to_string(),
                kind: plan.kind,
                status: plan.status,
            },
            Some(held) => already(held),
            None => Outcome::WouldImport {
                kind: plan.kind,
                status: plan.status,
            },
        });
    };
    match held {
        Some(held) if first(held) => {
            let id = held.entity.to_string();
            complete(writer, role, plan, &id, at)?;
            Ok(Outcome::Completed {
                id,
                kind: plan.kind,
                status: plan.status,
            })
        }
        Some(held) => Ok(already(held)),
        None => match create(writer, role, plan, at)? {
            Made::Refused(reason) => Ok(Outcome::Skipped(reason)),
            Made::Created(id) => {
                complete(writer, role, plan, &id, at)?;
                Ok(Outcome::Imported {
                    id,
                    kind: plan.kind,
                    status: plan.status,
                })
            }
        },
    }
}

fn already(held: &Held) -> Outcome {
    Outcome::Already {
        id: held.entity.to_string(),
        kind: held.kind,
        status: held.status.clone(),
    }
}

/// `minifactory note import`: each file of the last save of the notebook becomes a note,
/// the files already imported are left as they are, and a note left in its first status
/// by a run that stopped is completed.
pub(super) fn run(dry_run: bool) -> Result<Output> {
    let actor = Actor::from_env()?;
    require_human(actor, "note import")?;
    let store = crate::init::open()?;
    let Some(id) = notebook::find(&store)? else {
        return Err(Failure::new(
            WHAT,
            format!("no drive named {} exists", notebook::NAME),
            Some(format!("a human creates it: {}", notebook::CREATE)),
        )
        .into());
    };
    let role = role_of(actor);
    // The last save, read as `notebook` reads it.
    let drive = store
        .drive_read(id, role)
        .map_err(|err| notebook::failure(id, actor, &err))?;
    let saves = drive.history().len();
    let mut files = drive
        .files(saves)
        .map_err(|err| notebook::failure(id, actor, &err))?;
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let output = {
        // A dry run writes nothing, so it does not take the lock.
        let writer = if dry_run { None } else { Some(writer(&store)?) };
        // One time for the whole run: the old files carry none.
        let at = now();
        let held = held_by_path(&store, id)?;
        let mut met: BTreeMap<String, String> = BTreeMap::new();
        let mut lines = Vec::new();
        for (path, bytes) in &files {
            let outcome = match plan(path, bytes, id) {
                Err(reason) => Outcome::Skipped(reason),
                Ok(plan) => match met.get(&plan.notebook_id) {
                    Some(first) => Outcome::Skipped(format!(
                        "its id {} was already met in {first}",
                        plan.notebook_id
                    )),
                    None => {
                        met.insert(plan.notebook_id.clone(), path.clone());
                        import_file(writer.as_ref(), role, &plan, held.get(path), at)?
                    }
                },
            };
            lines.push(Line {
                path: path.clone(),
                outcome,
            });
        }
        report(id, dry_run, &lines)
    };
    // A dry run sent nothing and has nothing to send.
    Ok(if dry_run {
        output
    } else {
        crate::sync::unsent(output)
    })
}

#[cfg(test)]
mod tests;
