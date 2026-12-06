//! MIS-0020 milestone 1: the session entity, its events and its computed state.

use super::*;
use crate::flow::{parse_state, state_names};
use crate::id::{EntityId, EntityKind, NumberedId, next};
use crate::role::HumanForm;

const INTERVAL: u64 = 300;
const START: u64 = 1_000_000;
/// The first second a session started at `START` is stale.
const STALE: u64 = START + 3 * INTERVAL;

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn ses() -> SessionId {
    SessionId::new(1)
}

fn started() -> Session {
    Session::start(
        ses(),
        MissionId::new(7),
        Role::Coder,
        "laptop",
        at(START),
        INTERVAL,
    )
    .unwrap()
}

fn heartbeat(seconds: u64) -> SessionEvent {
    SessionEvent::Heartbeat { at: at(seconds) }
}

fn ended(seconds: u64) -> SessionEvent {
    SessionEvent::Ended {
        at: at(seconds),
        how: Ending::Exited { code: 0 },
    }
}

fn lost(seconds: u64) -> SessionEvent {
    SessionEvent::Lost { at: at(seconds) }
}

#[test]
fn the_session_kind_has_its_prefix_and_name() {
    assert_eq!(EntityKind::Session.prefix(), "SES");
    assert_eq!(EntityKind::Session.as_str(), "session");
    assert!(EntityKind::ALL.contains(&EntityKind::Session));
    assert_eq!(
        "SES-0004".parse::<EntityId>().unwrap(),
        EntityId::Session(SessionId::new(4))
    );
    assert_eq!(
        "SES-0004".parse::<EntityId>().unwrap().kind(),
        EntityKind::Session
    );
}

#[test]
fn session_ids_parse_like_the_others() {
    assert_eq!("SES-0012".parse::<SessionId>().unwrap(), SessionId::new(12));
    assert_eq!(SessionId::new(12).to_string(), "SES-0012");
    assert_eq!(SessionId::new(12_345).to_string(), "SES-12345");
    for bad in [
        "SES-012",
        "SES-0000",
        "SES-00012",
        "ses-0001",
        "DRV-0001",
        "SES0001",
    ] {
        assert!(bad.parse::<SessionId>().is_err(), "{bad}");
    }
    assert!("SES-0001".parse::<crate::id::DriveId>().is_err());
    assert_eq!(next::<SessionId>(None).unwrap(), SessionId::new(1));
    assert_eq!(next(Some(SessionId::new(9))).unwrap(), SessionId::new(10));
    assert_eq!(<SessionId as NumberedId>::KIND, EntityKind::Session);
}

#[test]
fn the_session_states_are_named_for_filters() {
    assert_eq!(
        state_names(EntityKind::Session),
        &["running", "stale", "ended", "lost"]
    );
    for state in SessionState::ALL {
        assert_eq!(
            parse_state(EntityKind::Session, state.as_str()).unwrap(),
            state.as_str()
        );
    }
    assert!(parse_state(EntityKind::Session, "done").is_err());
}

#[test]
fn a_session_starts_running_for_each_agent_role() {
    for role in [Role::Author, Role::Coder, Role::Reviewer, Role::Fixer] {
        let session = Session::start(
            ses(),
            MissionId::new(7),
            role,
            "laptop",
            at(START),
            INTERVAL,
        )
        .unwrap();
        assert_eq!(session.role, role);
        assert_eq!(session.mission, Some(MissionId::new(7)));
        assert_eq!(session.host, "laptop");
        assert_eq!(session.started_at, at(START));
        assert_eq!(session.interval_seconds, INTERVAL);
        assert_eq!(session.last_heartbeat, at(START));
        assert_eq!(session.end, None);
        assert_eq!(session.validate(), Ok(()));
        assert_eq!(session.state(at(START)), SessionState::Running);
    }
}

#[test]
fn a_human_cannot_start_a_session() {
    {
        let role = Role::Human(HumanForm::Terminal);
        assert_eq!(
            Session::start(
                ses(),
                MissionId::new(7),
                role,
                "laptop",
                at(START),
                INTERVAL
            ),
            Err(SessionError::NotAnAgent { role })
        );
    }
}

#[test]
fn a_session_needs_an_interval() {
    assert_eq!(
        Session::start(
            ses(),
            MissionId::new(7),
            Role::Coder,
            "laptop",
            at(START),
            0
        ),
        Err(SessionError::ZeroInterval)
    );
}

#[test]
fn a_stored_session_that_no_start_makes_is_invalid() {
    {
        let role = Role::Human(HumanForm::Terminal);
        let session = Session { role, ..started() };
        assert_eq!(
            session.validate(),
            Err(SnapshotIssue::SessionNotAnAgent {
                session: ses(),
                role
            })
        );
    }
    let zero = Session {
        interval_seconds: 0,
        ..started()
    };
    assert_eq!(
        zero.validate(),
        Err(SnapshotIssue::SessionZeroInterval { session: ses() })
    );
    let before_start = Session {
        last_heartbeat: at(START - 1),
        ..started()
    };
    assert_eq!(
        before_start.validate(),
        Err(SnapshotIssue::SessionBackwards { session: ses() })
    );
    let end_before_heartbeat = Session {
        last_heartbeat: at(START + 10),
        end: Some(SessionEnd::Lost { at: at(START + 9) }),
        ..started()
    };
    assert_eq!(
        end_before_heartbeat.validate(),
        Err(SnapshotIssue::SessionBackwards { session: ses() })
    );
}

#[test]
fn heartbeats_move_the_last_heartbeat() {
    let session = started()
        .replay(&[heartbeat(START + 300), heartbeat(START + 600)])
        .unwrap();
    assert_eq!(session.last_heartbeat, at(START + 600));
    assert_eq!(session.started_at, at(START));
    assert_eq!(session.end, None);
    // Two writes in the same second are not out of order.
    let again = session.apply(&heartbeat(START + 600)).unwrap();
    assert_eq!(again.last_heartbeat, at(START + 600));
}

#[test]
fn a_heartbeat_earlier_than_the_last_is_refused() {
    let session = started().apply(&heartbeat(START + 600)).unwrap();
    assert_eq!(
        session.apply(&heartbeat(START + 599)),
        Err(Refusal::SessionBackwards {
            session: ses(),
            at: at(START + 599),
            last: at(START + 600),
        })
    );
    assert_eq!(
        started().apply(&heartbeat(START - 1)),
        Err(Refusal::SessionBackwards {
            session: ses(),
            at: at(START - 1),
            last: at(START),
        })
    );
}

#[test]
fn ended_is_accepted_each_way() {
    for how in [
        Ending::Exited { code: 0 },
        Ending::Exited { code: 3 },
        Ending::Exited { code: -1 },
        Ending::TimedOut,
        Ending::Interrupted,
    ] {
        let session = started()
            .replay(&[
                heartbeat(START + 300),
                SessionEvent::Ended {
                    at: at(START + 400),
                    how,
                },
            ])
            .unwrap();
        assert_eq!(
            session.end,
            Some(SessionEnd::Ended {
                at: at(START + 400),
                how
            })
        );
        assert_eq!(session.last_heartbeat, at(START + 300));
        assert_eq!(session.validate(), Ok(()));
    }
}

#[test]
fn lost_is_accepted() {
    let session = started().apply(&lost(START + 5_000)).unwrap();
    assert_eq!(
        session.end,
        Some(SessionEnd::Lost {
            at: at(START + 5_000)
        })
    );
    assert_eq!(session.validate(), Ok(()));
}

#[test]
fn a_heartbeat_after_an_end_is_refused() {
    for end in [ended(START + 10), lost(STALE)] {
        let over = started().apply(&end).unwrap();
        assert_eq!(
            over.apply(&heartbeat(START + 20)),
            Err(Refusal::SessionOver { session: ses() })
        );
    }
}

#[test]
fn an_end_after_an_end_is_refused() {
    for first in [ended(START + 10), lost(STALE)] {
        for second in [ended(START + 20), lost(START + 20)] {
            let over = started().apply(&first).unwrap();
            assert_eq!(
                over.apply(&second),
                Err(Refusal::SessionOver { session: ses() }),
                "{first:?} then {second:?}"
            );
        }
    }
}

#[test]
fn an_end_before_the_last_heartbeat_is_refused() {
    let session = started().apply(&heartbeat(START + 600)).unwrap();
    for end in [ended(START + 599), lost(START + 599)] {
        assert_eq!(
            session.apply(&end),
            Err(Refusal::SessionBackwards {
                session: ses(),
                at: at(START + 599),
                last: at(START + 600),
            })
        );
    }
    // Before the start itself.
    for end in [ended(START - 1), lost(START - 1)] {
        assert_eq!(
            started().apply(&end),
            Err(Refusal::SessionBackwards {
                session: ses(),
                at: at(START - 1),
                last: at(START),
            })
        );
    }
}

#[test]
fn the_state_is_running_until_three_intervals_without_a_heartbeat() {
    let session = started().apply(&heartbeat(START + 600)).unwrap();
    let last = START + 600;
    let three = 3 * INTERVAL;
    assert_eq!(session.state(at(last)), SessionState::Running);
    assert_eq!(session.state(at(last + three - 1)), SessionState::Running);
    assert_eq!(session.state(at(last + three)), SessionState::Stale);
    assert_eq!(session.state(at(last + three + 1)), SessionState::Stale);
    assert_eq!(session.state(at(last + 100 * three)), SessionState::Stale);
}

#[test]
fn the_state_follows_the_interval_of_the_session() {
    let session =
        Session::start(ses(), MissionId::new(7), Role::Coder, "ci", at(START), 60).unwrap();
    assert_eq!(session.state(at(START + 179)), SessionState::Running);
    assert_eq!(session.state(at(START + 180)), SessionState::Stale);
}

#[test]
fn a_reader_clock_behind_the_last_heartbeat_sees_a_running_session() {
    let session = started().apply(&heartbeat(START + 600)).unwrap();
    assert_eq!(session.state(at(START)), SessionState::Running);
}

#[test]
fn an_ended_or_lost_session_keeps_its_state_whatever_the_time() {
    let over = started().apply(&ended(START + 10)).unwrap();
    let gone = started().apply(&lost(STALE)).unwrap();
    for now in [
        START,
        START + 10,
        START + 3 * INTERVAL - 1,
        START + 3 * INTERVAL,
        START + 1_000_000,
    ] {
        assert_eq!(over.state(at(now)), SessionState::Ended);
        assert_eq!(gone.state(at(now)), SessionState::Lost);
    }
}

#[test]
fn a_session_round_trips_through_json() {
    let session = started()
        .replay(&[
            heartbeat(START + 300),
            SessionEvent::Ended {
                at: at(START + 400),
                how: Ending::Exited { code: 2 },
            },
        ])
        .unwrap();
    let json = serde_json::to_value(&session).unwrap();
    assert_eq!(json["id"], "SES-0001");
    assert_eq!(json["mission"], "MIS-0007");
    assert_eq!(json["role"], "coder");
    assert_eq!(json["host"], "laptop");
    assert_eq!(json["started_at"], START);
    assert_eq!(json["interval_seconds"], INTERVAL);
    assert_eq!(json["last_heartbeat"], START + 300);
    let back: Session = serde_json::from_value(json).unwrap();
    assert_eq!(back, session);
    for event in [
        heartbeat(START),
        ended(START),
        lost(START),
        SessionEvent::Ended {
            at: at(START),
            how: Ending::TimedOut,
        },
        SessionEvent::Ended {
            at: at(START),
            how: Ending::Interrupted,
        },
    ] {
        let text = serde_json::to_string(&event).unwrap();
        assert_eq!(serde_json::from_str::<SessionEvent>(&text).unwrap(), event);
    }
}

// MIS-0025 milestone 1: the waiting end of DEC-0017.

fn waiting(seconds: u64) -> SessionEvent {
    SessionEvent::Ended {
        at: at(seconds),
        how: Ending::Waiting,
    }
}

#[test]
fn waiting_is_an_end_serialized_waiting() {
    assert_eq!(
        serde_json::to_value(Ending::Waiting).unwrap(),
        serde_json::json!("waiting")
    );
    assert_eq!(
        serde_json::from_value::<Ending>(serde_json::json!("waiting")).unwrap(),
        Ending::Waiting
    );
    let session = started().apply(&waiting(START + 10)).unwrap();
    assert_eq!(
        session.end,
        Some(SessionEnd::Ended {
            at: at(START + 10),
            how: Ending::Waiting
        })
    );
    assert_eq!(session.validate(), Ok(()));
    assert_eq!(session.state(at(START + 10_000)), SessionState::Ended);
}

#[test]
fn a_heartbeat_after_waiting_is_refused() {
    let session = started().apply(&waiting(START + 10)).unwrap();
    assert_eq!(
        session.apply(&heartbeat(START + 20)),
        Err(Refusal::SessionOver { session: ses() })
    );
    assert_eq!(
        session.apply(&ended(START + 20)),
        Err(Refusal::SessionOver { session: ses() })
    );
}

// MIS-0028: a launch `run` could not make or wait for is its own end.

#[test]
fn failed_is_an_end_serialized_failed() {
    assert_eq!(
        serde_json::to_value(Ending::Failed).unwrap(),
        serde_json::json!("failed")
    );
    assert_eq!(
        serde_json::from_value::<Ending>(serde_json::json!("failed")).unwrap(),
        Ending::Failed
    );
    let session = started()
        .apply(&SessionEvent::Ended {
            at: at(START + 10),
            how: Ending::Failed,
        })
        .unwrap();
    assert_eq!(
        session.end,
        Some(SessionEnd::Ended {
            at: at(START + 10),
            how: Ending::Failed
        })
    );
    assert_eq!(session.validate(), Ok(()));
    assert_eq!(session.state(at(START + 10_000)), SessionState::Ended);
}

// MIS-0044: a session still running by its own last heartbeat is not lost (NB-0080).

#[test]
fn lost_is_refused_while_the_session_is_running_and_accepted_when_it_turns_stale() {
    let session = started().apply(&heartbeat(START + 100)).unwrap();
    let stale = START + 100 + 3 * INTERVAL;
    assert_eq!(
        session.apply(&lost(stale - 1)),
        Err(Refusal::SessionRunning {
            session: ses(),
            at: at(stale - 1)
        })
    );
    assert_eq!(
        session.apply(&lost(stale)).unwrap().end,
        Some(SessionEnd::Lost { at: at(stale) })
    );
    assert_eq!(
        started().apply(&lost(START)),
        Err(Refusal::SessionRunning {
            session: ses(),
            at: at(START)
        })
    );
}

#[test]
fn an_end_that_the_session_wrote_itself_is_accepted_while_it_runs() {
    assert!(started().apply(&ended(START + 1)).is_ok());
}

#[test]
fn a_refused_lost_names_the_session_on_one_line() {
    let err = started().apply(&lost(START + 1)).unwrap_err();
    let text = err.to_string();
    assert!(text.contains("SES-0001"), "{text}");
    assert_eq!(text.lines().count(), 1);
}

// MIS-0044: a host is one line (NB-0078).

const CONTROLS: [&str; 4] = ["\t", "\n", "\r", "\u{85}"];

#[test]
fn a_host_with_a_control_character_is_refused_at_start_and_by_validate() {
    for control in CONTROLS {
        let host = format!("evil{control}SES-9999  running");
        assert_eq!(
            Session::start(
                ses(),
                MissionId::new(7),
                Role::Coder,
                host.as_str(),
                at(START),
                INTERVAL
            ),
            Err(SessionError::ControlInHost),
            "{control:?}"
        );
        let session = Session {
            host: host.clone(),
            ..started()
        };
        assert_eq!(
            session.validate(),
            Err(SnapshotIssue::ControlCharacter {
                entity: EntityId::Session(ses()),
                field: "host"
            }),
            "{control:?}"
        );
        let text = session.validate().unwrap_err().to_string();
        assert!(text.contains("SES-0001") && text.contains("host"), "{text}");
        assert!(!text.contains("evil"), "{text}");
        assert_eq!(text.lines().count(), 1);
    }
    let spaced = Session {
        host: "my laptop  2".to_owned(),
        ..started()
    };
    assert_eq!(spaced.validate(), Ok(()));
    assert!(
        Session::start(
            ses(),
            MissionId::new(7),
            Role::Coder,
            "my laptop",
            at(START),
            INTERVAL
        )
        .is_ok()
    );
}

mod agent_session {
    use super::*;

    const EARLIER: &str = "123e4567-e89b-42d3-a456-426614174000";

    fn id(text: &str) -> AgentSessionId {
        text.parse().unwrap()
    }

    #[test]
    fn a_random_id_is_a_version_4_uuid() {
        let made = AgentSessionId::from_random([0xff; 16]);
        assert_eq!(made.as_str(), "ffffffff-ffff-4fff-bfff-ffffffffffff");
        let zero = AgentSessionId::from_random([0; 16]);
        assert_eq!(zero.as_str(), "00000000-0000-4000-8000-000000000000");
        assert!(made.as_str().parse::<AgentSessionId>().is_ok());
    }

    #[test]
    fn only_a_lowercase_uuid_parses() {
        assert_eq!(id(EARLIER).to_string(), EARLIER);
        for bad in [
            "",
            "not-a-uuid",
            "123E4567-E89B-42D3-A456-426614174000",
            "123e4567e89b42d3a456426614174000",
            "123e4567-e89b-42d3-a456-42661417400",
            "123e4567-e89b-42d3-a456-42661417400g",
        ] {
            assert!(bad.parse::<AgentSessionId>().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_session_starts_without_agent_ids() {
        let session = started();
        assert_eq!(session.agent_session, None);
        assert_eq!(session.resumed, None);
    }

    #[test]
    fn a_session_keeps_its_agent_session_and_the_one_it_resumed() {
        let fresh = started().with_agent_session(id(EARLIER), None);
        assert_eq!(fresh.agent_session, Some(id(EARLIER)));
        assert_eq!(fresh.resumed, None);
        let resumed = started().with_agent_session(id(EARLIER), Some(id(EARLIER)));
        assert_eq!(resumed.resumed, Some(id(EARLIER)));
        assert!(resumed.validate().is_ok());
    }

    #[test]
    fn the_agent_ids_survive_a_round_trip() {
        let session = started().with_agent_session(id(EARLIER), Some(id(EARLIER)));
        let text = serde_json::to_string(&session).unwrap();
        assert!(text.contains(EARLIER));
        assert_eq!(serde_json::from_str::<Session>(&text).unwrap(), session);
    }

    #[test]
    fn a_session_stored_before_reads_back_without_them() {
        let old = serde_json::to_string(&started()).unwrap();
        assert!(!old.contains("agent_session"), "{old}");
        assert!(!old.contains("resumed"), "{old}");
        let read: Session = serde_json::from_str(&old).unwrap();
        assert_eq!(read.agent_session, None);
        assert_eq!(read.resumed, None);
    }

    #[test]
    fn a_stored_text_that_is_no_uuid_is_refused() {
        let session = started().with_agent_session(id(EARLIER), None);
        let text = serde_json::to_string(&session)
            .unwrap()
            .replace(EARLIER, "nonsense");
        assert!(serde_json::from_str::<Session>(&text).is_err());
    }
}

// MIS-0115 milestone 2: a session records the mission's round (NB-0222).
mod round {
    use super::*;

    #[test]
    fn a_session_starts_with_no_round_and_a_builder_sets_it() {
        assert_eq!(started().round, None);
        assert_eq!(triage_session().round, None);
        assert_eq!(started().with_round(2).round, Some(2));
        assert!(started().with_round(2).validate().is_ok());
    }

    #[test]
    fn a_round_survives_a_round_trip() {
        let session = started().with_round(3);
        let text = serde_json::to_string(&session).unwrap();
        assert!(text.contains("\"round\":3"), "{text}");
        assert_eq!(serde_json::from_str::<Session>(&text).unwrap(), session);
    }

    #[test]
    fn no_round_is_not_serialized_and_a_record_without_it_still_reads() {
        let text = serde_json::to_string(&started()).unwrap();
        assert!(!text.contains("round"), "{text}");
        let read: Session = serde_json::from_str(&text).unwrap();
        assert_eq!(read.round, None);
    }
}

// MIS-0091 milestone 1: a session bound to the project (DEC-0114).
fn triage_session() -> Session {
    Session::for_triage(ses(), "laptop", at(START), INTERVAL).unwrap()
}

#[test]
fn a_triage_session_has_no_mission_and_is_valid() {
    let session = triage_session();
    assert_eq!(session.role, Role::Triage);
    assert_eq!(session.mission, None);
    assert_eq!(session.host, "laptop");
    assert_eq!(session.last_heartbeat, at(START));
    assert_eq!(session.end, None);
    assert_eq!(session.validate(), Ok(()));
    assert_eq!(session.state(at(START)), SessionState::Running);
    assert_eq!(session.state(at(STALE)), SessionState::Stale);
}

#[test]
fn a_triage_session_does_not_write_a_mission_and_reads_back_equal() {
    let session = triage_session();
    let json = serde_json::to_value(&session).unwrap();
    assert!(json.get("mission").is_none(), "{json}");
    assert_eq!(json["role"], "triage");
    let back: Session = serde_json::from_value(json).unwrap();
    assert_eq!(back, session);
}

#[test]
fn start_refuses_the_triage() {
    assert_eq!(
        Session::start(
            ses(),
            MissionId::new(7),
            Role::Triage,
            "laptop",
            at(START),
            INTERVAL
        ),
        Err(SessionError::TriageHasNoMission)
    );
}

#[test]
fn for_triage_refuses_a_zero_interval_and_a_control_in_the_host() {
    assert_eq!(
        Session::for_triage(ses(), "laptop", at(START), 0),
        Err(SessionError::ZeroInterval)
    );
    assert_eq!(
        Session::for_triage(ses(), "lap\ntop", at(START), INTERVAL),
        Err(SessionError::ControlInHost)
    );
}

#[test]
fn a_stored_triage_session_with_a_mission_is_refused() {
    let mut session = triage_session();
    session.mission = Some(MissionId::new(7));
    assert_eq!(
        session.validate(),
        Err(SnapshotIssue::SessionTriageWithMission { session: ses() })
    );
}

#[test]
fn a_stored_session_of_each_other_agent_role_without_a_mission_is_refused() {
    for role in [Role::Author, Role::Coder, Role::Reviewer, Role::Fixer] {
        let mut session = started();
        session.role = role;
        session.mission = None;
        assert_eq!(
            session.validate(),
            Err(SnapshotIssue::SessionWithoutMission {
                session: ses(),
                role
            }),
            "{role}"
        );
    }
}

#[test]
fn a_snapshot_written_before_the_triage_reads_back_equal_and_writes_the_same_bytes() {
    // The text a `Session` serialized to before `mission` became optional.
    let before = concat!(
        r#"{"id":"SES-0001","mission":"MIS-0007","role":"coder","host":"laptop","#,
        r#""started_at":1000000,"interval_seconds":300,"last_heartbeat":1000300,"#,
        r#""end":{"ended":{"at":1000400,"how":{"exited":{"code":2}}}}}"#
    );
    let session: Session = serde_json::from_str(before).unwrap();
    assert_eq!(session.mission, Some(MissionId::new(7)));
    assert_eq!(session.validate(), Ok(()));
    assert_eq!(serde_json::to_string(&session).unwrap(), before);
}

#[test]
fn a_cost_is_recorded_while_the_session_runs_and_still_after_it_ended() {
    let cost = SessionCost {
        model: Some("claude-sonnet-5-5".to_owned()),
        input_tokens: 10,
        output_tokens: 5,
        cached_input_tokens: 100,
        cache_creation_tokens: 7,
        cost_micros_usd: 1_500,
    };
    let costed = SessionEvent::Costed {
        at: at(START + 20),
        cost: cost.clone(),
    };
    let session = started().replay(std::slice::from_ref(&costed)).unwrap();
    assert_eq!(session.cost, Some(cost.clone()));
    assert_eq!(session.last_heartbeat, at(START + 20));
    assert_eq!(started().cost, None);
    let ended = session
        .apply(&SessionEvent::Ended {
            at: at(START + 30),
            how: Ending::Exited { code: 0 },
        })
        .unwrap();
    // An agent that ended its own session leaves its cost to be recorded afterwards, and
    // the end keeps its time: the cost does not move the last heartbeat past it.
    let late = ended
        .apply(&SessionEvent::Costed {
            at: at(START + 40),
            cost: cost.clone(),
        })
        .unwrap();
    assert_eq!(late.cost, Some(cost));
    assert_eq!(late.end, ended.end);
    assert_eq!(late.last_heartbeat, ended.last_heartbeat);
    // Nothing else is written once a session is over.
    assert_eq!(
        ended.apply(&SessionEvent::Heartbeat { at: at(START + 40) }),
        Err(Refusal::SessionOver { session: ses() })
    );
}
