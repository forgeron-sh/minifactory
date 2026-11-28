//! The actor of a commit the store writes (DEC-0032): read back from the last paragraph
//! only, and written by every path from its caller.

use minifactory_model::{HumanForm, MissionSnapshot, Role, Snapshot};
use minifactory_store::layout::ref_of;
use minifactory_store::{Logged, Record, RecordOf, Stored};

use crate::common::*;

/// Writes a creation then an event of MIS-0001 with `message` as the commit message of
/// each, and reads them back with `log`.
fn read_back(message: &str) -> Vec<Logged<RecordOf<MissionSnapshot>>> {
    let repo = Repo::new();
    let reference = ref_of(mis(1));
    let records = mission_history();
    let mut parent: Option<String> = None;
    let mut snapshot: Option<MissionSnapshot> = None;
    for record in records.iter().take(2) {
        let next = match (record, &snapshot) {
            (Record::Created(definition), None) => MissionSnapshot::create(definition.clone()),
            (Record::Event(event), Some(current)) => current.apply(event).unwrap(),
            _ => unreachable!(),
        };
        let commit = write_commit_at(
            &repo.path,
            &reference,
            parent.as_deref(),
            &serde_json::to_string(record).unwrap(),
            &serde_json::to_string(&next).unwrap(),
            message,
        );
        parent = Some(commit);
        snapshot = Some(next);
    }
    let logged = repo.store().log::<MissionSnapshot>(mis(1)).unwrap();
    assert_eq!(logged.len(), 2);
    logged
}

#[test]
fn a_commit_that_names_no_role_in_its_last_paragraph_has_no_actor() {
    for message in [
        "MIS-0001: created",
        "MIS-0001: created\n\nWritten-by: robot\nNonce: 1",
        "MIS-0001: created\n\nWritten-by: Coder\nNonce: 1",
        "MIS-0001: created\n\nWritten-by: coder\n\nNonce: 1",
        "MIS-0001: created\n\nSaved-by: coder\nNonce: 1",
    ] {
        let logged = read_back(message);
        for entry in &logged {
            assert_eq!(entry.actor, None, "{message:?}");
        }
    }
}

#[test]
fn a_commit_that_names_a_role_in_its_last_paragraph_has_that_actor() {
    let logged = read_back("MIS-0001: created\n\nWritten-by: coder\nNonce: 1");
    assert!(logged.iter().all(|entry| entry.actor == Some(Role::Coder)));
    let logged = read_back("MIS-0001: created\n\nWritten-by: human\nNonce: 1");
    assert!(
        logged
            .iter()
            .all(|entry| entry.actor == Some(Role::Human(HumanForm::Terminal)))
    );
}

#[test]
fn reading_the_actor_changes_nothing_else_of_a_record() {
    let plain = read_back("MIS-0001: created");
    let named = read_back("MIS-0001: created\n\nWritten-by: coder\nNonce: 1");
    let records: Vec<_> = plain.iter().map(|entry| &entry.record).collect();
    let named_records: Vec<_> = named.iter().map(|entry| &entry.record).collect();
    assert_eq!(records, named_records);
    assert_eq!(plain.len(), named.len());
}
