//! MIS-0022: an agent session asks a question with `question ask`, the human answers it
//! with `question answer` (DEC-0017), and the read commands show it.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use minifactory_cli::state::Store;
use minifactory_model::{
    Ending, MissionId, Question, QuestionId, QuestionState, Role, Session, SessionEvent, SessionId,
};
use minifactory_store::Record;

use crate::common::*;

const SESSION_VAR: &str = "MINIFACTORY_SESSION";

const AGENTS: [(&str, Role); 4] = [
    ("author", Role::Author),
    ("coder", Role::Coder),
    ("reviewer", Role::Reviewer),
    ("fixer", Role::Fixer),
];

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// A session of `role` on `mission`, started a minute ago, then `events`.
pub fn session(
    store: &Store,
    mission: MissionId,
    role: Role,
    events: &[SessionEvent],
) -> SessionId {
    session_from(store, mission, role, now() - 60, events)
}

/// Like `session`, started at the given second, so a test fixes the clock it measures from.
fn session_from(
    store: &Store,
    mission: MissionId,
    role: Role,
    started: u64,
    events: &[SessionEvent],
) -> SessionId {
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let definition = Session::start(id, mission, role, "laptop", at(started), 300).unwrap();
    let mut head = store
        .append::<Session>(id, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    for event in events {
        head = store
            .append::<Session>(id, Some(head), &Record::Event(event.clone()), HUMAN_ACTOR)
            .unwrap();
    }
    id
}

/// The binary with an optional role marker and an optional session variable: neither
/// is inherited from the process that runs the tests.
pub fn with(dir: &Path, role: Option<&str>, session: Option<&str>, args: &[&str]) -> Run {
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
pub fn ask(dir: &Path, role: &str, session: SessionId, args: &[&str]) -> Run {
    let mut all = vec!["question", "ask"];
    all.extend_from_slice(args);
    let run = with(dir, Some(role), Some(&session.to_string()), &all);
    assert_one_line(&run, &all);
    assert!(run.stderr.is_empty(), "{}", run.stderr);
    run
}

/// `ask`, then the author passes the question on, so it waits for the human (DEC-0066).
pub fn ask_to_human(dir: &Path, role: &str, session: SessionId, args: &[&str]) {
    let run = ask(dir, role, session, args);
    let id = run
        .stdout
        .split_whitespace()
        .find(|word| word.starts_with("QST-"))
        .unwrap_or_else(|| panic!("no question in {:?}", run.stdout))
        .to_owned();
    let declined = with(
        dir,
        Some("author"),
        None,
        &["question", "decline", &id, "no record covers it"],
    );
    assert_eq!(declined.code, 0, "{}", declined.stderr);
}

/// A command that failed: exit 1, one line on stderr, and nothing written.
fn refused(dir: &Path, role: Option<&str>, session: Option<&str>, args: &[&str]) -> String {
    let before = state_of(dir);
    let run = with(dir, role, session, args);
    let line = run.assert_one_line_error().to_owned();
    assert_eq!(state_of(dir), before, "{args:?} wrote something");
    line
}

/// A command line that names a malformed identifier: exit 2, one line, nothing written.
fn malformed(dir: &Path, args: &[&str]) -> String {
    let before = state_of(dir);
    let run = with(dir, None, None, args);
    let line = run.assert_usage_error().to_owned();
    assert_eq!(state_of(dir), before, "{args:?} wrote something");
    line
}

/// A command refused for who runs it: exit 3, one line on stderr, nothing written.
fn refused_for_who(dir: &Path, role: Option<&str>, session: Option<&str>, args: &[&str]) -> String {
    let before = state_of(dir);
    let run = with(dir, role, session, args);
    let line = run.assert_one_line_refusal().to_owned();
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

pub fn read(repo: &Repo, id: &str) -> Question {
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
        assert_eq!(question.mission, Some(second));
        assert_eq!(question.session, Some(id));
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
    // One start second for the whole test: the loss is placed from it, never from a
    // second read of the clock that the second boundary can move.
    let started = now() - 60;
    let lost = session_from(
        &store,
        mission,
        Role::Coder,
        started,
        // Several intervals past the stale boundary (three intervals), not on it.
        &[SessionEvent::Lost {
            at: at(started + 6 * 300),
        }],
    );
    // One second before the boundary the session still runs by its own heartbeat, so a
    // loss recorded then is refused.
    let live = session_from(&store, mission, Role::Coder, started, &[]);
    let head = store.head(live).unwrap();
    let early = store.append::<Session>(
        live,
        head,
        &Record::Event(SessionEvent::Lost {
            at: at(started + 3 * 300 - 1),
        }),
        HUMAN_ACTOR,
    );
    let refusal = format!("{early:?}");
    assert!(
        refusal.contains("still runs") && refusal.contains("cannot be recorded as lost"),
        "a session one second short of stale is not lost: {refusal}"
    );
    // On the boundary itself the loss is accepted, so the refusal above is the rule and
    // not any error.
    let on_boundary = store.append::<Session>(
        live,
        head,
        &Record::Event(SessionEvent::Lost {
            at: at(started + 3 * 300),
        }),
        HUMAN_ACTOR,
    );
    assert!(on_boundary.is_ok(), "{on_boundary:?}");
    let args = ["question", "ask", "Which name?"];
    let line = refused(&repo.path, Some("coder"), Some(&ended.to_string()), &args);
    assert!(line.contains(&ended.to_string()), "{line}");
    assert!(line.contains("has ended"), "{line}");
    let line = refused(&repo.path, Some("coder"), Some(&lost.to_string()), &args);
    assert!(line.contains(&lost.to_string()), "{line}");
    assert!(line.contains("was lost"), "{line}");
    for marker in ["author", "reviewer", "fixer"] {
        let line = refused_for_who(&repo.path, Some(marker), Some(&coder.to_string()), &args);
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
    let run = step(&repo.path, &["answer", "QST-0001", "yes", "--to", "local"]);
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
        &[
            "answer",
            "QST-0002",
            "no\nnot now",
            "--to",
            "local",
            "--json",
        ],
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
        let line = refused_for_who(
            &repo.path,
            Some(marker),
            Some(&coder.to_string()),
            &["answer", "QST-0001", "yes"],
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
    let run = step(&repo.path, &["answer", "QST-0001", "yes", "--to", "local"]);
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
            &["answer", "QST-0001", again, "--to", "local"],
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
        &["answer", "QST-0009", "yes", "--to", "local"],
    );
    assert!(line.contains("QST-0009"), "{line}");
    assert!(line.contains("does not exist"), "{line}");
    let line = malformed(&repo.path, &["answer", "QST-1", "yes", "--to", "local"]);
    assert!(line.contains("QST-1"), "{line}");
    for blank in ["", "  ", "\n"] {
        let line = refused(
            &repo.path,
            None,
            None,
            &["answer", "QST-0001", blank, "--to", "local"],
        );
        assert!(line.contains("blank"), "{blank:?}: {line}");
    }
    assert_eq!(read(&repo, "QST-0001").answer, None);
}

// Milestone 4: the read commands.

/// MIS-0001 with a coder session, MIS-0002 with a reviewer session, MIS-0003 with none.
///
/// - QST-0001 on MIS-0001, two lines and two options, answered `yes`.
/// - QST-0002 on MIS-0002, open.
/// - QST-0003 on MIS-0001, open.
///
/// Returns the time of the answer as `question answer` printed it.
fn asked_and_answered() -> (Repo, String) {
    let repo = Repo::new();
    let store = repo.store();
    let (first, _) = mission(&store, "First", 1);
    let (second, _) = mission(&store, "Second", 1);
    mission(&store, "Third", 1);
    let coder = session(&store, first, Role::Coder, &[]);
    let reviewer = session(&store, second, Role::Reviewer, &[]);
    ask(
        &repo.path,
        "coder",
        coder,
        &[
            "Keep the old flag?\nIt is read by two tools.",
            "--option",
            "yes",
            "--option",
            "no",
        ],
    );
    ask(&repo.path, "reviewer", reviewer, &["Other mission?"]);
    ask(&repo.path, "coder", coder, &["Still open?"]);
    let run = step(&repo.path, &["answer", "QST-0001", "yes", "--to", "local"]);
    let when = run
        .stdout
        .split_whitespace()
        .find(|word| word.ends_with('Z') && word.contains('T'))
        .unwrap_or_else(|| panic!("no time in {}", run.stdout))
        .to_owned();
    (repo, when)
}

fn ok(repo: &Repo, args: &[&str]) -> Run {
    let run = repo.run(args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    assert!(run.stderr.is_empty(), "{args:?}: {}", run.stderr);
    run
}

fn ids(value: &serde_json::Value) -> Vec<String> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|entity| entity["id"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn list_filters_by_state_and_mission() {
    let (repo, _) = asked_and_answered();
    for (filter, expected) in [
        (None, &["QST-0001", "QST-0002", "QST-0003"][..]),
        (Some("state=open"), &["QST-0002", "QST-0003"][..]),
        (Some("state=answered"), &["QST-0001"][..]),
        (Some("mission=MIS-0001"), &["QST-0001", "QST-0003"][..]),
        (Some("mission=MIS-0002"), &["QST-0002"][..]),
        (Some("mission=MIS-0003"), &[][..]),
    ] {
        let mut args = vec!["list", "questions"];
        if let Some((flag, value)) = filter.and_then(|filter| filter.split_once('=')) {
            args.extend([
                if flag == "state" {
                    "--state"
                } else {
                    "--mission"
                },
                value,
            ]);
        }
        let text = ok(&repo, &args).stdout;
        let lines: Vec<&str> = text.lines().filter(|line| line.contains("QST-")).collect();
        assert_eq!(lines.len(), expected.len(), "{filter:?}: {text}");
        for (line, id) in lines.iter().zip(expected) {
            assert!(
                line.starts_with(&format!("question {id}")),
                "{filter:?}: {line}"
            );
        }
        args.push("--json");
        let rows = ok(&repo, &args).json_lines();
        assert_eq!(
            rows.iter()
                .map(|row| row["id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            expected,
            "{filter:?}"
        );
        for entity in &rows {
            let id = entity["id"].as_str().unwrap();
            let state = if id == "QST-0001" { "answered" } else { "open" };
            assert_eq!(entity["state"], state, "{id}");
            assert!(text.contains(&format!("question {id} {state}")), "{text}");
        }
    }
    for (bad, code) in [
        (&["--state", "closed"][..], 1),
        (&["--mission", "MIS-1"], 2),
    ] {
        let before = state_of(&repo.path);
        let mut args = vec!["list", "questions"];
        args.extend(bad);
        let run = repo.run(&args);
        run.assert_one_line_with_code(code);
        assert_eq!(state_of(&repo.path), before);
    }
    // The old filter and a filter by role are the parser's refusals.
    for bad in [&["--where", "state=open"][..], &["--role", "coder"]] {
        let mut args = vec!["list", "questions"];
        args.extend(bad);
        repo.run(&args).assert_usage_error();
    }
}

#[test]
fn a_plain_question_row_has_its_fields_in_order_and_its_title_last() {
    // `<kind> <id> <state> mission session role asked options answered <title>`.
    let (repo, answered) = asked_and_answered();
    let text = ok(&repo, &["list", "questions"]).stdout;
    let words = |id: &str| -> Vec<String> {
        text.lines()
            .find(|line| line.contains(id))
            .unwrap()
            .split(' ')
            .map(ToOwned::to_owned)
            .collect()
    };
    let first = words("QST-0001");
    assert_eq!(
        first[..5],
        ["question", "QST-0001", "answered", "MIS-0001", "SES-0001"]
    );
    assert_eq!(first[5], "coder");
    assert!(
        first[6].ends_with('Z') && first[6].contains('T'),
        "{first:?}"
    );
    assert_eq!(first[7], "2");
    assert_eq!(first[8], answered);
    assert_eq!(first[9..], ["Keep", "the", "old", "flag?"]);
    // Open, with no option: the options are 0 and the answer is empty.
    let open = words("QST-0002");
    assert_eq!(open[..3], ["question", "QST-0002", "open"]);
    assert_eq!(open[3], "MIS-0002");
    assert_eq!(open[7..9], ["0", "-"]);
    assert_eq!(open[9..], ["Other", "mission?"]);
}

#[test]
fn show_an_open_and_an_answered_question() {
    let (repo, _when) = asked_and_answered();
    let text = ok(&repo, &["show", "QST-0001"]).stdout;
    for expected in [
        "question QST-0001 answered",
        "text Keep the old flag?",
        "text It is read by two tools.",
        "options yes",
        "options no",
        "session SES-0001",
        "mission MIS-0001",
        "answer text yes",
    ] {
        assert!(
            text.lines().any(|line| line == expected),
            "lacks {expected:?}:\n{text}"
        );
    }
    let at = read(&repo, "QST-0001").answer.unwrap().at.as_unix_seconds();
    assert!(
        text.lines().any(|line| line == format!("answer at {at}")),
        "{text}"
    );
    let value = ok(&repo, &["show", "QST-0001", "--json"]).json();
    assert_eq!(value["id"], "QST-0001");
    assert_eq!(value["kind"], "question");
    assert_eq!(value["state"], "answered");
    assert_eq!(
        value["text"],
        "Keep the old flag?\nIt is read by two tools."
    );
    assert_eq!(value["options"], serde_json::json!(["yes", "no"]));
    assert_eq!(value["session"], "SES-0001");
    assert_eq!(value["mission"], "MIS-0001");
    assert_eq!(value["role"], "coder");
    assert_eq!(value["answer"]["text"], "yes");
    let at = read(&repo, "QST-0001").answer.unwrap().at.as_unix_seconds();
    assert_eq!(value["answer"]["at"], at);
    let relations: Vec<(&str, &str)> = value["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| {
            (
                link["relation"].as_str().unwrap(),
                link["id"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        relations,
        [("mission", "MIS-0001"), ("session", "SES-0001")]
    );

    let text = ok(&repo, &["show", "QST-0003"]).stdout;
    for expected in [
        "question QST-0003 open",
        "text Still open?",
        "options none",
        "answer none",
        "session SES-0001",
    ] {
        assert!(
            text.lines().any(|line| line == expected),
            "lacks {expected:?}:\n{text}"
        );
    }
    let value = ok(&repo, &["show", "QST-0003", "--json"]).json();
    assert_eq!(value["state"], "open");
    assert_eq!(value["options"], serde_json::json!([]));
    assert_eq!(value["answer"], serde_json::Value::Null);
}

#[test]
fn log_gives_the_question_and_its_answer() {
    let (repo, _) = asked_and_answered();
    let value = ok(&repo, &["log", "QST-0001", "--json"]).json();
    let events: Vec<&str> = value
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["event"].as_str().unwrap())
        .collect();
    assert_eq!(events, ["created", "answered"]);
    assert_eq!(
        value[0]["record"]["created"]["text"],
        "Keep the old flag?\nIt is read by two tools."
    );
    assert_eq!(value[1]["record"]["event"]["answered"]["text"], "yes");
    let text = ok(&repo, &["log", "QST-0001"]).stdout;
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(lines[0].contains("QST-0001") && lines[0].contains("created"));
    assert!(lines[1].contains("QST-0001") && lines[1].contains("answered"));

    let value = ok(&repo, &["log", "QST-0003", "--json"]).json();
    assert_eq!(value.as_array().unwrap().len(), 1);
    assert_eq!(value[0]["event"], "created");
    let text = ok(&repo, &["log", "QST-0003"]).stdout;
    assert_eq!(text.lines().count(), 1, "{text}");
    assert!(text.contains("created"), "{text}");
}

#[test]
fn board_lists_the_mission_questions() {
    let (repo, _) = asked_and_answered();
    let text = ok(&repo, &["show", "MIS-0001"]).stdout;
    let lines: Vec<&str> = text.lines().collect();
    let section: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| line.starts_with("question "))
        .collect();
    assert_eq!(section.len(), 2, "{text}");
    assert!(section[0].contains("QST-0001") && section[0].contains("answered"));
    assert!(section[0].contains("Keep the old flag?"), "{}", section[0]);
    assert!(section[1].contains("QST-0003") && section[1].contains("open"));
    assert!(!text.contains("QST-0002"), "{text}");
    let value = ok(&repo, &["show", "MIS-0001", "--json"]).json();
    assert_eq!(ids(&value["questions"]), ["QST-0001", "QST-0003"]);
    let states: Vec<&str> = value["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|question| question["state"].as_str().unwrap())
        .collect();
    assert_eq!(states, ["answered", "open"]);

    let value = ok(&repo, &["show", "MIS-0002", "--json"]).json();
    assert_eq!(ids(&value["questions"]), ["QST-0002"]);
    assert_eq!(value["questions"][0]["state"], "open");

    let text = ok(&repo, &["show", "MIS-0003"]).stdout;
    assert!(
        !text.lines().any(|line| line.starts_with("question ")),
        "{text}"
    );
    let value = ok(&repo, &["show", "MIS-0003", "--json"]).json();
    assert_eq!(value["questions"], serde_json::json!([]));
}

#[test]
fn reading_questions_writes_nothing() {
    let (repo, _) = asked_and_answered();
    let before = state_of(&repo.path);
    for args in [
        &["list", "questions"][..],
        &["list", "questions", "--state", "open"],
        &["list", "questions", "--mission", "MIS-0001", "--json"],
        &["show", "QST-0001"],
        &["show", "QST-0003", "--json"],
        &["log", "QST-0001"],
        &["log", "QST-0001", "--json"],
        &["log"],
        &["show", "MIS-0001"],
        &["show", "MIS-0001", "--json"],
        &[],
        &["--json"],
    ] {
        ok(&repo, args);
        assert_eq!(state_of(&repo.path), before, "{args:?}");
    }
}

// MIS-0055 (DEC-0032): the actor of a question's records.

#[test]
fn a_question_names_the_agent_that_asked_it_and_the_human_that_answered() {
    let (repo, coder) = seeded();
    ask(&repo.path, "coder", coder, &["which one?"]);
    assert_eq!(actors(&repo.path, "QST-0001"), ["agent:coder"]);
    let run = with(
        &repo.path,
        None,
        None,
        &["answer", "QST-0001", "this one", "--to", "local"],
    );
    assert_one_line(&run, &["answer"]);
    assert_eq!(actors(&repo.path, "QST-0001"), ["agent:coder", "human"]);
}

// MIS-0080 milestone 2: a scope, links and `blocking`, and the human asks.

/// The human's command, with no role marker and no session.
fn human(dir: &Path, args: &[&str]) -> Run {
    with(dir, None, None, args)
}

/// MIS-0001 and MIS-0002, a live session of each role on MIS-0002, and a drive for links.
fn with_every_role() -> (Repo, Vec<(&'static str, Role, SessionId)>) {
    let repo = Repo::new();
    let store = repo.store();
    mission(&store, "First", 1);
    let (second, _) = mission(&store, "Second", 1);
    step(
        &repo.path,
        &[
            "drive", "create", "--name", "notes", "--scope", "shared", "--layout", "free",
        ],
    );
    let sessions = AGENTS
        .iter()
        .map(|(marker, role)| (*marker, *role, session(&store, second, *role, &[])))
        .collect();
    (repo, sessions)
}

fn ask_args<'a>(text: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["question", "ask", text];
    args.extend_from_slice(extra);
    args
}

#[test]
fn an_agent_with_no_new_option_asks_as_before_a_blocking_question_at_its_mission() {
    let (repo, sessions) = with_every_role();
    for (number, (marker, role, id)) in sessions.iter().enumerate() {
        let run = ask(&repo.path, marker, *id, &["Which name?\nSecond line."]);
        let qst = format!("QST-{:04}", number + 1);
        assert_eq!(
            run.stdout.trim_end(),
            format!("question {qst} asked MIS-0002 {id} Which name?")
        );
        let question = read(&repo, &qst);
        assert_eq!(question.mission, Some(MissionId::new(2)));
        assert_eq!(question.session, Some(*id));
        assert_eq!(question.role, *role);
        assert!(question.blocking, "{marker}");
        assert!(question.links.is_empty());
    }
}

#[test]
fn an_agent_records_blocking_false_and_true_as_asked() {
    let (repo, sessions) = with_every_role();
    let mut number = 0;
    for (marker, _, id) in &sessions {
        for (value, expected) in [("false", false), ("true", true)] {
            ask(&repo.path, marker, *id, &["Which?", "--blocking", value]);
            number += 1;
            assert_eq!(
                read(&repo, &format!("QST-{number:04}")).blocking,
                expected,
                "{marker} {value}"
            );
        }
        // At its own mission named by its identifier, the default is still blocking.
        ask(&repo.path, marker, *id, &["Which?", "--scope", "MIS-0002"]);
        number += 1;
        assert!(
            read(&repo, &format!("QST-{number:04}")).blocking,
            "{marker}"
        );
    }
}

#[test]
fn a_reviewer_asks_at_the_project_with_no_mission_and_no_blocking() {
    let (repo, sessions) = with_every_role();
    let (_, _, reviewer) = sessions[2];
    let run = ask(
        &repo.path,
        "reviewer",
        reviewer,
        &["Is this wanted?", "--scope", "project"],
    );
    assert_eq!(
        run.stdout.trim_end(),
        format!("question QST-0001 asked project {reviewer} Is this wanted?")
    );
    let question = read(&repo, "QST-0001");
    assert_eq!(question.mission, None);
    assert_eq!(question.session, Some(reviewer));
    assert_eq!(question.role, Role::Reviewer);
    assert!(!question.blocking);
    // Explicitly false, at the project, is the same.
    ask(
        &repo.path,
        "reviewer",
        reviewer,
        &["Again?", "--scope", "project", "--blocking", "false"],
    );
    assert!(!read(&repo, "QST-0002").blocking);
}

#[test]
fn the_project_scope_is_refused_to_author_coder_and_fixer_and_another_mission_to_all_four() {
    let (repo, sessions) = with_every_role();
    for (marker, role, id) in &sessions {
        let session = id.to_string();
        if *role != Role::Reviewer {
            let line = refused_for_who(
                &repo.path,
                Some(marker),
                Some(&session),
                &ask_args("Which?", &["--scope", "project"]),
            );
            assert!(line.contains("project scope"), "{marker}: {line}");
        }
        for blocking in [None, Some("false"), Some("true")] {
            let mut extra = vec!["--scope", "MIS-0001"];
            if let Some(value) = blocking {
                extra.extend(["--blocking", value]);
            }
            let line = refused_for_who(
                &repo.path,
                Some(marker),
                Some(&session),
                &ask_args("Which?", &extra),
            );
            assert!(line.contains("MIS-0001"), "{marker}: {line}");
        }
    }
    assert!(repo.store().list::<QuestionId>().unwrap().ids.is_empty());
}

#[test]
fn a_question_that_cannot_block_is_refused_and_the_bare_word_delivery_is_a_usage_error() {
    let (repo, sessions) = with_every_role();
    let (_, _, reviewer) = sessions[2];
    let line = refused(
        &repo.path,
        Some("reviewer"),
        Some(&reviewer.to_string()),
        &ask_args("Which?", &["--scope", "project", "--blocking", "true"]),
    );
    assert!(line.contains("can block"), "{line}");
    for (marker, _, id) in &sessions {
        for scope in ["delivery", "DLV-1"] {
            let before = state_of(&repo.path);
            let run = with(
                &repo.path,
                Some(marker),
                Some(&id.to_string()),
                &ask_args("Which?", &["--scope", scope]),
            );
            let line = run.assert_usage_error();
            assert!(line.contains("DLV-0001"), "{marker}: {line}");
            assert_eq!(state_of(&repo.path), before, "{marker} {scope}");
        }
    }
    let before = state_of(&repo.path);
    let run = human(&repo.path, &ask_args("Which?", &["--scope", "delivery"]));
    assert!(run.assert_usage_error().contains("DLV-0001"));
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn the_human_asks_at_the_project_and_at_a_mission_with_no_session_and_no_blocking() {
    let (repo, _) = with_every_role();
    for (number, scope) in ["project", "MIS-0001"].into_iter().enumerate() {
        let run = human(
            &repo.path,
            &ask_args("Which way?\nIt matters.", &["--scope", scope]),
        );
        assert_one_line(&run, &["question", "ask"]);
        assert_eq!(run.code, 0, "{}", run.stderr);
        let qst = format!("QST-{:04}", number + 1);
        assert_eq!(
            run.stdout.trim_end(),
            format!("question {qst} asked {scope} - Which way?")
        );
        let question = read(&repo, &qst);
        assert_eq!(
            question.role,
            Role::Human(minifactory_model::HumanForm::Terminal)
        );
        assert_eq!(question.session, None);
        assert!(!question.blocking);
        assert_eq!(
            question.mission,
            (scope != "project").then_some(MissionId::new(1))
        );
        assert_eq!(actors(&repo.path, &qst), ["human"]);
    }
    // A session variable the human's shell happens to hold is ignored.
    let run = with(
        &repo.path,
        None,
        Some("SES-0001"),
        &ask_args("With a variable?", &["--scope", "project"]),
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(read(&repo, "QST-0003").session, None);
}

#[test]
fn the_human_cannot_block_and_a_scope_or_link_that_names_nothing_fails() {
    let (repo, _) = with_every_role();
    for scope in ["project", "MIS-0001"] {
        let line = refused(
            &repo.path,
            None,
            None,
            &ask_args("Which?", &["--scope", scope, "--blocking", "true"]),
        );
        assert!(line.contains("can block"), "{scope}: {line}");
    }
    let line = refused(
        &repo.path,
        None,
        None,
        &ask_args("Which?", &["--scope", "MIS-0099"]),
    );
    assert!(
        line.contains("MIS-0099") && line.contains("does not exist"),
        "{line}"
    );
    for link in ["MIS-0099", "DRV-0099:a.md", "DEC-0099"] {
        let line = refused(
            &repo.path,
            None,
            None,
            &ask_args("Which?", &["--scope", "project", "--link", link]),
        );
        assert!(line.contains("does not exist"), "{link}: {line}");
    }
    // Text rules apply to the human as to an agent.
    let line = refused(
        &repo.path,
        None,
        None,
        &ask_args(" ", &["--scope", "project"]),
    );
    assert!(line.contains("cannot be blank"), "{line}");
}

#[test]
fn a_malformed_command_line_of_the_human_is_a_usage_error_that_writes_nothing() {
    let (repo, sessions) = with_every_role();
    let (_, _, coder) = sessions[1];
    let coder = coder.to_string();
    let human_cases: [Vec<&str>; 8] = [
        ask_args("Which?", &[]),
        ask_args("Which?", &["--scope", "somewhere"]),
        ask_args("Which?", &["--scope", "project", "--link", "nonsense"]),
        ask_args("Which?", &["--scope", "project", "--blocking", "maybe"]),
        ask_args("Which?", &["--scope", "project", "--blocking", ""]),
        ask_args("Which?", &["--scope", "mis-0001"]),
        ask_args("Which?", &["--scope", "delivery"]),
        ask_args("Which?", &["--scope", "DLV-1"]),
    ];
    for args in &human_cases {
        let before = state_of(&repo.path);
        human(&repo.path, args).assert_usage_error();
        assert_eq!(state_of(&repo.path), before, "{args:?}");
    }
    // An agent's malformed option is the same usage error.
    for extra in [
        &["--scope", "somewhere"][..],
        &["--link", "nonsense"],
        &["--blocking", "maybe"],
        &["--blocking", "TRUE"],
    ] {
        let before = state_of(&repo.path);
        let run = with(
            &repo.path,
            Some("coder"),
            Some(&coder),
            &ask_args("Which?", extra),
        );
        run.assert_usage_error();
        assert_eq!(state_of(&repo.path), before, "{extra:?}");
    }
}

#[test]
fn a_link_of_each_form_is_recorded_for_the_human_and_an_agent() {
    use minifactory_model::note::NoteLink;
    use minifactory_model::{DriveId, EntityId};
    let (repo, sessions) = with_every_role();
    let links = ["MIS-0001", "DRV-0001:findings/a.md", "src/lib.rs@abc1234"];
    let mut extra = vec!["--scope", "project"];
    for link in links {
        extra.extend(["--link", link]);
    }
    let run = human(&repo.path, &ask_args("Which?", &extra));
    assert_eq!(run.code, 0, "{}", run.stderr);
    let expected = vec![
        NoteLink::Entity(EntityId::Mission(MissionId::new(1))),
        NoteLink::Drive {
            drive: DriveId::new(1),
            path: "findings/a.md".to_owned(),
        },
        NoteLink::Code {
            path: "src/lib.rs".to_owned(),
            commit: "abc1234".to_owned(),
        },
    ];
    assert_eq!(read(&repo, "QST-0001").links, expected);

    let (_, _, coder) = sessions[1];
    let mut extra = vec!["--blocking", "false"];
    for link in links {
        extra.extend(["--link", link]);
    }
    ask(&repo.path, "coder", coder, &ask_args("Which?", &extra)[2..]);
    assert_eq!(read(&repo, "QST-0002").links, expected);
    // A repeated link is refused by the model.
    let line = refused(
        &repo.path,
        None,
        None,
        &ask_args(
            "Which?",
            &[
                "--scope", "project", "--link", "MIS-0001", "--link", "MIS-0001",
            ],
        ),
    );
    assert!(line.contains("are the same"), "{line}");
}

#[test]
fn a_refusal_moves_no_counter() {
    let (repo, sessions) = with_every_role();
    let (_, _, coder) = sessions[1];
    refused_for_who(
        &repo.path,
        Some("coder"),
        Some(&coder.to_string()),
        &ask_args("Which?", &["--scope", "project"]),
    );
    refused(
        &repo.path,
        None,
        None,
        &ask_args("Which?", &["--scope", "MIS-0099"]),
    );
    let run = human(&repo.path, &ask_args("Next?", &["--scope", "project"]));
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("QST-0001"), "{}", run.stdout);
}

#[test]
fn the_json_of_ask_holds_the_scope_blocking_and_links() {
    let (repo, sessions) = with_every_role();
    let (_, _, coder) = sessions[1];
    let (_, _, reviewer) = sessions[2];
    let value = ask(&repo.path, "coder", coder, &["--json", "Which?"]).json();
    assert_eq!(value["id"], "QST-0001");
    assert_eq!(value["mission"], "MIS-0002");
    assert_eq!(value["session"], coder.to_string());
    assert_eq!(value["state"], "open");
    assert_eq!(value["scope"], "MIS-0002");
    assert_eq!(value["blocking"], true);
    assert_eq!(value["links"], serde_json::json!([]));

    let value = ask(
        &repo.path,
        "reviewer",
        reviewer,
        &[
            "--json", "Which?", "--scope", "project", "--link", "MIS-0001",
        ],
    )
    .json();
    assert_eq!(value["mission"], serde_json::Value::Null);
    assert_eq!(value["session"], reviewer.to_string());
    assert_eq!(value["scope"], "project");
    assert_eq!(value["blocking"], false);
    assert_eq!(value["links"], serde_json::json!(["MIS-0001"]));

    let run = human(
        &repo.path,
        &ask_args("Which?", &["--scope", "MIS-0001", "--json"]),
    );
    let value = run.json();
    assert_eq!(value["mission"], "MIS-0001");
    assert_eq!(value["session"], serde_json::Value::Null);
    assert_eq!(value["scope"], "MIS-0001");
    assert_eq!(value["blocking"], false);
}

#[test]
fn answer_closes_a_non_blocking_question_and_refuses_each_agent() {
    let (repo, sessions) = with_every_role();
    let (_, _, coder) = sessions[1];
    ask(
        &repo.path,
        "coder",
        coder,
        &["Which?", "--blocking", "false"],
    );
    human(
        &repo.path,
        &ask_args("From the human?", &["--scope", "project"]),
    );
    for (marker, _, id) in &sessions {
        let line = refused_for_who(
            &repo.path,
            Some(marker),
            Some(&id.to_string()),
            &["answer", "QST-0001", "yes"],
        );
        assert!(line.contains("human gate"), "{line}");
    }
    for qst in ["QST-0001", "QST-0002"] {
        let run = step(&repo.path, &["answer", qst, "yes", "--to", "local"]);
        assert!(run.stdout.contains("answered"), "{}", run.stdout);
        assert_eq!(read(&repo, qst).state(), QuestionState::Answered);
    }
}

// MIS-0080 milestone 5: `show` and `list` read the new fields.

/// QST-0001 asked by the human at the project with a link of each form.
fn human_project_question(repo: &Repo) {
    let run = human(
        &repo.path,
        &[
            "question",
            "ask",
            "Which way?\nIt matters.",
            "--scope",
            "project",
            "--link",
            "MIS-0001",
            "--link",
            "DRV-0001:findings/a.md",
            "--link",
            "src/lib.rs@abc1234",
        ],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
}

#[test]
fn show_of_a_human_question_at_the_project_prints_project_a_dash_blocking_and_its_links() {
    let (repo, _) = with_every_role();
    human_project_question(&repo);
    let text = ok(&repo, &["show", "QST-0001"]).stdout;
    for expected in [
        "question QST-0001 open",
        "text Which way?",
        "text It matters.",
        "mission none",
        "session none",
        "role human",
        "blocking false",
        "scope project",
        "paths DRV-0001:findings/a.md",
        "paths src/lib.rs at abc1234",
    ] {
        assert!(
            text.lines().any(|line| line == expected),
            "lacks {expected:?}:\n{text}"
        );
    }
    let about: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("link "))
        .collect();
    assert_eq!(about.len(), 1, "{text}");
    assert!(about[0].starts_with("link about MIS-0001 "), "{}", about[0]);
    let human_form = run_form(&repo.path, "human", &["show", "QST-0001"]);
    assert_eq!(human_form.code, 0, "{}", human_form.stderr);
    let lines: Vec<&str> = human_form.stdout.lines().map(str::trim).collect();
    for expected in ["path DRV-0001:findings/a.md", "path src/lib.rs at abc1234"] {
        assert!(
            lines.contains(&expected),
            "lacks {expected:?}:\n{}",
            human_form.stdout
        );
    }
    assert!(
        lines.iter().any(|line| line.contains("blocking false")),
        "{}",
        human_form.stdout
    );
    assert!(
        lines
            .iter()
            .any(|line| line.contains("mission project") && line.contains("session: -")),
        "{}",
        human_form.stdout
    );
}

#[test]
fn the_json_of_show_holds_blocking_links_and_scope() {
    let (repo, _) = with_every_role();
    human_project_question(&repo);
    let value = ok(&repo, &["show", "QST-0001", "--json"]).json();
    assert_eq!(value["kind"], "question");
    assert_eq!(value["blocking"], serde_json::Value::Bool(false));
    assert_eq!(value["scope"], "project");
    assert_eq!(value["role"], "human");
    assert_eq!(
        value["paths"],
        serde_json::json!(["DRV-0001:findings/a.md", "src/lib.rs at abc1234"])
    );
    let links: Vec<(&str, &str)> = value["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| {
            (
                link["relation"].as_str().unwrap(),
                link["id"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(links, [("about", "MIS-0001")]);
    // The stored question is in the snapshot, with what it holds.
    assert_eq!(value["snapshot"]["blocking"], false);
    assert_eq!(value["snapshot"]["links"].as_array().map(Vec::len), Some(3));
}

#[test]
fn show_of_a_question_asked_before_the_options_prints_what_it_printed_and_blocking_true() {
    let (repo, _) = asked_and_answered();
    let text = ok(&repo, &["show", "QST-0003"]).stdout;
    for expected in [
        "question QST-0003 open",
        "text Still open?",
        "options none",
        "answer none",
        "session SES-0001",
        "mission MIS-0001",
        "role coder",
        "blocking true",
    ] {
        assert!(
            text.lines().any(|line| line == expected),
            "lacks {expected:?}:\n{text}"
        );
    }
    assert!(
        !text.lines().any(|line| line.starts_with("paths ")),
        "{text}"
    );
    let value = ok(&repo, &["show", "QST-0003", "--json"]).json();
    assert_eq!(value["blocking"], true);
    assert_eq!(value["scope"], "MIS-0001");
    assert_eq!(value["mission"], "MIS-0001");
    assert_eq!(value["session"], "SES-0001");
    let relations: Vec<&str> = value["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| link["relation"].as_str().unwrap())
        .collect();
    assert_eq!(relations, ["mission", "session"]);
}

#[test]
fn list_questions_prints_project_and_a_dash_in_the_row_of_a_human_question() {
    let (repo, _) = with_every_role();
    human_project_question(&repo);
    let text = ok(&repo, &["list", "questions"]).stdout;
    let words: Vec<&str> = text
        .lines()
        .find(|line| line.contains("QST-0001"))
        .unwrap()
        .split(' ')
        .collect();
    assert_eq!(words[..4], ["question", "QST-0001", "open", "project"]);
    assert_eq!(words[4], "-");
    assert_eq!(words[5], "human");
    assert!(
        words[6].ends_with('Z') && words[6].contains('T'),
        "{words:?}"
    );
    assert_eq!(words[7..9], ["0", "-"]);
    assert_eq!(words[9..], ["Which", "way?"]);
    // `--mission` never matches a question at the project.
    let text = ok(&repo, &["list", "questions", "--mission", "MIS-0001"]).stdout;
    assert!(!text.contains("QST-0001"), "{text}");
    let rows = ok(&repo, &["list", "questions", "--json"]).json_lines();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], "QST-0001");
}

#[test]
fn the_board_of_a_mission_lists_a_non_blocking_question_asked_at_it() {
    let (repo, sessions) = with_every_role();
    let (_, _, coder) = sessions[1];
    ask(
        &repo.path,
        "coder",
        coder,
        &["Free?", "--blocking", "false"],
    );
    human(
        &repo.path,
        &ask_args("From the human?", &["--scope", "MIS-0002"]),
    );
    human(
        &repo.path,
        &ask_args("At the project?", &["--scope", "project"]),
    );
    let value = ok(&repo, &["show", "MIS-0002", "--json"]).json();
    assert_eq!(ids(&value["questions"]), ["QST-0001", "QST-0002"]);
}

// MIS-0084 milestone 2: asking at an delivery.

/// `with_deliveries` and a live session of each role on MIS-0001, which names DLV-0001.
fn at_deliveries() -> (Repo, Vec<(&'static str, Role, SessionId)>) {
    let repo = with_deliveries();
    let store = repo.store();
    let sessions = AGENTS
        .iter()
        .map(|(marker, role)| {
            (
                *marker,
                *role,
                session(&store, MissionId::new(1), *role, &[]),
            )
        })
        .collect();
    (repo, sessions)
}

#[test]
fn the_human_and_each_agent_of_its_missions_delivery_ask_there_without_blocking() {
    let (repo, sessions) = at_deliveries();
    let ini: minifactory_model::DeliveryId = "DLV-0001".parse().unwrap();
    let run = human(
        &repo.path,
        &ask_args("Which way?", &["--scope", "DLV-0001", "--json"]),
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    assert_eq!(value["id"], "QST-0001");
    assert_eq!(value["mission"], serde_json::Value::Null);
    assert_eq!(value["scope"], "DLV-0001");
    assert_eq!(value["blocking"], false);
    assert_eq!(value["session"], serde_json::Value::Null);
    let question = read(&repo, "QST-0001");
    assert_eq!(question.mission, None);
    assert_eq!(question.delivery, Some(ini));
    assert!(!question.blocking);
    let run = human(
        &repo.path,
        &ask_args("Plain line?", &["--scope", "DLV-0002"]),
    );
    assert_eq!(
        run.stdout.trim_end(),
        "question QST-0002 asked DLV-0002 - Plain line?"
    );
    for (number, (marker, role, id)) in sessions.iter().enumerate() {
        let run = ask(
            &repo.path,
            marker,
            *id,
            &["--json", "Which?", "--scope", "DLV-0001"],
        );
        let value = run.json();
        assert_eq!(value["mission"], serde_json::Value::Null, "{marker}");
        assert_eq!(value["scope"], "DLV-0001");
        assert_eq!(value["blocking"], false);
        assert_eq!(value["session"], id.to_string());
        let qst = format!("QST-{:04}", number + 3);
        assert_eq!(value["id"], qst);
        let question = read(&repo, &qst);
        assert_eq!(question.mission, None);
        assert_eq!(question.delivery, Some(ini));
        assert_eq!(question.role, *role);
        assert!(!question.blocking);
    }
    // The human answers it, and it is answered.
    let run = human(&repo.path, &["answer", "QST-0001", "Go", "--to", "local"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(read(&repo, "QST-0001").state(), QuestionState::Answered);
    assert_eq!(read(&repo, "QST-0001").delivery, Some(ini));
}

#[test]
fn a_question_at_an_delivery_cannot_block() {
    let (repo, sessions) = at_deliveries();
    for (marker, _, id) in &sessions {
        let line = refused(
            &repo.path,
            Some(marker),
            Some(&id.to_string()),
            &ask_args("Which?", &["--scope", "DLV-0001", "--blocking", "true"]),
        );
        assert!(line.contains("can block"), "{marker}: {line}");
    }
    let line = refused(
        &repo.path,
        None,
        None,
        &ask_args("Which?", &["--scope", "DLV-0001", "--blocking", "true"]),
    );
    assert!(line.contains("can block"), "{line}");
    // `--blocking false` is the default said out loud.
    let run = human(
        &repo.path,
        &ask_args("Which?", &["--scope", "DLV-0001", "--blocking", "false"]),
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
}

#[test]
fn a_question_at_another_delivery_or_by_a_mission_naming_none_is_refused() {
    let (repo, sessions) = at_deliveries();
    let store = repo.store();
    for (marker, role, id) in &sessions {
        let line = refused_for_who(
            &repo.path,
            Some(marker),
            Some(&id.to_string()),
            &ask_args("Which?", &["--scope", "DLV-0002"]),
        );
        assert!(line.contains("DLV-0002"), "{marker}: {line}");
        for mission in [3, 4] {
            let own = session(&store, MissionId::new(mission), *role, &[]).to_string();
            let line = refused_for_who(
                &repo.path,
                Some(marker),
                Some(&own),
                &ask_args("Which?", &["--scope", "DLV-0001"]),
            );
            assert!(line.contains("DLV-0001"), "{marker} {mission}: {line}");
        }
    }
}

#[test]
fn an_agent_refused_an_delivery_for_a_question_is_told_it_is_missing_or_not_active() {
    let (repo, sessions) = at_deliveries();
    for (marker, _, id) in &sessions {
        for (delivery, cause) in [
            ("DLV-0099", "DLV-0099 does not exist in this repository"),
            ("DLV-0003", "DLV-0003 is draft"),
            ("DLV-0004", "DLV-0004 is done"),
            ("DLV-0005", "DLV-0005 is abandoned"),
        ] {
            let line = refused_for_who(
                &repo.path,
                Some(marker),
                Some(&id.to_string()),
                &ask_args("Which?", &["--scope", delivery]),
            );
            assert!(line.contains(cause), "{marker} {delivery}: {line}");
            if delivery == "DLV-0099" {
                assert!(line.contains("minifactory list deliveries"), "{line}");
            }
        }
        let line = refused_for_who(
            &repo.path,
            Some(marker),
            Some(&id.to_string()),
            &ask_args("Which?", &["--scope", "DLV-0002"]),
        );
        assert!(!line.contains("DLV-0002 is "), "{marker}: {line}");
    }
}

#[test]
fn a_question_at_a_missing_or_not_active_delivery_exits_1_and_moves_no_counter() {
    let (repo, _) = at_deliveries();
    let store = repo.store();
    let fourth = session(&store, MissionId::new(4), Role::Coder, &[]).to_string();
    for (delivery, expected) in [
        ("DLV-0099", "minifactory list deliveries"),
        ("DLV-0003", "draft"),
        ("DLV-0004", "done"),
        ("DLV-0005", "abandoned"),
    ] {
        let line = refused(
            &repo.path,
            None,
            None,
            &ask_args("Which?", &["--scope", delivery]),
        );
        assert!(line.contains(expected), "{delivery}: {line}");
    }
    // An agent at the draft delivery its own mission names.
    let line = refused(
        &repo.path,
        Some("coder"),
        Some(&fourth),
        &ask_args("Which?", &["--scope", "DLV-0003"]),
    );
    assert!(line.contains("draft"), "{line}");
    assert!(repo.store().list::<QuestionId>().unwrap().ids.is_empty());
    let run = human(&repo.path, &ask_args("First?", &["--scope", "DLV-0001"]));
    assert!(run.stdout.contains("QST-0001"), "{}", run.stdout);
}

/// QST-0001 at the project, QST-0002 at DLV-0001 and QST-0003 at MIS-0001.
fn one_question_at_each_scope() -> Repo {
    let (repo, _) = at_deliveries();
    for scope in ["project", "DLV-0001", "MIS-0001"] {
        let run = human(&repo.path, &ask_args("Which way?", &["--scope", scope]));
        assert_eq!(run.code, 0, "{scope}: {}", run.stderr);
    }
    repo
}

#[test]
fn list_questions_prints_the_delivery_where_a_project_question_prints_project() {
    let repo = one_question_at_each_scope();
    let text = ok(&repo, &["list", "questions"]).stdout;
    let scope_of = |id: &str| -> String {
        text.lines()
            .find(|line| line.contains(id))
            .unwrap()
            .split(' ')
            .nth(3)
            .unwrap()
            .to_owned()
    };
    assert_eq!(scope_of("QST-0001"), "project");
    assert_eq!(scope_of("QST-0002"), "DLV-0001");
    assert_eq!(scope_of("QST-0003"), "MIS-0001");
    // `--mission` matches a mission's question only.
    let text = ok(&repo, &["list", "questions", "--mission", "MIS-0001"]).stdout;
    assert!(
        text.contains("QST-0003") && !text.contains("QST-0002"),
        "{text}"
    );
}

#[test]
fn show_of_a_question_at_an_delivery_prints_it_where_a_project_question_prints_project() {
    let repo = one_question_at_each_scope();
    // `mission` is the mission the question is at, none at the project and at an
    // delivery; `scope` is where it is asked, as before.
    for (id, scope, mission) in [
        ("QST-0001", "project", "none"),
        ("QST-0002", "DLV-0001", "none"),
        ("QST-0003", "MIS-0001", "MIS-0001"),
    ] {
        let text = ok(&repo, &["show", id]).stdout;
        for expected in [format!("mission {mission}"), format!("scope {scope}")] {
            assert!(
                text.lines().any(|line| line == expected),
                "{id} lacks {expected:?}:\n{text}"
            );
        }
        let value = ok(&repo, &["show", id, "--json"]).json();
        if mission == "none" {
            assert_eq!(value["mission"], serde_json::Value::Null, "{id}");
        } else {
            assert_eq!(value["mission"], mission, "{id}");
        }
        assert_eq!(value["scope"], scope, "{id}");
        assert_eq!(value["blocking"], false, "{id}");
        let human_form = run_form(&repo.path, "human", &["show", id]);
        assert!(
            human_form.stdout.contains(&format!("mission {scope}")),
            "{id}: {}",
            human_form.stdout
        );
    }
}

/// QST-0001 at the project by the human, QST-0002 at DLV-0001 by the human and QST-0003
/// at MIS-0001 by the coder of that mission, whose session is returned.
fn one_question_at_each_scope_by_who_asks() -> (Repo, SessionId) {
    let (repo, sessions) = at_deliveries();
    for scope in ["project", "DLV-0001"] {
        let run = human(&repo.path, &ask_args("Which way?", &["--scope", scope]));
        assert_eq!(run.code, 0, "{scope}: {}", run.stderr);
    }
    let (marker, _, coder) = sessions[1];
    assert_eq!(marker, "coder");
    ask(&repo.path, marker, coder, &["Which way?"]);
    (repo, coder)
}

#[test]
fn a_question_gives_null_where_it_has_no_mission_or_no_session_in_show_and_in_list() {
    let (repo, coder) = one_question_at_each_scope_by_who_asks();
    let null = serde_json::Value::Null;
    let coder = coder.to_string();
    let expected = [
        ("QST-0001", null.clone(), "project", null.clone()),
        ("QST-0002", null.clone(), "DLV-0001", null.clone()),
        (
            "QST-0003",
            serde_json::json!("MIS-0001"),
            "MIS-0001",
            serde_json::json!(coder),
        ),
    ];
    let rows = ok(&repo, &["list", "questions", "--json"]).json_lines();
    assert_eq!(rows.len(), 3);
    for (id, mission, scope, session) in &expected {
        let shown = ok(&repo, &["show", id, "--json"]).json();
        let row = rows.iter().find(|row| row["id"] == *id).unwrap();
        for (from, value) in [("show", &shown), ("list", row)] {
            assert_eq!(value["mission"], *mission, "{from} {id}");
            assert_eq!(value["scope"], *scope, "{from} {id}");
            assert_eq!(value["session"], *session, "{from} {id}");
        }
    }
    // The plain lines of `show` follow the JSON.
    let text = ok(&repo, &["show", "QST-0001"]).stdout;
    for line in ["mission none", "session none", "scope project"] {
        assert!(text.lines().any(|l| l == line), "lacks {line:?}:\n{text}");
    }
    let text = ok(&repo, &["show", "QST-0003"]).stdout;
    for line in [
        "mission MIS-0001".to_owned(),
        format!("session {coder}"),
        "scope MIS-0001".to_owned(),
    ] {
        assert!(text.lines().any(|l| l == line), "lacks {line:?}:\n{text}");
    }
    // The human form and the plain row of `list questions` keep their words.
    let human_form = run_form(&repo.path, "human", &["show", "QST-0001"]);
    assert!(
        human_form.stdout.contains("mission project"),
        "{}",
        human_form.stdout
    );
    assert!(
        human_form.stdout.contains("session: -"),
        "{}",
        human_form.stdout
    );
    let list = ok(&repo, &["list", "questions"]).stdout;
    let row = list.lines().find(|line| line.contains("QST-0001")).unwrap();
    assert_eq!(row.split(' ').nth(3), Some("project"), "{row}");
    assert_eq!(row.split(' ').nth(4), Some("-"), "{row}");
}
