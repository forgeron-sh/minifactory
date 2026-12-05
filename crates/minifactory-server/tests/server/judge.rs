//! Milestone 1: the server's judge accepts what the git store accepts and refuses what it
//! refuses, with the same message, for every kind the model stores.

use std::process::Command;

use minifactory_model::alert::Alert;
use minifactory_model::debt::Debt;
use minifactory_model::defect::Defect;
use minifactory_model::plain_note::Note;
use minifactory_model::risk::Risk;
use minifactory_model::trap::Trap;
use minifactory_model::{
    Board, Change, Decision, Declaration, Drive, DriveEvent, EntityId, FixEvent, FixId,
    FixSnapshot, Group, Initiative, MilestoneEvent, MilestoneSnapshot, MissionSnapshot, Question,
    Role, Session,
};
use minifactory_protocol::{Definition, Entity, Event};
use minifactory_server::judge;
use minifactory_store::{Record, RecordOf, Store, Stored};
use tempfile::TempDir;

use crate::common::*;

struct Repo {
    _dir: TempDir,
    store: Store,
}

fn repo() -> Repo {
    let dir = tempfile::tempdir().unwrap();
    let status = Command::new("git")
        .args(["init", "-q"])
        .arg(dir.path())
        .status()
        .unwrap();
    assert!(status.success());
    let store = Store::open(dir.path()).unwrap();
    Repo { _dir: dir, store }
}

/// The reason of a refusal without the entity it names first: the store names its ref,
/// the server its identifier.
fn reason(message: &str) -> String {
    match message.split_once(": ") {
        Some((head, rest)) if head.starts_with("refs/") || head.parse::<EntityId>().is_ok() => {
            rest.to_owned()
        }
        Some(_) | None => message.to_owned(),
    }
}

fn store_create<S: Stored>(
    store: &Store,
    definition: S::Definition,
    actor: Role,
) -> Result<S, String> {
    let id = S::definition_id(&definition);
    while store.allocate::<S::Id>(HUMAN).unwrap() < id {}
    store
        .append::<S>(id, None, &Record::Created(definition), actor)
        .map_err(|err| err.to_string())?;
    Ok(store.read::<S>(id).unwrap().unwrap().snapshot)
}

fn store_append<S: Stored>(
    store: &Store,
    id: S::Id,
    event: S::Event,
    actor: Role,
) -> Result<S, String> {
    let head = store.read::<S>(id).unwrap().map(|entry| entry.head);
    let record: RecordOf<S> = Record::Event(event);
    store
        .append::<S>(id, head, &record, actor)
        .map_err(|err| err.to_string())?;
    Ok(store.read::<S>(id).unwrap().unwrap().snapshot)
}

macro_rules! dispatch {
    ($($variant:ident: $snapshot:ty),+ $(,)?) => {
        fn store_creates(store: &Store, definition: &Definition, actor: Role) -> Result<Entity, String> {
            match definition {
                $(Definition::$variant(definition) => {
                    store_create::<$snapshot>(store, definition.clone(), actor).map(Entity::$variant)
                })+
            }
        }

        fn store_appends(store: &Store, id: EntityId, event: &Event, actor: Role) -> Result<Entity, String> {
            match (id, event) {
                $((EntityId::$variant(id), Event::$variant(event)) => {
                    store_append::<$snapshot>(store, id, event.clone(), actor).map(Entity::$variant)
                })+
                (id, event) => panic!("{id} cannot take {event:?}"),
            }
        }
    };
}

dispatch! {
    Mission: MissionSnapshot,
    Milestone: MilestoneSnapshot,
    Fix: FixSnapshot,
    Decision: Decision,
    Drive: Drive,
    Session: Session,
    Question: Question,
    Debt: Debt,
    Defect: Defect,
    Risk: Risk,
    Note: Note,
    Trap: Trap,
    Alert: Alert,
    Initiative: Initiative,
    Delivery: minifactory_model::Delivery,
    StrategicInitiative: minifactory_model::StrategicInitiative,
    Ticket: minifactory_model::Ticket,
}

/// Both outcomes agree: the same snapshot, or a refusal for the same reason.
fn agree(what: &str, store: &Result<Entity, String>, server: &Result<Entity, String>) {
    match (store, server) {
        (Ok(store), Ok(server)) => assert_eq!(store, server, "{what}"),
        (Err(store), Err(server)) => assert_eq!(reason(store), reason(server), "{what}"),
        (store, server) => panic!("{what}: the store gives {store:?}, the server {server:?}"),
    }
}

#[test]
fn every_kind_is_judged_as_the_store_judges_it() {
    for case in cases() {
        let repo = repo();
        let actor = HUMAN;
        let store = store_creates(&repo.store, &case.definition, actor);
        let server = judge::create(&case.definition, actor).map_err(|err| err.to_string());
        agree(&format!("{}: creation", case.name), &store, &server);
        let (mut accepted, mut refused) = (0, 0);
        match &server {
            Ok(_) => accepted += 1,
            Err(_) => refused += 1,
        }
        let mut current = server.ok();
        for (event, actor) in &case.events {
            let Some(entity) = current.clone() else {
                break;
            };
            let store = store_appends(&repo.store, entity.id(), event, *actor);
            let server = judge::append(&entity, event, *actor).map_err(|err| err.to_string());
            agree(&format!("{}: {event:?}", case.name), &store, &server);
            match server {
                Ok(after) => {
                    accepted += 1;
                    current = Some(after);
                }
                Err(_) => refused += 1,
            }
        }
        assert!(refused > 0, "{}: no record refused", case.name);
        // A fix item is created only by a group: its accepted records are below.
        if case.name != "fix item" {
            assert!(accepted > 0, "{}: no record accepted", case.name);
        }
    }
}

#[test]
fn a_drive_created_cleaned_and_a_cleaning_event_are_refused_as_the_store_refuses_them() {
    let repo = repo();
    let mut cleaned = drive(1);
    cleaned.cleaned = Some(t(5));
    let definition = Definition::Drive(cleaned);
    agree(
        "cleaned drive",
        &store_creates(&repo.store, &definition, HUMAN),
        &judge::create(&definition, HUMAN).map_err(|err| err.to_string()),
    );
    let created = judge::create(&Definition::Drive(drive(1)), HUMAN).unwrap();
    store_creates(&repo.store, &Definition::Drive(drive(1)), HUMAN).unwrap();
    let event = Event::Drive(DriveEvent::Cleaned { at: t(5) });
    agree(
        "cleaning",
        &store_appends(&repo.store, created.id(), &event, HUMAN),
        &judge::append(&created, &event, HUMAN).map_err(|err| err.to_string()),
    );
}

/// The judge's board after its group's records, rebuilt as the writer rebuilds it.
fn board_after(board: &Board, records: &[judge::GroupRecord]) -> Board {
    let mut mission = board.mission().clone();
    let mut milestones = board.milestones().to_vec();
    let mut fixes = board.fixes().to_vec();
    for written in records {
        match &written.entity {
            Entity::Mission(snapshot) => mission = snapshot.clone(),
            Entity::Milestone(snapshot) => {
                for milestone in &mut milestones {
                    if milestone.milestone.id == snapshot.milestone.id {
                        *milestone = snapshot.clone();
                    }
                }
            }
            Entity::Fix(snapshot) => {
                fixes.retain(|fix| fix.item.id != snapshot.item.id);
                fixes.push(snapshot.clone());
            }
            other => panic!("a group wrote {other:?}"),
        }
    }
    fixes.sort_by_key(|fix| fix.item.id);
    Board::from_snapshots(mission, milestones, fixes).unwrap()
}

#[test]
fn groups_are_judged_as_the_store_judges_them() {
    let repo = repo();
    let store = &repo.store;
    store_creates(store, &Definition::Mission(mission(1, &[1, 2])), HUMAN).unwrap();
    for n in [1, 2] {
        store_creates(store, &Definition::Milestone(milestone(n, 1)), HUMAN).unwrap();
    }
    let mut board =
        Board::new(mission(1, &[1, 2]), vec![milestone(1, 1), milestone(2, 1)]).unwrap();
    let mut read = store.read_board(mis(1)).unwrap();
    assert_eq!(read.board(), &board);

    // A step out of order is refused by the board, with the model's message.
    let early = Group::new(vec![Change::Milestone(MilestoneEvent::Started {
        milestone: mil(2),
    })]);
    let store_refusal = store
        .write_group(&read, &early, HUMAN)
        .unwrap_err()
        .to_string();
    let server_refusal = judge::group(&board, &early, HUMAN).unwrap_err().to_string();
    assert_eq!(store_refusal, server_refusal);

    // The whole flow to a refusal that opens a round with one fix item, then the fix.
    while store.allocate::<FixId>(HUMAN).unwrap() < FixId::new(1) {}
    let mut declarations = vec![Declaration::Validate];
    for n in [1, 2] {
        for event in [
            MilestoneEvent::Started { milestone: mil(n) },
            MilestoneEvent::TestsWritten {
                milestone: mil(n),
                tests: "aa".parse().unwrap(),
            },
            MilestoneEvent::ImplementationDone {
                milestone: mil(n),
                tree: "bb".parse().unwrap(),
            },
            MilestoneEvent::Done {
                milestone: mil(n),
                at: t(10),
            },
        ] {
            declarations.push(Declaration::Milestone(event));
        }
    }
    let item = fix_item(1, 1);
    declarations.push(Declaration::NotValid {
        findings: vec![minifactory_model::Finding {
            title: item.title.clone(),
            body: item.body.clone(),
        }],
        fixes: vec![item.id],
    });
    declarations.push(Declaration::Fix(FixEvent::Started { item: item.id }));
    for declaration in declarations {
        let group = board.decide(&declaration).unwrap();
        let records = judge::group(&board, &group, HUMAN).unwrap();
        read = store.write_group(&read, &group, HUMAN).unwrap();
        board = board_after(&board, &records);
        assert_eq!(read.board(), &board, "after {declaration:?}");
    }
    assert!(board.fix(item.id).is_some());

    // A fix item created alone is refused by both.
    let alone = Definition::Fix(fix_item(2, 1));
    while store.allocate::<FixId>(HUMAN).unwrap() < FixId::new(2) {}
    agree(
        "a fix item alone",
        &store_creates(store, &alone, HUMAN),
        &judge::create(&alone, HUMAN).map_err(|err| err.to_string()),
    );
}

#[test]
fn an_event_of_another_kind_is_refused() {
    let created = judge::create(&Definition::Decision(decision(1)), HUMAN).unwrap();
    let event = Event::Drive(DriveEvent::CapsChanged { bytes: 1, files: 1 });
    let refused = judge::append(&created, &event, HUMAN).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "DEC-0001: the event is of another kind of entity"
    );
}
