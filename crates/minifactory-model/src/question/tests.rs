//! MIS-0022 milestone 1: the question entity, its fields, its answer and its state.

use super::*;
use crate::flow::{parse_state, state_names};
use crate::id::DeliveryId;
use crate::id::{DecisionId, TicketId};
use crate::id::{DriveId, EntityId, EntityKind, NumberedId, next};
use crate::note::{NoteAuthor, NoteError, NoteLink, NoteScope, SessionPlace};
use crate::role::HumanForm;
use crate::stored::Record;
use crate::ticket::{TicketStatus, TicketType};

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
        destination: Destination::Local,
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
        assert_eq!(question.mission, Some(MissionId::new(7)));
        assert_eq!(question.session, Some(SessionId::new(3)));
        assert!(question.blocking);
        assert!(question.links.is_empty());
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
    {
        let role = Role::Human(HumanForm::Terminal);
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
                at: at(seconds),
                by: Answerer::Human,
                reference: None,
            })
        );
        assert_eq!(after.validate(), Ok(()));
        let mut expected = open();
        expected.answer = after.answer.clone();
        expected.destination = Some(Destination::Local);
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
    assert_eq!(
        state_names(EntityKind::Question),
        ["open", "answered", "assumed"]
    );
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
    // The old shape of a human's question: a session, and blocking by default.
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
        by: Answerer::Human,
        reference: None,
    });
    let mut blank_answer = open();
    blank_answer.answer = Some(Answer {
        text: String::new(),
        at: at(ASKED + 1),
        by: Answerer::Human,
        reference: None,
    });
    for (snapshot, issue) in [
        (
            human,
            SnapshotIssue::Question {
                question,
                error: QuestionError::Note(NoteError::HumanWithSession {
                    session: SessionId::new(3),
                }),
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

// MIS-0080 milestone 1: a question on the note base, blocking or not.

const HUMAN: Role = Role::Human(HumanForm::Terminal);

fn author(role: Role) -> NoteAuthor {
    NoteAuthor {
        role,
        session: (!role.is_human()).then(|| SessionId::new(3)),
    }
}

fn entity_link() -> NoteLink {
    NoteLink::Entity(EntityId::Mission(MissionId::new(2)))
}

fn code_link() -> NoteLink {
    NoteLink::Code {
        path: "src/lib.rs".to_owned(),
        commit: "abc1234".to_owned(),
    }
}

fn ini(n: u32) -> DeliveryId {
    DeliveryId::new(n)
}

/// The place of a session on mission 7, whose mission names `delivery`.
fn place(delivery: Option<u32>) -> SessionPlace {
    SessionPlace {
        mission: MissionId::new(7),
        delivery: delivery.map(ini),
    }
}

fn written(
    role: Role,
    scope: NoteScope,
    blocking: bool,
    links: Vec<NoteLink>,
) -> Result<Question, QuestionError> {
    written_in(role, scope, blocking, links, place(None))
}

/// The human has no place, whatever `session` says.
fn written_in(
    role: Role,
    scope: NoteScope,
    blocking: bool,
    links: Vec<NoteLink>,
    session: SessionPlace,
) -> Result<Question, QuestionError> {
    Question::write(
        qst(),
        author(role),
        (!role.is_human()).then_some(session),
        scope,
        blocking,
        links,
        "Which name?",
        options(&["a", "b"]),
        at(ASKED),
    )
}

const THIS: NoteScope = NoteScope::Mission(MissionId::new(7));
const OTHER: NoteScope = NoteScope::Mission(MissionId::new(8));

#[test]
fn write_accepts_each_agent_at_its_mission_blocking_or_not() {
    for role in AGENTS {
        for blocking in [true, false] {
            let question = written(role, THIS, blocking, vec![entity_link()]).unwrap();
            assert_eq!(question.mission, Some(MissionId::new(7)));
            assert_eq!(question.session, Some(SessionId::new(3)));
            assert_eq!(question.role, role);
            assert_eq!(question.blocking, blocking);
            assert_eq!(question.links, [entity_link()]);
            assert_eq!(question.text, "Which name?");
            assert_eq!(question.options, ["a", "b"]);
            assert_eq!(question.scope(), THIS);
            assert_eq!(question.author(), author(role));
            assert_eq!(question.answer, None);
            assert_eq!(question.validate(), Ok(()), "{role} {blocking}");
        }
    }
}

#[test]
fn write_accepts_a_reviewer_at_the_project_and_the_human_at_the_project_or_a_mission() {
    let reviewer = written(Role::Reviewer, NoteScope::Project, false, Vec::new()).unwrap();
    assert_eq!(reviewer.mission, None);
    assert_eq!(reviewer.session, Some(SessionId::new(3)));
    assert_eq!(reviewer.scope(), NoteScope::Project);
    assert!(!reviewer.blocking);
    assert_eq!(reviewer.validate(), Ok(()));
    for scope in [NoteScope::Project, THIS, OTHER] {
        let human = written(HUMAN, scope, false, vec![code_link()]).unwrap();
        assert_eq!(human.role, HUMAN);
        assert_eq!(human.session, None);
        assert_eq!(human.scope(), scope);
        assert!(!human.blocking);
        assert_eq!(human.author(), author(HUMAN));
        assert_eq!(human.validate(), Ok(()), "{scope:?}");
    }
}

#[test]
fn write_refuses_an_agent_at_another_mission() {
    for role in AGENTS {
        for blocking in [true, false] {
            assert_eq!(
                written(role, OTHER, blocking, Vec::new()),
                Err(QuestionError::Note(NoteError::NotItsMission {
                    role,
                    mission: MissionId::new(8)
                })),
                "{role}"
            );
        }
    }
}

#[test]
fn write_refuses_the_project_scope_to_author_coder_and_fixer() {
    for role in [Role::Author, Role::Coder, Role::Fixer] {
        assert_eq!(
            written(role, NoteScope::Project, false, Vec::new()),
            Err(QuestionError::Note(NoteError::ProjectScope { role })),
            "{role}"
        );
    }
}

const AT_INI: NoteScope = NoteScope::Delivery(DeliveryId::new(1));

#[test]
fn write_accepts_each_agent_at_its_missions_delivery_and_the_human_at_any() {
    for role in AGENTS {
        let question =
            written_in(role, AT_INI, false, vec![entity_link()], place(Some(1))).unwrap();
        assert_eq!(question.mission, None);
        assert_eq!(question.delivery, Some(ini(1)));
        assert_eq!(question.session, Some(SessionId::new(3)));
        assert_eq!(question.role, role);
        assert!(!question.blocking);
        assert_eq!(question.scope(), AT_INI);
        assert_eq!(question.validate(), Ok(()), "{role}");
    }
    for delivery in [1, 2] {
        let scope = NoteScope::Delivery(ini(delivery));
        let human = written(HUMAN, scope, false, Vec::new()).unwrap();
        assert_eq!(human.delivery, Some(ini(delivery)));
        assert_eq!(human.mission, None);
        assert_eq!(human.scope(), scope);
        assert_eq!(human.validate(), Ok(()));
    }
}

#[test]
fn write_refuses_an_agent_at_another_delivery_or_when_its_mission_names_none() {
    for role in AGENTS {
        for own in [Some(2), None] {
            assert_eq!(
                written_in(role, AT_INI, false, Vec::new(), place(own)),
                Err(QuestionError::Note(NoteError::NotItsDelivery {
                    role,
                    delivery: ini(1)
                })),
                "{role} {own:?}"
            );
        }
    }
}

#[test]
fn a_question_at_an_delivery_never_blocks() {
    for role in [Role::Author, Role::Coder, Role::Reviewer, Role::Fixer] {
        assert_eq!(
            written_in(role, AT_INI, true, Vec::new(), place(Some(1))),
            Err(QuestionError::CannotBlock),
            "{role}"
        );
    }
    assert_eq!(
        written(HUMAN, AT_INI, true, Vec::new()),
        Err(QuestionError::CannotBlock)
    );
}

#[test]
fn a_question_at_an_delivery_is_stored_without_a_mission_and_reads_back_equal() {
    let question = written_in(Role::Reviewer, AT_INI, false, Vec::new(), place(Some(1))).unwrap();
    let json = serde_json::to_value(&question).unwrap();
    assert_eq!(json["delivery"], "DLV-0001");
    assert!(json.get("mission").is_none());
    assert_eq!(serde_json::from_value::<Question>(json).unwrap(), question);
}

#[test]
fn a_question_of_the_shape_before_the_delivery_field_reads_back_with_none() {
    let mut json = serde_json::to_value(open()).unwrap();
    assert!(json.get("delivery").is_none());
    let question: Question = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(question.delivery, None);
    assert_eq!(question.scope(), NoteScope::Mission(MissionId::new(7)));
    json.as_object_mut().unwrap().remove("mission");
    let project: Question = serde_json::from_value(json).unwrap();
    assert_eq!(project.scope(), NoteScope::Project);
}

#[test]
fn a_stored_question_holding_a_mission_and_an_delivery_is_invalid() {
    let mut question = open();
    question.delivery = Some(ini(1));
    let error = QuestionError::TwoScopes {
        mission: MissionId::new(7),
        delivery: ini(1),
    };
    assert_eq!(
        question.validate(),
        Err(SnapshotIssue::Question {
            question: qst(),
            error
        })
    );
    let mut blocking_at_an_delivery =
        written_in(Role::Coder, AT_INI, false, Vec::new(), place(Some(1))).unwrap();
    blocking_at_an_delivery.blocking = true;
    assert!(matches!(
        blocking_at_an_delivery.validate(),
        Err(SnapshotIssue::Question {
            error: QuestionError::CannotBlock,
            ..
        })
    ));
}

#[test]
fn only_an_agent_at_a_mission_can_block() {
    assert_eq!(
        written(HUMAN, THIS, true, Vec::new()),
        Err(QuestionError::CannotBlock)
    );
    assert_eq!(
        written(HUMAN, NoteScope::Project, true, Vec::new()),
        Err(QuestionError::CannotBlock)
    );
    assert_eq!(
        written(Role::Reviewer, NoteScope::Project, true, Vec::new()),
        Err(QuestionError::CannotBlock)
    );
}

#[test]
fn write_refuses_an_agent_without_a_session_and_the_human_with_one() {
    for role in AGENTS {
        let no_session = NoteAuthor {
            role,
            session: None,
        };
        let refused = Question::write(
            qst(),
            no_session,
            Some(place(None)),
            THIS,
            true,
            Vec::new(),
            "Which?",
            Vec::new(),
            at(ASKED),
        );
        assert_eq!(
            refused,
            Err(QuestionError::Note(NoteError::AgentWithoutSession { role }))
        );
    }
    let with_session = NoteAuthor {
        role: HUMAN,
        session: Some(SessionId::new(3)),
    };
    let refused = Question::write(
        qst(),
        with_session,
        None,
        THIS,
        false,
        Vec::new(),
        "Which?",
        Vec::new(),
        at(ASKED),
    );
    assert_eq!(
        refused,
        Err(QuestionError::Note(NoteError::HumanWithSession {
            session: SessionId::new(3)
        }))
    );
}

#[test]
fn write_refuses_a_malformed_or_repeated_link() {
    let bad = NoteLink::Code {
        path: "/etc/passwd".to_owned(),
        commit: "abc1234".to_owned(),
    };
    assert!(matches!(
        written(Role::Coder, THIS, true, vec![bad]),
        Err(QuestionError::Note(NoteError::LinkPath { position: 1, .. }))
    ));
    let bad_commit = NoteLink::Code {
        path: "a.rs".to_owned(),
        commit: "XYZ".to_owned(),
    };
    assert!(matches!(
        written(Role::Coder, THIS, true, vec![bad_commit]),
        Err(QuestionError::Note(NoteError::LinkCommit {
            position: 1,
            ..
        }))
    ));
    assert_eq!(
        written(
            Role::Coder,
            THIS,
            true,
            vec![entity_link(), code_link(), entity_link()]
        ),
        Err(QuestionError::Note(NoteError::SameLinks {
            first: 1,
            second: 3
        }))
    );
    let drive = NoteLink::Drive {
        drive: DriveId::new(1),
        path: "a/b.md".to_owned(),
    };
    assert!(written(Role::Coder, THIS, true, vec![drive]).is_ok());
}

#[test]
fn write_applies_every_text_and_option_rule_of_check() {
    let write = |text: &str, options: Vec<String>| {
        Question::write(
            qst(),
            author(Role::Coder),
            Some(place(None)),
            THIS,
            true,
            Vec::new(),
            text,
            options,
            at(ASKED),
        )
    };
    assert_eq!(write(" \n", Vec::new()), Err(QuestionError::BlankText));
    let ten: Vec<String> = (1..=10).map(|n| n.to_string()).collect();
    assert_eq!(
        write("Which?", ten),
        Err(QuestionError::TooManyOptions { count: 10 })
    );
    assert_eq!(
        write("Which?", options(&["a", " "])),
        Err(QuestionError::BlankOption { position: 2 })
    );
    assert_eq!(
        write("Which?", options(&["a\nb"])),
        Err(QuestionError::MultilineOption { position: 1 })
    );
    assert_eq!(
        write("Which?", options(&["a", "a"])),
        Err(QuestionError::SameOptions {
            first: 1,
            second: 2
        })
    );
    // The human's text is checked as well.
    let human = Question::write(
        qst(),
        author(HUMAN),
        None,
        NoteScope::Project,
        false,
        Vec::new(),
        "",
        Vec::new(),
        at(ASKED),
    );
    assert_eq!(human, Err(QuestionError::BlankText));
}

#[test]
fn ask_is_a_blocking_question_at_its_mission_with_no_links() {
    let asked = open();
    assert!(asked.blocking);
    assert!(asked.links.is_empty());
    assert_eq!(asked.scope(), NoteScope::Mission(MissionId::new(7)));
    let written = Question::write(
        qst(),
        author(Role::Coder),
        Some(place(None)),
        THIS,
        true,
        Vec::new(),
        "Keep the old flag?",
        options(&["yes", "no"]),
        at(ASKED),
    )
    .unwrap();
    assert_eq!(written, asked);
}

#[test]
fn a_written_question_serializes_what_it_holds_and_reads_back_equal() {
    let blocking = open();
    let json = serde_json::to_value(&blocking).unwrap();
    assert_eq!(json["blocking"], true);
    assert_eq!(json["mission"], "MIS-0007");
    assert_eq!(json["session"], "SES-0003");
    assert!(json.get("links").is_none(), "{json}");

    let project = written(
        Role::Reviewer,
        NoteScope::Project,
        false,
        vec![entity_link()],
    )
    .unwrap();
    let json = serde_json::to_value(&project).unwrap();
    assert_eq!(json["blocking"], false);
    assert!(json.get("mission").is_none(), "{json}");
    assert_eq!(json["session"], "SES-0003");
    assert_eq!(json["links"].as_array().map(Vec::len), Some(1));

    let human = written(HUMAN, NoteScope::Project, false, Vec::new()).unwrap();
    let json = serde_json::to_value(&human).unwrap();
    assert!(json.get("mission").is_none(), "{json}");
    assert!(json.get("session").is_none(), "{json}");
    assert!(json.get("links").is_none(), "{json}");
    assert_eq!(json["blocking"], false);

    for question in [blocking, project, human] {
        let back: Question =
            serde_json::from_str(&serde_json::to_string(&question).unwrap()).unwrap();
        assert_eq!(back, question);
    }
}

#[test]
fn a_question_in_the_shape_before_the_base_reads_back_blocking_at_its_mission() {
    let old = serde_json::json!({
        "id": "QST-0001",
        "mission": "MIS-0007",
        "session": "SES-0003",
        "role": "coder",
        "text": "Keep the old flag?",
        "options": ["yes", "no"],
        "asked_at": ASKED,
        "answer": null,
    });
    let read: Question = serde_json::from_value(old).unwrap();
    assert_eq!(read.mission, Some(MissionId::new(7)));
    assert_eq!(read.session, Some(SessionId::new(3)));
    assert!(read.blocking);
    assert!(read.links.is_empty());
    assert_eq!(read.validate(), Ok(()));
    assert_eq!(read, open());
}

#[test]
fn validate_reports_a_stored_question_that_cannot_block() {
    let question = qst();
    let issue = |error| SnapshotIssue::Question { question, error };
    let mut at_project = open();
    at_project.mission = None;
    assert_eq!(
        at_project.validate(),
        Err(issue(QuestionError::CannotBlock))
    );
    let mut by_human = written(HUMAN, THIS, false, Vec::new()).unwrap();
    by_human.blocking = true;
    assert_eq!(by_human.validate(), Err(issue(QuestionError::CannotBlock)));
    let mut no_session = open();
    no_session.session = None;
    assert_eq!(
        no_session.validate(),
        Err(issue(QuestionError::Note(NoteError::AgentWithoutSession {
            role: Role::Coder
        })))
    );
    let mut repeated = open();
    repeated.links = vec![entity_link(), entity_link()];
    assert_eq!(
        repeated.validate(),
        Err(issue(QuestionError::Note(NoteError::SameLinks {
            first: 1,
            second: 2
        })))
    );
}

/// MIS-0087: a question stored before rules has no `rule` and reads back, and serializes
/// back, byte for byte.
#[test]
fn a_question_stored_before_rules_reads_back_without_one_and_unchanged() {
    const BEFORE: &str = r#"{"id":"QST-0001","mission":"MIS-0007","session":"SES-0003","role":"coder","text":"Keep the old flag?","options":["yes","no"],"asked_at":1000000,"answer":null,"blocking":true}"#;
    let read: Question = serde_json::from_str(BEFORE).unwrap();
    assert_eq!(read.rule, None);
    assert_eq!(serde_json::to_string(&read).unwrap(), BEFORE);
}

#[test]
fn a_question_with_a_rule_reads_back_equal() {
    let mut question = open();
    question.rule = Some("question-left-open".parse().unwrap());
    let text = serde_json::to_string(&question).unwrap();
    assert!(text.contains("\"rule\":\"question-left-open\""), "{text}");
    assert_eq!(serde_json::from_str::<Question>(&text).unwrap(), question);
}

fn proposal(action: crate::rule::Action) -> crate::rule::Proposal {
    crate::rule::Proposal {
        rule: "question-left-open".parse().unwrap(),
        action,
        title: "A question has waited ten missions".to_owned(),
        notes: vec!["QST-0001".parse().unwrap(), "QST-0004".parse().unwrap()],
        file: None,
        touches: vec![],
        body: "Proposed by rule question-left-open of .minifactory/rules.toml.".to_owned(),
    }
}

fn inbox() -> crate::rule::Action {
    crate::rule::Action::Inbox {
        title: "A question has waited ten missions".to_owned(),
    }
}

#[test]
fn ask_by_rule_gives_an_open_non_blocking_question_at_the_project_scope() {
    let human = NoteAuthor {
        role: Role::Human(HumanForm::Terminal),
        session: None,
    };
    let agents = AGENTS.map(|role| NoteAuthor {
        role,
        session: Some(SessionId::new(3)),
    });
    for author in agents.into_iter().chain([human]) {
        let proposal = proposal(inbox());
        let question =
            Question::ask_by_rule(QuestionId::new(8), &proposal, author, at(ASKED)).unwrap();
        assert_eq!(question.id, QuestionId::new(8));
        assert_eq!(question.state(), QuestionState::Open);
        assert!(!question.blocking);
        assert!(question.options.is_empty());
        assert_eq!(question.scope(), NoteScope::Project);
        assert_eq!((question.mission, question.delivery), (None, None));
        assert_eq!(question.author(), author);
        assert_eq!(question.asked_at, at(ASKED));
        assert_eq!(
            question.text,
            format!("{}\n\n{}", proposal.title, proposal.body)
        );
        assert_eq!(question.first_line(), proposal.title);
        assert_eq!(
            question.links,
            [
                NoteLink::Entity("QST-0001".parse().unwrap()),
                NoteLink::Entity("QST-0004".parse().unwrap())
            ]
        );
        assert_eq!(question.rule, Some(proposal.rule.clone()));
        question.validate().unwrap();
    }
}

#[test]
fn ask_by_rule_is_refused_for_an_agent_without_a_session() {
    let author = NoteAuthor {
        role: Role::Coder,
        session: None,
    };
    assert_eq!(
        Question::ask_by_rule(QuestionId::new(8), &proposal(inbox()), author, at(ASKED)),
        Err(crate::rule::ProposalError::Question(QuestionError::Note(
            NoteError::AgentWithoutSession { role: Role::Coder }
        )))
    );
}

#[test]
fn ask_by_rule_is_refused_for_a_proposal_of_another_action() {
    let human = NoteAuthor {
        role: Role::Human(HumanForm::Terminal),
        session: None,
    };
    for action in [
        crate::rule::Action::Alert {
            title: "T".to_owned(),
            level: crate::note::Level::Warning,
        },
        crate::rule::Action::Propose {
            title: "T".to_owned(),
            difficulty: crate::entity::Difficulty::Low,
            model: "sonnet".parse().unwrap(),
        },
    ] {
        assert!(matches!(
            Question::ask_by_rule(QuestionId::new(8), &proposal(action), human, at(ASKED)),
            Err(crate::rule::ProposalError::WrongAction {
                expected: "inbox",
                ..
            })
        ));
    }
}

// MIS-0091 milestone 1: the triage agent asks only at the project scope, not blocking.
fn written_by(
    role: Role,
    place: Option<SessionPlace>,
    scope: NoteScope,
    blocking: bool,
) -> Result<Question, QuestionError> {
    Question::write(
        qst(),
        NoteAuthor {
            role,
            session: Some(SessionId::new(3)),
        },
        place,
        scope,
        blocking,
        Vec::new(),
        "Does the course follow DEC-0010?",
        Vec::new(),
        at(ASKED),
    )
}

#[test]
fn a_triage_asks_at_the_project_scope_not_blocking() {
    let question = written_by(Role::Triage, None, NoteScope::Project, false).unwrap();
    assert_eq!(question.role, Role::Triage);
    assert_eq!(question.session, Some(SessionId::new(3)));
    assert_eq!(question.mission, None);
    assert_eq!(question.delivery, None);
    assert!(!question.blocking);
    assert_eq!(question.validate(), Ok(()));
}

#[test]
fn a_triage_cannot_block_at_the_project_scope() {
    assert_eq!(
        written_by(Role::Triage, None, NoteScope::Project, true),
        Err(QuestionError::CannotBlock)
    );
}

#[test]
fn a_triage_is_refused_at_a_mission_and_at_an_delivery_naming_the_project_scope() {
    let place = Some(SessionPlace {
        mission: MissionId::new(7),
        delivery: Some(DeliveryId::new(1)),
    });
    for place in [None, place] {
        for (scope, text) in [
            (NoteScope::Mission(MissionId::new(7)), "MIS-0007"),
            (NoteScope::Delivery(DeliveryId::new(1)), "DLV-0001"),
        ] {
            for blocking in [false, true] {
                let error = written_by(Role::Triage, place, scope, blocking).unwrap_err();
                assert!(
                    matches!(error, QuestionError::TriageScope { .. }),
                    "{error:?}"
                );
                let message = error.to_string();
                assert!(message.contains("triage"), "{message}");
                assert!(message.contains("project scope"), "{message}");
                assert!(message.contains(text), "{message}");
            }
        }
    }
}

// MIS-0191 milestone 1 and 2: the answerer, the route, the assumption, the ticket line.

fn from_record(seconds: u64) -> QuestionEvent {
    QuestionEvent::AnsweredFromRecord {
        at: at(seconds),
        text: "keep it".to_owned(),
        reference: "DEC-0017".to_owned(),
        destination: Destination::Local,
    }
}

fn declined(seconds: u64) -> QuestionEvent {
    QuestionEvent::Declined {
        at: at(seconds),
        reason: "no decision covers it".to_owned(),
    }
}

#[test]
fn a_mission_question_is_routed_to_the_author_first() {
    assert_eq!(open().route(), Some(Route::Agent(Role::Author)));
}

#[test]
fn it_reaches_the_human_only_after_the_author_declines() {
    let after = open().apply(&declined(ASKED + 5)).unwrap();
    assert_eq!(after.route(), Some(Route::Human));
    assert_eq!(after.state(), QuestionState::Open);
    let declined = after.declined.clone().unwrap();
    assert_eq!(declined.role, Role::Author);
    assert_eq!(declined.reason, "no decision covers it");
    assert_eq!(after.validate(), Ok(()));
}

#[test]
fn a_question_outside_a_mission_and_the_authors_own_go_to_the_human() {
    let mut project = open();
    project.mission = None;
    project.blocking = false;
    assert_eq!(project.route(), Some(Route::Human));
    let mut by_human = open();
    by_human.role = Role::Human(HumanForm::Terminal);
    by_human.blocking = false;
    assert_eq!(by_human.route(), Some(Route::Human));
    let by_author = asked_by(Role::Author, "Which?", Vec::new()).unwrap();
    assert_eq!(by_author.route(), Some(Route::Human));
}

#[test]
fn the_authors_answer_carries_its_reference_and_the_answerer_agent() {
    let after = open().apply(&from_record(ASKED + 1)).unwrap();
    let answer = after.answer.clone().unwrap();
    assert_eq!(answer.by, Answerer::Agent);
    assert_eq!(answer.reference.as_deref(), Some("DEC-0017"));
    assert_eq!(after.state(), QuestionState::Answered);
    assert_eq!(after.route(), None);
    assert_eq!(after.ticket_status(), TicketStatus::Done);
    assert_eq!(after.validate(), Ok(()));
}

#[test]
fn the_humans_answer_carries_the_answerer_human_with_no_reference() {
    let after = open().apply(&answered(ASKED + 1, "yes")).unwrap();
    let answer = after.answer.unwrap();
    assert_eq!((answer.by, answer.reference), (Answerer::Human, None));
}

#[test]
fn the_human_answers_before_the_author_does() {
    assert!(open().apply(&answered(ASKED + 1, "no")).is_ok());
}

#[test]
fn an_answer_from_the_record_needs_a_route_a_reference_and_a_text() {
    let declined_first = open().apply(&declined(ASKED + 1)).unwrap();
    assert_eq!(
        declined_first.apply(&from_record(ASKED + 2)),
        Err(Refusal::QuestionNotRouted { question: qst() })
    );
    let blank_reference = QuestionEvent::AnsweredFromRecord {
        at: at(ASKED + 1),
        text: "keep it".to_owned(),
        reference: " ".to_owned(),
        destination: Destination::Local,
    };
    assert_eq!(
        open().apply(&blank_reference),
        Err(Refusal::BlankReference { question: qst() })
    );
    let blank_text = QuestionEvent::AnsweredFromRecord {
        at: at(ASKED + 1),
        text: String::new(),
        reference: "DEC-0017".to_owned(),
        destination: Destination::Local,
    };
    assert_eq!(
        open().apply(&blank_text),
        Err(Refusal::BlankAnswer { question: qst() })
    );
}

#[test]
fn declining_needs_a_route_and_a_reason() {
    let blank = QuestionEvent::Declined {
        at: at(ASKED + 1),
        reason: String::new(),
    };
    assert_eq!(
        open().apply(&blank),
        Err(Refusal::BlankReason { question: qst() })
    );
    let once = open().apply(&declined(ASKED + 1)).unwrap();
    assert_eq!(
        once.apply(&declined(ASKED + 2)),
        Err(Refusal::QuestionNotRouted { question: qst() })
    );
}

#[test]
fn an_assumed_question_carries_the_answerer_nobody_and_is_done_as_a_ticket() {
    let mut question = open();
    question.blocking = false;
    let question = question.assuming("the flag stays").unwrap();
    let after = question
        .apply(&QuestionEvent::Assumed { at: at(ASKED + 9) })
        .unwrap();
    assert_eq!(after.state(), QuestionState::Assumed);
    let answer = after.answer.clone().unwrap();
    assert_eq!(
        (answer.by, answer.text.as_str()),
        (Answerer::Nobody, "the flag stays")
    );
    assert_eq!(after.ticket_status(), TicketStatus::Done);
    assert_eq!(after.validate(), Ok(()));
}

#[test]
fn only_a_question_that_does_not_block_states_an_assumption() {
    assert_eq!(
        open().assuming("x").unwrap_err(),
        QuestionError::BlockingAssumption
    );
    let mut quiet = open();
    quiet.blocking = false;
    assert_eq!(
        quiet.clone().assuming(" ").unwrap_err(),
        QuestionError::BlankAssumption
    );
    assert_eq!(
        quiet.apply(&QuestionEvent::Assumed { at: at(ASKED + 1) }),
        Err(Refusal::NothingAssumed { question: qst() })
    );
}

#[test]
fn an_open_question_is_in_triage_as_a_ticket() {
    assert_eq!(open().ticket_status(), TicketStatus::Triage);
}

#[test]
fn a_question_stored_before_the_route_reads_back_as_the_humans_answer() {
    let old = r#"{"text":"yes","at":5}"#;
    let answer: Answer = serde_json::from_str(old).unwrap();
    assert_eq!((answer.by, answer.reference), (Answerer::Human, None));
}

#[test]
fn the_destination_names_where_an_answer_goes() {
    let mut question = open().apply(&answered(ASKED + 1, "yes")).unwrap();
    for destination in [
        Destination::Local,
        Destination::Decision {
            decision: DecisionId::new(17),
        },
        Destination::Ticket {
            ticket: TicketId::new(TicketType::Task, 3),
        },
    ] {
        question.destination = Some(destination);
        assert_eq!(question.validate(), Ok(()));
        let json = serde_json::to_string(&question).unwrap();
        assert_eq!(serde_json::from_str::<Question>(&json).unwrap(), question);
    }
}

#[test]
fn the_author_alone_answers_from_the_record_or_declines_and_nobody_assumes_by_hand() {
    use crate::stored::Stored;
    let record = |event| Record::Event(event);
    for role in [Role::Coder, Role::Reviewer, Role::Fixer, Role::Triage] {
        assert!(Question::refused_for(&record(from_record(1)), role).is_some());
        assert!(Question::refused_for(&record(declined(1)), role).is_some());
    }
    assert!(Question::refused_for(&record(from_record(1)), Role::Author).is_none());
    assert!(Question::refused_for(&record(declined(1)), Role::Author).is_none());
    // The server's sweep writes it as the policy (MIS-0251): no person and no agent does.
    for role in Role::ALL {
        let assumed = Question::refused_for(&record(QuestionEvent::Assumed { at: at(1) }), role);
        assert_eq!(assumed.is_some(), role != Role::Policy, "{role}");
    }
}

// MIS-0192 milestone 1: assumed past the delay, contradicted later.

const DAY: u64 = 86_400;

fn assuming() -> Question {
    let mut question = open();
    question.blocking = false;
    question.assuming("the flag stays").unwrap()
}

fn assumed(question: &Question, seconds: u64) -> Question {
    question
        .apply(&QuestionEvent::Assumed { at: at(seconds) })
        .unwrap()
}

fn contradicted(seconds: u64, text: &str) -> QuestionEvent {
    QuestionEvent::Contradicted {
        at: at(seconds),
        text: text.to_owned(),
    }
}

#[test]
fn a_non_blocking_question_with_an_assumption_is_due_after_the_delay_and_not_before() {
    let question = assuming();
    assert!(!question.assumption_due(1, at(ASKED + DAY - 1)));
    assert!(question.assumption_due(1, at(ASKED + DAY)));
    assert!(question.assumption_due(1, at(ASKED + 5 * DAY)));
    assert!(!question.assumption_due(2, at(ASKED + DAY)));
}

#[test]
fn a_blocking_question_one_without_assumption_and_a_closed_one_are_never_due() {
    let late = at(ASKED + 30 * DAY);
    assert!(!open().assumption_due(1, late));
    let mut quiet = open();
    quiet.blocking = false;
    assert!(!quiet.assumption_due(1, late));
    let question = assuming();
    assert!(
        !question
            .apply(&answered(ASKED + 5, "no"))
            .unwrap()
            .assumption_due(1, late)
    );
    assert!(!assumed(&question, ASKED + DAY).assumption_due(1, late));
}

#[test]
fn the_delay_counts_from_when_it_was_asked_so_a_restart_forgets_nothing() {
    let question = assuming();
    // A restart keeps only what was stored: the question read back is due at the same time.
    let stored = serde_json::to_string(&question).unwrap();
    let restarted: Question = serde_json::from_str(&stored).unwrap();
    assert!(!restarted.assumption_due(1, at(ASKED + DAY - 1)));
    assert!(restarted.assumption_due(1, at(ASKED + DAY)));
}

#[test]
fn contradicting_an_assumed_question_records_the_new_answer_and_keeps_the_assumption() {
    let question = assumed(&assuming(), ASKED + DAY);
    let after = question
        .apply(&contradicted(ASKED + 3 * DAY, "drop the flag"))
        .unwrap();
    assert_eq!(after.state(), QuestionState::Answered);
    let answer = after.answer.clone().unwrap();
    assert_eq!(
        (answer.by, answer.text.as_str(), answer.at),
        (Answerer::Human, "drop the flag", at(ASKED + 3 * DAY))
    );
    let before = after.superseded.clone().unwrap();
    assert_eq!(
        (before.by, before.text.as_str(), before.at),
        (Answerer::Nobody, "the flag stays", at(ASKED + DAY))
    );
    assert_eq!(after.validate(), Ok(()));
    let json = serde_json::to_string(&after).unwrap();
    assert_eq!(serde_json::from_str::<Question>(&json).unwrap(), after);
}

#[test]
fn contradicting_a_question_that_is_not_assumed_is_refused() {
    let event = contradicted(ASKED + DAY, "no");
    let refused = Refusal::QuestionNotAssumed { question: qst() };
    assert_eq!(assuming().apply(&event), Err(refused.clone()));
    let answered = assuming().apply(&answered(ASKED + 5, "yes")).unwrap();
    assert_eq!(answered.apply(&event), Err(refused.clone()));
    let from_record = open().apply(&from_record(ASKED + 5)).unwrap();
    assert_eq!(from_record.apply(&event), Err(refused.clone()));
    // Once contradicted it is answered, so it cannot be contradicted twice.
    let once = assumed(&assuming(), ASKED + DAY).apply(&event).unwrap();
    assert_eq!(once.apply(&event), Err(refused));
}

#[test]
fn a_contradiction_needs_a_text_and_cannot_come_before_the_question() {
    let question = assumed(&assuming(), ASKED + DAY);
    assert_eq!(
        question.apply(&contradicted(ASKED + DAY, " ")),
        Err(Refusal::BlankAnswer { question: qst() })
    );
    assert!(matches!(
        question.apply(&contradicted(ASKED - 1, "no")),
        Err(Refusal::AnswerBeforeQuestion { .. })
    ));
}

#[test]
fn only_the_human_contradicts() {
    use crate::stored::Stored;
    let record = Record::Event(contradicted(1, "no"));
    for role in Role::ALL {
        assert_eq!(
            Question::refused_for(&record, role).is_some(),
            !role.is_human(),
            "{role}"
        );
    }
}

#[test]
fn a_mission_relied_on_a_question_when_it_named_it_and_ran_after_it_was_asked() {
    use crate::entity::Mission;
    let question = assuming();
    let asking = MissionSnapshot::new(Mission::new(MissionId::new(7), "asked it"));
    let mut naming = MissionSnapshot::new(Mission::new(MissionId::new(8), "names it"));
    naming.mission.links = vec![EntityId::Question(qst())];
    let other = MissionSnapshot::new(Mission::new(MissionId::new(9), "never heard of it"));
    let ran = Some(at(ASKED + 10));
    assert!(question.relied_on_by(&asking, ran));
    assert!(question.relied_on_by(&naming, ran));
    assert!(!question.relied_on_by(&other, ran));
    // A mission that named it but ran only before it was asked relied on nothing.
    assert!(!question.relied_on_by(&naming, Some(at(ASKED - 1))));
    assert!(!question.relied_on_by(&naming, None));
}

#[test]
fn a_superseded_answer_only_stands_under_the_humans_contradiction() {
    let question = assumed(&assuming(), ASKED + DAY);
    let mut contradicted = question
        .apply(&contradicted(ASKED + 2 * DAY, "no"))
        .unwrap();
    assert_eq!(contradicted.validate(), Ok(()));
    let issue = Err(SnapshotIssue::QuestionSuperseded { question: qst() });
    // Still assumed, or answered by the agent, with an assumption set aside.
    let mut still = question.clone();
    still.superseded = question.answer.clone().map(Box::new);
    assert_eq!(still.validate(), issue);
    contradicted.superseded.as_mut().unwrap().by = Answerer::Human;
    assert_eq!(contradicted.validate(), issue);
}

// MIS-0193 milestone 1: closing says where the answer goes.

#[test]
fn closing_a_question_records_the_destination_the_human_named() {
    let destinations = [
        Destination::Local,
        Destination::Decision {
            decision: DecisionId::new(7),
        },
        Destination::Ticket {
            ticket: TicketId::new(TicketType::Task, 3),
        },
    ];
    for destination in destinations {
        let closed = open()
            .apply(&QuestionEvent::Answered {
                at: at(ASKED + 1),
                text: "yes".to_owned(),
                destination,
            })
            .unwrap();
        assert_eq!(closed.destination, Some(destination));
        assert_eq!(closed.answer.unwrap().by, Answerer::Human);
    }
}

#[test]
fn the_authors_answer_from_the_record_records_its_destination_too() {
    let destination = Destination::Decision {
        decision: DecisionId::new(2),
    };
    let closed = open()
        .apply(&QuestionEvent::AnsweredFromRecord {
            at: at(ASKED + 1),
            text: "keep it".to_owned(),
            reference: "DEC-0017".to_owned(),
            destination,
        })
        .unwrap();
    assert_eq!(closed.destination, Some(destination));
    assert_eq!(closed.answer.unwrap().by, Answerer::Agent);
}

#[test]
fn an_open_question_has_no_destination_and_an_assumed_one_is_local() {
    assert_eq!(open().destination, None);
    let assumed = assuming()
        .apply(&QuestionEvent::Assumed { at: at(ASKED + 1) })
        .unwrap();
    assert_eq!(assumed.destination, Some(Destination::Local));
}
