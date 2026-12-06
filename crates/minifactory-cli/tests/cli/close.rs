//! MIS-0193 milestone 1: a question is closed with where its answer goes (DEC-0066).

use minifactory_model::{
    Answerer, Decision, DecisionId, DecisionStatus, Destination, QuestionState, Role,
};

use crate::common::*;
use crate::questions::{ask, read, session, with};

fn asked() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    let (mission, _) = mission(&store, "First", 1);
    let coder = session(&store, mission, Role::Coder, &[]);
    ask(&repo.path, "coder", coder, &["Keep the old flag?"]);
    repo
}

fn decision(repo: &Repo, id: u32) -> Decision {
    repo.store()
        .read::<Decision>(DecisionId::new(id))
        .unwrap()
        .unwrap()
        .snapshot
}

#[test]
fn closing_without_a_destination_is_refused_and_writes_nothing() {
    let repo = asked();
    let run = repo.run(&["answer", "QST-0001", "yes"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("--to"), "{line}");
    assert!(line.contains("local"), "{line}");
    assert_eq!(read(&repo, "QST-0001").state(), QuestionState::Open);
}

#[test]
fn an_unknown_destination_is_refused_and_writes_nothing() {
    let repo = asked();
    for to in ["somewhere", "decision:DEC-0001", "TKT-0001", "QST-0001", ""] {
        let run = repo.run(&["answer", "QST-0001", "yes", "--to", to]);
        assert_ne!(run.code, 0, "{to:?}");
        assert_eq!(
            read(&repo, "QST-0001").state(),
            QuestionState::Open,
            "{to:?}"
        );
    }
    assert!(
        repo.store()
            .read::<Decision>(DecisionId::new(1))
            .unwrap()
            .is_none()
    );
}

#[test]
fn closing_local_records_the_answer_and_its_destination() {
    let repo = asked();
    let run = repo.run(&["answer", "QST-0001", "yes", "--to", "local"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let question = read(&repo, "QST-0001");
    assert_eq!(question.destination, Some(Destination::Local));
    assert_eq!(question.answer.unwrap().by, Answerer::Human);
}

#[test]
fn a_decision_destination_writes_a_proposed_decision_holding_the_answer() {
    let repo = asked();
    let run = repo.run(&[
        "answer",
        "QST-0001",
        "keep it for two releases",
        "--to",
        "decision",
    ]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let question = read(&repo, "QST-0001");
    assert_eq!(question.state(), QuestionState::Answered);
    assert_eq!(
        question.destination,
        Some(Destination::Decision {
            decision: DecisionId::new(1)
        })
    );
    let decision = decision(&repo, 1);
    assert_eq!(decision.status, DecisionStatus::Proposed);
    assert!(
        decision.title.contains("Keep the old flag?"),
        "{}",
        decision.title
    );
    assert!(
        decision.body.contains("keep it for two releases"),
        "{}",
        decision.body
    );
    assert!(decision.body.contains("QST-0001"), "{}", decision.body);
    assert!(run.stdout.contains("DEC-0001"), "{}", run.stdout);
}

#[test]
fn a_ticket_destination_names_a_ticket_that_exists() {
    let repo = asked();
    let line = {
        let run = repo.run(&["answer", "QST-0001", "do it", "--to", "TSK-0009"]);
        run.assert_one_line_error().to_owned()
    };
    assert!(line.contains("TSK-0009"), "{line}");
    assert_eq!(read(&repo, "QST-0001").state(), QuestionState::Open);

    let made = repo.run(&[
        "ticket", "new", "task", "--title", "Do it", "--scope", "project", "--effort", "S",
    ]);
    assert_eq!(made.code, 0, "{}{}", made.stdout, made.stderr);
    let id = made.stdout.split_whitespace().nth(1).unwrap().to_owned();
    let run = repo.run(&["answer", "QST-0001", "do it", "--to", &id]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let Some(Destination::Ticket { ticket }) = read(&repo, "QST-0001").destination else {
        panic!("no ticket destination");
    };
    assert_eq!(ticket.to_string(), id);
}

#[test]
fn the_authors_answer_from_the_record_names_a_destination_too() {
    let repo = asked();
    let without = with(
        &repo.path,
        Some("author"),
        None,
        &[
            "question",
            "answer",
            "QST-0001",
            "keep it",
            "--from-record",
            "DEC-0017",
        ],
    );
    without.assert_one_line_error();
    assert_eq!(read(&repo, "QST-0001").state(), QuestionState::Open);
    let run = with(
        &repo.path,
        Some("author"),
        None,
        &[
            "question",
            "answer",
            "QST-0001",
            "keep it",
            "--from-record",
            "DEC-0017",
            "--to",
            "local",
        ],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    let question = read(&repo, "QST-0001");
    assert_eq!(question.destination, Some(Destination::Local));
    assert_eq!(question.answer.unwrap().by, Answerer::Agent);
}

#[test]
fn a_refused_closing_leaves_no_decision_behind() {
    let repo = asked();
    let run = repo.run(&["answer", "QST-0001", "  ", "--to", "decision"]);
    run.assert_one_line_error();
    let run = with(
        &repo.path,
        Some("author"),
        None,
        &[
            "question",
            "answer",
            "QST-0001",
            " ",
            "--from-record",
            "DEC-0017",
            "--to",
            "decision",
        ],
    );
    run.assert_one_line_error();
    assert!(
        repo.store()
            .read::<Decision>(DecisionId::new(1))
            .unwrap()
            .is_none()
    );
}
