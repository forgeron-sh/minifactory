//! The read commands: `list`, `show` and `log`. None of them writes.

use anyhow::Result;
use minifactory_model::{
    Decision, DecisionId, Drive, DriveId, EntityId, EntityKind, FixId, FixSnapshot, MilestoneId,
    MilestoneSnapshot, MissionId, MissionSnapshot, NumberedId, Question, QuestionId, Session,
    SessionId, parse_state,
};
use minifactory_store::{Logged, RecordOf, Store, StoreError};
use serde_json::{Value, json};

use crate::actor::Actor;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown::{self, Row, Shown, plural};
use crate::time::utc;

// list

/// What `list` keeps: the entities in one state, and those linked to one mission.
#[derive(Clone, Copy)]
struct Filters {
    state: Option<&'static str>,
    mission: Option<MissionId>,
}

/// Whether entities of `kind` are linked to a mission, and so can be listed by it.
const fn links_to_mission(kind: EntityKind) -> bool {
    match kind {
        EntityKind::Milestone | EntityKind::Fix | EntityKind::Session | EntityKind::Question => {
            true
        }
        EntityKind::Mission | EntityKind::Decision | EntityKind::Drive => false,
    }
}

/// The filters of `--state` and `--mission`, checked against the type.
fn filters(
    kind: EntityKind,
    state: Option<&str>,
    mission: Option<&str>,
) -> Result<Filters, Failure> {
    let states = minifactory_model::state_names(kind).join("|");
    let list = plural(kind);
    let state = match state {
        None => None,
        Some(value) => Some(parse_state(kind, value).map_err(|err| {
            Failure::new(
                format!("cannot filter {list} by state {value:?}"),
                err,
                Some(format!("minifactory list {list} --state <{states}>")),
            )
        })?),
    };
    let mission = match mission {
        None => None,
        Some(value) if links_to_mission(kind) => {
            Some(value.parse::<MissionId>().map_err(|err| {
                Failure::new(
                    format!("cannot filter {list} by mission {value:?}"),
                    err,
                    Some(format!("minifactory list {list} --mission <MIS-ID>")),
                )
            })?)
        }
        Some(value) => {
            return Err(Failure::new(
                format!("cannot filter {list} by mission {value:?}"),
                format!("{list} are not linked to a mission"),
                Some(format!("minifactory list {list} --state <{states}>")),
            ));
        }
    };
    Ok(Filters { state, mission })
}

/// Every entity of one kind, read, and the refs that could not be.
pub(crate) struct Listed<S> {
    /// In identifier order.
    pub(crate) snapshots: Vec<S>,
    /// A ref the store skips, or an entity it cannot read: reference and reason.
    pub(crate) strays: Vec<(String, String)>,
}

/// Reads every entity of one kind: a stray is collected, never a failure.
pub(crate) fn listed<S: Shown>(store: &Store) -> Result<Listed<S>, Failure> {
    let kind = <S::Id as NumberedId>::KIND;
    let listing = store
        .list::<S::Id>()
        .map_err(|err| Failure::store(format!("cannot list {}", plural(kind)), &err))?;
    let mut snapshots = Vec::new();
    let mut strays: Vec<(String, String)> = listing
        .strays
        .iter()
        .map(|stray| {
            (
                stray.reference.clone(),
                shown::stray_reason(stray.reason).to_owned(),
            )
        })
        .collect();
    for id in listing.ids {
        match store.read::<S>(id) {
            Ok(Some(entry)) => snapshots.push(entry.snapshot),
            // Removed since it was listed.
            Ok(None) => {}
            Err(err) if err.is_about_content() => {
                strays.push((minifactory_store::layout::ref_of(id), err.to_string()));
            }
            Err(err) => return Err(shown::unreadable(&id, &err)),
        }
    }
    Ok(Listed { snapshots, strays })
}

/// The rows of one kind that `filters` keep, and its strays. `mission_of` is the
/// mission an entity is linked to, none for a type that has no link.
fn listed_rows<S: Shown>(
    store: &Store,
    filters: Filters,
    mission_of: impl Fn(&S) -> Option<MissionId>,
) -> Result<Listed<Row>, Failure> {
    let Listed { snapshots, strays } = listed::<S>(store)?;
    Ok(Listed {
        snapshots: snapshots
            .iter()
            .filter(|snapshot| {
                filters
                    .mission
                    .is_none_or(|mission| mission_of(snapshot) == Some(mission))
            })
            .map(Row::of)
            .filter(|row| filters.state.is_none_or(|state| row.state == Some(state)))
            .collect(),
        strays,
    })
}

/// The missions that have no drive of their own, in identifier order. One that cannot
/// be read is left to the listing, which reports it.
fn without_drive(store: &Store) -> Result<Vec<MissionId>, Failure> {
    let listing = store
        .list::<MissionId>()
        .map_err(|err| Failure::store("cannot list missions", &err))?;
    let mut found = Vec::new();
    for id in listing.ids {
        if let Ok(Some(entry)) = store.read::<MissionSnapshot>(id)
            && entry.snapshot.mission.drive.is_none()
        {
            found.push(id);
        }
    }
    Ok(found)
}

pub fn list(
    kind: EntityKind,
    state: Option<&str>,
    mission: Option<&str>,
    json: bool,
) -> Result<Output> {
    let filters = filters(kind, state, mission)?;
    let store = crate::init::open()?;
    let Listed {
        snapshots: rows,
        strays,
    } = match kind {
        EntityKind::Mission => listed_rows::<MissionSnapshot>(&store, filters, |_| None)?,
        EntityKind::Milestone => listed_rows::<MilestoneSnapshot>(&store, filters, |snapshot| {
            Some(snapshot.milestone.mission)
        })?,
        EntityKind::Fix => {
            listed_rows::<FixSnapshot>(&store, filters, |snapshot| Some(snapshot.item.mission))?
        }
        EntityKind::Decision => listed_rows::<Decision>(&store, filters, |_| None)?,
        EntityKind::Drive => listed_rows::<Drive>(&store, filters, |_| None)?,
        EntityKind::Session => {
            listed_rows::<Session>(&store, filters, |snapshot| Some(snapshot.mission))?
        }
        EntityKind::Question => {
            listed_rows::<Question>(&store, filters, |snapshot| Some(snapshot.mission))?
        }
    };
    let mut rows: Vec<Row> = rows;
    let mut strays = strays;
    match kind {
        EntityKind::Drive => {
            for row in &mut rows {
                if let Ok(id) = row.id.parse::<DriveId>() {
                    row.detail = Some(shown::drive_detail(&store, id));
                }
            }
            // Content refs that cannot be restored are reported, not a failure.
            let contents = store
                .verify_contents()
                .map_err(|err| Failure::store("cannot list drives", &err))?;
            strays.extend(
                contents
                    .into_iter()
                    .map(|flag| (flag.reference, flag.reason)),
            );
        }
        EntityKind::Session => {
            for row in &mut rows {
                if let Ok(id) = row.id.parse::<SessionId>()
                    && let Ok(Some(entry)) = store.read::<Session>(id)
                {
                    row.detail = Some(shown::session_detail(&entry.snapshot));
                }
            }
        }
        EntityKind::Question => {
            let mut kept = Vec::new();
            for mut row in rows {
                let Ok(id) = row.id.parse::<QuestionId>() else {
                    continue;
                };
                let Ok(Some(entry)) = store.read::<Question>(id) else {
                    continue;
                };
                row.detail = Some(shown::question_detail(&entry.snapshot));
                kept.push(row);
            }
            rows = kept;
        }
        EntityKind::Mission | EntityKind::Milestone | EntityKind::Fix | EntityKind::Decision => {}
    }
    let mut text: Vec<String> = rows.iter().map(Row::line).collect();
    if rows.is_empty() {
        text.push(format!("no {}", plural(kind)));
    }
    // What is said beside the entities: strays, and what a half-made or older entity lacks.
    let mut notes: Vec<String> = strays
        .iter()
        .map(|(reference, reason)| format!("stray {reference}: {reason}"))
        .collect();
    // Milestones are created before their mission, so a creation that stopped half way
    // leaves some whose mission does not exist yet.
    let orphans = match kind {
        EntityKind::Milestone => crate::mission::orphans(&store)
            .map_err(|err| Failure::store("cannot list milestones", &err))?,
        EntityKind::Mission
        | EntityKind::Fix
        | EntityKind::Decision
        | EntityKind::Drive
        | EntityKind::Session
        | EntityKind::Question => Vec::new(),
    };
    // A mission created before missions had drives has none: reported, never refused.
    let without_drive: Vec<MissionId> = match kind {
        EntityKind::Mission => without_drive(&store)?
            .into_iter()
            .filter(|id| rows.iter().any(|row| row.id == id.to_string()))
            .collect(),
        EntityKind::Milestone
        | EntityKind::Fix
        | EntityKind::Decision
        | EntityKind::Drive
        | EntityKind::Session
        | EntityKind::Question => Vec::new(),
    };
    notes.extend(
        without_drive
            .iter()
            .map(|id| format!("no drive {id}: it was created before missions had their own")),
    );
    notes.extend(orphans.iter().map(|orphan| {
        format!(
            "orphan {}: its mission {} does not exist yet; minifactory mission new --from <plan> with the same plan finishes the creation",
            orphan.milestone.milestone.id,
            orphan.mission()
        )
    }));
    let entities: Vec<Value> = rows.iter().map(Row::json).collect();
    if json {
        // The entities are the result, one object each; the notes are stderr's.
        let mut output = Output::new(Vec::new(), json!({ "entities": entities.clone() }))
            .with_json_lines(entities);
        for note in notes {
            output.warn(note);
        }
        return Ok(output);
    }
    text.extend(notes);
    Ok(Output::new(text, json!({ "entities": entities })))
}

// show

/// An entity another one links to, and how.
struct Link {
    relation: &'static str,
    row: Row,
}

impl Link {
    fn line(&self) -> String {
        format!("  {:<10} {}", self.relation, self.row.line())
    }

    fn json(&self) -> Value {
        json!({
            "relation": self.relation,
            "id": self.row.id,
            "title": self.row.title,
            "state": self.row.state,
        })
    }
}

/// A linked entity, or a row that says it is missing or unreadable: a show never fails
/// on what it links to.
fn link<S: Shown>(store: &Store, relation: &'static str, id: S::Id) -> Link {
    let row = match store.read::<S>(id) {
        Ok(Some(entry)) => Row::of(&entry.snapshot),
        Ok(None) => Row {
            id: id.to_string(),
            title: String::new(),
            state: Some("missing"),
            detail: None,
        },
        Err(_) => Row {
            id: id.to_string(),
            title: String::new(),
            state: Some("unreadable"),
            detail: None,
        },
    };
    Link { relation, row }
}

fn links_of_mission(store: &Store, snapshot: &MissionSnapshot) -> Result<Vec<Link>, Failure> {
    let mission = &snapshot.mission;
    let mut links: Vec<Link> = mission
        .milestones
        .iter()
        .map(|id| link::<MilestoneSnapshot>(store, "milestone", *id))
        .collect();
    let fixes = store.fixes_of(mission.id).map_err(|err| {
        Failure::store(format!("cannot read the fix items of {}", mission.id), &err)
    })?;
    links.extend(fixes.iter().map(|fix| Link {
        relation: "fix item",
        row: Row::of(&fix.snapshot),
    }));
    links.extend(
        mission
            .decided
            .iter()
            .map(|id| link::<Decision>(store, "decided", *id)),
    );
    links.extend(
        mission
            .drives
            .iter()
            .map(|id| link::<Drive>(store, "drive", *id)),
    );
    Ok(links)
}

fn shown<S: Shown>(
    store: &Store,
    id: S::Id,
    links: impl FnOnce(&Store, &S) -> Result<Vec<Link>, Failure>,
    detail: impl FnOnce(&Store, &S) -> Option<(String, serde_json::Map<String, Value>)>,
) -> Result<Output> {
    let snapshot = shown::read::<S>(store, id)?;
    let links = links(store, &snapshot)?;
    let kind = <S::Id as NumberedId>::KIND;
    let row = Row::of(&snapshot);
    let mut text = vec![
        format!("{}  {}  {}", row.id, kind, row.state_text()),
        format!("title: {}", row.title),
    ];
    // The detail's line comes with its own label.
    let detail = detail(store, &snapshot);
    if let Some((line, _)) = &detail {
        text.push(line.clone());
    }
    if let Some(body) = snapshot.body().filter(|body| !body.is_empty()) {
        text.push(String::new());
        text.extend(body.lines().map(str::to_owned));
    }
    if !links.is_empty() {
        text.push(String::new());
        text.push("links:".to_owned());
        text.extend(links.iter().map(Link::line));
    }
    let snapshot_json = serde_json::to_value(&snapshot)
        .map_err(|err| Failure::new(format!("cannot print {id}"), err, None))?;
    let mut output = Output::new(
        text,
        json!({
            "id": row.id,
            "kind": kind.as_str(),
            "title": row.title,
            "state": row.state,
            "body": snapshot.body(),
            "snapshot": snapshot_json,
            "links": links.iter().map(Link::json).collect::<Vec<_>>(),
        }),
    );
    if let Some((_, fields)) = detail {
        for (key, value) in fields {
            output.insert(&key, value);
        }
    }
    Ok(output)
}

/// A mission's touches, as `show` prints them: always, so a mission without any says so.
fn touches(snapshot: &MissionSnapshot) -> (String, serde_json::Map<String, Value>) {
    let touches = &snapshot.mission.touches;
    let line = if touches.is_empty() {
        "none".to_owned()
    } else {
        touches.join(", ")
    };
    let mut fields = serde_json::Map::new();
    fields.insert("touches".to_owned(), json!(touches));
    (format!("touches: {line}"), fields)
}

/// A mission's lane, difficulty and model, as `show` prints them (DEC-0029): each `none`
/// in the text and `null` in JSON when a mission created before them lacks it.
fn mission_fields(snapshot: &MissionSnapshot) -> (String, serde_json::Map<String, Value>) {
    let mission = &snapshot.mission;
    let word = |value: Option<String>| value.unwrap_or_else(|| "none".to_owned());
    let line = format!(
        "lane: {}, difficulty: {}, model: {}",
        word(mission.lane.map(|lane| lane.to_string())),
        word(mission.difficulty.map(|difficulty| difficulty.to_string())),
        word(mission.model.as_ref().map(ToString::to_string)),
    );
    let mut fields = serde_json::Map::new();
    fields.insert("lane".to_owned(), json!(mission.lane));
    fields.insert("difficulty".to_owned(), json!(mission.difficulty));
    fields.insert("model".to_owned(), json!(mission.model));
    (line, fields)
}

/// `show`, over the store of the current directory.
pub fn show(input: &str) -> Result<Output> {
    let store = crate::init::open()?;
    show_in(&store, input)
}

/// `show`, over `store`.
pub fn show_in(store: &Store, input: &str) -> Result<Output> {
    let id = shown::parse_any(input)?;
    match id {
        EntityId::Mission(id) => {
            let entity = shown::<MissionSnapshot>(store, id, links_of_mission, |_, snapshot| {
                let (touches_line, mut fields) = touches(snapshot);
                let (fields_line, more) = mission_fields(snapshot);
                fields.extend(more);
                Some((format!("{touches_line}\n{fields_line}"), fields))
            })?;
            let board = board_in(store, &id.to_string())?;
            Ok(board_then_entity(board, &entity))
        }
        EntityId::Milestone(id) => shown::<MilestoneSnapshot>(
            store,
            id,
            |store, snapshot| {
                Ok(vec![link::<MissionSnapshot>(
                    store,
                    "mission",
                    snapshot.milestone.mission,
                )])
            },
            |_, _| None,
        ),
        EntityId::Fix(id) => shown::<FixSnapshot>(
            store,
            id,
            |store, snapshot| {
                Ok(vec![link::<MissionSnapshot>(
                    store,
                    "mission",
                    snapshot.item.mission,
                )])
            },
            |_, _| None,
        ),
        EntityId::Decision(id) => shown::<Decision>(store, id, |_, _| Ok(Vec::new()), |_, _| None),
        EntityId::Drive(id) => shown::<Drive>(
            store,
            id,
            |_, _| Ok(Vec::new()),
            |store, drive| {
                let (line, mut fields) = shown::drive_detail(store, id);
                let caps = drive.caps();
                fields.insert("caps".to_owned(), crate::drive::caps_json(caps));
                Some((
                    format!("content: {line}; caps: {}", crate::drive::caps_text(caps)),
                    fields,
                ))
            },
        ),
        EntityId::Session(id) => shown::<Session>(
            store,
            id,
            |store, snapshot| {
                Ok(vec![link::<MissionSnapshot>(
                    store,
                    "mission",
                    snapshot.mission,
                )])
            },
            |_, snapshot| {
                let (line, fields) = shown::session_detail(snapshot);
                Some((format!("session: {line}"), fields))
            },
        ),
        EntityId::Question(id) => shown::<Question>(
            store,
            id,
            |store, snapshot| {
                Ok(vec![
                    link::<MissionSnapshot>(store, "mission", snapshot.mission),
                    link::<Session>(store, "session", snapshot.session),
                ])
            },
            |_, snapshot| {
                let (_, fields) = shown::question_detail(snapshot);
                Some((shown::question_lines(snapshot), fields))
            },
        ),
    }
}

// log

/// One event of one entity, as `log` prints it.
struct Event {
    id: String,
    logged: Logged<Value>,
}

impl Event {
    /// The name of the record: `created`, or the variant of the model's event.
    fn name(&self) -> String {
        let Value::Object(record) = &self.logged.record else {
            return "record".to_owned();
        };
        if record.contains_key("created") {
            return "created".to_owned();
        }
        match record.get("event") {
            Some(Value::Object(event)) => event.keys().next().cloned(),
            Some(Value::String(name)) => Some(name.clone()),
            // serde_json's enum, not one of this project's.
            _ => None,
        }
        .unwrap_or_else(|| "event".to_owned())
    }

    /// Who wrote the commit, as `Actor` displays it, or `unknown` when it names none.
    fn actor(&self) -> String {
        self.logged.actor.map_or_else(
            || "unknown".to_owned(),
            |role| Actor::from(role).to_string(),
        )
    }

    fn line(&self) -> String {
        format!(
            "{}  {}  {:<20} {}  {}",
            utc(self.logged.at),
            self.id,
            self.name(),
            self.logged.head,
            self.actor()
        )
    }

    /// The findings a `not valid` verdict kept after the last round (DEC-0032), for the
    /// human who decides: one line with the title, then the body indented. Every other
    /// event has none.
    fn finding_lines(&self) -> Vec<String> {
        let findings = self
            .logged
            .record
            .pointer("/event/verdict/findings")
            .and_then(Value::as_array);
        let mut lines = Vec::new();
        for (number, finding) in findings.into_iter().flatten().enumerate() {
            let text = |key| finding.get(key).and_then(Value::as_str).unwrap_or_default();
            lines.push(format!("  finding {}: {}", number + 1, text("title")));
            lines.extend(text("body").lines().map(|line| format!("    {line}")));
        }
        lines
    }

    fn json(&self) -> Value {
        json!({
            "id": self.id,
            "at": self.logged.at.as_unix_seconds(),
            "head": self.logged.head.to_string(),
            "event": self.name(),
            "actor": self.logged.actor.map(|role| Actor::from(role).to_string()),
            "record": self.logged.record,
        })
    }
}

fn events_of<S: Shown>(store: &Store, id: S::Id) -> Result<Vec<Event>, Failure> {
    let logged = store
        .log::<S>(id)
        .map_err(|err| shown::unreadable(&id, &err))?;
    logged
        .into_iter()
        .map(|logged: Logged<RecordOf<S>>| {
            let record = serde_json::to_value(&logged.record)
                .map_err(|err| Failure::new(format!("cannot print {id}"), err, None))?;
            Ok(Event {
                id: id.to_string(),
                logged: Logged {
                    head: logged.head,
                    at: logged.at,
                    record,
                    actor: logged.actor,
                },
            })
        })
        .collect()
}

fn events_of_any(store: &Store, id: EntityId) -> Result<Vec<Event>, Failure> {
    match id {
        EntityId::Mission(id) => events_of::<MissionSnapshot>(store, id),
        EntityId::Milestone(id) => events_of::<MilestoneSnapshot>(store, id),
        EntityId::Fix(id) => events_of::<FixSnapshot>(store, id),
        EntityId::Decision(id) => events_of::<Decision>(store, id),
        EntityId::Drive(id) => events_of::<Drive>(store, id),
        EntityId::Session(id) => events_of::<Session>(store, id),
        EntityId::Question(id) => events_of::<Question>(store, id),
    }
}

/// Every entity of every type, skipping the refs the store skips.
fn every_entity(store: &Store) -> Result<Vec<EntityId>, Failure> {
    fn ids<I: NumberedId>(
        store: &Store,
        entity: fn(I) -> EntityId,
    ) -> Result<Vec<EntityId>, Failure> {
        store
            .list::<I>()
            .map(|listing| listing.ids.into_iter().map(entity).collect())
            .map_err(|err| Failure::store(format!("cannot list {}", plural(I::KIND)), &err))
    }
    let mut all = ids::<MissionId>(store, EntityId::Mission)?;
    all.extend(ids::<MilestoneId>(store, EntityId::Milestone)?);
    all.extend(ids::<FixId>(store, EntityId::Fix)?);
    all.extend(ids::<DecisionId>(store, EntityId::Decision)?);
    all.extend(ids::<DriveId>(store, EntityId::Drive)?);
    all.extend(ids::<SessionId>(store, EntityId::Session)?);
    all.extend(ids::<QuestionId>(store, EntityId::Question)?);
    Ok(all)
}

pub fn log(input: Option<&str>) -> Result<Output> {
    let one = input.map(shown::parse_any).transpose()?;
    let store = crate::init::open()?;
    let events = match one {
        Some(id) => {
            let events = events_of_any(&store, id)?;
            if events.is_empty() {
                return Err(shown::missing(&id, id.kind()).into());
            }
            events
        }
        None => {
            let mut events = Vec::new();
            for id in every_entity(&store)? {
                events.extend(events_of_any(&store, id)?);
            }
            // Stable: within one entity, its own order stays.
            events.sort_by_key(|event| event.logged.at);
            events
        }
    };
    let mut text: Vec<String> = events
        .iter()
        .flat_map(|event| std::iter::once(event.line()).chain(event.finding_lines()))
        .collect();
    if events.is_empty() {
        text.push("no events".to_owned());
    }
    Ok(Output::new(
        text,
        Value::Array(events.iter().map(Event::json).collect()),
    ))
}

// board

/// The sessions of a mission, in identifier order, each with its state now. One that
/// cannot be read is left to `list sessions`, which reports it.
fn sessions_of(store: &Store, mission: MissionId) -> Result<Vec<Row>, Failure> {
    let listing = store
        .list::<SessionId>()
        .map_err(|err| Failure::store("cannot list sessions", &err))?;
    let mut rows = Vec::new();
    for id in listing.ids {
        if let Ok(Some(entry)) = store.read::<Session>(id)
            && entry.snapshot.mission == mission
        {
            let mut row = Row::of(&entry.snapshot);
            row.detail = Some(shown::session_detail(&entry.snapshot));
            rows.push(row);
        }
    }
    Ok(rows)
}

/// A session on its mission's board: what runs there, by whom and where.
fn session_line(row: &Row) -> String {
    let role = row
        .detail
        .as_ref()
        .and_then(|(_, fields)| fields.get("role"))
        .and_then(Value::as_str)
        .unwrap_or("-");
    let detail = row.detail.as_ref().map_or("", |(text, _)| text.as_str());
    format!("  {}  {:<8} {:<9} {detail}", row.id, row.state_text(), role)
}

/// The questions asked on a mission, in identifier order. One that cannot be read is
/// left to `list questions`, which reports it.
fn questions_of(store: &Store, mission: MissionId) -> Result<Vec<Row>, Failure> {
    let listing = store
        .list::<QuestionId>()
        .map_err(|err| Failure::store("cannot list questions", &err))?;
    let mut rows = Vec::new();
    for id in listing.ids {
        if let Ok(Some(entry)) = store.read::<Question>(id)
            && entry.snapshot.mission == mission
        {
            rows.push(Row::of(&entry.snapshot));
        }
    }
    Ok(rows)
}

/// What `show` prints for a mission: its board, as it is, then what `show` printed of the
/// mission before (its fields, its body and its links), which the board does not hold.
/// An agent reads the objective and the checklist of its mission there.
fn board_then_entity(board: Output, entity: &Output) -> Output {
    let mut text = board.lines().to_vec();
    text.extend(entity.lines().iter().skip(1).cloned());
    let mut value = board.value().clone();
    if let (Value::Object(map), Value::Object(more)) = (&mut value, entity.value()) {
        for (key, field) in more {
            map.entry(key.clone()).or_insert_with(|| field.clone());
        }
    }
    Output::new(text, value)
}

/// The board of a mission, over `store`: what `show` prints first for a mission.
pub fn board_in(store: &Store, input: &str) -> Result<Output> {
    let id: MissionId = shown::parse(input, EntityKind::Mission)?;
    let read = store.read_board(id).map_err(|err| match err {
        StoreError::Missing { .. } => shown::missing(&id, EntityKind::Mission),
        StoreError::Git { .. }
        | StoreError::Corrupt { .. }
        | StoreError::Invalid { .. }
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
        | StoreError::WrongRecord { .. }
        | StoreError::Unhashable { .. }
        | StoreError::UnreadableItem { .. }
        | StoreError::NoRepository { .. }
        | StoreError::NotARemote { .. }
        | StoreError::DriveRefused { .. }
        | StoreError::DriveContent { .. }
        | StoreError::DriveMoved { .. }
        | StoreError::DriveFolder { .. }
        | StoreError::NoSuchSave { .. }
        | StoreError::DriveCleaned { .. }
        | StoreError::NotCleanable(_)
        | StoreError::CleanNotPushed { .. } => Failure::new(
            format!("cannot read the board of {id}"),
            &err,
            Some(format!("minifactory show {id}, then minifactory log {id}")),
        ),
    })?;
    let board = read.board();
    let mission = board.mission();
    let head = Row::of(mission);
    let drive = mission.mission.drive.map(|drive| drive.to_string());
    let mut text = vec![format!(
        "{}  {}  round {}  drive {}  {}",
        head.id,
        head.state_text(),
        mission.round,
        drive.as_deref().unwrap_or("none"),
        head.title
    )];
    let milestones: Vec<(u32, Row)> = board
        .milestones()
        .iter()
        .map(|m| (m.milestone.position.get(), Row::of(m)))
        .collect();
    text.extend(
        milestones
            .iter()
            .map(|(position, row)| format!("  {position}  {}", row.line())),
    );
    let mut rounds: Vec<(u8, Vec<Row>)> = Vec::new();
    for fix in board.fixes() {
        let row = Row::of(fix);
        match rounds
            .iter_mut()
            .find(|(round, _)| *round == fix.item.round)
        {
            Some((_, rows)) => rows.push(row),
            None => rounds.push((fix.item.round, vec![row])),
        }
    }
    rounds.sort_by_key(|(round, _)| *round);
    for (round, rows) in &rounds {
        text.push(format!("round {round}"));
        text.extend(rows.iter().map(|row| format!("  {}", row.line())));
    }
    let sessions = sessions_of(store, id)?;
    if sessions.is_empty() {
        text.push("sessions: none".to_owned());
    } else {
        text.push("sessions".to_owned());
        text.extend(sessions.iter().map(session_line));
    }
    let questions = questions_of(store, id)?;
    if questions.is_empty() {
        text.push("questions: none".to_owned());
    } else {
        text.push("questions".to_owned());
        text.extend(
            questions
                .iter()
                .map(|row| format!("  {}  {:<9} {}", row.id, row.state_text(), row.title)),
        );
    }
    let mut mission_json = head.json();
    if let Value::Object(map) = &mut mission_json {
        map.insert("round".to_owned(), json!(mission.round));
        map.insert("drive".to_owned(), json!(drive));
    }
    Ok(Output::new(
        text,
        json!({
            "mission": mission_json,
            "milestones": milestones
                .iter()
                .map(|(position, row)| {
                    let mut value = row.json();
                    if let Value::Object(map) = &mut value {
                        map.insert("position".to_owned(), json!(position));
                    }
                    value
                })
                .collect::<Vec<_>>(),
            "rounds": rounds
                .iter()
                .map(|(round, rows)| json!({
                    "round": round,
                    "fixes": rows.iter().map(Row::json).collect::<Vec<_>>(),
                }))
                .collect::<Vec<_>>(),
            "sessions": sessions.iter().map(Row::json).collect::<Vec<_>>(),
            "questions": questions.iter().map(Row::json).collect::<Vec<_>>(),
        }),
    ))
}

#[cfg(test)]
mod tests {
    use minifactory_model::{HumanForm, Mission, MissionId, MissionSnapshot, Role, Timestamp};
    use minifactory_store::Logged;
    use serde_json::{Value, json};

    use super::{Event, mission_fields};

    /// A mission created before the fields has none, and `show` says so.
    #[test]
    fn a_mission_without_the_fields_shows_none_and_null() {
        let snapshot = MissionSnapshot::new(Mission::new(MissionId::new(1), "Older"));
        let (line, fields) = mission_fields(&snapshot);
        assert_eq!(line, "lane: none, difficulty: none, model: none");
        assert_eq!(fields.get("lane"), Some(&json!(null)));
        assert_eq!(fields.get("difficulty"), Some(&json!(null)));
        assert_eq!(fields.get("model"), Some(&json!(null)));
    }

    fn event(actor: Option<Role>) -> Event {
        Event {
            id: "MIS-0001".to_owned(),
            logged: Logged {
                head: "a".repeat(40).parse().unwrap(),
                at: Timestamp::from_unix_seconds(0),
                record: json!({ "created": {} }),
                actor,
            },
        }
    }

    /// The last word of an event's text line, and its `actor` in JSON.
    fn shown(actor: Option<Role>) -> (String, Value) {
        let event = event(actor);
        let word = event.line().split(' ').next_back().unwrap().to_owned();
        (word, event.json()["actor"].clone())
    }

    #[test]
    fn an_event_whose_commit_names_no_actor_prints_unknown_and_null() {
        assert_eq!(shown(None), ("unknown".to_owned(), json!(null)));
    }

    #[test]
    fn an_event_written_by_an_agent_prints_agent_and_its_role() {
        assert_eq!(
            shown(Some(Role::Coder)),
            ("agent:coder".to_owned(), json!("agent:coder"))
        );
    }

    #[test]
    fn an_event_written_by_the_human_prints_human() {
        assert_eq!(
            shown(Some(Role::Human(HumanForm::Terminal))),
            ("human".to_owned(), json!("human"))
        );
    }

    #[test]
    fn the_actor_follows_the_head_after_two_spaces() {
        let line = event(Some(Role::Reviewer)).line();
        assert!(
            line.ends_with(&format!("{}  agent:reviewer", "a".repeat(40))),
            "{line}"
        );
    }
}
