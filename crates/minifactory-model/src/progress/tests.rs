use std::num::NonZeroU32;

use super::*;
use crate::entity::{FixItem, Milestone};
use crate::id::{FixId, MilestoneId, MissionId, WorkItemId};

fn item(text: &str) -> WorkItemId {
    text.parse().unwrap()
}

fn mil(text: &str) -> MilestoneId {
    text.parse().unwrap()
}

fn fix(text: &str) -> FixId {
    text.parse().unwrap()
}

fn hash(text: &str) -> ContentHash {
    text.parse().unwrap()
}

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn mission() -> MissionId {
    MissionId::new(1)
}

fn definition(id: &str) -> Milestone {
    let id = mil(id);
    Milestone::new(
        id,
        mission(),
        NonZeroU32::new(id.number()).unwrap(),
        format!("milestone {}", id.number()),
    )
}

fn fix_item(id: &str, round: u8) -> FixItem {
    FixItem::new(fix(id), mission(), round, format!("finding {id}"))
}

// Text forms

#[test]
fn item_ids_hashes_and_steps_round_trip() {
    assert_eq!(item("MIL-0001").to_string(), "MIL-0001");
    assert_eq!(hash("00ff9a").to_string(), "00ff9a");
    for text in ["", "a b", "A"] {
        assert!(text.parse::<ContentHash>().is_err());
    }
    for text in ["", "a b", ".", "..", "MIL-0001/..", "J1"] {
        assert!(text.parse::<WorkItemId>().is_err(), "{text:?}");
    }
    for step in Step::ALL {
        assert_eq!(step.to_string().parse::<Step>().unwrap(), step);
    }
}

#[test]
fn refusals_read_as_one_line_naming_the_expected_step() {
    let err = Refusal::OutOfOrder {
        item: item("MIL-0001"),
        got: Step::ImplementationDone,
        expected: Step::TestsWritten,
    };
    let text = err.to_string();
    assert!(!text.contains('\n'));
    assert!(text.contains("MIL-0001"));
    assert!(text.contains("implementation done"));
    assert!(text.contains("tests written"));
}

// Per-entity events and snapshots (DEC-0009)

fn milestone_events(id: &str) -> Vec<MilestoneEvent> {
    let milestone = mil(id);
    vec![
        MilestoneEvent::Started { milestone },
        MilestoneEvent::TestsWritten {
            milestone,
            tests: hash("aa"),
        },
        MilestoneEvent::ImplementationDone {
            milestone,
            tree: hash("bb"),
        },
        MilestoneEvent::Done {
            milestone,
            at: at(10),
        },
    ]
}

#[test]
fn events_carry_the_entity_they_concern() {
    for event in milestone_events("MIL-0002") {
        assert_eq!(event.milestone(), mil("MIL-0002"));
    }
    let steps: Vec<Step> = milestone_events("MIL-0002")
        .iter()
        .map(MilestoneEvent::step)
        .collect();
    assert_eq!(
        steps,
        [
            Step::MilestoneStarted,
            Step::TestsWritten,
            Step::ImplementationDone,
            Step::MilestoneDone
        ]
    );
    let started = FixEvent::Started {
        item: fix("FIX-0004"),
    };
    assert_eq!(started.item(), fix("FIX-0004"));
    assert_eq!(started.step(), Step::ItemStarted);
}

#[test]
fn a_new_milestone_snapshot_is_planned() {
    let snapshot = MilestoneSnapshot::new(definition("MIL-0002"));
    assert_eq!(snapshot.state, MilestoneState::Planned);
    assert_eq!(snapshot.milestone.mission, mission());
    assert_eq!(snapshot.tests, None);
    assert_eq!(snapshot.tree, None);
}

#[test]
fn folding_a_milestone_gives_the_snapshot_of_incremental_application() {
    let start = MilestoneSnapshot::new(definition("MIL-0001"));
    let events = milestone_events("MIL-0001");
    let mut incremental = start.clone();
    for (count, event) in events.iter().enumerate() {
        incremental = incremental.apply(event).unwrap();
        let folded = start.replay(events.iter().take(count + 1)).unwrap();
        assert_eq!(folded, incremental, "after {} events", count + 1);
    }
    assert_eq!(start.replay(&events).unwrap(), incremental);
    assert_eq!(start.replay([]).unwrap(), start);
}

#[test]
fn folding_a_fix_item_gives_the_snapshot_of_incremental_application() {
    let start = FixSnapshot::new(fix_item("FIX-0001", 1));
    assert_eq!(start.state, FixState::Pending);
    let events = [
        FixEvent::Started {
            item: fix("FIX-0001"),
        },
        FixEvent::Done {
            item: fix("FIX-0001"),
            at: at(30),
        },
    ];
    let mut incremental = start.clone();
    for (count, event) in events.iter().enumerate() {
        incremental = incremental.apply(event).unwrap();
        assert_eq!(
            start.replay(events.iter().take(count + 1)).unwrap(),
            incremental
        );
    }
    assert_eq!(incremental.state, FixState::Done { at: at(30) });
}

#[test]
fn the_test_hash_survives_the_close_of_its_milestone() {
    let snapshot = MilestoneSnapshot::new(definition("MIL-0001"))
        .replay(&milestone_events("MIL-0001"))
        .unwrap();
    assert_eq!(snapshot.state, MilestoneState::Done { at: at(10) });
    assert_eq!(snapshot.tests, Some(hash("aa")));
    assert_eq!(snapshot.tree, Some(hash("bb")));
    assert_eq!(snapshot.tests_changed(&hash("aa")), Some(false));
    assert_eq!(snapshot.tests_changed(&hash("ab")), Some(true));
}

#[test]
fn a_snapshot_refuses_the_event_of_another_entity() {
    let snapshot = MilestoneSnapshot::new(definition("MIL-0001"));
    assert_eq!(
        snapshot
            .apply(&MilestoneEvent::Started {
                milestone: mil("MIL-0002")
            })
            .unwrap_err(),
        Refusal::WrongEntity {
            expected: item("MIL-0001"),
            got: item("MIL-0002"),
        }
    );
    let snapshot = FixSnapshot::new(fix_item("FIX-0001", 1));
    assert_eq!(
        snapshot
            .apply(&FixEvent::Started {
                item: fix("FIX-0002")
            })
            .unwrap_err(),
        Refusal::WrongEntity {
            expected: item("FIX-0001"),
            got: item("FIX-0002"),
        }
    );
}

#[test]
fn a_snapshot_refuses_steps_out_of_order() {
    let snapshot = MilestoneSnapshot::new(definition("MIL-0001"));
    assert_eq!(
        snapshot
            .apply(&MilestoneEvent::Done {
                milestone: mil("MIL-0001"),
                at: at(1)
            })
            .unwrap_err(),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::MilestoneDone,
            expected: Step::MilestoneStarted,
        }
    );
    let closed = snapshot.replay(&milestone_events("MIL-0001")).unwrap();
    assert_eq!(
        closed
            .apply(&MilestoneEvent::Started {
                milestone: mil("MIL-0001")
            })
            .unwrap_err(),
        Refusal::AlreadyRecorded {
            item: item("MIL-0001")
        }
    );
    // A refused replay names the first event out of order.
    let mut events = milestone_events("MIL-0001");
    events.swap(1, 2);
    assert_eq!(
        snapshot.replay(&events).unwrap_err(),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::ImplementationDone,
            expected: Step::TestsWritten,
        }
    );
}

#[test]
fn a_snapshot_round_trips_through_its_format() {
    let snapshot = MilestoneSnapshot::new(definition("MIL-0001"))
        .replay(&milestone_events("MIL-0001"))
        .unwrap();
    let text = serde_json::to_string(&snapshot).unwrap();
    assert!(text.contains("\"MIL-0001\""), "{text}");
    assert!(text.contains("\"MIS-0001\""), "{text}");
    let read: MilestoneSnapshot = serde_json::from_str(&text).unwrap();
    assert_eq!(read, snapshot);

    let fix = FixSnapshot::new(fix_item("FIX-0001", 2));
    let read: FixSnapshot = serde_json::from_str(&serde_json::to_string(&fix).unwrap()).unwrap();
    assert_eq!(read, fix);
}

#[test]
fn a_snapshot_read_from_its_format_continues_like_a_replay() {
    let start = MilestoneSnapshot::new(definition("MIL-0001"));
    let events = milestone_events("MIL-0001");
    let (first, rest) = events.split_at(2);
    let saved = serde_json::to_string(&start.replay(first).unwrap()).unwrap();
    let read: MilestoneSnapshot = serde_json::from_str(&saved).unwrap();
    assert_eq!(read.replay(rest).unwrap(), start.replay(&events).unwrap());
}

#[test]
fn the_format_refuses_an_unsafe_identifier() {
    let snapshot = MilestoneSnapshot::new(definition("MIL-0001"));
    let text = serde_json::to_string(&snapshot)
        .unwrap()
        .replace("MIL-0001", "..");
    assert!(serde_json::from_str::<MilestoneSnapshot>(&text).is_err());
}

#[test]
fn the_clock_type_is_exported_with_the_events() {
    let at: crate::Timestamp = crate::Timestamp::from_unix_seconds(5);
    assert_eq!(at.as_unix_seconds(), 5);
}
