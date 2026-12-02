//! MIS-0076 milestone 3: the Trap entity.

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
    EntityId::Trap(TrapId::new(1))
}

fn write_with(
    scope: NoteScope,
    author: NoteAuthor,
    mission: Option<SessionPlace>,
    title: &str,
    body: &str,
    links: Vec<NoteLink>,
) -> Result<Trap, NoteError> {
    Trap::write(
        TrapId::new(1),
        title,
        body,
        scope,
        author,
        mission,
        links,
        at(WRITTEN),
    )
}

fn written(title: &str, body: &str, links: Vec<NoteLink>) -> Result<Trap, NoteError> {
    write_with(
        NoteScope::Mission(mis(7)),
        agent(Role::Coder),
        place(7),
        title,
        body,
        links,
    )
}

fn stored(change: impl FnOnce(&mut Trap)) -> Trap {
    let mut value = fresh();
    change(&mut value);
    value
}

fn issue(value: &Trap) -> SnapshotIssue {
    value.validate().unwrap_err()
}

fn note_error(value: &Trap) -> NoteError {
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
    other.push(entity("TRP-0002"));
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
    assert!(text.contains("TRP-0001"), "{text}");
    assert!(!text.contains('\n'), "{text}");
}

fn fresh() -> Trap {
    written("Never run the suite twice", "Why.", vec![]).unwrap()
}

fn active() -> Trap {
    fresh()
}

fn obsolete_at(by: Role, reason: Option<&str>, seconds: u64) -> Trap {
    stored(|trap| {
        trap.status = TrapStatus::Obsolete;
        trap.record = Some(StatusRecord {
            by,
            at: at(seconds),
            reason: reason.map(str::to_owned),
        });
    })
}

fn obsolete(by: Role, reason: Option<&str>) -> Trap {
    obsolete_at(by, reason, WRITTEN + 10)
}

fn obsolete_event(by: Role, reason: &str) -> TrapEvent {
    TrapEvent::Obsoleted {
        by,
        at: at(WRITTEN + 10),
        reason: reason.to_owned(),
    }
}

fn moved_event(by: Role) -> TrapEvent {
    TrapEvent::MovedToProject {
        by,
        at: at(WRITTEN + 10),
    }
}

fn applied(trap: &Trap, event: &TrapEvent) -> Trap {
    let next = trap.apply(event).unwrap();
    assert_eq!(next.validate(), Ok(()), "{event:?}");
    next
}

#[test]
fn a_trap_is_written_active_with_its_fields() {
    let links = vec![code("crates/a.rs", "abcdef0"), entity("DEC-0010")];
    let trap = written("Never run the suite twice", "Why.", links.clone()).unwrap();
    assert_eq!(trap.id, TrapId::new(1));
    assert_eq!(trap.base.title, "Never run the suite twice");
    assert_eq!(trap.base.links, links);
    assert_eq!(trap.base.written_at, at(WRITTEN));
    assert_eq!(trap.status, TrapStatus::Active);
    assert_eq!(trap.record, None);
    assert_eq!(trap.entity(), me());
    assert_eq!(trap.validate(), Ok(()));
}

#[test]
fn the_status_values_are_active_and_obsolete() {
    let names: Vec<&str> = TrapStatus::ALL.iter().map(|s| s.as_str()).collect();
    assert_eq!(names, ["active", "obsolete"]);
    assert_eq!(state_names(EntityKind::Trap), names.as_slice());
    for status in TrapStatus::ALL {
        assert_eq!(status.to_string(), status.as_str());
        assert_eq!(
            parse_state(EntityKind::Trap, status.as_str()),
            Ok(status.as_str())
        );
    }
}

#[test]
fn a_trap_survives_a_json_round_trip_unchanged() {
    for trap in [
        active(),
        obsolete(Role::Reviewer, Some("Fixed upstream.")),
        obsolete(HUMAN, Some("Fixed upstream.")),
    ] {
        let json = serde_json::to_string(&trap).unwrap();
        assert_eq!(serde_json::from_str::<Trap>(&json).unwrap(), trap);
        assert_eq!(trap.validate(), Ok(()));
    }
    let value = serde_json::to_value(active()).unwrap();
    for (field, bad) in [("id", "NTE-0001"), ("id", "TRP-0000"), ("status", "open")] {
        let mut changed = value.clone();
        changed[field] = serde_json::json!(bad);
        assert!(serde_json::from_value::<Trap>(changed).is_err(), "{field}");
    }
}

#[test]
fn a_stored_status_and_its_record_agree() {
    let record = StatusRecord {
        by: HUMAN,
        at: at(WRITTEN + 10),
        reason: Some("Gone.".to_owned()),
    };
    assert_eq!(
        issue(&stored(|t| t.record = Some(record.clone()))),
        SnapshotIssue::NoteStatusRecord { note: me() }
    );
    assert_eq!(
        issue(&stored(|t| t.status = TrapStatus::Obsolete)),
        SnapshotIssue::NoteStatusRecord { note: me() }
    );
    assert_eq!(
        issue(&obsolete(HUMAN, None)),
        SnapshotIssue::NoteNoReason { note: me() }
    );
    for bad in ["", "  ", "a\nb"] {
        assert!(matches!(
            issue(&obsolete(HUMAN, Some(bad))),
            SnapshotIssue::Note { .. }
        ));
    }
    assert_eq!(obsolete(Role::Reviewer, Some("Gone.")).validate(), Ok(()));
    assert_eq!(obsolete(HUMAN, Some("Gone.")).validate(), Ok(()));
}

#[test]
fn a_stored_obsolete_trap_set_by_author_coder_or_fixer_is_invalid() {
    for role in [Role::Author, Role::Coder, Role::Fixer] {
        assert_eq!(
            issue(&obsolete(role, Some("Gone."))),
            SnapshotIssue::NoteRecordRole { note: me(), role }
        );
    }
}

#[test]
fn a_stored_time_before_the_time_written_is_invalid() {
    assert_eq!(
        issue(&obsolete_at(HUMAN, Some("Gone."), WRITTEN - 1)),
        SnapshotIssue::NoteBackwards { note: me() }
    );
    assert_eq!(
        obsolete_at(HUMAN, Some("Gone."), WRITTEN).validate(),
        Ok(())
    );
}

#[test]
fn obsoleted_and_moved_are_accepted_from_a_reviewer_or_the_human_only() {
    for role in ALL_ROLES {
        let allowed = matches!(role, Role::Reviewer | Role::Human(_));
        for event in [obsolete_event(role, "Gone."), moved_event(role)] {
            let result = active().apply(&event);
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
    let trap = applied(&active(), &obsolete_event(HUMAN, "Gone."));
    assert_eq!(trap.status, TrapStatus::Obsolete);
    assert_eq!(
        trap.record,
        Some(StatusRecord {
            by: HUMAN,
            at: at(WRITTEN + 10),
            reason: Some("Gone.".to_owned())
        })
    );
    let trap = applied(&active(), &moved_event(Role::Reviewer));
    assert_eq!(trap.base.scope, NoteScope::Project);
    assert_eq!(trap.status, TrapStatus::Active);
    assert_eq!(trap.record, None);
}

#[test]
fn an_obsolete_reason_follows_the_title_rules() {
    for bad in ["", "   ", "a\nb", "a\tb", &"a".repeat(121)] {
        assert!(
            matches!(
                active().apply(&obsolete_event(HUMAN, bad)),
                Err(Refusal::NoteReason { note, .. }) if note == me()
            ),
            "{bad:?}"
        );
    }
    assert!(
        active()
            .apply(&obsolete_event(HUMAN, &"a".repeat(120)))
            .is_ok()
    );
}

#[test]
fn an_obsolete_trap_refuses_obsoleted_naming_active_and_accepts_a_move() {
    let trap = obsolete(Role::Reviewer, Some("Gone."));
    for role in [Role::Reviewer, HUMAN] {
        let refusal = trap.apply(&obsolete_event(role, "Again.")).unwrap_err();
        assert_eq!(
            refusal,
            Refusal::NoteNotIn {
                note: me(),
                status: "obsolete",
                event: "set the status obsolete",
                required: "active"
            }
        );
        let text = refusal.to_string();
        assert!(
            text.contains("TRP-0001") && text.contains("obsolete") && text.contains("active"),
            "{text}"
        );
        assert!(!text.contains('\n'), "{text}");
        let moved = applied(&trap, &moved_event(role));
        assert_eq!(moved.base.scope, NoteScope::Project);
        assert_eq!(moved.status, TrapStatus::Obsolete);
        assert_eq!(moved.record, trap.record);
    }
}

#[test]
fn moving_a_project_trap_to_the_project_is_refused() {
    let project = stored(|t| t.base.scope = NoteScope::Project);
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
        |at| TrapEvent::Obsoleted {
            by: HUMAN,
            at,
            reason: "Gone.".to_owned(),
        },
        |at| TrapEvent::MovedToProject { by: HUMAN, at },
    ] {
        assert_eq!(
            active().apply(&make(at(WRITTEN - 1))),
            Err(Refusal::NoteBackwards {
                note: me(),
                at: at(WRITTEN - 1),
                written: at(WRITTEN)
            })
        );
        assert!(active().apply(&make(at(WRITTEN))).is_ok());
    }
}

#[test]
fn the_checks_run_in_the_order_time_role_status_then_the_reason() {
    let early = TrapEvent::Obsoleted {
        by: Role::Coder,
        at: at(WRITTEN - 1),
        reason: String::new(),
    };
    assert!(matches!(
        active().apply(&early),
        Err(Refusal::NoteBackwards { .. })
    ));
    let done = obsolete(HUMAN, Some("Gone."));
    assert!(matches!(
        done.apply(&obsolete_event(Role::Coder, "")),
        Err(Refusal::NoteRole { .. })
    ));
    assert!(matches!(
        done.apply(&obsolete_event(HUMAN, "")),
        Err(Refusal::NoteNotIn { .. })
    ));
    assert!(matches!(
        active().apply(&obsolete_event(HUMAN, "")),
        Err(Refusal::NoteReason { .. })
    ));
}

#[test]
fn a_refused_event_leaves_the_trap_as_it_was() {
    let trap = active();
    let before = trap.clone();
    for event in [
        obsolete_event(Role::Coder, "Gone."),
        obsolete_event(HUMAN, ""),
        moved_event(Role::Fixer),
        TrapEvent::MovedToProject {
            by: HUMAN,
            at: at(0),
        },
    ] {
        assert!(trap.apply(&event).is_err());
        assert_eq!(trap, before);
    }
    let done = obsolete(HUMAN, Some("Gone."));
    let before = done.clone();
    assert!(done.apply(&obsolete_event(HUMAN, "Again.")).is_err());
    assert_eq!(done, before);
}

#[test]
fn replaying_obsoleted_gives_an_obsolete_trap_that_validates() {
    let trap = active()
        .replay(&[obsolete_event(Role::Reviewer, "Gone.")])
        .unwrap();
    assert_eq!(trap.status, TrapStatus::Obsolete);
    assert_eq!(trap.validate(), Ok(()));
}

// MIS-0091 milestone 1: the steward writes no note of any type (DEC-0051).
#[test]
fn a_steward_writes_no_trap_at_the_project_a_mission_or_an_initiative() {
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
