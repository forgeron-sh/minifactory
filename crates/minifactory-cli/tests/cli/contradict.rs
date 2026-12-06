//! MIS-0192 milestone 1: `question contradict` records the human's answer over an
//! assumption and sends back the missions that relied on it (DEC-0066).

use std::num::NonZeroU32;

use minifactory_cli::state::Store;
use minifactory_model::{
    Answerer, EntityId, Milestone, MilestoneSnapshot, Mission, MissionId, MissionSnapshot,
    MissionState, Question, QuestionId, QuestionState, Role, SessionId,
};
use minifactory_store::Record;

use crate::common::*;
use crate::questions::{now, read, session};

/// A mission in review that names `question`, if it does, with a coder session.
fn reviewed(store: &Store, title: &str, names: Option<QuestionId>, ran: bool) -> MissionId {
    let id = store.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
    let milestone = store
        .allocate::<minifactory_model::MilestoneId>(HUMAN_ACTOR)
        .unwrap();
    let mut definition = Mission::new(id, title).with_body(BODY);
    definition.milestones = vec![milestone];
    definition.links = names.into_iter().map(EntityId::Question).collect();
    store
        .append::<MissionSnapshot>(id, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    store
        .append::<MilestoneSnapshot>(
            milestone,
            None,
            &Record::Created(
                Milestone::new(milestone, id, NonZeroU32::new(1).unwrap(), "milestone 1")
                    .with_body(BODY),
            ),
            HUMAN_ACTOR,
        )
        .unwrap();
    to_review(store, id, &[milestone]);
    if ran {
        session(store, id, Role::Coder, &[]);
    }
    id
}

fn state(store: &Store, mission: MissionId) -> (MissionState, u8) {
    let snapshot = store
        .read::<MissionSnapshot>(mission)
        .unwrap()
        .unwrap()
        .snapshot;
    (snapshot.state, snapshot.round)
}

/// QST-0001, asked by `asker`'s session, not blocking, assuming; assumed when `assumed`.
fn assumption(repo: &Repo, asker: MissionId, session: SessionId, assumed: bool) -> QuestionId {
    let store = &repo.store();
    let id = store.allocate::<QuestionId>(HUMAN_ACTOR).unwrap();
    let asked = Question::ask(
        id,
        asker,
        session,
        Role::Coder,
        "Keep the old flag?",
        Vec::new(),
        at(now() - 3 * 86_400),
    )
    .unwrap();
    let question = Question {
        blocking: false,
        ..asked
    }
    .assuming("keep it")
    .unwrap();
    store
        .append::<Question>(id, None, &Record::Created(question), Role::Coder)
        .unwrap();
    if assumed {
        // Only the server's sweep writes an assumption, once the delay has passed.
        let project = repo.served.server.project(PROJECT).unwrap();
        tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(minifactory_server::sweep::sweep(&project, at(now())))
            .unwrap();
    }
    id
}

#[test]
fn contradicting_an_assumption_sends_back_the_missions_that_relied_on_it_and_no_other() {
    let repo = Repo::new();
    let store = repo.store();
    // QST-0001 is asked by MIS-0001, which exists first.
    let question = QuestionId::new(1);
    let asker = reviewed(&store, "Asked it", None, true);
    let asked_from = session(&store, asker, Role::Coder, &[]);
    assert_eq!(assumption(&repo, asker, asked_from, true), question);
    let naming = reviewed(&store, "Names it", Some(question), true);
    let stranger = reviewed(&store, "Never heard of it", None, true);
    let idle = reviewed(&store, "Names it but never ran", Some(question), false);

    let run = repo.run(&["question", "contradict", "QST-0001", "drop the flag"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains(&asker.to_string()), "{}", run.stdout);
    assert!(run.stdout.contains(&naming.to_string()), "{}", run.stdout);

    let after = read(&repo, "QST-0001");
    assert_eq!(after.state(), QuestionState::Answered);
    let answer = after.answer.unwrap();
    assert_eq!(
        (answer.by, answer.text.as_str()),
        (Answerer::Human, "drop the flag")
    );
    assert_eq!(after.superseded.unwrap().by, Answerer::Nobody);

    assert_eq!(state(&store, asker), (MissionState::Running, 1));
    assert_eq!(state(&store, naming), (MissionState::Running, 1));
    assert_eq!(state(&store, stranger), (MissionState::Review, 0));
    assert_eq!(state(&store, idle), (MissionState::Review, 0));
    let item = store.read_board(naming).unwrap();
    let fixes = item.board().fixes();
    assert_eq!(fixes.len(), 1);
    assert!(
        fixes
            .first()
            .is_some_and(|fix| fix.item.title.contains("QST-0001"))
    );
}

#[test]
fn contradicting_an_answered_or_an_open_question_is_refused_and_writes_nothing() {
    let repo = Repo::new();
    let store = repo.store();
    let asker = reviewed(&store, "Asked it", None, true);
    let asked_from = session(&store, asker, Role::Coder, &[]);
    let open = assumption(&repo, asker, asked_from, false);
    let before = state_of(&repo.path);
    let run = repo.run(&["question", "contradict", &open.to_string(), "no"]);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(run.stderr.contains("not assumed"), "{}", run.stderr);
    assert_eq!(state_of(&repo.path), before);
    assert_eq!(state(&store, asker), (MissionState::Review, 0));

    let answered = repo.run(&["answer", &open.to_string(), "yes", "--to", "local"]);
    assert_eq!(answered.code, 0, "{}", answered.stderr);
    let before = state_of(&repo.path);
    let run = repo.run(&["question", "contradict", &open.to_string(), "no"]);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn only_the_human_contradicts() {
    let repo = Repo::new();
    let store = repo.store();
    let asker = reviewed(&store, "Asked it", None, true);
    let asked_from = session(&store, asker, Role::Coder, &[]);
    let id = assumption(&repo, asker, asked_from, true);
    let before = state_of(&repo.path);
    let mut command = minifactory(&repo.path);
    let output = command
        .env("MINIFACTORY_ROLE", "author")
        .args(["question", "contradict", &id.to_string(), "no"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(state_of(&repo.path), before);
}
