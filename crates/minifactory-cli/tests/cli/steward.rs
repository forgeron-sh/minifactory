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
            .starts_with("# Instructions for the steward")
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

// Milestone 4: `minifactory run --steward`.

use std::path::{Path, PathBuf};

use crate::run::Setup;
use minifactory_model::{Drive, DriveId, Scope, SessionEnd};

/// A fake agent: writes its environment, its directory and its arguments to the files
/// the variables name, waits for `AGENT_HOLD` to exist when it is set, and exits with
/// `AGENT_EXIT`.
const AGENT: &str = r#"#!/bin/sh
if [ -n "$AGENT_ENV" ]; then env > "$AGENT_ENV"; fi
if [ -n "$AGENT_PWD" ]; then pwd -P > "$AGENT_PWD"; fi
if [ -n "$AGENT_ARGS" ]; then for arg in "$@"; do printf '%s\n' "$arg"; done > "$AGENT_ARGS"; fi
if [ -n "$AGENT_STARTED" ]; then : > "$AGENT_STARTED"; fi
if [ -n "$AGENT_HOLD" ]; then
    tries=0
    while [ ! -e "$AGENT_HOLD" ] && [ "$tries" -lt 300 ]; do tries=$((tries + 1)); sleep 0.1; done
fi
exit "${AGENT_EXIT:-0}"
"#;

const STEWARD_PROMPT: &str = "You are the {role} of {mission} on {model}.";

/// A repository with a ready MIS-0001 and the agent above, configured with a model for
/// the steward and a heartbeat every second.
fn setup() -> (Setup, PathBuf) {
    let setup = Setup::new();
    let agent = setup.repo.outside().join("steward-agent.sh");
    std::fs::write(&agent, AGENT).unwrap();
    configure(
        &setup,
        &agent,
        STEWARD_PROMPT,
        "[models]\nsteward = \"haiku\"\n",
    );
    (setup, agent)
}

fn configure(setup: &Setup, agent: &Path, prompt: &str, models: &str) {
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}]\nprompt = {prompt:?}\nheartbeat_seconds = 1\n{models}",
        agent.to_str().unwrap()
    ));
}

fn path(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn sessions(setup: &Setup) -> Vec<Session> {
    let store = setup.repo.store();
    store
        .list::<SessionId>()
        .unwrap()
        .ids
        .into_iter()
        .map(|id| store.read::<Session>(id).unwrap().unwrap().snapshot)
        .collect()
}

fn steward_run(setup: &Setup, envs: &[(&str, &str)], args: &[&str]) -> Run {
    let mut all = vec!["run", "--steward"];
    all.extend_from_slice(args);
    setup.run_with(&setup.repo.path, None, envs, &all)
}

/// `run`'s own JSON value: the last line, after whatever the agent printed.
fn last_json(run: &Run) -> Value {
    serde_json::from_str(run.stdout.lines().last().unwrap()).unwrap()
}

#[test]
fn run_steward_records_one_session_bound_to_the_project_and_launches_the_agent_at_the_root() {
    let (setup, _) = setup();
    let out = setup.repo.outside();
    let (env, pwd, args) = (out.join("env"), out.join("pwd"), out.join("args"));
    // From a folder inside the tree: the agent still starts at the root.
    let inside = setup.repo.path.join("sub");
    std::fs::create_dir(&inside).unwrap();
    let run = setup.run_with(
        &inside,
        None,
        &[
            ("AGENT_ENV", path(&env)),
            ("AGENT_PWD", path(&pwd)),
            ("AGENT_ARGS", path(&args)),
            ("AGENT_EXIT", "3"),
            ("MINIFACTORY_ANSWERS", "QST-0009"),
            ("MINIFACTORY_SESSION", "SES-0099"),
        ],
        &["run", "--steward", "--json"],
    );
    assert_eq!(run.code, 3, "{}", run.stderr);
    let value = last_json(&run);
    assert_eq!(value["mission"], Value::Null, "{value}");
    assert_eq!(value["role"], "steward", "{value}");
    assert_eq!(value["session"], "SES-0001", "{value}");
    assert_eq!(value["status"], 3, "{value}");

    let all = sessions(&setup);
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0].role, Role::Steward);
    assert_eq!(all[0].mission, None);
    assert!(matches!(
        all[0].end,
        Some(SessionEnd::Ended {
            how: Ending::Exited { code: 3 },
            ..
        })
    ));
    let store = setup.repo.store();
    let history = store.history::<Session>(SessionId::new(1)).unwrap();
    assert!(matches!(history.first(), Some(Record::Created(_))));
    assert!(matches!(
        history.last(),
        Some(Record::Event(SessionEvent::Ended { .. }))
    ));

    // One drive of scope session bound to it, never saved.
    let drives: Vec<Drive> = store
        .list::<DriveId>()
        .unwrap()
        .ids
        .into_iter()
        .map(|id| store.read::<Drive>(id).unwrap().unwrap().snapshot)
        .filter(|drive| drive.scope == Scope::Session)
        .collect();
    assert_eq!(drives.len(), 1, "{drives:?}");
    assert_eq!(drives[0].session, Some(SessionId::new(1)));
    assert_eq!(drives[0].writers, vec![Role::Steward]);
    assert_eq!(
        setup.repo.git(&[
            "for-each-ref",
            "--format=%(refname)",
            &format!("refs/minifactory/drive-content/{}", drives[0].id)
        ]),
        ""
    );
    let shown = setup.repo.run(&["show", "SES-0001"]).stdout;
    assert!(
        shown.contains(&format!("link drive {}", drives[0].id)),
        "{shown}"
    );
    assert!(!shown.contains("link mission"), "{shown}");

    // What the agent saw.
    let seen = std::fs::read_to_string(&env).unwrap();
    let lines: Vec<&str> = seen.lines().collect();
    assert!(lines.contains(&"MINIFACTORY_ROLE=steward"), "{seen}");
    assert!(lines.contains(&"MINIFACTORY_SESSION=SES-0001"), "{seen}");
    assert!(
        !lines.iter().any(|l| l.starts_with("MINIFACTORY_ANSWERS=")),
        "{seen}"
    );
    let root = setup.repo.path.canonicalize().unwrap();
    assert_eq!(std::fs::read_to_string(&pwd).unwrap().trim(), path(&root));
    let given = std::fs::read_to_string(&args).unwrap();
    assert_eq!(
        given.lines().last(),
        Some("You are the steward of project on haiku."),
        "{given}"
    );
}

#[test]
fn run_steward_from_a_linked_worktree_still_starts_the_agent_at_the_main_root() {
    let (setup, _) = setup();
    let linked = setup.repo.outside().join("linked");
    setup
        .repo
        .git(&["worktree", "add", "-q", path(&linked), "-b", "side"]);
    let pwd = setup.repo.outside().join("pwd");
    let run = setup.run_with(
        &linked,
        None,
        &[("AGENT_PWD", path(&pwd))],
        &["run", "--steward"],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    let root = setup.repo.path.canonicalize().unwrap();
    assert_eq!(std::fs::read_to_string(&pwd).unwrap().trim(), path(&root));
}

#[test]
fn run_steward_under_any_agent_marker_exits_3_and_records_nothing() {
    let (setup, _) = setup();
    let before = state_of(&setup.repo.path);
    for marker in ["author", "coder", "reviewer", "fixer", "steward"] {
        let run = setup.run_with(&setup.repo.path, Some(marker), &[], &["run", "--steward"]);
        let line = run.assert_one_line_refusal();
        assert!(
            line.contains(&format!("agent:{marker}")),
            "{marker}: {line}"
        );
        assert_eq!(state_of(&setup.repo.path), before, "{marker}");
    }
    assert!(!setup.ran());
}

#[test]
fn run_steward_conflicts_with_a_mission_step_launch_and_lane() {
    let (setup, _) = setup();
    let before = state_of(&setup.repo.path);
    for extra in [
        &["MIS-0001"][..],
        &["--step"],
        &["--launch", "coder"],
        &["--lane", "full"],
        &["--launch", "steward"],
    ] {
        let run = steward_run(&setup, &[], extra);
        assert_eq!(run.code, 2, "{extra:?}: {}", run.stderr);
    }
    assert_eq!(state_of(&setup.repo.path), before);
}

#[test]
fn run_steward_refuses_lane_and_difficulty_in_the_prompt_and_a_models_table() {
    let (setup, agent) = setup();
    let before = state_of(&setup.repo.path);
    for placeholder in ["{lane}", "{difficulty}"] {
        configure(
            &setup,
            &agent,
            &format!("The {placeholder} of {{mission}}"),
            "[models]\nsteward = \"haiku\"\n",
        );
        let run = steward_run(&setup, &[], &[]);
        let line = run.assert_one_line_error();
        assert!(line.contains(placeholder), "{line}");
        assert!(line.contains("prompt"), "{line}");
        assert!(line.contains("no mission"), "{line}");
        assert_eq!(state_of(&setup.repo.path), before, "{placeholder}");
    }
    configure(
        &setup,
        &agent,
        STEWARD_PROMPT,
        "[models.steward]\nlow = \"haiku\"\nmedium = \"haiku\"\nhigh = \"haiku\"\n",
    );
    let run = steward_run(&setup, &[], &[]);
    let line = run.assert_one_line_error();
    assert!(line.contains("models.steward"), "{line}");
    assert!(line.contains("no mission"), "{line}");
    assert!(line.contains("difficulty"), "{line}");
    assert_eq!(state_of(&setup.repo.path), before);
    assert!(!setup.ran());
}

#[test]
fn run_steward_needs_a_model_for_a_prompt_that_uses_it() {
    let (setup, agent) = setup();
    configure(&setup, &agent, STEWARD_PROMPT, "");
    let run = steward_run(&setup, &[], &[]);
    let line = run.assert_one_line_error();
    assert!(line.contains("steward"), "{line}");
    assert!(line.contains("[models]"), "{line}");
    assert!(sessions(&setup).is_empty());
}

#[test]
fn run_steward_dry_run_prints_the_command_and_records_nothing() {
    let (setup, agent) = setup();
    let before = state_of(&setup.repo.path);
    let run = steward_run(&setup, &[], &["--dry-run"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(
        lines,
        [
            "command: /bin/sh".to_owned(),
            format!(
                "arguments: {:?} {:?}",
                path(&agent),
                "You are the steward of project on haiku."
            ),
            "environment: MINIFACTORY_ROLE=steward".to_owned(),
        ],
        "{}",
        run.stdout
    );
    let json = steward_run(&setup, &[], &["--dry-run", "--json"]).json();
    assert_eq!(json["mission"], Value::Null, "{json}");
    assert_eq!(json["role"], "steward", "{json}");
    assert_eq!(state_of(&setup.repo.path), before);
    assert!(!setup.ran());
}

#[test]
fn a_mission_run_cannot_launch_the_steward_and_names_run_steward() {
    let (setup, _) = setup();
    let before = state_of(&setup.repo.path);
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[],
        &["run", "MIS-0001", "--launch", "steward"],
    );
    let line = run.assert_one_line_refusal();
    assert!(line.contains("minifactory run --steward"), "{line}");
    assert_eq!(state_of(&setup.repo.path), before);
}

#[test]
fn run_steward_in_a_repository_with_no_working_tree_exits_1() {
    let (setup, _) = setup();
    let pair = Pair::new();
    run(&pair.authority, &["init"]);
    let refs = |dir: &Path| git(dir, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let before = refs(&pair.authority);
    let run = setup.run_with(&pair.authority, None, &[], &["run", "--steward"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("working tree"), "{line}");
    assert_eq!(refs(&pair.authority), before);
}

#[test]
fn a_second_run_steward_exits_1_naming_the_running_session_and_records_none() {
    let (setup, _) = setup();
    let out = setup.repo.outside();
    let (started, hold) = (out.join("started"), out.join("hold"));
    let first = setup.spawn_run(
        &[
            ("AGENT_STARTED", path(&started)),
            ("AGENT_HOLD", path(&hold)),
        ],
        &["run", "--steward"],
    );
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(25);
    while !started.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(started.exists(), "the first steward never started");
    let before = sessions(&setup);
    let second = steward_run(&setup, &[], &[]);
    let line = second.assert_one_line_error();
    assert!(line.contains("SES-0001"), "{line}");
    assert!(line.contains("running"), "{line}");
    assert!(line.contains("since"), "{line}");
    assert_eq!(sessions(&setup), before);
    std::fs::write(&hold, "").unwrap();
    // Let the first one end, and wait until its session says so.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(25);
    while sessions(&setup)
        .first()
        .is_some_and(|session| session.end.is_none())
        && std::time::Instant::now() < deadline
    {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(sessions(&setup)[0].end.is_some());
    drop(first);
}

#[test]
fn a_stale_steward_session_is_recorded_lost_and_the_launch_goes_on() {
    let (setup, _) = setup();
    let store = setup.repo.store();
    // Started long ago with no heartbeat since: stale.
    steward_session(&store, "elsewhere", now() - 100_000, &[]);
    let run = steward_run(&setup, &[], &["--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(last_json(&run)["session"], "SES-0002");
    let all = sessions(&setup);
    assert_eq!(all.len(), 2, "{all:?}");
    assert!(
        matches!(all[0].end, Some(SessionEnd::Lost { .. })),
        "{all:?}"
    );
    assert!(
        matches!(all[1].end, Some(SessionEnd::Ended { .. })),
        "{all:?}"
    );
    assert_eq!(all[1].mission, None);
}

#[test]
fn a_steward_session_is_never_resumed() {
    // The configuration offers a resume; the steward still starts fresh, twice.
    let (setup, agent) = setup();
    setup.config(&format!(
        "command = [\"/bin/sh\", {a:?}]\nresume = [\"/bin/sh\", {a:?}, \"resumed\", \"{{agent_session}}\"]\nprompt = {p:?}\nheartbeat_seconds = 1\n[models]\nsteward = \"haiku\"\n",
        a = path(&agent),
        p = STEWARD_PROMPT,
    ));
    for _ in 0..2 {
        let args = setup.repo.outside().join("args");
        let run = setup.run_with(
            &setup.repo.path,
            None,
            &[("AGENT_ARGS", path(&args))],
            &["run", "--steward"],
        );
        assert_eq!(run.code, 0, "{}", run.stderr);
        let given = std::fs::read_to_string(&args).unwrap();
        assert!(!given.contains("resumed"), "{given}");
    }
    let all = sessions(&setup);
    assert!(
        all.iter().all(|session| session.resumed.is_none()),
        "{all:?}"
    );
}

// A steward session's drive is cleaned by the human with `drive clean` (DEC-0052).

/// `run --steward` with an agent that exits 7, then the identifier of the drive it made.
fn ended_steward_drive(setup: &Setup) -> String {
    let run = steward_run(setup, &[("AGENT_EXIT", "7")], &[]);
    assert_eq!(run.code, 7, "{}", run.stderr);
    let store = setup.repo.store();
    let drives: Vec<String> = store
        .list::<DriveId>()
        .unwrap()
        .ids
        .into_iter()
        .filter(|id| store.read::<Drive>(*id).unwrap().unwrap().snapshot.scope == Scope::Session)
        .map(|id| id.to_string())
        .collect();
    assert_eq!(drives.len(), 1, "{drives:?}");
    drives[0].clone()
}

#[test]
fn drive_clean_of_an_ended_steward_sessions_drive_cleans_it() {
    let (setup, _) = setup();
    let drive = ended_steward_drive(&setup);
    let run = setup.repo.run(&["drive", "clean", &drive]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let shown = setup.repo.run(&["show", &drive, "--json"]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(
        !shown.json()["snapshot"]["cleaned"].is_null(),
        "{}",
        shown.stdout
    );
}

#[test]
fn drive_clean_with_no_identifier_cleans_a_steward_sessions_drive() {
    let (setup, _) = setup();
    let drive = ended_steward_drive(&setup);
    let run = setup.repo.run(&["drive", "clean"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout.contains(&format!("cleaned {drive} ")),
        "{}",
        run.stdout
    );
    let shown = setup.repo.run(&["show", &drive, "--json"]);
    assert!(
        !shown.json()["snapshot"]["cleaned"].is_null(),
        "{}",
        shown.stdout
    );
}

#[test]
fn drive_clean_of_a_steward_sessions_drive_under_the_steward_marker_exits_3() {
    let (setup, _) = setup();
    let drive = ended_steward_drive(&setup);
    let before = state_of(&setup.repo.path);
    let run = setup.run_with(
        &setup.repo.path,
        Some("steward"),
        &[],
        &["drive", "clean", &drive],
    );
    run.assert_one_line_refusal();
    assert_eq!(run.code, 3, "{}", run.stderr);
    assert_eq!(state_of(&setup.repo.path), before);
}
