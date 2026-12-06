//! Usage records of a session (DEC-0112), made from what the agent's telemetry says and
//! carried as events of the warehouse.

use std::collections::BTreeMap;
use std::collections::HashSet;

use minifactory_model::event::registry::{CLAUDE_CODE_API_REQUEST, USAGE_RECORDED};
use minifactory_model::event::time::{format_rfc3339, parse_rfc3339};
use minifactory_model::usage::{Billing, BillingSource, Speed, Tokens, UsageRecord};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::{Envelope, Event, Ulid};

/// What the receiver knows about a session that its events do not say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub session: String,
    pub job: Option<String>,
    pub mission: Option<String>,
    pub account: Option<String>,
    pub provider: String,
    /// The account's billing, which stands until a source says a span was not covered.
    pub billing: Billing,
}

/// One record per model and speed among the model requests of `events`.
///
/// Claude Code's export marks only fast mode (`speed = "fast"`), and a subscription pays
/// for fast mode from usage credits, past the plan's allowance. A fast request is therefore
/// `metered`, as the agent reported. Every other request takes the span's billing with
/// `billing_source = account`: the export does not say when a standard request went past
/// the allowance, and that is not inferred. A request with no `speed` is standard.
/// <https://code.claude.com/docs/en/monitoring-usage> and
/// <https://code.claude.com/docs/en/fast-mode>, read on 2026-12-05. `at_ms` is the latest request, and
/// a request whose time cannot be read counts at the epoch. The caller passes only the
/// requests not yet sent: a record's event id does not hold its counts, so a later span
/// of the same session is a new event and a resent whole session would count twice.
pub fn usage_of(events: &[Event], span: &Span) -> Vec<UsageRecord> {
    let mut by_model: BTreeMap<(String, bool), UsageRecord> = BTreeMap::new();
    // A resent export carries the same ids: each request counts once.
    let mut counted: HashSet<&str> = HashSet::new();
    for event in events.iter().filter(|e| e.kind == CLAUDE_CODE_API_REQUEST) {
        if !counted.insert(event.id.as_str()) {
            continue;
        }
        let Some(data) = &event.data else { continue };
        let count = |key: &str| data.get(key).and_then(Value::as_u64).unwrap_or(0);
        let model = data
            .get("model")
            .and_then(Value::as_str)
            // An absent model stays absent (empty), as in the session's cost.
            .unwrap_or("");
        let fast = data.get("speed").and_then(Value::as_str) == Some("fast");
        let at_ms = parse_rfc3339(&event.time).unwrap_or(0);
        let record = by_model
            .entry((model.to_owned(), fast))
            .or_insert_with(|| UsageRecord {
                session: span.session.clone(),
                job: span.job.clone(),
                mission: span.mission.clone(),
                at_ms,
                account: span.account.clone(),
                provider: span.provider.clone(),
                model: model.to_owned(),
                speed: if fast { Speed::Fast } else { Speed::Standard },
                billing: if fast { Billing::Metered } else { span.billing },
                billing_source: if fast {
                    BillingSource::Reported
                } else {
                    BillingSource::Account
                },
                tokens: Tokens::default(),
                reported_cost_micros: None,
                extra: Vec::new(),
            });
        record.at_ms = record.at_ms.max(at_ms);
        record.tokens.add(&Tokens {
            input: count("input_tokens"),
            output: count("output_tokens"),
            cache_read: count("cache_read_tokens"),
            // Claude Code does not split its cache writes by lifetime.
            cache_write_5m: count("cache_creation_tokens"),
            cache_write_1h: 0,
        });
        if let Some(cost) = data.get("cost_micros_usd").and_then(Value::as_u64) {
            record.reported_cost_micros = Some(
                record
                    .reported_cost_micros
                    .unwrap_or(0)
                    .saturating_add(cost),
            );
        }
    }
    by_model.into_values().collect()
}

/// The event that carries `record`. Its id depends on what the record is a span of, so the
/// same span sent twice is one event. `source` names the machine or runner that made it.
pub fn usage_event(record: &UsageRecord, source: &str) -> Result<Event, serde_json::Error> {
    let mut hash = Sha256::new();
    for part in [
        record.session.as_str(),
        record.provider.as_str(),
        record.model.as_str(),
        &format!("{:?}{:?}", record.billing, record.speed),
        &record.at_ms.to_string(),
    ] {
        hash.update(part.as_bytes());
        hash.update([0]);
    }
    let bits = hash
        .finalize()
        .iter()
        .take(10)
        .fold(0_u128, |bits, byte| (bits << 8) | u128::from(*byte));
    let mut event: Event = Envelope::new(
        Ulid::from_parts(record.at_ms.unsigned_abs(), bits),
        source,
        USAGE_RECORDED,
        &format_rfc3339(record.at_ms),
    );
    event.session = Some(record.session.clone());
    event.mission = record.mission.clone();
    event.model = Some(record.model.clone());
    event.data = Some(serde_json::to_value(record)?);
    Ok(event)
}

/// The events of a session's usage: one per record of `usage_of`, or, when the agent
/// reported no request, one zero record flagged `reported_nothing` so the session is not
/// mistaken for one that was never counted (DEC-0112). The flag is a key of the event's data
/// that [`UsageRecord`] does not carry. `at_ms` dates the zero record.
pub fn usage_events(
    events: &[Event],
    span: &Span,
    source: &str,
    at_ms: i64,
) -> Result<Vec<Event>, serde_json::Error> {
    let records = usage_of(events, span);
    if !records.is_empty() {
        return records
            .iter()
            .map(|record| usage_event(record, source))
            .collect();
    }
    let zero = UsageRecord {
        session: span.session.clone(),
        job: span.job.clone(),
        mission: span.mission.clone(),
        at_ms,
        account: span.account.clone(),
        provider: span.provider.clone(),
        model: String::new(),
        speed: Speed::Standard,
        billing: span.billing,
        billing_source: BillingSource::Account,
        tokens: Tokens::default(),
        reported_cost_micros: None,
        extra: Vec::new(),
    };
    let mut event = usage_event(&zero, source)?;
    if let Some(Value::Object(data)) = event.data.as_mut() {
        data.insert("reported_nothing".to_owned(), Value::Bool(true));
    }
    Ok(vec![event])
}
