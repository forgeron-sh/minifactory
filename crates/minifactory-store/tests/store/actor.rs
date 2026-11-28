//! The actor of a commit the store writes (DEC-0032): read back from the last paragraph
//! only, and written by every path from its caller.

use minifactory_model::{
    Decision, DecisionEvent, DecisionId, Drive, DriveId, EntityKind, HumanForm, MilestoneEvent,
    MilestoneId, MissionId, MissionSnapshot, Role, Snapshot,
};
use minifactory_store::layout::{counter_ref, ref_of};
use minifactory_store::{Logged, Record, RecordOf, Stored};

use crate::clean::saved_mission_drive;
use crate::common::*;
use crate::drives::{Folder, fill, free_drive};

/// Writes a creation then an event of MIS-0001 with `message` as the commit message of
/// each, and reads them back with `log`.
fn read_back(message: &str) -> Vec<Logged<RecordOf<MissionSnapshot>>> {
    let repo = Repo::new();
    let reference = ref_of(mis(1));
    let records = mission_history();
    let mut parent: Option<String> = None;
    let mut snapshot: Option<MissionSnapshot> = None;
    for record in records.iter().take(2) {
        let next = match (record, &snapshot) {
            (Record::Created(definition), None) => MissionSnapshot::create(definition.clone()),
            (Record::Event(event), Some(current)) => current.apply(event).unwrap(),
            _ => unreachable!(),
        };
        let commit = write_commit_at(
            &repo.path,
            &reference,
            parent.as_deref(),
            &serde_json::to_string(record).unwrap(),
            &serde_json::to_string(&next).unwrap(),
            message,
        );
        parent = Some(commit);
        snapshot = Some(next);
    }
    let logged = repo.store().log::<MissionSnapshot>(mis(1)).unwrap();
    assert_eq!(logged.len(), 2);
    logged
}

#[test]
fn a_commit_that_names_no_role_in_its_last_paragraph_has_no_actor() {
    for message in [
        "MIS-0001: created",
        "MIS-0001: created\n\nWritten-by: robot\nNonce: 1",
        "MIS-0001: created\n\nWritten-by: Coder\nNonce: 1",
        "MIS-0001: created\n\nWritten-by: coder\n\nNonce: 1",
        "MIS-0001: created\n\nSaved-by: coder\nNonce: 1",
    ] {
        let logged = read_back(message);
        for entry in &logged {
            assert_eq!(entry.actor, None, "{message:?}");
        }
    }
}

#[test]
fn a_commit_that_names_a_role_in_its_last_paragraph_has_that_actor() {
    let logged = read_back("MIS-0001: created\n\nWritten-by: coder\nNonce: 1");
    assert!(logged.iter().all(|entry| entry.actor == Some(Role::Coder)));
    let logged = read_back("MIS-0001: created\n\nWritten-by: human\nNonce: 1");
    assert!(
        logged
            .iter()
            .all(|entry| entry.actor == Some(Role::Human(HumanForm::Terminal)))
    );
}

#[test]
fn reading_the_actor_changes_nothing_else_of_a_record() {
    let plain = read_back("MIS-0001: created");
    let named = read_back("MIS-0001: created\n\nWritten-by: coder\nNonce: 1");
    let records: Vec<_> = plain.iter().map(|entry| &entry.record).collect();
    let named_records: Vec<_> = named.iter().map(|entry| &entry.record).collect();
    assert_eq!(records, named_records);
    assert_eq!(plain.len(), named.len());
}

// Every path of the store that writes a commit under refs/minifactory/ writes the actor
// its caller gave (DEC-0032).

/// The last paragraph of a commit's message, line by line.
fn last_paragraph(repo: &Repo, commit: &str) -> Vec<String> {
    let raw = repo.git(&["cat-file", "commit", commit]);
    let message = raw.split_once("\n\n").unwrap().1;
    message
        .trim_end()
        .rsplit("\n\n")
        .next()
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn is_nonce(line: &str) -> bool {
    line.strip_prefix("Nonce: ")
        .is_some_and(|hex| hex.len() == 16 && hex.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Asserts the last paragraph of `commit` is exactly the actor line of `role`, then the
/// nonce line.
fn signed_by(repo: &Repo, commit: &str, role: Role) {
    let lines = last_paragraph(repo, commit);
    assert_eq!(lines.len(), 2, "{commit}: {lines:?}");
    assert_eq!(lines[0], format!("Written-by: {role}"), "{commit}");
    assert!(is_nonce(&lines[1]), "{commit}: {lines:?}");
}

/// Every commit of `reference`, oldest first.
fn commits(repo: &Repo, reference: &str) -> Vec<String> {
    repo.git(&["rev-list", "--reverse", reference])
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Every commit of `reference` is signed by the roles given, oldest first.
fn history_signed_by(repo: &Repo, reference: &str, roles: &[Role]) {
    let found = commits(repo, reference);
    assert_eq!(found.len(), roles.len(), "{reference}");
    for (commit, role) in found.iter().zip(roles) {
        signed_by(repo, commit, *role);
    }
}

/// The tip of every ref that moved between the two listings.
fn moved(before: &[(String, String)], after: &[(String, String)]) -> Vec<(String, String)> {
    after
        .iter()
        .filter(|entry| !before.contains(entry))
        .cloned()
        .collect()
}

fn mission_with_drive() -> (minifactory_model::Mission, Drive) {
    let mut mission = mission(&[]);
    mission.drive = Some(DriveId::new(1));
    (mission, Drive::for_mission(DriveId::new(1), mis(1)))
}

#[test]
fn an_allocation_writes_the_actor_of_its_caller() {
    let repo = Repo::new();
    let store = repo.store();
    store.allocate::<MissionId>(Role::Author).unwrap();
    store.allocate::<MissionId>(Role::Coder).unwrap();
    history_signed_by(
        &repo,
        &counter_ref(EntityKind::Mission),
        &[Role::Author, Role::Coder],
    );
}

#[test]
fn an_append_writes_the_actor_of_its_caller_for_a_creation_and_for_an_event() {
    let repo = Repo::new();
    let store = repo.store();
    let id = store.allocate::<DecisionId>(Role::Author).unwrap();
    let created = store
        .append::<Decision>(id, None, &Record::Created(decision(1)), Role::Coder)
        .unwrap();
    let accepted = store
        .append::<Decision>(
            id,
            Some(created),
            &Record::Event(DecisionEvent::Accepted { decision: id }),
            Role::Reviewer,
        )
        .unwrap();
    history_signed_by(&repo, &ref_of(id), &[Role::Coder, Role::Reviewer]);
    signed_by(&repo, &accepted.to_string(), Role::Reviewer);
    let actors: Vec<Option<Role>> = store
        .log::<Decision>(id)
        .unwrap()
        .iter()
        .map(|logged| logged.actor)
        .collect();
    assert_eq!(actors, [Some(Role::Coder), Some(Role::Reviewer)]);
}

#[test]
fn a_group_writes_the_actor_of_its_caller_on_every_commit_it_writes() {
    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    // A round opened: the verdict and two fix item creations.
    let mut declarations = before_the_last_done();
    declarations.push(last_done());
    let read = declare(&store, declarations);
    let items: Vec<_> = (0..2)
        .map(|_| {
            let id = store
                .allocate::<minifactory_model::FixId>(Role::Reviewer)
                .unwrap();
            fix_item(minifactory_model::NumberedId::to_number(id), 1)
        })
        .collect();
    let before = repo.minifactory_refs();
    let group = read.board().decide(&not_valid(items)).unwrap();
    store.write_group(&read, &group, Role::Reviewer).unwrap();
    let written = moved(&before, &repo.minifactory_refs());
    assert_eq!(written.len(), 3, "{written:?}");
    for (reference, commit) in &written {
        signed_by(&repo, commit, Role::Reviewer);
        assert!(reference.starts_with("refs/minifactory/"));
    }
    // A milestone step: the fixer's.
    let other = Repo::new();
    let store = other.store();
    mission_in(&store);
    let read = declare(&store, vec![minifactory_model::Declaration::Validate]);
    let before = other.minifactory_refs();
    let group = read
        .board()
        .decide(&minifactory_model::Declaration::Milestone(
            MilestoneEvent::Started { milestone: mil(1) },
        ))
        .unwrap();
    store.write_group(&read, &group, Role::Fixer).unwrap();
    let written = moved(&before, &other.minifactory_refs());
    assert!(!written.is_empty());
    for (_, commit) in &written {
        signed_by(&other, commit, Role::Fixer);
    }
    let last = store
        .log::<minifactory_model::MilestoneSnapshot>(MilestoneId::new(1))
        .unwrap()
        .pop()
        .unwrap();
    assert_eq!(last.actor, Some(Role::Fixer));
}

#[test]
fn a_mission_created_with_its_drive_writes_the_actor_of_its_caller_on_both() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, mis(1));
    allocated_up_to(&store, DriveId::new(1));
    let (mission, drive) = mission_with_drive();
    store
        .create_mission_with_drive(&mission, &drive, Role::Author)
        .unwrap();
    history_signed_by(&repo, &ref_of(mis(1)), &[Role::Author]);
    history_signed_by(&repo, &ref_of(DriveId::new(1)), &[Role::Author]);
    let log = store.log::<MissionSnapshot>(mis(1)).unwrap();
    assert_eq!(log[0].actor, Some(Role::Author));
}

#[test]
fn a_clean_writes_the_actor_of_its_caller_on_the_cleaned_event() {
    let repo = Repo::new();
    let (first, _, _folder) = saved_mission_drive(&repo, 1, minifactory_model::MissionState::Done);
    let store = repo.store();
    store
        .clean_drive(first, at(500), None, HUMAN_ACTOR)
        .unwrap();
    let last = commits(&repo, &ref_of(first)).pop().unwrap();
    signed_by(&repo, &last, HUMAN_ACTOR);
    assert_eq!(
        store.log::<Drive>(first).unwrap().pop().unwrap().actor,
        Some(HUMAN_ACTOR)
    );
    // Not a fixed value: another caller, another line.
    let (second, _, _other) = saved_mission_drive(&repo, 2, minifactory_model::MissionState::Done);
    store
        .clean_drive(second, at(500), None, Role::Reviewer)
        .unwrap();
    let last = commits(&repo, &ref_of(second)).pop().unwrap();
    signed_by(&repo, &last, Role::Reviewer);
}

#[test]
fn cleaning_several_drives_writes_the_actor_of_its_caller_on_each() {
    let repo = Repo::new();
    let (first, _, _a) = saved_mission_drive(&repo, 1, minifactory_model::MissionState::Done);
    let (second, _, _b) = saved_mission_drive(&repo, 2, minifactory_model::MissionState::Done);
    let store = repo.store();
    let outcomes = store
        .clean_drives(&[first, second], at(500), None, HUMAN_ACTOR)
        .unwrap();
    assert!(outcomes.iter().all(|(_, outcome)| outcome.is_ok()));
    for id in [first, second] {
        let last = commits(&repo, &ref_of(id)).pop().unwrap();
        signed_by(&repo, &last, HUMAN_ACTOR);
    }
}

#[test]
fn a_writer_writes_the_actor_of_its_caller_on_every_path() {
    let repo = Repo::new();
    let store = repo.store();
    // A role different from the one a `Store` call would carry in each case.
    let writer = store.writer().unwrap();
    writer.allocate::<MissionId>(Role::Fixer).unwrap();
    let decision_id = writer.allocate::<DecisionId>(Role::Fixer).unwrap();
    let created = writer
        .append::<Decision>(
            decision_id,
            None,
            &Record::Created(decision(1)),
            Role::Reviewer,
        )
        .unwrap();
    writer
        .append::<Decision>(
            decision_id,
            Some(created),
            &Record::Event(DecisionEvent::Accepted {
                decision: decision_id,
            }),
            Role::Coder,
        )
        .unwrap();
    writer.allocate::<DriveId>(Role::Author).unwrap();
    let drive_id = DriveId::new(1);
    // The mission is MIS-0001, already allocated above, and the drive DRV-0001.
    let (mission, drive) = mission_with_drive();
    writer
        .create_mission_with_drive(&mission, &drive, Role::Coder)
        .unwrap();
    // A group, as the reviewer: the mission's validation.
    let read = writer.store().read_board(mis(1)).unwrap();
    let group = read
        .board()
        .decide(&minifactory_model::Declaration::Validate)
        .unwrap();
    writer.write_group(&read, &group, Role::Reviewer).unwrap();
    drop(writer);
    history_signed_by(&repo, &counter_ref(EntityKind::Mission), &[Role::Fixer]);
    history_signed_by(&repo, &counter_ref(EntityKind::Decision), &[Role::Fixer]);
    history_signed_by(&repo, &ref_of(decision_id), &[Role::Reviewer, Role::Coder]);
    history_signed_by(&repo, &counter_ref(EntityKind::Drive), &[Role::Author]);
    history_signed_by(&repo, &ref_of(drive_id), &[Role::Coder]);
    history_signed_by(&repo, &ref_of(mis(1)), &[Role::Coder, Role::Reviewer]);
}

#[test]
fn a_save_keeps_its_saved_by_line_and_gains_no_written_by_line() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    fill(&folder.path, &[("a.md", b"1\n")]);
    let saved = store
        .save_drive(id, &folder.path, Role::Coder, None, "first")
        .unwrap();
    let commit = saved.head.to_string();
    let lines = last_paragraph(&repo, &commit);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[0], "Saved-by: coder");
    assert!(is_nonce(&lines[1]));
    let raw = repo.git(&["cat-file", "commit", &commit]);
    assert!(
        !raw.lines().any(|line| line.starts_with("Written-by:")),
        "{raw}"
    );
    let history = store.drive_history(id).unwrap();
    assert_eq!(history[0].role, Some(Role::Coder));
}
