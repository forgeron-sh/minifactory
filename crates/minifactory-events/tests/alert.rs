//! Alert rules, with a fixed clock.

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use minifactory_events::alert::{
    GroupState, Observation, Observed, Rule, Severity, Transition, evaluate,
};
use minifactory_events::write::Writer;
use serde_json::json;

const MINUTE: i64 = 60_000;

fn rule(extra: &str) -> Rule {
    Rule::parse(
        &format!(
            "name = \"check-failures\"\n\
             query = \"select mission as grp, count(*) as value, count(*) as n from events where time >= {{since}} group by 1\"\n\
             threshold = 2\nwindow = \"1d\"\nseverity = \"inbox\"\nannotation = \"read the view check_failures\"\n{extra}"
        ),
        Path::new("check-failures.toml"),
    )
    .expect("a rule")
}

fn seen(value: f64, count: u64) -> Observed {
    let mut long = BTreeMap::new();
    long.insert("MIS-0001".to_owned(), Observation { value, count });
    Observed {
        long: long.clone(),
        short: long,
    }
}

#[test]
fn a_rule_fires_after_for_and_not_before() {
    let rule = rule("for = \"10m\"");
    let (state, fired) = rule.step(&seen(3.0, 3), &BTreeMap::new(), 0);
    assert!(fired.is_empty());
    assert_eq!(state["MIS-0001"], GroupState::Pending { since: 0 });
    let (state, fired) = rule.step(&seen(3.0, 3), &state, 9 * MINUTE);
    assert!(fired.is_empty(), "nine minutes is not ten");
    let (state, fired) = rule.step(&seen(3.0, 3), &state, 10 * MINUTE);
    assert!(
        matches!(&fired[..], [Transition::Fired { since: 0, .. }]),
        "{fired:?}"
    );
    assert!(matches!(state["MIS-0001"], GroupState::Firing { .. }));
}

#[test]
fn a_pending_rule_that_stops_holding_starts_over() {
    let rule = rule("for = \"10m\"");
    let (state, _) = rule.step(&seen(3.0, 3), &BTreeMap::new(), 0);
    let (state, _) = rule.step(&seen(1.0, 3), &state, 5 * MINUTE);
    assert!(state.is_empty());
    let (state, fired) = rule.step(&seen(3.0, 3), &state, 11 * MINUTE);
    assert!(fired.is_empty());
    assert_eq!(
        state["MIS-0001"],
        GroupState::Pending { since: 11 * MINUTE }
    );
}

#[test]
fn a_rule_does_not_fire_under_min_count() {
    let rule = rule("min_count = 5");
    let (state, fired) = rule.step(&seen(4.0, 4), &BTreeMap::new(), 0);
    assert!(fired.is_empty());
    assert!(state.is_empty());
    let (_, fired) = rule.step(&seen(5.0, 5), &state, MINUTE);
    assert_eq!(fired.len(), 1);
}

#[test]
fn a_rule_resolves_after_keep_firing_for() {
    let rule = rule("keep_firing_for = \"30m\"");
    let (state, fired) = rule.step(&seen(3.0, 3), &BTreeMap::new(), 0);
    assert_eq!(fired.len(), 1);
    let (state, resolved) = rule.step(&seen(0.0, 0), &state, 10 * MINUTE);
    assert!(resolved.is_empty());
    let (state, resolved) = rule.step(&seen(0.0, 0), &state, 29 * MINUTE);
    assert!(resolved.is_empty(), "29 minutes is not 30");
    let (state, resolved) = rule.step(&Observed::default(), &state, 30 * MINUTE);
    assert!(
        matches!(&resolved[..], [Transition::Resolved { .. }]),
        "{resolved:?}"
    );
    assert!(state.is_empty());
}

#[test]
fn the_short_window_resets_fast() {
    let rule = rule("short_window = \"1h\"");
    let mut observed = seen(3.0, 3);
    observed.short.insert(
        "MIS-0001".to_owned(),
        Observation {
            value: 0.0,
            count: 0,
        },
    );
    let (state, fired) = rule.step(&observed, &BTreeMap::new(), 0);
    assert!(fired.is_empty(), "the long window alone is not enough");
    assert!(state.is_empty());
}

#[test]
fn a_rule_file_is_checked() {
    let path = Path::new("bad.toml");
    let base = "name = \"x\"\nthreshold = 1\nseverity = \"inspection\"\n";
    let err = Rule::parse(
        &format!("{base}query = \"select 1\"\nwindow = \"1d\"\n"),
        path,
    )
    .expect_err("no since");
    assert!(err.to_string().contains("{since}"), "{err}");
    let err = Rule::parse(
        &format!("{base}query = \"{{since}}\"\nwindow = \"one day\"\n"),
        path,
    )
    .expect_err("bad window");
    assert!(err.to_string().contains("`window`"), "{err}");
    let ok = Rule::parse(
        &format!("{base}query = \"{{since}}\"\nwindow = \"2h\"\n"),
        path,
    )
    .expect("a rule");
    assert_eq!(ok.severity, Severity::Inspection);
    assert_eq!(ok.window_ms, 120 * MINUTE);
}

#[test]
fn each_transition_is_an_event_of_the_warehouse() {
    let (_dir, warehouse) = common::warehouse();
    let at = "2026-12-04T10:00:00Z";
    let mut writer = Writer::new(&warehouse, "w");
    for n in 0..3 {
        let mut event = common::simple(n, at);
        event.mission = Some("MIS-0001".to_owned());
        writer.append(&event, common::ms(at)).expect("appended");
    }
    let rules = [rule("")];
    let now = common::ms("2026-12-04T11:00:00Z");
    let events = evaluate(
        &warehouse,
        &rules,
        "minifactory://events/host",
        now,
        &mut writer,
    )
    .expect("evaluated");
    assert_eq!(events.len(), 1);
    let fired = &events[0];
    assert_eq!(fired.kind, "dev.minifactory.events.alert.fired.v1");
    assert_eq!(fired.subject.as_deref(), Some("check-failures"));
    let data = fired.data.as_ref().expect("data");
    assert_eq!(data["group"], json!("MIS-0001"));
    assert_eq!(data["value"], json!(3.0));
    assert_eq!(data["severity"], json!("inbox"));
    fired.validate().expect("a valid event");
    let held = warehouse
        .query("select count(*) as n from events where type like '%alert.fired%'")
        .expect("the query");
    assert_eq!(
        held.rows,
        vec![vec![json!(1)]],
        "the transition is in the warehouse"
    );
    // A day later nothing is in the window: with no keep_firing_for, it resolves.
    let later = common::ms("2026-12-05T12:00:00Z");
    let events = evaluate(
        &warehouse,
        &rules,
        "minifactory://events/host",
        later,
        &mut writer,
    )
    .expect("evaluated");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, "dev.minifactory.events.alert.resolved.v1");
}
