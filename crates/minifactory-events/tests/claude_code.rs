//! The `claude-code` source: a recorded OTLP export of one session, replayed through a
//! receiver, becomes events keyed by the session, and their sums become its cost.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use minifactory_events::Event;
use minifactory_events::claude_code_source::ClaudeCodeAdapter;
use minifactory_events::otlp::{Receiver, allowed, wants_receiver};
use minifactory_events::session_cost::cost_of;
use minifactory_events::source::Adapter;
use minifactory_model::SessionCost;
use serde_json::Value;

const FIRST: &str = include_str!("fixtures/otlp-logs-1.json");
const SECOND: &str = include_str!("fixtures/otlp-logs-2.json");
const SESSION: &str = "SES-0007";

/// What one POST to the receiver answered: the status line and the body.
fn post(receiver: &Receiver, path: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(receiver.address()).expect("the receiver listens");
    write!(
        stream,
        "POST {path} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .expect("the request is sent");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("an answer");
    answer
}

fn replayed() -> Vec<Event> {
    let receiver = Receiver::start(SESSION).expect("a receiver");
    assert!(post(&receiver, "/v1/logs", FIRST).starts_with("HTTP/1.1 200"));
    assert!(post(&receiver, "/v1/logs", SECOND).starts_with("HTTP/1.1 200"));
    let received = receiver.finish();
    assert!(received.refused.is_empty(), "{:?}", received.refused);
    received.events
}

fn of_type<'a>(events: &'a [Event], name: &str) -> Vec<&'a Event> {
    let kind = format!("dev.minifactory.claude_code.{name}.v1");
    events.iter().filter(|event| event.kind == kind).collect()
}

fn field<'a>(event: &'a Event, key: &str) -> &'a Value {
    event
        .data
        .as_ref()
        .and_then(|data| data.get(key))
        .unwrap_or(&Value::Null)
}

#[test]
fn a_recorded_export_becomes_events_keyed_by_the_session() {
    let events = replayed();
    assert_eq!(events.len(), 8, "{events:#?}");
    for event in &events {
        assert_eq!(event.session.as_deref(), Some(SESSION));
        assert_eq!(
            field(event, "agent_session"),
            "7c1f3a52-0000-4000-8000-00000000c0de"
        );
        // The ingest pipeline stamps the source of a run; the rest is the adapter's.
        let mut stamped = event.clone();
        stamped.source = "minifactory://claude-code/host".to_owned();
        stamped.validate().expect("a valid envelope");
    }
    let tools = of_type(&events, "tool_result");
    assert_eq!(tools.len(), 2);
    let bash = tools
        .iter()
        .find(|event| field(event, "tool_name") == "Bash")
        .expect("the Bash call");
    assert_eq!(field(bash, "duration_ms"), 2500);
    assert_eq!(field(bash, "success"), true);
    let failed = tools
        .iter()
        .find(|event| field(event, "tool_name") == "Edit")
        .expect("the Edit call");
    assert_eq!(field(failed, "success"), false);
    assert_eq!(field(failed, "error_type"), "PermissionDenied");
    let rejected = of_type(&events, "tool_decision");
    assert_eq!(field(rejected[0], "decision"), "reject");
    assert_eq!(field(rejected[0], "source"), "user_reject");
    assert_eq!(
        field(of_type(&events, "compaction")[0], "pre_tokens"),
        150_000
    );
    assert_eq!(
        field(of_type(&events, "permission_mode_changed")[0], "to_mode"),
        "acceptEdits"
    );
    assert_eq!(field(of_type(&events, "api_error")[0], "status_code"), 529);
    let requests = of_type(&events, "api_request");
    assert_eq!(requests.len(), 2);
    assert_eq!(field(requests[0], "cost_micros_usd"), 12_300);
}

#[test]
fn prompts_and_tool_details_never_reach_an_event() {
    let text = serde_json::to_string(&replayed()).expect("events as JSON");
    for leaked in ["REDACTED", "cat /home/dev", "dev@example.com", "prompt"] {
        assert!(!text.contains(leaked), "{leaked} is in {text}");
    }
}

#[test]
fn the_same_export_gives_the_same_ids() {
    let adapter = ClaudeCodeAdapter::new(Some(SESSION.to_owned()));
    let first = adapter.parse(FIRST.as_bytes()).expect("parsed");
    let again = adapter.parse(FIRST.as_bytes()).expect("parsed again");
    let ids = |events: &[Event]| events.iter().map(|e| e.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&first), ids(&again));
    let mut sorted = ids(&first);
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), first.len(), "two events share an id");
}

#[test]
fn a_session_cost_is_the_sum_of_its_requests() {
    assert_eq!(
        cost_of(&replayed()),
        Some(SessionCost {
            model: Some("claude-sonnet-5-5".to_owned()),
            input_tokens: 1_400,
            output_tokens: 350,
            cached_input_tokens: 6_000,
            cache_creation_tokens: 800,
            cost_micros_usd: 13_000,
        })
    );
    assert_eq!(cost_of(&[]), None);
}

#[test]
fn only_claude_code_starts_a_receiver() {
    assert!(wants_receiver("claude"));
    assert!(wants_receiver("/usr/local/bin/claude"));
    assert!(!wants_receiver("fake-agent"));
    assert!(!wants_receiver("/opt/codex"));
}

#[test]
fn the_receiver_serves_loopback_only() {
    let loopback: SocketAddr = "127.0.0.1:40000".parse().expect("an address");
    let loopback6: SocketAddr = "[::1]:40000".parse().expect("an address");
    let lan: SocketAddr = "192.168.1.20:40000".parse().expect("an address");
    let public: SocketAddr = "203.0.113.9:40000".parse().expect("an address");
    assert!(allowed(loopback) && allowed(loopback6));
    assert!(!allowed(lan) && !allowed(public));
    let receiver = Receiver::start(SESSION).expect("a receiver");
    assert!(receiver.address().ip().is_loopback());
    receiver.finish();
}

#[test]
fn a_payload_that_is_not_otlp_is_refused_and_named() {
    let receiver = Receiver::start(SESSION).expect("a receiver");
    assert!(post(&receiver, "/v1/logs", "not json").starts_with("HTTP/1.1 400"));
    assert!(post(&receiver, "/v1/metrics", "{}").starts_with("HTTP/1.1 200"));
    assert!(post(&receiver, "/elsewhere", "{}").starts_with("HTTP/1.1 404"));
    let received = receiver.finish();
    assert!(received.events.is_empty());
    assert_eq!(received.refused.len(), 1);
}

#[test]
fn the_agent_is_told_where_to_export_and_to_keep_prompts_off() {
    let receiver = Receiver::start(SESSION).expect("a receiver");
    let env = receiver.env();
    let get = |key: &str| {
        env.iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value.clone())
    };
    assert_eq!(get("CLAUDE_CODE_ENABLE_TELEMETRY").as_deref(), Some("1"));
    assert_eq!(get("OTEL_LOGS_EXPORTER").as_deref(), Some("otlp"));
    assert_eq!(
        get("OTEL_EXPORTER_OTLP_PROTOCOL").as_deref(),
        Some("http/json")
    );
    assert_eq!(get("OTEL_LOG_USER_PROMPTS").as_deref(), Some("0"));
    assert_eq!(
        get("OTEL_EXPORTER_OTLP_ENDPOINT"),
        Some(format!("http://{}", receiver.address()))
    );
    receiver.finish();
}

#[test]
fn one_bad_record_keeps_the_valid_ones_of_its_batch() {
    let mut export: Value = serde_json::from_str(FIRST).expect("the fixture");
    let records = export
        .pointer_mut("/resourceLogs/0/scopeLogs/0/logRecords")
        .and_then(Value::as_array_mut)
        .expect("records");
    let mut broken = records[1].clone();
    broken["attributes"] = Value::Array(Vec::new());
    records.push(broken);
    let adapter = ClaudeCodeAdapter::new(None);
    let events = adapter
        .parse(export.to_string().as_bytes())
        .expect("parsed");
    assert_eq!(events.len(), 4);
}

#[test]
fn a_resent_export_counts_once_in_the_cost() {
    let adapter = ClaudeCodeAdapter::new(None);
    let mut events = adapter.parse(FIRST.as_bytes()).expect("parsed");
    events.extend(adapter.parse(FIRST.as_bytes()).expect("parsed again"));
    assert_eq!(cost_of(&events).map(|cost| cost.output_tokens), Some(300));
}

#[test]
fn the_requests_of_a_session_become_one_usage_record_per_model_that_sums_to_its_cost() {
    use minifactory_events::usage::{Span, usage_event, usage_of};
    use minifactory_model::usage::{Billing, BillingSource, Speed, session_cost};

    let span = Span {
        session: SESSION.to_owned(),
        job: None,
        mission: None,
        account: Some("main".to_owned()),
        provider: "anthropic".to_owned(),
        billing: Billing::Subscription,
    };
    let events = replayed();
    let records = usage_of(&events, &span);
    assert!(!records.is_empty());
    assert!(records.iter().all(|r| {
        r.billing == Billing::Subscription
            && r.billing_source == BillingSource::Account
            && r.speed == Speed::Standard
    }));
    assert_eq!(session_cost(&records), cost_of(&events));
    // A record becomes an event whose id depends only on the span it covers.
    let first = usage_event(&records[0], "test://usage").expect("an event");
    let again = usage_event(&records[0], "test://usage").expect("an event");
    assert_eq!(first.id, again.id);
    assert_eq!(first.session.as_deref(), Some(SESSION));
}
