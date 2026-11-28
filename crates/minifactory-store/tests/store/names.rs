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
    let id = store.allocate::<FixId>(HUMAN_ACTOR).unwrap();
    declarations.push(not_valid(vec![FixItem::new(id, mis(1), 1, "finding")]));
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

/// Refs under a good name pointing at an entity of another type, each as
/// `(name, target)`, in name order: what review 2 found crosses folders the same way a
/// symbolic ref inside a folder does.
const ACROSS: [(&str, &str); 7] = [
    (
        "refs/minifactory/decisions/DEC-0009",
        "refs/minifactory/missions/MIS-0001",
    ),
    (
        "refs/minifactory/drives/DRV-0009",
        "refs/minifactory/decisions/DEC-0001",
    ),
    (
        "refs/minifactory/fixes/FIX-0006",
        "refs/minifactory/missions/MIS-0001",
    ),
    (
        "refs/minifactory/fixes/FIX-0007",
        "refs/minifactory/decisions/DEC-0001",
    ),
    (
        "refs/minifactory/fixes/FIX-0008",
        "refs/minifactory/milestones/MIL-0001",
    ),
    (
        "refs/minifactory/milestones/MIL-0009",
        "refs/minifactory/fixes/FIX-0001",
    ),
    (
        "refs/minifactory/missions/MIS-0009",
        "refs/minifactory/milestones/MIL-0001",
    ),
];

/// MIS-0001 in round 1 with FIX-0001; MIS-0002 with MIL-0003 and no fix item; and
/// DEC-0001, all through the store.
fn two_boards_and_a_decision(store: &Store) {
    board_with_a_fix(store);
    assert_eq!(store.allocate::<MissionId>(HUMAN_ACTOR).unwrap(), mis(2));
    assert_eq!(store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(3));
    let mut second = minifactory_model::Mission::new(mis(2), "Second");
    second.milestones = vec![mil(3)];
    store
        .append::<minifactory_model::MissionSnapshot>(
            mis(2),
            None,
            &minifactory_store::Record::Created(second),
            HUMAN_ACTOR,
        )
        .unwrap();
    store
        .append::<minifactory_model::MilestoneSnapshot>(
            mil(3),
            None,
            &minifactory_store::Record::Created(minifactory_model::Milestone::new(
                mil(3),
                mis(2),
                std::num::NonZeroU32::new(1).unwrap(),
                "the second board's milestone",
            )),
            HUMAN_ACTOR,
        )
        .unwrap();
    let id = store
        .allocate::<minifactory_model::DecisionId>(HUMAN_ACTOR)
        .unwrap();
    store
        .append::<minifactory_model::Decision>(
            id,
            None,
            &minifactory_store::Record::Created(decision(1)),
            HUMAN_ACTOR,
        )
        .unwrap();
}

/// Every board and the decision read in `reader` as they do in `writer`, which wrote
/// them.
fn assert_every_board_reads(writer: &Store, reader: &Store) {
    for id in [mis(1), mis(2)] {
        assert_eq!(
            reader.read_board(id).unwrap(),
            writer.read_board(id).unwrap(),
            "{id}"
        );
    }
    let decision = minifactory_model::DecisionId::new(1);
    assert_eq!(
        reader
            .read::<minifactory_model::Decision>(decision)
            .unwrap()
            .unwrap()
            .snapshot,
        writer
            .read::<minifactory_model::Decision>(decision)
            .unwrap()
            .unwrap()
            .snapshot
    );
}

/// The fetching clone holds none of `ACROSS`, reports each as another entity, and every
/// board reads there.
fn assert_across_kept_out(
    fetched: &minifactory_store::Fetched,
    other: &std::path::Path,
    writer: &Store,
    fetching: &Store,
) {
    assert_every_board_reads(writer, fetching);
    let local: Vec<String> = refs_of(other).into_iter().map(|(name, _)| name).collect();
    for (name, _) in ACROSS {
        assert!(
            fetched
                .refused
                .contains(&stray(name, StrayReason::OtherEntity)),
            "{name} not reported: {:?}",
            fetched.refused
        );
        assert!(
            !local.iter().any(|local| local == name),
            "{name} was created"
        );
    }
    assert_eq!(fetched.tampered, []);
}

#[test]
fn refs_holding_another_kind_of_entity_on_the_authority_do_not_stop_a_board_from_reading() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    two_boards_and_a_decision(&store);
    store.push("origin").unwrap();
    for (name, target) in ACROSS {
        symbolic(&pair.authority, name, target);
    }
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    assert_across_kept_out(&fetched, &other, &store, &fetching);
}

#[test]
fn refs_holding_another_kind_of_entity_pushed_by_a_clone_do_not_stop_a_board_from_reading() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    two_boards_and_a_decision(&store);
    for (name, target) in ACROSS {
        symbolic(&pair.clone, name, target);
    }
    // The clone that holds them still reads, pushes, and fetches.
    assert_every_board_reads(&store, &store);
    store.push("origin").unwrap();
    store.fetch("origin").unwrap();
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    assert_across_kept_out(&fetched, &other, &store, &fetching);
}

/// The same refs stored as direct refs, by another hand or an older store: every board
/// reads, and each type's listing returns them among its strays, not as entities.
#[test]
fn refs_holding_another_kind_of_entity_stored_by_hand_do_not_stop_a_board_from_reading() {
    let repo = Repo::new();
    let store = repo.store();
    two_boards_and_a_decision(&store);
    let before = Repo::new();
    let reference = before.store();
    two_boards_and_a_decision(&reference);
    for (name, target) in ACROSS {
        let commit = repo.ref_target(target).unwrap();
        repo.git(&["update-ref", name, &commit]);
    }

    for id in [mis(1), mis(2)] {
        assert_eq!(
            store.read_board(id).unwrap().board(),
            reference.read_board(id).unwrap().board(),
            "{id}"
        );
    }
    let across = |folder: &str| -> Vec<Stray> {
        ACROSS
            .iter()
            .filter(|(name, _)| name.starts_with(folder))
            .map(|(name, _)| stray(name, StrayReason::OtherEntity))
            .collect()
    };
    assert_eq!(
        store.list::<FixId>().unwrap(),
        Listing {
            ids: vec![fix(1)],
            strays: across("refs/minifactory/fixes/"),
        }
    );
    assert_eq!(
        store.list::<MilestoneId>().unwrap(),
        Listing {
            ids: vec![mil(1), mil(2), mil(3)],
            strays: across("refs/minifactory/milestones/"),
        }
    );
    assert_eq!(
        store.list::<MissionId>().unwrap(),
        Listing {
            ids: vec![mis(1), mis(2)],
            strays: across("refs/minifactory/missions/"),
        }
    );
    assert_eq!(
        store.list::<minifactory_model::DecisionId>().unwrap(),
        Listing {
            ids: vec![minifactory_model::DecisionId::new(1)],
            strays: across("refs/minifactory/decisions/"),
        }
    );
    assert_eq!(
        store.list::<minifactory_model::DriveId>().unwrap(),
        Listing {
            ids: vec![],
            strays: across("refs/minifactory/drives/"),
        }
    );
}

/// Fix refs whose commit no entity's snapshot is in, each as `(name, target)`: the
/// fix items' counter, and a branch of the code.
const UNREADABLE: [(&str, &str); 2] = [
    (
        "refs/minifactory/fixes/FIX-0006",
        "refs/minifactory/counters/fixes",
    ),
    ("refs/minifactory/fixes/FIX-0007", "refs/heads/codebranch"),
];

/// A commit of code, outside `refs/minifactory/`, on `refs/heads/codebranch`.
fn code_branch(path: &std::path::Path) {
    let blob = git_with_input(path, &["hash-object", "-w", "--stdin"], b"fn main() {}\n");
    let tree = git_with_input(
        path,
        &["mktree"],
        format!("100644 blob {blob}\tmain.rs\n").as_bytes(),
    );
    let commit = git(path, &["commit-tree", &tree, "-m", "code"]);
    git(path, &["update-ref", "refs/heads/codebranch", &commit]);
}

/// Every board reads in `clone`, and its fix listing holds FIX-0001 with each of
/// `names` among its strays as unreadable.
fn assert_fixes_contained(writer: &Store, clone: &Store, names: &[&str]) {
    assert_every_board_reads(writer, clone);
    let listing = clone.list::<FixId>().unwrap();
    assert_eq!(listing.ids, [fix(1)]);
    for name in names {
        assert!(
            listing.strays.iter().any(|stray| stray.reference == *name),
            "{name} not among the strays: {:?}",
            listing.strays
        );
    }
}

/// Each of `names` is reported by the fetch, whether refused or stored as tampered.
fn assert_reported(fetched: &minifactory_store::Fetched, names: &[&str]) {
    for name in names {
        assert!(
            fetched.refused.iter().any(|stray| stray.reference == *name)
                || fetched
                    .tampered
                    .iter()
                    .any(|flagged| flagged.reference == *name),
            "{name} not reported: {fetched:?}"
        );
    }
}

fn unreadable_names() -> Vec<&'static str> {
    UNREADABLE.iter().map(|(name, _)| *name).collect()
}

#[test]
fn fix_refs_to_a_counter_or_a_branch_on_the_authority_do_not_stop_a_board_from_reading() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    two_boards_and_a_decision(&store);
    store.push("origin").unwrap();
    code_branch(&pair.authority);
    for (name, target) in UNREADABLE {
        symbolic(&pair.authority, name, target);
    }
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    assert_reported(&fetched, &unreadable_names());
    assert_fixes_contained(&store, &fetching, &unreadable_names());
    // The writer fetches them too, and still reads and pushes.
    let fetched = store.fetch("origin").unwrap();
    assert_reported(&fetched, &unreadable_names());
    assert_fixes_contained(&store, &store, &unreadable_names());
    store.push("origin").unwrap();
}

#[test]
fn fix_refs_to_a_counter_or_a_branch_pushed_by_a_clone_do_not_stop_a_board_from_reading() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    two_boards_and_a_decision(&store);
    code_branch(&pair.clone);
    for (name, target) in UNREADABLE {
        symbolic(&pair.clone, name, target);
    }
    assert_every_board_reads(&store, &store);
    store.push("origin").unwrap();
    // The clone that pushed them can still fetch, and push again.
    store.fetch("origin").unwrap();
    store.push("origin").unwrap();
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    assert_reported(&fetched, &unreadable_names());
    assert_fixes_contained(&store, &fetching, &unreadable_names());
}

#[test]
fn fix_refs_to_a_counter_or_a_branch_stored_by_hand_do_not_stop_a_board_from_reading() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    two_boards_and_a_decision(&store);
    code_branch(&pair.clone);
    for (name, target) in UNREADABLE {
        let commit = git(&pair.clone, &["rev-parse", target]);
        git(&pair.clone, &["update-ref", name, &commit]);
    }
    assert_fixes_contained(&store, &store, &unreadable_names());
    store.push("origin").unwrap();
    store.fetch("origin").unwrap();
    store.push("origin").unwrap();
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    assert_reported(&fetched, &unreadable_names());
    assert_fixes_contained(&store, &fetching, &unreadable_names());
}

/// A ref at an object that is not a commit (a blob, a tree, an annotated tag) under
/// a good name: no listing fails, every board reads, and a fetch reports it.
#[test]
fn refs_at_a_blob_a_tree_or_a_tag_do_not_stop_a_listing_or_a_board() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    two_boards_and_a_decision(&store);
    let path = &pair.clone;
    let blob = git_with_input(path, &["hash-object", "-w", "--stdin"], b"not a commit\n");
    let tree = git_with_input(
        path,
        &["mktree"],
        format!("100644 blob {blob}\tfile\n").as_bytes(),
    );
    let head = git(path, &["rev-parse", &ref_of(fix(1))]);
    git(path, &["tag", "-a", "-m", "a tag", "annotated", &head]);
    let tag = git(path, &["rev-parse", "refs/tags/annotated"]);
    let refs = [
        ("refs/minifactory/fixes/FIX-0009", blob.as_str()),
        ("refs/minifactory/missions/MIS-0009", tree.as_str()),
        ("refs/minifactory/decisions/DEC-0009", tag.as_str()),
    ];
    for (name, object) in refs {
        git(path, &["update-ref", name, object]);
    }
    let names: Vec<&str> = refs.iter().map(|(name, _)| *name).collect();

    assert_fixes_contained(&store, &store, &names[..1]);
    let missions = store.list::<MissionId>().unwrap();
    assert_eq!(missions.ids, [mis(1), mis(2)]);
    assert!(missions.strays.iter().any(|s| s.reference == names[1]));
    let decisions = store.list::<minifactory_model::DecisionId>().unwrap();
    assert_eq!(decisions.ids, [minifactory_model::DecisionId::new(1)]);
    assert!(decisions.strays.iter().any(|s| s.reference == names[2]));

    store.push("origin").unwrap();
    store.fetch("origin").unwrap();
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();
    let fetched = fetching.fetch("origin").unwrap();
    assert_reported(&fetched, &names);
    assert_every_board_reads(&store, &fetching);
    assert_eq!(fetching.list::<MissionId>().unwrap().ids, [mis(1), mis(2)]);
}
