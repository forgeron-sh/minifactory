//! MIS-0005 milestone 2: refs under `refs/minifactory/` whose names the layout would not
//! produce are skipped and reported, never a reason to refuse every read, and a fetch
//! does not create them.

use minifactory_model::{Declaration, FixEvent, FixId, FixItem, MilestoneId, MissionId};
use minifactory_store::layout::ref_of;
use minifactory_store::{Listing, Store, Stray, StrayReason};

use crate::common::*;

/// MIS-0001 in round 1 with one fix item, FIX-0001, through the store.
fn board_with_a_fix(store: &Store) {
    mission_in(store);
    let mut declarations = before_the_last_done();
    declarations.push(last_done());
    let id = store.allocate::<FixId>().unwrap();
    declarations.push(Declaration::NotValid {
        findings: vec![FixItem::new(id, mis(1), 1, "finding")],
    });
    declare(store, declarations);
}

fn stray(reference: &str, reason: StrayReason) -> Stray {
    Stray {
        reference: reference.to_owned(),
        reason,
    }
}

/// Refs a hand, another tool or a bug could leave under the namespace, each pointing at
/// `commit`: names the layout would not produce, and a symbolic ref.
fn junk(path: &std::path::Path, commit: &str, symbolic: bool) {
    for name in [
        "refs/minifactory/fixes/junk",
        "refs/minifactory/fixes/MIL-0001",
        "refs/minifactory/milestones/MIL-1",
        "refs/minifactory/milestones/sub/MIL-0003",
        "refs/minifactory/unknown/X",
    ] {
        git(path, &["update-ref", name, commit]);
    }
    if symbolic {
        git(
            path,
            &[
                "symbolic-ref",
                "refs/minifactory/milestones/MIL-0003",
                "refs/minifactory/milestones/MIL-0001",
            ],
        );
    }
}

#[test]
fn stray_refs_do_not_stop_a_board_from_reading_and_are_reported() {
    let repo = Repo::new();
    let store = repo.store();
    board_with_a_fix(&store);
    let read = store.read_board(mis(1)).unwrap();
    let commit = repo.ref_target(&ref_of(mil(1))).unwrap();
    junk(&repo.path, &commit, true);

    assert_eq!(store.read_board(mis(1)).unwrap(), read);
    assert_eq!(
        store.list::<MilestoneId>().unwrap(),
        Listing {
            ids: vec![mil(1), mil(2)],
            strays: vec![
                stray(
                    "refs/minifactory/milestones/MIL-0003",
                    StrayReason::Symbolic
                ),
                stray("refs/minifactory/milestones/MIL-1", StrayReason::Misnamed),
                stray(
                    "refs/minifactory/milestones/sub/MIL-0003",
                    StrayReason::Misnamed
                ),
            ],
        }
    );
    assert_eq!(
        store.list::<FixId>().unwrap(),
        Listing {
            ids: vec![fix(1)],
            strays: vec![
                stray("refs/minifactory/fixes/MIL-0001", StrayReason::Misnamed),
                stray("refs/minifactory/fixes/junk", StrayReason::Misnamed),
            ],
        }
    );
    // A type whose folder holds no stray lists clean.
    assert_eq!(store.list::<MissionId>().unwrap(), [mis(1)]);

    // The board still moves on.
    let after = declare(
        &store,
        vec![Declaration::Fix(FixEvent::Started { item: fix(1) })],
    );
    assert_eq!(store.read_board(mis(1)).unwrap(), after);
}

#[test]
fn fetch_creates_no_ref_the_layout_would_not_name_and_reports_it() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    board_with_a_fix(&store);
    store.push("origin").unwrap();
    let commit = git(&pair.authority, &["rev-parse", &ref_of(mil(1))]);
    // The authority holds the junk, and so does a second clone.
    junk(&pair.authority, &commit, false);
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();
    let empty = git(&other, &["mktree"]);
    let local_junk = git(&other, &["commit-tree", &empty, "-m", "junk"]);
    git(
        &other,
        &["update-ref", "refs/minifactory/fixes/junk", &local_junk],
    );

    let fetched = fetching.fetch("origin").unwrap();
    assert_eq!(
        fetched.refused,
        [
            stray("refs/minifactory/fixes/MIL-0001", StrayReason::Misnamed),
            stray("refs/minifactory/fixes/junk", StrayReason::Misnamed),
            stray("refs/minifactory/milestones/MIL-1", StrayReason::Misnamed),
            stray(
                "refs/minifactory/milestones/sub/MIL-0003",
                StrayReason::Misnamed
            ),
            stray("refs/minifactory/unknown/X", StrayReason::Misnamed),
        ]
    );
    // Only the refs the layout names came over; the local junk was left as it was.
    let names: Vec<String> = refs_of(&other).into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        [
            "refs/minifactory/counters/fixes",
            "refs/minifactory/counters/milestones",
            "refs/minifactory/counters/missions",
            "refs/minifactory/fixes/FIX-0001",
            "refs/minifactory/fixes/junk",
            "refs/minifactory/milestones/MIL-0001",
            "refs/minifactory/milestones/MIL-0002",
            "refs/minifactory/missions/MIS-0001",
        ]
    );
    assert_eq!(
        git(&other, &["rev-parse", "refs/minifactory/fixes/junk"]),
        local_junk
    );
    assert_eq!(
        fetching.read_board(mis(1)).unwrap(),
        store.read_board(mis(1)).unwrap()
    );
}

/// A symbolic ref under a name the layout produces, pointing at another entity's ref.
/// Git sends it as a direct ref, so it arrives elsewhere under a good name holding the
/// other entity's commit.
fn symbolic(path: &std::path::Path, name: &str, target: &str) {
    git(path, &["symbolic-ref", name, target]);
}

/// What the fetching clone must hold after a fetch that carried such refs: none of
/// them, each reported, and every board reading.
fn assert_kept_out(
    fetched: &minifactory_store::Fetched,
    other: &std::path::Path,
    store: &Store,
    fetching: &Store,
    names: &[&str],
) {
    assert_eq!(
        fetching.read_board(mis(1)).unwrap(),
        store.read_board(mis(1)).unwrap()
    );
    assert_eq!(fetching.list::<FixId>().unwrap(), [fix(1)]);
    for name in names {
        assert!(
            fetched
                .refused
                .contains(&stray(name, StrayReason::OtherEntity)),
            "{name} not reported: {:?}",
            fetched.refused
        );
        assert!(
            !refs_of(other).iter().any(|(local, _)| local == name),
            "{name} was created"
        );
    }
}

#[test]
fn symbolic_refs_on_the_authority_do_not_stop_a_board_from_reading_after_fetch() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    board_with_a_fix(&store);
    store.push("origin").unwrap();
    symbolic(
        &pair.authority,
        "refs/minifactory/fixes/FIX-0005",
        "refs/minifactory/fixes/FIX-0001",
    );
    symbolic(
        &pair.authority,
        "refs/minifactory/milestones/MIL-0009",
        "refs/minifactory/milestones/MIL-0001",
    );
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    assert_kept_out(
        &fetched,
        &other,
        &store,
        &fetching,
        &[
            "refs/minifactory/fixes/FIX-0005",
            "refs/minifactory/milestones/MIL-0009",
        ],
    );
}

#[test]
fn a_symbolic_ref_pushed_by_a_clone_does_not_stop_a_board_from_reading_in_another() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    board_with_a_fix(&store);
    symbolic(
        &pair.clone,
        "refs/minifactory/fixes/FIX-0005",
        "refs/minifactory/fixes/FIX-0001",
    );
    // The clone that holds it still reads its board.
    let read = store.read_board(mis(1)).unwrap();
    store.push("origin").unwrap();
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    assert_kept_out(
        &fetched,
        &other,
        &store,
        &fetching,
        &["refs/minifactory/fixes/FIX-0005"],
    );
    assert_eq!(fetching.read_board(mis(1)).unwrap(), read);
}

/// The same damage already stored, by a version of the store before this check or by
/// another hand: a fix ref holding another fix item's commit is left out of every board.
#[test]
fn a_fix_ref_holding_another_items_commit_does_not_stop_a_board_from_reading() {
    let repo = Repo::new();
    let store = repo.store();
    board_with_a_fix(&store);
    let read = store.read_board(mis(1)).unwrap();
    let commit = repo.ref_target(&ref_of(fix(1))).unwrap();
    repo.git(&["update-ref", "refs/minifactory/fixes/FIX-0005", &commit]);

    assert_eq!(store.read_board(mis(1)).unwrap(), read);
}
