//! MIS-0124 milestone 1: a mission stored while missions had a lane (DEC-0029, superseded
//! by DEC-0085) still reads, and the next write of it no longer carries the key.

use minifactory_model::{Declaration, MilestoneSnapshot, MissionSnapshot};
use minifactory_store::layout::ref_of;
use minifactory_store::{Record, RecordOf};

use crate::common::*;

/// The mission's JSON as the CLI wrote it before DEC-0085, with its lane.
fn with_lane(json: &str) -> String {
    let lane = json.replacen("\"drives\":[],", "\"drives\":[],\"lane\":\"full\",", 1);
    assert_ne!(lane, json, "the fixture must hold a lane: {json}");
    lane
}

#[test]
fn a_snapshot_with_a_lane_reads_and_the_next_write_has_none() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, mis(1));
    let created: RecordOf<MissionSnapshot> = Record::Created(mission(&[1]));
    let snapshot = MissionSnapshot::new(mission(&[1]));
    repo.write_commit(
        &ref_of(mis(1)),
        None,
        &with_lane(&serde_json::to_string(&created).unwrap()),
        &with_lane(&serde_json::to_string(&snapshot).unwrap()),
    );
    allocated_up_to(&store, mil(1));
    repo.write_history::<MilestoneSnapshot>(&ref_of(mil(1)), &[Record::Created(milestone(1))]);

    let read = store.read::<MissionSnapshot>(mis(1)).unwrap().unwrap();
    assert_eq!(read.snapshot, snapshot);
    assert!(store.verify::<MissionSnapshot>(mis(1)).unwrap().is_none());

    declare(&store, vec![Declaration::Validate]);
    let state = repo.git(&[
        "cat-file",
        "blob",
        &format!("{}:state.json", ref_of(mis(1))),
    ]);
    assert!(state.contains("\"state\": \"ready\""), "{state}");
    assert!(!state.contains("lane"), "{state}");
}
