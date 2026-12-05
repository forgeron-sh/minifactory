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
