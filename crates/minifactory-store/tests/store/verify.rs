//! MIS-0005 milestone 4: a snapshot is checked against its history, and a fetch reports
//! what it carried that does not hold: a tampered ref, or a board left half-way through
//! a transition.

use minifactory_model::{
    BoardError, Decision, DecisionEvent, DecisionId, DecisionStatus, EntityKind, FlowIssue,
    MilestoneEvent, MilestoneSnapshot, MissionSnapshot,
};
use minifactory_store::layout::{counter_ref, ref_of};
use minifactory_store::{Flagged, Record, RecordOf, Store, StoreError};

use crate::common::*;

/// A decision commit written by hand after `parent`: `record` is what the history says,
/// `state` what `state.json` says.
fn by_hand(
    path: &std::path::Path,
    parent: Option<&str>,
    record: &RecordOf<Decision>,
    state: &Decision,
) -> String {
    write_commit_at(
        path,
        &ref_of(DecisionId::new(1)),
        parent,
        &serde_json::to_string(record).unwrap(),
        &serde_json::to_string(state).unwrap(),
        "edited by hand",
    )
}

fn accepted(id: DecisionId) -> Decision {
    let mut snapshot = decision(id.number());
    snapshot.status = DecisionStatus::Accepted;
    snapshot
}

#[test]
fn verify_reports_a_decision_whose_state_was_edited_by_hand() {
    let repo = Repo::new();
    let store = repo.store();
    let id = store.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Decision>(
            id,
            None,
            &Record::Created(decision(id.number())),
            HUMAN_ACTOR,
        )
        .unwrap();
    assert_eq!(store.verify::<Decision>(id).unwrap(), None);

    // The creation rewritten so that state.json says accepted: the history still holds
    // only the creation, which makes a proposed decision.
    let head = by_hand(
        &repo.path,
        None,
        &Record::Created(decision(id.number())),
        &accepted(id),
    );
    // A reader of the latest commit alone believes it.
    assert_eq!(
        store.read::<Decision>(id).unwrap().unwrap().snapshot.status,
        DecisionStatus::Accepted
    );
    let mismatch = store.verify::<Decision>(id).unwrap().unwrap();
    assert_eq!(mismatch.head.to_string(), head);
    assert_eq!(mismatch.latest.status, DecisionStatus::Accepted);
    assert_eq!(mismatch.replayed.status, DecisionStatus::Proposed);

    // Every entity the store wrote itself verifies.
    mission_in(&store);
    let read = declare(&store, before_the_last_done());
    assert_eq!(store.verify::<MissionSnapshot>(mis(1)).unwrap(), None);
    assert_eq!(store.verify::<MilestoneSnapshot>(mil(2)).unwrap(), None);
    assert_eq!(store.read_board(mis(1)).unwrap(), read);
}

#[test]
fn fetch_reports_a_tampered_ref_and_still_stores_it() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    for _ in 0..3 {
        store.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
    }
    let id = DecisionId::new(1);
    let created = store
        .append::<Decision>(id, None, &Record::Created(decision(1)), HUMAN_ACTOR)
        .unwrap();
    store.push("origin").unwrap();
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();
    let fetched = fetching.fetch("origin").unwrap();
    assert_eq!(fetched.tampered, []);

    // In the first clone, by hand: the decision accepted, while state.json says
    // superseded, and the decisions counter moved back from DEC-0003 to DEC-0001. Both
    // are fast-forwards, so the push takes them.
    let mut superseded = accepted(id);
    superseded.status = DecisionStatus::Superseded;
    let tampered = by_hand(
        &pair.clone,
        Some(&created.to_string()),
        &Record::Event(DecisionEvent::Accepted { decision: id }),
        &superseded,
    );
    let counter = counter_ref(EntityKind::Decision);
    let counter_head = git(&pair.clone, &["rev-parse", &counter]);
    let blob = git_with_input(
        &pair.clone,
        &["hash-object", "-w", "--stdin"],
        b"DEC-0001\n",
    );
    let tree = git_with_input(
        &pair.clone,
        &["mktree"],
        format!("100644 blob {blob}\tlast\n").as_bytes(),
    );
    let lowered = git(
        &pair.clone,
        &["commit-tree", &tree, "-p", &counter_head, "-m", "counter"],
    );
    git(&pair.clone, &["update-ref", &counter, &lowered]);
    store.push("origin").unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    let flagged: Vec<&str> = fetched
        .tampered
        .iter()
        .map(|flagged| flagged.reference.as_str())
        .collect();
    assert_eq!(flagged, [counter.as_str(), ref_of(id).as_str()]);
    for Flagged { reason, .. } in &fetched.tampered {
        assert!(!reason.is_empty() && !reason.contains('\n'), "{reason}");
    }
    // Reported, not refused: the clone holds what the authority holds.
    assert_eq!(fetched.forwarded, [counter.clone(), ref_of(id)]);
    assert_eq!(git(&other, &["rev-parse", &ref_of(id)]), tampered);
    assert_eq!(git(&other, &["rev-parse", &counter]), lowered);
    assert_eq!(fetched.boards, []);
}

#[test]
fn fetch_reports_a_board_left_half_way_through_a_transition() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    mission_in(&store);
    let read = declare(&store, before_the_last_done());
    store.push("origin").unwrap();
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();
    let fetched = fetching.fetch("origin").unwrap();
    assert_eq!(fetched.boards, []);
    assert_eq!(fetching.read_board(mis(1)).unwrap(), read);

    // The first clone writes the last milestone done alone, by hand, without the
    // review request that must come with it, and pushes it.
    write_foreign::<MilestoneSnapshot>(
        &pair.clone,
        mil(2),
        &read
            .head(minifactory_model::EntityId::Milestone(mil(2)))
            .unwrap()
            .to_string(),
        read.board().milestone(mil(2)).unwrap(),
        &MilestoneEvent::Done {
            milestone: mil(2),
            at: at(30),
        },
    );
    store.push("origin").unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    assert_eq!(fetched.forwarded, [ref_of(mil(2))]);
    // Each ref is a valid history of its own: only the board shows the half.
    assert_eq!(fetched.tampered, []);
    assert_eq!(fetched.boards.len(), 1, "{:?}", fetched.boards);
    assert_eq!(fetched.boards[0].reference, ref_of(mis(1)));
    assert!(!fetched.boards[0].reason.contains('\n'));
    let err = fetching.read_board(mis(1)).unwrap_err();
    assert!(
        matches!(
            &err,
            StoreError::Board(BoardError::Flow(FlowIssue::ReviewNotRequested { mission })) if *mission == mis(1)
        ),
        "{err}"
    );
}
