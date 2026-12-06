//! MIS-0183 milestone 1: the ticket, its six types, its status line and the derivation of
//! `planned`, `in progress` and `done` from the closing missions.

use super::*;
use crate::flow::{parse_state, state_names};
use crate::id::{EntityKind, MissionId, SessionId};
use crate::note::{Actor, Effort, Evidence, Level, Severity};
use crate::role::HumanForm;
use crate::stored::{Record, Stored};

const HUMAN: Role = Role::Human(HumanForm::Terminal);
/// The roles the gate refuses whatever the policy says: the triage agent and the policy may
/// pass it once the policy of the gate lets them (DEC-0074), and the server checks that.
const REFUSED: [Role; 4] = [Role::Author, Role::Coder, Role::Reviewer, Role::Fixer];
const WRITTEN: u64 = 1_000;

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn tkt(ticket_type: TicketType) -> TicketId {
    TicketId::new(ticket_type, 1)
}

fn mis(n: u32) -> MissionId {
    MissionId::new(n)
}

fn human() -> NoteAuthor {
    NoteAuthor {
        role: HUMAN,
        session: None,
    }
}

fn reviewer() -> NoteAuthor {
    NoteAuthor {
        role: Role::Reviewer,
        session: Some(SessionId::new(3)),
    }
}

fn properties(ticket_type: TicketType) -> Properties {
    match ticket_type {
        TicketType::Bug => Properties::Bug {
            severity: Severity::High,
            effort: Effort::S,
            evidence: Evidence::Reproduced,
            actor: Actor::NormalUse,
        },
        TicketType::Incident => Properties::Incident {
            level: Level::Critical,
        },
        TicketType::Risk => Properties::Risk {
            severity: Severity::Low,
            actor: Actor::Crafted,
        },
        TicketType::Debt => Properties::Debt { effort: Effort::M },
        TicketType::Task => Properties::Task { effort: Effort::Xs },
        TicketType::Request => Properties::Request,
    }
}

fn links() -> Vec<NoteLink> {
    vec![NoteLink::Entity(EntityId::Mission(mis(9)))]
}

fn written_by(ticket_type: TicketType, author: NoteAuthor, source: Source) -> Ticket {
    Ticket::write(
        tkt(ticket_type),
        "Title",
        "Body",
        NoteScope::Project,
        author,
        None,
        links(),
        Priority::High,
        source,
        properties(ticket_type),
        at(WRITTEN),
    )
    .unwrap()
}

fn by_human(ticket_type: TicketType) -> Ticket {
    written_by(ticket_type, human(), Source::Human)
}

fn in_triage(ticket_type: TicketType) -> Ticket {
    written_by(
        ticket_type,
        reviewer(),
        Source::Agent {
            role: Role::Reviewer,
            session: SessionId::new(3),
        },
    )
}

fn with_status(ticket_type: TicketType, status: TicketStatus) -> Ticket {
    Ticket {
        status,
        ..by_human(ticket_type)
    }
}

fn accept(by: Role) -> TicketEvent {
    TicketEvent::Accepted { by, at: at(2_000) }
}

fn wont_do(by: Role, reason: &str) -> TicketEvent {
    TicketEvent::WontDo {
        by,
        at: at(2_000),
        reason: reason.to_owned(),
    }
}

fn followed(to: TicketStatus) -> TicketEvent {
    TicketEvent::Followed {
        mission: mis(5),
        to,
        at: at(3_000),
    }
}

#[test]
fn the_six_types_have_their_properties_and_the_ids_prefix() {
    assert_eq!(TicketType::ALL.len(), 6);
    for ticket_type in TicketType::ALL {
        let ticket = by_human(ticket_type);
        assert_eq!(ticket.ticket_type(), ticket_type);
        assert_eq!(ticket.properties.ticket_type(), ticket_type);
    }
    for ticket_type in TicketType::ALL {
        let text = format!("{}-0001", ticket_type.prefix());
        assert_eq!(
            text.parse::<EntityId>().unwrap(),
            EntityId::Ticket(tkt(ticket_type))
        );
    }
}

#[test]
fn an_identifier_of_another_type_than_the_properties_is_refused() {
    let wrong = Ticket::write(
        TicketId::new(TicketType::Debt, 1),
        "Title",
        "Body",
        NoteScope::Project,
        human(),
        None,
        links(),
        Priority::Low,
        Source::Human,
        properties(TicketType::Task),
        at(WRITTEN),
    );
    assert!(matches!(wrong, Err(TicketError::IdType)));
}

#[test]
fn a_ticket_the_human_writes_starts_in_the_backlog_and_any_other_in_triage() {
    for ticket_type in TicketType::ALL {
        assert_eq!(by_human(ticket_type).status, TicketStatus::Backlog);
        assert_eq!(in_triage(ticket_type).status, TicketStatus::Triage);
        let from_user = written_by(ticket_type, human(), Source::User);
        assert_eq!(from_user.status, TicketStatus::Triage);
        let from_issue = written_by(ticket_type, human(), Source::GithubIssue { number: 12 });
        assert_eq!(from_issue.status, TicketStatus::Triage);
    }
}

#[test]
fn a_source_must_agree_with_its_author() {
    let mismatch = Ticket::write(
        tkt(TicketType::Task),
        "Title",
        "Body",
        NoteScope::Project,
        reviewer(),
        None,
        links(),
        Priority::Low,
        Source::Human,
        properties(TicketType::Task),
        at(WRITTEN),
    );
    assert!(matches!(mismatch, Err(TicketError::SourceNotAuthor)));
    let zero = Ticket::write(
        tkt(TicketType::Task),
        "Title",
        "Body",
        NoteScope::Project,
        human(),
        None,
        links(),
        Priority::Low,
        Source::GithubIssue { number: 0 },
        properties(TicketType::Task),
        at(WRITTEN),
    );
    assert!(matches!(zero, Err(TicketError::IssueNumber)));
}

#[test]
fn an_incident_points_at_an_entity() {
    let blank = Ticket::write(
        tkt(TicketType::Incident),
        "Title",
        "Body",
        NoteScope::Project,
        human(),
        None,
        Vec::new(),
        Priority::Urgent,
        Source::Human,
        properties(TicketType::Incident),
        at(WRITTEN),
    );
    assert!(matches!(
        blank,
        Err(TicketError::Note(NoteError::NoEntityLink { .. }))
    ));
}

#[test]
fn accepting_leaves_triage_and_is_the_humans() {
    for ticket_type in TicketType::ALL {
        let ticket = in_triage(ticket_type);
        for role in REFUSED {
            assert!(
                matches!(ticket.apply(&accept(role)), Err(Refusal::NoteRole { .. })),
                "{ticket_type} {role}"
            );
        }
        let backlog = ticket.apply(&accept(HUMAN)).unwrap();
        assert_eq!(backlog.status, TicketStatus::Backlog);
        assert!(matches!(
            backlog.apply(&accept(HUMAN)),
            Err(Refusal::MoveOutOfOrder { .. })
        ));
    }
}

#[test]
fn wont_do_keeps_its_reason_and_leaves_triage_or_backlog_only() {
    for ticket_type in TicketType::ALL {
        for from in [TicketStatus::Triage, TicketStatus::Backlog] {
            let ticket = with_status(ticket_type, from);
            let refused = ticket.apply(&wont_do(HUMAN, "  "));
            assert!(matches!(refused, Err(Refusal::NoteReason { .. })));
            for role in REFUSED {
                let refused = ticket.apply(&wont_do(role, "why"));
                assert!(matches!(refused, Err(Refusal::NoteRole { .. })));
            }
            let dismissed = ticket
                .apply(&wont_do(HUMAN, "duplicate of TKT-0002"))
                .unwrap();
            assert_eq!(dismissed.status, TicketStatus::WontDo);
            assert_eq!(
                dismissed.dismissal.as_ref().map(|d| d.reason.as_str()),
                Some("duplicate of TKT-0002")
            );
            assert_eq!(dismissed.validate(), Ok(()));
        }
        for from in [
            TicketStatus::Planned,
            TicketStatus::InProgress,
            TicketStatus::Done,
            TicketStatus::WontDo,
        ] {
            let ticket = with_status(ticket_type, from);
            assert!(matches!(
                ticket.apply(&wont_do(HUMAN, "why")),
                Err(Refusal::MoveOutOfOrder { .. })
            ));
        }
    }
}

#[test]
fn no_role_sets_planned_in_progress_or_done_by_hand_for_any_type() {
    for ticket_type in TicketType::ALL {
        for to in [
            TicketStatus::Planned,
            TicketStatus::InProgress,
            TicketStatus::Done,
        ] {
            let record = Record::Event(followed(to));
            for role in Role::ALL {
                let reason = Ticket::refused_for(&record, role);
                assert!(reason.is_some(), "{ticket_type} {to} by {role}");
            }
        }
        // A ticket created already moved is refused too: `create` resets it.
        let created = Ticket::create(with_status(ticket_type, TicketStatus::Done));
        assert_eq!(created.status, TicketStatus::Backlog);
        let created = Ticket::create(in_triage(ticket_type));
        assert_eq!(created.status, TicketStatus::Triage);
    }
}

#[test]
fn the_closing_mission_moves_a_ticket_along_the_line() {
    for ticket_type in TicketType::ALL {
        let ticket = by_human(ticket_type);
        let planned = ticket.apply(&followed(TicketStatus::Planned)).unwrap();
        assert_eq!(planned.status, TicketStatus::Planned);
        assert_eq!(planned.followed, Some(mis(5)));
        let running = planned.apply(&followed(TicketStatus::InProgress)).unwrap();
        let done = running.apply(&followed(TicketStatus::Done)).unwrap();
        assert_eq!(done.status, TicketStatus::Done);
        assert_eq!(done.validate(), Ok(()));
        // Nothing leaves done, and nothing skips the triage gate.
        assert!(done.apply(&followed(TicketStatus::Backlog)).is_err());
        assert!(
            in_triage(ticket_type)
                .apply(&followed(TicketStatus::Planned))
                .is_err()
        );
        // Back to the backlog when the mission is given up.
        let back = running.apply(&followed(TicketStatus::Backlog)).unwrap();
        assert_eq!(back.status, TicketStatus::Backlog);
        // Only the three states follow a mission.
        assert!(ticket.apply(&followed(TicketStatus::WontDo)).is_err());
    }
}

#[test]
fn the_status_follows_the_states_of_the_closing_missions() {
    use MissionState::*;
    let cases: [(&[MissionState], TicketStatus); 9] = [
        (&[], TicketStatus::Backlog),
        (&[Draft], TicketStatus::Planned),
        (&[Ready], TicketStatus::Planned),
        (&[Running], TicketStatus::InProgress),
        (&[Review], TicketStatus::InProgress),
        (&[Held], TicketStatus::InProgress),
        (&[Done], TicketStatus::Done),
        (&[Abandoned], TicketStatus::Backlog),
        (&[Abandoned, Draft, Done], TicketStatus::Done),
    ];
    for (states, expected) in cases {
        assert_eq!(TicketStatus::following(states), expected, "{states:?}");
    }
    assert_eq!(
        TicketStatus::following(&[Draft, Running]),
        TicketStatus::InProgress
    );
}

#[test]
fn follow_proposes_the_event_only_where_the_status_changes() {
    let ticket = by_human(TicketType::Bug);
    assert_eq!(
        ticket.follow(mis(5), &[MissionState::Done], at(4_000)),
        Some(TicketEvent::Followed {
            mission: mis(5),
            to: TicketStatus::Done,
            at: at(4_000),
        })
    );
    assert_eq!(ticket.follow(mis(5), &[], at(4_000)), None);
    for status in [
        TicketStatus::Triage,
        TicketStatus::Shaping,
        TicketStatus::WontDo,
        TicketStatus::Done,
    ] {
        let ticket = with_status(TicketType::Task, status);
        assert_eq!(
            ticket.follow(mis(5), &[MissionState::Running], at(4_000)),
            None
        );
    }
}

#[test]
fn the_snapshot_round_trips_and_the_states_are_declared() {
    for ticket_type in TicketType::ALL {
        let ticket = in_triage(ticket_type);
        let json = serde_json::to_string(&ticket).unwrap();
        assert_eq!(serde_json::from_str::<Ticket>(&json).unwrap(), ticket);
        assert_eq!(ticket.validate(), Ok(()));
    }
    let names = state_names(EntityKind::Ticket);
    assert_eq!(names.len(), TicketStatus::ALL.len());
    for status in TicketStatus::ALL {
        assert_eq!(
            parse_state(EntityKind::Ticket, status.as_str()),
            Ok(status.as_str())
        );
    }
}

#[test]
fn a_stored_ticket_that_contradicts_itself_is_refused() {
    let mut ticket = with_status(TicketType::Debt, TicketStatus::WontDo);
    assert!(ticket.validate().is_err());
    ticket.dismissal = Some(Dismissal {
        by: Role::Coder,
        at: at(2_000),
        reason: "why".to_owned(),
    });
    assert!(ticket.validate().is_err());
    let mut open = by_human(TicketType::Debt);
    open.dismissal = Some(Dismissal {
        by: HUMAN,
        at: at(2_000),
        reason: "why".to_owned(),
    });
    assert!(open.validate().is_err());
    let mut linked = by_human(TicketType::Task);
    linked.base.links = vec![NoteLink::Entity(EntityId::Ticket(tkt(TicketType::Task)))];
    assert!(linked.validate().is_err());
}

#[test]
fn the_triage_and_the_policy_may_pass_the_gate_the_human_passes() {
    for ticket_type in TicketType::ALL {
        for role in [Role::Triage, Role::Policy] {
            let accepted = in_triage(ticket_type).apply(&accept(role)).unwrap();
            assert_eq!(accepted.status, TicketStatus::Backlog, "{role}");
            assert_eq!(accepted.validate(), Ok(()));
            let dismissed = in_triage(ticket_type)
                .apply(&wont_do(role, "duplicate"))
                .unwrap();
            assert_eq!(dismissed.status, TicketStatus::WontDo, "{role}");
            assert_eq!(dismissed.validate(), Ok(()));
        }
    }
}

#[test]
fn a_stored_ticket_dismissed_by_the_triage_or_the_policy_reads_back() {
    let ticket = in_triage(TicketType::Debt)
        .apply(&wont_do(Role::Triage, "duplicate"))
        .unwrap();
    let text = serde_json::to_string(&ticket).unwrap();
    let back: Ticket = serde_json::from_str(&text).unwrap();
    assert_eq!(back, ticket);
}

#[test]
fn only_the_human_the_triage_and_the_policy_are_asked_to_pass_the_gate() {
    for ticket_type in TicketType::ALL {
        for role in REFUSED {
            let record = Record::Event(accept(role));
            assert!(
                <Ticket as Stored>::refused_for(&record, role).is_some(),
                "{role}"
            );
        }
        for role in [HUMAN, Role::Triage, Role::Policy] {
            let record = Record::Event(accept(role));
            assert!(
                <Ticket as Stored>::refused_for(&record, role).is_none(),
                "{ticket_type} {role}"
            );
        }
    }
}

fn recommend(by: Role, advice: Advice) -> TicketEvent {
    TicketEvent::Recommended {
        by,
        at: at(1_500),
        advice,
    }
}

fn accept_as(priority: Priority) -> Advice {
    Advice::Accept { priority }
}

#[test]
fn the_triage_recommends_on_a_ticket_in_triage_and_the_latest_one_stands() {
    for ticket_type in TicketType::ALL {
        let ticket = in_triage(ticket_type);
        let first = ticket
            .apply(&recommend(Role::Triage, accept_as(Priority::Low)))
            .unwrap();
        let again = first
            .apply(&recommend(
                Role::Triage,
                Advice::WontDo {
                    reason: "out of scope".to_owned(),
                },
            ))
            .unwrap();
        let held = again.recommendation.as_ref().unwrap();
        assert_eq!(held.by, Role::Triage);
        assert_eq!(held.at, at(1_500));
        assert!(
            matches!(held.advice, Advice::WontDo { .. }),
            "{ticket_type}"
        );
        // Recommending changes nothing else.
        assert_eq!(again.status, TicketStatus::Triage);
        assert_eq!(again.priority, ticket.priority);
    }
}

#[test]
fn only_the_triage_recommends_and_only_from_triage() {
    let ticket = in_triage(TicketType::Bug);
    for role in [
        Role::Author,
        Role::Coder,
        Role::Reviewer,
        Role::Fixer,
        Role::Policy,
        HUMAN,
    ] {
        let refused = ticket.apply(&recommend(role, accept_as(Priority::Low)));
        assert!(matches!(refused, Err(Refusal::NoteRole { .. })), "{role}");
    }
    for status in [
        TicketStatus::Backlog,
        TicketStatus::WontDo,
        TicketStatus::Done,
    ] {
        let refused = with_status(TicketType::Bug, status)
            .apply(&recommend(Role::Triage, accept_as(Priority::Low)));
        assert!(
            matches!(refused, Err(Refusal::NoteNotIn { .. })),
            "{status}"
        );
    }
}

#[test]
fn a_recommendation_is_well_formed() {
    let ticket = in_triage(TicketType::Bug);
    let blank = ticket.apply(&recommend(
        Role::Triage,
        Advice::WontDo {
            reason: "  ".to_owned(),
        },
    ));
    assert!(matches!(blank, Err(Refusal::NoteReason { .. })));
    let itself = ticket.apply(&recommend(
        Role::Triage,
        Advice::Duplicate {
            of: tkt(TicketType::Bug),
        },
    ));
    assert!(matches!(itself, Err(Refusal::TicketAdvice { .. })));
    // A duplicate is of a ticket of the same type, nothing else is merged (DEC-0114).
    let other_type = ticket.apply(&recommend(
        Role::Triage,
        Advice::Duplicate {
            of: TicketId::new(TicketType::Debt, 2),
        },
    ));
    assert!(matches!(other_type, Err(Refusal::TicketAdvice { .. })));
}

#[test]
fn passing_an_accept_recommendation_sets_its_priority_and_clears_it() {
    let recommended = in_triage(TicketType::Task)
        .apply(&recommend(Role::Triage, accept_as(Priority::Low)))
        .unwrap();
    let passed = recommended.apply(&accept(Role::Policy)).unwrap();
    assert_eq!(passed.status, TicketStatus::Backlog);
    assert_eq!(passed.priority, Priority::Low);
    assert_eq!(passed.recommendation, None);
    // The human's own accept keeps the priority the ticket has.
    let by_human = recommended.apply(&accept(HUMAN)).unwrap();
    assert_eq!(by_human.priority, Priority::High);
    assert_eq!(by_human.recommendation, None);
}

#[test]
fn a_duplicate_passes_to_wont_do_linked_to_the_other_ticket() {
    let of = TicketId::new(TicketType::Bug, 2);
    let recommended = in_triage(TicketType::Bug)
        .apply(&recommend(Role::Triage, Advice::Duplicate { of }))
        .unwrap();
    let event = TicketEvent::Duplicated {
        by: Role::Policy,
        at: at(2_000),
        of,
    };
    for role in REFUSED {
        let refused = recommended.apply(&TicketEvent::Duplicated {
            by: role,
            at: at(2_000),
            of,
        });
        assert!(matches!(refused, Err(Refusal::NoteRole { .. })), "{role}");
    }
    let passed = recommended.apply(&event).unwrap();
    assert_eq!(passed.status, TicketStatus::WontDo);
    assert_eq!(passed.duplicate_of, Some(of));
    assert_eq!(passed.recommendation, None);
    let dismissal = passed.dismissal.as_ref().unwrap();
    assert_eq!(dismissal.by, Role::Policy);
    assert!(dismissal.reason.contains(&of.to_string()), "{dismissal:?}");
    assert!(passed.validate().is_ok());
}

#[test]
fn a_stored_ticket_with_the_new_fields_round_trips_and_an_old_one_reads_back() {
    let recommended = in_triage(TicketType::Debt)
        .apply(&recommend(Role::Triage, accept_as(Priority::Medium)))
        .unwrap();
    let text = serde_json::to_string(&recommended).unwrap();
    assert_eq!(serde_json::from_str::<Ticket>(&text).unwrap(), recommended);
    let plain = serde_json::to_value(in_triage(TicketType::Debt)).unwrap();
    let mut old = plain.clone();
    for key in ["recommendation", "refused", "duplicate_of"] {
        old.as_object_mut().unwrap().remove(key);
    }
    assert_eq!(
        serde_json::from_value::<Ticket>(old).unwrap(),
        in_triage(TicketType::Debt)
    );
}

#[test]
fn the_stored_rules_refuse_the_new_events_to_the_wrong_roles() {
    let advice = accept_as(Priority::Low);
    let recommend_record = Record::Event(recommend(Role::Triage, advice));
    assert!(Ticket::refused_for(&recommend_record, Role::Triage).is_none());
    for role in [Role::Coder, Role::Policy, HUMAN] {
        assert!(
            Ticket::refused_for(&recommend_record, role).is_some(),
            "{role}"
        );
    }
    let refuse = Record::Event(TicketEvent::Refused {
        by: HUMAN,
        at: at(2_000),
    });
    assert!(Ticket::refused_for(&refuse, HUMAN).is_none());
    assert!(Ticket::refused_for(&refuse, Role::Triage).is_some());
    let duplicate = Record::Event(TicketEvent::Duplicated {
        by: Role::Policy,
        at: at(2_000),
        of: TicketId::new(TicketType::Bug, 2),
    });
    assert!(Ticket::refused_for(&duplicate, Role::Policy).is_none());
    assert!(Ticket::refused_for(&duplicate, Role::Coder).is_some());
}

#[test]
fn the_human_refuses_a_recommendation_and_it_is_not_made_again() {
    let advice = accept_as(Priority::Urgent);
    let recommended = in_triage(TicketType::Task)
        .apply(&recommend(Role::Triage, advice.clone()))
        .unwrap();
    for role in [Role::Triage, Role::Policy, Role::Coder] {
        let refused = recommended.apply(&TicketEvent::Refused {
            by: role,
            at: at(1_600),
        });
        assert!(matches!(refused, Err(Refusal::NoteRole { .. })), "{role}");
    }
    let refused = recommended
        .apply(&TicketEvent::Refused {
            by: HUMAN,
            at: at(1_600),
        })
        .unwrap();
    assert_eq!(refused.recommendation, None);
    assert_eq!(refused.refused, std::slice::from_ref(&advice));
    assert_eq!(refused.status, TicketStatus::Triage);
    let again = refused.apply(&recommend(Role::Triage, advice));
    assert!(matches!(again, Err(Refusal::TicketAdvice { .. })));
    // Another action, or the same kind with another priority, is a new recommendation.
    assert!(
        refused
            .apply(&recommend(Role::Triage, accept_as(Priority::Low)))
            .is_ok()
    );
    // There is nothing to refuse without one.
    let none = refused.apply(&TicketEvent::Refused {
        by: HUMAN,
        at: at(1_700),
    });
    assert!(matches!(none, Err(Refusal::TicketAdvice { .. })));
}

// MIS-0209: a request a pitch answers goes to shaping, and to planned once the pitch is bet.

fn shaping_event() -> TicketEvent {
    TicketEvent::Shaping {
        pitch: crate::id::PitchId::new(1),
        at: at(2_500),
    }
}

fn bet_event() -> TicketEvent {
    TicketEvent::Bet {
        pitch: crate::id::PitchId::new(1),
        delivery: crate::id::DeliveryId::new(2),
        at: at(3_500),
    }
}

#[test]
fn a_backlog_ticket_goes_to_shaping_and_a_shaping_one_to_planned() {
    let ticket = with_status(TicketType::Request, TicketStatus::Backlog);
    let shaping = ticket.apply(&shaping_event()).unwrap();
    assert_eq!(shaping.status, TicketStatus::Shaping);
    let planned = shaping.apply(&bet_event()).unwrap();
    assert_eq!(planned.status, TicketStatus::Planned);
}

#[test]
fn only_the_expected_status_takes_these_moves() {
    for status in TicketStatus::ALL {
        let into = with_status(TicketType::Request, status).apply(&shaping_event());
        assert_eq!(into.is_ok(), status == TicketStatus::Backlog, "{status}");
        let out = with_status(TicketType::Request, status).apply(&bet_event());
        assert_eq!(out.is_ok(), status == TicketStatus::Shaping, "{status}");
    }
}

#[test]
fn a_pitch_move_is_never_written_by_hand() {
    for role in Role::ALL {
        for event in [shaping_event(), bet_event()] {
            assert!(
                <Ticket as Stored>::refused_for(&Record::Event(event), role).is_some(),
                "{role}"
            );
        }
    }
}

#[test]
fn a_shaping_ticket_goes_back_to_the_backlog_when_its_pitch_is_dropped() {
    let event = TicketEvent::Unshaped {
        pitch: crate::id::PitchId::new(1),
        at: at(2_600),
    };
    for status in TicketStatus::ALL {
        let moved = with_status(TicketType::Request, status).apply(&event);
        assert_eq!(moved.is_ok(), status == TicketStatus::Shaping, "{status}");
    }
    for role in Role::ALL {
        assert!(<Ticket as Stored>::refused_for(&Record::Event(event.clone()), role).is_some());
    }
}
