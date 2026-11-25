//! MIS-0022: an agent session asks a question with `question ask`, the human answers it
//! with `question answer` (DEC-0017), and the read commands show it.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use minifactory_model::{
    Ending, MissionId, Question, QuestionId, QuestionState, Role, Session, SessionEvent, SessionId,
};
use minifactory_store::{Record, Store};

use crate::common::*;

const SESSION_VAR: &str = "MINIFACTORY_SESSION";

const AGENTS: [(&str, Role); 4] = [
    ("author", Role::Author),
    ("coder", Role::Coder),
    ("reviewer", Role::Reviewer),
    ("fixer", Role::Fixer),
];

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// A session of `role` on `mission`, started a minute ago, then `events`.
fn session(store: &Store, mission: MissionId, role: Role, events: &[SessionEvent]) -> SessionId {
    let id = store.allocate::<SessionId>().unwrap();
    let definition = Session::start(id, mission, role, "laptop", at(now() - 60), 300).unwrap();
    let mut head = store
        .append::<Session>(id, None, &Record::Created(definition))
        .unwrap();
    for event in events {
        head = store
            .append::<Session>(id, Some(head), &Record::Event(event.clone()))
            .unwrap();
    }
    id
}

/// The binary with an optional role marker and an optional session variable: neither
/// is inherited from the process that runs the tests.
fn with(dir: &Path, role: Option<&str>, session: Option<&str>, args: &[&str]) -> Run {
    let mut command = minifactory(dir);
    command.env_remove(SESSION_VAR);
    if let Some(role) = role {
        command.env("MINIFACTORY_ROLE", role);
    }
    if let Some(session) = session {
        command.env(SESSION_VAR, session);
    }
    let output = command.args(args).output().unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

/// `question ask` run by the session `session` of `role`, which must succeed.
fn ask(dir: &Path, role: &str, session: SessionId, args: &[&str]) -> Run {
    let mut all = vec!["question", "ask"];
    all.extend_from_slice(args);
    let run = with(dir, Some(role), Some(&session.to_string()), &all);
    assert_one_line(&run, &all);
    assert!(run.stderr.is_empty(), "{}", run.stderr);
    run
}

/// A refused command: exit 1, one line on stderr, and nothing written.
fn refused(dir: &Path, role: Option<&str>, session: Option<&str>, args: &[&str]) -> String {
    let before = state_of(dir);
    let run = with(dir, role, session, args);
    let line = run.assert_one_line_error().to_owned();
    assert_eq!(state_of(dir), before, "{args:?} wrote something");
    line
}

/// MIS-0001 and MIS-0002, a live coder session on MIS-0002.
fn seeded() -> (Repo, SessionId) {
    let repo = Repo::new();
    let store = repo.store();
    mission(&store, "First", 1);
    let (second, _) = mission(&store, "Second", 1);
    let coder = session(&store, second, Role::Coder, &[]);
    (repo, coder)
}

fn read(repo: &Repo, id: &str) -> Question {
    repo.store()
        .read::<Question>(id.parse::<QuestionId>().unwrap())
        .unwrap()
        .unwrap()
        .snapshot
}

// Milestone 3: asking.

#[test]
fn ask_creates_a_question_on_the_session_mission_for_each_role() {
    let repo = Repo::new();
    let store = repo.store();
    mission(&store, "First", 1);
    let (second, _) = mission(&store, "Second", 1);
    let mut number = 0;
    for (marker, role) in AGENTS {
        let id = session(&store, second, role, &[]);
        let before = now();

        let run = ask(&repo.path, marker, id, &[&format!("Which name, {marker}?")]);
        number += 1;
        let expected = format!("QST-{number:04}");
        assert!(run.stdout.contains(&expected), "{}", run.stdout);
        let question = read(&repo, &expected);
        assert_eq!(question.mission, second);
        assert_eq!(question.session, id);
        assert_eq!(question.role, role);
        assert_eq!(question.text, format!("Which name, {marker}?"));
        assert!(question.options.is_empty());
        assert_eq!(question.answer, None);
        assert_eq!(question.state(), QuestionState::Open);
        let asked = question.asked_at.as_unix_seconds();
        assert!(asked >= before && asked <= now(), "{asked}");

        let run = ask(
            &repo.path,
            marker,
            id,
            &["--json", "A second question\nover two lines"],
        );
        number += 1;
        let value = run.json();
        assert_eq!(value["id"], format!("QST-{number:04}"));
        assert_eq!(value["mission"], second.to_string());
        assert_eq!(value["session"], id.to_string());
        let question = read(&repo, &format!("QST-{number:04}"));
        assert_eq!(question.text, "A second question\nover two lines");
        assert_eq!(question.role, role);
    }
}

#[test]
fn ask_with_options_records_them() {
    let (repo, coder) = seeded();
    ask(
        &repo.path,
        "coder",
        coder,
        &[
            "Keep the old flag?",
            "--option",
            "yes",
            "--option",
            "no, drop it",
        ],
    );
    let question = read(&repo, "QST-0001");
    assert_eq!(question.options, ["yes", "no, drop it"]);
    let nine: Vec<String> = (1..=9).map(|n| format!("option {n}")).collect();
    let mut args = vec!["Nine?"];
    for option in &nine {
        args.extend(["--option", option.as_str()]);
    }
    ask(&repo.path, "coder", coder, &args);
    assert_eq!(read(&repo, "QST-0002").options, nine);
}

#[test]
fn ask_refuses_the_human() {
    let (repo, coder) = seeded();
    let line = refused(
        &repo.path,
        None,
        Some(&coder.to_string()),
        &["question", "ask", "Which name?"],
    );
    assert!(line.contains("a human decides and does not ask"), "{line}");
}

#[test]
fn ask_refuses_without_a_known_session() {
    let (repo, _) = seeded();
    let args = ["question", "ask", "Which name?"];
    let line = refused(&repo.path, Some("coder"), None, &args);
    assert!(line.contains(SESSION_VAR), "{line}");
    assert!(line.contains("not set"), "{line}");
    for malformed in ["SES-1", "MIS-0001", "", "ses-0001"] {
        let line = refused(&repo.path, Some("coder"), Some(malformed), &args);
        assert!(line.contains(SESSION_VAR), "{malformed:?}: {line}");
        assert!(line.contains(&format!("{malformed:?}")), "{line}");
    }
    let line = refused(&repo.path, Some("coder"), Some("SES-0009"), &args);
    assert!(line.contains("SES-0009"), "{line}");
    assert!(line.contains("does not exist"), "{line}");
}

#[test]
fn ask_refuses_a_session_that_is_not_live_or_not_its_role() {
    let (repo, coder) = seeded();
    let store = repo.store();
    let mission = MissionId::new(2);
    let ended = session(
        &store,
        mission,
        Role::Coder,
        &[SessionEvent::Ended {
            at: at(now()),
            how: Ending::Exited { code: 0 },
        }],
    );
    let lost = session(
        &store,
        mission,
        Role::Coder,
        &[SessionEvent::Lost { at: at(now()) }],
    );
    let args = ["question", "ask", "Which name?"];
    let line = refused(&repo.path, Some("coder"), Some(&ended.to_string()), &args);
    assert!(line.contains(&ended.to_string()), "{line}");
    assert!(line.contains("has ended"), "{line}");
    let line = refused(&repo.path, Some("coder"), Some(&lost.to_string()), &args);
    assert!(line.contains(&lost.to_string()), "{line}");
    assert!(line.contains("was lost"), "{line}");
    for marker in ["author", "reviewer", "fixer"] {
        let line = refused(&repo.path, Some(marker), Some(&coder.to_string()), &args);
        assert!(line.contains(&coder.to_string()), "{line}");
        assert!(line.contains("coder"), "{line}");
        assert!(line.contains(marker), "{line}");
    }
}

#[test]
fn ask_refuses_each_field_rule() {
    let (repo, coder) = seeded();
    let session = coder.to_string();
    let ten: Vec<String> = (1..=10).map(|n| format!("option {n}")).collect();
    let mut too_many = vec!["question", "ask", "Which?"];
    for option in &ten {
        too_many.extend(["--option", option.as_str()]);
    }
    let cases: [(Vec<&str>, &str); 7] = [
        (vec!["question", "ask", ""], "cannot be blank"),
        (vec!["question", "ask", " \n "], "cannot be blank"),
        (too_many, "at most 9 options, not 10"),
        (
            vec![
                "question", "ask", "Which?", "--option", "yes", "--option", "",
            ],
            "option 2 is blank",
        ),
        (
            vec!["question", "ask", "Which?", "--option", "  "],
            "option 1 is blank",
        ),
        (
            vec!["question", "ask", "Which?", "--option", "yes\nno"],
            "option 1 holds a line break",
        ),
        (
            vec![
                "question", "ask", "Which?", "--option", "yes", "--option", "no", "--option", "yes",
            ],
            "options 1 and 3 are the same",
        ),
    ];
    for (args, expected) in cases {
        let line = refused(&repo.path, Some("coder"), Some(&session), &args);
        assert!(line.contains(expected), "{args:?}: {line}");
    }
}

// Milestone 3: answering.

#[test]
fn answer_records_the_answer() {
    let (repo, coder) = seeded();
    ask(&repo.path, "coder", coder, &["Keep it?", "--option", "yes"]);
    let before = now();
    let run = step(&repo.path, &["question", "answer", "QST-0001", "yes"]);
    assert!(run.stdout.contains("QST-0001"), "{}", run.stdout);
    assert!(run.stdout.contains("answered"), "{}", run.stdout);
    let question = read(&repo, "QST-0001");
    assert_eq!(question.state(), QuestionState::Answered);
    let answer = question.answer.unwrap();
    assert_eq!(answer.text, "yes");
    let at = answer.at.as_unix_seconds();
    assert!(at >= before && at <= now(), "{at}");

    ask(&repo.path, "coder", coder, &["Another?"]);
    let run = step(
        &repo.path,
        &["question", "answer", "QST-0002", "no\nnot now", "--json"],
    );
    let value = run.json();
    assert_eq!(value["id"], "QST-0002");
    assert_eq!(value["state"], "answered");
    assert_eq!(read(&repo, "QST-0002").answer.unwrap().text, "no\nnot now");
}

#[test]
fn answer_refuses_each_agent_role() {
    let (repo, coder) = seeded();
    ask(&repo.path, "coder", coder, &["Keep it?"]);
    for (marker, _) in AGENTS {
        let line = refused(
            &repo.path,
            Some(marker),
            Some(&coder.to_string()),
            &["question", "answer", "QST-0001", "yes"],
        );
        assert!(line.contains("human gate"), "{line}");
        assert!(line.contains(&format!("agent:{marker}")), "{line}");
    }
    assert_eq!(read(&repo, "QST-0001").answer, None);
}

#[test]
fn answer_refuses_an_answered_question_naming_when() {
    let (repo, coder) = seeded();
    ask(&repo.path, "coder", coder, &["Keep it?"]);
    let run = step(&repo.path, &["question", "answer", "QST-0001", "yes"]);
    let when = run
        .stdout
        .split_whitespace()
        .find(|word| word.ends_with('Z') && word.contains('T'))
        .unwrap_or_else(|| panic!("no time in {}", run.stdout))
        .to_owned();
    for again in ["no", "yes"] {
        let line = refused(
            &repo.path,
            None,
            None,
            &["question", "answer", "QST-0001", again],
        );
        assert!(line.contains("already answered"), "{line}");
        assert!(line.contains(&when), "{line} lacks {when}");
    }
    assert_eq!(read(&repo, "QST-0001").answer.unwrap().text, "yes");
}

#[test]
fn answer_refuses_an_unknown_question_and_a_blank_answer() {
    let (repo, coder) = seeded();
    ask(&repo.path, "coder", coder, &["Keep it?"]);
    let line = refused(
        &repo.path,
        None,
        None,
        &["question", "answer", "QST-0009", "yes"],
    );
    assert!(line.contains("QST-0009"), "{line}");
    assert!(line.contains("does not exist"), "{line}");
    let line = refused(
        &repo.path,
        None,
        None,
        &["question", "answer", "QST-1", "yes"],
    );
    assert!(line.contains("QST-1"), "{line}");
    for blank in ["", "  ", "\n"] {
        let line = refused(
            &repo.path,
            None,
            None,
            &["question", "answer", "QST-0001", blank],
        );
        assert!(line.contains("blank"), "{blank:?}: {line}");
    }
    assert_eq!(read(&repo, "QST-0001").answer, None);
}

#[test]
fn ask_and_answer_push_nothing() {
    let pair = Pair::new();
    assert_eq!(run(&pair.a, &["init"]).code, 0);
    let store = Store::open(&pair.a).unwrap();
    let (id, _) = mission(&store, "Pushed", 1);
    let coder = session(&store, id, Role::Coder, &[]);
    assert_eq!(run(&pair.a, &["sync"]).code, 0);
    let authority = Pair::refs(&pair.authority);

    ask(&pair.a, "coder", coder, &["Keep it?"]);
    step(&pair.a, &["question", "answer", "QST-0001", "yes"]);
    assert_eq!(Pair::refs(&pair.authority), authority);
    assert!(
        Pair::refs(&pair.a)
            .iter()
            .any(|line| line.starts_with("refs/minifactory/questions/QST-0001 "))
    );
}
