//! MIS-0022 milestone 1: the question entity, its fields, its answer and its state.

use super::*;
use crate::flow::{parse_state, state_names};
use crate::id::{EntityId, EntityKind, NumberedId, next};
use crate::role::HumanForm;

const ASKED: u64 = 1_000_000;

const AGENTS: [Role; 4] = [Role::Author, Role::Coder, Role::Reviewer, Role::Fixer];

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn qst() -> QuestionId {
    QuestionId::new(1)
}

fn options(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

fn asked_by(role: Role, text: &str, options: Vec<String>) -> Result<Question, QuestionError> {
    Question::ask(
        qst(),
        MissionId::new(7),
        SessionId::new(3),
        role,
        text,
        options,
        at(ASKED),
    )
}

fn asked(text: &str, options: Vec<String>) -> Result<Question, QuestionError> {
    asked_by(Role::Coder, text, options)
}

fn open() -> Question {
    asked("Keep the old flag?", options(&["yes", "no"])).unwrap()
}

fn answered(seconds: u64, text: &str) -> QuestionEvent {
    QuestionEvent::Answered {
        at: at(seconds),
        text: text.to_owned(),
    }
}

#[test]
fn the_question_kind_has_its_prefix_and_name() {
    assert_eq!(EntityKind::Question.prefix(), "QST");
    assert_eq!(EntityKind::Question.as_str(), "question");
    assert!(EntityKind::ALL.contains(&EntityKind::Question));
    assert_eq!(
        "QST-0004".parse::<EntityId>().unwrap(),
        EntityId::Question(QuestionId::new(4))
    );
    assert_eq!(
        "QST-0004".parse::<EntityId>().unwrap().kind(),
        EntityKind::Question
    );
}

#[test]
fn question_ids_parse_like_the_others() {
    assert_eq!(
        "QST-0012".parse::<QuestionId>().unwrap(),
        QuestionId::new(12)
    );
    assert_eq!(QuestionId::new(12).to_string(), "QST-0012");
    assert_eq!(QuestionId::new(12_345).to_string(), "QST-12345");
    for bad in [
        "QST-012",
        "QST-0000",
        "QST-00012",
        "qst-0001",
        "SES-0001",
        "QST0001",
    ] {
        assert!(bad.parse::<QuestionId>().is_err(), "{bad}");
    }
    assert!("QST-0001".parse::<SessionId>().is_err());
    assert_eq!(next::<QuestionId>(None).unwrap(), QuestionId::new(1));
    assert_eq!(next(Some(QuestionId::new(9))).unwrap(), QuestionId::new(10));
    assert_eq!(<QuestionId as NumberedId>::KIND, EntityKind::Question);
}

#[test]
fn a_question_is_asked_by_each_agent_role() {
    for role in AGENTS {
        let question = asked_by(role, "Which name?", Vec::new()).unwrap();
        assert_eq!(question.id, qst());
        assert_eq!(question.mission, MissionId::new(7));
        assert_eq!(question.session, SessionId::new(3));
        assert_eq!(question.role, role);
        assert_eq!(question.text, "Which name?");
        assert!(question.options.is_empty());
        assert_eq!(question.asked_at, at(ASKED));
        assert_eq!(question.answer, None);
        assert_eq!(question.validate(), Ok(()));
    }
}

#[test]
fn a_human_does_not_ask() {
    for form in [HumanForm::Terminal, HumanForm::Mcp] {
        let role = Role::Human(form);
        assert_eq!(
            asked_by(role, "Which name?", Vec::new()),
            Err(QuestionError::NotAnAgent { role })
        );
        assert_eq!(
            Question::check(role, "Which name?", &[]),
            Err(QuestionError::NotAnAgent { role })
        );
    }
}

#[test]
fn text_of_one_or_more_lines_is_accepted() {
    for text in ["One line?", "First line.\nSecond line?", "  padded  "] {
        let question = asked(text, Vec::new()).unwrap();
        assert_eq!(question.text, text);
    }
    assert_eq!(
        asked("First line.\nSecond line?", Vec::new())
            .unwrap()
            .first_line(),
        "First line."
    );
}

#[test]
fn blank_text_is_refused() {
    for text in ["", " ", "\n", " \n\t\n "] {
        assert_eq!(
            asked(text, Vec::new()),
            Err(QuestionError::BlankText),
            "{text:?}"
        );
    }
}

#[test]
fn zero_to_nine_options_are_accepted() {
    let nine: Vec<String> = (1..=9).map(|n| format!("option {n}")).collect();
    for count in 0..=9 {
        let question = asked("Which?", nine[..count].to_vec()).unwrap();
        assert_eq!(question.options.len(), count);
    }
}

#[test]
fn ten_options_are_refused() {
    let ten: Vec<String> = (1..=10).map(|n| format!("option {n}")).collect();
    assert_eq!(
        asked("Which?", ten),
        Err(QuestionError::TooManyOptions { count: 10 })
    );
}

#[test]
fn a_blank_option_is_refused() {
    for blank in ["", "   ", "\t"] {
        assert_eq!(
            asked("Which?", options(&["yes", blank])),
            Err(QuestionError::BlankOption { position: 2 }),
            "{blank:?}"
        );
    }
}

#[test]
fn an_option_with_a_line_break_is_refused() {
    for broken in ["yes\nno", "yes\r\nno", "yes\r", "\nyes"] {
        assert_eq!(
            asked("Which?", options(&[broken])),
            Err(QuestionError::MultilineOption { position: 1 }),
            "{broken:?}"
        );
    }
}

#[test]
fn two_equal_options_are_refused() {
    assert_eq!(
        asked("Which?", options(&["yes", "yes"])),
        Err(QuestionError::SameOptions {
            first: 1,
            second: 2
        })
    );
    assert_eq!(
        asked("Which?", options(&["a", "b", "c", "b"])),
        Err(QuestionError::SameOptions {
            first: 2,
            second: 4
        })
    );
}

#[test]
fn an_answer_is_accepted() {
    for seconds in [ASKED, ASKED + 60] {
        let after = open().apply(&answered(seconds, "yes")).unwrap();
        assert_eq!(
            after.answer,
            Some(Answer {
                text: "yes".to_owned(),
                at: at(seconds)
            })
        );
        assert_eq!(after.validate(), Ok(()));
        let mut expected = open();
        expected.answer = after.answer.clone();
        assert_eq!(after, expected);
    }
}

#[test]
fn a_second_answer_is_refused() {
    let first = open().apply(&answered(ASKED + 60, "yes")).unwrap();
    for event in [answered(ASKED + 120, "no"), answered(ASKED + 60, "yes")] {
        assert_eq!(
            first.apply(&event),
            Err(Refusal::QuestionAnswered {
                question: qst(),
                at: at(ASKED + 60)
            })
        );
    }
}

#[test]
fn an_answer_before_the_question_is_refused() {
    assert_eq!(
        open().apply(&answered(ASKED - 1, "yes")),
        Err(Refusal::AnswerBeforeQuestion {
            question: qst(),
            at: at(ASKED - 1),
            asked: at(ASKED)
        })
    );
}

#[test]
fn a_blank_answer_is_refused() {
    for blank in ["", "  ", "\n"] {
        assert_eq!(
            open().apply(&answered(ASKED + 1, blank)),
            Err(Refusal::BlankAnswer { question: qst() }),
            "{blank:?}"
        );
    }
}

#[test]
fn each_state() {
    let question = open();
    assert_eq!(question.state(), QuestionState::Open);
    let question = question.apply(&answered(ASKED + 1, "no")).unwrap();
    assert_eq!(question.state(), QuestionState::Answered);
    assert_eq!(state_names(EntityKind::Question), ["open", "answered"]);
    for state in QuestionState::ALL {
        assert_eq!(
            parse_state(EntityKind::Question, state.as_str()),
            Ok(state.as_str())
        );
        assert_eq!(state.to_string(), state.as_str());
    }
    assert!(parse_state(EntityKind::Question, "closed").is_err());
}

#[test]
fn a_stored_question_that_no_ask_makes_is_invalid() {
    let question = qst();
    let mut human = open();
    human.role = Role::Human(HumanForm::Terminal);
    let mut blank = open();
    blank.text = " ".to_owned();
    let mut ten = open();
    ten.options = (1..=10).map(|n| n.to_string()).collect();
    let mut early = open();
    early.answer = Some(Answer {
        text: "yes".to_owned(),
        at: at(ASKED - 1),
    });
    let mut blank_answer = open();
    blank_answer.answer = Some(Answer {
        text: String::new(),
        at: at(ASKED + 1),
    });
    for (snapshot, issue) in [
        (
            human,
            SnapshotIssue::Question {
                question,
                error: QuestionError::NotAnAgent {
                    role: Role::Human(HumanForm::Terminal),
                },
            },
        ),
        (
            blank,
            SnapshotIssue::Question {
                question,
                error: QuestionError::BlankText,
            },
        ),
        (
            ten,
            SnapshotIssue::Question {
                question,
                error: QuestionError::TooManyOptions { count: 10 },
            },
        ),
        (early, SnapshotIssue::QuestionAnsweredBefore { question }),
        (
            blank_answer,
            SnapshotIssue::QuestionBlankAnswer { question },
        ),
    ] {
        assert_eq!(snapshot.validate(), Err(issue));
    }
}
