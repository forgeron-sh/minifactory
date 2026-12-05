//! The `claude-code` source: Claude Code's OpenTelemetry log events, decoded from OTLP
//! JSON into Minifactory events keyed by the session that launched the agent.
//!
//! Only a closed list of fields is kept for each event Minifactory uses. The export
//! carries more (the account, the prompt, the parameters of a tool) and none of it is
//! read, so what stays off at the agent stays off here too.
//!
//! Event and attribute names are those of Claude Code's monitoring page,
//! <https://code.claude.com/docs/en/monitoring-usage>.

use minifactory_model::event::registry::{
    CLAUDE_CODE_API_ERROR, CLAUDE_CODE_API_REFUSAL, CLAUDE_CODE_API_REQUEST,
    CLAUDE_CODE_COMPACTION, CLAUDE_CODE_PERMISSION_MODE_CHANGED, CLAUDE_CODE_TOOL_DECISION,
    CLAUDE_CODE_TOOL_RESULT,
};
use minifactory_model::event::time::format_rfc3339;
use minifactory_model::event::{Envelope, Ulid};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::Event;
use crate::source::Adapter;

/// How an attribute is written into `data`.
#[derive(Clone, Copy)]
enum Kind {
    Text,
    Count,
    Flag,
}

/// The attributes kept of one event: `(name in the export, name in data, kind)`.
type Fields = &'static [(&'static str, &'static str, Kind)];

use Kind::{Count, Flag, Text};

const TOOL_RESULT: Fields = &[
    ("tool_name", "tool_name", Text),
    ("tool_use_id", "tool_use_id", Text),
    ("duration_ms", "duration_ms", Count),
    ("success", "success", Flag),
    ("error_type", "error_type", Text),
    ("decision_source", "decision_source", Text),
];
const TOOL_DECISION: Fields = &[
    ("tool_name", "tool_name", Text),
    ("tool_use_id", "tool_use_id", Text),
    ("decision", "decision", Text),
    ("source", "source", Text),
    ("tool_source", "tool_source", Text),
];
const API_REQUEST: Fields = &[
    ("model", "model", Text),
    ("request_id", "request_id", Text),
    ("query_source", "query_source", Text),
    // `"fast"` or `"normal"`: the only marker of billing the export carries.
    ("speed", "speed", Text),
    ("duration_ms", "duration_ms", Count),
    ("input_tokens", "input_tokens", Count),
    ("output_tokens", "output_tokens", Count),
    ("cache_read_tokens", "cache_read_tokens", Count),
    ("cache_creation_tokens", "cache_creation_tokens", Count),
    ("cost_usd_micros", "cost_micros_usd", Count),
];
const API_ERROR: Fields = &[
    ("model", "model", Text),
    ("request_id", "request_id", Text),
    ("error", "error", Text),
    ("status_code", "status_code", Count),
    ("duration_ms", "duration_ms", Count),
    ("attempt", "attempt", Count),
];
const API_REFUSAL: Fields = &[
    ("model", "model", Text),
    ("request_id", "request_id", Text),
    ("attempt", "attempt", Count),
];
const COMPACTION: Fields = &[
    ("trigger", "trigger", Text),
    ("duration_ms", "duration_ms", Count),
    ("pre_tokens", "pre_tokens", Count),
    ("post_tokens", "post_tokens", Count),
    ("error", "error", Text),
];
const PERMISSION_MODE: Fields = &[
    ("from_mode", "from_mode", Text),
    ("to_mode", "to_mode", Text),
    ("trigger", "trigger", Text),
];

/// The type and the kept fields of an event name, or `None` for an event Minifactory
/// does not use (`user_prompt` among them).
fn known(name: &str) -> Option<(&'static str, Fields)> {
    match name {
        "tool_result" => Some((CLAUDE_CODE_TOOL_RESULT, TOOL_RESULT)),
        "tool_decision" => Some((CLAUDE_CODE_TOOL_DECISION, TOOL_DECISION)),
        "api_request" => Some((CLAUDE_CODE_API_REQUEST, API_REQUEST)),
        "api_error" => Some((CLAUDE_CODE_API_ERROR, API_ERROR)),
        "api_refusal" => Some((CLAUDE_CODE_API_REFUSAL, API_REFUSAL)),
        "compaction" => Some((CLAUDE_CODE_COMPACTION, COMPACTION)),
        "permission_mode_changed" => Some((CLAUDE_CODE_PERMISSION_MODE_CHANGED, PERMISSION_MODE)),
        _ => None,
    }
}

/// Reads OTLP/JSON log exports. `session` is the Minifactory session the agent was
/// launched for; it goes in the envelope of every event.
#[derive(Debug, Clone, Default)]
pub struct ClaudeCodeAdapter {
    session: Option<String>,
}

impl ClaudeCodeAdapter {
    pub fn new(session: Option<String>) -> Self {
        Self { session }
    }
}

impl Adapter for ClaudeCodeAdapter {
    fn parse(&self, input: &[u8]) -> Result<Vec<Event>, String> {
        let export: Value =
            serde_json::from_slice(input).map_err(|err| format!("not OTLP JSON: {err}"))?;
        let resources = export
            .get("resourceLogs")
            .and_then(Value::as_array)
            .ok_or("no `resourceLogs`: not an OTLP logs export")?;
        let mut events = Vec::new();
        let mut skipped = Vec::new();
        for record in resources
            .iter()
            .flat_map(|resource| list(resource, "scopeLogs"))
            .flat_map(|scope| list(scope, "logRecords"))
        {
            // One record the agent wrote badly must not cost the valid ones of its batch.
            match self.event_of(record) {
                Ok(Some(event)) => events.push(event),
                Ok(None) => {}
                Err(why) => skipped.push(why),
            }
        }
        if events.is_empty() && !skipped.is_empty() {
            return Err(skipped.join("; "));
        }
        Ok(events)
    }
}

fn list<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    value
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

impl ClaudeCodeAdapter {
    fn event_of(&self, record: &Value) -> Result<Option<Event>, String> {
        let attributes = attributes_of(record);
        let name = match attributes.get("event.name").and_then(Value::as_str) {
            Some(name) => name.to_owned(),
            // Older exports carry the name only in the body.
            None => match record
                .pointer("/body/stringValue")
                .and_then(Value::as_str)
                .and_then(|body| body.strip_prefix("claude_code."))
            {
                Some(name) => name.to_owned(),
                None => return Ok(None),
            },
        };
        let Some((kind, fields)) = known(&name) else {
            return Ok(None);
        };
        let nanos: u128 = record
            .get("timeUnixNano")
            .and_then(|time| {
                time.as_str()
                    .map(str::to_owned)
                    .or_else(|| time.as_u64().map(|n| n.to_string()))
            })
            .and_then(|text| text.parse().ok())
            .ok_or_else(|| format!("{name}: the record has no `timeUnixNano`"))?;
        let ms = u64::try_from(nanos / 1_000_000).map_err(|_| format!("{name}: time too far"))?;
        let agent_session = attributes
            .get("session.id")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{name}: the record has no `session.id`"))?;
        let mut data = Map::new();
        data.insert("agent_session".to_owned(), json!(agent_session));
        for (from, to, how) in fields {
            if let Some(value) = convert(attributes.get(*from), *how) {
                data.insert((*to).to_owned(), value);
            }
        }
        // The cost arrives in dollars on exports that predate the micros attribute.
        if kind == CLAUDE_CODE_API_REQUEST
            && !data.contains_key("cost_micros_usd")
            && let Some(dollars) = attributes.get("cost_usd").and_then(number)
        {
            data.insert("cost_micros_usd".to_owned(), json!(micros(dollars)));
        }
        let time = format_rfc3339(i64::try_from(ms).map_err(|_| format!("{name}: time too far"))?);
        let mut event: Event = Envelope::new(
            Ulid::from_parts(ms, id_bits(agent_session, &attributes, &name, nanos)),
            "",
            kind,
            &time,
        );
        event.session = self.session.clone();
        if kind == CLAUDE_CODE_API_REQUEST {
            event.model = data.get("model").and_then(Value::as_str).map(str::to_owned);
        }
        event.data = Some(Value::Object(data));
        Ok(Some(event))
    }
}

/// Dollars to millionths of a dollar, rounded.
fn micros(dollars: f64) -> u64 {
    whole(dollars * 1_000_000.0)
}

/// A non-negative finite number rounded to a whole one; anything else is 0.
fn whole(n: f64) -> u64 {
    if !n.is_finite() || n <= 0.0 {
        return 0;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked non-negative and finite above, and a token count is far below 2^64"
    )]
    let rounded = n.round() as u64;
    rounded
}

/// The random bits of the id: the same record always gets the same ones, so a replay of
/// an export adds nothing.
fn id_bits(session: &str, attributes: &Map<String, Value>, name: &str, nanos: u128) -> u128 {
    let sequence = attributes
        .get("event.sequence")
        .and_then(number)
        .map_or(0, whole);
    let mut hash = Sha256::new();
    hash.update(session.as_bytes());
    hash.update([0]);
    hash.update(name.as_bytes());
    hash.update(nanos.to_le_bytes());
    hash.update(sequence.to_le_bytes());
    let digest = hash.finalize();
    digest
        .iter()
        .take(10)
        .fold(0_u128, |bits, byte| (bits << 8) | u128::from(*byte))
}

/// The attributes of a record as a plain map, each value unwrapped from OTLP's
/// `{"stringValue": ...}` form.
fn attributes_of(record: &Value) -> Map<String, Value> {
    let mut map = Map::new();
    for attribute in list(record, "attributes") {
        let (Some(key), Some(value)) = (
            attribute.get("key").and_then(Value::as_str),
            attribute.get("value"),
        ) else {
            continue;
        };
        if let Some(plain) = unwrap(value) {
            map.insert(key.to_owned(), plain);
        }
    }
    map
}

fn unwrap(value: &Value) -> Option<Value> {
    ["stringValue", "boolValue", "doubleValue"]
        .iter()
        .find_map(|key| value.get(*key).cloned())
        .or_else(|| {
            // 64-bit integers travel as strings in OTLP/JSON, and some exporters send numbers.
            let int = value.get("intValue")?;
            match int {
                Value::String(text) => text.parse::<i64>().ok().map(|n| json!(n)),
                other => Some(other.clone()),
            }
        })
}

fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.as_f64(),
        Value::String(text) => text.trim().parse().ok(),
        Value::Null | Value::Bool(_) | Value::Array(_) | Value::Object(_) => None,
    }
}

fn convert(value: Option<&Value>, how: Kind) -> Option<Value> {
    let value = value?;
    match how {
        Text => value.as_str().map(|text| json!(text)),
        Count => {
            let n = number(value)?;
            (n.is_finite() && n >= 0.0).then(|| json!(whole(n)))
        }
        Flag => match value {
            Value::Bool(flag) => Some(json!(flag)),
            Value::String(text) => match text.as_str() {
                "true" => Some(json!(true)),
                "false" => Some(json!(false)),
                _ => None,
            },
            Value::Null | Value::Number(_) | Value::Array(_) | Value::Object(_) => None,
        },
    }
}
