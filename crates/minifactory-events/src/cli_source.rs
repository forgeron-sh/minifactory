//! The `cli` source: the store's log, as `minifactory log --json` prints it, one event
//! per commit of an entity's ref.
//!
//! The id of each event is a ULID built from the entry's time and its head, so the same
//! entry read twice is the same event.

use std::str::FromStr;

use minifactory_model::event::registry::recorded_type;
use minifactory_model::event::time::format_rfc3339;
use minifactory_model::event::{Actor, Envelope, Ulid};
use minifactory_model::{EntityId, EntityKind};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::Event;
use crate::source::Adapter;

pub struct CliAdapter;

/// One entry of `minifactory log --json`.
#[derive(Debug, Deserialize)]
struct Logged {
    id: String,
    at: u64,
    head: String,
    event: String,
    #[serde(default)]
    actor: Option<String>,
    record: Value,
}

impl Adapter for CliAdapter {
    /// Reads either the JSON array `log --json` prints or one entry per line.
    fn parse(&self, input: &[u8]) -> Result<Vec<Event>, String> {
        let text = std::str::from_utf8(input).map_err(|err| format!("not UTF-8: {err}"))?;
        let entries: Vec<Logged> = if text.trim_start().starts_with('[') {
            serde_json::from_str(text).map_err(|err| format!("not a store log: {err}"))?
        } else {
            text.lines()
                .enumerate()
                .filter(|(_, line)| !line.trim().is_empty())
                .map(|(index, line)| {
                    serde_json::from_str(line)
                        .map_err(|err| format!("line {}: not a store log entry: {err}", index + 1))
                })
                .collect::<Result<_, _>>()?
        };
        entries.into_iter().map(event_of).collect()
    }
}

fn event_of(entry: Logged) -> Result<Event, String> {
    let entity = EntityId::from_str(&entry.id)
        .map_err(|err| format!("{}: not an entity: {err}", entry.id))?;
    let ms = entry.at.saturating_mul(1000);
    let id = Ulid::from_parts(ms, random_of(&entry.id, &entry.head));
    let time =
        format_rfc3339(i64::try_from(ms).map_err(|_| format!("{}: time too far", entry.id))?);
    let mut event: Event = Envelope::new(id, "", recorded_type(entity.kind()), &time);
    event.subject = Some(entry.id.clone());
    event.mission = mission_of(entity, &entry.record);
    event.session = match entity.kind() {
        EntityKind::Session => Some(entry.id.clone()),
        EntityKind::Mission
        | EntityKind::Milestone
        | EntityKind::Fix
        | EntityKind::Decision
        | EntityKind::Drive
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
        | EntityKind::Architecture => None,
    };
    let (actor, role) = match entry.actor.as_deref() {
        Some("human") => (Some(Actor::Human), None),
        Some(other) => match other.strip_prefix("agent:") {
            Some(role) => (Some(Actor::Agent), Some(role.to_owned())),
            None => (None, Some(other.to_owned())),
        },
        None => (None, None),
    };
    event.actor = actor;
    event.role = role;
    event.data = Some(json!({
        "entity": entry.id,
        "event": entry.event,
        "head": entry.head,
        "actor": entry.actor,
        "record": entry.record,
    }));
    Ok(event)
}

/// The first 80 bits of a commit hash, which is what the head of an entry was before the
/// server. A server's head is a sequence number, which says nothing alone, so it is
/// digested with its entity: the same entry read twice is the same event either way.
fn random_of(entity: &str, head: &str) -> u128 {
    if let Some(digits) = head.get(..20)
        && let Ok(bits) = u128::from_str_radix(digits, 16)
    {
        return bits;
    }
    let digest = Sha256::digest(format!("{entity}\n{head}").as_bytes());
    digest
        .iter()
        .take(10)
        .fold(0_u128, |bits, byte| (bits << 8) | u128::from(*byte))
}

/// The mission an entity belongs to: itself, or the first `mission` its record names.
fn mission_of(entity: EntityId, record: &Value) -> Option<String> {
    match entity.kind() {
        EntityKind::Mission => Some(entity.to_string()),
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
        | EntityKind::Architecture => find_mission(record),
    }
}

fn find_mission(value: &Value) -> Option<String> {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(mission)) = map.get("mission")
                && mission.starts_with("MIS-")
            {
                return Some(mission.clone());
            }
            map.values().find_map(find_mission)
        }
        Value::Array(items) => items.iter().find_map(find_mission),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => None,
    }
}
