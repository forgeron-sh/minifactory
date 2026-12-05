//! What every command shows of an entity, whatever its type.

use std::borrow::Cow;

use minifactory_model::alert::Alert;
use minifactory_model::debt::Debt;

use crate::state::Store;
use minifactory_model::defect::Defect;
use minifactory_model::note::{NoteLink, NoteScope};
use minifactory_model::plain_note::Note;
use minifactory_model::risk::Risk;
use minifactory_model::trap::Trap;
use minifactory_model::{
    Decision, Drive, Ending, EntityId, EntityKind, FixSnapshot, Initiative, MilestoneSnapshot,
    MissionId, MissionSnapshot, NumberedId, Question, Session, SessionEnd, SessionId,
};
use minifactory_store::{StoreError, Stored};
use serde_json::{Value, json};

use crate::failure::Failure;
use crate::time::utc;

/// An entity type as the CLI shows it.
pub trait Shown: Stored {
    /// A session has no title of its own: its title is made from its fields.
    fn title(&self) -> Cow<'_, str>;
    /// The state name its snapshot writes, or that the reader computes for a session;
    /// `None` for a type without states.
    fn state(&self) -> Option<&'static str>;
    fn body(&self) -> Option<&str>;
}

impl Shown for MissionSnapshot {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.mission.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.state.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.mission.body)
    }
}

impl Shown for minifactory_model::product::Product {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed("Product")
    }
    fn state(&self) -> Option<&'static str> {
        None
    }
    fn body(&self) -> Option<&str> {
        None
    }
}

impl Shown for minifactory_model::research::Research {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.title)
    }
    /// Current or stale depends on the clock and on what changed, which a snapshot does
    /// not hold: `research list` says it.
    fn state(&self) -> Option<&'static str> {
        None
    }
    fn body(&self) -> Option<&str> {
        Some(&self.finding)
    }
}

impl Shown for minifactory_model::bench::Bench {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.state.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.problem)
    }
}

impl Shown for minifactory_model::architecture::Architecture {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed("Architecture")
    }
    fn state(&self) -> Option<&'static str> {
        None
    }
    fn body(&self) -> Option<&str> {
        None
    }
}

impl Shown for MilestoneSnapshot {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.milestone.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.state.name())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.milestone.body)
    }
}

impl Shown for FixSnapshot {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.item.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.state.name())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.item.body)
    }
}

impl Shown for Decision {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.body)
    }
}

impl Shown for Initiative {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    /// The goal: an initiative has no other text.
    fn body(&self) -> Option<&str> {
        Some(&self.goal)
    }
}

impl Shown for minifactory_model::Delivery {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.goal)
    }
}

impl Shown for minifactory_model::Ticket {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.base.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.base.body)
    }
}

impl Shown for minifactory_model::StrategicInitiative {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.why)
    }
}

impl Shown for Drive {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.name)
    }
    fn state(&self) -> Option<&'static str> {
        None
    }
    fn body(&self) -> Option<&str> {
        None
    }
}

impl Shown for Session {
    fn title(&self) -> Cow<'_, str> {
        Cow::Owned(format!("{} on {}", self.role, mission_word(self.mission)))
    }
    /// At the time of the call: `stale` is computed by the reader, never written.
    fn state(&self) -> Option<&'static str> {
        Some(Session::state(self, crate::write::now()).as_str())
    }
    fn body(&self) -> Option<&str> {
        None
    }
}

impl Shown for Question {
    /// Its first line: the rest of its text is its body.
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(self.first_line())
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.state().as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.text)
    }
}

impl Shown for Debt {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.base.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.base.body)
    }
}

impl Shown for Defect {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.base.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.base.body)
    }
}

impl Shown for Risk {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.base.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.base.body)
    }
}

impl Shown for Note {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.base.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.base.body)
    }
}

impl Shown for Trap {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.base.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.base.body)
    }
}

impl Shown for Alert {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.base.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.base.body)
    }
}

/// The plural a type is listed under.
pub const fn plural(kind: EntityKind) -> &'static str {
    match kind {
        EntityKind::Mission => "missions",
        EntityKind::Milestone => "milestones",
        EntityKind::Fix => "fixes",
        EntityKind::Decision => "decisions",
        EntityKind::Drive => "drives",
        EntityKind::Session => "sessions",
        EntityKind::Question => "questions",
        EntityKind::Debt => "debts",
        EntityKind::Defect => "defects",
        EntityKind::Risk => "risks",
        EntityKind::Note => "notes",
        EntityKind::Trap => "traps",
        EntityKind::Alert => "alerts",
        EntityKind::Initiative => "initiatives",
        EntityKind::Delivery => "deliveries",
        EntityKind::StrategicInitiative => "strategic-initiatives",
        EntityKind::Ticket => "tickets",
        EntityKind::Product => "products",
        EntityKind::Research => "research",
        EntityKind::Bench => "benches",
        EntityKind::Architecture => "architectures",
    }
}

/// One entity on one line, and as a JSON object.
#[derive(Debug, Clone)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub state: Option<&'static str>,
    /// What a type shows beyond its state, such as a drive's head and size: text at the
    /// end of its line, and fields of its JSON object.
    pub detail: Option<(String, serde_json::Map<String, Value>)>,
    /// The same detail for the plain form: positional fields in a fixed order per type,
    /// none of them empty or with a space (DEC-0043).
    pub fields: Vec<String>,
}

impl Row {
    pub fn of<S: Shown>(snapshot: &S) -> Self {
        Self {
            id: snapshot.id().to_string(),
            title: snapshot.title().into_owned(),
            state: snapshot.state(),
            detail: None,
            fields: Vec::new(),
        }
    }

    pub fn state_text(&self) -> &'static str {
        self.state.unwrap_or("-")
    }

    /// The plain form of a row: `<kind> <id> <state> <field>... <title>`, the title last
    /// (DEC-0043).
    pub fn plain_line(&self) -> String {
        let mut line = format!(
            "{} {} {}",
            crate::ui::kind_word(&self.id),
            self.id,
            self.state_text()
        );
        for field in &self.fields {
            line.push(' ');
            line.push_str(field);
        }
        line.push(' ');
        line.push_str(&self.title);
        line
    }

    /// The human form of a row: the identifier in its own column, the state with its
    /// glyph, the title, then what a type shows beyond its state, dimmed.
    pub fn human_line(&self, id_width: usize, state_width: usize) -> String {
        let line = format!(
            "{:<id_width$}  {}  {}",
            self.id,
            crate::ui::state_cell(self.state_text(), state_width),
            self.title
        );
        match &self.detail {
            Some((text, _)) => format!("{line}  {}", crate::ui::paint(crate::ui::Tone::Dim, text)),
            None => line,
        }
    }

    pub fn json(&self) -> Value {
        let mut value = json!({ "id": self.id, "title": self.title, "state": self.state });
        if let (Some((_, fields)), Value::Object(map)) = (&self.detail, &mut value) {
            map.extend(fields.clone());
        }
        value
    }
}

/// The human form of rows: aligned columns.
pub fn human_lines(rows: &[Row]) -> Vec<String> {
    let id_width = rows
        .iter()
        .map(|row| row.id.chars().count())
        .max()
        .unwrap_or(0);
    let state_width = rows
        .iter()
        .map(|row| crate::ui::state_width(row.state_text()))
        .max()
        .unwrap_or(0);
    rows.iter()
        .map(|row| row.human_line(id_width, state_width))
        .collect()
}

/// A drive's head and size, for its row and its `show`: never saved, saved, or a
/// content ref that cannot be read, which is shown and not a failure (NB-0021).
pub fn drive_detail(
    store: &Store,
    id: minifactory_model::DriveId,
) -> (String, serde_json::Map<String, Value>) {
    let mut fields = serde_json::Map::new();
    let read = store
        .drive_head(id)
        .and_then(|head| Ok((head, store.drive_size(id)?)));
    let text = match read {
        Ok((Some(head), Some(size))) => {
            fields.insert("head".to_owned(), json!(head.to_string()));
            fields.insert("files".to_owned(), json!(size.files));
            fields.insert("bytes".to_owned(), json!(size.bytes));
            format!("head {head}  {} files  {} bytes", size.files, size.bytes)
        }
        Ok((None, _) | (Some(_), None)) => {
            fields.insert("head".to_owned(), Value::Null);
            fields.insert("files".to_owned(), json!(0));
            fields.insert("bytes".to_owned(), json!(0));
            "never saved".to_owned()
        }
        Err(err) => {
            fields.insert("head".to_owned(), Value::Null);
            fields.insert("unreadable".to_owned(), json!(err.to_string()));
            format!("content unreadable: {err}")
        }
    };
    (text, fields)
}

/// A value as one plain field: `-` when empty, every run of whitespace one `_`.
pub fn field(value: &str) -> String {
    let words: Vec<&str> = value.split_whitespace().collect();
    if words.is_empty() {
        "-".to_owned()
    } else {
        words.join("_")
    }
}

/// The plain fields of a drive row, in order: `head files bytes`. The head is its first
/// seven characters; nothing is known of a drive never saved but that it has no files.
pub fn drive_fields(store: &Store, id: minifactory_model::DriveId) -> Vec<String> {
    match store
        .drive_head(id)
        .and_then(|head| Ok((head, store.drive_size(id)?)))
    {
        Ok((Some(head), Some(size))) => vec![
            field(&head.to_string().chars().take(7).collect::<String>()),
            size.files.to_string(),
            size.bytes.to_string(),
        ],
        Ok((None, _) | (Some(_), None)) => vec!["-".to_owned(), "0".to_owned(), "0".to_owned()],
        Err(_) => vec!["-".to_owned(), "-".to_owned(), "-".to_owned()],
    }
}

/// The plain fields of a session row, in order:
/// `mission role host started heartbeat interval ended how`. `ended` is when it ended or
/// was lost, and `how` the way it ended (`exited_0`, `lost`); both `-` while it runs.
/// The steward's session is bound to the project, the word the CLI prints for a question
/// that has no mission.
pub fn mission_word(mission: Option<MissionId>) -> String {
    mission.map_or_else(|| "project".to_owned(), |mission| mission.to_string())
}

pub fn session_fields(session: &Session) -> Vec<String> {
    let (ended, how) = match session.end {
        Some(SessionEnd::Ended { at, .. }) => (utc(at), session_words(session)),
        Some(SessionEnd::Lost { at }) => (utc(at), "lost".to_owned()),
        None => ("-".to_owned(), "-".to_owned()),
    };
    vec![
        mission_word(session.mission),
        session.role.as_str().to_owned(),
        field(&session.host),
        utc(session.started_at),
        utc(session.last_heartbeat),
        session.interval_seconds.to_string(),
        ended,
        field(&how),
    ]
}

/// A question's session in a row: its identifier, or `-` for the human.
pub fn session_word(session: Option<SessionId>) -> String {
    session.map_or_else(|| "-".to_owned(), |id| id.to_string())
}

/// The plain fields of a question row, in order: `mission session role asked options
/// answered`, the options as their number and `answered` as a time or `-`.
pub fn question_fields(question: &Question) -> Vec<String> {
    vec![
        crate::note::scope_text(question.scope()),
        session_word(question.session),
        question.role.as_str().to_owned(),
        utc(question.asked_at),
        question.options.len().to_string(),
        question
            .answer
            .as_ref()
            .map_or_else(|| "-".to_owned(), |answer| utc(answer.at)),
    ]
}

/// A session's mission, role, host and times, for its row, its `show` and its board:
/// times as text in UTC, and as Unix seconds in JSON like the snapshot.
pub fn session_detail(session: &Session) -> (String, serde_json::Map<String, Value>) {
    let mut fields = serde_json::Map::new();
    fields.insert(
        "mission".to_owned(),
        json!(session.mission.map(|mission| mission.to_string())),
    );
    fields.insert("role".to_owned(), json!(session.role.as_str()));
    fields.insert("host".to_owned(), json!(session.host));
    fields.insert(
        "started_at".to_owned(),
        json!(session.started_at.as_unix_seconds()),
    );
    fields.insert(
        "last_heartbeat".to_owned(),
        json!(session.last_heartbeat.as_unix_seconds()),
    );
    fields.insert(
        "interval_seconds".to_owned(),
        json!(session.interval_seconds),
    );
    fields.insert("end".to_owned(), json!(session.end));
    let mut text = format!(
        "host {}  started {}  heartbeat {}",
        session.host,
        utc(session.started_at),
        utc(session.last_heartbeat)
    );
    match session.end {
        Some(SessionEnd::Ended { at, how }) => {
            let how = match how {
                Ending::Exited { code } => format!("exited {code}"),
                Ending::TimedOut => "timed out".to_owned(),
                Ending::Interrupted => "interrupted".to_owned(),
                Ending::Waiting => "waiting for an answer".to_owned(),
                Ending::Failed => "failed to launch or wait".to_owned(),
            };
            text.push_str(&format!("  ended {}  {how}", utc(at)));
        }
        Some(SessionEnd::Lost { at }) => text.push_str(&format!("  lost {}", utc(at))),
        None => {}
    }
    (text, fields)
}

/// How a session stands, in words for the plain form: `running`, `stale`, or how it ended.
pub fn session_words(session: &Session) -> String {
    match session.end {
        Some(SessionEnd::Ended { how, .. }) => match how {
            Ending::Exited { code } => format!("exited {code}"),
            Ending::TimedOut => "timed-out".to_owned(),
            Ending::Interrupted => "interrupted".to_owned(),
            Ending::Waiting => "waiting".to_owned(),
            Ending::Failed => "failed".to_owned(),
        },
        Some(SessionEnd::Lost { .. }) => "lost".to_owned(),
        None => Session::state(session, crate::write::now())
            .as_str()
            .to_owned(),
    }
}

/// A question's mission, session, role, options, answer, `blocking` and links that are
/// no entity, for its row and its `show`: times as text in UTC, and as Unix seconds in JSON
/// like the snapshot. The entities it links to are `link` lines of `show`, as for a note.
pub fn question_detail(question: &Question) -> (String, serde_json::Map<String, Value>) {
    let mut fields = serde_json::Map::new();
    // Only a mission scope has a mission, and only an agent's question has a session: the
    // fields say null where there is none, as `question ask --json` does. `scope` below
    // says where the question is asked.
    let mission = match question.scope() {
        NoteScope::Mission(mission) => json!(mission.to_string()),
        NoteScope::Project | NoteScope::Initiative(_) => Value::Null,
    };
    fields.insert("mission".to_owned(), mission);
    fields.insert(
        "session".to_owned(),
        question
            .session
            .map_or(Value::Null, |session| json!(session.to_string())),
    );
    fields.insert("role".to_owned(), json!(question.role.as_str()));
    fields.insert("text".to_owned(), json!(question.text));
    fields.insert("options".to_owned(), json!(question.options));
    fields.insert(
        "asked_at".to_owned(),
        json!(question.asked_at.as_unix_seconds()),
    );
    fields.insert(
        "answer".to_owned(),
        question.answer.as_ref().map_or(
            Value::Null,
            |answer| json!({ "text": answer.text, "at": answer.at.as_unix_seconds() }),
        ),
    );
    fields.insert("blocking".to_owned(), json!(question.blocking));
    fields.insert(
        "scope".to_owned(),
        json!(crate::note::scope_text(question.scope())),
    );
    let paths = paths_of(question);
    if !paths.is_empty() {
        fields.insert("paths".to_owned(), json!(paths));
    }
    let mut text = format!(
        "mission {}  session {}  role {}  asked {}  options {}  blocking {}",
        crate::note::scope_text(question.scope()),
        session_word(question.session),
        question.role,
        utc(question.asked_at),
        question.options.len(),
        question.blocking
    );
    if let Some(answer) = &question.answer {
        text.push_str(&format!("  answered {}", utc(answer.at)));
    }
    (text, fields)
}

/// The links of a question that are no entity: a file at a commit, a path of a drive.
fn paths_of(question: &Question) -> Vec<String> {
    question
        .links
        .iter()
        .filter(|link| !matches!(link, NoteLink::Entity(_)))
        .map(ToString::to_string)
        .collect()
}

/// A question as `show` prints it: who asked, the options numbered from 1 as the human
/// may name them, and the answer.
pub fn question_lines(question: &Question) -> String {
    let mut lines = vec![format!(
        "session: {}  role {}  mission {}  blocking {}  asked {}",
        session_word(question.session),
        question.role,
        crate::note::scope_text(question.scope()),
        question.blocking,
        utc(question.asked_at)
    )];
    lines.extend(
        paths_of(question)
            .into_iter()
            .map(|path| format!("path {path}")),
    );
    if question.options.is_empty() {
        lines.push("options: none".to_owned());
    } else {
        lines.push("options:".to_owned());
        lines.extend(
            question
                .options
                .iter()
                .enumerate()
                .map(|(index, option)| format!("  {}. {option}", index + 1)),
        );
    }
    match &question.answer {
        None => lines.push("answer: none".to_owned()),
        Some(answer) => {
            let mut text = answer.text.lines();
            lines.push(format!(
                "answer: {}  at {}",
                text.next().unwrap_or_default(),
                utc(answer.at)
            ));
            lines.extend(text.map(|line| format!("  {line}")));
        }
    }
    lines.join("\n")
}

/// A model identifier, or a failure that names the input and the command to find one.
pub fn parse<I: NumberedId>(input: &str, kind: EntityKind) -> Result<I, Failure> {
    input.parse::<I>().map_err(|err| {
        Failure::new(
            format!("cannot read identifier {input:?}"),
            err,
            Some(format!(
                "give a {kind} identifier such as {}; minifactory list {}",
                I::from_number(1),
                plural(kind)
            )),
        )
        .usage_error()
    })
}

/// Any entity's identifier.
pub fn parse_any(input: &str) -> Result<EntityId, Failure> {
    input.parse::<EntityId>().map_err(|err| {
        Failure::new(
            format!("cannot read identifier {input:?}"),
            err,
            Some("give an identifier such as MIS-0001; minifactory list missions".to_owned()),
        )
        .usage_error()
    })
}

/// The command that lists the entities of `kind`: `list` for the eight kinds it takes, and
/// `notes` by type for the six note types, which `list` does not read (DEC-0053).
pub(crate) fn list_command(kind: EntityKind) -> String {
    match kind {
        EntityKind::Debt
        | EntityKind::Defect
        | EntityKind::Risk
        | EntityKind::Note
        | EntityKind::Trap
        | EntityKind::Alert => format!("minifactory notes --type {kind}"),
        EntityKind::Mission
        | EntityKind::Milestone
        | EntityKind::Fix
        | EntityKind::Decision
        | EntityKind::Drive
        | EntityKind::Session
        | EntityKind::Question
        | EntityKind::Initiative
        | EntityKind::Delivery
        | EntityKind::StrategicInitiative
        | EntityKind::Ticket
        | EntityKind::Product
        | EntityKind::Research
        | EntityKind::Bench
        | EntityKind::Architecture => format!("minifactory list {}", plural(kind)),
    }
}

/// The failure for an identifier that names nothing.
pub fn missing(id: &dyn std::fmt::Display, kind: EntityKind) -> Failure {
    Failure::new(
        format!("cannot read {id}"),
        "it does not exist in this repository",
        Some(list_command(kind)),
    )
}

/// An entity read from its ref, or the failure that says why it cannot be.
pub fn read<S: Shown>(store: &Store, id: S::Id) -> Result<S, Failure> {
    match store.read::<S>(id) {
        Ok(Some(entry)) => Ok(entry.snapshot),
        Ok(None) => Err(missing(&id, <S::Id as NumberedId>::KIND)),
        Err(err) => Err(unreadable(&id, &err)),
    }
}

pub fn unreadable(id: &dyn std::fmt::Display, err: &StoreError) -> Failure {
    Failure::store(format!("cannot read {id}"), err)
}
