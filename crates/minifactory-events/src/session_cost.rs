//! A session's cost: the sums of what its `claude-code` events say the agent used, so
//! Cost needs no estimate (DEC-0087).

use std::collections::{BTreeMap, HashSet};

use minifactory_model::SessionCost;
use minifactory_model::event::registry::CLAUDE_CODE_API_REQUEST;

use crate::Event;

/// The model, tokens and cost of the model requests among `events`. `None` when there is
/// none: a session with no telemetry has no cost, not a cost of zero.
pub fn cost_of(events: &[Event]) -> Option<SessionCost> {
    let mut cost = SessionCost::default();
    let mut seen = false;
    // Output tokens per model, to name the one that did most of the work.
    let mut by_model: BTreeMap<&str, u64> = BTreeMap::new();
    // A resent export carries the same ids: each request counts once.
    let mut counted: HashSet<&str> = HashSet::new();
    for event in events.iter().filter(|e| e.kind == CLAUDE_CODE_API_REQUEST) {
        if !counted.insert(event.id.as_str()) {
            continue;
        }
        let Some(data) = &event.data else { continue };
        let count = |key: &str| {
            data.get(key)
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0)
        };
        seen = true;
        cost.input_tokens = cost.input_tokens.saturating_add(count("input_tokens"));
        cost.output_tokens = cost.output_tokens.saturating_add(count("output_tokens"));
        cost.cached_input_tokens = cost
            .cached_input_tokens
            .saturating_add(count("cache_read_tokens"));
        cost.cache_creation_tokens = cost
            .cache_creation_tokens
            .saturating_add(count("cache_creation_tokens"));
        cost.cost_micros_usd = cost
            .cost_micros_usd
            .saturating_add(count("cost_micros_usd"));
        if let Some(model) = data.get("model").and_then(serde_json::Value::as_str) {
            let used = by_model.entry(model).or_insert(0);
            *used = used.saturating_add(count("output_tokens"));
        }
    }
    if !seen {
        return None;
    }
    // The first of equal totals, in name order, so the answer does not depend on arrival.
    cost.model = by_model
        .iter()
        .fold(None::<(&str, u64)>, |best, (model, used)| match best {
            Some((_, most)) if most >= *used => best,
            Some(_) | None => Some((model, *used)),
        })
        .map(|(model, _)| model.to_owned());
    Some(cost)
}
