//! MIS-0005 milestone 5: the authority's own compare-and-swap, made deterministic with a
//! hook, and histories that hold a merge.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use minifactory_model::{
    Decision, DecisionEvent, DecisionId, DecisionStatus, Declaration, EntityId, MilestoneEvent,
    MilestoneSnapshot,
};
use minifactory_store::layout::{counter_ref, ref_of};
use minifactory_store::{Record, RecordOf, Store, StoreError};

use crate::common::*;

/// A `pre-receive` hook on the authority that holds the first push until a second one
/// has reached the hook too, so both received the same advertisement, then lets the
/// first finish and holds the second a while longer: the authority moves the first
/// push's refs, and must then refuse the second on its own compare-and-swap.
fn hold_pushes(authority: &Path, entered: &Path) {
    let script = format!(
        r#"#!/bin/sh
cat >/dev/null
dir='{dir}'
touch "$dir/entered-$$"
if [ "$(ls "$dir" | grep -c '^entered-')" -eq 1 ]; then
    n=0
    while [ "$(ls "$dir" | grep -c '^entered-')" -lt 2 ] && [ $n -lt 600 ]; do
        sleep 0.05
        n=$((n + 1))
    done
else
    sleep 1
fi
exit 0
"#,
        dir = entered.display()
    );
    let hook = authority.join("hooks/pre-receive");
    std::fs::write(&hook, script).unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn entered(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .unwrap()
        .filter(|entry| {
            entry
                .as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with("entered-")
        })
        .count()
}

/// Both clones push after the same advertisement: the first accepts DEC-0001, the second
/// rejects it and creates DEC-0002 alongside. Neither client can refuse, since each
/// moves forward from what it was told; the authority refuses the second push as a
/// whole, DEC-0002 and its counter included.
#[test]
fn the_authority_refuses_a_push_over_a_head_it_moved_since_advertising_it() {
    let pair = Pair::new();
    let a = Store::open(&pair.clone).unwrap();
    let id = a.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
    let created = a
        .append::<Decision>(id, None, &Record::Created(decision(1)), HUMAN_ACTOR)
        .unwrap();
    a.push("origin").unwrap();
    let other = pair.second_clone();
    let b = Store::open(&other).unwrap();
    b.fetch("origin").unwrap();

    let accepted = a
        .append::<Decision>(
            id,
            Some(created),
            &Record::Event(DecisionEvent::Accepted { decision: id }),
            HUMAN_ACTOR,
        )
        .unwrap();
    let rejected = b
        .append::<Decision>(
            id,
            Some(created),
            &Record::Event(DecisionEvent::Rejected { decision: id }),
            HUMAN_ACTOR,
        )
        .unwrap();
    let second = b.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
    b.append::<Decision>(second, None, &Record::Created(decision(2)), HUMAN_ACTOR)
        .unwrap();
    let before = refs_of(&pair.authority);

    let entered_dir = tempfile::tempdir().unwrap();
    hold_pushes(&pair.authority, entered_dir.path());
    let first = {
        let path = pair.clone.clone();
        thread::spawn(move || Store::open(&path).unwrap().push("origin"))
    };
    let deadline = Instant::now() + Duration::from_secs(20);
    while entered(entered_dir.path()) < 1 {
        assert!(
            Instant::now() < deadline,
            "the first push never reached the hook"
        );
        thread::sleep(Duration::from_millis(10));
    }
    let refused = b.push("origin");
    let first = first.join().unwrap();

    // Both pushes reached the authority's hook: neither client refused its own push.
    assert_eq!(entered(entered_dir.path()), 2);
    first.unwrap();
    let err = refused.unwrap_err();
    assert!(matches!(&err, StoreError::Rejected { .. }), "{err}");
    assert!(!err.to_string().contains('\n'), "{err}");
    // The authority holds the first push and nothing of the second.
    let after = refs_of(&pair.authority);
    assert_ne!(after, before);
    assert_eq!(
        git(&pair.authority, &["rev-parse", &ref_of(id)]),
        accepted.to_string()
    );
    assert!(!after.iter().any(|(name, _)| *name == ref_of(second)));
    assert_eq!(
        git(
            &pair.authority,
            &[
                "rev-parse",
                &counter_ref(minifactory_model::EntityKind::Decision)
            ]
        ),
        git(
            &pair.clone,
            &[
                "rev-parse",
                &counter_ref(minifactory_model::EntityKind::Decision)
            ]
        )
    );
    assert_eq!(b.head(id).unwrap(), Some(rejected), "B keeps its own head");
}

/// A commit of DEC-0001 written by hand with `parents`, holding `record` and `state`.
fn decision_commit(
    path: &Path,
    parents: &[&str],
    record: &RecordOf<Decision>,
    state: &Decision,
) -> String {
    let event = git_with_input(
        path,
        &["hash-object", "-w", "--stdin"],
        serde_json::to_string(record).unwrap().as_bytes(),
    );
    let snapshot = git_with_input(
        path,
        &["hash-object", "-w", "--stdin"],
        serde_json::to_string(state).unwrap().as_bytes(),
    );
    let tree = git_with_input(
        path,
        &["mktree"],
        format!("100644 blob {event}\tevent.json\n100644 blob {snapshot}\tstate.json\n").as_bytes(),
    );
    let mut args = vec!["commit-tree", tree.as_str(), "-m", "written by hand"];
    for parent in parents {
        args.extend(["-p", parent]);
    }
    git(path, &args)
}

fn with_status(status: DecisionStatus) -> Decision {
    let mut snapshot = decision(1);
    snapshot.status = status;
    snapshot
}

/// A root commit of DEC-0001 that shares no history with any other.
fn unrelated(path: &Path, title: &str) -> String {
    let mut definition = decision(1);
    definition.title = title.to_owned();
    decision_commit(path, &[], &Record::Created(definition.clone()), &definition)
}

#[test]
fn append_refuses_to_extend_a_merge_head() {
    let repo = Repo::new();
    let store = repo.store();
    let id = store.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
    let created = store
        .append::<Decision>(id, None, &Record::Created(decision(1)), HUMAN_ACTOR)
        .unwrap();
    let other = unrelated(&repo.path, "another root");
    let merge = decision_commit(
        &repo.path,
        &[&created.to_string(), &other],
        &Record::Event(DecisionEvent::Accepted { decision: id }),
        &with_status(DecisionStatus::Accepted),
    );
    repo.git(&["update-ref", &ref_of(id), &merge]);
    let refs = repo.minifactory_refs();
    let objects = repo.git(&["count-objects", "-v"]);

    let head = store.head(id).unwrap();
    let err = store
        .append::<Decision>(
            id,
            head,
            &Record::Event(DecisionEvent::Superseded {
                decision: id,
                by: minifactory_model::DecisionId::new(9),
            }),
            HUMAN_ACTOR,
        )
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::Corrupt { reference, reason } if *reference == ref_of(id) && reason.contains("merge")),
        "{err}"
    );
    assert_eq!(repo.minifactory_refs(), refs);
    assert_eq!(repo.git(&["count-objects", "-v"]), objects);
}

#[test]
fn write_group_refuses_to_extend_a_merge_head() {
    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    let read = declare(
        &store,
        vec![
            Declaration::Validate,
            Declaration::Milestone(MilestoneEvent::Started { milestone: mil(1) }),
        ],
    );
    // MIL-0001's head made a merge of itself and a root of its own, holding the same
    // snapshot, so the board reads the same.
    let head = read.head(EntityId::Milestone(mil(1))).unwrap().to_string();
    let snapshot = read.board().milestone(mil(1)).unwrap();
    let root = write_commit_at(
        &repo.path,
        "refs/scratch/root",
        None,
        &serde_json::to_string(
            &Record::<minifactory_model::Milestone, MilestoneEvent>::Created(milestone(1)),
        )
        .unwrap(),
        &serde_json::to_string(&MilestoneSnapshot::new(milestone(1))).unwrap(),
        "another root",
    );
    let merge = write_commit_at(
        &repo.path,
        "refs/scratch/merge",
        Some(&head),
        &serde_json::to_string(
            &Record::<minifactory_model::Milestone, MilestoneEvent>::Event(
                MilestoneEvent::Started { milestone: mil(1) },
            ),
        )
        .unwrap(),
        &serde_json::to_string(snapshot).unwrap(),
        "merge",
    );
    // write_commit_at takes one parent: add the second with a rewrite of the same tree.
    let tree = repo.git(&["rev-parse", &format!("{merge}^{{tree}}")]);
    let merge = repo.git(&[
        "commit-tree",
        &tree,
        "-p",
        &head,
        "-p",
        &root,
        "-m",
        "merge",
    ]);
    repo.git(&["update-ref", &ref_of(mil(1)), &merge]);
    let read = store.read_board(mis(1)).unwrap();
    let refs = repo.minifactory_refs();

    let group = read
        .board()
        .decide(&Declaration::Milestone(MilestoneEvent::TestsWritten {
            milestone: mil(1),
            tests: hash("aa"),
        }))
        .unwrap();
    let err = store.write_group(&read, &group, HUMAN_ACTOR).unwrap_err();
    assert!(
        matches!(&err, StoreError::Corrupt { reference, reason } if *reference == ref_of(mil(1)) && reason.contains("merge")),
        "{err}"
    );
    assert_eq!(repo.minifactory_refs(), refs);
}

/// One decision in the authority and the clone; `pair.clone` holds `created`.
fn shared_decision(pair: &Pair) -> (Store, String) {
    let store = Store::open(&pair.clone).unwrap();
    let id = store.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
    let created = store
        .append::<Decision>(id, None, &Record::Created(decision(1)), HUMAN_ACTOR)
        .unwrap();
    store.push("origin").unwrap();
    (store, created.to_string())
}

#[test]
fn fetch_follows_every_parent_of_a_merge() {
    let id = DecisionId::new(1);
    let accepted = Record::Event(DecisionEvent::Accepted { decision: id });
    let state = with_status(DecisionStatus::Accepted);

    // The authority's head is a merge that holds ours through its second parent only:
    // ours is behind, and moves forward.
    let pair = Pair::new();
    let (store, ours) = shared_decision(&pair);
    let root = unrelated(&pair.authority, "their root");
    let theirs = decision_commit(&pair.authority, &[&root, &ours], &accepted, &state);
    git(&pair.authority, &["update-ref", &ref_of(id), &theirs]);
    let fetched = store.fetch("origin").unwrap();
    assert_eq!(fetched.forwarded, [ref_of(id)]);
    assert_eq!(fetched.diverged, Vec::<String>::new());
    assert_eq!(git(&pair.clone, &["rev-parse", &ref_of(id)]), theirs);

    // Our head is a merge that holds theirs through its second parent only: ours is
    // ahead, and stays for the push.
    let pair = Pair::new();
    let (store, theirs) = shared_decision(&pair);
    let root = unrelated(&pair.clone, "our root");
    let ours = decision_commit(&pair.clone, &[&root, &theirs], &accepted, &state);
    git(&pair.clone, &["update-ref", &ref_of(id), &ours]);
    let fetched = store.fetch("origin").unwrap();
    assert_eq!(fetched.forwarded, Vec::<String>::new());
    assert_eq!(fetched.diverged, Vec::<String>::new());
    assert_eq!(git(&pair.clone, &["rev-parse", &ref_of(id)]), ours);

    // A merge that holds neither: diverged, and left as it is.
    let pair = Pair::new();
    let (store, ours) = shared_decision(&pair);
    let left = unrelated(&pair.authority, "left");
    let right = unrelated(&pair.authority, "right");
    let theirs = decision_commit(&pair.authority, &[&left, &right], &accepted, &state);
    git(&pair.authority, &["update-ref", &ref_of(id), &theirs]);
    let fetched = store.fetch("origin").unwrap();
    assert_eq!(fetched.forwarded, Vec::<String>::new());
    assert_eq!(fetched.diverged, [ref_of(id)]);
    assert_eq!(git(&pair.clone, &["rev-parse", &ref_of(id)]), ours);
}
