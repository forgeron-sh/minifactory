//! The project's warehouse: its files, its readability through DuckDB and its survival of
//! a restart. Needs the `duckdb` binary on `PATH`, as the events crate's own tests do.

use minifactory_events::{Envelope, Event, Ulid};
use minifactory_server::Project;
use serde_json::json;

const TIME: &str = "2026-12-05T10:00:00Z";
const MS: i64 = 1_796_464_800_000;

fn event(n: u64, source: &str) -> Event {
    let mut event: Event = Envelope::new(
        Ulid::from_parts(MS.unsigned_abs(), u128::from(n)),
        source,
        "test.event.v1",
        TIME,
    );
    event.data = Some(json!({"n": n}));
    event
}

fn count(project: &Project) -> u64 {
    let table = project
        .warehouse()
        .query("select count(*) as n from events")
        .unwrap();
    table.rows[0][0].as_u64().unwrap()
}

#[test]
fn a_project_is_created_with_its_raw_tier() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    assert!(path.join("warehouse/raw").is_dir());
}

#[test]
fn an_event_sent_twice_is_held_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    let project = Project::open("demo", &path).unwrap();
    let warehouse = project.warehouse();
    let batch = [
        event(1, "test://a"),
        event(2, "test://a"),
        event(1, "test://b"),
    ];
    let first = warehouse.append_batch(&batch, MS).unwrap();
    assert_eq!((first.accepted, first.duplicates), (3, 0));
    assert_eq!(count(&project), 3);
    let again = warehouse.append_batch(&batch, MS).unwrap();
    assert_eq!((again.accepted, again.duplicates), (0, 3));
    assert_eq!(count(&project), 3);
}

#[test]
fn the_events_are_still_there_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    {
        let project = Project::open("demo", &path).unwrap();
        project
            .warehouse()
            .append_batch(&[event(1, "test://a")], MS)
            .unwrap();
    }
    let project = Project::open("demo", &path).unwrap();
    assert_eq!(count(&project), 1);
}

#[test]
fn a_project_made_before_the_warehouse_gets_one_when_opened() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    std::fs::remove_dir_all(path.join("warehouse")).unwrap();
    let project = Project::open("demo", &path).unwrap();
    assert_eq!(count(&project), 0);
}

/// The lines of every raw file: stored events, whatever a view would dedupe.
fn stored_lines(path: &std::path::Path) -> usize {
    let mut lines = 0;
    // After compaction the folder of a day is gone, and with it its lines.
    for day in std::fs::read_dir(path.join("warehouse/raw")).unwrap() {
        for file in std::fs::read_dir(day.unwrap().path()).unwrap() {
            lines += std::fs::read_to_string(file.unwrap().path())
                .unwrap()
                .lines()
                .count();
        }
    }
    lines
}

#[test]
fn a_batch_sent_twice_is_stored_once_even_across_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    let batch = [event(1, "test://a"), event(2, "test://a")];
    {
        let project = Project::open("demo", &path).unwrap();
        project.warehouse().append_batch(&batch, MS).unwrap();
    }
    let project = Project::open("demo", &path).unwrap();
    let again = project.warehouse().append_batch(&batch, MS).unwrap();
    assert_eq!((again.accepted, again.duplicates), (0, 2));
    assert_eq!(stored_lines(&path), 2);
}

#[test]
fn an_invalid_event_is_refused_by_name_and_the_rest_is_stored() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    let project = Project::open("demo", &path).unwrap();
    let mut bad = event(1, "test://a");
    bad.source = String::new();
    let ack = project
        .warehouse()
        .append_batch(&[bad, event(2, "test://a")], MS)
        .unwrap();
    assert_eq!((ack.accepted, ack.refused.len()), (1, 1));
    assert_eq!(stored_lines(&path), 1);
}

mod usage {
    //! Usage records are events, and views of them are valued at read
    //! time. Needs the `duckdb` binary on `PATH`.

    use minifactory_events::usage::usage_event;
    use minifactory_model::usage::{
        Billing, BillingSource, PriceTable, Speed, Tokens, UsageRecord, Valuation,
    };
    use minifactory_server::Project;
    use minifactory_server::usage::UsageBy;

    // 2026-12-05T10:00:00Z.
    const MS: i64 = 1_796_464_800_000;

    const PRICES: &str = r#"
currency = "USD"
[[price]]
provider = "anthropic"
model = "m"
effective_from = "2026-12-01"
input = 3.0
output = 15.0
cache_read = 0.3
cache_write_5m = 3.75
cache_write_1h = 6.0
fast_multiplier = 2.0
"#;

    fn record(session: &str, billing: Billing, speed: Speed, model: &str) -> UsageRecord {
        UsageRecord {
            session: session.to_owned(),
            job: None,
            mission: None,
            at_ms: MS,
            account: None,
            provider: "anthropic".to_owned(),
            model: model.to_owned(),
            speed,
            billing,
            billing_source: BillingSource::Account,
            tokens: Tokens {
                input: 1_000_000,
                output: 100_000,
                ..Tokens::default()
            },
            reported_cost_micros: Some(7),
            extra: Vec::new(),
        }
    }

    fn project(records: &[UsageRecord]) -> (tempfile::TempDir, Project) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("demo");
        Project::create(&path).unwrap();
        let project = Project::open("demo", &path).unwrap();
        let events: Vec<_> = records
            .iter()
            .map(|r| usage_event(r, "test://usage").unwrap())
            .collect();
        let ack = project.warehouse().append_batch(&events, MS).unwrap();
        assert_eq!(ack.accepted, events.len() as u64, "{:?}", ack.refused);
        (dir, project)
    }

    #[test]
    fn a_session_of_a_subscription_span_and_a_metered_fast_span_has_each_and_a_total() {
        let covered = record("SES-0001", Billing::Subscription, Speed::Standard, "m");
        let fast = record("SES-0001", Billing::Metered, Speed::Fast, "m");
        let (_dir, project) = project(&[covered, fast]);
        let prices = PriceTable::parse(PRICES).unwrap();
        let rows = project
            .warehouse()
            .usage_view(UsageBy::Session, &prices)
            .unwrap();
        assert_eq!(rows.len(), 1);
        // 1M x 3 + 0.1M x 15 = 4.5 dollars; the fast span costs twice.
        let totals = &rows[0].totals;
        assert_eq!(totals.subscription_value_micros, 4_500_000);
        assert_eq!(totals.metered_value_micros, 9_000_000);
        assert_eq!(totals.value_micros, 13_500_000);
        assert_eq!(totals.spend_micros, 9_000_000);
        assert_eq!(totals.tokens.total(), 2_200_000);

        let by_billing = project
            .warehouse()
            .usage_view(UsageBy::Billing, &prices)
            .unwrap();
        let keys: Vec<_> = by_billing.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(keys, ["metered", "subscription"]);
    }

    #[test]
    fn a_price_added_later_values_what_was_unpriced_without_rewriting_a_record() {
        let (_dir, project) = project(&[record(
            "SES-0002",
            Billing::Metered,
            Speed::Standard,
            "other",
        )]);
        let none = PriceTable::parse("currency = \"USD\"\n").unwrap();
        let before = project
            .warehouse()
            .usage_view(UsageBy::Model, &none)
            .unwrap();
        assert_eq!(before[0].totals.unpriced_records, 1);
        assert_eq!(before[0].totals.value_micros, 0);
        let later =
            PriceTable::parse(&PRICES.replace("model = \"m\"", "model = \"other\"")).unwrap();
        let after = project
            .warehouse()
            .usage_view(UsageBy::Model, &later)
            .unwrap();
        assert_eq!(after[0].totals.unpriced_records, 0);
        assert_eq!(after[0].totals.value_micros, 4_500_000);
        assert_eq!(
            later.value(&project.warehouse().usage_records().unwrap()[0]),
            Valuation::Valued(4_500_000)
        );
    }

    #[test]
    fn a_span_sent_twice_is_held_once_and_the_session_sums_are_those_of_its_records() {
        let a = record("SES-0003", Billing::Subscription, Speed::Standard, "m");
        let b = record("SES-0003", Billing::Metered, Speed::Fast, "m");
        let (_dir, project) = project(&[a.clone(), b]);
        let again = project
            .warehouse()
            .append_batch(&[usage_event(&a, "test://usage").unwrap()], MS)
            .unwrap();
        assert_eq!((again.accepted, again.duplicates), (0, 1));
        let cost = project
            .warehouse()
            .session_usage("SES-0003")
            .unwrap()
            .unwrap();
        assert_eq!(cost.input_tokens, 2_000_000);
        assert_eq!(cost.output_tokens, 200_000);
        assert_eq!(cost.cost_micros_usd, 14);
        assert_eq!(project.warehouse().session_usage("SES-0009").unwrap(), None);
    }
}

fn open_demo() -> (tempfile::TempDir, std::path::PathBuf, Project) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    let project = Project::open("demo", &path).unwrap();
    (dir, path, project)
}

#[test]
fn a_query_that_writes_is_refused_and_changes_nothing() {
    let (_dir, path, project) = open_demo();
    project
        .warehouse()
        .append_batch(&[event(1, "test://a")], MS)
        .unwrap();
    let outside = path.join("outside.csv");
    let attached = path.join("other.db");
    let queries = [
        "insert into events select * from events".to_owned(),
        format!("copy events to '{}'", outside.display()),
        format!("attach '{}' as other", attached.display()),
        // A statement smuggled in after the closing parenthesis of the wrapper.
        format!(
            "select 1) as t; copy events to '{}'; select * from (select 1",
            outside.display()
        ),
        format!("select * from read_csv('{}')", outside.display()),
        "set enable_external_access = true".to_owned(),
        // Into the warehouse's own directory, which the connection may read.
        format!(
            "select 1) as t; copy (select 1) to '{}/raw/forged.jsonl'; select * from (select 1",
            path.join("warehouse").display()
        ),
        format!("select 1; copy (select 1) to '{}'", outside.display()),
        // A dot command on a line of its own.
        format!("select 1) as t;\n.shell touch {}\n--", outside.display()),
        format!("select 1\n.shell touch {}", outside.display()),
    ];
    for sql in queries {
        assert!(project.warehouse().query(&sql).is_err(), "{sql}");
    }
    assert!(!outside.exists());
    assert!(!attached.exists());
    assert!(!path.join("warehouse/raw/forged.jsonl").exists());
    assert_eq!(count(&project), 1);
    assert_eq!(stored_lines(&path), 1);
}

#[test]
fn a_query_past_its_time_limit_is_stopped_with_one_line() {
    let (_dir, _path, project) = open_demo();
    let slow = "select sum(a.range * b.range) from range(100000) a, range(1000000) b";
    let started = std::time::Instant::now();
    let err = project
        .warehouse()
        .query_within(slow, std::time::Duration::from_millis(300))
        .unwrap_err()
        .to_string();
    assert!(err.contains("limit"), "{err}");
    assert!(!err.contains('\n'), "{err}");
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
    assert_eq!(count(&project), 0);
}

#[test]
fn an_old_event_sent_again_after_compaction_is_held_once() {
    let (_dir, path, project) = open_demo();
    let batch = [event(1, "test://a"), event(2, "test://a")];
    project.warehouse().append_batch(&batch, MS).unwrap();
    // Two days later the day of the events is closed and becomes Parquet.
    let later = MS + 2 * 86_400_000;
    let compacted = project.warehouse().compact(later).unwrap();
    assert_eq!(compacted.days, ["2026-12-05"]);
    assert_eq!(stored_lines(&path), 0);
    assert_eq!(count(&project), 2);
    drop(project);
    // A restart reads what the warehouse holds from the Parquet files too.
    let project = Project::open("demo", &path).unwrap();
    let again = project.warehouse().append_batch(&batch, later).unwrap();
    assert_eq!((again.accepted, again.duplicates), (0, 2));
    assert_eq!(count(&project), 2);
    assert_eq!(stored_lines(&path), 0);
}

mod alerts {
    //! The server runs the project's alert rules over what it appends (MIS-0259).

    use std::time::{Duration, Instant};

    use super::*;

    const FAILURES: &str = r#"name = "many-events"
query = "select cast(source as varchar) as grp, count(*) as value, count(*) as n from events where time >= {since} group by 1"
threshold = 1
window = "3650d"
severity = "inbox"
annotation = "more events than one"
"#;

    fn rules(path: &std::path::Path, files: &[(&str, &str)]) {
        let dir = path.join("rules/alerts");
        std::fs::create_dir_all(&dir).unwrap();
        for (name, text) in files {
            std::fs::write(dir.join(name), text).unwrap();
        }
    }

    fn fired(project: &Project) -> u64 {
        let table = project
            .warehouse()
            .query("select count(*) from events where type like '%alert.fired%'")
            .unwrap();
        table.rows[0][0].as_u64().unwrap()
    }

    #[test]
    fn a_batch_matching_a_rule_writes_one_alert_and_the_same_cause_again_none() {
        let (_dir, path, project) = open_demo();
        rules(&path, &[("many.toml", FAILURES)]);
        let warehouse = project.warehouse();
        warehouse
            .append_batch(&[event(1, "test://a"), event(2, "test://a")], MS)
            .unwrap();
        let run = warehouse.evaluate_alerts(MS).unwrap();
        assert_eq!((run.rules, run.fired.len()), (1, 1));
        assert!(run.unreadable.is_empty());
        assert_eq!(fired(&project), 1);
        warehouse
            .append_batch(&[event(3, "test://a")], MS)
            .unwrap();
        let again = warehouse.evaluate_alerts(MS + 1_000).unwrap();
        assert!(again.fired.is_empty(), "the cause is the same");
        assert_eq!(fired(&project), 1);
    }

    #[test]
    fn an_append_evaluates_the_rules_without_waiting_for_them() {
        let (_dir, path, project) = open_demo();
        rules(&path, &[("many.toml", FAILURES)]);
        let warehouse = project.warehouse();
        warehouse
            .append_batch(&[event(1, "test://a"), event(2, "test://a")], MS)
            .unwrap();
        warehouse.evaluate_later(MS);
        assert!(warehouse.wait_for_alerts(Duration::from_secs(60)));
        assert_eq!(fired(&project), 1);
    }

    #[test]
    fn a_rule_file_that_does_not_parse_is_reported_and_the_others_run() {
        let (_dir, path, project) = open_demo();
        rules(
            &path,
            &[("a-broken.toml", "name = \n"), ("many.toml", FAILURES)],
        );
        let warehouse = project.warehouse();
        warehouse
            .append_batch(&[event(1, "test://a"), event(2, "test://a")], MS)
            .unwrap();
        let run = warehouse.evaluate_alerts(MS).unwrap();
        assert_eq!(run.rules, 1);
        assert_eq!(run.fired.len(), 1);
        assert_eq!(run.unreadable.len(), 1, "{:?}", run.unreadable);
        assert!(run.unreadable[0].contains("a-broken.toml"));
    }

    #[test]
    fn appending_does_not_wait_for_a_slow_evaluation() {
        let (_dir, path, project) = open_demo();
        let slow = FAILURES.replace(
            "count(*) as value",
            "(select sum(x) from range(2000000000) t(x)) as value",
        );
        rules(&path, &[("slow.toml", &slow)]);
        let warehouse = project.warehouse();
        warehouse
            .append_batch(&[event(1, "test://a"), event(2, "test://a")], MS)
            .unwrap();
        warehouse.evaluate_later(MS);
        let started = Instant::now();
        warehouse
            .append_batch(&[event(3, "test://a")], MS)
            .unwrap();
        let appended = started.elapsed();
        assert!(
            !warehouse.wait_for_alerts(Duration::from_millis(1)),
            "the evaluation is still running"
        );
        let waited = Instant::now();
        assert!(warehouse.wait_for_alerts(Duration::from_secs(120)));
        assert!(
            appended < waited.elapsed(),
            "append took {appended:?}, the evaluation {:?}",
            waited.elapsed()
        );
    }
}
