//! Milestone 3: appending with compare-and-swap.

use std::sync::{Arc, Barrier};
use std::thread;

use std::num::NonZeroU32;

use minifactory_model::{
    Decision, DecisionEvent, DecisionId, DecisionStatus, Declaration, Drive, DriveId, EntityId,
    FixEvent, FixId, FixSnapshot, Milestone, MilestoneEvent, MilestoneSnapshot, MissionEvent,
    MissionSnapshot, Refusal, Step, Verdict,
};
use minifactory_store::layout::ref_of;
use minifactory_store::{BoardRead, Head, Record, RecordOf, Store, StoreError, Stored};

use crate::common::*;

/// Writes `records` through `append`, one after the other, and returns the last head.
/// The entity's identifier is allocated first, as the store requires of a creation.
fn append_all<S: Stored>(store: &Store, id: S::Id, records: &[RecordOf<S>]) -> Head {
    allocated_up_to(store, id);
    let mut head = None;
    for record in records {
        head = Some(store.append::<S>(id, head, record, HUMAN_ACTOR).unwrap());
    }
    head.unwrap()
}

/// MIS-0001 running, with MIL-0002 first in its plan and done, and MIL-0001 second and
/// only created. Starting MIL-0001 is then a group of one change, on its ref alone,
/// which makes the store's compare-and-swap on one entity the thing under test.
fn running_before_mil1(store: &Store) -> BoardRead {
    let at_position = |n: u32, position: u32| {
        Milestone::new(
            mil(n),
            mis(1),
            NonZeroU32::new(position).unwrap(),
            format!("milestone {n}"),
        )
    };
    allocated_up_to(store, mis(1));
    allocated_up_to(store, mil(2));
    store
        .append::<MissionSnapshot>(
            mis(1),
            None,
            &Record::Created(mission(&[2, 1])),
            HUMAN_ACTOR,
        )
        .unwrap();
    store
        .append::<MilestoneSnapshot>(
            mil(2),
            None,
            &Record::Created(at_position(2, 1)),
            HUMAN_ACTOR,
        )
        .unwrap();
    store
        .append::<MilestoneSnapshot>(
            mil(1),
            None,
            &Record::Created(at_position(1, 2)),
            HUMAN_ACTOR,
        )
        .unwrap();
    let mut declarations = vec![Declaration::Validate];
    declarations.extend(steps(2));
    declare(store, declarations)
}

fn start_mil1() -> Declaration {
    Declaration::Milestone(MilestoneEvent::Started { milestone: mil(1) })
}

/// The snapshot the model folds from `records`.
fn folded<S: Stored>(records: &[RecordOf<S>]) -> S {
    let mut records = records.iter();
    let Some(Record::Created(definition)) = records.next() else {
        panic!("a history starts with its creation")
    };
    records.fold(
        S::create(definition.clone()),
        |snapshot, record| match record {
            Record::Event(event) => snapshot.apply(event).unwrap(),
            Record::Created(_) => panic!("created twice"),
        },
    )
}

#[test]
fn an_entity_is_created_then_appended_to() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, mil(1));
    allocated_up_to(&store, mis(1));
    let created = store
        .append::<MilestoneSnapshot>(mil(1), None, &Record::Created(milestone(1)), HUMAN_ACTOR)
        .unwrap();
    assert_eq!(
        repo.ref_target("refs/minifactory/milestones/MIL-0001"),
        Some(created.to_string())
    );
    let entry = store.read::<MilestoneSnapshot>(mil(1)).unwrap().unwrap();
    assert_eq!(entry.head, created);
    assert_eq!(entry.snapshot, MilestoneSnapshot::new(milestone(1)));

    // A milestone moves through its mission's board, as a group.
    store
        .append::<MissionSnapshot>(mis(1), None, &Record::Created(mission(&[1])), HUMAN_ACTOR)
        .unwrap();
    let read = declare(&store, vec![Declaration::Validate]);
    let group = read.board().decide(&start_mil1()).unwrap();
    let started = store
        .write_group(&read, &group, HUMAN_ACTOR)
        .unwrap()
        .head(EntityId::Milestone(mil(1)))
        .unwrap();
    assert_ne!(started, created);
    // The new commit's parent is the head the caller read.
    assert_eq!(
        repo.git(&["rev-parse", &format!("{started}^")]),
        created.to_string()
    );
    assert_eq!(
        store.history::<MilestoneSnapshot>(mil(1)).unwrap(),
        [
            Record::Created(milestone(1)),
            Record::Event(MilestoneEvent::Started { milestone: mil(1) })
        ]
    );
    // The commit holds the two files and nothing else, and the working tree is untouched.
    assert_eq!(
        repo.git(&["ls-tree", "--name-only", &started.to_string()]),
        "event.json\nstate.json"
    );
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

#[test]
fn the_latest_state_equals_the_replay_for_every_entity_type_written_by_append() {
    let repo = Repo::new();
    let store = repo.store();
    fn check<S>(store: &Store, id: S::Id, records: &[RecordOf<S>])
    where
        S: Stored + PartialEq + std::fmt::Debug,
        RecordOf<S>: PartialEq + std::fmt::Debug,
    {
        let head = append_all::<S>(store, id, records);
        check_written::<S>(store, id, head, records);
    }
    fn check_written<S>(store: &Store, id: S::Id, head: Head, records: &[RecordOf<S>])
    where
        S: Stored + PartialEq + std::fmt::Debug,
        RecordOf<S>: PartialEq + std::fmt::Debug,
    {
        let entry = store.read::<S>(id).unwrap().unwrap();
        assert_eq!(entry.head, head);
        assert_eq!(entry.snapshot, folded::<S>(records), "{}", ref_of(id));
        assert_eq!(store.replay::<S>(id).unwrap().unwrap(), entry.snapshot);
        assert_eq!(store.history::<S>(id).unwrap(), records);
    }
    // Missions, milestones and fix items move only by groups, so their histories are
    // written through the board: the declarations below write exactly the records of
    // `mission_history`, `milestone_history` and `fix_history`.
    mission_in(&store);
    allocated_up_to(&store, fix(1));
    let mut declarations = vec![Declaration::Validate];
    declarations.extend(steps(1));
    declarations.extend(steps(2));
    declarations.push(not_valid(vec![fix_item(1, 1)]));
    let read = declare(&store, declarations);
    let head = |id| read.head(id).unwrap();
    check_written::<MissionSnapshot>(
        &store,
        mis(1),
        head(EntityId::Mission(mis(1))),
        &mission_history(),
    );
    for n in [1, 2] {
        check_written::<MilestoneSnapshot>(
            &store,
            mil(n),
            head(EntityId::Milestone(mil(n))),
            &milestone_history(n),
        );
    }
    let read = declare(
        &store,
        vec![
            Declaration::Fix(FixEvent::Started { item: fix(1) }),
            Declaration::Fix(FixEvent::Done {
                item: fix(1),
                at: at(20),
            }),
        ],
    );
    check_written::<FixSnapshot>(
        &store,
        fix(1),
        read.head(EntityId::Fix(fix(1))).unwrap(),
        &fix_history(1),
    );
    check::<Decision>(&store, DecisionId::new(1), &decision_history(1));
    check::<Drive>(&store, DriveId::new(1), &drive_history(1));
}

#[test]
fn an_event_the_model_refuses_is_not_written() {
    let repo = Repo::new();
    let store = repo.store();
    // MIL-0001 created and started, through its board.
    mission_in(&store);
    let read = declare(&store, vec![Declaration::Validate, start_mil1()]);
    let head = read.head(EntityId::Milestone(mil(1))).unwrap();
    let refs = repo.minifactory_refs();
    let objects = repo.git(&["count-objects", "-v"]);
    // "Done" right after "started" skips two steps.
    let err = store
        .append::<MilestoneSnapshot>(
            mil(1),
            Some(head),
            &Record::Event(MilestoneEvent::Done {
                milestone: mil(1),
                at: at(10),
            }),
            HUMAN_ACTOR,
        )
        .unwrap_err();
    assert!(
        matches!(
            &err,
            StoreError::Refused(Refusal::OutOfOrder {
                got: Step::MilestoneDone,
                expected: Step::TestsWritten,
                ..
            })
        ),
        "{err}"
    );
    assert_eq!(repo.minifactory_refs(), refs);
    // Not even an unreferenced object is left behind.
    assert_eq!(repo.git(&["count-objects", "-v"]), objects);

    // The same for a creation the model cannot validate: a fix item of round 0.
    let err = store
        .append::<FixSnapshot>(fix(1), None, &Record::Created(fix_item(1, 0)), HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(&err, StoreError::Invalid { .. }), "{err}");
    assert_eq!(repo.ref_target(&ref_of(fix(1))), None);
    assert_eq!(repo.git(&["count-objects", "-v"]), objects);

    // And for a decision that cannot be superseded before it is accepted.
    allocated_up_to(&store, DecisionId::new(1));
    let err = store
        .append::<Decision>(
            DecisionId::new(1),
            None,
            &Record::Created(decision(1)),
            HUMAN_ACTOR,
        )
        .and_then(|head| {
            store.append::<Decision>(
                DecisionId::new(1),
                Some(head),
                &Record::Event(DecisionEvent::Superseded {
                    decision: DecisionId::new(1),
                    by: DecisionId::new(9),
                }),
                HUMAN_ACTOR,
            )
        })
        .unwrap_err();
    assert!(
        matches!(
            &err,
            StoreError::Refused(Refusal::DecisionOutOfOrder { .. })
        ),
        "{err}"
    );
}

#[test]
fn a_stale_head_is_a_conflict_carrying_the_new_head() {
    let repo = Repo::new();
    let store = repo.store();
    let read = running_before_mil1(&store);
    let created = read.head(EntityId::Milestone(mil(1))).unwrap();
    let group = read.board().decide(&start_mil1()).unwrap();
    let started = store
        .write_group(&read, &group, HUMAN_ACTOR)
        .unwrap()
        .head(EntityId::Milestone(mil(1)))
        .unwrap();
    // Writing after `created` again: the event would apply to that snapshot, but the
    // ref has moved.
    let err = store.write_group(&read, &group, HUMAN_ACTOR).unwrap_err();
    match err {
        StoreError::Conflict {
            reference,
            expected,
            actual,
        } => {
            assert_eq!(reference, ref_of(mil(1)));
            assert_eq!(expected, Some(created));
            assert_eq!(actual, Some(started));
        }
        other => panic!("expected a conflict, got {other}"),
    }
    assert_eq!(repo.ref_target(&ref_of(mil(1))), Some(started.to_string()));

    // Creating what exists is a conflict as well.
    let err = store
        .append::<MilestoneSnapshot>(mil(1), None, &Record::Created(milestone(1)), HUMAN_ACTOR)
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::Conflict { expected: None, actual: Some(actual), .. } if *actual == started),
        "{err}"
    );
}

#[test]
fn a_record_that_does_not_fit_the_head_is_refused() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, mil(1));
    // An event needs the head it applies to.
    let err = store
        .append::<MilestoneSnapshot>(
            mil(1),
            None,
            &Record::Event(MilestoneEvent::Started { milestone: mil(1) }),
            HUMAN_ACTOR,
        )
        .unwrap_err();
    assert!(matches!(&err, StoreError::WrongRecord { .. }), "{err}");
    // A creation names the entity of the ref.
    let err = store
        .append::<MilestoneSnapshot>(mil(1), None, &Record::Created(milestone(2)), HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(&err, StoreError::WrongRecord { .. }), "{err}");
    let head = store
        .append::<MilestoneSnapshot>(mil(1), None, &Record::Created(milestone(1)), HUMAN_ACTOR)
        .unwrap();
    // A creation does not follow a head.
    let err = store
        .append::<MilestoneSnapshot>(
            mil(1),
            Some(head),
            &Record::Created(milestone(1)),
            HUMAN_ACTOR,
        )
        .unwrap_err();
    assert!(matches!(&err, StoreError::WrongRecord { .. }), "{err}");
    assert_eq!(repo.ref_target(&ref_of(mil(1))), Some(head.to_string()));
    assert_eq!(repo.ref_target(&ref_of(mil(2))), None);
}

const RACERS: usize = 8;

/// Runs `RACERS` threads that each open the repository and call `race` at the same
/// moment, and returns their results in thread order.
fn race<T: Send + 'static>(
    repo: &Repo,
    race: impl Fn(&Store, usize) -> T + Send + Sync + 'static,
) -> Vec<T> {
    let barrier = Arc::new(Barrier::new(RACERS));
    let race = Arc::new(race);
    let handles: Vec<_> = (0..RACERS)
        .map(|n| {
            let path = repo.path.clone();
            let barrier = Arc::clone(&barrier);
            let race = Arc::clone(&race);
            thread::spawn(move || {
                let store = Store::open(&path).unwrap();
                barrier.wait();
                race(&store, n)
            })
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

#[test]
fn of_racing_appends_to_one_entity_exactly_one_wins() {
    for _ in 0..10 {
        let repo = Repo::new();
        let store = repo.store();
        let read = running_before_mil1(&store);
        let created = read.head(EntityId::Milestone(mil(1))).unwrap();
        let group = read.board().decide(&start_mil1()).unwrap();
        let results = race(&repo, move |store, _| {
            store
                .write_group(&read, &group, HUMAN_ACTOR)
                .map(|after| after.head(EntityId::Milestone(mil(1))).unwrap())
        });
        let winners: Vec<Head> = results
            .iter()
            .filter_map(|r| r.as_ref().ok().copied())
            .collect();
        assert_eq!(winners.len(), 1, "{results:?}");
        let winner = winners[0];
        for result in &results {
            match result {
                Ok(head) => assert_eq!(*head, winner),
                Err(StoreError::Conflict {
                    reference,
                    expected,
                    actual,
                }) => {
                    assert_eq!(reference, &ref_of(mil(1)));
                    assert_eq!(*expected, Some(created));
                    assert_eq!(*actual, Some(winner));
                }
                Err(other) => panic!("expected a conflict, got {other}"),
            }
        }
        // The ref holds one valid history: the creation and one start.
        assert_eq!(repo.ref_target(&ref_of(mil(1))), Some(winner.to_string()));
        assert_eq!(store.history::<MilestoneSnapshot>(mil(1)).unwrap().len(), 2);
        assert_eq!(
            store.replay::<MilestoneSnapshot>(mil(1)).unwrap().unwrap(),
            store
                .read::<MilestoneSnapshot>(mil(1))
                .unwrap()
                .unwrap()
                .snapshot
        );
    }
}

#[test]
fn of_racing_creations_of_one_entity_exactly_one_wins() {
    for _ in 0..10 {
        let repo = Repo::new();
        allocated_up_to(&repo.store(), mil(1));
        // Titles differ, so each racer writes a different commit.
        let results = race(&repo, |store, n| {
            let mut definition = milestone(1);
            definition.title = format!("written by racer {n}");
            store.append::<MilestoneSnapshot>(
                mil(1),
                None,
                &Record::Created(definition),
                HUMAN_ACTOR,
            )
        });
        let winners: Vec<Head> = results
            .iter()
            .filter_map(|r| r.as_ref().ok().copied())
            .collect();
        assert_eq!(winners.len(), 1, "{results:?}");
        for result in &results {
            match result {
                Ok(_) => {}
                Err(StoreError::Conflict {
                    expected: None,
                    actual,
                    ..
                }) => assert_eq!(*actual, Some(winners[0])),
                Err(other) => panic!("expected a conflict, got {other}"),
            }
        }
        let store = repo.store();
        assert_eq!(store.history::<MilestoneSnapshot>(mil(1)).unwrap().len(), 1);
    }
}

/// The ref-writing calls of gix and git. Only the store's one transaction may use them
/// on `refs/minifactory/`, and this test covers that namespace only. DEC-0026 names the
/// two writers of `refs/heads/`: the branch creation in `worktree.rs`, which goes through
/// `git worktree add -b`, and the move of the base in `merge.rs`, the one place that may
/// use `update-ref`.
const REF_WRITES: [&str; 5] = [
    "edit_reference",
    "edit_references",
    ".transaction()",
    "update-ref",
    "set_target_id",
];

/// The arguments of the slice that follows `from`, split at the commas of its own level.
fn slice_arguments(from: &str) -> Option<Vec<String>> {
    let open = from.find('[')?;
    let (mut depth, mut in_string) = (0usize, false);
    let (mut arguments, mut current) = (Vec::new(), String::new());
    let mut chars = from[open + 1..].chars();
    while let Some(c) = chars.next() {
        if in_string {
            current.push(c);
            match c {
                '\\' => current.extend(chars.next()),
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => {
                in_string = true;
                current.push(c);
            }
            '(' | '[' | '{' => {
                depth += 1;
                current.push(c);
            }
            ')' | '}' => {
                depth = depth.checked_sub(1)?;
                current.push(c);
            }
            ']' if depth == 0 => {
                arguments.push(current.trim().to_owned());
                return Some(arguments);
            }
            ']' => {
                depth -= 1;
                current.push(c);
            }
            ',' if depth == 0 => arguments.push(std::mem::take(&mut current).trim().to_owned()),
            _ => current.push(c),
        }
    }
    None
}

/// Whether line `number` of the store's `src/merge.rs` is the move of the base: code,
/// not a comment, whose only ref-writing call is `update-ref`, and whose first argument
/// that is not a flag is a ref under `refs/heads/`: a literal of that prefix, or `&full`
/// when every `let full` of the file is built by `format!("refs/heads/`.
fn base_move(lines: &[&str], number: usize) -> bool {
    let line = lines[number];
    if line.trim_start().starts_with("//") {
        return false;
    }
    let only_update_ref = REF_WRITES
        .iter()
        .all(|call| !line.contains(call) || *call == "update-ref");
    if !only_update_ref {
        return false;
    }
    let call = lines[number..].join("\n");
    let Some(arguments) = slice_arguments(&call) else {
        return false;
    };
    let Some(first) = arguments.iter().find(|a| !a.starts_with("\"--")) else {
        return false;
    };
    if first.starts_with("\"refs/heads/") {
        return true;
    }
    if first != "&full" {
        return false;
    }
    let text = lines.join("\n");
    let mut bindings = text.split("let full").skip(1).peekable();
    bindings.peek().is_some()
        && bindings.all(|rest| {
            rest.split(';')
                .next()
                .is_some_and(|binding| binding.contains("format!(\"refs/heads/"))
        })
}

/// `base_move` on planted text: the line of the first `update-ref` of `text`.
fn planted(text: &str) -> bool {
    let lines: Vec<&str> = text.lines().collect();
    let number = lines
        .iter()
        .position(|line| line.contains("update-ref"))
        .expect("a planted update-ref");
    base_move(&lines, number)
}

const PLANTED_BASE: &str = r#"
let full = format!("refs/heads/{}", merge.base);
self.run_git(
    "update-ref",
    &["--no-deref", &full, &new, &old],
)?;
"#;

#[test]
fn the_guard_allows_the_base_move_as_written() {
    assert!(planted(PLANTED_BASE));
    let today = include_str!("../../src/merge.rs");
    let lines: Vec<&str> = today.lines().collect();
    let number = lines
        .iter()
        .position(|line| line.contains("\"update-ref\""))
        .expect("the base move");
    assert!(base_move(&lines, number));
}

#[test]
fn the_guard_refuses_a_comment_holding_update_ref() {
    assert!(!planted(
        "let full = format!(\"refs/heads/x\");\n// self.run_git(\"update-ref\", &[&full]);\n"
    ));
}

#[test]
fn the_guard_refuses_a_second_update_ref_on_another_ref_near_the_base_move() {
    // The planted call is first, so its eight-line window reaches the `&full` of the
    // base move that follows.
    let text = format!("self.run_git(\"update-ref\", &[&other, &new]);\n{PLANTED_BASE}");
    assert!(!planted(&text));
}

#[test]
fn the_guard_refuses_a_first_argument_outside_refs_heads() {
    assert!(!planted(
        "let full = format!(\"refs/heads/{}\", b);\nself.run_git(\n    \"update-ref\",\n    &[\"--no-deref\", \"refs/minifactory/x\", &full],\n)?;\n"
    ));
}

#[test]
fn the_guard_refuses_a_full_bound_outside_refs_heads() {
    assert!(!planted(
        "let full = format!(\"refs/minifactory/{}\", b);\nself.run_git(\n    \"update-ref\",\n    &[\"--no-deref\", &full, &new, &old],\n)?;\n"
    ));
}

#[test]
fn nothing_writes_a_ref_but_the_one_transaction() {
    // Every source of the library, listed at run time so a new module is not missed.
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources = Vec::new();
    let mut dirs = vec![src];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                sources.push(path);
            }
        }
    }
    assert!(sources.len() >= 2, "{sources:?}");
    let merge_rs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/merge.rs");
    let mut writes = Vec::new();
    for path in &sources {
        let text = std::fs::read_to_string(path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (number, line) in lines.iter().enumerate() {
            if *path == merge_rs && base_move(&lines, number) {
                continue;
            }
            if REF_WRITES.iter().any(|call| line.contains(call)) {
                writes.push(format!(
                    "{}:{}",
                    path.file_name().unwrap().to_string_lossy(),
                    number + 1
                ));
            }
        }
    }
    assert_eq!(writes.len(), 1, "{writes:?}");
    assert!(writes[0].starts_with("write.rs:"), "{writes:?}");
}

/// Racers writing the same creation in the same second would write byte-identical
/// commits if nothing set them apart, and a ref that must not exist would then accept
/// the second as already written.
#[test]
fn of_racing_identical_creations_exactly_one_wins() {
    for _ in 0..10 {
        let repo = Repo::new();
        allocated_up_to(&repo.store(), mil(1));
        let results = race(&repo, |store, _| {
            store.append::<MilestoneSnapshot>(
                mil(1),
                None,
                &Record::Created(milestone(1)),
                HUMAN_ACTOR,
            )
        });
        let winners: Vec<Head> = results
            .iter()
            .filter_map(|r| r.as_ref().ok().copied())
            .collect();
        assert_eq!(winners.len(), 1, "{results:?}");
        for result in &results {
            match result {
                Ok(_) => {}
                Err(StoreError::Conflict {
                    expected: None,
                    actual,
                    ..
                }) => assert_eq!(*actual, Some(winners[0])),
                Err(other) => panic!("expected a conflict, got {other}"),
            }
        }
    }
}

/// Appends to a decision race too: `append` keeps the compare-and-swap of one entity.
#[test]
fn of_racing_appends_to_one_decision_exactly_one_wins() {
    for _ in 0..10 {
        let repo = Repo::new();
        let store = repo.store();
        let id = DecisionId::new(1);
        let created = append_all::<Decision>(&store, id, &decision_history(1)[..1]);
        let results = race(&repo, move |store, _| {
            store.append::<Decision>(
                id,
                Some(created),
                &Record::Event(DecisionEvent::Accepted { decision: id }),
                HUMAN_ACTOR,
            )
        });
        let winners: Vec<Head> = results
            .iter()
            .filter_map(|r| r.as_ref().ok().copied())
            .collect();
        assert_eq!(winners.len(), 1, "{results:?}");
        for result in &results {
            match result {
                Ok(_) => {}
                Err(StoreError::Conflict {
                    reference,
                    expected,
                    actual,
                }) => {
                    assert_eq!(reference, &ref_of(id));
                    assert_eq!(*expected, Some(created));
                    assert_eq!(*actual, Some(winners[0]));
                }
                Err(other) => panic!("expected a conflict, got {other}"),
            }
        }
        assert_eq!(store.history::<Decision>(id).unwrap().len(), 2);
    }
}

/// `append` refuses what only a group may write, on one line that names `write_group`.
fn assert_needs_group(written: Result<Head, StoreError>, reference: &str) {
    let err = written.unwrap_err();
    match &err {
        StoreError::NeedsGroup { reference: refused } => assert_eq!(refused, reference),
        other => panic!("expected the group path, got {other}"),
    }
    assert!(err.to_string().contains("write_group"), "{err}");
    assert!(!err.to_string().contains('\n'), "{err}");
}

#[test]
fn the_last_milestone_done_alone_is_refused_by_append() {
    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    let read = declare(&store, before_the_last_done());
    let refs = repo.minifactory_refs();
    let objects = repo.git(&["count-objects", "-v"]);
    let written = store.append::<MilestoneSnapshot>(
        mil(2),
        read.head(EntityId::Milestone(mil(2))),
        &Record::Event(MilestoneEvent::Done {
            milestone: mil(2),
            at: at(30),
        }),
        HUMAN_ACTOR,
    );
    assert_needs_group(written, &ref_of(mil(2)));
    assert_eq!(repo.minifactory_refs(), refs);
    assert_eq!(repo.git(&["count-objects", "-v"]), objects);
    assert_eq!(store.read_board(mis(1)).unwrap(), read);
}

#[test]
fn a_fix_item_outside_its_verdicts_group_is_refused_by_append() {
    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    allocated_up_to(&store, fix(1));
    let mut declarations = before_the_last_done();
    declarations.push(last_done());
    declarations.push(not_valid(vec![fix_item(1, 1)]));
    let read = declare(&store, declarations);
    let refs = repo.minifactory_refs();
    let objects = repo.git(&["count-objects", "-v"]);

    // A new item of the open round, after its verdict was written.
    let written =
        store.append::<FixSnapshot>(fix(2), None, &Record::Created(fix_item(2, 1)), HUMAN_ACTOR);
    assert_needs_group(written, &ref_of(fix(2)));
    // An event of an item of the round.
    let written = store.append::<FixSnapshot>(
        fix(1),
        read.head(EntityId::Fix(fix(1))),
        &Record::Event(FixEvent::Started { item: fix(1) }),
        HUMAN_ACTOR,
    );
    assert_needs_group(written, &ref_of(fix(1)));

    assert_eq!(repo.minifactory_refs(), refs);
    assert_eq!(repo.git(&["count-objects", "-v"]), objects);
    assert_eq!(store.list::<FixId>().unwrap(), [fix(1)]);
    assert_eq!(store.read_board(mis(1)).unwrap(), read);
}

#[test]
fn a_review_request_then_a_verdict_with_milestones_planned_is_refused_by_append() {
    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    // MIL-0001 started, MIL-0002 planned.
    let read = declare(&store, vec![Declaration::Validate, start_mil1()]);
    let mission_head = read.head(EntityId::Mission(mis(1)));
    let refs = repo.minifactory_refs();
    let objects = repo.git(&["count-objects", "-v"]);
    let written = store.append::<MissionSnapshot>(
        mis(1),
        mission_head,
        &Record::Event(MissionEvent::ReviewRequested { mission: mis(1) }),
        HUMAN_ACTOR,
    );
    assert_needs_group(written, &ref_of(mis(1)));
    assert_eq!(repo.minifactory_refs(), refs);
    assert_eq!(repo.git(&["count-objects", "-v"]), objects);
    assert_eq!(store.read_board(mis(1)).unwrap(), read);

    // Even on a review request another writer wrote, the verdict is refused.
    repo.write_foreign::<MissionSnapshot>(
        mis(1),
        &mission_head.unwrap().to_string(),
        read.board().mission(),
        &MissionEvent::ReviewRequested { mission: mis(1) },
    );
    let requested = store.head(mis(1)).unwrap();
    let refs = repo.minifactory_refs();
    let objects = repo.git(&["count-objects", "-v"]);
    let written = store.append::<MissionSnapshot>(
        mis(1),
        requested,
        &Record::Event(MissionEvent::Verdict {
            mission: mis(1),
            verdict: Verdict::Valid,
            fixes: Vec::new(),
            findings: Vec::new(),
        }),
        HUMAN_ACTOR,
    );
    assert_needs_group(written, &ref_of(mis(1)));
    assert_eq!(repo.minifactory_refs(), refs);
    assert_eq!(repo.git(&["count-objects", "-v"]), objects);
    assert_eq!(store.head(mis(1)).unwrap(), requested);
}

#[test]
fn creations_and_decision_events_still_go_through_append() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, mis(1));
    allocated_up_to(&store, mil(1));
    allocated_up_to(&store, DriveId::new(1));
    allocated_up_to(&store, DecisionId::new(1));
    store
        .append::<MissionSnapshot>(mis(1), None, &Record::Created(mission(&[1])), HUMAN_ACTOR)
        .unwrap();
    store
        .append::<MilestoneSnapshot>(mil(1), None, &Record::Created(milestone(1)), HUMAN_ACTOR)
        .unwrap();
    store
        .append::<Drive>(
            DriveId::new(1),
            None,
            &Record::Created(drive(1)),
            HUMAN_ACTOR,
        )
        .unwrap();
    let id = DecisionId::new(1);
    let created = store
        .append::<Decision>(id, None, &Record::Created(decision(1)), HUMAN_ACTOR)
        .unwrap();
    let accepted = store
        .append::<Decision>(
            id,
            Some(created),
            &Record::Event(DecisionEvent::Accepted { decision: id }),
            HUMAN_ACTOR,
        )
        .unwrap();
    store
        .append::<Decision>(
            id,
            Some(accepted),
            &Record::Event(DecisionEvent::Superseded {
                decision: id,
                by: DecisionId::new(9),
            }),
            HUMAN_ACTOR,
        )
        .unwrap();

    assert_eq!(
        store
            .read::<MissionSnapshot>(mis(1))
            .unwrap()
            .unwrap()
            .snapshot,
        MissionSnapshot::new(mission(&[1]))
    );
    assert_eq!(
        store
            .read::<MilestoneSnapshot>(mil(1))
            .unwrap()
            .unwrap()
            .snapshot,
        MilestoneSnapshot::new(milestone(1))
    );
    assert_eq!(
        store
            .read::<Drive>(DriveId::new(1))
            .unwrap()
            .unwrap()
            .snapshot,
        drive(1)
    );
    assert_eq!(
        store.read::<Decision>(id).unwrap().unwrap().snapshot.status,
        DecisionStatus::Superseded
    );
    assert_eq!(store.history::<Decision>(id).unwrap().len(), 3);
    // And the board they make is read back.
    assert!(store.read_board(mis(1)).is_ok());
}
