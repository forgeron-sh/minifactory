use std::num::NonZeroU32;

use super::*;
use crate::id::{FixId, MilestoneId};
use crate::progress::{Refusal, Snapshot, SnapshotIssue};

#[test]
fn decision_status_round_trips() {
    for status in [
        DecisionStatus::Proposed,
        DecisionStatus::Draft,
        DecisionStatus::Accepted,
        DecisionStatus::Rejected,
        DecisionStatus::Superseded,
    ] {
        assert_eq!(
            status.to_string().parse::<DecisionStatus>().unwrap(),
            status
        );
    }
    assert!("waiting".parse::<DecisionStatus>().is_err());
}

#[test]
fn only_an_accepted_decision_is_settled() {
    let mut decision = Decision::new(DecisionId::new(1), "No dogfooding");
    assert!(!decision.is_settled());
    decision.status = DecisionStatus::Accepted;
    assert!(decision.is_settled());
    decision.status = DecisionStatus::Superseded;
    assert!(!decision.is_settled());
}

#[test]
fn a_mission_links_decisions_and_drives() {
    let mut mission = Mission::new(MissionId::new(1), "Model");
    mission.decided.push(DecisionId::new(2));
    mission.drives.push("DRV-0002".parse().unwrap());
    assert_eq!(mission.decided, [DecisionId::new(2)]);
    assert_eq!(mission.drives, [DriveId::new(2)]);
}

/// MIS-0008: a mission records its own drive, and a mission written before it had one
/// still reads, without one.
#[test]
fn a_mission_records_its_own_drive_and_an_older_one_reads_without() {
    let mut mission = Mission::new(MissionId::new(1), "Model");
    assert_eq!(mission.drive, None);
    mission.drive = Some(DriveId::new(3));
    let text = serde_json::to_string(&mission).unwrap();
    assert!(text.contains("\"drive\":\"DRV-0003\""), "{text}");
    assert_eq!(serde_json::from_str::<Mission>(&text).unwrap(), mission);

    let older = serde_json::to_string(&Mission::new(MissionId::new(2), "Older")).unwrap();
    assert!(!older.contains("\"drive\""), "{older}");
    let read: Mission = serde_json::from_str(&older).unwrap();
    assert_eq!(read.drive, None);
    assert_eq!(read.drives, []);
}

/// MIS-0019: a mission records the globs it may touch, and a mission written before it
/// had them reads back with none and is written back without the field.
#[test]
fn a_mission_records_its_touches_and_an_older_one_reads_without() {
    let mut mission = Mission::new(MissionId::new(1), "Model");
    assert_eq!(mission.touches, Vec::<String>::new());
    mission.touches = vec!["crates/a.rs".to_owned(), "crates/b/**".to_owned()];
    let text = serde_json::to_string(&mission).unwrap();
    assert!(
        text.contains("\"touches\":[\"crates/a.rs\",\"crates/b/**\"]"),
        "{text}"
    );
    assert_eq!(serde_json::from_str::<Mission>(&text).unwrap(), mission);

    // Written as a mission was before touches existed.
    let older = r#"{"id":"MIS-0002","title":"Older","decided":[],"drives":[],"drive":"DRV-0001","milestones":["MIL-0001"],"body":"b"}"#;
    let read: Mission = serde_json::from_str(older).unwrap();
    assert_eq!(read.touches, Vec::<String>::new());
    assert_eq!(serde_json::to_string(&read).unwrap(), older);
}

/// MIS-0019: the snapshot of a mission written before touches existed, after events,
/// reads back unchanged and is still what its creation replays to.
#[test]
fn an_older_mission_snapshot_reads_back_unchanged_and_equals_its_replay() {
    use crate::flow::{MissionEvent, MissionSnapshot};

    let created = r#"{"id":"MIS-0003","title":"Older","decided":[],"drives":[],"milestones":["MIL-0001"],"body":""}"#;
    let latest = r#"{"mission":{"id":"MIS-0003","title":"Older","decided":[],"drives":[],"milestones":["MIL-0001"],"body":""},"state":"running","round":0}"#;
    let mission: Mission = serde_json::from_str(created).unwrap();
    let id = mission.id;
    let events = [
        MissionEvent::Validated { mission: id },
        MissionEvent::Started { mission: id },
    ];
    let replayed = MissionSnapshot::new(mission).replay(&events).unwrap();
    let read: MissionSnapshot = serde_json::from_str(latest).unwrap();
    assert_eq!(read, replayed);
    assert_eq!(read.mission.touches, Vec::<String>::new());
    assert_eq!(serde_json::to_string(&read).unwrap(), latest);

    // The same with touches: kept through the events.
    let mut with = read.mission.clone();
    with.touches = vec!["src/**".to_owned()];
    let replayed = MissionSnapshot::new(with.clone()).replay(&events).unwrap();
    assert_eq!(replayed.mission.touches, ["src/**"]);
    let text = serde_json::to_string(&replayed).unwrap();
    assert_eq!(
        serde_json::from_str::<MissionSnapshot>(&text).unwrap(),
        replayed
    );
}

// Milestones and fix items are entities whose links are fields (DEC-0009).

fn pos(n: u32) -> NonZeroU32 {
    NonZeroU32::new(n).unwrap()
}

fn milestone(id: u32, mission: u32, position: u32) -> Milestone {
    Milestone::new(
        MilestoneId::new(id),
        MissionId::new(mission),
        pos(position),
        format!("milestone {position}"),
    )
}

fn planned(ids: &[u32]) -> Mission {
    let mut mission = Mission::new(MissionId::new(1), "Model");
    mission.milestones = ids.iter().copied().map(MilestoneId::new).collect();
    mission
}

#[test]
fn links_are_fields() {
    let milestone = milestone(7, 1, 2);
    assert_eq!(milestone.mission, MissionId::new(1));
    assert_eq!(milestone.position, pos(2));
    let fix = FixItem::new(FixId::new(3), MissionId::new(1), 2, "rename");
    assert_eq!(fix.mission, MissionId::new(1));
    assert_eq!(fix.round, 2);
    assert_eq!(fix.title, "rename");
    let mission = planned(&[7, 8]);
    assert_eq!(
        mission.milestones,
        [MilestoneId::new(7), MilestoneId::new(8)]
    );
}

#[test]
fn a_sound_plan_has_no_issue() {
    let mission = planned(&[4, 5, 6]);
    let milestones = [milestone(6, 1, 3), milestone(4, 1, 1), milestone(5, 1, 2)];
    assert_eq!(mission.plan_issues(&milestones), []);
}

#[test]
fn a_gap_in_positions_is_reported() {
    let mission = planned(&[4, 6]);
    let milestones = [milestone(4, 1, 1), milestone(6, 1, 3)];
    assert_eq!(
        mission.plan_issues(&milestones),
        [PlanIssue::Gap { missing: pos(2) }]
    );
}

#[test]
fn a_plan_that_does_not_start_at_one_has_a_gap() {
    let mission = planned(&[4]);
    assert_eq!(
        mission.plan_issues(&[milestone(4, 1, 2)]),
        [PlanIssue::Gap { missing: pos(1) }]
    );
}

#[test]
fn a_duplicate_position_is_reported() {
    let mission = planned(&[4, 5]);
    let milestones = [milestone(4, 1, 1), milestone(5, 1, 1)];
    assert_eq!(
        mission.plan_issues(&milestones),
        [
            PlanIssue::DuplicatePosition {
                position: pos(1),
                first: MilestoneId::new(4),
                second: MilestoneId::new(5),
            },
            PlanIssue::Gap { missing: pos(2) },
        ]
    );
}

/// Finding 2 of the MIS-0002 review: two records of one milestone at two positions
/// used to pass, and the second could never leave the planned state.
#[test]
fn a_duplicated_milestone_identifier_is_reported() {
    let mission = planned(&[4]);
    let milestones = [milestone(4, 1, 1), milestone(4, 1, 2)];
    assert_eq!(
        mission.plan_issues(&milestones),
        [PlanIssue::DuplicateMilestone {
            milestone: MilestoneId::new(4)
        }]
    );
    let text = PlanIssue::DuplicateMilestone {
        milestone: MilestoneId::new(4),
    }
    .to_string();
    assert!(text.contains("MIL-0004"), "{text}");
}

#[test]
fn a_milestone_of_another_mission_is_reported() {
    let mission = planned(&[4]);
    let milestones = [milestone(4, 1, 1), milestone(9, 2, 2)];
    assert_eq!(
        mission.plan_issues(&milestones),
        [PlanIssue::OtherMission {
            milestone: MilestoneId::new(9),
            mission: MissionId::new(2),
        }]
    );
}

#[test]
fn the_mission_list_and_the_milestones_must_agree() {
    let mission = planned(&[4, 5, 5]);
    let milestones = [milestone(4, 1, 1), milestone(6, 1, 2)];
    assert_eq!(
        mission.plan_issues(&milestones),
        [
            PlanIssue::ListedTwice {
                milestone: MilestoneId::new(5)
            },
            PlanIssue::Missing {
                milestone: MilestoneId::new(5)
            },
            PlanIssue::NotListed {
                milestone: MilestoneId::new(6)
            },
        ]
    );
}

#[test]
fn the_mission_list_follows_positions() {
    let mission = planned(&[5, 4]);
    let milestones = [milestone(4, 1, 1), milestone(5, 1, 2)];
    assert_eq!(
        mission.plan_issues(&milestones),
        [
            PlanIssue::ListOrder {
                position: pos(1),
                listed: MilestoneId::new(5),
                expected: MilestoneId::new(4),
            },
            PlanIssue::ListOrder {
                position: pos(2),
                listed: MilestoneId::new(4),
                expected: MilestoneId::new(5),
            },
        ]
    );
}

#[test]
fn plan_issues_read_as_one_line() {
    let text = PlanIssue::Gap { missing: pos(2) }.to_string();
    assert!(text.contains('2'));
    assert!(!text.contains('\n'));
}

// A decision has its own ref (DEC-0009): its status moves by events.

fn dec(n: u32) -> DecisionId {
    DecisionId::new(n)
}

#[test]
fn a_decision_is_accepted_then_superseded_or_rejected() {
    let proposed = Decision::new(dec(3), "No dogfooding");
    let accepted = proposed
        .apply(&DecisionEvent::Accepted { decision: dec(3) })
        .unwrap();
    assert_eq!(accepted.status, DecisionStatus::Accepted);
    let superseded = accepted
        .apply(&DecisionEvent::Superseded {
            decision: dec(3),
            by: dec(9),
        })
        .unwrap();
    assert_eq!(superseded.status, DecisionStatus::Superseded);
    let rejected = proposed
        .apply(&DecisionEvent::Rejected { decision: dec(3) })
        .unwrap();
    assert_eq!(rejected.status, DecisionStatus::Rejected);
    assert_eq!(
        proposed
            .replay(&[
                DecisionEvent::Accepted { decision: dec(3) },
                DecisionEvent::Superseded {
                    decision: dec(3),
                    by: dec(9)
                },
            ])
            .unwrap(),
        superseded
    );
    for decision in [&proposed, &accepted, &superseded, &rejected] {
        assert_eq!(decision.validate(), Ok(()));
    }
    assert_eq!(proposed.status, DecisionStatus::Proposed);
}

#[test]
fn a_decision_moves_only_along_its_statuses() {
    let proposed = Decision::new(dec(3), "No dogfooding");
    let accepted = proposed
        .apply(&DecisionEvent::Accepted { decision: dec(3) })
        .unwrap();
    let rejected = proposed
        .apply(&DecisionEvent::Rejected { decision: dec(3) })
        .unwrap();
    for (decision, event) in [
        (
            &proposed,
            DecisionEvent::Superseded {
                decision: dec(3),
                by: dec(9),
            },
        ),
        (&accepted, DecisionEvent::Accepted { decision: dec(3) }),
        (&accepted, DecisionEvent::Rejected { decision: dec(3) }),
        (&rejected, DecisionEvent::Accepted { decision: dec(3) }),
        (
            &rejected,
            DecisionEvent::Superseded {
                decision: dec(3),
                by: dec(9),
            },
        ),
    ] {
        assert_eq!(
            decision.apply(&event).unwrap_err(),
            Refusal::DecisionOutOfOrder {
                decision: dec(3),
                status: decision.status,
                got: event.status(),
            }
        );
    }
    assert_eq!(
        proposed
            .apply(&DecisionEvent::Accepted { decision: dec(4) })
            .unwrap_err(),
        Refusal::OtherDecision {
            expected: dec(3),
            got: dec(4)
        }
    );
    let text = Refusal::DecisionOutOfOrder {
        decision: dec(3),
        status: DecisionStatus::Rejected,
        got: DecisionStatus::Accepted,
    }
    .to_string();
    assert!(text.contains("DEC-0003"), "{text}");
    assert!(text.contains("rejected"), "{text}");
}

#[test]
fn decisions_and_their_events_round_trip_through_their_format() {
    let decision = Decision::new(dec(3), "No dogfooding");
    let text = serde_json::to_string(&decision).unwrap();
    assert!(text.contains("\"DEC-0003\""), "{text}");
    assert!(text.contains("\"proposed\""), "{text}");
    assert_eq!(serde_json::from_str::<Decision>(&text).unwrap(), decision);
    for event in [
        DecisionEvent::Accepted { decision: dec(3) },
        DecisionEvent::Rejected { decision: dec(3) },
        DecisionEvent::Superseded {
            decision: dec(3),
            by: dec(9),
        },
    ] {
        let text = serde_json::to_string(&event).unwrap();
        assert!(text.contains(event.status().as_str()), "{text}");
        assert_eq!(event.decision(), dec(3));
        assert_eq!(serde_json::from_str::<DecisionEvent>(&text).unwrap(), event);
    }
}

#[test]
fn definitions_round_trip_through_their_format() {
    let mut mission = planned(&[4]);
    mission.decided.push(dec(9));
    let text = serde_json::to_string(&mission).unwrap();
    assert_eq!(serde_json::from_str::<Mission>(&text).unwrap(), mission);
    let item = FixItem::new(FixId::new(2), MissionId::new(1), 1, "finding");
    let text = serde_json::to_string(&item).unwrap();
    assert_eq!(serde_json::from_str::<FixItem>(&text).unwrap(), item);
}

const BODY: &str = "## Objective\n\nRead what waits.\n\n- [ ] a line\n";

#[test]
fn a_body_written_at_creation_is_kept_by_every_event() {
    use crate::flow::{MissionEvent, MissionSnapshot, Verdict};
    use crate::progress::{FixEvent, FixSnapshot, MilestoneEvent, MilestoneSnapshot, Timestamp};

    let mission = MissionSnapshot::new(Mission::new(MissionId::new(1), "CLI").with_body(BODY));
    assert_eq!(mission.mission.body, BODY);
    let mission = mission
        .replay(&[
            MissionEvent::Validated {
                mission: MissionId::new(1),
            },
            MissionEvent::Started {
                mission: MissionId::new(1),
            },
            MissionEvent::ReviewRequested {
                mission: MissionId::new(1),
            },
            MissionEvent::Verdict {
                mission: MissionId::new(1),
                verdict: Verdict::NotValid,
                fixes: Vec::new(),
                findings: Vec::new(),
            },
        ])
        .unwrap();
    assert_eq!(mission.mission.body, BODY);

    let id = MilestoneId::new(1);
    let milestone = MilestoneSnapshot::new(
        Milestone::new(id, MissionId::new(1), pos(1), "Read").with_body(BODY),
    )
    .replay(&[
        MilestoneEvent::Started { milestone: id },
        MilestoneEvent::TestsWritten {
            milestone: id,
            tests: "aa".parse().unwrap(),
        },
        MilestoneEvent::ImplementationDone {
            milestone: id,
            tree: "bb".parse().unwrap(),
        },
        MilestoneEvent::Done {
            milestone: id,
            at: Timestamp::from_unix_seconds(1),
        },
    ])
    .unwrap();
    assert_eq!(milestone.milestone.body, BODY);

    let item = FixId::new(1);
    let fix = FixSnapshot::new(FixItem::new(item, MissionId::new(1), 1, "finding").with_body(BODY))
        .replay(&[
            FixEvent::Started { item },
            FixEvent::Done {
                item,
                at: Timestamp::from_unix_seconds(2),
            },
        ])
        .unwrap();
    assert_eq!(fix.item.body, BODY);

    let decision = Decision::new(dec(1), "One ref per entity")
        .with_body(BODY)
        .replay(&[
            DecisionEvent::Accepted { decision: dec(1) },
            DecisionEvent::Superseded {
                decision: dec(1),
                by: dec(9),
            },
        ])
        .unwrap();
    assert_eq!(decision.body, BODY);
}

#[test]
fn bodies_round_trip_through_their_format() {
    let mission = planned(&[1]).with_body(BODY);
    let text = serde_json::to_string(&mission).unwrap();
    assert!(text.contains("\"body\""), "{text}");
    assert_eq!(serde_json::from_str::<Mission>(&text).unwrap(), mission);
    assert_eq!(serde_json::from_str::<Mission>(&text).unwrap().body, BODY,);

    let milestone = milestone(1, 1, 1).with_body(BODY);
    let text = serde_json::to_string(&milestone).unwrap();
    assert_eq!(serde_json::from_str::<Milestone>(&text).unwrap().body, BODY);

    let item = FixItem::new(FixId::new(2), MissionId::new(1), 1, "finding").with_body(BODY);
    let text = serde_json::to_string(&item).unwrap();
    assert_eq!(serde_json::from_str::<FixItem>(&text).unwrap().body, BODY);

    let decision = Decision::new(dec(2), "Reasons").with_body(BODY);
    let text = serde_json::to_string(&decision).unwrap();
    assert_eq!(serde_json::from_str::<Decision>(&text).unwrap().body, BODY);
}

#[test]
fn a_definition_without_its_body_does_not_parse() {
    // The body is part of the format: a snapshot that lost it is not read as empty.
    let text = r#"{"id":"DEC-0001","title":"t","status":"proposed"}"#;
    assert!(serde_json::from_str::<Decision>(text).is_err());
    let text = r#"{"id":"FIX-0001","mission":"MIS-0001","round":1,"title":"t"}"#;
    assert!(serde_json::from_str::<FixItem>(text).is_err());
}

// MIS-0007: a decision names the one that supersedes it, and a mission is validated only
// once every decision it treats as closed is accepted.

fn accepted(n: u32) -> Decision {
    Decision::new(dec(n), format!("Decision {n}"))
        .apply(&DecisionEvent::Accepted { decision: dec(n) })
        .unwrap()
}

#[test]
fn a_decision_is_superseded_by_another_accepted_decision() {
    let old = accepted(3);
    let new = accepted(4);
    let event = old.superseded_by(&new).unwrap();
    assert_eq!(
        event,
        DecisionEvent::Superseded {
            decision: dec(3),
            by: dec(4)
        }
    );
    assert_eq!(
        old.apply(&event).unwrap().status,
        DecisionStatus::Superseded
    );
    let text = serde_json::to_string(&event).unwrap();
    assert!(text.contains("\"DEC-0004\""), "{text}");
    assert_eq!(serde_json::from_str::<DecisionEvent>(&text).unwrap(), event);
}

#[test]
fn a_decision_is_not_superseded_by_itself_or_by_one_not_accepted() {
    let old = accepted(3);
    assert_eq!(
        old.superseded_by(&old).unwrap_err(),
        Refusal::SupersededByItself { decision: dec(3) }
    );
    // The fold refuses it too, so a replay of a hand-written event does.
    assert_eq!(
        old.apply(&DecisionEvent::Superseded {
            decision: dec(3),
            by: dec(3)
        })
        .unwrap_err(),
        Refusal::SupersededByItself { decision: dec(3) }
    );
    let proposed = Decision::new(dec(4), "Proposed");
    let rejected = proposed
        .apply(&DecisionEvent::Rejected { decision: dec(4) })
        .unwrap();
    let superseded = accepted(4)
        .apply(&DecisionEvent::Superseded {
            decision: dec(4),
            by: dec(5),
        })
        .unwrap();
    for by in [&proposed, &rejected, &superseded] {
        assert_eq!(
            old.superseded_by(by).unwrap_err(),
            Refusal::SupersederNotAccepted {
                by: dec(4),
                status: by.status
            }
        );
    }
    // Only an accepted decision is superseded: the refusal names its status.
    let draft = Decision::new(dec(3), "Not accepted yet");
    assert_eq!(
        draft.superseded_by(&accepted(4)).unwrap_err(),
        Refusal::DecisionOutOfOrder {
            decision: dec(3),
            status: DecisionStatus::Proposed,
            got: DecisionStatus::Superseded,
        }
    );
    let text = Refusal::SupersederNotAccepted {
        by: dec(4),
        status: DecisionStatus::Proposed,
    }
    .to_string();
    assert!(
        text.contains("DEC-0004") && text.contains("proposed"),
        "{text}"
    );
}

#[test]
fn a_mission_is_settled_once_every_decided_decision_is_accepted() {
    let mut mission = Mission::new(MissionId::new(1), "Settled");
    mission.decided = vec![dec(1), dec(2), dec(3), dec(4)];
    let rejected = Decision::new(dec(3), "Rejected")
        .apply(&DecisionEvent::Rejected { decision: dec(3) })
        .unwrap();
    let decisions = [accepted(1), Decision::new(dec(2), "Proposed"), rejected];
    let unsettled = mission.unsettled(&decisions);
    assert_eq!(
        unsettled,
        vec![
            Unsettled::NotAccepted {
                decision: dec(2),
                status: DecisionStatus::Proposed
            },
            Unsettled::NotAccepted {
                decision: dec(3),
                status: DecisionStatus::Rejected
            },
            Unsettled::Missing { decision: dec(4) },
        ]
    );
    let texts: Vec<String> = unsettled.iter().map(ToString::to_string).collect();
    assert!(texts[0].contains("DEC-0002") && texts[0].contains("proposed"));
    assert!(texts[2].contains("DEC-0004") && texts[2].contains("does not exist"));

    mission.decided = vec![dec(1)];
    assert_eq!(mission.unsettled(&decisions), Vec::new());
    // A decision given that the mission does not list changes nothing.
    assert_eq!(mission.unsettled(&[accepted(1), accepted(7)]), Vec::new());
}

/// MIS-0042: the difficulty and the model of a mission.
#[test]
fn difficulty_parses_its_word_and_back() {
    for difficulty in Difficulty::ALL {
        assert_eq!(
            difficulty.to_string().parse::<Difficulty>().unwrap(),
            difficulty
        );
    }
    assert_eq!("low".parse::<Difficulty>().unwrap(), Difficulty::Low);
    assert_eq!("medium".parse::<Difficulty>().unwrap(), Difficulty::Medium);
    assert_eq!("high".parse::<Difficulty>().unwrap(), Difficulty::High);
    assert_eq!(Difficulty::Low.as_str(), "low");
    assert_eq!(Difficulty::Medium.as_str(), "medium");
    assert_eq!(Difficulty::High.as_str(), "high");
    assert!("hard".parse::<Difficulty>().is_err());
    assert!("".parse::<Difficulty>().is_err());
}

#[test]
fn a_model_name_accepts_the_listed_names_and_refuses_the_others() {
    let long = format!("a{}", "b".repeat(63));
    for good in [
        "sonnet",
        "opus",
        "claude-sonnet-4-5",
        "vendor/model:1.0",
        "9",
        "a_b",
        long.as_str(),
    ] {
        let name: ModelName = good.parse().unwrap_or_else(|e| panic!("{good}: {e}"));
        assert_eq!(name.as_str(), good);
        assert_eq!(name.to_string(), good);
    }
    assert_eq!(long.len(), 64);
    let too_long = "a".repeat(65);
    for bad in [
        "",
        too_long.as_str(),
        "-opus",
        ".opus",
        "_opus",
        "son net",
        "{model}",
        "sonnet\n",
        "sonnet\u{e9}",
    ] {
        let error = bad.parse::<ModelName>().expect_err(bad);
        assert!(error.to_string().contains("invalid model name"), "{error}");
    }
    let error = "-opus".parse::<ModelName>().unwrap_err();
    assert!(error.to_string().contains("-opus"), "{error}");
}

#[test]
fn a_snapshot_with_a_bad_model_does_not_deserialize() {
    let text = r#"{"id":"MIS-0001","title":"T","decided":[],"drives":[],"model":"-opus","milestones":[],"body":""}"#;
    assert!(serde_json::from_str::<Mission>(text).is_err());
    let text = text.replace("-opus", "opus");
    assert_eq!(
        serde_json::from_str::<Mission>(&text).unwrap().model,
        Some("opus".parse().unwrap())
    );
}

#[test]
fn a_mission_written_before_the_fields_reads_and_writes_back_unchanged() {
    let text =
        r#"{"id":"MIS-0001","title":"Older","decided":[],"drives":[],"milestones":[],"body":"b"}"#;
    let mission: Mission = serde_json::from_str(text).unwrap();
    assert_eq!(mission.difficulty, None);
    assert_eq!(mission.model, None);
    assert_eq!(serde_json::to_string(&mission).unwrap(), text);
    assert_eq!(
        serde_json::to_string(&Mission::new(MissionId::new(1), "Older")).unwrap(),
        r#"{"id":"MIS-0001","title":"Older","decided":[],"drives":[],"milestones":[],"body":""}"#
    );
}

#[test]
fn a_mission_with_the_two_fields_round_trips() {
    let mut mission = Mission::new(MissionId::new(1), "Fields");
    mission.difficulty = Some(Difficulty::High);
    mission.model = Some("sonnet".parse().unwrap());
    let text = serde_json::to_string(&mission).unwrap();
    assert!(text.contains("\"difficulty\":\"high\""), "{text}");
    assert!(text.contains("\"model\":\"sonnet\""), "{text}");
    assert_eq!(serde_json::from_str::<Mission>(&text).unwrap(), mission);
}

/// MIS-0124: a mission written while missions had a lane (DEC-0029, superseded by
/// DEC-0085) reads, and is written back without it.
#[test]
fn a_mission_written_with_a_lane_reads_and_writes_back_without_it() {
    let text = r#"{"id":"MIS-0001","title":"Older","decided":[],"drives":[],"lane":"full","difficulty":"high","milestones":[],"body":"b"}"#;
    let mission: Mission = serde_json::from_str(text).unwrap();
    assert_eq!(mission.difficulty, Some(Difficulty::High));
    assert_eq!(
        serde_json::to_string(&mission).unwrap(),
        text.replace("\"lane\":\"full\",", "")
    );
    // Whatever the word was: the key is no longer read at all.
    let odd = text.replace("\"full\"", "\"fast\"");
    assert!(serde_json::from_str::<Mission>(&odd).is_ok());
}

// MIS-0044: a title is one line (NB-0068).

const CONTROLS: [&str; 4] = ["\t", "\n", "\r", "\u{85}"];

#[test]
fn a_decision_title_with_a_control_character_fails_validate() {
    for control in CONTROLS {
        let decision = Decision::new(DecisionId::new(1), format!("Two{control}lines"));
        assert_eq!(
            decision.validate(),
            Err(SnapshotIssue::ControlCharacter {
                entity: crate::id::EntityId::Decision(DecisionId::new(1)),
                field: "title"
            }),
            "{control:?}"
        );
        let text = decision.validate().unwrap_err().to_string();
        assert!(!text.contains("Two"), "{text}");
        assert_eq!(text.lines().count(), 1);
    }
    assert_eq!(
        Decision::new(DecisionId::new(1), "Two lines").validate(),
        Ok(())
    );
}

/// MIS-0083: a mission names at most one delivery, and a mission written before it
/// reads back with none and is written back without the field.
#[test]
fn a_mission_names_an_delivery_and_an_older_one_reads_back_with_none_unchanged() {
    let mut mission = Mission::new(MissionId::new(1), "Model");
    assert_eq!(mission.delivery, None);
    mission.delivery = Some(DeliveryId::new(7));
    let text = serde_json::to_string(&mission).unwrap();
    assert!(text.contains("\"delivery\":\"DLV-0007\""), "{text}");
    assert_eq!(serde_json::from_str::<Mission>(&text).unwrap(), mission);

    // Written as a mission was before deliveries existed, with every other optional
    // field present so that only this one can differ.
    let older = r#"{"id":"MIS-0002","title":"Older","decided":[],"drives":[],"drive":"DRV-0001","touches":["a/**"],"difficulty":"high","model":"sonnet","milestones":["MIL-0001"],"body":"b"}"#;
    let read: Mission = serde_json::from_str(older).unwrap();
    assert_eq!(read.delivery, None);
    assert_eq!(serde_json::to_string(&read).unwrap(), older);
    let bare =
        r#"{"id":"MIS-0003","title":"Bare","decided":[],"drives":[],"milestones":[],"body":""}"#;
    let read: Mission = serde_json::from_str(bare).unwrap();
    assert_eq!(read.delivery, None);
    assert_eq!(serde_json::to_string(&read).unwrap(), bare);
    assert_eq!(Mission::new(MissionId::new(3), "Bare").delivery, None);

    // A malformed value does not read.
    let bad = older.replace("\"body\":\"b\"", "\"body\":\"b\",\"delivery\":\"DLV-1\"");
    assert!(serde_json::from_str::<Mission>(&bad).is_err());
    let other_kind = older.replace("\"body\":\"b\"", "\"body\":\"b\",\"delivery\":\"MIS-0001\"");
    assert!(serde_json::from_str::<Mission>(&other_kind).is_err());
}

/// MIS-0083: the snapshot of a mission written before deliveries, after events, reads
/// back unchanged; one with an delivery keeps it through the events.
#[test]
fn a_mission_snapshot_with_or_without_an_delivery_survives_its_events() {
    use crate::flow::{MissionEvent, MissionSnapshot};

    let latest = r#"{"mission":{"id":"MIS-0003","title":"Older","decided":[],"drives":[],"milestones":["MIL-0001"],"body":""},"state":"ready","round":0}"#;
    let read: MissionSnapshot = serde_json::from_str(latest).unwrap();
    assert_eq!(read.mission.delivery, None);
    assert_eq!(serde_json::to_string(&read).unwrap(), latest);

    let mut with = read.mission.clone();
    with.delivery = Some(DeliveryId::new(2));
    let replayed = MissionSnapshot::new(with)
        .replay(&[MissionEvent::Validated {
            mission: read.mission.id,
        }])
        .unwrap();
    assert_eq!(replayed.mission.delivery, Some(DeliveryId::new(2)));
    let text = serde_json::to_string(&replayed).unwrap();
    assert!(text.contains("\"delivery\":\"DLV-0002\""), "{text}");
    assert_eq!(
        serde_json::from_str::<MissionSnapshot>(&text).unwrap(),
        replayed
    );
}

/// MIS-0087: a mission stored before rules has no `rule` and no `links` and reads back,
/// and serializes back, byte for byte.
#[test]
fn a_mission_stored_before_rules_reads_back_without_them_and_unchanged() {
    const BEFORE: &str =
        r#"{"id":"MIS-0001","title":"Model","decided":[],"drives":[],"milestones":[],"body":""}"#;
    let read: Mission = serde_json::from_str(BEFORE).unwrap();
    assert_eq!(read.rule, None);
    assert_eq!(read.links, []);
    assert_eq!(serde_json::to_string(&read).unwrap(), BEFORE);
}

#[test]
fn a_mission_with_a_rule_and_links_reads_back_equal() {
    let mut mission = Mission::new(MissionId::new(1), "Model");
    mission.rule = Some("small-debts-on-one-file".parse().unwrap());
    mission.links = vec!["DBT-0001".parse().unwrap(), "DBT-0002".parse().unwrap()];
    let text = serde_json::to_string(&mission).unwrap();
    assert!(
        text.contains("\"rule\":\"small-debts-on-one-file\""),
        "{text}"
    );
    assert!(
        text.contains("\"links\":[\"DBT-0001\",\"DBT-0002\"]"),
        "{text}"
    );
    assert_eq!(serde_json::from_str::<Mission>(&text).unwrap(), mission);
}

// MIS-0178: a plan decision names the record whose `draft → planned` it authorizes.

#[test]
fn a_plan_decision_keeps_the_record_it_authorizes() {
    use crate::id::{DeliveryId, InitiativeId};
    use crate::stored::Stored;

    for authorizes in [
        Authorizes::Delivery(DeliveryId::new(2)),
        Authorizes::Initiative(InitiativeId::new(3)),
        Authorizes::Bet {
            pitch: crate::id::PitchId::new(4),
            into: None,
        },
        Authorizes::Bet {
            pitch: crate::id::PitchId::new(4),
            into: Some(DeliveryId::new(5)),
        },
    ] {
        let proposed = Decision::new(dec(1), "Plan").authorizing(authorizes);
        let text = serde_json::to_string(&proposed).unwrap();
        assert_eq!(serde_json::from_str::<Decision>(&text).unwrap(), proposed);
        // The creation keeps it, and the decision is proposed whatever it says.
        let created = <Decision as Stored>::create(Decision {
            status: DecisionStatus::Accepted,
            ..proposed.clone()
        });
        assert_eq!(created.authorizes, Some(authorizes));
        assert_eq!(created.status, DecisionStatus::Proposed);
    }
    let plain = serde_json::to_string(&Decision::new(dec(1), "Plain")).unwrap();
    assert!(!plain.contains("authorizes"), "{plain}");
}

fn template() -> crate::decision::Template {
    crate::decision::Template {
        kind: crate::decision::DecisionKind::Product,
        decided: "Words are runs between Unicode boundaries.".to_owned(),
        gain: "Counts agree with editors.".to_owned(),
        risk: "Slower on huge files.".to_owned(),
        size: crate::decision::Size::S,
        size_means: "1 mission".to_owned(),
        review_if: "A user counts bytes.".to_owned(),
        from: "the human".to_owned(),
    }
}

#[test]
fn a_decision_without_gain_risk_or_size_is_refused() {
    let id = DecisionId::new(1);
    let whole = Decision::new(id, "Words").with_template(template());
    assert_eq!(whole.validate(), Ok(()));
    for field in ["gain", "risk", "decided", "review_if", "from"] {
        let mut broken = template();
        match field {
            "gain" => broken.gain = " ".to_owned(),
            "risk" => broken.risk = String::new(),
            "decided" => broken.decided = String::new(),
            "review_if" => broken.review_if = String::new(),
            _ => broken.from = String::new(),
        }
        assert_eq!(
            Decision::new(id, "Words").with_template(broken).validate(),
            Err(SnapshotIssue::TemplateMissing {
                decision: id,
                field: match field {
                    "gain" => "gain",
                    "risk" => "risk",
                    "decided" => "decided",
                    "review_if" => "review_if",
                    _ => "from",
                }
            })
        );
    }
}

#[test]
fn a_size_outside_xs_to_xl_does_not_parse() {
    for size in crate::decision::Size::ALL {
        assert_eq!(size.to_string().parse::<crate::decision::Size>(), Ok(size));
    }
    assert!("XXL".parse::<crate::decision::Size>().is_err());
    assert!("xs".parse::<crate::decision::Size>().is_err());
    let text = serde_json::to_string(&template())
        .unwrap()
        .replace("\"S\"", "\"XXL\"");
    assert!(serde_json::from_str::<crate::decision::Template>(&text).is_err());
}

#[test]
fn a_delta_needs_a_template() {
    use crate::knowledge::Draft;
    use crate::product::{Content, Identity};
    let delta = vec![Draft::Add {
        content: Content::Identity(Identity {
            vision: "v".to_owned(),
            audience: "a".to_owned(),
            problem: "p".to_owned(),
            principles: Vec::new(),
            non_goals: Vec::new(),
        }),
        citations: Vec::new(),
    }];
    let id = DecisionId::new(1);
    let bare = Decision::new(id, "Identity").with_delta(delta.clone());
    assert_eq!(
        bare.validate(),
        Err(SnapshotIssue::DeltaWithoutTemplate { decision: id })
    );
    let whole = bare.with_template(template());
    assert_eq!(whole.validate(), Ok(()));
}

#[test]
fn a_returned_decision_is_rewritten_or_rejected_never_accepted() {
    let id = DecisionId::new(1);
    let proposed = Decision::new(id, "Words").with_template(template());
    let draft = proposed
        .apply(&DecisionEvent::Returned {
            decision: id,
            reason: "FEAT-0003 moved".to_owned(),
        })
        .unwrap();
    assert_eq!(draft.status, DecisionStatus::Draft);
    assert_eq!(draft.returned.as_deref(), Some("FEAT-0003 moved"));
    assert!(matches!(
        draft.apply(&DecisionEvent::Accepted { decision: id }),
        Err(Refusal::DecisionOutOfOrder { .. })
    ));
    let again = draft
        .apply(&DecisionEvent::Redrafted {
            decision: id,
            delta: Vec::new(),
            architecture_delta: Vec::new(),
        })
        .unwrap();
    assert_eq!(again.status, DecisionStatus::Proposed);
    assert_eq!(again.returned, None);
    assert!(
        draft
            .apply(&DecisionEvent::Rejected { decision: id })
            .is_ok()
    );
}

/// MIS-0184: the tickets a mission closes are written once with it, and a mission stored
/// before them reads back with none and does not write the field.
#[test]
fn a_mission_keeps_the_tickets_it_closes_and_an_older_one_has_none() {
    use crate::id::TicketId;
    use crate::ticket::TicketType;
    let mut mission = Mission::new(MissionId::new(1), "Fix it");
    assert!(mission.closes.is_empty());
    let text = serde_json::to_string(&mission).unwrap();
    assert!(!text.contains("closes"), "{text}");
    mission.closes = vec![
        TicketId::new(TicketType::Bug, 3),
        TicketId::new(TicketType::Debt, 1),
    ];
    let text = serde_json::to_string(&mission).unwrap();
    assert!(
        text.contains("DEF-0003") && text.contains("DBT-0001"),
        "{text}"
    );
    assert_eq!(serde_json::from_str::<Mission>(&text).unwrap(), mission);
}

/// MIS-0276: a mission holds the context paths of its `mission.md`; an older one reads
/// without, and its snapshot does not write the field.
#[test]
fn a_mission_records_its_context_paths_and_an_older_one_reads_without() {
    let mut mission = Mission::new(MissionId::new(1), "Context");
    mission.context = vec!["CLAUDE.md".to_owned(), "docs/a.md".to_owned()];
    let text = serde_json::to_string(&mission).unwrap();
    assert_eq!(serde_json::from_str::<Mission>(&text).unwrap(), mission);

    let older = serde_json::to_string(&Mission::new(MissionId::new(2), "Older")).unwrap();
    assert!(!older.contains("\"context\""), "{older}");
    assert_eq!(
        serde_json::from_str::<Mission>(&older).unwrap().context,
        Vec::<String>::new()
    );
}

/// MIS-0276: a context path that leaves the repository is a plan issue.
#[test]
fn a_context_path_outside_the_repository_is_a_plan_issue() {
    let id = MissionId::new(1);
    let mut mission = Mission::new(id, "Context");
    let milestone = Milestone::new(MilestoneId::new(1), id, NonZeroU32::MIN, "one");
    mission.milestones = vec![milestone.id];
    mission.context = vec!["docs/ok.md".to_owned(), "a/b/c.rs".to_owned()];
    assert_eq!(mission.plan_issues(std::slice::from_ref(&milestone)), []);
    for bad in [
        "../secret",
        "docs/../../secret",
        "/etc/passwd",
        "",
        "docs//a.md",
        "./a.md",
        "docs\\a.md",
        "C:/a.md",
        "docs/",
    ] {
        mission.context = vec!["docs/ok.md".to_owned(), bad.to_owned()];
        assert_eq!(
            mission.plan_issues(std::slice::from_ref(&milestone)),
            [PlanIssue::ContextPath {
                path: bad.to_owned()
            }],
            "{bad:?}"
        );
    }
}

#[test]
fn a_bet_authorizes_its_pitch() {
    let bet = Authorizes::Bet {
        pitch: crate::id::PitchId::new(4),
        into: None,
    };
    assert_eq!(
        bet.entity(),
        crate::id::EntityId::Pitch(crate::id::PitchId::new(4))
    );
}
