//! Usage records of a replayed `claude-code` export: which spans a subscription covers and
//! which are metered. The exports are built by hand to follow the attributes of
//! <https://code.claude.com/docs/en/monitoring-usage>, as no recording of a session with
//! fast mode on a subscription account was available.

use minifactory_events::Event;
use minifactory_events::claude_code_source::ClaudeCodeAdapter;
use minifactory_events::source::Adapter;
use minifactory_events::usage::{Span, usage_of};
use minifactory_model::usage::{Billing, BillingSource, Speed, Tokens, UsageRecord};
use serde_json::{Value, json};

/// One `api_request` log record. `speed` of `None` leaves the attribute out, as an older
/// Claude Code does.
fn request(sequence: u64, model: &str, speed: Option<&str>, tokens: [u64; 4]) -> Value {
    let mut attributes = vec![
        ("event.name", json!({"stringValue": "api_request"})),
        ("session.id", json!({"stringValue": "agent-1"})),
        ("event.sequence", json!({"intValue": sequence.to_string()})),
        ("model", json!({"stringValue": model})),
        ("input_tokens", json!({"intValue": tokens[0].to_string()})),
        ("output_tokens", json!({"intValue": tokens[1].to_string()})),
        (
            "cache_read_tokens",
            json!({"intValue": tokens[2].to_string()}),
        ),
        (
            "cache_creation_tokens",
            json!({"intValue": tokens[3].to_string()}),
        ),
    ];
    if let Some(speed) = speed {
        attributes.push(("speed", json!({"stringValue": speed})));
    }
    json!({
        "timeUnixNano": (1_796_472_000_000_000_000_u64 + sequence * 1_000_000_000).to_string(),
        "attributes": attributes
            .into_iter()
            .map(|(key, value)| json!({"key": key, "value": value}))
            .collect::<Vec<_>>(),
    })
}

fn export(records: Vec<Value>) -> Vec<Event> {
    let body = json!({"resourceLogs": [{"scopeLogs": [{"logRecords": records}]}]});
    ClaudeCodeAdapter::new(Some("SES-0001".to_owned()))
        .parse(body.to_string().as_bytes())
        .expect("a valid export")
}

fn span(billing: Billing) -> Span {
    Span {
        session: "SES-0001".to_owned(),
        job: None,
        mission: None,
        account: Some("main".to_owned()),
        provider: "anthropic".to_owned(),
        billing,
    }
}

fn sum(records: &[UsageRecord]) -> Tokens {
    let mut total = Tokens::default();
    for record in records {
        total.add(&record.tokens);
    }
    total
}

const SONNET: &str = "claude-sonnet-5-5";
const OPUS: &str = "claude-opus-5-5";

#[test]
fn a_subscription_session_with_no_marker_is_one_subscription_record_from_the_account() {
    let events = export(vec![
        request(1, SONNET, Some("normal"), [10, 20, 30, 40]),
        request(2, SONNET, None, [1, 2, 3, 4]),
    ]);
    let records = usage_of(&events, &span(Billing::Subscription));
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].billing, Billing::Subscription);
    assert_eq!(records[0].billing_source, BillingSource::Account);
    assert_eq!(records[0].speed, Speed::Standard);
}

#[test]
fn fast_requests_are_a_metered_record_apart_from_the_standard_ones() {
    let events = export(vec![
        request(1, OPUS, Some("normal"), [10, 20, 30, 40]),
        request(2, OPUS, Some("fast"), [100, 200, 300, 400]),
        request(3, OPUS, Some("fast"), [1, 1, 1, 1]),
    ]);
    let records = usage_of(&events, &span(Billing::Subscription));
    assert_eq!(records.len(), 2, "{records:?}");
    let standard = records.iter().find(|r| r.speed == Speed::Standard);
    let fast = records.iter().find(|r| r.speed == Speed::Fast);
    let (Some(standard), Some(fast)) = (standard, fast) else {
        panic!("one record of each speed: {records:?}");
    };
    assert_eq!(standard.billing, Billing::Subscription);
    assert_eq!(standard.billing_source, BillingSource::Account);
    assert_eq!(standard.tokens.input, 10);
    assert_eq!(fast.billing, Billing::Metered);
    assert_eq!(fast.billing_source, BillingSource::Reported);
    assert_eq!(fast.tokens.input, 101);
    assert_eq!(fast.tokens.output, 201);
}

#[test]
fn an_api_key_account_gives_only_metered_records() {
    let events = export(vec![
        request(1, SONNET, Some("normal"), [10, 20, 30, 40]),
        request(2, OPUS, Some("fast"), [1, 2, 3, 4]),
        request(3, OPUS, None, [5, 6, 7, 8]),
    ]);
    let records = usage_of(&events, &span(Billing::Metered));
    assert_eq!(records.len(), 3, "{records:?}");
    assert!(records.iter().all(|r| r.billing == Billing::Metered));
}

#[test]
fn the_records_sum_to_the_tokens_of_the_export_for_every_kind() {
    let events = export(vec![
        request(1, SONNET, Some("normal"), [10, 20, 30, 40]),
        request(2, OPUS, Some("fast"), [100, 200, 300, 400]),
        request(3, OPUS, Some("normal"), [1, 2, 3, 4]),
        request(4, SONNET, Some("fast"), [7, 8, 9, 10]),
    ]);
    let records = usage_of(&events, &span(Billing::Subscription));
    let total = sum(&records);
    assert_eq!(total.input, 118);
    assert_eq!(total.output, 230);
    assert_eq!(total.cache_read, 342);
    assert_eq!(total.cache_write_5m, 454);
    assert_eq!(total.cache_write_1h, 0);
}
