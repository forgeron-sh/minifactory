//! Sources and the `cli` adapter, by replaying a recorded store log.

#[expect(
    dead_code,
    reason = "the replay needs only the warehouse and the clock"
)]
mod common;

use std::fs;

use minifactory_events::Warehouse;
use minifactory_events::cli_source::CliAdapter;
use minifactory_events::scrub::Scrubber;
use minifactory_events::source::{Ingested, SourceKind, Sources, Stamp, ingest};
use minifactory_events::write::Writer;
use serde_json::Value;

/// `minifactory log --json` of a repository where a mission was written, validated,
/// started, reviewed and closed.
const RECORDED: &str = include_str!("fixtures/store-log.json");
/// What the adapter writes for it.
const EXPECTED: &str = include_str!("fixtures/store-log.events.jsonl");
const NOW: &str = "2026-12-04T12:00:00Z";
const SOURCE: &str = "minifactory://cli/host";

fn stamp() -> Stamp {
    Stamp {
        name: "cli".to_owned(),
        source: SOURCE.to_owned(),
        project: Some("demo".to_owned()),
        cliversion: Some("0.1.0".to_owned()),
        instrversion: Some("7".to_owned()),
        now_ms: common::ms(NOW),
    }
}

fn run(warehouse: &Warehouse) -> Ingested {
    let scrubber = Scrubber::new(Vec::<(&str, &str)>::new(), b"key").expect("a scrubber");
    let known = warehouse.known_ids(SOURCE).expect("the known ids");
    let mut writer = Writer::new(warehouse, "replay");
    ingest(
        &CliAdapter,
        RECORDED.as_bytes(),
        &stamp(),
        &scrubber,
        &known,
        &mut writer,
        &|| common::ms(NOW),
    )
    .expect("ingested")
}

#[test]
fn a_recorded_log_is_written_as_expected() {
    let (_dir, warehouse) = common::warehouse();
    let report = run(&warehouse);
    assert!(report.refused.is_empty(), "{:?}", report.refused);
    let written = fs::read_to_string(Writer::new(&warehouse, "replay").file("2026-12-04"))
        .expect("the day's file");
    if std::env::var_os("MINIFACTORY_UPDATE_FIXTURES").is_some() {
        fs::write(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/store-log.events.jsonl"
            ),
            &written,
        )
        .expect("updated");
    }
    assert_eq!(written, EXPECTED);
    let entries: Vec<Value> = serde_json::from_str(RECORDED).expect("a store log");
    assert_eq!(report.read, entries.len());
    assert_eq!(report.written, entries.len());
}

#[test]
fn the_same_log_ingested_twice_adds_its_events_once() {
    let (_dir, warehouse) = common::warehouse();
    let first = run(&warehouse);
    let second = run(&warehouse);
    assert!(first.written > 0);
    assert_eq!(second.written, 0);
    assert_eq!(second.duplicates, first.written);
    let table = warehouse
        .query("select count(*) as n, count(distinct id) as ids from events")
        .expect("the query");
    let n = Value::from(first.written);
    assert_eq!(table.rows, vec![vec![n.clone(), n]]);
}

#[test]
fn the_events_carry_their_mission_actor_and_type() {
    let (_dir, warehouse) = common::warehouse();
    run(&warehouse);
    let table = warehouse
        .query(
            "select type, mission, actor, data->>'event' as event from events \
             where data->>'event' = 'verdict' order by time, id",
        )
        .expect("the query");
    // One `not valid`, then one `valid`, both from the reviewer.
    assert_eq!(table.rows.len(), 2, "{table:?}");
    for row in &table.rows {
        assert_eq!(row[0], Value::from("dev.minifactory.mission.recorded.v1"));
        assert_eq!(row[1], Value::from("MIS-0001"));
        assert_eq!(row[2], Value::from("agent"));
    }
}

#[test]
fn sources_toml_declares_named_instances_of_kinds() {
    let path = std::path::Path::new("sources.toml");
    let sources = Sources::parse(
        "[source.cli]\nkind = \"cli\"\n\n[source.ci]\nkind = \"checks\"\nproject = \"demo\"\n",
        path,
    )
    .expect("parsed");
    let cli = &sources.source["cli"];
    assert_eq!(cli.kind, SourceKind::Cli);
    assert!(cli.kind.has_adapter());
    assert_eq!(sources.source["ci"].kind, SourceKind::Checks);
    assert!(!SourceKind::Checks.has_adapter());
    let err = Sources::parse("[source.x]\nkind = \"carrier-pigeon\"\n", path).expect_err("refused");
    assert!(err.to_string().contains("sources.toml"), "{err}");
}

#[test]
fn a_store_log_that_is_not_one_is_refused_with_the_source_named() {
    let (_dir, warehouse) = common::warehouse();
    let scrubber = Scrubber::new(Vec::<(&str, &str)>::new(), b"key").expect("a scrubber");
    let mut writer = Writer::new(&warehouse, "replay");
    let err = ingest(
        &CliAdapter,
        b"[{\"nope\": 1}]",
        &stamp(),
        &scrubber,
        &Default::default(),
        &mut writer,
        &|| common::ms(NOW),
    )
    .expect_err("refused");
    assert!(err.to_string().contains("`cli`"), "{err}");
}

#[test]
fn a_project_named_after_an_environment_value_is_masked() {
    let (_dir, warehouse) = common::warehouse();
    let scrubber = Scrubber::new([("PROJECT_DIR", "qz7xk2mvw")], b"key").expect("a scrubber");
    let mut writer = Writer::new(&warehouse, "replay");
    let mut stamp = stamp();
    stamp.project = Some("qz7xk2mvw".to_owned());
    ingest(
        &CliAdapter,
        RECORDED.as_bytes(),
        &stamp,
        &scrubber,
        &Default::default(),
        &mut writer,
        &|| common::ms(NOW),
    )
    .expect("ingested");
    let written = fs::read_to_string(writer.file("2026-12-04")).expect("the day's file");
    assert!(!written.contains("qz7xk2mvw"), "{written}");
}
