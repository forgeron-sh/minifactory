//! The read commands: `list`, `show` and `log`. None of them writes.

use crate::state::{Logged, Store};
use anyhow::Result;
use minifactory_model::alert::Alert;
use minifactory_model::debt::Debt;
use minifactory_model::defect::Defect;
use minifactory_model::note::{NoteBase, NoteLink};
use minifactory_model::plain_note::Note;
use minifactory_model::risk::Risk;
use minifactory_model::trap::Trap;
use minifactory_model::{
    AlertId, DebtId, Decision, DecisionId, DefectId, Drive, DriveId, EntityId, EntityKind, FixId,
    FixSnapshot, Initiative, InitiativeId, MilestoneId, MilestoneSnapshot, Mission, MissionEvent,
    MissionId, MissionSnapshot, NoteId, NumberedId, Question, QuestionId, RiskId, Role, Scope,
    Session, SessionId, Timestamp, TrapId, parse_state,
};
use minifactory_model::{Delivery, StrategicInitiative};
use minifactory_store::{Record, RecordOf, StoreError};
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
        EntityKind::Mission
        | EntityKind::Decision
        | EntityKind::Drive
        | EntityKind::Debt
        | EntityKind::Defect
        | EntityKind::Risk
        | EntityKind::Note
        | EntityKind::Trap
        | EntityKind::Alert
        | EntityKind::Initiative
        | EntityKind::Delivery
        | EntityKind::StrategicInitiative
        | EntityKind::Ticket
        | EntityKind::Product
        | EntityKind::Research
        | EntityKind::Bench
        | EntityKind::Architecture => false,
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
                .usage_error()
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
    let mut strays: Vec<(String, String)> = Vec::new();
    for id in listing.ids {
        match store.read::<S>(id) {
            Ok(Some(entry)) => snapshots.push(entry.snapshot),
            // Removed since it was listed.
            Ok(None) => {}
            Err(err) if err.is_about_content() => {
                strays.push((id.to_string(), err.to_string()));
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
    // A well-formed mission that does not exist is a failure, not an empty list.
    if let Some(id) = filters.mission {
        shown::read::<MissionSnapshot>(&store, id)?;
    }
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
        EntityKind::Initiative => listed_rows::<Initiative>(&store, filters, |_| None)?,
        EntityKind::Delivery => listed_rows::<Delivery>(&store, filters, |_| None)?,
        EntityKind::StrategicInitiative => {
            listed_rows::<StrategicInitiative>(&store, filters, |_| None)?
        }
        EntityKind::Ticket => listed_rows::<minifactory_model::Ticket>(&store, filters, |_| None)?,
        EntityKind::Product => {
            listed_rows::<minifactory_model::product::Product>(&store, filters, |_| None)?
        }
        EntityKind::Research => {
            listed_rows::<minifactory_model::research::Research>(&store, filters, |_| None)?
        }
        EntityKind::Bench => {
            listed_rows::<minifactory_model::bench::Bench>(&store, filters, |_| None)?
        }
        EntityKind::Architecture => {
            listed_rows::<minifactory_model::architecture::Architecture>(&store, filters, |_| None)?
        }
        EntityKind::Session => {
            listed_rows::<Session>(&store, filters, |snapshot| snapshot.mission)?
        }
        EntityKind::Question => {
            listed_rows::<Question>(&store, filters, |snapshot| snapshot.mission)?
        }
        EntityKind::Debt => {
            return Err(listed_by_notes(EntityKind::Debt, "cannot list debts".to_owned()).into());
        }
        EntityKind::Defect => {
            return Err(
                listed_by_notes(EntityKind::Defect, "cannot list defects".to_owned()).into(),
            );
        }
        EntityKind::Risk => {
            return Err(listed_by_notes(EntityKind::Risk, "cannot list risks".to_owned()).into());
        }
        EntityKind::Note => {
            return Err(listed_by_notes(EntityKind::Note, "cannot list notes".to_owned()).into());
        }
        EntityKind::Trap => {
            return Err(listed_by_notes(EntityKind::Trap, "cannot list traps".to_owned()).into());
        }
        EntityKind::Alert => {
            return Err(listed_by_notes(EntityKind::Alert, "cannot list alerts".to_owned()).into());
        }
    };
    let mut rows: Vec<Row> = rows;
    match kind {
        EntityKind::Drive => {
            for row in &mut rows {
                if let Ok(id) = row.id.parse::<DriveId>() {
                    row.detail = Some(shown::drive_detail(&store, id));
                    row.fields = shown::drive_fields(&store, id);
                }
            }
        }
        EntityKind::Session => {
            for row in &mut rows {
                if let Ok(id) = row.id.parse::<SessionId>()
                    && let Ok(Some(entry)) = store.read::<Session>(id)
                {
                    row.detail = Some(shown::session_detail(&entry.snapshot));
                    row.fields = shown::session_fields(&entry.snapshot);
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
                row.fields = shown::question_fields(&entry.snapshot);
                kept.push(row);
            }
            rows = kept;
        }
        EntityKind::Mission
        | EntityKind::Milestone
        | EntityKind::Fix
        | EntityKind::Decision
        | EntityKind::Debt
        | EntityKind::Defect
        | EntityKind::Risk
        | EntityKind::Note
        | EntityKind::Trap
        | EntityKind::Alert
        | EntityKind::Initiative
        | EntityKind::Delivery
        | EntityKind::StrategicInitiative
        | EntityKind::Ticket
        | EntityKind::Product
        | EntityKind::Research
        | EntityKind::Bench
        | EntityKind::Architecture => {}
    }
    let mut text: Vec<String> = rows.iter().map(Row::plain_line).collect();
    let mut human = shown::human_lines(&rows);
    if rows.is_empty() {
        text.push(format!("none {}", plural(kind)));
        human.push(crate::ui::paint(
            crate::ui::Tone::Dim,
            &format!("no {}", plural(kind)),
        ));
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
        | EntityKind::Question
        | EntityKind::Debt
        | EntityKind::Defect
        | EntityKind::Risk
        | EntityKind::Note
        | EntityKind::Trap
        | EntityKind::Alert
        | EntityKind::Initiative
        | EntityKind::Delivery
        | EntityKind::StrategicInitiative
        | EntityKind::Ticket
        | EntityKind::Product
        | EntityKind::Research
        | EntityKind::Bench
        | EntityKind::Architecture => Vec::new(),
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
        | EntityKind::Question
        | EntityKind::Debt
        | EntityKind::Defect
        | EntityKind::Risk
        | EntityKind::Note
        | EntityKind::Trap
        | EntityKind::Alert
        | EntityKind::Initiative
        | EntityKind::Delivery
        | EntityKind::StrategicInitiative
        | EntityKind::Ticket
        | EntityKind::Product
        | EntityKind::Research
        | EntityKind::Bench
        | EntityKind::Architecture => Vec::new(),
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
    human.extend(notes.iter().cloned());
    text.extend(notes);
    Ok(Output::new(text, json!({ "entities": entities })).with_human(human))
}

// show

/// An entity another one links to, and how.
struct Link {
    relation: &'static str,
    row: Row,
}

impl Link {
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
            fields: Vec::new(),
        },
        Err(_) => Row {
            id: id.to_string(),
            title: String::new(),
            state: Some("unreadable"),
            detail: None,
            fields: Vec::new(),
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
    links.extend(
        mission
            .initiative
            .map(|id| link::<Initiative>(store, "initiative", id)),
    );
    // The notes a rule proposed the mission for, by their type (DEC-0050).
    links.extend(
        mission
            .links
            .iter()
            .map(|id| entity_link(store, id.kind().as_str(), *id)),
    );
    Ok(links)
}

/// The missions of `missions` that name the initiative, in their order: what `show` of an
/// initiative lists, and what the view counts for its progress.
pub(crate) fn missions_of<'a>(
    missions: impl IntoIterator<Item = &'a MissionSnapshot>,
    initiative: InitiativeId,
) -> Vec<&'a MissionSnapshot> {
    missions
        .into_iter()
        .filter(|mission| mission.mission.initiative == Some(initiative))
        .collect()
}

/// The missions that name an initiative, in identifier order, read from the missions (the
/// initiative holds no list, DEC-0048), the notes it gathers (DEC-0051), its drives, then
/// the live notes of its scope. A mission that cannot be read is left out,
/// as `list` leaves it to its strays.
fn links_of_initiative(store: &Store, snapshot: &Initiative) -> Result<Vec<Link>, Failure> {
    let Listed { snapshots, .. } = listed::<MissionSnapshot>(store)?;
    let missions = missions_of(&snapshots, snapshot.id)
        .into_iter()
        .map(|mission| Link {
            relation: "mission",
            row: Row::of(mission),
        });
    // Then each drive of scope initiative that names it, in identifier order (DEC-0048).
    let Listed { snapshots, .. } = listed::<Drive>(store)?;
    let drives = snapshots
        .iter()
        .filter(|drive| drive.scope == Scope::Initiative && drive.initiative == Some(snapshot.id))
        .map(|drive| Link {
            relation: "drive",
            row: Row::of(drive),
        })
        .collect::<Vec<_>>();
    // The notes it gathers, in the order given (DEC-0051), in any status.
    let mut gathered = Vec::new();
    for id in &snapshot.links {
        if let Some(entry) = crate::notes::find(store, *id)? {
            let (relation, row) = entry.row();
            gathered.push(Link { relation, row });
        }
    }
    // Then its live notes and open questions, in the order of `notes` (DEC-0048); one it
    // also gathers is printed once, among the gathered.
    let notes = crate::notes::live_at(
        store,
        minifactory_model::note::NoteScope::Initiative(snapshot.id),
    )?
    .iter()
    .filter(|entry| !snapshot.links.iter().any(|id| id.to_string() == entry.id))
    .map(|entry| {
        let (relation, row) = entry.row();
        Link { relation, row }
    })
    .collect::<Vec<_>>();
    Ok(missions
        .chain(gathered)
        .chain(drives)
        .chain(notes)
        .collect())
}

/// A session's mission, then each drive of scope `session` that names it, in identifier
/// order (DEC-0052): the drive `run` made with it, which a session recorded before that
/// has none of.
fn links_of_session(store: &Store, snapshot: &Session) -> Result<Vec<Link>, Failure> {
    // The steward's session has no mission to link (DEC-0051).
    let mut links = Vec::new();
    if let Some(mission) = snapshot.mission {
        links.push(link::<MissionSnapshot>(store, "mission", mission));
    }
    let Listed { snapshots, .. } = listed::<Drive>(store)?;
    links.extend(
        snapshots
            .iter()
            .filter(|drive| drive.scope == Scope::Session && drive.session == Some(snapshot.id))
            .map(|drive| Link {
                relation: "drive",
                row: Row::of(drive),
            }),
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
    let detail = detail(store, &snapshot);
    let (text, human) = entity_forms(
        kind.as_str(),
        &row,
        snapshot.body(),
        detail.as_ref(),
        &links,
    );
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
    Ok(output.with_human(human))
}

/// One field of an entity as plain lines: `<key> <value>`, one line for each item of a
/// list and for each line of a text, nothing for an empty list.
fn fact_lines(key: &str, value: &Value) -> Vec<String> {
    match value {
        Value::Null => vec![format!("{key} none")],
        Value::String(text) => text.lines().map(|line| format!("{key} {line}")).collect(),
        Value::Object(fields) => fields
            .iter()
            .flat_map(|(name, field)| fact_lines(&format!("{key} {name}"), field))
            .collect(),
        Value::Array(items) if items.is_empty() => vec![format!("{key} none")],
        Value::Array(items) => items
            .iter()
            .flat_map(|item| fact_lines(key, item))
            .collect(),
        other => vec![format!("{key} {other}")],
    }
}

/// The claims of a debt or a defect, one line each in claim order, so that the three
/// fields of a claim are not three lines that read as unrelated leaves.
fn claim_lines(claims: &Value) -> Vec<String> {
    let Value::Array(items) = claims else {
        return fact_lines("claims", claims);
    };
    if items.is_empty() {
        return fact_lines("claims", claims);
    }
    items
        .iter()
        .flat_map(|claim| {
            let by = claim.get("by").and_then(Value::as_str);
            let at = claim.get("at").and_then(Value::as_u64);
            // The link is stored as a tagged object; it reads as it is written.
            let link = claim
                .get("link")
                .and_then(|link| serde_json::from_value::<NoteLink>(link.clone()).ok());
            match (by, at, link) {
                (Some(by), Some(at), Some(link)) => {
                    vec![format!("claims by {by} at {at} link {link}")]
                }
                // A shape this version does not write: print it as any other field.
                _ => fact_lines("claims", claim),
            }
        })
        .collect()
}

/// The plain and the human lines of a shown entity, from the same data.
fn entity_forms(
    kind: &str,
    row: &Row,
    body: Option<&str>,
    detail: Option<&(String, serde_json::Map<String, Value>)>,
    links: &[Link],
) -> (Vec<String>, Vec<String>) {
    use crate::ui::{Tone, heading, paint, state_cell};
    let mut plain = vec![
        format!("{kind} {} {}", row.id, row.state_text()),
        format!("title {}", row.title),
    ];
    let mut human = vec![
        format!(
            "{}  {}  {}",
            row.id,
            state_cell(row.state_text(), 0),
            row.title
        ),
        paint(Tone::Dim, kind),
    ];
    if let Some((line, fields)) = detail {
        for (key, value) in fields {
            if key == "claims" {
                plain.extend(claim_lines(value));
            } else {
                plain.extend(fact_lines(key, value));
            }
        }
        human.extend(line.lines().map(|line| paint(Tone::Dim, line)));
    }
    if let Some(body) = body.filter(|body| !body.is_empty()) {
        plain.extend(
            body.lines()
                .map(|line| format!("body {line}").trim_end().to_owned()),
        );
        human.push(String::new());
        human.extend(body.lines().map(str::to_owned));
    }
    if !links.is_empty() {
        plain.extend(links.iter().map(|link| {
            format!(
                "link {} {} {} {}",
                link.relation.replace(' ', "-"),
                link.row.id,
                link.row.state_text(),
                link.row.title
            )
        }));
        human.push(String::new());
        human.push(heading("links", Some(&links.len().to_string())));
        human.extend(links.iter().map(|link| {
            format!(
                "  {:<10} {}  {}  {}",
                link.relation,
                link.row.id,
                state_cell(link.row.state_text(), 0),
                link.row.title
            )
        }));
    }
    (plain, human)
}

/// A mission's touches as `show` has them in its plain and JSON forms: always, so a
/// mission without any says so.
fn touches(snapshot: &MissionSnapshot) -> serde_json::Map<String, Value> {
    let mut fields = serde_json::Map::new();
    fields.insert("touches".to_owned(), json!(snapshot.mission.touches));
    fields
}

/// A mission's difficulty and model as `show` has them in its plain and JSON forms
/// (DEC-0029): `null` when a mission created before them lacks it.
fn mission_fields(snapshot: &MissionSnapshot) -> serde_json::Map<String, Value> {
    let mission = &snapshot.mission;
    let mut fields = serde_json::Map::new();
    fields.insert("difficulty".to_owned(), json!(mission.difficulty));
    fields.insert("model".to_owned(), json!(mission.model));
    fields
}

/// The rows `show` prints for a mission in the human form: the name of each field and its
/// value, as the prototype of DEC-0041 shows its properties.
fn mission_rows(snapshot: &MissionSnapshot) -> Vec<(&'static str, String)> {
    let mission = &snapshot.mission;
    let word = |value: Option<String>| value.unwrap_or_else(|| "none".to_owned());
    let touches = if mission.touches.is_empty() {
        "none".to_owned()
    } else {
        mission.touches.join("  ")
    };
    vec![
        ("touches", touches),
        (
            "difficulty",
            word(mission.difficulty.map(|difficulty| difficulty.to_string())),
        ),
        (
            "model",
            word(mission.model.as_ref().map(ToString::to_string)),
        ),
    ]
}

/// [`mission_rows`] as lines of the human form: the name dimmed in a column as wide as the
/// longest name and two spaces, then the value in normal text.
fn mission_row_lines(snapshot: &MissionSnapshot) -> Vec<String> {
    let name_width = "difficulty".len();
    mission_rows(snapshot)
        .into_iter()
        .map(|(name, value)| {
            let cell = format!("{name:<name_width$}  ");
            format!("{}{value}", crate::ui::paint(crate::ui::Tone::Dim, &cell))
        })
        .collect()
}

/// The failure for a note type given to `list` or `search --type`, which the parser does
/// not take: notes are read by `notes`.
pub(crate) fn listed_by_notes(kind: EntityKind, what: String) -> Failure {
    Failure::new(
        what,
        format!("{kind}s are read by minifactory notes"),
        Some(format!("minifactory notes --type {kind}")),
    )
}

/// An entity a note links to, as a row of its `show`.
fn entity_link(store: &Store, relation: &'static str, id: EntityId) -> Link {
    match id {
        EntityId::Mission(id) => link::<MissionSnapshot>(store, relation, id),
        EntityId::Milestone(id) => link::<MilestoneSnapshot>(store, relation, id),
        EntityId::Fix(id) => link::<FixSnapshot>(store, relation, id),
        EntityId::Decision(id) => link::<Decision>(store, relation, id),
        EntityId::Drive(id) => link::<Drive>(store, relation, id),
        EntityId::Session(id) => link::<Session>(store, relation, id),
        EntityId::Question(id) => link::<Question>(store, relation, id),
        EntityId::Debt(id) => link::<Debt>(store, relation, id),
        EntityId::Defect(id) => link::<Defect>(store, relation, id),
        EntityId::Risk(id) => link::<Risk>(store, relation, id),
        EntityId::Note(id) => link::<Note>(store, relation, id),
        EntityId::Trap(id) => link::<Trap>(store, relation, id),
        EntityId::Alert(id) => link::<Alert>(store, relation, id),
        EntityId::Initiative(id) => link::<Initiative>(store, relation, id),
        EntityId::Delivery(id) => link::<Delivery>(store, relation, id),
        EntityId::StrategicInitiative(id) => link::<StrategicInitiative>(store, relation, id),
        EntityId::Ticket(id) => link::<minifactory_model::Ticket>(store, relation, id),
        EntityId::Product(id) => link::<minifactory_model::product::Product>(store, relation, id),
        EntityId::Research(id) => {
            link::<minifactory_model::research::Research>(store, relation, id)
        }
        EntityId::Bench(id) => link::<minifactory_model::bench::Bench>(store, relation, id),
        EntityId::Architecture(id) => {
            link::<minifactory_model::architecture::Architecture>(store, relation, id)
        }
    }
}

/// A note as the view's ticket shows it: its body, who wrote it, the properties of its
/// type and what it links to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NoteView {
    pub(crate) body: String,
    pub(crate) author: String,
    /// The type's properties in the order of DEC-0046, `none` where the note has no value.
    pub(crate) properties: Vec<(&'static str, String)>,
    pub(crate) links: Vec<NoteLinkView>,
}

/// One link of a note, as a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NoteLinkView {
    pub(crate) text: String,
    /// The record whose ticket the link opens, when it names one.
    pub(crate) opens: Option<String>,
}

fn note_view(
    store: &Store,
    base: &NoteBase,
    properties: Vec<(&'static str, Option<&'static str>)>,
) -> NoteView {
    NoteView {
        body: base.body.clone(),
        author: base.author.role.as_str().to_owned(),
        properties: properties
            .into_iter()
            .map(|(name, value)| (name, value.unwrap_or("none").to_owned()))
            .collect(),
        links: link_views(store, &base.links),
    }
}

/// The links of a note or of a question as the view's ticket words them, one line each: an
/// entity as its row, a drive file as `DRV-ID:path`, a file of the code as `path at commit`.
pub(crate) fn link_views(store: &Store, links: &[NoteLink]) -> Vec<NoteLinkView> {
    links
        .iter()
        .map(|link| match link {
            NoteLink::Entity(entity) => {
                let row = entity_link(store, "about", *entity).row;
                NoteLinkView {
                    text: format!("{}  {}", row.id, row.title),
                    opens: Some(entity.to_string()),
                }
            }
            NoteLink::Drive { drive, path } => NoteLinkView {
                text: format!("{drive}:{path}"),
                opens: Some(drive.to_string()),
            },
            NoteLink::Code { path, commit } => NoteLinkView {
                text: format!("{path} at {commit}"),
                opens: None,
            },
        })
        .collect()
}

/// The note `id` as its ticket shows it; none when `id` is not a note of one of the six
/// types. The properties are those `notes` lists for each type (DEC-0046).
pub(crate) fn note_view_in(store: &Store, id: EntityId) -> Result<Option<NoteView>, Failure> {
    Ok(match id {
        EntityId::Debt(id) => {
            let note = shown::read::<Debt>(store, id)?;
            let properties = vec![
                ("priority", note.priority.map(|value| value.as_str())),
                ("effort", note.effort.map(|value| value.as_str())),
            ];
            Some(note_view(store, &note.base, properties))
        }
        EntityId::Defect(id) => {
            let note = shown::read::<Defect>(store, id)?;
            let properties = vec![
                ("severity", note.severity.map(|value| value.as_str())),
                ("effort", note.effort.map(|value| value.as_str())),
                ("evidence", note.evidence.map(|value| value.as_str())),
                ("actor", note.actor.map(|value| value.as_str())),
            ];
            Some(note_view(store, &note.base, properties))
        }
        EntityId::Risk(id) => {
            let note = shown::read::<Risk>(store, id)?;
            let properties = vec![
                ("severity", note.severity.map(|value| value.as_str())),
                ("actor", note.actor.map(|value| value.as_str())),
            ];
            Some(note_view(store, &note.base, properties))
        }
        EntityId::Note(id) => {
            let note = shown::read::<Note>(store, id)?;
            Some(note_view(store, &note.base, Vec::new()))
        }
        EntityId::Trap(id) => {
            let note = shown::read::<Trap>(store, id)?;
            Some(note_view(store, &note.base, Vec::new()))
        }
        EntityId::Alert(id) => {
            let note = shown::read::<Alert>(store, id)?;
            let properties = vec![("level", Some(note.level.as_str()))];
            Some(note_view(store, &note.base, properties))
        }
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
        | EntityId::Architecture(_) => None,
    })
}

/// `show` of a note: its fields, and a `link` line for each entity it is about.
fn note_shown<S: crate::notes::Noted>(store: &Store, id: S::Id) -> Result<Output> {
    shown::<S>(
        store,
        id,
        |store, snapshot| {
            Ok(snapshot
                .entry()
                .entity_links()
                .into_iter()
                .map(|entity| entity_link(store, "about", entity))
                .collect())
        },
        |_, snapshot| Some(snapshot.entry().detail(snapshot)),
    )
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
            let mut rows = Vec::new();
            let entity = shown::<MissionSnapshot>(store, id, links_of_mission, |_, snapshot| {
                let mut fields = touches(snapshot);
                fields.extend(mission_fields(snapshot));
                rows = mission_row_lines(snapshot);
                // Only a mission a rule proposed has one: the others print what they did.
                let mut line = String::new();
                if let Some(rule) = &snapshot.mission.rule {
                    line = format!("rule: {rule}");
                    fields.insert("rule".to_owned(), json!(rule.as_str()));
                }
                Some((line, fields))
            })?;
            // The rows go under the two header lines, before the rule's line and the body:
            // the human form of the detail dims a whole line, and a row dims its name only.
            let mut human = entity.human_lines().to_vec();
            let at = human.len().min(2);
            human.splice(at..at, rows);
            let entity = entity.with_human(human);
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
        EntityId::Initiative(id) => {
            shown::<Initiative>(store, id, links_of_initiative, |_, _| None)
        }
        EntityId::Delivery(id) => shown::<Delivery>(store, id, |_, _| Ok(Vec::new()), |_, _| None),
        EntityId::StrategicInitiative(id) => {
            shown::<StrategicInitiative>(store, id, |_, _| Ok(Vec::new()), |_, _| None)
        }
        EntityId::Ticket(id) => {
            shown::<minifactory_model::Ticket>(store, id, |_, _| Ok(Vec::new()), |_, _| None)
        }
        EntityId::Product(id) => shown::<minifactory_model::product::Product>(
            store,
            id,
            |_, _| Ok(Vec::new()),
            |_, _| None,
        ),
        EntityId::Research(id) => shown::<minifactory_model::research::Research>(
            store,
            id,
            |_, _| Ok(Vec::new()),
            |_, _| None,
        ),
        EntityId::Bench(id) => {
            shown::<minifactory_model::bench::Bench>(store, id, |_, _| Ok(Vec::new()), |_, _| None)
        }
        EntityId::Architecture(id) => shown::<minifactory_model::architecture::Architecture>(
            store,
            id,
            |_, _| Ok(Vec::new()),
            |_, _| None,
        ),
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
        EntityId::Session(id) => shown::<Session>(store, id, links_of_session, |_, snapshot| {
            let (line, mut fields) = shown::session_detail(snapshot);
            // Only `show` has it: a row of `list sessions` is unchanged.
            if let Some(round) = snapshot.round {
                fields.insert("round".to_owned(), json!(round));
            }
            Some((format!("session: {line}"), fields))
        }),
        EntityId::Question(id) => shown::<Question>(
            store,
            id,
            |store, snapshot| {
                let mission = snapshot
                    .mission
                    .map(|id| link::<MissionSnapshot>(store, "mission", id));
                let session = snapshot
                    .session
                    .map(|id| link::<Session>(store, "session", id));
                // What it is about, as the links of a note are.
                let about = crate::notes::Noted::entry(snapshot)
                    .entity_links()
                    .into_iter()
                    .map(|entity| entity_link(store, "about", entity));
                Ok(mission.into_iter().chain(session).chain(about).collect())
            },
            |_, snapshot| {
                let (_, fields) = shown::question_detail(snapshot);
                Some((shown::question_lines(snapshot), fields))
            },
        ),
        EntityId::Debt(id) => note_shown::<Debt>(store, id),
        EntityId::Defect(id) => note_shown::<Defect>(store, id),
        EntityId::Risk(id) => note_shown::<Risk>(store, id),
        EntityId::Note(id) => note_shown::<Note>(store, id),
        EntityId::Trap(id) => note_shown::<Trap>(store, id),
        EntityId::Alert(id) => note_shown::<Alert>(store, id),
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

    /// The plain form: `event <id> <name> <time> <head> <actor>`.
    fn line(&self) -> String {
        format!(
            "event {} {} {} {} {}",
            self.id,
            self.name(),
            utc(self.logged.at),
            self.logged.head,
            self.actor()
        )
    }

    /// The human form: the time dimmed, the identifier in its column, the actor dimmed.
    fn human_line(&self) -> String {
        use crate::ui::{Tone, paint};
        format!(
            "{}  {}  {:<20} {}",
            paint(Tone::Dim, &utc(self.logged.at)),
            self.id,
            self.name(),
            paint(Tone::Dim, &self.actor())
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
            lines.push(format!("finding {} {}", number + 1, text("title")));
            lines.extend(text("body").lines().map(|line| {
                format!("finding-body {} {line}", number + 1)
                    .trim_end()
                    .to_owned()
            }));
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
                    token: logged.token,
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
        EntityId::Debt(id) => events_of::<Debt>(store, id),
        EntityId::Defect(id) => events_of::<Defect>(store, id),
        EntityId::Risk(id) => events_of::<Risk>(store, id),
        EntityId::Note(id) => events_of::<Note>(store, id),
        EntityId::Trap(id) => events_of::<Trap>(store, id),
        EntityId::Alert(id) => events_of::<Alert>(store, id),
        EntityId::Initiative(id) => events_of::<Initiative>(store, id),
        EntityId::Delivery(id) => events_of::<Delivery>(store, id),
        EntityId::StrategicInitiative(id) => events_of::<StrategicInitiative>(store, id),
        EntityId::Ticket(id) => events_of::<minifactory_model::Ticket>(store, id),
        EntityId::Product(id) => events_of::<minifactory_model::product::Product>(store, id),
        EntityId::Research(id) => events_of::<minifactory_model::research::Research>(store, id),
        EntityId::Bench(id) => events_of::<minifactory_model::bench::Bench>(store, id),
        EntityId::Architecture(id) => {
            events_of::<minifactory_model::architecture::Architecture>(store, id)
        }
    }
}

/// An event of a mission as the view's Activity tab shows it: its record as the model
/// types it, so the tab can say it in words, and what `log` prints beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EventLine {
    pub(crate) at: Timestamp,
    pub(crate) head: String,
    /// Who wrote the commit; none when it names no role.
    pub(crate) actor: Option<Role>,
    pub(crate) record: Record<Mission, MissionEvent>,
}

/// The events of the mission `id`, oldest first, as `log MIS-ID` reads them.
pub(crate) fn mission_events(store: &Store, id: MissionId) -> Result<Vec<EventLine>, Failure> {
    Ok(store
        .log::<MissionSnapshot>(id)
        .map_err(|err| shown::unreadable(&id, &err))?
        .into_iter()
        .map(|logged| EventLine {
            at: logged.at,
            head: logged.head.to_string(),
            actor: logged.actor,
            record: logged.record,
        })
        .collect())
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
    all.extend(ids::<DebtId>(store, EntityId::Debt)?);
    all.extend(ids::<DefectId>(store, EntityId::Defect)?);
    all.extend(ids::<RiskId>(store, EntityId::Risk)?);
    all.extend(ids::<NoteId>(store, EntityId::Note)?);
    all.extend(ids::<TrapId>(store, EntityId::Trap)?);
    all.extend(ids::<AlertId>(store, EntityId::Alert)?);
    all.extend(ids::<InitiativeId>(store, EntityId::Initiative)?);
    all.extend(ids::<minifactory_model::DeliveryId>(
        store,
        EntityId::Delivery,
    )?);
    all.extend(ids::<minifactory_model::StrategicInitiativeId>(
        store,
        EntityId::StrategicInitiative,
    )?);
    all.extend(ids::<minifactory_model::TicketId>(store, EntityId::Ticket)?);
    all.extend(ids::<minifactory_model::ProductId>(
        store,
        EntityId::Product,
    )?);
    all.extend(ids::<minifactory_model::ResearchId>(
        store,
        EntityId::Research,
    )?);
    all.extend(ids::<minifactory_model::BenchId>(store, EntityId::Bench)?);
    all.extend(ids::<minifactory_model::ArchitectureId>(
        store,
        EntityId::Architecture,
    )?);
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
    let mut human: Vec<String> = events
        .iter()
        .flat_map(|event| {
            std::iter::once(event.human_line()).chain(event.finding_lines().into_iter().map(
                |line| match line.strip_prefix("finding-body ") {
                    Some(rest) => format!("      {}", rest.split_once(' ').map_or("", |(_, t)| t)),
                    None => format!("  {line}"),
                },
            ))
        })
        .collect();
    if events.is_empty() {
        text.push("none events".to_owned());
        human.push(crate::ui::paint(crate::ui::Tone::Dim, "no events"));
    }
    Ok(Output::new(text, Value::Array(events.iter().map(Event::json).collect())).with_human(human))
}

// board

/// The sessions of a mission, in identifier order, each with its state now. One that
/// cannot be read is left to `list sessions`, which reports it.
fn sessions_of(store: &Store, mission: MissionId) -> Result<Vec<SessionRow>, Failure> {
    let listing = store
        .list::<SessionId>()
        .map_err(|err| Failure::store("cannot list sessions", &err))?;
    let mut rows = Vec::new();
    for id in listing.ids {
        if let Ok(Some(entry)) = store.read::<Session>(id)
            && entry.snapshot.mission == Some(mission)
        {
            let mut row = Row::of(&entry.snapshot);
            row.detail = Some(shown::session_detail(&entry.snapshot));
            rows.push(SessionRow {
                role: entry.snapshot.role.to_string(),
                words: shown::session_words(&entry.snapshot),
                row,
            });
        }
    }
    Ok(rows)
}

/// A session on its mission's board.
struct SessionRow {
    row: Row,
    role: String,
    /// How it stands: `running`, or how it ended (`exited 0`, `timed-out`).
    words: String,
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
            && entry.snapshot.mission == Some(mission)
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
    // After the board's own lines: the entity's, without its two header lines (the
    // kind and state, the title), which the board holds.
    // The board's last lines (`next`, the `→` line) stay last.
    let mut text = board.lines().to_vec();
    let next = text.pop();
    text.extend(entity.lines().iter().skip(2).cloned());
    text.extend(next);
    let mut human = board.human_lines().to_vec();
    let arrow = human.pop();
    let blank = human.pop();
    human.extend(entity.human_lines().iter().skip(2).cloned());
    human.extend(blank);
    human.extend(arrow);
    let mut value = board.value().clone();
    if let (Value::Object(map), Value::Object(more)) = (&mut value, entity.value()) {
        for (key, field) in more {
            map.entry(key.clone()).or_insert_with(|| field.clone());
        }
    }
    Output::new(text, value).with_human(human)
}

/// The plain and the human form of a mission's board (DEC-0041).
/// The items of one round of fix or one merge round, with its number.
type Round = (u8, Vec<Row>);

fn board_forms(
    head: &Row,
    (round, merge_rounds): (u8, u8),
    drive: Option<&str>,
    milestones: &[(u32, Row)],
    (rounds, merges): (&[Round], &[Round]),
    sessions: &[SessionRow],
    questions: &[Row],
) -> (Vec<String>, Vec<String>) {
    use crate::ui::{Tone, heading, paint, state_cell};
    let mut plain = vec![
        format!("mission {} {}", head.id, head.state_text()),
        format!("title {}", head.title),
        format!("round {round}"),
    ];
    // Only a mission that had a merge round has the line.
    if merge_rounds > 0 {
        plain.push(format!("merge_round {merge_rounds}"));
    }
    plain.push(format!("drive {}", drive.unwrap_or("none")));
    plain.extend(milestones.iter().map(|(_, row)| row.plain_line()));
    for (round, rows) in rounds {
        plain.extend(rows.iter().map(|row| {
            format!(
                "fix {} {} round-{round} {}",
                row.id,
                row.state_text(),
                row.title
            )
        }));
    }
    for (round, rows) in merges {
        plain.extend(rows.iter().map(|row| {
            format!(
                "fix {} {} merge-round-{round} {}",
                row.id,
                row.state_text(),
                row.title
            )
        }));
    }
    plain.extend(
        sessions
            .iter()
            .map(|s| format!("session {} {} {}", s.row.id, s.role, s.words)),
    );
    plain.extend(questions.iter().map(Row::plain_line));
    plain.push(format!("next minifactory log {}", head.id));

    let mut human = vec![
        format!(
            "{}  {}  {}",
            head.id,
            state_cell(head.state_text(), 0),
            head.title
        ),
        paint(
            Tone::Dim,
            &if merge_rounds > 0 {
                format!(
                    "round {round} · merge round {merge_rounds} · drive {}",
                    drive.unwrap_or("none")
                )
            } else {
                format!("round {round} · drive {}", drive.unwrap_or("none"))
            },
        ),
    ];
    if !milestones.is_empty() {
        let done = milestones
            .iter()
            .filter(|(_, row)| row.state_text() == "done")
            .count();
        human.push(String::new());
        human.push(heading(
            "milestones",
            Some(&format!("{done}/{}", milestones.len())),
        ));
        let rows: Vec<Row> = milestones.iter().map(|(_, row)| row.clone()).collect();
        for ((position, _), line) in milestones.iter().zip(shown::human_lines(&rows)) {
            human.push(format!("  {position}  {line}"));
        }
    }
    for (round, rows) in rounds {
        human.push(String::new());
        human.push(heading(&format!("fixes round {round}"), None));
        human.extend(
            shown::human_lines(rows)
                .into_iter()
                .map(|line| format!("  {line}")),
        );
    }
    for (round, rows) in merges {
        human.push(String::new());
        human.push(heading(&format!("merge round {round}"), None));
        human.extend(
            shown::human_lines(rows)
                .into_iter()
                .map(|line| format!("  {line}")),
        );
    }
    if !sessions.is_empty() {
        human.push(String::new());
        human.push(heading("sessions", Some(&sessions.len().to_string())));
        for session in sessions {
            human.push(format!(
                "  {}  {}  {:<8} {}",
                session.row.id,
                state_cell(session.row.state_text(), 9),
                session.role,
                paint(Tone::Dim, &session.words)
            ));
        }
    }
    if !questions.is_empty() {
        human.push(String::new());
        human.push(heading("questions", Some(&questions.len().to_string())));
        human.extend(
            shown::human_lines(questions)
                .into_iter()
                .map(|line| format!("  {line}")),
        );
    }
    human.push(String::new());
    human.push(
        crate::ui::next(&format!("minifactory log {}", head.id))
            .trim_start()
            .to_owned(),
    );
    (plain, human)
}

/// The board of a mission, over `store`: what `show` prints first for a mission.
pub fn board_in(store: &Store, input: &str) -> Result<Output> {
    let id: MissionId = shown::parse(input, EntityKind::Mission)?;
    let read = store.read_board(id).map_err(|err| match err {
        StoreError::Missing { .. } => shown::missing(&id, EntityKind::Mission),
        StoreError::Git { .. }
        | StoreError::Corrupt { .. }
        | StoreError::Board(_)
        | StoreError::Refused(_)
        | StoreError::Conflict { .. }
        | StoreError::Server { .. }
        | StoreError::DriveRefused { .. }
        | StoreError::DriveContent { .. }
        | StoreError::DriveMoved { .. }
        | StoreError::NoSuchSave { .. }
        | StoreError::DriveCleaned { .. }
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
        | StoreError::Unhashable { .. }
        | StoreError::NoRepository { .. }
        | StoreError::DriveFolder { .. }
        | StoreError::NotCleanable(_) => Failure::new(
            format!("cannot read the board of {id}"),
            &err,
            Some(format!("minifactory show {id}, then minifactory log {id}")),
        ),
    })?;
    let board = read.board();
    let mission = board.mission();
    let head = Row::of(mission);
    let drive = mission.mission.drive.map(|drive| drive.to_string());
    let sessions = sessions_of(store, id)?;
    let questions = questions_of(store, id)?;
    // The items of a merge round are shown apart from the rounds of fix (DEC-0042).
    let mut rounds: Vec<(u8, Vec<Row>)> = Vec::new();
    let mut merges: Vec<(u8, Vec<Row>)> = Vec::new();
    for fix in board.fixes() {
        let row = Row::of(fix);
        let (list, number) = if fix.item.merge_round > 0 {
            (&mut merges, fix.item.merge_round)
        } else {
            (&mut rounds, fix.item.round)
        };
        match list.iter_mut().find(|(round, _)| *round == number) {
            Some((_, rows)) => rows.push(row),
            None => list.push((number, vec![row])),
        }
    }
    rounds.sort_by_key(|(round, _)| *round);
    merges.sort_by_key(|(round, _)| *round);
    let milestones: Vec<(u32, Row)> = board
        .milestones()
        .iter()
        .map(|m| (m.milestone.position.get(), Row::of(m)))
        .collect();
    let (text, human) = board_forms(
        &head,
        (mission.round, mission.merge_rounds),
        drive.as_deref(),
        &milestones,
        (&rounds, &merges),
        &sessions,
        &questions,
    );
    let mut mission_json = head.json();
    if let Value::Object(map) = &mut mission_json {
        map.insert("round".to_owned(), json!(mission.round));
        map.insert("merge_rounds".to_owned(), json!(mission.merge_rounds));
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
            "merge_rounds": merges
                .iter()
                .map(|(round, rows)| json!({
                    "merge_round": round,
                    "fixes": rows.iter().map(Row::json).collect::<Vec<_>>(),
                }))
                .collect::<Vec<_>>(),
            "sessions": sessions.iter().map(|s| s.row.json()).collect::<Vec<_>>(),
            "questions": questions.iter().map(Row::json).collect::<Vec<_>>(),
        }),
    )
    .with_human(human))
}

#[cfg(test)]
mod tests {
    use crate::state::Logged;
    use minifactory_model::{HumanForm, Mission, MissionId, MissionSnapshot, Role, Timestamp};
    use serde_json::{Value, json};

    use super::{Event, mission_fields, mission_rows};

    /// A mission created before the fields has none, and `show` says so.
    #[test]
    fn a_mission_without_the_fields_shows_none_and_null() {
        let snapshot = MissionSnapshot::new(Mission::new(MissionId::new(1), "Older"));
        let fields = mission_fields(&snapshot);
        assert_eq!(
            mission_rows(&snapshot),
            [
                ("touches", "none".to_owned()),
                ("difficulty", "none".to_owned()),
                ("model", "none".to_owned()),
            ]
        );
        assert_eq!(fields.get("difficulty"), Some(&json!(null)));
        assert_eq!(fields.get("model"), Some(&json!(null)));
    }

    fn event(actor: Option<Role>) -> Event {
        Event {
            id: "MIS-0001".to_owned(),
            logged: Logged {
                head: crate::state::Head::new(1),
                at: Timestamp::from_unix_seconds(0),
                record: json!({ "created": {} }),
                actor,
                token: String::new(),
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
    fn the_actor_follows_the_head() {
        let line = event(Some(Role::Reviewer)).line();
        assert!(line.ends_with("1 agent:reviewer"), "{line}");
    }
}
