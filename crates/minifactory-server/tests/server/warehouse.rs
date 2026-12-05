//! The project's warehouse: its files, its deduplication and its survival of a restart.

use minifactory_server::Project;
use minifactory_server::warehouse::RawEvent;

fn event(source: &str, id: &str) -> RawEvent {
    RawEvent {
        source: source.to_owned(),
        id: id.to_owned(),
        at: 1_000_000,
        content: r#"{"tool":"cargo"}"#.to_owned(),
    }
}

#[test]
fn a_project_is_created_with_its_raw_tier_and_its_database() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    assert!(path.join("warehouse/raw").is_dir());
    assert!(path.join("warehouse/warehouse.duckdb").is_file());
}

#[test]
fn an_event_sent_twice_is_held_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    let project = Project::open("demo", &path).unwrap();
    let warehouse = project.warehouse();
    let batch = [event("cli", "a"), event("cli", "b"), event("git", "a")];
    assert_eq!(warehouse.insert(&batch).unwrap(), 3);
    assert_eq!(warehouse.insert(&batch).unwrap(), 0);
    assert_eq!(warehouse.count().unwrap(), 3);
}

#[test]
fn the_events_are_still_there_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    {
        let project = Project::open("demo", &path).unwrap();
        project.warehouse().insert(&[event("cli", "a")]).unwrap();
    }
    let project = Project::open("demo", &path).unwrap();
    assert_eq!(project.warehouse().count().unwrap(), 1);
}

#[test]
fn a_project_made_before_the_warehouse_gets_one_when_opened() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    std::fs::remove_dir_all(path.join("warehouse")).unwrap();
    let project = Project::open("demo", &path).unwrap();
    assert_eq!(project.warehouse().count().unwrap(), 0);
}
