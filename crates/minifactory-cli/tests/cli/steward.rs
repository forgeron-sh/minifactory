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
