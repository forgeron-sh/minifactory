//! MIS-0251 milestone 1: what is due, and nothing twice.

use super::*;
use crate::progress::Snapshot;
use crate::{MissionId, SessionId};

const DAY: u64 = 86_400;
const NOW: u64 = 10 * DAY;

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn asked(number: u32, ago: u64, blocking: bool, assumption: bool) -> Question {
    let question = Question::ask(
        QuestionId::new(number),
        MissionId::new(1),
        SessionId::new(1),
        Role::Coder,
        "Keep the flag?",
        Vec::new(),
        at(NOW - ago),
    )
    .unwrap();
    let question = Question {
        blocking: false,
        ..question
    };
    let question = if assumption {
        question.assuming("keep it").unwrap()
    } else {
        question
    };
    Question {
        blocking,
        ..question
    }
}

fn settings() -> Settings {
    let mut settings = Settings::default();
    settings.flow.question_delay_days = 2;
    settings
}

fn assumed_at(write: &Due) -> QuestionEvent {
    match write {
        Due::AssumeQuestion { at, .. } => assumed(*at),
        Due::PassGate { .. } => unreachable!("no gate is open"),
    }
}

fn ids(due: &[Due]) -> Vec<QuestionId> {
    due.iter()
        .map(|due| match due {
            Due::AssumeQuestion { question, .. } => *question,
            Due::PassGate { .. } => unreachable!("no gate is open"),
        })
        .collect()
}

#[test]
fn only_the_questions_past_the_delay_are_due() {
    let questions = [
        asked(1, 3 * DAY, false, true),
        asked(2, DAY, false, true),
        asked(3, 3600, false, true),
    ];
    assert_eq!(
        ids(&due(&questions, &settings(), at(NOW))),
        [QuestionId::new(1)]
    );
    assert_eq!(
        ids(&due(&questions, &settings(), at(NOW + DAY))),
        [QuestionId::new(1), QuestionId::new(2)]
    );
}

#[test]
fn a_blocking_an_answered_and_a_declined_question_are_never_due() {
    let blocking = asked(1, 9 * DAY, true, true);
    let no_assumption = asked(2, 9 * DAY, false, false);
    let answered = asked(3, 9 * DAY, false, true)
        .apply(&QuestionEvent::Answered {
            at: at(NOW - DAY),
            text: "yes".to_owned(),
        })
        .unwrap();
    let declined = asked(4, 9 * DAY, false, true)
        .apply(&QuestionEvent::Declined {
            at: at(NOW - DAY),
            reason: "no record".to_owned(),
        })
        .unwrap();
    assert!(
        due(
            &[blocking, no_assumption, answered, declined],
            &settings(),
            at(NOW)
        )
        .is_empty()
    );
}

#[test]
fn applied_writes_are_not_due_again() {
    let mut questions = vec![asked(1, 3 * DAY, false, true)];
    let first = due(&questions, &settings(), at(NOW));
    assert_eq!(first.len(), 1);
    for write in &first {
        assert_eq!(write.actor(), Role::Policy);
        questions = questions
            .iter()
            .map(|question| question.apply(&assumed_at(write)).unwrap())
            .collect();
    }
    assert!(due(&questions, &settings(), at(NOW + 1)).is_empty());
}
