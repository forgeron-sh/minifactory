//! MIS-0076 milestone 4: the Alert entity, its entity link and its two human gates.

use super::*;
use crate::flow::{parse_state, state_names};
use crate::id::{DriveId, EntityKind, SessionId};
use crate::note::Level;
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
    EntityId::Alert(AlertId::new(1))
}

fn write_with(
    scope: NoteScope,
    author: NoteAuthor,
    mission: Option<SessionPlace>,
    title: &str,
    body: &str,
    links: Vec<NoteLink>,
) -> Result<Alert, NoteError> {
    Alert::write(
        AlertId::new(1),
        title,
        body,
        scope,
        author,
        mission,
        links,
        Level::Warning,
        at(WRITTEN),
    )
}

fn written(title: &str, body: &str, links: Vec<NoteLink>) -> Result<Alert, NoteError> {
    write_with(
        NoteScope::Mission(mis(7)),
        agent(Role::Coder),
        place(7),
        title,
        body,
        links,
    )
}

fn stored(change: impl FnOnce(&mut Alert)) -> Alert {
    let mut value = fresh();
    change(&mut value);
    value
}

fn issue(value: &Alert) -> SnapshotIssue {
    value.validate().unwrap_err()
}

fn note_error(value: &Alert) -> NoteError {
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
    let ok = || vec![entity("DEC-0010")];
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
    other.push(entity("ALR-0002"));
    assert!(write("t", "", coder, other).is_ok());
}

#[test]
fn writing_applies_the_scope_rules_of_the_note_base() {
    let write = |scope, author, mission| {
        write_with(scope, author, mission, "t", "", vec![entity("DEC-0010")])
    };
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
            Role::Steward | Role::Policy | Role::Human(_) => unreachable!(),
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
    assert!(text.contains("ALR-0001"), "{text}");
    assert!(!text.contains('\n'), "{text}");
}

fn fresh() -> Alert {
    written("The ledger is corrupt", "Why.", vec![entity("MIS-0007")]).unwrap()
}

fn raised() -> Alert {
    fresh()
}

fn record(seconds: u64) -> Option<StatusRecord> {
    Some(StatusRecord {
        by: HUMAN,
        at: at(seconds),
        reason: None,
    })
}

fn acknowledged() -> Alert {
    stored(|a| {
        a.status = AlertStatus::Acknowledged;
        a.acknowledged = record(WRITTEN + 10);
    })
}

fn closed() -> Alert {
    stored(|a| {
        a.status = AlertStatus::Closed;
        a.acknowledged = record(WRITTEN + 10);
        a.closed = record(WRITTEN + 20);
    })
}

fn by_status(status: AlertStatus) -> Alert {
    match status {
        AlertStatus::Raised => raised(),
        AlertStatus::Acknowledged => acknowledged(),
        AlertStatus::Closed => closed(),
    }
}

fn ack_event(by: Role) -> AlertEvent {
    AlertEvent::Acknowledged {
        by,
        at: at(WRITTEN + 10),
    }
}

fn close_event(by: Role) -> AlertEvent {
    AlertEvent::Closed {
        by,
        at: at(WRITTEN + 20),
    }
}

fn moved_event(by: Role) -> AlertEvent {
    AlertEvent::MovedToProject {
        by,
        at: at(WRITTEN + 30),
    }
}

fn applied(alert: &Alert, event: &AlertEvent) -> Alert {
    let next = alert.apply(event).unwrap();
    assert_eq!(next.validate(), Ok(()), "{event:?}");
    next
}

#[test]
fn every_level_value_parses_prints_back_and_survives_serde() {
    assert_eq!(Level::ALL.len(), 2);
    for (text, level) in [("warning", Level::Warning), ("critical", Level::Critical)] {
        assert_eq!(text.parse::<Level>(), Ok(level));
        assert_eq!(level.as_str(), text);
        assert_eq!(level.to_string(), text);
        let json = serde_json::to_string(&level).unwrap();
        assert_eq!(json, format!("\"{text}\""));
        assert_eq!(serde_json::from_str::<Level>(&json).unwrap(), level);
    }
    for bad in ["Warning", "critical ", " warning", "high", "", "CRITICAL"] {
        assert_eq!(
            bad.parse::<Level>(),
            Err(NoteError::UnknownLevel {
                input: bad.to_owned()
            }),
            "{bad:?}"
        );
        assert!(
            serde_json::from_value::<Level>(serde_json::json!(bad)).is_err(),
            "{bad:?}"
        );
    }
}

#[test]
fn an_alert_is_written_raised_with_its_fields() {
    let links = vec![code("crates/a.rs", "abcdef0"), entity("DEC-0010")];
    let alert = written("The ledger is corrupt", "Why.", links.clone()).unwrap();
    assert_eq!(alert.id, AlertId::new(1));
    assert_eq!(alert.base.links, links);
    assert_eq!(alert.base.written_at, at(WRITTEN));
    assert_eq!(alert.status, AlertStatus::Raised);
    assert_eq!(alert.level, Level::Warning);
    assert_eq!(alert.acknowledged, None);
    assert_eq!(alert.closed, None);
    assert_eq!(alert.entity(), me());
    assert_eq!(alert.validate(), Ok(()));
}

#[test]
fn an_alert_with_no_entity_link_is_refused_at_writing() {
    let none = NoteError::NoEntityLink { note: me() };
    assert_eq!(written("t", "", vec![]).unwrap_err(), none);
    assert_eq!(
        written("t", "", vec![code("a.rs", "abcdef0"), drive_link()]).unwrap_err(),
        none
    );
    assert_eq!(written("t", "", vec![drive_link()]).unwrap_err(), none);
    assert!(written("t", "", vec![entity("MIS-0001")]).is_ok());
    assert!(written("t", "", vec![drive_link(), entity("MIS-0001")]).is_ok());
    // An entity link to itself is still a link to itself.
    assert_eq!(
        written("t", "", vec![NoteLink::Entity(me())]).unwrap_err(),
        NoteError::LinkToItself { note: me() }
    );
    // The refusal names no identifier: at writing, none is allocated yet (NB-0238).
    assert_eq!(none.to_string(), "an alert must link at least one entity");
}

#[test]
fn an_alert_with_one_entity_link_is_accepted_for_each_role_at_its_allowed_scope() {
    let link = || vec![entity("MIS-0001")];
    for role in AGENTS {
        assert!(
            write_with(
                NoteScope::Mission(mis(7)),
                agent(role),
                place(7),
                "t",
                "",
                link()
            )
            .is_ok(),
            "{role}"
        );
        let project = write_with(NoteScope::Project, agent(role), place(7), "t", "", link());
        assert_eq!(project.is_ok(), role == Role::Reviewer, "{role}");
    }
    for scope in [NoteScope::Mission(mis(9)), NoteScope::Project] {
        assert!(write_with(scope, human(), None, "t", "", link()).is_ok());
    }
}

#[test]
fn a_stored_alert_with_no_entity_link_is_invalid() {
    let none = NoteError::NoEntityLink { note: me() };
    assert_eq!(note_error(&stored(|a| a.base.links.clear())), none);
    assert_eq!(
        note_error(&stored(|a| a.base.links = vec![code("a.rs", "abcdef0")])),
        none
    );
    assert_eq!(
        note_error(&stored(|a| a.base.links = vec![drive_link()])),
        none
    );
}

#[test]
fn the_status_values_are_raised_acknowledged_and_closed() {
    let names: Vec<&str> = AlertStatus::ALL.iter().map(|s| s.as_str()).collect();
    assert_eq!(names, ["raised", "acknowledged", "closed"]);
    assert_eq!(state_names(EntityKind::Alert), names.as_slice());
    for status in AlertStatus::ALL {
        assert_eq!(status.to_string(), status.as_str());
        assert_eq!(
            parse_state(EntityKind::Alert, status.as_str()),
            Ok(status.as_str())
        );
    }
}

#[test]
fn an_alert_survives_a_json_round_trip_unchanged() {
    for alert in [raised(), acknowledged(), closed()] {
        let json = serde_json::to_string(&alert).unwrap();
        assert_eq!(serde_json::from_str::<Alert>(&json).unwrap(), alert);
        assert_eq!(alert.validate(), Ok(()));
    }
    let value = serde_json::to_value(raised()).unwrap();
    for (field, bad) in [
        ("level", "high"),
        ("level", "Warning"),
        ("level", ""),
        ("id", "NTE-0001"),
        ("id", "ALR-0000"),
        ("status", "open"),
    ] {
        let mut changed = value.clone();
        changed[field] = serde_json::json!(bad);
        assert!(serde_json::from_value::<Alert>(changed).is_err(), "{field}");
    }
    let mut no_level = value;
    no_level.as_object_mut().unwrap().remove("level");
    assert!(serde_json::from_value::<Alert>(no_level).is_err());
}

#[test]
fn a_stored_status_and_its_records_agree() {
    let wrong = SnapshotIssue::NoteStatusRecord { note: me() };
    // Raised with either record.
    assert_eq!(issue(&stored(|a| a.acknowledged = record(WRITTEN))), wrong);
    assert_eq!(issue(&stored(|a| a.closed = record(WRITTEN))), wrong);
    // Acknowledged without the first, or with the second.
    assert_eq!(
        issue(&stored(|a| a.status = AlertStatus::Acknowledged)),
        wrong
    );
    assert_eq!(
        issue(&stored(|a| {
            a.status = AlertStatus::Acknowledged;
            a.closed = record(WRITTEN + 20);
        })),
        wrong
    );
    assert_eq!(
        issue(&stored(|a| {
            a.status = AlertStatus::Acknowledged;
            a.acknowledged = record(WRITTEN + 10);
            a.closed = record(WRITTEN + 20);
        })),
        wrong
    );
    // Closed without both.
    assert_eq!(issue(&stored(|a| a.status = AlertStatus::Closed)), wrong);
    assert_eq!(
        issue(&stored(|a| {
            a.status = AlertStatus::Closed;
            a.acknowledged = record(WRITTEN + 10);
        })),
        wrong
    );
    assert_eq!(
        issue(&stored(|a| {
            a.status = AlertStatus::Closed;
            a.closed = record(WRITTEN + 20);
        })),
        wrong
    );
    // A reason on either record.
    let reasoned = |seconds| {
        Some(StatusRecord {
            by: HUMAN,
            at: at(seconds),
            reason: Some("why".to_owned()),
        })
    };
    assert_eq!(
        issue(&stored(|a| {
            a.status = AlertStatus::Acknowledged;
            a.acknowledged = reasoned(WRITTEN + 10);
        })),
        wrong
    );
    assert_eq!(
        issue(&stored(|a| {
            a.status = AlertStatus::Closed;
            a.acknowledged = record(WRITTEN + 10);
            a.closed = reasoned(WRITTEN + 20);
        })),
        wrong
    );
}

#[test]
fn a_stored_record_by_any_agent_role_is_invalid_and_names_dec_0010() {
    for role in AGENTS {
        let by = |seconds| {
            Some(StatusRecord {
                by: role,
                at: at(seconds),
                reason: None,
            })
        };
        let ack = stored(|a| {
            a.status = AlertStatus::Acknowledged;
            a.acknowledged = by(WRITTEN + 10);
        });
        let issue_ack = issue(&ack);
        assert_eq!(
            issue_ack,
            SnapshotIssue::NoteGateRole {
                note: me(),
                role,
                status: "acknowledged"
            },
            "{role}"
        );
        let text = issue_ack.to_string();
        assert!(
            text.contains("DEC-0010") && text.contains("ALR-0001"),
            "{text}"
        );
        assert!(!text.contains('\n'), "{text}");
        let close = stored(|a| {
            a.status = AlertStatus::Closed;
            a.acknowledged = record(WRITTEN + 10);
            a.closed = by(WRITTEN + 20);
        });
        assert_eq!(
            issue(&close),
            SnapshotIssue::NoteGateRole {
                note: me(),
                role,
                status: "closed"
            },
            "{role}"
        );
    }
}

#[test]
fn a_stored_time_before_the_time_written_is_invalid() {
    let backwards = SnapshotIssue::NoteBackwards { note: me() };
    assert_eq!(
        issue(&stored(|a| {
            a.status = AlertStatus::Acknowledged;
            a.acknowledged = record(WRITTEN - 1);
        })),
        backwards
    );
    assert_eq!(
        issue(&stored(|a| {
            a.status = AlertStatus::Closed;
            a.acknowledged = record(WRITTEN);
            a.closed = record(WRITTEN - 1);
        })),
        backwards
    );
    assert_eq!(
        stored(|a| {
            a.status = AlertStatus::Acknowledged;
            a.acknowledged = record(WRITTEN);
        })
        .validate(),
        Ok(())
    );
}

#[test]
fn a_stored_close_before_the_acknowledgment_is_invalid() {
    let early = stored(|a| {
        a.status = AlertStatus::Closed;
        a.acknowledged = record(WRITTEN + 20);
        a.closed = record(WRITTEN + 10);
    });
    let found = issue(&early);
    assert_eq!(
        found,
        SnapshotIssue::NoteClosedBeforeAcknowledged { note: me() }
    );
    let text = found.to_string();
    assert!(text.contains("ALR-0001") && !text.contains('\n'), "{text}");
    let same = stored(|a| {
        a.status = AlertStatus::Closed;
        a.acknowledged = record(WRITTEN + 10);
        a.closed = record(WRITTEN + 10);
    });
    assert_eq!(same.validate(), Ok(()));
}

#[test]
fn acknowledged_and_closed_are_accepted_from_the_human_and_refused_to_the_four_agents() {
    for role in ALL_ROLES {
        for (alert, event, status, action) in [
            (
                raised(),
                ack_event(role),
                AlertStatus::Acknowledged,
                "set the status acknowledged",
            ),
            (
                acknowledged(),
                close_event(role),
                AlertStatus::Closed,
                "set the status closed",
            ),
        ] {
            let result = alert.apply(&event);
            if role.is_human() {
                let next = result.unwrap();
                assert_eq!(next.status, status);
                assert_eq!(next.validate(), Ok(()));
            } else {
                assert_eq!(
                    result,
                    Err(Refusal::NoteRole {
                        note: me(),
                        role,
                        event: action
                    }),
                    "{role}: {event:?}"
                );
            }
        }
    }
}

#[test]
fn a_move_is_accepted_from_a_reviewer_or_the_human_only() {
    for role in ALL_ROLES {
        let result = raised().apply(&moved_event(role));
        if matches!(role, Role::Reviewer | Role::Human(_)) {
            assert_eq!(result.unwrap().base.scope, NoteScope::Project, "{role}");
        } else {
            assert!(
                matches!(result, Err(Refusal::NoteRole { note, role: r, .. }) if note == me() && r == role),
                "{role}"
            );
        }
    }
}

#[test]
fn each_event_sets_what_it_says() {
    let ack = applied(&raised(), &ack_event(HUMAN));
    assert_eq!(ack.status, AlertStatus::Acknowledged);
    assert_eq!(ack.acknowledged, record(WRITTEN + 10));
    assert_eq!(ack.closed, None);
    let closed = applied(&ack, &close_event(HUMAN));
    assert_eq!(closed.status, AlertStatus::Closed);
    assert_eq!(closed.acknowledged, record(WRITTEN + 10));
    assert_eq!(closed.closed, record(WRITTEN + 20));
    let moved = applied(&raised(), &moved_event(Role::Reviewer));
    assert_eq!(moved.base.scope, NoteScope::Project);
    assert_eq!(moved.status, AlertStatus::Raised);
}

#[test]
fn each_event_is_refused_on_every_status_but_its_own() {
    for status in AlertStatus::ALL {
        let alert = by_status(status);
        let ack = alert.apply(&ack_event(HUMAN));
        let close = alert.apply(&close_event(HUMAN));
        match status {
            AlertStatus::Raised => {
                assert!(ack.is_ok());
                assert_eq!(
                    close,
                    Err(Refusal::NoteNotIn {
                        note: me(),
                        status: "raised",
                        event: "set the status closed",
                        required: "acknowledged"
                    })
                );
            }
            AlertStatus::Acknowledged => {
                assert_eq!(
                    ack,
                    Err(Refusal::NoteNotIn {
                        note: me(),
                        status: "acknowledged",
                        event: "set the status acknowledged",
                        required: "raised"
                    })
                );
                assert!(close.is_ok());
            }
            AlertStatus::Closed => {
                assert_eq!(
                    ack,
                    Err(Refusal::NoteNotIn {
                        note: me(),
                        status: "closed",
                        event: "set the status acknowledged",
                        required: "raised"
                    })
                );
                assert_eq!(
                    close,
                    Err(Refusal::NoteNotIn {
                        note: me(),
                        status: "closed",
                        event: "set the status closed",
                        required: "acknowledged"
                    })
                );
            }
        }
        // A move holds on every status.
        assert!(alert.apply(&moved_event(HUMAN)).is_ok(), "{status}");
    }
    let text = raised().apply(&close_event(HUMAN)).unwrap_err().to_string();
    assert!(
        text.contains("ALR-0001") && text.contains("raised") && text.contains("acknowledged"),
        "{text}"
    );
    assert!(!text.contains('\n'), "{text}");
}

#[test]
fn a_close_dated_before_the_acknowledgment_is_refused() {
    let alert = stored(|a| {
        a.status = AlertStatus::Acknowledged;
        a.acknowledged = record(WRITTEN + 50);
    });
    let early = AlertEvent::Closed {
        by: HUMAN,
        at: at(WRITTEN + 49),
    };
    let refusal = alert.apply(&early).unwrap_err();
    assert_eq!(
        refusal,
        Refusal::NoteClosedBeforeAcknowledged {
            note: me(),
            at: at(WRITTEN + 49),
            acknowledged: at(WRITTEN + 50)
        }
    );
    let text = refusal.to_string();
    assert!(text.contains("ALR-0001") && !text.contains('\n'), "{text}");
    let same = AlertEvent::Closed {
        by: HUMAN,
        at: at(WRITTEN + 50),
    };
    assert!(alert.apply(&same).is_ok());
}

#[test]
fn moving_a_project_alert_to_the_project_is_refused() {
    let project = stored(|a| a.base.scope = NoteScope::Project);
    for role in [Role::Reviewer, HUMAN] {
        assert_eq!(
            project.apply(&moved_event(role)),
            Err(Refusal::NoteAlreadyProject { note: me() })
        );
    }
}

#[test]
fn an_event_before_the_time_written_is_refused_and_the_same_second_is_not() {
    for (alert, make) in [
        (
            raised(),
            (|at| AlertEvent::Acknowledged { by: HUMAN, at }) as fn(Timestamp) -> AlertEvent,
        ),
        (acknowledged(), |at| AlertEvent::Closed { by: HUMAN, at }),
        (raised(), |at| AlertEvent::MovedToProject { by: HUMAN, at }),
    ] {
        assert_eq!(
            alert.apply(&make(at(WRITTEN - 1))),
            Err(Refusal::NoteBackwards {
                note: me(),
                at: at(WRITTEN - 1),
                written: at(WRITTEN)
            })
        );
    }
    assert!(
        raised()
            .apply(&AlertEvent::Acknowledged {
                by: HUMAN,
                at: at(WRITTEN)
            })
            .is_ok()
    );
}

#[test]
fn the_checks_run_in_the_order_time_role_then_status() {
    let early = AlertEvent::Acknowledged {
        by: Role::Coder,
        at: at(WRITTEN - 1),
    };
    assert!(matches!(
        raised().apply(&early),
        Err(Refusal::NoteBackwards { .. })
    ));
    assert!(matches!(
        closed().apply(&ack_event(Role::Reviewer)),
        Err(Refusal::NoteRole { .. })
    ));
    assert!(matches!(
        raised().apply(&close_event(Role::Reviewer)),
        Err(Refusal::NoteRole { .. })
    ));
}

#[test]
fn a_refused_event_leaves_the_alert_as_it_was() {
    for alert in [raised(), acknowledged(), closed()] {
        let before = alert.clone();
        for event in [
            ack_event(Role::Reviewer),
            close_event(Role::Coder),
            ack_event(HUMAN),
            close_event(HUMAN),
            AlertEvent::MovedToProject {
                by: HUMAN,
                at: at(0),
            },
        ] {
            // Accepted or refused, `apply` builds a new alert: whichever, this one stays.
            drop(alert.apply(&event));
            assert_eq!(alert, before);
        }
    }
    let alert = raised();
    assert!(alert.apply(&close_event(HUMAN)).is_err());
    assert_eq!(alert, raised());
}

#[test]
fn replaying_acknowledged_then_closed_by_the_human_validates() {
    let alert = raised()
        .replay(&[ack_event(HUMAN), close_event(HUMAN)])
        .unwrap();
    assert_eq!(alert.status, AlertStatus::Closed);
    assert_eq!(alert.validate(), Ok(()));
    // A gate refused to an agent, or taken out of order, stops a replay.
    assert!(matches!(
        raised().replay(&[ack_event(Role::Reviewer)]),
        Err(Refusal::NoteRole { .. })
    ));
    assert!(matches!(
        raised().replay(&[close_event(HUMAN)]),
        Err(Refusal::NoteNotIn { .. })
    ));
}

/// MIS-0087: an alert stored before rules has no `rule` and reads back, and serializes
/// back, byte for byte.
#[test]
fn an_alert_stored_before_rules_reads_back_without_one_and_unchanged() {
    const BEFORE: &str = r#"{"id":"ALR-0001","base":{"title":"The ledger is corrupt","body":"Why.","scope":{"mission":"MIS-0007"},"author":{"role":"coder","session":"SES-0003"},"links":[{"entity":"MIS-0007"}],"written_at":1000},"status":"raised","level":"warning","acknowledged":null,"closed":null}"#;
    let read: Alert = serde_json::from_str(BEFORE).unwrap();
    assert_eq!(read.rule, None);
    assert_eq!(serde_json::to_string(&read).unwrap(), BEFORE);
}

#[test]
fn an_alert_with_a_rule_reads_back_equal() {
    let mut alert = fresh();
    alert.rule = Some("critical-defect-or-risk".parse().unwrap());
    let text = serde_json::to_string(&alert).unwrap();
    assert!(
        text.contains("\"rule\":\"critical-defect-or-risk\""),
        "{text}"
    );
    assert_eq!(serde_json::from_str::<Alert>(&text).unwrap(), alert);
}

fn proposal(action: crate::rule::Action) -> crate::rule::Proposal {
    crate::rule::Proposal {
        rule: "critical-defect-or-risk".parse().unwrap(),
        action,
        title: "A critical defect or risk is open".to_owned(),
        notes: vec!["DEF-0001".parse().unwrap(), "RSK-0002".parse().unwrap()],
        file: None,
        touches: vec![],
        body: "Proposed by rule critical-defect-or-risk of .minifactory/rules.toml.".to_owned(),
    }
}

fn alert_action(level: Level) -> crate::rule::Action {
    crate::rule::Action::Alert {
        title: "A critical defect or risk is open".to_owned(),
        level,
    }
}

#[test]
fn raise_by_rule_gives_a_raised_alert_at_the_project_scope_for_any_agent_and_the_human() {
    let authors = AGENTS
        .iter()
        .copied()
        .map(agent)
        .chain([human()])
        .collect::<Vec<_>>();
    for author in authors {
        for level in Level::ALL {
            let proposal = proposal(alert_action(level));
            let alert =
                Alert::raise_by_rule(AlertId::new(5), &proposal, author, at(WRITTEN)).unwrap();
            assert_eq!(alert.id, AlertId::new(5));
            assert_eq!(alert.status, AlertStatus::Raised);
            assert_eq!(alert.level, level);
            assert_eq!(alert.base.scope, NoteScope::Project);
            assert_eq!(alert.base.title, proposal.title);
            assert_eq!(alert.base.body, proposal.body);
            assert_eq!(alert.base.author, author);
            assert_eq!(alert.base.written_at, at(WRITTEN));
            assert_eq!(
                alert.base.links,
                [entity("DEF-0001"), entity("RSK-0002")],
                "{author:?}"
            );
            assert_eq!(alert.rule, Some(proposal.rule.clone()));
            assert!(alert.acknowledged.is_none() && alert.closed.is_none());
            alert.validate().unwrap();
        }
    }
}

#[test]
fn raise_by_rule_is_refused_for_an_agent_without_a_session_or_a_human_with_one() {
    let proposal = proposal(alert_action(Level::Critical));
    let no_session = NoteAuthor {
        role: Role::Coder,
        session: None,
    };
    assert_eq!(
        Alert::raise_by_rule(AlertId::new(5), &proposal, no_session, at(WRITTEN)),
        Err(crate::rule::ProposalError::Note(
            NoteError::AgentWithoutSession { role: Role::Coder }
        ))
    );
    let human_session = NoteAuthor {
        role: HUMAN,
        session: Some(SessionId::new(3)),
    };
    assert!(matches!(
        Alert::raise_by_rule(AlertId::new(5), &proposal, human_session, at(WRITTEN)),
        Err(crate::rule::ProposalError::Note(
            NoteError::HumanWithSession { .. }
        ))
    ));
}

#[test]
fn raise_by_rule_is_refused_for_a_proposal_of_another_action() {
    for action in [
        crate::rule::Action::Inbox {
            title: "T".to_owned(),
        },
        crate::rule::Action::Propose {
            title: "T".to_owned(),
            difficulty: crate::entity::Difficulty::Low,
            model: "sonnet".parse().unwrap(),
        },
    ] {
        assert!(matches!(
            Alert::raise_by_rule(AlertId::new(5), &proposal(action), human(), at(WRITTEN)),
            Err(crate::rule::ProposalError::WrongAction {
                expected: "alert",
                ..
            })
        ));
    }
}

// MIS-0091 milestone 1: the steward writes no note of any type (DEC-0051).
#[test]
fn a_steward_writes_no_alert_at_the_project_a_mission_or_an_initiative() {
    let role = Role::Steward;
    // A steward's session has no mission; a place given anyway changes nothing.
    for place in [None, place(7), placed(7, 1)] {
        let refused = |scope: NoteScope| {
            write_with(
                scope,
                agent(Role::Steward),
                place,
                "t",
                "",
                vec![entity("DEC-0010")],
            )
            .unwrap_err()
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
