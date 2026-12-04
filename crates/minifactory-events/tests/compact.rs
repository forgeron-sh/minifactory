//! Compaction of closed days, and the content horizon.

mod common;

use std::fs;
use std::io::Write;

use minifactory_events::write::Writer;
use minifactory_events::{Envelope, Event, Ulid, Warehouse};
use serde_json::{Value, json};

const DAY: &str = "2026-12-01";
const AT: &str = "2026-12-01T09:00:00Z";

fn fill(warehouse: &Warehouse, writers: &[&str], per_writer: u64) {
    for (index, name) in writers.iter().enumerate() {
        let mut writer = Writer::new(warehouse, name);
        for n in 0..per_writer {
            let number = index as u64 * per_writer + n;
            writer
                .append(&common::simple(number, AT), common::ms(AT))
                .expect("appended");
        }
    }
}

fn count(warehouse: &Warehouse) -> Value {
    warehouse
        .query("select count(*) as n from events")
        .expect("the query")
        .rows
        .first()
        .and_then(|row| row.first())
        .cloned()
        .expect("one value")
}

#[test]
fn a_closed_day_becomes_one_parquet_file_with_the_same_rows() {
    let (_dir, warehouse) = common::warehouse();
    fill(&warehouse, &["a", "b"], 50);
    assert_eq!(count(&warehouse), json!(100));
    let report = warehouse
        .compact(common::ms("2026-12-02T03:00:00Z"))
        .expect("compacted");
    assert_eq!(report.days, vec![DAY.to_owned()]);
    assert!(report.mismatches.is_empty());
    assert!(!warehouse.raw_day(DAY).exists());
    let files: Vec<_> = fs::read_dir(warehouse.compacted_day(DAY))
        .expect("the compacted day")
        .collect();
    assert_eq!(files.len(), 1);
    assert!(
        warehouse
            .compacted_day(DAY)
            .join("events.parquet")
            .is_file()
    );
    assert_eq!(count(&warehouse), json!(100));
    let table = warehouse
        .query("select sum(cast(data->>'n' as integer)) as total from events")
        .expect("the query");
    assert_eq!(table.rows[0][0], json!(4950));
}

#[test]
fn today_is_not_compacted() {
    let (_dir, warehouse) = common::warehouse();
    fill(&warehouse, &["a"], 3);
    let report = warehouse.compact(common::ms(AT)).expect("ran");
    assert!(report.days.is_empty());
    assert!(warehouse.raw_day(DAY).exists());
}

#[test]
fn a_day_whose_count_differs_stays_as_jsonl_and_is_logged() {
    let (_dir, warehouse) = common::warehouse();
    fill(&warehouse, &["a"], 10);
    let file = Writer::new(&warehouse, "a").file(DAY);
    let mut handle = fs::OpenOptions::new()
        .append(true)
        .open(&file)
        .expect("open");
    handle
        .write_all(b"{\"id\": \"broken\n")
        .expect("a broken line");
    drop(handle);
    let report = warehouse
        .compact(common::ms("2026-12-02T03:00:00Z"))
        .expect("ran");
    assert!(report.days.is_empty());
    assert_eq!(report.mismatches.len(), 1);
    assert_eq!(report.mismatches[0].expected, 11);
    assert_eq!(report.mismatches[0].read, 10);
    assert!(file.is_file());
    assert!(!warehouse.compacted_day(DAY).join("events.parquet").exists());
    let log = fs::read_to_string(warehouse.compaction_log()).expect("the log");
    assert!(
        log.contains("day=2026-12-01 stays as JSONL: 11 lines, 10 rows read back"),
        "{log}"
    );
}

#[test]
fn late_lines_of_a_compacted_day_are_merged_into_it() {
    let (_dir, warehouse) = common::warehouse();
    fill(&warehouse, &["a"], 5);
    warehouse
        .compact(common::ms("2026-12-02T03:00:00Z"))
        .expect("compacted");
    fill(&warehouse, &["late"], 2);
    assert_eq!(
        count(&warehouse),
        json!(5),
        "the same five ids, the late writer repeats them"
    );
    let mut writer = Writer::new(&warehouse, "other");
    writer
        .append(&common::simple(99, AT), common::ms(AT))
        .expect("appended");
    let report = warehouse
        .compact(common::ms("2026-12-02T03:00:00Z"))
        .expect("compacted");
    assert_eq!(report.days, vec![DAY.to_owned()]);
    assert_eq!(count(&warehouse), json!(6));
}

fn with_content() -> Event {
    let at = u64::try_from(common::ms(AT)).expect("after 1970");
    let mut event: Event = Envelope::new(
        Ulid::from_parts(at, 7),
        "minifactory://cli/host",
        "dev.minifactory.mission.recorded.v1",
        AT,
    );
    event.subject = Some("MIS-0001".to_owned());
    event.mission = Some("MIS-0001".to_owned());
    event.dataref = Some("blob://transcript".to_owned());
    event.scrubbed = 2;
    event.data = Some(json!({
        "entity": "MIS-0001",
        "event": "verdict",
        "head": "abc",
        "record": {"event": {"verdict": {
            "mission": "MIS-0001",
            "verdict": "not_valid",
            "rounds": 2,
            "findings": [{"severity": "major", "body": "the test does not test it"}],
        }}},
    }));
    event
}

#[test]
fn past_the_horizon_a_day_keeps_its_envelope_numbers_and_categories_and_drops_content() {
    let (_dir, warehouse) = common::warehouse();
    let mut writer = Writer::new(&warehouse, "a");
    writer
        .append(&with_content(), common::ms(AT))
        .expect("appended");
    warehouse
        .compact(common::ms("2026-12-02T03:00:00Z"))
        .expect("compacted");
    // 89 days later: still inside the horizon.
    let early = warehouse
        .drop_content(common::ms("2027-02-28T03:00:00Z"), 90)
        .expect("ran");
    assert!(early.is_empty());
    let now = common::ms("2027-03-05T03:00:00Z");
    let dropped = warehouse.drop_content(now, 90).expect("ran");
    assert_eq!(dropped, vec![DAY.to_owned()]);
    assert!(
        warehouse
            .compacted_day(DAY)
            .join("events.nocontent.parquet")
            .is_file()
    );
    assert!(!warehouse.compacted_day(DAY).join("events.parquet").exists());
    let table = warehouse
        .query(
            "select id, source, type, subject, mission, scrubbed, dataref, \
             strftime(recordedtime, '%Y-%m-%d') as recorded, cast(data as varchar) as data \
             from events",
        )
        .expect("the query");
    let row = &table.rows[0];
    let original = with_content();
    assert_eq!(row[0], json!(original.id));
    assert_eq!(row[1], json!("minifactory://cli/host"));
    assert_eq!(row[2], json!("dev.minifactory.mission.recorded.v1"));
    assert_eq!(row[3], json!("MIS-0001"));
    assert_eq!(row[4], json!("MIS-0001"));
    assert_eq!(row[5], json!(2));
    assert_eq!(row[6], Value::Null, "the blob is content");
    assert_eq!(row[7], json!("2027-03-05"));
    let data: Value = serde_json::from_str(row[8].as_str().expect("text")).expect("JSON");
    let verdict = &data["record"]["event"]["verdict"];
    assert_eq!(verdict["verdict"], json!("not_valid"));
    assert_eq!(verdict["rounds"], json!(2));
    assert_eq!(verdict["findings"][0]["severity"], json!("major"));
    assert_eq!(verdict["findings"][0].get("body"), None);
    // Done once.
    assert!(warehouse.drop_content(now, 90).expect("ran").is_empty());
}
