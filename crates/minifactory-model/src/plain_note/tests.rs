//! MIS-0076 milestone 2: the Note entity.

use super::*;
use crate::flow::{parse_state, state_names};
use crate::id::{DriveId, EntityKind, SessionId};
use crate::role::HumanForm;

const HUMAN: Role = Role::Human(HumanForm::Terminal);
const AGENTS: [Role; 4] = [Role::Author, Role::Coder, Role::Reviewer, Role::Fixer];
const ALL_ROLES: [Role; 6] = [
    Role::Author,
    Role::Coder,
    Role::Reviewer,
    Role::Fixer,
    Role::Steward,
    HUMAN,
];
const WRITTEN: u64 = 1_000;

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn mis(n: u32) -> crate::id::MissionId {
    crate::id::MissionId::new(n)
}

fn place(n: u32) -> Option<SessionPlace> {
    Some(SessionPlace {
        mission: mis(n),
        initiative: None,
    })
}

fn placed(n: u32, initiative: u32) -> Option<SessionPlace> {
    Some(SessionPlace {
        mission: mis(n),
        initiative: Some(ini(initiative)),
    })
}

fn ini(n: u32) -> crate::id::InitiativeId {
    crate::id::InitiativeId::new(n)
}

fn agent(role: Role) -> NoteAuthor {
    NoteAuthor {
        role,
        session: Some(SessionId::new(3)),
    }
}

fn human() -> NoteAuthor {
    NoteAuthor {
        role: HUMAN,
        session: None,
    }
}

fn code(path: &str, commit: &str) -> NoteLink {
    NoteLink::Code {
        path: path.to_owned(),
        commit: commit.to_owned(),
    }
}

fn entity(text: &str) -> NoteLink {
    NoteLink::Entity(text.parse().unwrap())
}

fn drive_link() -> NoteLink {
    NoteLink::Drive {
        drive: DriveId::new(1),
        path: "a.md".to_owned(),
    }
}

fn me() -> EntityId {
    EntityId::Note(NoteId::new(1))
}

fn write_with(
    scope: NoteScope,
    author: NoteAuthor,
    mission: Option<SessionPlace>,
    title: &str,
    body: &str,
    links: Vec<NoteLink>,
) -> Result<Note, NoteError> {
    Note::write(
        NoteId::new(1),
        title,
        body,
        scope,
        author,
        mission,
        links,
        at(WRITTEN),
    )
}

fn written(title: &str, body: &str, links: Vec<NoteLink>) -> Result<Note, NoteError> {
    write_with(
        NoteScope::Mission(mis(7)),
        agent(Role::Coder),
        place(7),
        title,
        body,
        links,
    )
}

fn stored(change: impl FnOnce(&mut Note)) -> Note {
    let mut value = fresh();
    change(&mut value);
    value
}

fn issue(value: &Note) -> SnapshotIssue {
    value.validate().unwrap_err()
}

fn note_error(value: &Note) -> NoteError {
    match issue(value) {
        SnapshotIssue::Note { note, error } => {
            assert_eq!(note, me());
            error
        }
        other => panic!("expected a note error, got {other:?}"),
    }
}

#[test]
fn writing_runs_every_check_of_the_note_base() {
    let write = |title: &str, body: &str, author, links| {
        write_with(
            NoteScope::Mission(mis(7)),
            author,
            place(7),
            title,
            body,
            links,
        )
    };
    let coder = agent(Role::Coder);
    let ok = || vec![];
    assert!(matches!(
        write("", "", coder, ok()),
        Err(NoteError::BlankLine { field: "title" })
    ));
    assert!(matches!(
        write(&"a".repeat(121), "", coder, ok()),
        Err(NoteError::LineTooLong { .. })
    ));
    assert!(matches!(
        write("t", &"a".repeat(2049), coder, ok()),
        Err(NoteError::BodyTooLong { .. })
    ));
    assert!(matches!(
        write("t", "\u{7}", coder, ok()),
        Err(NoteError::BodyControl)
    ));
    let no_session = NoteAuthor {
        role: Role::Coder,
        session: None,
    };
    assert_eq!(
        write("t", "", no_session, ok()).unwrap_err(),
        NoteError::AgentWithoutSession { role: Role::Coder }
    );
    let human_with_session = NoteAuthor {
        role: HUMAN,
        session: Some(SessionId::new(1)),
    };
    assert!(matches!(
        write("t", "", human_with_session, ok()),
        Err(NoteError::HumanWithSession { .. })
    ));
    let mut bad = ok();
    bad.push(code("a", "abc"));
    assert!(matches!(
        write("t", "", coder, bad),
        Err(NoteError::LinkCommit { .. })
    ));
    let mut same = ok();
    same.push(entity("DEC-0001"));
    same.push(entity("DEC-0001"));
    assert!(matches!(
        write("t", "", coder, same),
        Err(NoteError::SameLinks { .. })
    ));
    let mut itself = ok();
    itself.push(NoteLink::Entity(me()));
    assert_eq!(
        write("t", "", coder, itself).unwrap_err(),
        NoteError::LinkToItself { note: me() }
    );
    let mut other = ok();
    other.push(entity("NTE-0002"));
    assert!(write("t", "", coder, other).is_ok());
}

#[test]
fn writing_applies_the_scope_rules_of_the_note_base() {
    let write = |scope, author, mission| write_with(scope, author, mission, "t", "", vec![]);
    for role in AGENTS {
        assert!(write(NoteScope::Mission(mis(7)), agent(role), place(7)).is_ok());
        assert_eq!(
            write(NoteScope::Mission(mis(8)), agent(role), place(7)).unwrap_err(),
            NoteError::NotItsMission {
                role,
                mission: mis(8)
            }
        );
        for own in [place(7), placed(7, 2)] {
            assert_eq!(
                write(NoteScope::Initiative(ini(1)), agent(role), own).unwrap_err(),
                NoteError::NotItsInitiative {
                    role,
                    initiative: ini(1)
                }
            );
        }
        assert!(write(NoteScope::Initiative(ini(1)), agent(role), placed(7, 1)).is_ok());
        let project = write(NoteScope::Project, agent(role), place(7));
        match role {
            Role::Reviewer => assert!(project.is_ok()),
            Role::Author | Role::Coder | Role::Fixer => {
                assert_eq!(project.unwrap_err(), NoteError::ProjectScope { role });
            }
            Role::Steward | Role::Human(_) => unreachable!(),
        }
    }
    assert!(write(NoteScope::Mission(mis(8)), human(), None).is_ok());
    assert!(write(NoteScope::Project, human(), None).is_ok());
    assert!(write(NoteScope::Initiative(ini(1)), human(), None).is_ok());
}

#[test]
fn a_stored_one_that_breaks_a_rule_of_its_writing_is_invalid() {
    assert!(matches!(
        note_error(&stored(|r| r.base.title.clear())),
        NoteError::BlankLine { field: "title" }
    ));
    assert!(matches!(
        note_error(&stored(|r| r.base.title = "a".repeat(121))),
        NoteError::LineTooLong { .. }
    ));
    assert!(matches!(
        note_error(&stored(|r| r.base.body = "a".repeat(2049))),
        NoteError::BodyTooLong { .. }
    ));
    assert!(matches!(
        note_error(&stored(|r| r.base.body = "\u{7}".to_owned())),
        NoteError::BodyControl
    ));
    assert_eq!(
        note_error(&stored(|r| r.base.author.session = None)),
        NoteError::AgentWithoutSession { role: Role::Coder }
    );
    assert!(matches!(
        note_error(&stored(|r| r.base.author = NoteAuthor {
            role: HUMAN,
            session: Some(SessionId::new(1))
        })),
        NoteError::HumanWithSession { .. }
    ));
    assert!(matches!(
        note_error(&stored(|r| r.base.links.push(code("a", "abc")))),
        NoteError::LinkCommit { .. }
    ));
    assert!(matches!(
        note_error(&stored(|r| r.base.links.push(code("/a", "abcdef0")))),
        NoteError::LinkPath { .. }
    ));
    assert!(matches!(
        note_error(&stored(|r| {
            r.base.links.push(entity("DEC-0001"));
            r.base.links.push(entity("DEC-0001"));
        })),
        NoteError::SameLinks { .. }
    ));
    assert_eq!(
        note_error(&stored(|r| r.base.links.push(NoteLink::Entity(me())))),
        NoteError::LinkToItself { note: me() }
    );
    assert_eq!(
        stored(|r| r.base.scope = NoteScope::Initiative(ini(1))).validate(),
        Ok(())
    );
    // A drive link is a link like any other.
    assert_eq!(
        stored(|r| r.base.links.push(drive_link())).validate(),
        Ok(())
    );
}

#[test]
fn an_issue_names_the_note_by_its_identifier_on_one_line() {
    let text = issue(&stored(|r| r.base.title.clear())).to_string();
    assert!(text.contains("NTE-0001"), "{text}");
    assert!(!text.contains('\n'), "{text}");
}

fn fresh() -> Note {
    written("Something to remember", "Why.", vec![]).unwrap()
}

fn open() -> Note {
    fresh()
}

fn archived_at(by: Role, seconds: u64) -> Note {
    stored(|note| {
        note.status = NoteStatus::Archived;
        note.record = Some(StatusRecord {
            by,
            at: at(seconds),
            reason: None,
        });
    })
}

fn archived(by: Role) -> Note {
    archived_at(by, WRITTEN + 10)
}

fn archived_event(by: Role) -> NoteEvent {
    NoteEvent::Archived {
        by,
        at: at(WRITTEN + 10),
    }
}

fn moved_event(by: Role) -> NoteEvent {
    NoteEvent::MovedToProject {
        by,
        at: at(WRITTEN + 10),
    }
}

fn applied(note: &Note, event: &NoteEvent) -> Note {
    let next = note.apply(event).unwrap();
    assert_eq!(next.validate(), Ok(()), "{event:?}");
    next
}

#[test]
fn a_note_is_written_open_with_its_fields() {
    let links = vec![code("crates/a.rs", "abcdef0"), entity("DEC-0010")];
    let note = written("Something to remember", "Why.", links.clone()).unwrap();
    assert_eq!(note.id, NoteId::new(1));
    assert_eq!(note.base.title, "Something to remember");
    assert_eq!(note.base.body, "Why.");
    assert_eq!(note.base.scope, NoteScope::Mission(mis(7)));
    assert_eq!(note.base.author, agent(Role::Coder));
    assert_eq!(note.base.links, links);
    assert_eq!(note.base.written_at, at(WRITTEN));
    assert_eq!(note.status, NoteStatus::Open);
    assert_eq!(note.record, None);
    assert_eq!(note.entity(), me());
    assert_eq!(note.validate(), Ok(()));
}

#[test]
fn the_status_values_are_open_and_archived() {
    let names: Vec<&str> = NoteStatus::ALL.iter().map(|s| s.as_str()).collect();
    assert_eq!(names, ["open", "archived"]);
    assert_eq!(state_names(EntityKind::Note), names.as_slice());
    for status in NoteStatus::ALL {
        assert_eq!(status.to_string(), status.as_str());
        assert_eq!(
            parse_state(EntityKind::Note, status.as_str()),
            Ok(status.as_str())
        );
    }
}

#[test]
fn a_note_survives_a_json_round_trip_unchanged() {
    for note in [open(), archived(Role::Reviewer), archived(HUMAN)] {
        let json = serde_json::to_string(&note).unwrap();
        assert_eq!(serde_json::from_str::<Note>(&json).unwrap(), note);
        assert_eq!(note.validate(), Ok(()));
    }
    let value = serde_json::to_value(open()).unwrap();
    for (field, bad) in [("id", "TRP-0001"), ("id", "NTE-0000"), ("status", "fixed")] {
        let mut changed = value.clone();
        changed[field] = serde_json::json!(bad);
        assert!(serde_json::from_value::<Note>(changed).is_err(), "{field}");
    }
}

#[test]
fn a_stored_status_and_its_record_agree() {
    let record = |by, reason: Option<&str>| StatusRecord {
        by,
        at: at(WRITTEN + 10),
        reason: reason.map(str::to_owned),
    };
    assert_eq!(
        issue(&stored(|n| n.record = Some(record(HUMAN, None)))),
        SnapshotIssue::NoteStatusRecord { note: me() }
    );
    assert_eq!(
        issue(&stored(|n| n.status = NoteStatus::Archived)),
        SnapshotIssue::NoteStatusRecord { note: me() }
    );
    // An archived note holds no reason.
    for reason in ["why", ""] {
        let note = stored(|n| {
            n.status = NoteStatus::Archived;
            n.record = Some(record(HUMAN, Some(reason)));
        });
        assert_eq!(
            issue(&note),
            SnapshotIssue::NoteStatusRecord { note: me() },
            "{reason:?}"
        );
    }
}

#[test]
fn a_stored_archived_note_set_by_author_coder_or_fixer_is_invalid() {
    for role in [Role::Author, Role::Coder, Role::Fixer] {
        assert_eq!(
            issue(&archived(role)),
            SnapshotIssue::NoteRecordRole { note: me(), role }
        );
    }
    assert_eq!(archived(Role::Reviewer).validate(), Ok(()));
    assert_eq!(archived(HUMAN).validate(), Ok(()));
}

#[test]
fn a_stored_time_before_the_time_written_is_invalid() {
    let early = archived_at(HUMAN, WRITTEN - 1);
    assert_eq!(issue(&early), SnapshotIssue::NoteBackwards { note: me() });
    assert_eq!(archived_at(HUMAN, WRITTEN).validate(), Ok(()));
}

#[test]
fn archived_and_moved_are_accepted_from_a_reviewer_or_the_human_only() {
    for role in ALL_ROLES {
        let allowed = matches!(role, Role::Reviewer | Role::Human(_));
        for event in [archived_event(role), moved_event(role)] {
            let result = open().apply(&event);
            if allowed {
                assert!(result.is_ok(), "{role}: {event:?}");
            } else {
                assert!(
                    matches!(result, Err(Refusal::NoteRole { note, role: r, .. }) if note == me() && r == role),
                    "{role}: {event:?}"
                );
            }
        }
    }
}

#[test]
fn each_event_sets_what_it_says() {
    let note = applied(&open(), &archived_event(Role::Reviewer));
    assert_eq!(note.status, NoteStatus::Archived);
    assert_eq!(
        note.record,
        Some(StatusRecord {
            by: Role::Reviewer,
            at: at(WRITTEN + 10),
            reason: None
        })
    );
    let note = applied(&open(), &moved_event(HUMAN));
    assert_eq!(note.base.scope, NoteScope::Project);
    assert_eq!(note.status, NoteStatus::Open);
    assert_eq!(note.record, None);
}

#[test]
fn an_archived_note_refuses_archived_and_accepts_a_move() {
    let note = archived(Role::Reviewer);
    for role in [Role::Reviewer, HUMAN] {
        assert!(
            matches!(
                note.apply(&archived_event(role)),
                Err(Refusal::NoteNotOpen { note: n, status: "archived", .. }) if n == me()
            ),
            "{role}"
        );
        let moved = applied(&note, &moved_event(role));
        assert_eq!(moved.base.scope, NoteScope::Project);
        assert_eq!(moved.status, NoteStatus::Archived);
        assert_eq!(moved.record, note.record);
    }
}

#[test]
fn moving_a_project_note_to_the_project_is_refused() {
    let project = stored(|n| n.base.scope = NoteScope::Project);
    for role in [Role::Reviewer, HUMAN] {
        assert_eq!(
            project.apply(&moved_event(role)),
            Err(Refusal::NoteAlreadyProject { note: me() })
        );
    }
}

#[test]
fn an_event_before_the_time_written_is_refused_and_the_same_second_is_not() {
    for make in [
        |at| NoteEvent::Archived { by: HUMAN, at },
        |at| NoteEvent::MovedToProject { by: HUMAN, at },
    ] {
        assert_eq!(
            open().apply(&make(at(WRITTEN - 1))),
            Err(Refusal::NoteBackwards {
                note: me(),
                at: at(WRITTEN - 1),
                written: at(WRITTEN)
            })
        );
        assert!(open().apply(&make(at(WRITTEN))).is_ok());
    }
}

#[test]
fn the_checks_run_in_the_order_time_role_then_status() {
    let early = NoteEvent::Archived {
        by: Role::Coder,
        at: at(WRITTEN - 1),
    };
    assert!(matches!(
        open().apply(&early),
        Err(Refusal::NoteBackwards { .. })
    ));
    assert!(matches!(
        archived(HUMAN).apply(&archived_event(Role::Coder)),
        Err(Refusal::NoteRole { .. })
    ));
}

#[test]
fn a_refused_event_leaves_the_note_as_it_was() {
    let note = open();
    let before = note.clone();
    for event in [
        archived_event(Role::Coder),
        moved_event(Role::Fixer),
        NoteEvent::Archived {
            by: HUMAN,
            at: at(0),
        },
    ] {
        assert!(note.apply(&event).is_err());
        assert_eq!(note, before);
    }
    let done = archived(HUMAN);
    let before = done.clone();
    assert!(done.apply(&archived_event(HUMAN)).is_err());
    assert_eq!(done, before);
}

#[test]
fn replaying_archived_gives_an_archived_note_that_validates() {
    let note = open().replay(&[archived_event(HUMAN)]).unwrap();
    assert_eq!(note.status, NoteStatus::Archived);
    assert_eq!(note.validate(), Ok(()));
    let note = open()
        .replay(&[archived_event(Role::Reviewer), moved_event(HUMAN)])
        .unwrap();
    assert_eq!(note.validate(), Ok(()));
}

#[test]
fn refusals_name_the_note_the_role_and_the_event_on_one_line() {
    let text = open()
        .apply(&archived_event(Role::Coder))
        .unwrap_err()
        .to_string();
    assert!(
        text.contains("NTE-0001") && text.contains("coder") && text.contains("archived"),
        "{text}"
    );
    assert!(!text.contains('\n'), "{text}");
    let text = archived(HUMAN)
        .apply(&archived_event(HUMAN))
        .unwrap_err()
        .to_string();
    assert!(
        text.contains("NTE-0001") && text.contains("archived"),
        "{text}"
    );
}

// MIS-0091 milestone 1: the steward writes no note of any type (DEC-0051).
#[test]
fn a_steward_writes_no_plain_note_at_the_project_a_mission_or_an_initiative() {
    let role = Role::Steward;
    // A steward's session has no mission; a place given anyway changes nothing.
    for place in [None, place(7), placed(7, 1)] {
        let refused = |scope: NoteScope| {
            let place = place;
            write_with(scope, agent(Role::Steward), place, "t", "", vec![]).unwrap_err()
        };
        assert_eq!(
            refused(NoteScope::Project),
            NoteError::ProjectScope { role }
        );
        assert_eq!(
            refused(NoteScope::Mission(mis(7))),
            NoteError::NotItsMission {
                role,
                mission: mis(7)
            }
        );
        assert_eq!(
            refused(NoteScope::Initiative(ini(1))),
            NoteError::NotItsInitiative {
                role,
                initiative: ini(1)
            }
        );
    }
}
