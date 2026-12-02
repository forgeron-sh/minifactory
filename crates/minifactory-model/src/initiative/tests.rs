//! MIS-0074 milestone 1: the initiative, its events and the state derived from its missions.

use super::*;
use crate::flow::{parse_state, state_names};
use crate::id::{EntityId, EntityKind, NumberedId, next};
use crate::progress::Timestamp;

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn ini() -> InitiativeId {
    InitiativeId::new(1)
}

fn mis(number: u32) -> MissionId {
    MissionId::new(number)
}

fn created() -> Initiative {
    Initiative::new(ini(), "Greetings", "Say hello.", at(1_000)).unwrap()
}

fn added(number: u32) -> InitiativeEvent {
    InitiativeEvent::MissionAdded {
        mission: mis(number),
    }
}

fn removed(number: u32) -> InitiativeEvent {
    InitiativeEvent::MissionRemoved {
        mission: mis(number),
    }
}

fn derived(states: &[MissionState]) -> (InitiativeState, InitiativeProgress) {
    Initiative::derive(states.iter().copied().map(Some))
}

fn state_of(states: &[MissionState]) -> InitiativeState {
    derived(states).0
}

#[test]
fn the_kind_has_its_prefix_its_id_and_its_state_names() {
    assert_eq!(EntityKind::Initiative.prefix(), "INI");
    assert_eq!(EntityKind::Initiative.as_str(), "initiative");
    assert!(EntityKind::ALL.contains(&EntityKind::Initiative));
    assert_eq!(<InitiativeId as NumberedId>::KIND, EntityKind::Initiative);
    assert_eq!(ini().to_string(), "INI-0001");
    assert_eq!(
        "INI-0004".parse::<EntityId>().unwrap(),
        EntityId::Initiative(InitiativeId::new(4))
    );
    assert_eq!(
        "INI-0004".parse::<EntityId>().unwrap().kind(),
        EntityKind::Initiative
    );
    assert!("INI-4".parse::<InitiativeId>().is_err());
    assert!("MIS-0004".parse::<InitiativeId>().is_err());
    assert_eq!(next::<InitiativeId>(None).unwrap(), ini());
    assert_eq!(
        state_names(EntityKind::Initiative),
        ["planned", "active", "done"]
    );
    for state in InitiativeState::ALL {
        assert_eq!(
            parse_state(EntityKind::Initiative, state.as_str()),
            Ok(state.as_str())
        );
    }
}

#[test]
fn a_new_initiative_holds_no_mission_and_refuses_a_bad_title() {
    let initiative = created();
    assert_eq!(initiative.title, "Greetings");
    assert_eq!(initiative.body, "Say hello.");
    assert_eq!(initiative.created_at, at(1_000));
    assert!(initiative.missions.is_empty());
    assert_eq!(initiative.validate(), Ok(()));
    for blank in ["", "   "] {
        assert_eq!(
            Initiative::new(ini(), blank, "", at(1)),
            Err(InitiativeError::BlankTitle)
        );
    }
    assert_eq!(
        Initiative::new(ini(), "two\nlines", "", at(1)),
        Err(InitiativeError::ControlInTitle)
    );
}

#[test]
fn the_events_give_the_set_of_missions_in_order() {
    let after = created()
        .replay(&[added(2), added(1), added(3), removed(1)])
        .unwrap();
    assert_eq!(after.missions, [mis(2), mis(3)]);
    // The rest of the record is what it was.
    assert_eq!(after.title, "Greetings");
    assert_eq!(after.created_at, at(1_000));
    // A mission removed can be added again, at the end.
    let again = after.apply(&added(1)).unwrap();
    assert_eq!(again.missions, [mis(2), mis(3), mis(1)]);
    assert_eq!(again.validate(), Ok(()));
}

#[test]
fn a_mission_added_twice_or_removed_while_absent_is_refused() {
    let one = created().apply(&added(1)).unwrap();
    assert_eq!(
        one.apply(&added(1)),
        Err(Refusal::InitiativeHoldsMission {
            initiative: ini(),
            mission: mis(1)
        })
    );
    assert_eq!(
        one.apply(&removed(2)),
        Err(Refusal::InitiativeLacksMission {
            initiative: ini(),
            mission: mis(2)
        })
    );
    assert_eq!(
        created().apply(&removed(1)),
        Err(Refusal::InitiativeLacksMission {
            initiative: ini(),
            mission: mis(1)
        })
    );
}

#[test]
fn a_snapshot_that_holds_a_mission_twice_or_a_blank_title_is_not_one_the_fold_makes() {
    let mut twice = created();
    twice.missions = vec![mis(1), mis(1)];
    assert_eq!(
        twice.validate(),
        Err(SnapshotIssue::InitiativeMissionTwice {
            initiative: ini(),
            mission: mis(1)
        })
    );
    let mut blank = created();
    blank.title = " ".to_owned();
    assert_eq!(
        blank.validate(),
        Err(SnapshotIssue::Initiative {
            initiative: ini(),
            error: InitiativeError::BlankTitle
        })
    );
}

#[test]
fn an_initiative_with_no_mission_is_planned() {
    assert_eq!(
        derived(&[]),
        (
            InitiativeState::Planned,
            InitiativeProgress { done: 0, total: 0 }
        )
    );
}

#[test]
fn an_initiative_of_draft_and_ready_missions_only_is_planned() {
    use MissionState::{Draft, Ready};
    assert_eq!(state_of(&[Draft]), InitiativeState::Planned);
    assert_eq!(state_of(&[Ready]), InitiativeState::Planned);
    assert_eq!(state_of(&[Draft, Ready, Draft]), InitiativeState::Planned);
}

#[test]
fn one_running_mission_makes_the_initiative_active() {
    assert_eq!(state_of(&[MissionState::Running]), InitiativeState::Active);
    assert_eq!(
        state_of(&[MissionState::Draft, MissionState::Running]),
        InitiativeState::Active
    );
}

#[test]
fn one_done_and_one_draft_is_active() {
    let (state, progress) = derived(&[MissionState::Done, MissionState::Draft]);
    assert_eq!(state, InitiativeState::Active);
    assert_eq!(progress, InitiativeProgress { done: 1, total: 2 });
    assert_eq!(progress.to_string(), "1/2");
}

#[test]
fn done_and_abandoned_missions_only_make_it_done() {
    use MissionState::{Abandoned, Done};
    assert_eq!(state_of(&[Done]), InitiativeState::Done);
    assert_eq!(state_of(&[Done, Done]), InitiativeState::Done);
    assert_eq!(state_of(&[Abandoned]), InitiativeState::Done);
    assert_eq!(state_of(&[Abandoned, Abandoned]), InitiativeState::Done);
    assert_eq!(state_of(&[Done, Abandoned]), InitiativeState::Done);
}

#[test]
fn every_other_state_of_a_mission_keeps_the_initiative_active() {
    for open in [
        MissionState::Running,
        MissionState::Review,
        MissionState::Problem,
        MissionState::Held,
    ] {
        assert_eq!(state_of(&[open]), InitiativeState::Active, "{open:?}");
        assert_eq!(
            state_of(&[MissionState::Done, open]),
            InitiativeState::Active,
            "{open:?}"
        );
    }
}

#[test]
fn the_progress_counts_abandoned_missions_in_the_total() {
    use MissionState::{Abandoned, Done, Draft};
    let (state, progress) = derived(&[Done, Done, Abandoned, Draft]);
    assert_eq!(progress, InitiativeProgress { done: 2, total: 4 });
    assert_eq!(progress.to_string(), "2/4");
    assert_eq!(state, InitiativeState::Active);
    assert_eq!(
        derived(&[Abandoned, Abandoned]).1,
        InitiativeProgress { done: 0, total: 2 }
    );
}

#[test]
fn a_mission_that_cannot_be_read_is_neither_unstarted_nor_finished() {
    let (state, progress) = Initiative::derive([None]);
    assert_eq!(state, InitiativeState::Active);
    assert_eq!(progress, InitiativeProgress { done: 0, total: 1 });
    assert_eq!(
        Initiative::derive([Some(MissionState::Done), None]).0,
        InitiativeState::Active
    );
    assert_eq!(
        Initiative::derive([Some(MissionState::Draft), None]).0,
        InitiativeState::Active
    );
}

#[test]
fn the_events_are_written_as_snake_case_variants() {
    assert_eq!(
        serde_json::to_value(added(3)).unwrap(),
        serde_json::json!({ "mission_added": { "mission": "MIS-0003" } })
    );
    assert_eq!(
        serde_json::to_value(removed(3)).unwrap(),
        serde_json::json!({ "mission_removed": { "mission": "MIS-0003" } })
    );
}
