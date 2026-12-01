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
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let definition = Session::start(id, mission, role, "laptop", at(now() - 60), 300).unwrap();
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
pub fn ask(dir: &Path, role: &str, session: SessionId, args: &[&str]) -> Run {
    let mut all = vec!["question", "ask"];
    all.extend_from_slice(args);
    let run = with(dir, Some(role), Some(&session.to_string()), &all);
    assert_one_line(&run, &all);
    assert!(run.stderr.is_empty(), "{}", run.stderr);
    run
}

/// A command that failed: exit 1, one line on stderr, and nothing written.
fn refused(dir: &Path, role: Option<&str>, session: Option<&str>, args: &[&str]) -> String {
    let before = state_of(dir);
    let run = with(dir, role, session, args);
    let line = run.assert_one_line_error().to_owned();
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
fn ask_refuses_the_human() {
    let (repo, coder) = seeded();
    let line = refused_for_who(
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
        // Lost only from the first stale second: three intervals after its last heartbeat.
        &[SessionEvent::Lost {
            at: at(now() - 60 + 3 * 300),
        }],
    );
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
    let run = step(&repo.path, &["answer", "QST-0001", "yes"]);
    assert!(run.stdout.contains("QST-0001"), "{}", run.stdout);
    assert!(run.stdout.contains("answered"), "{}", run.stdout);
    let question = read(&repo, "QST-0001");
    assert_eq!(question.state(), QuestionState::Answered);
    let answer = question.answer.unwrap();
    assert_eq!(answer.text, "yes");
    let at = answer.at.as_unix_seconds();
    assert!(at >= before && at <= now(), "{at}");

    ask(&repo.path, "coder", coder, &["Another?"]);
    let run = step(&repo.path, &["answer", "QST-0002", "no\nnot now", "--json"]);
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
    let run = step(&repo.path, &["answer", "QST-0001", "yes"]);
    let when = run
        .stdout
        .split_whitespace()
        .find(|word| word.ends_with('Z') && word.contains('T'))
        .unwrap_or_else(|| panic!("no time in {}", run.stdout))
        .to_owned();
    for again in ["no", "yes"] {
        let line = refused(&repo.path, None, None, &["answer", "QST-0001", again]);
        assert!(line.contains("already answered"), "{line}");
        assert!(line.contains(&when), "{line} lacks {when}");
    }
    assert_eq!(read(&repo, "QST-0001").answer.unwrap().text, "yes");
}

#[test]
fn answer_refuses_an_unknown_question_and_a_blank_answer() {
    let (repo, coder) = seeded();
    ask(&repo.path, "coder", coder, &["Keep it?"]);
    let line = refused(&repo.path, None, None, &["answer", "QST-0009", "yes"]);
    assert!(line.contains("QST-0009"), "{line}");
    assert!(line.contains("does not exist"), "{line}");
    let line = refused(&repo.path, None, None, &["answer", "QST-1", "yes"]);
    assert!(line.contains("QST-1"), "{line}");
    for blank in ["", "  ", "\n"] {
        let line = refused(&repo.path, None, None, &["answer", "QST-0001", blank]);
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
    step(&pair.a, &["answer", "QST-0001", "yes"]);
    assert_eq!(Pair::refs(&pair.authority), authority);
    assert!(
        Pair::refs(&pair.a)
            .iter()
            .any(|line| line.starts_with("refs/minifactory/questions/QST-0001 "))
    );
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
    let run = step(&repo.path, &["answer", "QST-0001", "yes"]);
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
    for bad in [&["--state", "closed"][..], &["--mission", "MIS-1"]] {
        let before = state_of(&repo.path);
        let mut args = vec!["list", "questions"];
        args.extend(bad);
        let run = repo.run(&args);
        run.assert_one_line_error();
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
        &["status"],
        &["status", "--json"],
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
    let run = with(&repo.path, None, None, &["answer", "QST-0001", "this one"]);
    assert_one_line(&run, &["answer"]);
    assert_eq!(actors(&repo.path, "QST-0001"), ["agent:coder", "human"]);
}
