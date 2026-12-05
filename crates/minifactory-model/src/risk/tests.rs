//! MIS-0075 milestone 4: the Risk entity and its human gate.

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

fn rsk() -> RiskId {
    RiskId::new(1)
}

fn me() -> EntityId {
    EntityId::Risk(rsk())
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

fn written(title: &str, body: &str, links: Vec<NoteLink>) -> Result<Risk, NoteError> {
    Risk::write(
        rsk(),
        title,
        body,
        NoteScope::Mission(mis(7)),
        agent(Role::Coder),
        place(7),
        links,
        Severity::High,
        Actor::PlausibleMisuse,
        at(WRITTEN),
    )
}

fn open() -> Risk {
    written("A token can be replayed", "Why.", vec![]).unwrap()
}

fn stored(change: impl FnOnce(&mut Risk)) -> Risk {
    let mut risk = open();
    change(&mut risk);
    risk
}

fn issue(risk: &Risk) -> SnapshotIssue {
    risk.validate().unwrap_err()
}

fn closed_at(status: RiskStatus, by: Role, reason: Option<&str>, seconds: u64) -> Risk {
    stored(|risk| {
        risk.status = status;
        risk.record = Some(StatusRecord {
            by,
            at: at(seconds),
            reason: reason.map(str::to_owned),
        });
    })
}

fn closed(status: RiskStatus, by: Role, reason: Option<&str>) -> Risk {
    closed_at(status, by, reason, WRITTEN + 10)
}

fn mitigated_event(by: Role) -> RiskEvent {
    RiskEvent::Mitigated {
        by,
        at: at(WRITTEN + 10),
    }
}

fn accepted_event(by: Role) -> RiskEvent {
    RiskEvent::Accepted {
        by,
        at: at(WRITTEN + 10),
    }
}

fn obsolete_event(by: Role, reason: &str) -> RiskEvent {
    RiskEvent::Obsoleted {
        by,
        at: at(WRITTEN + 10),
        reason: reason.to_owned(),
    }
}

fn moved_event(by: Role) -> RiskEvent {
    RiskEvent::MovedToProject {
        by,
        at: at(WRITTEN + 10),
    }
}

fn every_event() -> Vec<RiskEvent> {
    vec![
        mitigated_event(HUMAN),
        accepted_event(HUMAN),
        obsolete_event(HUMAN, "Gone."),
        moved_event(HUMAN),
    ]
}

#[test]
fn a_risk_is_written_open_with_its_fields() {
    let links = vec![code("crates/a.rs", "abcdef0"), entity("DEC-0010")];
    let risk = written("A token can be replayed", "Why.", links.clone()).unwrap();
    assert_eq!(risk.id, rsk());
    assert_eq!(risk.base.title, "A token can be replayed");
    assert_eq!(risk.base.body, "Why.");
    assert_eq!(risk.base.scope, NoteScope::Mission(mis(7)));
    assert_eq!(risk.base.author, agent(Role::Coder));
    assert_eq!(risk.base.links, links);
    assert_eq!(risk.base.written_at, at(WRITTEN));
    assert_eq!(risk.status, RiskStatus::Open);
    assert_eq!(risk.severity, Some(Severity::High));
    assert_eq!(risk.actor, Some(Actor::PlausibleMisuse));
    assert_eq!(risk.record, None);
    assert_eq!(risk.entity(), me());
    assert_eq!(risk.validate(), Ok(()));
}

#[test]
fn writing_runs_every_check_of_the_note_base() {
    let write = |title: &str, body: &str, author, links| {
        Risk::write(
            rsk(),
            title,
            body,
            NoteScope::Mission(mis(7)),
            author,
            place(7),
            links,
            Severity::Low,
            Actor::Crafted,
            at(WRITTEN),
        )
    };
    let coder = agent(Role::Coder);
    assert!(matches!(
        write("", "", coder, vec![]),
        Err(NoteError::BlankLine { field: "title" })
    ));
    assert!(matches!(
        write(&"a".repeat(121), "", coder, vec![]),
        Err(NoteError::LineTooLong { .. })
    ));
    assert!(matches!(
        write("t", &"a".repeat(2049), coder, vec![]),
        Err(NoteError::BodyTooLong { .. })
    ));
    assert!(matches!(
        write("t", "\u{7}", coder, vec![]),
        Err(NoteError::BodyControl)
    ));
    let no_session = NoteAuthor {
        role: Role::Coder,
        session: None,
    };
    assert_eq!(
        write("t", "", no_session, vec![]).unwrap_err(),
        NoteError::AgentWithoutSession { role: Role::Coder }
    );
    let human_with_session = NoteAuthor {
        role: HUMAN,
        session: Some(SessionId::new(1)),
    };
    assert!(matches!(
        write("t", "", human_with_session, vec![]),
        Err(NoteError::HumanWithSession { .. })
    ));
    assert!(matches!(
        write("t", "", coder, vec![code("a", "abc")]),
        Err(NoteError::LinkCommit { .. })
    ));
    assert!(matches!(
        write("t", "", coder, vec![entity("DEC-0001"), entity("DEC-0001")]),
        Err(NoteError::SameLinks { .. })
    ));
    assert_eq!(
        write("t", "", coder, vec![NoteLink::Entity(me())]).unwrap_err(),
        NoteError::LinkToItself { note: me() }
    );
    assert!(write("t", "", coder, vec![entity("RSK-0002")]).is_ok());
}

#[test]
fn writing_applies_the_scope_rules_of_the_note_base() {
    let write = |scope, author, mission| {
        Risk::write(
            rsk(),
            "t",
            "",
            scope,
            author,
            mission,
            vec![],
            Severity::Low,
            Actor::Crafted,
            at(WRITTEN),
        )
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
fn the_status_values_are_open_mitigated_accepted_and_obsolete() {
    assert_eq!(RiskStatus::ALL.len(), 4);
    let names: Vec<&str> = RiskStatus::ALL.iter().map(|s| s.as_str()).collect();
    assert_eq!(names, ["open", "mitigated", "accepted", "obsolete"]);
    assert_eq!(state_names(EntityKind::Risk), names.as_slice());
    for status in RiskStatus::ALL {
        assert_eq!(status.to_string(), status.as_str());
        assert_eq!(
            parse_state(EntityKind::Risk, status.as_str()),
            Ok(status.as_str())
        );
    }
    assert_eq!(open().status, RiskStatus::Open);
}

#[test]
fn a_risk_survives_a_json_round_trip_unchanged() {
    for risk in [
        open(),
        closed(RiskStatus::Mitigated, Role::Reviewer, None),
        closed(RiskStatus::Accepted, HUMAN, None),
        closed(RiskStatus::Obsolete, HUMAN, Some("The module is gone.")),
        stored(|risk| {
            risk.severity = None;
            risk.actor = None;
        }),
    ] {
        let json = serde_json::to_string(&risk).unwrap();
        assert_eq!(serde_json::from_str::<Risk>(&json).unwrap(), risk);
        assert_eq!(risk.validate(), Ok(()));
    }
}

#[test]
fn json_with_a_value_outside_the_closed_lists_or_a_foreign_id_does_not_deserialize() {
    let value = serde_json::to_value(open()).unwrap();
    for (field, bad) in [
        ("severity", "urgent"),
        ("severity", "Critical"),
        ("actor", "normal"),
        ("actor", "crafted "),
        ("id", "DEF-0001"),
        ("id", "RSK-0000"),
        ("status", "fixed"),
    ] {
        let mut changed = value.clone();
        changed[field] = serde_json::json!(bad);
        assert!(
            serde_json::from_value::<Risk>(changed).is_err(),
            "{field}: {bad}"
        );
    }
    assert!(serde_json::from_value::<Risk>(value).is_ok());
}

#[test]
fn a_risk_with_no_severity_and_no_actor_is_valid() {
    let risk = stored(|risk| {
        risk.severity = None;
        risk.actor = None;
    });
    assert_eq!(risk.validate(), Ok(()));
    let mut json = serde_json::to_value(open()).unwrap();
    json.as_object_mut().unwrap().remove("severity");
    json.as_object_mut().unwrap().remove("actor");
    let read: Risk = serde_json::from_value(json).unwrap();
    assert_eq!(read.severity, None);
    assert_eq!(read.actor, None);
    assert_eq!(read.validate(), Ok(()));
}

fn note_error(risk: &Risk) -> NoteError {
    match issue(risk) {
        SnapshotIssue::Note { note, error } => {
            assert_eq!(note, me());
            error
        }
        other => panic!("expected a note error, got {other:?}"),
    }
}

#[test]
fn a_stored_risk_that_breaks_a_rule_of_its_writing_is_invalid() {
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
        note_error(&stored(|r| r.base.links = vec![code("a", "abc")])),
        NoteError::LinkCommit { .. }
    ));
    assert!(matches!(
        note_error(&stored(|r| r.base.links = vec![code("/a", "abcdef0")])),
        NoteError::LinkPath { .. }
    ));
    assert!(matches!(
        note_error(&stored(
            |r| r.base.links = vec![entity("DEC-0001"), entity("DEC-0001")]
        )),
        NoteError::SameLinks { .. }
    ));
    assert_eq!(
        note_error(&stored(|r| r.base.links = vec![NoteLink::Entity(me())])),
        NoteError::LinkToItself { note: me() }
    );
    assert_eq!(
        stored(|r| r.base.scope = NoteScope::Initiative(ini(1))).validate(),
        Ok(())
    );
    // A drive link is a link like any other.
    let drive = NoteLink::Drive {
        drive: DriveId::new(1),
        path: "a.md".to_owned(),
    };
    assert_eq!(stored(|r| r.base.links = vec![drive]).validate(), Ok(()));
}

#[test]
fn a_stored_status_and_its_record_agree() {
    let record = |by, reason: Option<&str>| StatusRecord {
        by,
        at: at(WRITTEN + 10),
        reason: reason.map(str::to_owned),
    };
    // Open with a record.
    assert_eq!(
        issue(&stored(|r| r.record = Some(record(HUMAN, None)))),
        SnapshotIssue::NoteStatusRecord { note: me() }
    );
    // Closed without one.
    for status in [
        RiskStatus::Mitigated,
        RiskStatus::Accepted,
        RiskStatus::Obsolete,
    ] {
        assert_eq!(
            issue(&stored(|r| r.status = status)),
            SnapshotIssue::NoteStatusRecord { note: me() },
            "{status}"
        );
    }
    // A reason on a mitigated or an accepted risk.
    for status in [RiskStatus::Mitigated, RiskStatus::Accepted] {
        assert_eq!(
            issue(&closed(status, HUMAN, Some("why"))),
            SnapshotIssue::NoteStatusRecord { note: me() },
            "{status}"
        );
    }
    // An obsolete risk with no reason, with a blank one, with a line break.
    assert_eq!(
        issue(&closed(RiskStatus::Obsolete, HUMAN, None)),
        SnapshotIssue::NoteNoReason { note: me() }
    );
    for bad in ["", "  ", "a\nb"] {
        assert!(matches!(
            issue(&closed(RiskStatus::Obsolete, HUMAN, Some(bad))),
            SnapshotIssue::Note { .. }
        ));
    }
    // The good ones.
    for risk in [
        closed(RiskStatus::Mitigated, Role::Reviewer, None),
        closed(RiskStatus::Mitigated, HUMAN, None),
        closed(RiskStatus::Accepted, HUMAN, None),
        closed(RiskStatus::Obsolete, Role::Reviewer, Some("Gone.")),
        closed(RiskStatus::Obsolete, HUMAN, Some("Gone.")),
    ] {
        assert_eq!(risk.validate(), Ok(()), "{:?}", risk.status);
    }
}

#[test]
fn a_stored_mitigated_or_obsolete_risk_set_by_an_agent_other_than_a_reviewer_is_invalid() {
    for role in [Role::Author, Role::Coder, Role::Fixer] {
        assert_eq!(
            issue(&closed(RiskStatus::Mitigated, role, None)),
            SnapshotIssue::NoteRecordRole { note: me(), role }
        );
        assert_eq!(
            issue(&closed(RiskStatus::Obsolete, role, Some("Gone."))),
            SnapshotIssue::NoteRecordRole { note: me(), role }
        );
    }
}

#[test]
fn a_stored_accepted_risk_set_by_any_agent_role_is_invalid_and_names_dec_0010() {
    for role in AGENTS {
        let issue = issue(&closed(RiskStatus::Accepted, role, None));
        assert_eq!(
            issue,
            SnapshotIssue::NoteGateRole {
                note: me(),
                role,
                status: "accepted"
            },
            "{role}"
        );
        let text = issue.to_string();
        assert!(text.contains("DEC-0010"), "{text}");
        assert!(text.contains("only the human"), "{text}");
        assert!(text.contains("RSK-0001"), "{text}");
        assert!(!text.contains('\n'), "{text}");
    }
}

#[test]
fn a_stored_time_before_the_time_written_is_invalid() {
    for (status, by, reason) in [
        (RiskStatus::Mitigated, Role::Reviewer, None),
        (RiskStatus::Accepted, HUMAN, None),
        (RiskStatus::Obsolete, HUMAN, Some("Gone.")),
    ] {
        let early = closed_at(status, by, reason, WRITTEN - 1);
        assert_eq!(
            issue(&early),
            SnapshotIssue::NoteBackwards { note: me() },
            "{status}"
        );
        let same = closed_at(status, by, reason, WRITTEN);
        assert_eq!(same.validate(), Ok(()), "{status}");
    }
}

#[test]
fn an_issue_names_the_note_by_its_identifier_on_one_line() {
    for risk in [
        stored(|r| r.base.title.clear()),
        stored(|r| r.status = RiskStatus::Mitigated),
        closed(RiskStatus::Mitigated, Role::Coder, None),
    ] {
        let text = issue(&risk).to_string();
        assert!(text.contains("RSK-0001"), "{text}");
        assert!(!text.contains('\n'), "{text}");
    }
}

fn applied(risk: &Risk, event: &RiskEvent) -> Risk {
    let next = risk.apply(event).unwrap();
    assert_eq!(next.validate(), Ok(()), "{event:?}");
    next
}

#[test]
fn mitigated_obsolete_and_moved_are_accepted_from_a_reviewer_or_the_human_only() {
    for role in ALL_ROLES {
        let allowed = matches!(role, Role::Reviewer | Role::Human(_));
        for event in [
            mitigated_event(role),
            obsolete_event(role, "Gone."),
            moved_event(role),
        ] {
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
fn accepted_is_the_human_gate_and_is_refused_to_the_four_agent_roles() {
    for role in ALL_ROLES {
        let result = open().apply(&accepted_event(role));
        if role.is_human() {
            let risk = result.unwrap();
            assert_eq!(risk.status, RiskStatus::Accepted);
            assert_eq!(
                risk.record,
                Some(StatusRecord {
                    by: role,
                    at: at(WRITTEN + 10),
                    reason: None
                })
            );
        } else {
            assert_eq!(
                result,
                Err(Refusal::NoteRole {
                    note: me(),
                    role,
                    event: "set the status accepted"
                }),
                "{role}"
            );
        }
    }
}

#[test]
fn each_event_sets_what_it_says() {
    let risk = applied(&open(), &mitigated_event(Role::Reviewer));
    assert_eq!(risk.status, RiskStatus::Mitigated);
    assert_eq!(
        risk.record,
        Some(StatusRecord {
            by: Role::Reviewer,
            at: at(WRITTEN + 10),
            reason: None
        })
    );
    let risk = applied(&open(), &obsolete_event(HUMAN, "Gone."));
    assert_eq!(risk.status, RiskStatus::Obsolete);
    assert_eq!(
        risk.record,
        Some(StatusRecord {
            by: HUMAN,
            at: at(WRITTEN + 10),
            reason: Some("Gone.".to_owned())
        })
    );
    let risk = applied(&open(), &moved_event(Role::Reviewer));
    assert_eq!(risk.base.scope, NoteScope::Project);
    assert_eq!(risk.status, RiskStatus::Open);
    assert_eq!(risk.record, None);
}

#[test]
fn an_obsolete_reason_follows_the_title_rules() {
    for bad in ["", "   ", "a\nb", "a\tb", &"a".repeat(121)] {
        assert!(
            matches!(
                open().apply(&obsolete_event(HUMAN, bad)),
                Err(Refusal::NoteReason { note, .. }) if note == me()
            ),
            "{bad:?}"
        );
    }
    assert!(
        open()
            .apply(&obsolete_event(HUMAN, &"a".repeat(120)))
            .is_ok()
    );
}

#[test]
fn moving_a_project_risk_to_the_project_is_refused() {
    let project = stored(|r| r.base.scope = NoteScope::Project);
    for role in [Role::Reviewer, HUMAN] {
        assert_eq!(
            project.apply(&moved_event(role)),
            Err(Refusal::NoteAlreadyProject { note: me() })
        );
    }
}

#[test]
fn only_an_open_risk_is_mitigated_accepted_or_made_obsolete_and_a_move_is_always_allowed() {
    for (status, by, reason) in [
        (RiskStatus::Mitigated, Role::Reviewer, None),
        (RiskStatus::Accepted, HUMAN, None),
        (RiskStatus::Obsolete, HUMAN, Some("Gone.")),
    ] {
        let risk = closed(status, by, reason);
        for event in [
            mitigated_event(HUMAN),
            accepted_event(HUMAN),
            obsolete_event(HUMAN, "Again."),
        ] {
            assert!(
                matches!(
                    risk.apply(&event),
                    Err(Refusal::NoteNotOpen { note, status: s, .. }) if note == me() && s == status.as_str()
                ),
                "{status}: {event:?}"
            );
        }
        let moved = applied(&risk, &moved_event(Role::Reviewer));
        assert_eq!(moved.base.scope, NoteScope::Project);
        assert_eq!(moved.status, status);
        assert_eq!(moved.record, risk.record);
    }
}

#[test]
fn an_event_before_the_time_written_is_refused_and_the_same_second_is_not() {
    for role_event in [
        |at| RiskEvent::Mitigated { by: HUMAN, at },
        |at| RiskEvent::Accepted { by: HUMAN, at },
        |at| RiskEvent::Obsoleted {
            by: HUMAN,
            at,
            reason: "Gone.".to_owned(),
        },
        |at| RiskEvent::MovedToProject { by: HUMAN, at },
    ] {
        assert_eq!(
            open().apply(&role_event(at(WRITTEN - 1))),
            Err(Refusal::NoteBackwards {
                note: me(),
                at: at(WRITTEN - 1),
                written: at(WRITTEN)
            })
        );
        assert!(open().apply(&role_event(at(WRITTEN))).is_ok());
    }
}

#[test]
fn the_checks_run_in_the_order_time_role_status_then_the_events_own_rules() {
    let early = |by| RiskEvent::Accepted {
        by,
        at: at(WRITTEN - 1),
    };
    // Time before role.
    assert!(matches!(
        open().apply(&early(Role::Coder)),
        Err(Refusal::NoteBackwards { .. })
    ));
    // Role before status.
    let accepted = closed(RiskStatus::Accepted, HUMAN, None);
    assert!(matches!(
        accepted.apply(&accepted_event(Role::Reviewer)),
        Err(Refusal::NoteRole { .. })
    ));
    // Status before the event's own rule (the reason).
    assert!(matches!(
        accepted.apply(&obsolete_event(HUMAN, "")),
        Err(Refusal::NoteNotOpen { .. })
    ));
}

#[test]
fn a_refused_event_leaves_the_risk_as_it_was() {
    let risk = open();
    let before = risk.clone();
    for event in [
        accepted_event(Role::Reviewer),
        mitigated_event(Role::Coder),
        obsolete_event(HUMAN, ""),
        RiskEvent::MovedToProject {
            by: HUMAN,
            at: at(0),
        },
    ] {
        assert!(risk.apply(&event).is_err());
        assert_eq!(risk, before);
    }
    for event in every_event() {
        let closed = closed(RiskStatus::Obsolete, HUMAN, Some("Gone."));
        let before = closed.clone();
        // Accepted or refused, `apply` builds a new risk: whichever, this one stays.
        drop(closed.apply(&event));
        assert_eq!(closed, before);
    }
}

#[test]
fn replaying_accepted_by_the_human_gives_an_accepted_risk_that_validates() {
    let risk = open().replay(&[accepted_event(HUMAN)]).unwrap();
    assert_eq!(risk.status, RiskStatus::Accepted);
    assert_eq!(risk.validate(), Ok(()));
    // The human's gate refused to a reviewer stops a replay.
    assert!(matches!(
        open().replay(&[accepted_event(Role::Reviewer)]),
        Err(Refusal::NoteRole { .. })
    ));
}

#[test]
fn refusals_name_the_note_the_role_and_the_event_on_one_line() {
    let refusal = open().apply(&accepted_event(Role::Reviewer)).unwrap_err();
    let text = refusal.to_string();
    assert!(text.contains("RSK-0001"), "{text}");
    assert!(text.contains("reviewer"), "{text}");
    assert!(text.contains("accepted"), "{text}");
    assert!(!text.contains('\n'), "{text}");
    let refusal = closed(RiskStatus::Mitigated, HUMAN, None)
        .apply(&accepted_event(HUMAN))
        .unwrap_err();
    let text = refusal.to_string();
    assert!(
        text.contains("RSK-0001") && text.contains("mitigated"),
        "{text}"
    );
}

// MIS-0091 milestone 1: the steward writes no note of any type (DEC-0051).
#[test]
fn a_steward_writes_no_risk_at_the_project_a_mission_or_an_initiative() {
    let role = Role::Steward;
    // A steward's session has no mission; a place given anyway changes nothing.
    for place in [None, place(7), placed(7, 1)] {
        let refused = |scope: NoteScope| {
            Risk::write(
                rsk(),
                "t",
                "",
                scope,
                agent(Role::Steward),
                place,
                vec![],
                Severity::High,
                Actor::PlausibleMisuse,
                at(WRITTEN),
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
