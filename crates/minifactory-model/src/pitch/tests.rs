//! MIS-0209 milestone 1: the pitch, its states and what moves it.

use super::*;
use crate::role::{HumanForm, Role};
use crate::stored::{Record, Stored};
use crate::ticket::TicketType;

const HUMAN: Role = Role::Human(HumanForm::Terminal);

fn pit() -> PitchId {
    PitchId::new(1)
}

fn idea() -> Pitch {
    Pitch::new(
        pit(),
        "Offline notes",
        "Notes are lost without a network.",
        vec![ResearchId::new(2)],
        vec![TicketId::new(TicketType::Request, 3)],
        Some(InitiativeId::new(4)),
    )
    .unwrap()
}

fn shape() -> Shape {
    Shape {
        appetite: "two weeks".to_owned(),
        solution: "Queue writes locally and replay them.".to_owned(),
        rabbit_holes: "Conflicting edits.".to_owned(),
        no_gos: "No merge UI.".to_owned(),
        delta: "Notes work offline.".to_owned(),
    }
}

fn in_status(status: PitchStatus) -> Pitch {
    Pitch { status, ..idea() }
}

fn explored() -> PitchEvent {
    PitchEvent::Explored { pitch: pit() }
}

fn shaped() -> PitchEvent {
    PitchEvent::Shaped {
        pitch: pit(),
        shape: shape(),
    }
}

fn bet() -> PitchEvent {
    PitchEvent::Bet {
        pitch: pit(),
        decision: DecisionId::new(7),
        delivery: DeliveryId::new(9),
    }
}

fn dropped() -> PitchEvent {
    PitchEvent::Dropped {
        pitch: pit(),
        reason: "Not worth it now.".to_owned(),
    }
}

#[test]
fn a_new_pitch_is_an_idea_with_what_it_answers() {
    let pitch = idea();
    assert_eq!(pitch.status, PitchStatus::Idea);
    assert_eq!(pitch.bet, None);
    assert_eq!(pitch.tickets.len(), 1);
    assert_eq!(pitch.research.len(), 1);
    assert_eq!(pitch.initiative, Some(InitiativeId::new(4)));
}

#[test]
fn a_blank_title_or_problem_is_refused() {
    assert!(Pitch::new(pit(), " ", "P", vec![], vec![], None).is_err());
    assert!(Pitch::new(pit(), "T", " ", vec![], vec![], None).is_err());
}

#[test]
fn the_life_cycle_goes_idea_exploring_shaped_bet() {
    let pitch = idea().apply(&explored()).unwrap();
    assert_eq!(pitch.status, PitchStatus::Exploring);
    let pitch = pitch.apply(&shaped()).unwrap();
    assert_eq!(pitch.status, PitchStatus::Shaped);
    assert_eq!(pitch.solution, shape().solution);
    assert_eq!(pitch.appetite, "two weeks");
    let pitch = pitch.apply(&bet()).unwrap();
    assert_eq!(pitch.status, PitchStatus::Bet);
    assert_eq!(pitch.bet, Some(DecisionId::new(7)));
}

#[test]
fn only_a_shaped_pitch_is_bet() {
    for status in [
        PitchStatus::Idea,
        PitchStatus::Exploring,
        PitchStatus::Bet,
        PitchStatus::Dropped,
    ] {
        assert!(in_status(status).apply(&bet()).is_err(), "{status}");
    }
    assert!(in_status(PitchStatus::Shaped).apply(&bet()).is_ok());
}

#[test]
fn a_pitch_is_shaped_only_from_exploring_and_with_an_appetite_and_a_solution() {
    for status in [
        PitchStatus::Idea,
        PitchStatus::Shaped,
        PitchStatus::Bet,
        PitchStatus::Dropped,
    ] {
        assert!(in_status(status).apply(&shaped()).is_err(), "{status}");
    }
    let exploring = in_status(PitchStatus::Exploring);
    for blank in [
        Shape {
            appetite: " ".to_owned(),
            ..shape()
        },
        Shape {
            solution: String::new(),
            ..shape()
        },
    ] {
        let event = PitchEvent::Shaped {
            pitch: pit(),
            shape: blank,
        };
        assert!(exploring.apply(&event).is_err());
    }
}

#[test]
fn a_pitch_is_dropped_until_it_is_bet_with_a_reason() {
    for status in [
        PitchStatus::Idea,
        PitchStatus::Exploring,
        PitchStatus::Shaped,
    ] {
        let pitch = in_status(status).apply(&dropped()).unwrap();
        assert_eq!(pitch.status, PitchStatus::Dropped);
    }
    for status in [PitchStatus::Bet, PitchStatus::Dropped] {
        assert!(in_status(status).apply(&dropped()).is_err(), "{status}");
    }
    let blank = PitchEvent::Dropped {
        pitch: pit(),
        reason: " ".to_owned(),
    };
    assert!(idea().apply(&blank).is_err());
}

#[test]
fn an_event_of_another_pitch_is_refused() {
    let other = PitchEvent::Explored {
        pitch: PitchId::new(2),
    };
    assert!(idea().apply(&other).is_err());
}

#[test]
fn creating_ignores_the_status_and_the_bet_a_definition_claims() {
    let claimed = Pitch {
        status: PitchStatus::Shaped,
        bet: Some(DecisionId::new(1)),
        ..idea()
    };
    let made = Pitch::create(claimed);
    assert_eq!(made.status, PitchStatus::Idea);
    assert_eq!(made.bet, None);
}

#[test]
fn a_bet_is_never_written_by_a_command() {
    assert!(Pitch::refused_by_append(&Record::Event(bet())).is_some());
    assert!(Pitch::refused_by_append(&Record::Event(explored())).is_none());
    assert!(Pitch::refused_for(&Record::Event(dropped()), Role::Author).is_none());
    assert!(Pitch::refused_for(&Record::Event(dropped()), HUMAN).is_none());
}
