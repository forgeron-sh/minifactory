use std::num::NonZeroU32;

use super::*;
use crate::entity::{FixItem, Milestone};
use crate::id::{EntityId, FixId, MilestoneId, MissionId, WorkItemId};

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

// Snapshots read from storage carry invariants that deserialization does not check
// (finding 7 of the MIS-0002 review).

fn finished(id: &str) -> MilestoneSnapshot {
    MilestoneSnapshot::new(definition(id))
        .replay(&milestone_events(id))
        .unwrap()
}

#[test]
fn every_snapshot_reached_by_a_fold_is_valid() {
    let start = MilestoneSnapshot::new(definition("MIL-0001"));
    assert_eq!(start.validate(), Ok(()));
    let events = milestone_events("MIL-0001");
    for n in 1..=events.len() {
        let prefix = events.get(..n).unwrap();
        assert_eq!(start.replay(prefix).unwrap().validate(), Ok(()), "{n}");
    }
    let item = FixSnapshot::new(fix_item("FIX-0001", 1));
    assert_eq!(item.validate(), Ok(()));
    let started = item
        .apply(&FixEvent::Started {
            item: fix("FIX-0001"),
        })
        .unwrap();
    assert_eq!(started.validate(), Ok(()));
    let done = started
        .apply(&FixEvent::Done {
            item: fix("FIX-0001"),
            at: at(3),
        })
        .unwrap();
    assert_eq!(done.validate(), Ok(()));
}

#[test]
fn a_milestone_past_tests_written_needs_its_test_hash() {
    for state in [
        MilestoneState::TestsWritten,
        MilestoneState::ImplementationDone,
        MilestoneState::Done { at: at(10) },
    ] {
        let mut snapshot = finished("MIL-0001");
        snapshot.state = state.clone();
        snapshot.tests = None;
        assert_eq!(
            snapshot.validate(),
            Err(SnapshotIssue::MissingTestHash {
                milestone: mil("MIL-0001")
            }),
            "{state:?}"
        );
    }
}

#[test]
fn a_milestone_past_implementation_needs_its_tree_hash() {
    for state in [
        MilestoneState::ImplementationDone,
        MilestoneState::Done { at: at(10) },
    ] {
        let mut snapshot = finished("MIL-0001");
        snapshot.state = state.clone();
        snapshot.tree = None;
        assert_eq!(
            snapshot.validate(),
            Err(SnapshotIssue::MissingTreeHash {
                milestone: mil("MIL-0001")
            }),
            "{state:?}"
        );
    }
    // Before "implementation done" no tree is expected.
    let mut snapshot = finished("MIL-0001");
    snapshot.state = MilestoneState::TestsWritten;
    snapshot.tree = None;
    assert_eq!(snapshot.validate(), Ok(()));
}

#[test]
fn a_done_milestone_without_test_hash_read_from_its_format_is_refused() {
    let text = serde_json::to_string(&finished("MIL-0001"))
        .unwrap()
        .replace("\"tests\":\"aa\"", "\"tests\":null");
    let read: MilestoneSnapshot = serde_json::from_str(&text).unwrap();
    assert!(read.state.is_done());
    assert_eq!(
        read.validate(),
        Err(SnapshotIssue::MissingTestHash {
            milestone: mil("MIL-0001")
        })
    );
}

#[test]
fn a_fix_item_outside_the_rounds_is_refused() {
    for round in [0, MAX_FIX_ROUNDS + 1, 9] {
        assert_eq!(
            FixSnapshot::new(fix_item("FIX-0001", round)).validate(),
            Err(SnapshotIssue::FixRoundOutOfRange {
                item: fix("FIX-0001"),
                round
            })
        );
    }
    for round in 1..=MAX_FIX_ROUNDS {
        assert_eq!(
            FixSnapshot::new(fix_item("FIX-0001", round)).validate(),
            Ok(())
        );
    }
}

#[test]
fn snapshot_issues_read_as_one_line_naming_the_entity() {
    for issue in [
        SnapshotIssue::MissingTestHash {
            milestone: mil("MIL-0001"),
        },
        SnapshotIssue::MissingTreeHash {
            milestone: mil("MIL-0001"),
        },
    ] {
        let text = issue.to_string();
        assert!(text.contains("MIL-0001"), "{text}");
        assert!(!text.contains('\n'));
    }
}

// Events are what each commit of an entity's ref records (DEC-0009).

#[test]
fn work_item_events_round_trip_through_their_format() {
    for event in milestone_events("MIL-0001") {
        let text = serde_json::to_string(&event).unwrap();
        assert!(text.contains("\"MIL-0001\""), "{text}");
        assert_eq!(
            serde_json::from_str::<MilestoneEvent>(&text).unwrap(),
            event
        );
    }
    let text = serde_json::to_string(&MilestoneEvent::TestsWritten {
        milestone: mil("MIL-0001"),
        tests: hash("aa"),
    })
    .unwrap();
    assert!(text.contains("tests_written"), "{text}");
    assert!(text.contains("\"aa\""), "{text}");
    for event in [
        FixEvent::Started {
            item: fix("FIX-0001"),
        },
        FixEvent::Done {
            item: fix("FIX-0001"),
            at: at(4),
        },
    ] {
        let text = serde_json::to_string(&event).unwrap();
        assert!(text.contains("\"FIX-0001\""), "{text}");
        assert_eq!(serde_json::from_str::<FixEvent>(&text).unwrap(), event);
    }
    // An event read back goes through the same parsers as a snapshot.
    let text = serde_json::to_string(&milestone_events("MIL-0001")[0])
        .unwrap()
        .replace("MIL-0001", "MIL-0000");
    assert!(serde_json::from_str::<MilestoneEvent>(&text).is_err());
}

// MIS-0044: a title is one line (NB-0068).

const CONTROLS: [&str; 4] = ["\t", "\n", "\r", "\u{85}"];

#[test]
fn a_milestone_or_fix_title_with_a_control_character_fails_validate() {
    for control in CONTROLS {
        let mut milestone = definition("MIL-0001");
        milestone.title = format!("Two{control}lines");
        assert_eq!(
            MilestoneSnapshot::new(milestone).validate(),
            Err(SnapshotIssue::ControlCharacter {
                entity: EntityId::Milestone(mil("MIL-0001")),
                field: "title"
            }),
            "{control:?}"
        );
        let mut item = fix_item("FIX-0001", 1);
        item.title = format!("Two{control}lines");
        let issue = FixSnapshot::new(item).validate();
        assert_eq!(
            issue,
            Err(SnapshotIssue::ControlCharacter {
                entity: EntityId::Fix(fix("FIX-0001")),
                field: "title"
            }),
            "{control:?}"
        );
        let text = issue.unwrap_err().to_string();
        assert!(!text.contains("Two"), "{text}");
        assert_eq!(text.lines().count(), 1);
    }
    let mut milestone = definition("MIL-0001");
    milestone.title = "Two lines".to_owned();
    assert_eq!(MilestoneSnapshot::new(milestone).validate(), Ok(()));
    let mut item = fix_item("FIX-0001", 1);
    item.title = "Two lines".to_owned();
    assert_eq!(FixSnapshot::new(item).validate(), Ok(()));
}
