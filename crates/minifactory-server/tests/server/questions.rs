//! MIS-0191 milestone 2: the server judges the route of a question (DEC-0066). The author
//! alone answers from the record or declines, the human answers whenever, and nobody
//! assumes by hand.

use minifactory_model::{Answerer, QuestionEvent};
use minifactory_model::{
    HumanForm, MissionId, Question, QuestionId, QuestionState, Role, SessionId, Timestamp,
};
use minifactory_protocol::{Definition, Entity, Event};
use minifactory_server::judge;

const HUMAN: Role = Role::Human(HumanForm::Terminal);

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn open() -> Entity {
    let question = Question::ask(
        QuestionId::new(1),
        MissionId::new(1),
        SessionId::new(2),
        Role::Coder,
        "Keep the old flag?",
        Vec::new(),
        at(0),
    )
    .unwrap();
    judge::create(&Definition::Question(question), Role::Coder).unwrap()
}

fn from_record() -> Event {
    Event::Question(QuestionEvent::AnsweredFromRecord {
        at: at(5),
        text: "keep it".to_owned(),
        reference: "DEC-0017".to_owned(),
        destination: minifactory_model::Destination::Local,
    })
}

fn declined() -> Event {
    Event::Question(QuestionEvent::Declined {
        at: at(5),
        reason: "no record covers it".to_owned(),
    })
}

#[test]
fn only_the_author_answers_from_the_record_or_declines() {
    let entity = open();
    for role in [
        Role::Coder,
        Role::Reviewer,
        Role::Fixer,
        Role::Triage,
        HUMAN,
    ] {
        for event in [from_record(), declined()] {
            let error = judge::append(&entity, &event, role)
                .unwrap_err()
                .to_string();
            assert!(error.contains("by the author alone"), "{role}: {error}");
        }
    }
    let Entity::Question(answered) = judge::append(&entity, &from_record(), Role::Author).unwrap()
    else {
        panic!("not a question");
    };
    assert_eq!(answered.state(), QuestionState::Answered);
    let answer = answered.answer.unwrap();
    assert_eq!(answer.by, Answerer::Agent);
    assert_eq!(answer.reference.as_deref(), Some("DEC-0017"));
}

#[test]
fn a_declined_question_is_the_humans_and_the_author_cannot_answer_it_again() {
    let entity = open();
    let declined_entity = judge::append(&entity, &declined(), Role::Author).unwrap();
    assert!(judge::append(&declined_entity, &from_record(), Role::Author).is_err());
    let human = Event::Question(QuestionEvent::Answered {
        at: at(6),
        text: "yes".to_owned(),
        destination: minifactory_model::Destination::Local,
    });
    let Entity::Question(answered) = judge::append(&declined_entity, &human, HUMAN).unwrap() else {
        panic!("not a question");
    };
    assert_eq!(answered.answer.unwrap().by, Answerer::Human);
}

fn non_blocking() -> Entity {
    let question = Question::ask(
        QuestionId::new(1),
        MissionId::new(1),
        SessionId::new(2),
        Role::Coder,
        "Keep the old flag?",
        Vec::new(),
        at(0),
    )
    .unwrap();
    let question = Question {
        blocking: false,
        ..question
    }
    .assuming("keep it")
    .unwrap();
    judge::create(&Definition::Question(question), Role::Coder).unwrap()
}

#[test]
fn no_role_assumes_a_question_by_hand() {
    let entity = non_blocking();
    let event = Event::Question(QuestionEvent::Assumed { at: at(9) });
    for role in [
        Role::Author,
        Role::Coder,
        Role::Reviewer,
        Role::Fixer,
        Role::Triage,
        HUMAN,
    ] {
        let error = judge::append(&entity, &event, role)
            .unwrap_err()
            .to_string();
        assert!(error.contains("policy alone"), "{role}: {error}");
    }
    let Entity::Question(assumed) = judge::append(&entity, &event, Role::Policy).unwrap() else {
        panic!("not a question");
    };
    assert_eq!(assumed.state(), QuestionState::Assumed);
    assert_eq!(assumed.answer.unwrap().by, Answerer::Nobody);
}

#[test]
fn a_blocking_question_cannot_be_assumed() {
    let event = Event::Question(QuestionEvent::Assumed { at: at(9) });
    assert!(judge::append(&open(), &event, Role::Policy).is_err());
}

#[test]
fn only_the_human_contradicts_and_only_an_assumption() {
    let assumed = judge::append(
        &non_blocking(),
        &Event::Question(QuestionEvent::Assumed { at: at(9) }),
        Role::Policy,
    )
    .unwrap();
    let event = Event::Question(QuestionEvent::Contradicted {
        at: at(20),
        text: "drop it".to_owned(),
    });
    for role in [Role::Author, Role::Coder, Role::Triage] {
        assert!(judge::append(&assumed, &event, role).is_err(), "{role}");
    }
    let Entity::Question(contradicted) = judge::append(&assumed, &event, HUMAN).unwrap() else {
        panic!("not a question");
    };
    assert_eq!(contradicted.answer.unwrap().by, Answerer::Human);
    assert_eq!(contradicted.superseded.unwrap().by, Answerer::Nobody);
    // An answered question is not contradicted.
    let answered = judge::append(
        &open(),
        &Event::Question(QuestionEvent::Answered {
            at: at(5),
            text: "yes".to_owned(),
            destination: minifactory_model::Destination::Local,
        }),
        HUMAN,
    )
    .unwrap();
    assert!(judge::append(&answered, &event, HUMAN).is_err());
}
