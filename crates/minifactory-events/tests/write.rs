//! The write path: two processes append to the same day at once.

mod common;

use std::fs;
use std::process::Command;

use minifactory_events::Warehouse;
use minifactory_events::write::Writer;
use serde_json::Value;

const PER_WRITER: u64 = 1_000;
const CHILD_DIR: &str = "MINIFACTORY_EVENTS_TEST_CHILD_DIR";
const CHILD_NAME: &str = "MINIFACTORY_EVENTS_TEST_CHILD_NAME";
const NOW: &str = "2026-12-04T10:00:00Z";

#[test]
fn two_processes_append_the_same_day_and_lose_nothing() {
    // Each of the two processes is this test's binary running this test again, with the
    // variables that make it a writer.
    if let (Some(dir), Ok(name)) = (std::env::var_os(CHILD_DIR), std::env::var(CHILD_NAME)) {
        let warehouse = Warehouse::new(dir);
        let mut writer = Writer::for_process(&warehouse, &name).expect("a writer");
        let offset = if name == "a" { 0 } else { PER_WRITER };
        for n in 0..PER_WRITER {
            writer
                .append(&common::simple(offset + n, NOW), common::ms(NOW))
                .expect("appended");
        }
        return;
    }
    let (_dir, warehouse) = common::warehouse();
    let me = std::env::current_exe().expect("the test binary");
    let children: Vec<_> = ["a", "b"]
        .into_iter()
        .map(|name| {
            Command::new(&me)
                .args([
                    "--exact",
                    "two_processes_append_the_same_day_and_lose_nothing",
                    "--nocapture",
                ])
                .env(CHILD_DIR, warehouse.root())
                .env(CHILD_NAME, name)
                .spawn()
                .expect("a child")
        })
        .collect();
    for mut child in children {
        assert!(child.wait().expect("waited").success());
    }
    let day = warehouse.raw_day("2026-12-04");
    let mut numbers = Vec::new();
    let mut files = 0;
    for entry in fs::read_dir(&day).expect("the day's folder") {
        files += 1;
        let text = fs::read_to_string(entry.expect("an entry").path()).expect("a file");
        assert!(text.ends_with('\n'));
        for line in text.lines() {
            let value: Value = serde_json::from_str(line).expect("every line parses");
            numbers.push(value["data"]["n"].as_u64().expect("a number"));
        }
    }
    assert_eq!(files, 2, "one file per writer");
    numbers.sort_unstable();
    assert_eq!(numbers, (0..2 * PER_WRITER).collect::<Vec<_>>());
    let table = warehouse
        .query("select count(*) as n from events")
        .expect("the query");
    assert_eq!(table.rows, vec![vec![Value::from(2 * PER_WRITER)]]);
}

#[test]
fn an_invalid_event_is_not_written() {
    let (_dir, warehouse) = common::warehouse();
    let mut writer = Writer::new(&warehouse, "w");
    let mut event = common::simple(1, NOW);
    event.source = String::new();
    let err = writer.append(&event, common::ms(NOW)).expect_err("refused");
    assert!(err.to_string().contains("`source`"), "{err}");
    assert!(!warehouse.raw().exists());
}

#[test]
fn a_writer_moves_to_the_next_day_at_midnight() {
    let (_dir, warehouse) = common::warehouse();
    let mut writer = Writer::new(&warehouse, "w");
    writer
        .append(&common::simple(1, NOW), common::ms("2026-12-04T23:59:59Z"))
        .expect("appended");
    writer
        .append(&common::simple(2, NOW), common::ms("2026-12-05T00:00:01Z"))
        .expect("appended");
    assert!(writer.file("2026-12-04").is_file());
    assert!(writer.file("2026-12-05").is_file());
}
