//! The tests of the client (MIS-0147, milestone 1).

#[path = "../support/mod.rs"]
mod support;

use std::num::NonZeroU32;

use minifactory_cli::client::{Client, ClientError, Head};
use minifactory_model::stored::Record;
use minifactory_model::{
    Decision, DecisionEvent, DecisionId, Declaration, Delivery, DeliveryId, Drive, DriveId,
    EntityId, HumanForm, Milestone, MilestoneEvent, MilestoneId, Mission, MissionId,
    MissionSnapshot, Origin, Role, Scope, Session, SessionEnd, SessionEvent, SessionId, Timestamp,
};
use minifactory_protocol::{Bundle, BundleFile, Definition, Refusal, TokenKind};
use support::Served;

const HUMAN: Role = Role::Human(HumanForm::Terminal);
const SLUG: &str = "demo";

fn t(offset: u64) -> Timestamp {
    Timestamp::from_unix_seconds(1_000_000 + offset)
}

fn human() -> (Served, Client) {
    let served = Served::start(SLUG);
    let token = served.token(TokenKind::Human, SLUG);
    let client = served.client(SLUG, &token);
    (served, client)
}

fn decision(client: &Client, title: &str) -> (DecisionId, Head) {
    let id = client.allocate::<DecisionId>().unwrap();
    let head = client
        .append::<Decision>(id, None, &Record::Created(Decision::new(id, title)), HUMAN)
        .unwrap();
    (id, head)
}

/// A mission with `milestones` milestones, created with its drive and the milestones.
fn mission(client: &Client, milestones: u32) -> (MissionId, Vec<MilestoneId>) {
    let id = client.allocate::<MissionId>().unwrap();
    let drive = client.allocate::<DriveId>().unwrap();
    let ids: Vec<MilestoneId> = (0..milestones)
        .map(|_| client.allocate::<MilestoneId>().unwrap())
        .collect();
    let mut definition = Mission::new(id, "Serve");
    definition.milestones.clone_from(&ids);
    definition.drive = Some(drive);
    client
        .create_with_drive(
            Definition::Mission(definition),
            &Drive::for_mission(drive, id),
            HUMAN,
        )
        .unwrap();
    for (index, milestone) in ids.iter().enumerate() {
        let position = NonZeroU32::new(u32::try_from(index).unwrap() + 1).unwrap();
        client
            .append::<minifactory_model::MilestoneSnapshot>(
                *milestone,
                None,
                &Record::Created(Milestone::new(*milestone, id, position, "milestone")),
                HUMAN,
            )
            .unwrap();
    }
    (id, ids)
}

#[test]
fn a_decision_is_created_read_listed_and_moved_by_an_event() {
    let (_served, client) = human();
    let (id, head) = decision(&client, "One writer");
    assert_eq!(head, Head::new(1));
    assert_eq!(client.list::<DecisionId>().unwrap(), vec![id]);
    assert_eq!(client.head(id).unwrap(), Some(Head::new(1)));
    let entry = client.read::<Decision>(id).unwrap().unwrap();
    assert_eq!(entry.snapshot.title, "One writer");
    let head = client
        .append::<Decision>(
            id,
            Some(head),
            &Record::Event(DecisionEvent::Accepted { decision: id }),
            HUMAN,
        )
        .unwrap();
    assert_eq!(head, Head::new(2));
    let log = client.log::<Decision>(id).unwrap();
    assert_eq!(log.len(), 2);
    assert_eq!(log[1].head, Head::new(2));
    assert_eq!(log[1].actor, Some(HUMAN));
    assert!(matches!(log[0].record, Record::Created(_)));
    assert_eq!(client.history::<Decision>(id).unwrap().len(), 2);
}

#[test]
fn what_does_not_exist_reads_as_nothing() {
    let (_served, client) = human();
    assert!(
        client
            .read::<Decision>(DecisionId::new(9))
            .unwrap()
            .is_none()
    );
    assert_eq!(client.head(DecisionId::new(9)).unwrap(), None);
    assert!(client.read_log(SessionId::new(1)).unwrap().is_none());
    assert!(client.list::<DecisionId>().unwrap().is_empty());
}

#[test]
fn an_append_after_a_moved_head_is_refused_on_one_line_and_writes_nothing() {
    let (_served, client) = human();
    let (id, head) = decision(&client, "One writer");
    let event = Record::Event(DecisionEvent::Accepted { decision: id });
    client
        .append::<Decision>(id, Some(head), &event, HUMAN)
        .unwrap();
    let err = client
        .append::<Decision>(id, Some(head), &event, HUMAN)
        .unwrap_err();
    assert!(
        matches!(err, ClientError::Refused(Refusal::Moved { .. })),
        "{err}"
    );
    let line = err.to_string();
    assert_eq!(line.lines().count(), 1);
    assert!(line.contains(&id.to_string()), "{line}");
    assert_eq!(client.log::<Decision>(id).unwrap().len(), 2);
}

#[test]
fn a_runner_token_cannot_accept_a_decision_and_a_human_token_can() {
    let served = Served::start(SLUG);
    let human = served.client(SLUG, &served.token(TokenKind::Human, SLUG));
    let runner = served.client(SLUG, &served.token(TokenKind::Runner, SLUG));
    let (id, head) = decision(&human, "One writer");
    let event = Record::Event(DecisionEvent::Accepted { decision: id });
    let err = runner
        .append::<Decision>(id, Some(head), &event, HUMAN)
        .unwrap_err();
    assert!(
        matches!(err, ClientError::Refused(Refusal::Forbidden { .. })),
        "{err}"
    );
    assert_eq!(err.to_string().lines().count(), 1);
    human
        .append::<Decision>(id, Some(head), &event, HUMAN)
        .unwrap();
}

#[test]
fn a_mission_with_its_drive_lands_whole_and_reads_back_as_a_board() {
    let (_served, client) = human();
    let (id, milestones) = mission(&client, 2);
    let read = client.read_board(id).unwrap();
    assert_eq!(read.board().mission().mission.milestones, milestones);
    assert_eq!(read.head(EntityId::Mission(id)), Some(Head::new(1)));
    let drive = read.board().mission().mission.drive.unwrap();
    let drive = client.read::<Drive>(drive).unwrap().unwrap();
    assert_eq!(drive.snapshot.scope, Scope::Mission);
}

#[test]
fn a_drive_that_is_not_the_missions_is_refused_and_nothing_is_written() {
    let (_served, client) = human();
    let id = client.allocate::<MissionId>().unwrap();
    let drive = client.allocate::<DriveId>().unwrap();
    let mut definition = Mission::new(id, "Serve");
    definition.drive = Some(drive);
    let err = client
        .create_with_drive(
            Definition::Mission(definition),
            &Drive::new(
                drive,
                "other",
                Scope::Project,
                minifactory_model::Layout::Free,
            ),
            HUMAN,
        )
        .unwrap_err();
    assert!(err.to_string().contains("Drive::for_mission"), "{err}");
    assert!(client.read::<MissionSnapshot>(id).unwrap().is_none());
    assert!(client.read::<Drive>(drive).unwrap().is_none());
}

#[test]
fn a_milestones_steps_are_written_as_groups_and_a_stale_board_is_refused() {
    let (_served, client) = human();
    let (id, milestones) = mission(&client, 1);
    let milestone = milestones[0];
    let declarations = [
        Declaration::Validate,
        Declaration::Milestone(MilestoneEvent::Started { milestone }),
        Declaration::Milestone(MilestoneEvent::TestsWritten {
            milestone,
            tests: "aa".parse().unwrap(),
        }),
    ];
    let stale = client.read_board(id).unwrap();
    for declaration in &declarations {
        let read = client.read_board(id).unwrap();
        let group = read.board().decide(declaration).unwrap();
        client.write_group(&read, &group, HUMAN).unwrap();
    }
    let group = stale.board().decide(&declarations[0]).unwrap();
    let err = client.write_group(&stale, &group, HUMAN).unwrap_err();
    assert!(
        matches!(err, ClientError::Refused(Refusal::Moved { .. })),
        "{err}"
    );
    let now = client.read_board(id).unwrap();
    assert!(now.board().milestone(milestone).is_some());
    assert!(now.head(EntityId::Milestone(milestone)) > stale.head(EntityId::Milestone(milestone)));
}

#[test]
fn a_session_with_its_drive_ends_with_its_log_in_one_write() {
    let (_served, client) = human();
    let (mission, _) = mission(&client, 0);
    let id = client.allocate::<SessionId>().unwrap();
    let drive = client.allocate::<DriveId>().unwrap();
    let session = Session::start(id, mission, Role::Coder, "laptop", t(0), 300).unwrap();
    client
        .create_with_drive(
            Definition::Session(session),
            &Drive::for_session(drive, id.to_string(), id, Role::Coder),
            Role::Coder,
        )
        .unwrap();
    let head = client.head(id).unwrap().unwrap();
    let end = SessionEvent::Ended {
        at: t(5),
        how: minifactory_model::Ending::Exited { code: 0 },
    };
    client
        .end_session(id, head, end, b"hello log\n", Role::Coder, Role::Coder)
        .unwrap();
    let ended = client.read::<Session>(id).unwrap().unwrap();
    assert!(matches!(ended.snapshot.end, Some(SessionEnd::Ended { .. })));
    assert_eq!(client.read_log(id).unwrap().unwrap(), b"hello log\n");
}

#[test]
fn a_session_that_moved_is_not_ended_and_keeps_no_log() {
    let (_served, client) = human();
    let (mission, _) = mission(&client, 0);
    let id = client.allocate::<SessionId>().unwrap();
    let drive = client.allocate::<DriveId>().unwrap();
    let session = Session::start(id, mission, Role::Coder, "laptop", t(0), 300).unwrap();
    client
        .create_with_drive(
            Definition::Session(session),
            &Drive::for_session(drive, id.to_string(), id, Role::Coder),
            Role::Coder,
        )
        .unwrap();
    let end = SessionEvent::Ended {
        at: t(5),
        how: minifactory_model::Ending::Exited { code: 0 },
    };
    let err = client
        .end_session(id, Head::new(7), end, b"x", Role::Coder, Role::Coder)
        .unwrap_err();
    assert!(
        matches!(err, ClientError::Refused(Refusal::Moved { .. })),
        "{err}"
    );
    assert!(client.read_log(id).unwrap().is_none());
}

#[test]
fn a_draft_delivery_is_not_activated_and_its_drive_is_not_created() {
    let (_served, client) = human();
    let id = client.allocate::<DeliveryId>().unwrap();
    let drive = client.allocate::<DriveId>().unwrap();
    let head = client
        .append::<Delivery>(
            id,
            None,
            &Record::Created(
                Delivery::new(
                    id,
                    "Typed notes",
                    "Notes keep their kind.",
                    Origin::Human,
                    None,
                )
                .unwrap(),
            ),
            HUMAN,
        )
        .unwrap();
    // Only a planned delivery starts (DEC-0063): the write is refused whole.
    client
        .activate_delivery(id, head, Some(&Drive::for_initiative(drive, id)), HUMAN)
        .unwrap_err();
    assert!(client.read::<Drive>(drive).unwrap().is_none());
}

#[test]
fn a_drive_save_reads_back_identical_and_a_layout_break_is_refused() {
    let (_served, client) = human();
    let drive = client.allocate::<DriveId>().unwrap();
    client
        .append::<Drive>(
            drive,
            None,
            &Record::Created(Drive::new(
                drive,
                "references",
                Scope::Project,
                minifactory_model::Layout::Free,
            )),
            HUMAN,
        )
        .unwrap();
    let files = Bundle {
        files: vec![BundleFile {
            path: "report.md".to_owned(),
            bytes: b"# Report\n".to_vec(),
        }],
    };
    let saved = client
        .save_drive(drive, &files, HUMAN, "first", None)
        .unwrap();
    assert_eq!(saved.save, 1);
    assert_eq!(saved.message, "first");
    assert_eq!(client.drive_saves(drive).unwrap().len(), 1);
    assert_eq!(client.drive_files(drive, 1).unwrap(), files);
    // A mission's drive has an imposed layout: a file outside it is refused whole.
    let (id, _) = mission(&client, 0);
    let own = client
        .read::<MissionSnapshot>(id)
        .unwrap()
        .unwrap()
        .snapshot
        .mission
        .drive
        .unwrap();
    let err = client.save_drive(own, &files, HUMAN, "", None).unwrap_err();
    assert!(err.to_string().contains("imposed layout"), "{err}");
    assert_eq!(err.to_string().lines().count(), 1);
    assert!(client.drive_saves(own).unwrap().is_empty());
}

#[test]
fn a_server_that_cannot_be_reached_gives_one_line_naming_the_url() {
    let port = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    let url = format!("http://127.0.0.1:{port}");
    let err = Client::new(&url, SLUG, "mf_none")
        .unwrap()
        .sync_id()
        .unwrap_err();
    assert!(matches!(err, ClientError::Unreachable { .. }), "{err}");
    let line = err.to_string();
    assert_eq!(line.lines().count(), 1);
    assert!(line.contains(&url), "{line}");
}

#[test]
fn an_address_that_is_not_a_minifactory_server_is_said_so() {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let mut buffer = [0_u8; 1024];
            if let Ok(read) = stream.read(&mut buffer) {
                assert!(read > 0, "an empty request");
            }
            stream
                .write_all(
                    b"HTTP/1.1 200 OK\r\ncontent-length: 5\r\nconnection: close\r\n\r\nhello",
                )
                .ok();
        }
    });
    let err = Client::new(&url, SLUG, "mf_none")
        .unwrap()
        .sync_id()
        .unwrap_err();
    assert!(matches!(err, ClientError::NotAServer { .. }), "{err}");
    assert_eq!(err.to_string().lines().count(), 1);
}

#[test]
fn a_wrong_token_is_a_refusal_not_a_crash() {
    let served = Served::start(SLUG);
    let err = served.client(SLUG, "mf_wrong").sync_id().unwrap_err();
    assert!(
        matches!(err, ClientError::Refused(Refusal::Unauthorized { .. })),
        "{err}"
    );
}
