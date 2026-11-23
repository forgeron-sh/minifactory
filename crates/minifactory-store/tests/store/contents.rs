//! MIS-0008 milestone 2: the `drive-content` namespace. A content ref is neither an
//! entity nor a stray of any folder; one that cannot be restored is reported and set
//! aside, never a reason for a listing, a board or a fetch to fail (NB-0021), and every
//! folder is tested against it (NB-0022).

use std::path::Path;

use minifactory_model::{
    DecisionId, Drive, DriveId, FixId, Layout, Lifetime, MilestoneId, MissionId, Scope,
};
use minifactory_store::layout::{self, Named, content_ref, ref_of};
use minifactory_store::{Flagged, Store, StoreError, Stray, StrayReason};

use crate::common::*;
use crate::drives::{Folder, HUMAN, count_commits, create_drive, drv, files_at, files_of, fill};

/// A commit whose tree holds `files`, flat, written with plumbing. Returns it.
fn content_commit(path: &Path, files: &[(&str, &[u8])]) -> String {
    let mut listing = String::new();
    for (name, bytes) in files {
        let blob = git_with_input(path, &["hash-object", "-w", "--stdin"], bytes);
        listing.push_str(&format!("100644 blob {blob}\t{name}\n"));
    }
    let tree = git_with_input(path, &["mktree"], listing.as_bytes());
    git(path, &["commit-tree", &tree, "-m", "by hand"])
}

fn free(n: u32) -> Drive {
    Drive::new(
        drv(n),
        format!("drive {n}"),
        Scope::Shared,
        Lifetime::Permanent,
        Layout::Free,
    )
}

/// MIS-0001 with two milestones, and drives DRV-0001 to DRV-0006: the first five free,
/// the sixth the mission drive of MIS-0001. DRV-0001 holds one save.
fn repository(store: &Store) -> Folder {
    mission_in(store);
    for n in 1..=5 {
        create_drive(store, free(n));
    }
    create_drive(store, Drive::for_mission(drv(6), MissionId::new(1)));
    let folder = Folder::new();
    fill(&folder.path, &[("notes.md", b"good notes\n")]);
    store
        .save_drive(drv(1), &folder.path, HUMAN, None, "good")
        .unwrap();
    folder
}

/// The bad content refs, by name: what each points at is written by [`bad_content`].
const BAD: [&str; 6] = [
    "refs/minifactory/drive-content/DRV-0002",
    "refs/minifactory/drive-content/DRV-0003",
    "refs/minifactory/drive-content/DRV-0004",
    "refs/minifactory/drive-content/DRV-0006",
    "refs/minifactory/drive-content/DRV-0009",
    "refs/minifactory/drive-content/junk",
];

/// Writes the bad content refs in the repository at `path`: DRV-0002 at a commit that
/// holds a binary file, DRV-0003 at a blob, DRV-0004 at a tree, DRV-0006 (the mission
/// drive) at the mission's own commit, whose files are outside its layout, DRV-0009 at a
/// good commit of a drive that does not exist, `junk` under a name the layout would
/// not write; and DRV-0005 as a symbolic ref to DRV-0001's content.
fn bad_content(path: &Path) {
    let binary = content_commit(path, &[("image.png", b"\x89PNG\0\0")]);
    git(path, &["update-ref", BAD[0], &binary]);
    let blob = git_with_input(path, &["hash-object", "-w", "--stdin"], b"a blob\n");
    git(path, &["update-ref", BAD[1], &blob]);
    let tree = git_with_input(
        path,
        &["mktree"],
        format!("100644 blob {blob}\tnotes.md\n").as_bytes(),
    );
    git(path, &["update-ref", BAD[2], &tree]);
    let mission = git(path, &["rev-parse", &ref_of(mis(1))]);
    git(path, &["update-ref", BAD[3], &mission]);
    let orphan = content_commit(path, &[("notes.md", b"no drive\n")]);
    git(path, &["update-ref", BAD[4], &orphan]);
    git(path, &["update-ref", BAD[5], &orphan]);
    git(
        path,
        &[
            "symbolic-ref",
            "refs/minifactory/drive-content/DRV-0005",
            "refs/minifactory/drive-content/DRV-0001",
        ],
    );
}

fn every_drive() -> Vec<DriveId> {
    (1..=6).map(drv).collect()
}

/// Every listing holds exactly its entities and no stray, and the board reads.
fn assert_listings_clean(store: &Store, reference: &Store) {
    assert_eq!(
        store.read_board(mis(1)).unwrap().board(),
        reference.read_board(mis(1)).unwrap().board()
    );
    assert_eq!(store.list::<MissionId>().unwrap(), [mis(1)]);
    assert_eq!(store.list::<MilestoneId>().unwrap(), [mil(1), mil(2)]);
    let fixes = store.list::<FixId>().unwrap();
    assert!(fixes.ids.is_empty() && fixes.strays.is_empty(), "{fixes:?}");
    let decisions = store.list::<DecisionId>().unwrap();
    assert!(
        decisions.ids.is_empty() && decisions.strays.is_empty(),
        "{decisions:?}"
    );
    let drives = store.list::<DriveId>().unwrap();
    assert_eq!(drives.ids, every_drive());
    assert_eq!(drives.strays, []);
}

#[test]
fn a_content_ref_is_named_by_the_layout_and_is_no_entity_or_counter() {
    assert_eq!(
        layout::named("refs/minifactory/drive-content/DRV-0001"),
        Some(Named::Content(drv(1)))
    );
    for name in [
        "refs/minifactory/drive-content/DRV-1",
        "refs/minifactory/drive-content/MIS-0001",
        "refs/minifactory/drive-content/DRV-0001/x",
        "refs/minifactory/drive-content/",
        "refs/minifactory/drive-contents/DRV-0001",
    ] {
        assert_eq!(layout::named(name), None, "{name}");
    }
    assert_eq!(
        layout::named("refs/minifactory/drives/DRV-0001"),
        Some(Named::Entity(minifactory_model::EntityId::Drive(drv(1))))
    );
}

#[test]
fn good_content_refs_are_neither_strays_nor_entities_of_any_folder() {
    let repo = Repo::new();
    let store = repo.store();
    let _folder = repository(&store);
    let reference = Repo::new();
    let reference_store = reference.store();
    mission_in(&reference_store);
    assert_listings_clean(&store, &reference_store);
    assert_eq!(store.verify_contents().unwrap(), []);
}

#[test]
fn bad_content_refs_stored_by_hand_stop_no_listing_or_board_and_are_reported() {
    let repo = Repo::new();
    let store = repo.store();
    let folder = repository(&store);
    let reference = Repo::new();
    let reference_store = reference.store();
    mission_in(&reference_store);
    bad_content(&repo.path);

    assert_listings_clean(&store, &reference_store);

    let reported = store.verify_contents().unwrap();
    let names: Vec<&str> = reported
        .iter()
        .map(|flag| flag.reference.as_str())
        .collect();
    let mut expected: Vec<&str> = BAD.to_vec();
    expected.push("refs/minifactory/drive-content/DRV-0005");
    expected.sort_unstable();
    assert_eq!(names, expected, "{reported:?}");
    let reason = |name: &str| -> String {
        reported
            .iter()
            .find(|flag| flag.reference == name)
            .map(|flag| flag.reason.clone())
            .unwrap()
    };
    assert!(reason(BAD[0]).contains("image.png"), "{}", reason(BAD[0]));
    assert!(reason(BAD[4]).contains("DRV-0009"), "{}", reason(BAD[4]));
    assert!(reason(BAD[3]).contains("outside the imposed layout"));
    for flag in &reported {
        assert_eq!(flag.reason.lines().count(), 1, "{flag:?}");
    }

    // A restore of each bad drive is refused, writing nothing.
    for n in [2, 3, 4, 5, 6] {
        let destination = folder.sibling(&format!("restore-{n}"));
        let err = store
            .restore_drive(drv(n), &destination, HUMAN, false)
            .unwrap_err();
        assert!(err.is_about_content(), "DRV-{n}: {err}");
        assert!(!destination.exists(), "DRV-{n}");
    }
    // The good one still restores.
    let destination = folder.sibling("good");
    store
        .restore_drive(drv(1), &destination, HUMAN, false)
        .unwrap();
    assert_eq!(files_of(&destination), files_of(&folder.path));
}

fn assert_flagged(flagged: &[Flagged], name: &str) {
    assert!(
        flagged.iter().any(|flag| flag.reference == name),
        "{name} not flagged: {flagged:?}"
    );
}

#[test]
fn a_fetch_carries_good_content_and_sets_bad_content_aside() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let folder = repository(&store);
    store.push("origin").unwrap();
    bad_content(&pair.authority);
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    // The good content came over, and restores to the same files.
    assert!(
        fetched.forwarded.contains(&content_ref(drv(1))),
        "{fetched:?}"
    );
    let destination = folder.sibling("fetched");
    fetching
        .restore_drive(drv(1), &destination, HUMAN, false)
        .unwrap();
    assert_eq!(files_of(&destination), files_of(&folder.path));

    // What is no commit, or under a name the layout would not write, is not created.
    for (name, reason) in [
        (BAD[1], StrayReason::Unreadable),
        (BAD[2], StrayReason::Unreadable),
        (BAD[5], StrayReason::Misnamed),
    ] {
        assert!(
            fetched.refused.contains(&Stray {
                reference: name.to_owned(),
                reason,
            }),
            "{name}: {:?}",
            fetched.refused
        );
        assert!(
            !refs_of(&other).iter().any(|(local, _)| local == name),
            "{name} created"
        );
    }
    // A commit that cannot be restored is stored and reported.
    assert_flagged(&fetched.contents, BAD[0]);
    assert_flagged(&fetched.contents, BAD[3]);
    assert_flagged(&fetched.contents, BAD[4]);
    assert_eq!(fetched.diverged, Vec::<String>::new());
    assert_eq!(fetched.tampered, []);
    assert_eq!(fetched.boards, []);
    assert_listings_clean(&fetching, &store);
}

#[test]
fn bad_content_pushed_by_a_clone_stops_none_of_its_reads_or_transport() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let _folder = repository(&store);
    bad_content(&pair.clone);
    let reference = Repo::new();
    let reference_store = reference.store();
    mission_in(&reference_store);

    store.push("origin").unwrap();
    let fetched = store.fetch("origin").unwrap();
    assert_eq!(fetched.diverged, Vec::<String>::new());
    assert_listings_clean(&store, &reference_store);
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();
    fetching.fetch("origin").unwrap();
    assert_listings_clean(&fetching, &reference_store);
}

#[test]
fn a_local_content_ref_that_is_no_commit_does_not_stop_a_fetch() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let _folder = repository(&store);
    store.push("origin").unwrap();
    let other = pair.second_clone();
    let blob = git_with_input(&other, &["hash-object", "-w", "--stdin"], b"junk\n");
    git(&other, &["update-ref", &content_ref(drv(1)), &blob]);
    let fetching = Store::open(&other).unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    assert!(
        fetched.refused.contains(&Stray {
            reference: content_ref(drv(1)),
            reason: StrayReason::Unreadable,
        }),
        "{fetched:?}"
    );
    assert_eq!(git(&other, &["rev-parse", &content_ref(drv(1))]), blob);
    assert_eq!(fetching.list::<DriveId>().unwrap().ids, every_drive());
}

#[test]
fn a_fetch_moves_content_forward_only_and_reports_a_diverged_ref() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let folder = repository(&store);
    store.push("origin").unwrap();
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();
    fetching.fetch("origin").unwrap();

    // Ahead here: a fetch leaves it, a push sends it.
    let first = fetching.drive_head(drv(1)).unwrap();
    let other_folder = Folder::new();
    fetching
        .restore_drive(drv(1), &other_folder.path, HUMAN, false)
        .unwrap();
    fill(&other_folder.path, &[("more.md", b"more\n")]);
    let ahead = fetching
        .save_drive(drv(1), &other_folder.path, HUMAN, first, "ahead")
        .unwrap();
    let fetched = fetching.fetch("origin").unwrap();
    assert!(!fetched.forwarded.contains(&content_ref(drv(1))));
    assert_eq!(fetching.drive_head(drv(1)).unwrap(), Some(ahead.head));
    fetching.push("origin").unwrap();
    assert_eq!(
        git(&pair.authority, &["rev-parse", &content_ref(drv(1))]),
        ahead.head.to_string()
    );

    // Behind there: the first clone moves forward.
    let fetched = store.fetch("origin").unwrap();
    assert!(fetched.forwarded.contains(&content_ref(drv(1))));
    assert_eq!(store.drive_head(drv(1)).unwrap(), Some(ahead.head));

    // Both save on the same head: the second to push has diverged, and is left alone.
    let restored = Folder::new();
    store
        .restore_drive(drv(1), &restored.path, HUMAN, false)
        .unwrap();
    fill(&restored.path, &[("here.md", b"here\n")]);
    let here = store
        .save_drive(drv(1), &restored.path, HUMAN, Some(ahead.head), "here")
        .unwrap();
    fill(&other_folder.path, &[("there.md", b"there\n")]);
    fetching
        .save_drive(drv(1), &other_folder.path, HUMAN, Some(ahead.head), "there")
        .unwrap();
    fetching.push("origin").unwrap();
    let fetched = store.fetch("origin").unwrap();
    assert_eq!(fetched.diverged, [content_ref(drv(1))]);
    assert_eq!(store.drive_head(drv(1)).unwrap(), Some(here.head));
    assert!(matches!(
        store.push("origin").unwrap_err(),
        StoreError::Rejected { .. }
    ));
    assert_eq!(count_commits(&pair.clone, &content_ref(drv(1))), 3);
    assert_eq!(
        files_at(&pair.clone, &content_ref(drv(1))),
        files_of(&restored.path)
    );
    drop(folder);
}

/// A content commit under each entity folder is a stray of that folder, and every
/// board still reads: the rule holds in every sibling folder (NB-0022).
#[test]
fn a_content_commit_under_any_entity_folder_is_a_stray_of_it() {
    let repo = Repo::new();
    let store = repo.store();
    let _folder = repository(&store);
    let reference = Repo::new();
    let reference_store = reference.store();
    mission_in(&reference_store);
    let commit = git(&repo.path, &["rev-parse", &content_ref(drv(1))]);
    let names = [
        "refs/minifactory/missions/MIS-0002",
        "refs/minifactory/milestones/MIL-0003",
        "refs/minifactory/fixes/FIX-0001",
        "refs/minifactory/decisions/DEC-0001",
        "refs/minifactory/drives/DRV-0007",
    ];
    for name in names {
        repo.git(&["update-ref", name, &commit]);
    }
    let unreadable = |name: &str| Stray {
        reference: name.to_owned(),
        reason: StrayReason::Unreadable,
    };
    assert_eq!(
        store.read_board(mis(1)).unwrap().board(),
        reference_store.read_board(mis(1)).unwrap().board()
    );
    assert_eq!(
        store.list::<MissionId>().unwrap().strays,
        [unreadable(names[0])]
    );
    assert_eq!(
        store.list::<MilestoneId>().unwrap().strays,
        [unreadable(names[1])]
    );
    assert_eq!(
        store.list::<FixId>().unwrap().strays,
        [unreadable(names[2])]
    );
    assert_eq!(
        store.list::<DecisionId>().unwrap().strays,
        [unreadable(names[3])]
    );
    let drives = store.list::<DriveId>().unwrap();
    assert_eq!(drives.ids, every_drive());
    assert_eq!(drives.strays, [unreadable(names[4])]);
    assert_eq!(store.verify_contents().unwrap(), []);
}

#[test]
fn a_push_sends_the_content_refs() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let _folder = repository(&store);
    store.push("origin").unwrap();
    assert_eq!(
        git(&pair.authority, &["rev-parse", &content_ref(drv(1))]),
        git(&pair.clone, &["rev-parse", &content_ref(drv(1))])
    );
}

/// The same in every folder, entities and counters included: a local ref at a blob
/// used to stop every fetch, since its history was walked as a commit's (NB-0022).
#[test]
fn a_local_ref_that_is_no_commit_in_any_folder_does_not_stop_a_fetch() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let _folder = repository(&store);
    store.push("origin").unwrap();
    let names = [
        "refs/minifactory/missions/MIS-0001",
        "refs/minifactory/milestones/MIL-0001",
        "refs/minifactory/drives/DRV-0002",
        "refs/minifactory/counters/missions",
        "refs/minifactory/counters/drives",
        "refs/minifactory/drive-content/DRV-0001",
    ];
    let other = pair.second_clone();
    let blob = git_with_input(&other, &["hash-object", "-w", "--stdin"], b"junk\n");
    for name in names {
        git(&other, &["update-ref", name, &blob]);
    }
    let fetching = Store::open(&other).unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    for name in names {
        assert!(
            fetched.refused.contains(&Stray {
                reference: name.to_owned(),
                reason: StrayReason::Unreadable,
            }),
            "{name}: {:?}",
            fetched.refused
        );
        assert_eq!(git(&other, &["rev-parse", name]), blob, "{name}");
    }
    // The board those refs belong to is reported, not a reason to stop.
    assert!(
        fetched
            .boards
            .iter()
            .any(|flag| flag.reference == "refs/minifactory/missions/MIS-0001"),
        "{fetched:?}"
    );
    // What was not broken here came over.
    assert!(
        fetched
            .forwarded
            .contains(&"refs/minifactory/milestones/MIL-0002".to_owned()),
        "{fetched:?}"
    );
}
