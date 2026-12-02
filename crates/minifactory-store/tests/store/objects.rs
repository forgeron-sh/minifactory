//! Milestone 2: the layout of DEC-0009 and the objects of an entity's ref.

use minifactory_model::{
    AlertId, Board, BoardError, DebtId, Decision, DecisionId, DefectId, Drive, DriveId, EntityId,
    EntityKind, FixId, FixSnapshot, InitiativeId, MilestoneId, MilestoneSnapshot, MissionId,
    MissionSnapshot, NoteId, RiskId, Snapshot, SnapshotIssue, TrapId,
};
use minifactory_store::layout::{self, Named, counter_ref, entity_ref};
use minifactory_store::{Record, StoreError, Stray, StrayReason};

use crate::common::*;

#[test]
fn ref_names_are_exactly_those_of_dec_0009() {
    for (id, name) in [
        (
            EntityId::Mission(mis(1)),
            "refs/minifactory/missions/MIS-0001",
        ),
        (
            EntityId::Milestone(mil(1)),
            "refs/minifactory/milestones/MIL-0001",
        ),
        (EntityId::Fix(fix(1)), "refs/minifactory/fixes/FIX-0001"),
        (
            EntityId::Decision(DecisionId::new(1)),
            "refs/minifactory/decisions/DEC-0001",
        ),
        (
            EntityId::Drive(DriveId::new(1)),
            "refs/minifactory/drives/DRV-0001",
        ),
        (
            EntityId::Debt(DebtId::new(1)),
            "refs/minifactory/debts/DBT-0001",
        ),
        (
            EntityId::Defect(DefectId::new(1)),
            "refs/minifactory/defects/DEF-0001",
        ),
        (
            EntityId::Risk(RiskId::new(1)),
            "refs/minifactory/risks/RSK-0001",
        ),
        (
            EntityId::Note(NoteId::new(1)),
            "refs/minifactory/notes/NTE-0001",
        ),
        (
            EntityId::Trap(TrapId::new(1)),
            "refs/minifactory/traps/TRP-0001",
        ),
        (
            EntityId::Alert(AlertId::new(1)),
            "refs/minifactory/alerts/ALR-0001",
        ),
        (
            EntityId::Initiative(InitiativeId::new(1)),
            "refs/minifactory/initiatives/INI-0001",
        ),
        (
            EntityId::Milestone(mil(12345)),
            "refs/minifactory/milestones/MIL-12345",
        ),
    ] {
        assert_eq!(entity_ref(id), name);
    }
    for (kind, name) in [
        (EntityKind::Mission, "refs/minifactory/counters/missions"),
        (
            EntityKind::Milestone,
            "refs/minifactory/counters/milestones",
        ),
        (EntityKind::Fix, "refs/minifactory/counters/fixes"),
        (EntityKind::Decision, "refs/minifactory/counters/decisions"),
        (EntityKind::Drive, "refs/minifactory/counters/drives"),
        (EntityKind::Debt, "refs/minifactory/counters/debts"),
        (EntityKind::Defect, "refs/minifactory/counters/defects"),
        (EntityKind::Risk, "refs/minifactory/counters/risks"),
        (EntityKind::Note, "refs/minifactory/counters/notes"),
        (EntityKind::Trap, "refs/minifactory/counters/traps"),
        (EntityKind::Alert, "refs/minifactory/counters/alerts"),
        (
            EntityKind::Initiative,
            "refs/minifactory/counters/initiatives",
        ),
    ] {
        assert_eq!(counter_ref(kind), name);
    }
    // `named` reads both back: a debt entity and the debt counter.
    assert_eq!(
        layout::named("refs/minifactory/debts/DBT-0001"),
        Some(Named::Entity(EntityId::Debt(DebtId::new(1))))
    );
    assert_eq!(
        layout::named("refs/minifactory/counters/debts"),
        Some(Named::Counter(EntityKind::Debt))
    );
    assert_eq!(layout::folder(EntityKind::Debt), "debts");
    // `named` reads back an initiative and its counter; its word is its folder.
    assert_eq!(
        layout::named("refs/minifactory/initiatives/INI-0001"),
        Some(Named::Entity(EntityId::Initiative(InitiativeId::new(1))))
    );
    assert_eq!(
        layout::named("refs/minifactory/counters/initiatives"),
        Some(Named::Counter(EntityKind::Initiative))
    );
    assert_eq!(layout::folder(EntityKind::Initiative), "initiatives");
    assert_eq!(layout::named("refs/minifactory/missions/INI-0001"), None);
    assert_eq!(layout::named("refs/minifactory/initiatives/MIS-0001"), None);
    // A debt's identifier in another folder, and another's in debts/.
    assert_eq!(layout::named("refs/minifactory/questions/DBT-0001"), None);
    assert_eq!(layout::named("refs/minifactory/debts/QST-0001"), None);
    // `named` reads back a defect and a risk, and each counter.
    assert_eq!(
        layout::named("refs/minifactory/defects/DEF-0001"),
        Some(Named::Entity(EntityId::Defect(DefectId::new(1))))
    );
    assert_eq!(
        layout::named("refs/minifactory/risks/RSK-0001"),
        Some(Named::Entity(EntityId::Risk(RiskId::new(1))))
    );
    assert_eq!(
        layout::named("refs/minifactory/counters/defects"),
        Some(Named::Counter(EntityKind::Defect))
    );
    assert_eq!(
        layout::named("refs/minifactory/counters/risks"),
        Some(Named::Counter(EntityKind::Risk))
    );
    assert_eq!(layout::folder(EntityKind::Defect), "defects");
    assert_eq!(layout::folder(EntityKind::Risk), "risks");
    // An identifier in the folder of another kind is no ref of the store.
    assert_eq!(layout::named("refs/minifactory/debts/DEF-0001"), None);
    assert_eq!(layout::named("refs/minifactory/defects/RSK-0001"), None);
    assert_eq!(layout::named("refs/minifactory/risks/DEF-0001"), None);
    assert_eq!(layout::named("refs/minifactory/risks/DBT-0001"), None);
    // `named` reads back a note, a trap and an alert, and each counter.
    assert_eq!(
        layout::named("refs/minifactory/notes/NTE-0001"),
        Some(Named::Entity(EntityId::Note(NoteId::new(1))))
    );
    assert_eq!(
        layout::named("refs/minifactory/traps/TRP-0001"),
        Some(Named::Entity(EntityId::Trap(TrapId::new(1))))
    );
    assert_eq!(
        layout::named("refs/minifactory/alerts/ALR-0001"),
        Some(Named::Entity(EntityId::Alert(AlertId::new(1))))
    );
    assert_eq!(
        layout::named("refs/minifactory/counters/notes"),
        Some(Named::Counter(EntityKind::Note))
    );
    assert_eq!(
        layout::named("refs/minifactory/counters/traps"),
        Some(Named::Counter(EntityKind::Trap))
    );
    assert_eq!(
        layout::named("refs/minifactory/counters/alerts"),
        Some(Named::Counter(EntityKind::Alert))
    );
    assert_eq!(layout::folder(EntityKind::Note), "notes");
    assert_eq!(layout::folder(EntityKind::Trap), "traps");
    assert_eq!(layout::folder(EntityKind::Alert), "alerts");
    // An identifier in the folder of another kind is no ref of the store.
    assert_eq!(layout::named("refs/minifactory/notes/TRP-0001"), None);
    assert_eq!(layout::named("refs/minifactory/traps/ALR-0001"), None);
    assert_eq!(layout::named("refs/minifactory/alerts/NTE-0001"), None);
    assert_eq!(layout::named("refs/minifactory/risks/NTE-0001"), None);
    assert_eq!(layout::named("refs/minifactory/notes/RSK-0001"), None);
}

/// One entity of every type, written with plumbing commands.
fn every_type(repo: &Repo) {
    repo.write_history::<MissionSnapshot>(
        &entity_ref(EntityId::Mission(mis(1))),
        &mission_history(),
    );
    for n in [1, 2] {
        repo.write_history::<MilestoneSnapshot>(
            &entity_ref(EntityId::Milestone(mil(n))),
            &milestone_history(n),
        );
    }
    repo.write_history::<FixSnapshot>(&entity_ref(EntityId::Fix(fix(1))), &fix_history(1));
    repo.write_history::<Decision>(
        &entity_ref(EntityId::Decision(DecisionId::new(1))),
        &decision_history(1),
    );
    repo.write_history::<Drive>(
        &entity_ref(EntityId::Drive(DriveId::new(1))),
        &drive_history(1),
    );
}

#[test]
fn listing_a_type_returns_exactly_its_entities() {
    let repo = Repo::new();
    let store = repo.store();
    assert_eq!(store.list::<MilestoneId>().unwrap(), []);

    every_type(&repo);
    // Neighbours that are not entities of a type: a counter, a ref whose folder only
    // starts like a type's, and the same folder outside the minifactory namespace.
    let commit = repo
        .ref_target("refs/minifactory/milestones/MIL-0001")
        .unwrap();
    for neighbour in [
        "refs/minifactory/counters/milestones",
        "refs/minifactory/milestones-archive/MIL-0009",
        "refs/other/milestones/MIL-0008",
    ] {
        repo.git(&["update-ref", neighbour, &commit]);
    }

    assert_eq!(store.list::<MissionId>().unwrap(), [mis(1)]);
    assert_eq!(store.list::<MilestoneId>().unwrap(), [mil(1), mil(2)]);
    assert_eq!(store.list::<FixId>().unwrap(), [fix(1)]);
    assert_eq!(store.list::<DecisionId>().unwrap(), [DecisionId::new(1)]);
    assert_eq!(store.list::<DriveId>().unwrap(), [DriveId::new(1)]);
}

#[test]
fn a_ref_that_names_no_entity_is_reported_by_listing() {
    let repo = Repo::new();
    every_type(&repo);
    let commit = repo
        .ref_target("refs/minifactory/milestones/MIL-0001")
        .unwrap();
    repo.git(&[
        "update-ref",
        "refs/minifactory/milestones/MIL-0000",
        &commit,
    ]);
    // Reported in the listing's strays, by name, rather than as an error that would
    // stop every read of the type.
    let listing = repo.store().list::<MilestoneId>().unwrap();
    assert_eq!(
        listing.strays,
        [Stray {
            reference: "refs/minifactory/milestones/MIL-0000".to_owned(),
            reason: StrayReason::Misnamed,
        }]
    );
    assert_eq!(listing.ids, [mil(1), mil(2)]);
}

#[test]
fn the_latest_state_equals_the_replay_for_every_entity_type() {
    let repo = Repo::new();
    let store = repo.store();
    fn check<S>(
        repo: &Repo,
        store: &minifactory_store::Store,
        id: S::Id,
        records: &[minifactory_store::RecordOf<S>],
    ) where
        S: minifactory_store::Stored + PartialEq + std::fmt::Debug,
        minifactory_store::RecordOf<S>: PartialEq + std::fmt::Debug,
    {
        let reference = minifactory_store::layout::ref_of(id);
        let written = repo.write_history::<S>(&reference, records);
        let entry = store.read::<S>(id).unwrap().unwrap();
        assert_eq!(entry.snapshot, written, "{reference}");
        assert_eq!(entry.head.to_string(), repo.ref_target(&reference).unwrap());
        assert_eq!(
            store.replay::<S>(id).unwrap().unwrap(),
            entry.snapshot,
            "{reference}"
        );
        assert_eq!(store.history::<S>(id).unwrap(), records, "{reference}");
    }
    check::<MissionSnapshot>(&repo, &store, mis(1), &mission_history());
    check::<MilestoneSnapshot>(&repo, &store, mil(1), &milestone_history(1));
    check::<FixSnapshot>(&repo, &store, fix(1), &fix_history(1));
    check::<Decision>(&repo, &store, DecisionId::new(1), &decision_history(1));
    check::<Drive>(&repo, &store, DriveId::new(1), &drive_history(1));
}

#[test]
fn a_missing_entity_reads_as_nothing() {
    let repo = Repo::new();
    let store = repo.store();
    assert!(store.read::<MilestoneSnapshot>(mil(1)).unwrap().is_none());
    assert!(store.replay::<MilestoneSnapshot>(mil(1)).unwrap().is_none());
    assert_eq!(store.history::<MilestoneSnapshot>(mil(1)).unwrap(), []);
}

/// A ref whose latest commit holds `state` and a creation event.
fn crafted<S: minifactory_store::Stored>(
    repo: &Repo,
    reference: &str,
    definition: S::Definition,
    state: &S,
) {
    let event =
        serde_json::to_string(&Record::<S::Definition, S::Event>::Created(definition)).unwrap();
    repo.write_commit(
        reference,
        None,
        &event,
        &serde_json::to_string(state).unwrap(),
    );
}

#[test]
fn a_snapshot_that_fails_validation_is_refused_when_read() {
    let repo = Repo::new();
    let store = repo.store();

    // A milestone in `Done` without a test hash.
    let reference = entity_ref(EntityId::Milestone(mil(1)));
    let mut done = MilestoneSnapshot::new(milestone(1))
        .replay(&milestone_events(1))
        .unwrap();
    done.tests = None;
    crafted(&repo, &reference, milestone(1), &done);
    let err = store.read::<MilestoneSnapshot>(mil(1)).unwrap_err();
    assert!(
        matches!(&err, StoreError::Invalid { reference: r, issue: SnapshotIssue::MissingTestHash { milestone } } if *r == reference && *milestone == mil(1)),
        "{err}"
    );

    // A mission at round 9.
    let reference = entity_ref(EntityId::Mission(mis(1)));
    let mut snapshot = MissionSnapshot::new(mission(&[1]));
    snapshot.round = 9;
    crafted(&repo, &reference, mission(&[1]), &snapshot);
    let err = store.read::<MissionSnapshot>(mis(1)).unwrap_err();
    assert!(
        matches!(
            &err,
            StoreError::Invalid {
                issue: SnapshotIssue::RoundOutOfRange { round: 9, .. },
                ..
            }
        ),
        "{err}"
    );
    // Reading the board refuses it as well.
    let err = store.read_board(mis(1)).unwrap_err();
    assert!(
        matches!(
            &err,
            StoreError::Invalid {
                issue: SnapshotIssue::RoundOutOfRange { round: 9, .. },
                ..
            }
        ),
        "{err}"
    );

    // A fix item outside the rounds.
    let reference = entity_ref(EntityId::Fix(fix(1)));
    crafted(
        &repo,
        &reference,
        fix_item(1, 0),
        &FixSnapshot::new(fix_item(1, 0)),
    );
    let err = store.read::<FixSnapshot>(fix(1)).unwrap_err();
    assert!(
        matches!(
            &err,
            StoreError::Invalid {
                issue: SnapshotIssue::FixRoundOutOfRange { round: 0, .. },
                ..
            }
        ),
        "{err}"
    );
}

#[test]
fn a_snapshot_under_the_ref_of_another_entity_is_refused() {
    let repo = Repo::new();
    let reference = entity_ref(EntityId::Milestone(mil(1)));
    crafted(
        &repo,
        &reference,
        milestone(2),
        &MilestoneSnapshot::new(milestone(2)),
    );
    let err = repo.store().read::<MilestoneSnapshot>(mil(1)).unwrap_err();
    assert!(
        matches!(&err, StoreError::Corrupt { reference: r, .. } if *r == reference),
        "{err}"
    );
}

#[test]
fn a_history_the_model_refuses_is_refused_by_replay() {
    let repo = Repo::new();
    let reference = entity_ref(EntityId::Milestone(mil(1)));
    let created = repo.write_commit(
        &reference,
        None,
        &serde_json::to_string(&Record::<_, minifactory_model::MilestoneEvent>::Created(
            milestone(1),
        ))
        .unwrap(),
        &serde_json::to_string(&MilestoneSnapshot::new(milestone(1))).unwrap(),
    );
    // "Done" straight after creation, with a snapshot that claims it is fine.
    let done = milestone_events(1).pop().unwrap();
    let mut claimed = MilestoneSnapshot::new(milestone(1));
    claimed.state = minifactory_model::MilestoneState::Done { at: at(10) };
    claimed.tests = Some(hash("aa"));
    claimed.tree = Some(hash("bb"));
    repo.write_commit(
        &reference,
        Some(&created),
        &serde_json::to_string(&Record::<minifactory_model::Milestone, _>::Event(done)).unwrap(),
        &serde_json::to_string(&claimed).unwrap(),
    );
    let store = repo.store();
    // The snapshot alone passes validation: only the replay shows the history is wrong.
    assert_eq!(
        store
            .read::<MilestoneSnapshot>(mil(1))
            .unwrap()
            .unwrap()
            .snapshot,
        claimed
    );
    let err = store.replay::<MilestoneSnapshot>(mil(1)).unwrap_err();
    assert!(
        matches!(&err, StoreError::Corrupt { reference: r, .. } if *r == reference),
        "{err}"
    );

    // A history that does not start with a creation.
    let reference = entity_ref(EntityId::Milestone(mil(2)));
    repo.write_commit(
        &reference,
        None,
        &serde_json::to_string(&Record::<minifactory_model::Milestone, _>::Event(
            milestone_events(2).remove(0),
        ))
        .unwrap(),
        &serde_json::to_string(&MilestoneSnapshot::new(milestone(2))).unwrap(),
    );
    let err = store.replay::<MilestoneSnapshot>(mil(2)).unwrap_err();
    assert!(matches!(&err, StoreError::Corrupt { .. }), "{err}");
}

/// The mission of the board tests, in its first round of fix with one item.
fn board_in_round_one(repo: &Repo) {
    repo.write_history::<MissionSnapshot>(
        &entity_ref(EntityId::Mission(mis(1))),
        &mission_history(),
    );
    for n in [1, 2] {
        repo.write_history::<MilestoneSnapshot>(
            &entity_ref(EntityId::Milestone(mil(n))),
            &milestone_history(n),
        );
    }
    repo.write_history::<FixSnapshot>(
        &entity_ref(EntityId::Fix(fix(1))),
        &[Record::Created(fix_item(1, 1))],
    );
}

#[test]
fn a_board_is_read_from_the_refs_of_its_entities() {
    let repo = Repo::new();
    board_in_round_one(&repo);
    let store = repo.store();
    let read = store.read_board(mis(1)).unwrap();
    let expected = Board::from_snapshots(
        store
            .read::<MissionSnapshot>(mis(1))
            .unwrap()
            .unwrap()
            .snapshot,
        vec![
            store
                .read::<MilestoneSnapshot>(mil(1))
                .unwrap()
                .unwrap()
                .snapshot,
            store
                .read::<MilestoneSnapshot>(mil(2))
                .unwrap()
                .unwrap()
                .snapshot,
        ],
        vec![store.read::<FixSnapshot>(fix(1)).unwrap().unwrap().snapshot],
    )
    .unwrap();
    assert_eq!(read.board(), &expected);
    for id in [
        EntityId::Mission(mis(1)),
        EntityId::Milestone(mil(1)),
        EntityId::Milestone(mil(2)),
        EntityId::Fix(fix(1)),
    ] {
        assert_eq!(
            read.head(id).map(|head| head.to_string()),
            repo.ref_target(&entity_ref(id)),
            "{id}"
        );
    }
}

#[test]
fn a_board_holds_only_the_fix_items_of_its_mission() {
    let repo = Repo::new();
    board_in_round_one(&repo);
    let elsewhere = minifactory_model::FixItem::new(fix(2), mis(2), 1, "elsewhere");
    repo.write_history::<FixSnapshot>(
        &entity_ref(EntityId::Fix(fix(2))),
        &[Record::Created(elsewhere)],
    );
    let read = repo.store().read_board(mis(1)).unwrap();
    let fixes: Vec<FixId> = read.board().fixes().iter().map(|f| f.item.id).collect();
    assert_eq!(fixes, [fix(1)]);
    assert_eq!(read.head(EntityId::Fix(fix(2))), None);
}

#[test]
fn a_board_with_a_fix_item_of_a_round_not_opened_is_refused() {
    let repo = Repo::new();
    board_in_round_one(&repo);
    repo.write_history::<FixSnapshot>(
        &entity_ref(EntityId::Fix(fix(2))),
        &[Record::Created(fix_item(2, 2))],
    );
    let err = repo.store().read_board(mis(1)).unwrap_err();
    assert!(
        matches!(
            &err,
            StoreError::Board(BoardError::Snapshot(SnapshotIssue::FixRoundNotOpened {
                round: 2,
                opened: 1,
                ..
            }))
        ),
        "{err}"
    );
}

#[test]
fn reading_never_touches_the_working_tree_or_refs() {
    let repo = Repo::new();
    board_in_round_one(&repo);
    let before = repo.minifactory_refs();
    let store = repo.store();
    store.read_board(mis(1)).unwrap();
    store.replay::<MissionSnapshot>(mis(1)).unwrap();
    store.list::<FixId>().unwrap();
    assert_eq!(repo.minifactory_refs(), before);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

// MIS-0044: a ref holding what no command writes reads as invalid.

/// Reads `S` under `id` and expects `Invalid` with `issue`.
fn assert_invalid<S: minifactory_store::Stored>(
    store: &minifactory_store::Store,
    id: S::Id,
    issue: &SnapshotIssue,
    what: &str,
) {
    let Err(err) = store.read::<S>(id) else {
        panic!("{what}: read as valid");
    };
    assert!(
        matches!(&err, StoreError::Invalid { issue: found, .. } if found == issue),
        "{what}: {err}"
    );
    assert_eq!(err.to_string().lines().count(), 1, "{what}: {err}");
}

#[test]
fn crafted_control_characters_zero_caps_and_holds_read_as_invalid() {
    let repo = Repo::new();
    let store = repo.store();
    for (n, control) in ["\t", "\n", "\r", "\u{85}"].into_iter().enumerate() {
        let n = u32::try_from(n).unwrap() + 1;
        let title = format!("Two{control}lines");
        let mut decision = decision(n);
        decision.title = title.clone();
        crafted(
            &repo,
            &entity_ref(EntityId::Decision(DecisionId::new(n))),
            decision.clone(),
            &decision,
        );
        assert_invalid::<Decision>(
            &store,
            DecisionId::new(n),
            &SnapshotIssue::ControlCharacter {
                entity: EntityId::Decision(DecisionId::new(n)),
                field: "title",
            },
            "decision",
        );
    }
    let mut mission = mission(&[1]);
    mission.title = "Two\nlines".to_owned();
    crafted(
        &repo,
        &entity_ref(EntityId::Mission(mis(1))),
        mission.clone(),
        &MissionSnapshot::new(mission),
    );
    assert_invalid::<MissionSnapshot>(
        &store,
        mis(1),
        &SnapshotIssue::ControlCharacter {
            entity: EntityId::Mission(mis(1)),
            field: "title",
        },
        "mission",
    );
    let mut milestone = milestone(1);
    milestone.title = "Two\nlines".to_owned();
    crafted(
        &repo,
        &entity_ref(EntityId::Milestone(mil(1))),
        milestone.clone(),
        &MilestoneSnapshot::new(milestone),
    );
    assert_invalid::<MilestoneSnapshot>(
        &store,
        mil(1),
        &SnapshotIssue::ControlCharacter {
            entity: EntityId::Milestone(mil(1)),
            field: "title",
        },
        "milestone",
    );
    let mut item = fix_item(1, 1);
    item.title = "Two\nlines".to_owned();
    crafted(
        &repo,
        &entity_ref(EntityId::Fix(fix(1))),
        item.clone(),
        &FixSnapshot::new(item),
    );
    assert_invalid::<FixSnapshot>(
        &store,
        fix(1),
        &SnapshotIssue::ControlCharacter {
            entity: EntityId::Fix(fix(1)),
            field: "title",
        },
        "fix item",
    );

    // A drive with a zero cap, either one.
    for (bytes, files, cap) in [(0, 1, "bytes"), (1, 0, "files")] {
        let repo = Repo::new();
        let store = repo.store();
        let mut zero = drive(1);
        zero.caps = Some(minifactory_model::drive::DriveCaps { bytes, files });
        crafted(
            &repo,
            &entity_ref(EntityId::Drive(DriveId::new(1))),
            zero.clone(),
            &zero,
        );
        assert_invalid::<Drive>(
            &store,
            DriveId::new(1),
            &SnapshotIssue::DriveZeroCap {
                drive: DriveId::new(1),
                cap,
            },
            cap,
        );
    }
}

#[test]
fn a_crafted_mission_with_a_hold_that_does_not_match_its_state_reads_as_invalid() {
    use minifactory_model::{Hold, MissionState};
    let hold = |from| Hold {
        from,
        round: 0,
        reason: "why".to_owned(),
        next: "minifactory board".to_owned(),
    };
    let cases = [
        (MissionState::Held, None),
        (MissionState::Running, Some(hold(MissionState::Running))),
        (MissionState::Held, Some(hold(MissionState::Held))),
    ];
    for (state, held) in cases {
        let repo = Repo::new();
        let mut snapshot = MissionSnapshot::new(mission(&[1]));
        snapshot.state = state;
        snapshot.held = held;
        crafted(
            &repo,
            &entity_ref(EntityId::Mission(mis(1))),
            mission(&[1]),
            &snapshot,
        );
        assert_invalid::<MissionSnapshot>(
            &repo.store(),
            mis(1),
            &SnapshotIssue::HoldMismatch { mission: mis(1) },
            "hold",
        );
    }
}
