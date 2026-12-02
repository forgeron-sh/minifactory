//! MIS-0022 milestone 2: questions are stored like every other kind (DEC-0009, DEC-0017):
//! one ref per question under its identifier, a counter, the snapshot of each commit
//! equal to the replay of its history, and sync carrying their refs.

use minifactory_model::note::{NoteAuthor, NoteError, NoteLink, NoteScope};
use minifactory_model::{
    Answer, Drive, EntityId, EntityKind, HumanForm, MissionId, Question, QuestionError,
    QuestionEvent, QuestionId, QuestionState, Refusal, Role, SessionId, Snapshot, SnapshotIssue,
};
use minifactory_store::layout::{self, Named, counter_ref, ref_of};
use minifactory_store::{Record, RecordOf, Store, StoreError, Stray, StrayReason};

use crate::common::*;

const ASKED: u64 = 1_000_000;

fn qst(n: u32) -> QuestionId {
    QuestionId::new(n)
}

fn question(n: u32) -> Question {
    Question::ask(
        qst(n),
        mis(1),
        SessionId::new(2),
        Role::Coder,
        "Keep the old flag?\nIt is read by two tools.",
        vec!["yes".to_owned(), "no".to_owned()],
        at(ASKED),
    )
    .unwrap()
}

fn answer(seconds: u64, text: &str) -> RecordOf<Question> {
    Record::Event(QuestionEvent::Answered {
        at: at(seconds),
        text: text.to_owned(),
    })
}

/// QST-0001 allocated and created through the store.
fn created(store: &Store) -> minifactory_store::Head {
    assert_eq!(store.allocate::<QuestionId>(HUMAN_ACTOR).unwrap(), qst(1));
    store
        .append::<Question>(qst(1), None, &Record::Created(question(1)), HUMAN_ACTOR)
        .unwrap()
}

#[test]
fn a_question_lives_at_its_ref_and_its_counter() {
    assert_eq!(layout::folder(EntityKind::Question), "questions");
    assert_eq!(ref_of(qst(1)), "refs/minifactory/questions/QST-0001");
    assert_eq!(
        counter_ref(EntityKind::Question),
        "refs/minifactory/counters/questions"
    );
    assert_eq!(
        layout::named("refs/minifactory/questions/QST-0001"),
        Some(Named::Entity(EntityId::Question(qst(1))))
    );
    assert_eq!(
        layout::named("refs/minifactory/counters/questions"),
        Some(Named::Counter(EntityKind::Question))
    );
    // A question's identifier in another kind's folder, and another's in questions/.
    assert_eq!(layout::named("refs/minifactory/sessions/QST-0001"), None);
    assert_eq!(layout::named("refs/minifactory/questions/SES-0001"), None);

    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    assert_eq!(
        repo.ref_target("refs/minifactory/questions/QST-0001"),
        Some(head.to_string())
    );
    assert!(
        repo.ref_target("refs/minifactory/counters/questions")
            .is_some()
    );
    // Its own counter: other kinds still start at 1.
    assert_eq!(store.allocate::<QuestionId>(HUMAN_ACTOR).unwrap(), qst(2));
    assert_eq!(
        store.allocate::<SessionId>(HUMAN_ACTOR).unwrap(),
        SessionId::new(1)
    );
    assert_eq!(store.allocate::<MissionId>(HUMAN_ACTOR).unwrap(), mis(1));
}

#[test]
fn allocate_create_answer() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    let open = store.read::<Question>(qst(1)).unwrap().unwrap();
    assert_eq!(open.head, head);
    assert_eq!(open.snapshot, question(1));
    assert_eq!(open.snapshot.state(), QuestionState::Open);
    assert_eq!(store.replay::<Question>(qst(1)).unwrap(), Some(question(1)));

    let head = store
        .append::<Question>(qst(1), Some(head), &answer(ASKED + 60, "yes"), HUMAN_ACTOR)
        .unwrap();
    let expected = question(1)
        .replay(&[QuestionEvent::Answered {
            at: at(ASKED + 60),
            text: "yes".to_owned(),
        }])
        .unwrap();
    let read = store.read::<Question>(qst(1)).unwrap().unwrap();
    assert_eq!(read.head, head);
    assert_eq!(read.snapshot, expected);
    assert_eq!(
        read.snapshot.answer,
        Some(Answer {
            text: "yes".to_owned(),
            at: at(ASKED + 60)
        })
    );
    assert_eq!(read.snapshot.state(), QuestionState::Answered);
    assert_eq!(store.replay::<Question>(qst(1)).unwrap(), Some(expected));
    assert_eq!(store.verify::<Question>(qst(1)).unwrap(), None);
    assert_eq!(
        store.history::<Question>(qst(1)).unwrap(),
        vec![Record::Created(question(1)), answer(ASKED + 60, "yes")]
    );
    let log = store.log::<Question>(qst(1)).unwrap();
    assert_eq!(log.len(), 2);
    assert_eq!(log[1].head, head);
    assert_eq!(store.list::<QuestionId>().unwrap(), [qst(1)]);
}

#[test]
fn a_creation_is_an_asking() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, qst(1));
    let mut definition = question(1);
    definition.answer = Some(Answer {
        text: "yes".to_owned(),
        at: at(ASKED + 1),
    });
    store
        .append::<Question>(qst(1), None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<Question>(qst(1)).unwrap().unwrap().snapshot;
    assert_eq!(read, question(1));
}

#[test]
fn a_refused_answer_writes_nothing() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);

    // Before the question, and blank: refused on an open question.
    let before = repo.minifactory_refs();
    let earlier =
        store.append::<Question>(qst(1), Some(head), &answer(ASKED - 1, "yes"), HUMAN_ACTOR);
    assert!(
        matches!(
            earlier,
            Err(StoreError::Refused(Refusal::AnswerBeforeQuestion { .. }))
        ),
        "{earlier:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
    let blank = store.append::<Question>(qst(1), Some(head), &answer(ASKED + 1, " "), HUMAN_ACTOR);
    assert!(
        matches!(blank, Err(StoreError::Refused(Refusal::BlankAnswer { .. }))),
        "{blank:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);

    // A second answer, the same or another.
    let head = store
        .append::<Question>(qst(1), Some(head), &answer(ASKED + 60, "yes"), HUMAN_ACTOR)
        .unwrap();
    let before = repo.minifactory_refs();
    for record in [answer(ASKED + 120, "no"), answer(ASKED + 60, "yes")] {
        let second = store.append::<Question>(qst(1), Some(head), &record, HUMAN_ACTOR);
        assert!(
            matches!(
                second,
                Err(StoreError::Refused(Refusal::QuestionAnswered { .. }))
            ),
            "{second:?}"
        );
        assert_eq!(repo.minifactory_refs(), before);
    }
    assert_eq!(
        store.history::<Question>(qst(1)).unwrap(),
        vec![Record::Created(question(1)), answer(ASKED + 60, "yes")]
    );

    // An answer to a question that was never asked.
    allocated_up_to(&store, qst(2));
    let before = repo.minifactory_refs();
    let no_question = store.append::<Question>(qst(2), None, &answer(ASKED, "yes"), HUMAN_ACTOR);
    assert!(matches!(no_question, Err(StoreError::WrongRecord { .. })));
    assert_eq!(repo.minifactory_refs(), before);

    // A question asked by the human is refused at its creation.
    allocated_up_to(&store, qst(3));
    let before = repo.minifactory_refs();
    let mut human = question(3);
    human.role = Role::Human(HumanForm::Terminal);
    let refused = store.append::<Question>(qst(3), None, &Record::Created(human), HUMAN_ACTOR);
    assert!(
        matches!(
            refused,
            Err(StoreError::Invalid {
                issue: SnapshotIssue::Question {
                    error: QuestionError::Note(NoteError::HumanWithSession { .. }),
                    ..
                },
                ..
            })
        ),
        "{refused:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
    assert_eq!(store.read::<Question>(qst(3)).unwrap(), None);
}

#[test]
fn questions_are_listed_with_their_strays() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    repo.write_history::<Drive>("refs/minifactory/questions/QST-0002", &drive_history(1));
    repo.git(&[
        "update-ref",
        "refs/minifactory/questions/QST-2",
        &head.to_string(),
    ]);
    let listing = store.list::<QuestionId>().unwrap();
    assert_eq!(listing.ids, vec![qst(1)]);
    assert_eq!(
        listing.strays,
        vec![
            Stray {
                reference: "refs/minifactory/questions/QST-0002".to_owned(),
                reason: StrayReason::OtherEntity,
            },
            Stray {
                reference: "refs/minifactory/questions/QST-2".to_owned(),
                reason: StrayReason::Misnamed,
            },
        ]
    );
    // A question in a session's place is a stray of the sessions, not a session.
    repo.git(&[
        "update-ref",
        "refs/minifactory/sessions/SES-0001",
        &head.to_string(),
    ]);
    let sessions = store.list::<SessionId>().unwrap();
    assert!(sessions.ids.is_empty());
    assert_eq!(
        sessions.strays,
        vec![Stray {
            reference: "refs/minifactory/sessions/SES-0001".to_owned(),
            reason: StrayReason::OtherEntity,
        }]
    );
}

#[test]
fn a_question_reaches_a_second_clone_through_sync() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let head = created(&store);
    store
        .append::<Question>(qst(1), Some(head), &answer(ASKED + 60, "no"), HUMAN_ACTOR)
        .unwrap();
    store.sync("origin").unwrap();

    let other_path = pair.second_clone();
    let other = Store::open(&other_path).unwrap();
    assert_eq!(other.read::<Question>(qst(1)).unwrap(), None);
    other.sync("origin").unwrap();
    let here = store.read::<Question>(qst(1)).unwrap().unwrap();
    let there = other.read::<Question>(qst(1)).unwrap().unwrap();
    assert_eq!(there, here);
    assert_eq!(other.verify::<Question>(qst(1)).unwrap(), None);
    // The counter came too: the other clone takes the next number.
    assert_eq!(other.allocate::<QuestionId>(HUMAN_ACTOR).unwrap(), qst(2));
    assert_eq!(
        refs_of(&other_path)
            .into_iter()
            .filter(|(name, _)| name.contains("question"))
            .count(),
        2
    );
}

// MIS-0080 milestone 1: a question written before the base reads back as it was.

/// The pre-mission shape: exactly these keys, and no others.
const OLD_QUESTION: &str = r#"{"id":"QST-0001","mission":"MIS-0001","session":"SES-0002","role":"coder","text":"Keep the old flag?\nIt is read by two tools.","options":["yes","no"],"asked_at":1000000,"answer":null}"#;

fn old_record() -> String {
    format!(r#"{{"created":{OLD_QUESTION}}}"#)
}

/// QST-0001 written by hand in the old shape, with its counter, in the repository at `path`.
fn write_old(path: &std::path::Path) -> String {
    let commit = write_commit_at(
        path,
        "refs/minifactory/questions/QST-0001",
        None,
        &old_record(),
        OLD_QUESTION,
        "written by a test",
    );
    let store = Store::open(path).unwrap();
    allocated_up_to(&store, qst(1));
    commit
}

#[test]
fn a_question_ref_in_the_old_shape_reads_back_blocking_at_its_mission_with_no_links() {
    let repo = Repo::new();
    let commit = write_old(&repo.path);
    let store = repo.store();
    let read = store.read::<Question>(qst(1)).unwrap().unwrap();
    assert_eq!(read.head.to_string(), commit);
    assert_eq!(read.snapshot, question(1));
    assert_eq!(read.snapshot.mission, Some(mis(1)));
    assert_eq!(read.snapshot.session, Some(SessionId::new(2)));
    assert!(read.snapshot.blocking);
    assert!(read.snapshot.links.is_empty());
    assert_eq!(read.snapshot.initiative, None);
    assert_eq!(read.snapshot.scope(), NoteScope::Mission(mis(1)));
    assert_eq!(store.replay::<Question>(qst(1)).unwrap(), Some(question(1)));
    assert_eq!(store.verify::<Question>(qst(1)).unwrap(), None);
}

#[test]
fn an_answer_appended_to_an_old_question_reads_back_answered_and_verifies() {
    let repo = Repo::new();
    write_old(&repo.path);
    let store = repo.store();
    let head = store.read::<Question>(qst(1)).unwrap().unwrap().head;
    store
        .append::<Question>(qst(1), Some(head), &answer(ASKED + 60, "yes"), HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<Question>(qst(1)).unwrap().unwrap().snapshot;
    assert_eq!(read.state(), QuestionState::Answered);
    assert!(read.blocking);
    assert_eq!(read.mission, Some(mis(1)));
    assert_eq!(store.verify::<Question>(qst(1)).unwrap(), None);
}

#[test]
fn an_old_question_pushed_to_an_authority_reaches_a_second_clone_untampered() {
    let pair = Pair::new();
    write_old(&pair.clone);
    let store = Store::open(&pair.clone).unwrap();
    let fetched = store.sync("origin").unwrap();
    assert_eq!(fetched.tampered, []);
    let other_path = pair.second_clone();
    let other = Store::open(&other_path).unwrap();
    let fetched = other.sync("origin").unwrap();
    assert_eq!(fetched.tampered, []);
    let there = other.read::<Question>(qst(1)).unwrap().unwrap();
    assert_eq!(there.snapshot, question(1));
    assert!(there.snapshot.blocking);
    assert_eq!(there, store.read::<Question>(qst(1)).unwrap().unwrap());
    assert_eq!(other.verify::<Question>(qst(1)).unwrap(), None);
    // And an answer given on the first clone reaches the second as before.
    let head = store.read::<Question>(qst(1)).unwrap().unwrap().head;
    store
        .append::<Question>(qst(1), Some(head), &answer(ASKED + 60, "no"), HUMAN_ACTOR)
        .unwrap();
    store.sync("origin").unwrap();
    let fetched = other.sync("origin").unwrap();
    assert_eq!(fetched.tampered, []);
    assert_eq!(
        other
            .read::<Question>(qst(1))
            .unwrap()
            .unwrap()
            .snapshot
            .state(),
        QuestionState::Answered
    );
    assert_eq!(other.verify::<Question>(qst(1)).unwrap(), None);
}

#[test]
fn a_question_of_the_new_shape_is_stored_and_replayed_equal() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, qst(1));
    let written = Question::write(
        qst(1),
        NoteAuthor {
            role: Role::Human(HumanForm::Terminal),
            session: None,
        },
        None,
        NoteScope::Project,
        false,
        vec![NoteLink::Entity(EntityId::Mission(mis(1)))],
        "Which way?",
        Vec::new(),
        at(ASKED),
    )
    .unwrap();
    store
        .append::<Question>(qst(1), None, &Record::Created(written.clone()), HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<Question>(qst(1)).unwrap().unwrap().snapshot;
    assert_eq!(read, written);
    assert_eq!(store.replay::<Question>(qst(1)).unwrap(), Some(written));
    assert_eq!(store.verify::<Question>(qst(1)).unwrap(), None);
}

#[test]
fn a_question_at_an_initiative_is_stored_with_no_mission_replayed_equal_and_answered() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, qst(1));
    let initiative = minifactory_model::InitiativeId::new(1);
    let written = Question::write(
        qst(1),
        NoteAuthor {
            role: Role::Human(HumanForm::Terminal),
            session: None,
        },
        None,
        NoteScope::Initiative(initiative),
        false,
        Vec::new(),
        "Which way?",
        Vec::new(),
        at(ASKED),
    )
    .unwrap();
    let head = store
        .append::<Question>(qst(1), None, &Record::Created(written.clone()), HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<Question>(qst(1)).unwrap().unwrap().snapshot;
    assert_eq!(read, written);
    assert_eq!(read.mission, None);
    assert_eq!(read.initiative, Some(initiative));
    assert_eq!(read.scope(), NoteScope::Initiative(initiative));
    store
        .append::<Question>(qst(1), Some(head), &answer(ASKED + 60, "yes"), HUMAN_ACTOR)
        .unwrap();
    let answered = store.read::<Question>(qst(1)).unwrap().unwrap().snapshot;
    assert_eq!(answered.state(), QuestionState::Answered);
    assert_eq!(answered.initiative, Some(initiative));
    assert_eq!(store.verify::<Question>(qst(1)).unwrap(), None);
}
