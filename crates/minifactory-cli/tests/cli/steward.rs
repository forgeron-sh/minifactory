//! MIS-0091: the steward, a role bound to the project. A steward session written through
//! the store is read by `list`, `show`, `logs`, `view` and `status` without a mission.

use minifactory_model::{MissionId, Role, Session, SessionEvent, SessionId};
use minifactory_store::{Record, Store};
use serde_json::Value;

use crate::common::*;
use crate::sessions::{INTERVAL, now};

fn ok(repo: &Repo, args: &[&str]) -> Run {
    let run = repo.run(args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    run
}

fn line_of<'a>(text: &'a str, id: &str) -> &'a str {
    text.lines()
        .find(|line| line.contains(id))
        .unwrap_or_else(|| panic!("no line for {id} in\n{text}"))
}

/// A steward session created through the store, then `events` after it.
pub(crate) fn steward_session(
    store: &Store,
    host: &str,
    started: u64,
    events: &[SessionEvent],
) -> SessionId {
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let definition = Session::for_steward(id, host, at(started), INTERVAL).unwrap();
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

/// MIS-0001 with a running coder session (SES-0001) and a running steward session
/// (SES-0002).
fn seeded() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    let (mission, _) = mission(&store, "Course", 1);
    assert_eq!(mission, MissionId::new(1));
    let started = now() - 60;
    crate::sessions::session(&store, mission, Role::Coder, "laptop", started, &[]);
    let steward = steward_session(&store, "desk", started, &[]);
    assert_eq!(steward, SessionId::new(2));
    repo
}

#[test]
fn list_sessions_prints_project_as_the_mission_of_a_steward_session() {
    let repo = seeded();
    let text = ok(&repo, &["list", "sessions"]).stdout;
    let words: Vec<&str> = line_of(&text, "SES-0002").split(' ').collect();
    assert_eq!(
        words[..6],
        [
            "session", "SES-0002", "running", "project", "steward", "desk"
        ]
    );
    let rows = ok(&repo, &["list", "sessions", "--json"]).json_lines();
    let steward = rows.iter().find(|row| row["id"] == "SES-0002").unwrap();
    assert_eq!(steward["mission"], Value::Null, "{steward}");
    assert_eq!(steward["role"], "steward", "{steward}");
}

#[test]
fn list_sessions_by_mission_leaves_the_steward_session_out() {
    let repo = seeded();
    let text = ok(&repo, &["list", "sessions", "--mission", "MIS-0001"]).stdout;
    assert!(text.contains("SES-0001"), "{text}");
    assert!(!text.contains("SES-0002"), "{text}");
    let rows = ok(
        &repo,
        &["list", "sessions", "--mission", "MIS-0001", "--json"],
    )
    .json_lines();
    assert_eq!(rows.len(), 1, "{rows:?}");
}

#[test]
fn show_titles_a_steward_session_on_the_project_with_no_mission_link() {
    let repo = seeded();
    let text = ok(&repo, &["show", "SES-0002"]).stdout;
    assert!(text.contains("steward on project"), "{text}");
    assert!(!text.contains("link mission"), "{text}");
    assert!(!text.contains("MIS-"), "{text}");
    // The mission session still links its mission.
    let coder = ok(&repo, &["show", "SES-0001"]).stdout;
    assert!(coder.contains("link mission MIS-0001"), "{coder}");
    let json = ok(&repo, &["show", "SES-0002", "--json"]).json();
    assert_eq!(json["snapshot"]["role"], "steward", "{json}");
    assert!(json["snapshot"].get("mission").is_none(), "{json}");
    assert_eq!(json["mission"], Value::Null, "{json}");
    let links = json["links"].as_array().cloned().unwrap_or_default();
    assert!(
        links.iter().all(|link| link["relation"] != "mission"),
        "{json}"
    );
}

#[test]
fn logs_of_a_steward_session_without_a_log_names_show_of_the_session() {
    let repo = seeded();
    let run = repo.run(&["logs", "SES-0002"]);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert_eq!(run.stdout, "");
    let line = run.assert_one_line_error();
    assert!(
        line.contains("SES-0002") && line.contains("no log"),
        "{line}"
    );
    assert!(line.contains("minifactory show SES-0002"), "{line}");
}

/// `view --all` of the repository, through a configuration of its own.
fn view_all(repo: &Repo) -> String {
    let root = repo.outside();
    let config = root.join("config/minifactory");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(
        config.join("projects.toml"),
        format!(
            "[[projects]]\nname = \"alpha\"\npath = \"{}\"\n",
            repo.path.display()
        ),
    )
    .unwrap();
    let output = minifactory(&root)
        .args(["view", "--all"])
        .env("MINIFACTORY_FORM", "plain")
        .env("NO_COLOR", "1")
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("HOME", &root)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn view_and_status_list_a_steward_session_under_no_mission() {
    // A running steward session changes neither the board nor the status: sessions are
    // listed by mission, and the steward's is on none.
    let repo = Repo::new();
    let store = repo.store();
    let (mission_id, _) = mission(&store, "Course", 1);
    crate::sessions::session(&store, mission_id, Role::Coder, "laptop", now() - 60, &[]);
    let status = ok(&repo, &["status"]).stdout;
    let view = view_all(&repo);
    steward_session(&store, "desk", now() - 60, &[]);
    assert_eq!(ok(&repo, &["status"]).stdout, status);
    assert_eq!(view_all(&repo), view);
    assert!(!status.contains("steward") && !view.contains("steward"));
}

#[test]
fn a_steward_session_leaves_every_mission_reader_unchanged() {
    // A mission's own readers see its sessions only: the coder's, whatever the steward does.
    let repo = seeded();
    let with = ok(&repo, &["show", "MIS-0001"]).stdout;
    let alone = Repo::new();
    let (mission_id, _) = mission(&alone.store(), "Course", 1);
    crate::sessions::session(
        &alone.store(),
        mission_id,
        Role::Coder,
        "laptop",
        now() - 60,
        &[],
    );
    let without = ok(&alone, &["show", "MIS-0001"]).stdout;
    assert_eq!(
        with.lines().filter(|line| line.contains("session")).count(),
        without
            .lines()
            .filter(|line| line.contains("session"))
            .count(),
        "{with}\n{without}"
    );
}

// Milestone 2: the gate. Under the steward's marker every writing command but
// `initiative new` and `question ask` exits 3 (DEC-0051).

use crate::drive::agent;
use crate::marker::{WRITING, repository};
use minifactory_model::Ending;

/// The words of a command as the refusal names them: the subcommand path.
fn words(args: &[&str]) -> String {
    let nested = [
        "decision",
        "initiative",
        "mission",
        "milestone",
        "review",
        "fix",
        "drive",
        "question",
        "note",
        "rules",
    ];
    let count = if nested.contains(&args[0]) { 2 } else { 1 };
    args[..count].join(" ")
}

/// The repository of `marker.rs` and a steward session (SES-0001) that heartbeats now.
fn with_steward() -> (Repo, SessionId) {
    let repo = repository();
    let id = steward_session(&repo.store(), "desk", now(), &[]);
    (repo, id)
}

fn steward(repo: &Repo, session: SessionId, args: &[&str]) -> Run {
    agent(&repo.path, "steward", Some(&session.to_string()), args)
}

#[test]
fn every_writing_command_but_two_exits_3_under_the_steward_and_writes_nothing() {
    let (repo, session) = with_steward();
    let mut refused = 0;
    let mut commands: Vec<&[&str]> = WRITING.to_vec();
    commands.push(&["mission", "abandon", "MIS-0001"]);
    for args in commands {
        if matches!(words(args).as_str(), "initiative new" | "question ask") {
            continue;
        }
        let before = state_of(&repo.path);
        let run = steward(&repo, session, args);
        let line = run.assert_one_line_refusal();
        assert!(
            line.contains(&format!(
                "cannot run minifactory {} as agent:steward",
                words(args)
            )),
            "{args:?}: {line}"
        );
        assert!(
            line.contains("the steward writes only draft initiatives and non-blocking questions at the project (DEC-0051)"),
            "{args:?}: {line}"
        );
        assert!(line.contains("fix: the human runs"), "{args:?}: {line}");
        assert_eq!(run.stdout, "", "{args:?}");
        assert_eq!(state_of(&repo.path), before, "{args:?} wrote");
        refused += 1;
    }
    // 47 listed, two allowed, one added.
    assert_eq!(refused, 46);
}

#[test]
fn the_refusal_is_the_same_with_json() {
    let (repo, session) = with_steward();
    let before = state_of(&repo.path);
    let run = steward(
        &repo,
        session,
        &["--json", "decision", "accept", "DEC-0001"],
    );
    assert_eq!(run.code, 3, "{}", run.stderr);
    assert!(run.stdout.contains("agent:steward"), "{}", run.stdout);
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn the_read_commands_exit_0_under_the_steward() {
    let (repo, session) = with_steward();
    let before = state_of(&repo.path);
    for args in [
        &["list", "missions"][..],
        &["show", "MIS-0001"],
        &["search", "Marked"],
        &["log"],
        &["notes"],
        &["status"],
        &["rules", "check"],
        &["instructions", "steward"],
        &["agents", "--check"],
    ] {
        let run = steward(&repo, session, args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    }
    assert!(
        steward(&repo, session, &["instructions", "steward"])
            .stdout
            .starts_with("# Steward")
    );
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn the_steward_still_writes_an_initiative_and_a_question() {
    let (repo, session) = with_steward();
    step(&repo.path, &LIVE_DEBT);
    // With a link since milestone 3: the steward's initiative gathers a note.
    let run = steward(
        &repo,
        session,
        &[
            "initiative",
            "new",
            "--title",
            "T",
            "--goal",
            "G",
            "--link",
            "DBT-0001",
        ],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    let run = steward(
        &repo,
        session,
        &["question", "ask", "Why?", "--scope", "project"],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
}

/// What a question of the steward is, read back as JSON.
fn question_json(repo: &Repo, id: &str) -> Value {
    ok(repo, &["show", id, "--json"]).json()
}

#[test]
fn a_steward_asks_an_open_non_blocking_question_at_the_project() {
    let (repo, session) = with_steward();
    let run = steward(
        &repo,
        session,
        &[
            "question",
            "ask",
            "Does the course follow DEC-0001?",
            "--scope",
            "project",
        ],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("QST-0001"), "{}", run.stdout);
    let shown = question_json(&repo, "QST-0001");
    let snapshot = &shown["snapshot"];
    assert_eq!(snapshot["role"], "steward", "{shown}");
    assert_eq!(snapshot["session"], session.to_string(), "{shown}");
    assert_eq!(snapshot["blocking"], false, "{shown}");
    assert!(
        snapshot.get("mission").is_none_or(Value::is_null),
        "{shown}"
    );
    assert!(snapshot.get("answer").is_none_or(Value::is_null), "{shown}");
    let listed = ok(&repo, &["list", "questions"]).stdout;
    assert!(
        listed.contains("QST-0001") && listed.contains("open"),
        "{listed}"
    );
}

#[test]
fn a_steward_question_that_the_model_refuses_exits_1_and_writes_nothing() {
    let (repo, session) = with_steward();
    step(
        &repo.path,
        &["initiative", "new", "--title", "T", "--goal", "G"],
    );
    for args in [
        &[
            "question",
            "ask",
            "Q",
            "--scope",
            "project",
            "--blocking",
            "true",
        ][..],
        &["question", "ask", "Q", "--scope", "MIS-0001"],
        &["question", "ask", "Q", "--scope", "INI-0001"],
        &[
            "question",
            "ask",
            "Q",
            "--scope",
            "MIS-0001",
            "--blocking",
            "true",
        ],
    ] {
        let before = state_of(&repo.path);
        let run = steward(&repo, session, args);
        let line = run.assert_one_line_error();
        // A blocking question names its own rule; a scope the steward lacks names it.
        if !args.contains(&"project") {
            assert!(line.contains("steward"), "{args:?}: {line}");
        }
        assert_eq!(state_of(&repo.path), before, "{args:?} wrote");
    }
    let scoped = steward(
        &repo,
        session,
        &["question", "ask", "Q", "--scope", "MIS-0001"],
    );
    let line = scoped.assert_one_line_error();
    assert!(line.contains("project scope"), "{line}");
}

#[test]
fn a_steward_question_with_no_scope_is_a_usage_error() {
    let (repo, session) = with_steward();
    let before = state_of(&repo.path);
    let run = steward(&repo, session, &["question", "ask", "Q"]);
    assert_eq!(run.code, 2, "{}", run.stderr);
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn a_steward_question_needs_a_live_steward_session_as_a_coders_needs_its_own() {
    let (repo, _) = with_steward();
    let store = repo.store();
    let ended = steward_session(
        &store,
        "desk",
        now() - 60,
        &[SessionEvent::Ended {
            at: at(now() - 30),
            how: Ending::Exited { code: 0 },
        }],
    );
    let coder = crate::questions::session(&store, MissionId::new(1), Role::Coder, &[]);
    let ask = ["question", "ask", "Q", "--scope", "project"];
    let before = state_of(&repo.path);
    let cases = [
        agent(&repo.path, "steward", None, &ask),
        steward(&repo, ended, &ask),
        steward(&repo, coder, &ask),
    ];
    for (index, run) in cases.iter().enumerate() {
        // The same refusal a coder gets for the same fault: its code and its shape.
        let reference = match index {
            0 => agent(&repo.path, "coder", None, &ask),
            1 => agent(&repo.path, "coder", Some(&ended.to_string()), &ask),
            _ => agent(&repo.path, "reviewer", Some(&coder.to_string()), &ask),
        };
        assert_ne!(run.code, 0, "{index}");
        assert_eq!(run.code, reference.code, "{index}: {}", run.stderr);
        assert_eq!(run.stderr.lines().count(), 1, "{index}: {}", run.stderr);
    }
    assert_eq!(state_of(&repo.path), before);
}

// Milestone 3: the steward's initiative gathers notes.

const LIVE_DEBT: [&str; 11] = [
    "note",
    "write",
    "debt",
    "--title",
    "Rename",
    "--scope",
    "project",
    "--priority",
    "high",
    "--effort",
    "S",
];

#[test]
fn the_stewards_initiative_with_a_link_writes_a_draft_and_without_one_exits_3() {
    let (repo, session) = with_steward();
    step(&repo.path, &LIVE_DEBT);
    let before = state_of(&repo.path);
    let run = steward(
        &repo,
        session,
        &["initiative", "new", "--title", "T", "--goal", "G"],
    );
    let line = run.assert_one_line_refusal();
    assert!(line.contains("gathers notes"), "{line}");
    assert!(line.contains("DEC-0051"), "{line}");
    assert_eq!(run.stdout, "");
    assert_eq!(state_of(&repo.path), before);
    let run = steward(
        &repo,
        session,
        &[
            "initiative",
            "new",
            "--title",
            "T",
            "--goal",
            "G",
            "--link",
            "DBT-0001",
            "--json",
        ],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    assert_eq!(value["state"], "draft", "{value}");
    assert_eq!(value["links"], serde_json::json!(["DBT-0001"]), "{value}");
}

#[test]
fn the_stewards_refused_link_still_writes_nothing() {
    let (repo, session) = with_steward();
    let before = state_of(&repo.path);
    let run = steward(
        &repo,
        session,
        &[
            "initiative",
            "new",
            "--title",
            "T",
            "--goal",
            "G",
            "--link",
            "DBT-0001",
        ],
    );
    run.assert_one_line_error();
    assert_eq!(state_of(&repo.path), before);
}
