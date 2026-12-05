//! MIS-0020 milestone 3: sessions read through `list`, `show`, `log` and `board`, with
//! the state computed at the time of the call, in text and JSON, and nothing written.

use std::time::{SystemTime, UNIX_EPOCH};

use minifactory_cli::state::Store;
use minifactory_model::{Ending, MissionId, Role, Session, SessionEvent, SessionId};
use minifactory_store::Record;
use serde_json::Value;

use crate::common::*;

pub(crate) const INTERVAL: u64 = 300;

pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// A session of `mission` created through the store, then `events` after it.
pub(crate) fn session(
    store: &Store,
    mission: MissionId,
    role: Role,
    host: &str,
    started: u64,
    events: &[SessionEvent],
) -> SessionId {
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let definition = Session::start(id, mission, role, host, at(started), INTERVAL).unwrap();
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

/// MIS-0001 with four sessions, one in each state, and MIS-0002 with one running
/// session. Times are an hour or more from the boundary, so the clock running between
/// the writes and the reads changes no state.
///
/// - SES-0001: coder on laptop, a heartbeat 30 seconds ago: running.
/// - SES-0002: reviewer on ci-runner, last heartbeat two hours ago, no end: stale.
/// - SES-0003: fixer on desk, ended with exit code 3.
/// - SES-0004: author on old-box, recorded lost.
/// - SES-0005: coder on other-host, running, for MIS-0002.
fn seeded() -> (Repo, u64) {
    let repo = Repo::new();
    let store = repo.store();
    let (first, _) = mission(&store, "Sessions", 1);
    let (second, _) = mission(&store, "Elsewhere", 1);
    let now = now();
    session(
        &store,
        first,
        Role::Coder,
        "laptop",
        now - 60,
        &[SessionEvent::Heartbeat { at: at(now - 30) }],
    );
    session(
        &store,
        first,
        Role::Reviewer,
        "ci-runner",
        now - 10_800,
        &[SessionEvent::Heartbeat {
            at: at(now - 7_200),
        }],
    );
    session(
        &store,
        first,
        Role::Fixer,
        "desk",
        now - 10_800,
        &[SessionEvent::Ended {
            at: at(now - 10_000),
            how: Ending::Exited { code: 3 },
        }],
    );
    session(
        &store,
        first,
        Role::Author,
        "old-box",
        now - 20_000,
        &[SessionEvent::Lost {
            at: at(now - 1_000),
        }],
    );
    session(&store, second, Role::Coder, "other-host", now - 60, &[]);
    (repo, now)
}

/// The four sessions of MIS-0001: identifier, state, role and host.
const OF_FIRST: [(&str, &str, &str, &str); 4] = [
    ("SES-0001", "running", "coder", "laptop"),
    ("SES-0002", "stale", "reviewer", "ci-runner"),
    ("SES-0003", "ended", "fixer", "desk"),
    ("SES-0004", "lost", "author", "old-box"),
];

fn ok(repo: &Repo, args: &[&str]) -> Run {
    let run = repo.run(args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    assert!(run.stderr.is_empty(), "{args:?}: {}", run.stderr);
    run
}

fn line_of<'a>(text: &'a str, id: &str) -> &'a str {
    text.lines()
        .find(|line| line.contains(id))
        .unwrap_or_else(|| panic!("no line for {id} in\n{text}"))
}

fn entity<'a>(entities: &'a [Value], id: &str) -> &'a Value {
    entities
        .iter()
        .find(|entity| entity["id"] == id)
        .unwrap_or_else(|| panic!("no {id} in {entities:?}"))
}

#[test]
fn list_shows_each_session_with_its_state() {
    let (repo, _) = seeded();
    let text = ok(&repo, &["list", "sessions"]).stdout;
    for (id, state, role, host) in OF_FIRST {
        let line = line_of(&text, id);
        assert!(line.contains(state), "{line}");
        assert!(line.contains(role), "{line}");
        // The host is the sixth word of the plain row (DEC-0043).
        assert_eq!(line.split(' ').nth(5), Some(host), "{line}");
    }
    assert!(line_of(&text, "SES-0005").contains("running"));

    let entities = ok(&repo, &["list", "sessions", "--json"]).json_lines();
    let entities = &entities;
    assert_eq!(entities.len(), 5);
    for (id, state, role, host) in OF_FIRST {
        let entity = entity(entities, id);
        assert_eq!(entity["state"], state, "{entity}");
        assert_eq!(entity["role"], role, "{entity}");
        assert_eq!(entity["host"], host, "{entity}");
        assert_eq!(entity["mission"], "MIS-0001", "{entity}");
    }
    assert_eq!(entity(entities, "SES-0005")["mission"], "MIS-0002");
}

/// The words of a time in RFC 3339 UTC, as the plain rows print it.
fn is_time(word: &str) -> bool {
    word.len() == 20 && word.ends_with('Z') && word.as_bytes().get(10) == Some(&b'T')
}

#[test]
fn a_plain_session_row_has_its_fields_in_order_and_its_title_last() {
    // `<kind> <id> <state> mission role host started heartbeat interval ended how <title>`.
    let (repo, _) = seeded();
    let text = ok(&repo, &["list", "sessions"]).stdout;
    let words = |id: &str| -> Vec<String> {
        line_of(&text, id)
            .split(' ')
            .map(ToOwned::to_owned)
            .collect()
    };
    let running = words("SES-0001");
    assert_eq!(
        running[..6],
        [
            "session", "SES-0001", "running", "MIS-0001", "coder", "laptop"
        ]
    );
    assert!(is_time(&running[6]) && is_time(&running[7]), "{running:?}");
    assert_eq!(running[8], INTERVAL.to_string());
    // Still running: nothing ended, and the way it ended is empty.
    assert_eq!(running[9..11], ["-", "-"]);
    assert_eq!(running[11..], ["coder", "on", "MIS-0001"]);
    let ended = words("SES-0003");
    assert!(is_time(&ended[9]), "{ended:?}");
    assert_eq!(ended[10], "exited_3");
    assert_eq!(ended[11..], ["fixer", "on", "MIS-0001"]);
    let lost = words("SES-0004");
    assert!(is_time(&lost[9]), "{lost:?}");
    assert_eq!(lost[10], "lost");
    // Every row has the same number of fields before its title.
    assert!(
        text.lines().all(|line| line.split(' ').count() == 14),
        "{text}"
    );
}

#[test]
fn a_host_name_with_a_space_is_one_plain_field_and_an_empty_one_is_a_dash() {
    let repo = Repo::new();
    let store = repo.store();
    let (first, _) = mission(&store, "Hosts", 1);
    let now = now();
    session(&store, first, Role::Coder, "build box  2", now - 60, &[]);
    session(&store, first, Role::Reviewer, "", now - 60, &[]);
    let text = ok(&repo, &["list", "sessions"]).stdout;
    let spaced: Vec<&str> = line_of(&text, "SES-0001").split(' ').collect();
    assert_eq!(spaced[5], "build_box_2", "{spaced:?}");
    assert_eq!(spaced[6..].len(), 8, "{spaced:?}");
    let empty: Vec<&str> = line_of(&text, "SES-0002").split(' ').collect();
    assert_eq!(empty[5], "-", "{empty:?}");
    // JSON keeps the host as it was written.
    let rows = ok(&repo, &["list", "sessions", "--json"]).json_lines();
    assert_eq!(entity(&rows, "SES-0001")["host"], "build box  2");
}

#[test]
fn state_keeps_the_sessions_in_that_state() {
    let (repo, _) = seeded();
    let rows = ok(&repo, &["list", "sessions", "--state", "running", "--json"]).json_lines();
    let ids: Vec<&str> = rows
        .iter()
        .map(|entity| entity["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["SES-0001", "SES-0005"]);
    let text = ok(&repo, &["list", "sessions", "--state", "running"]).stdout;
    assert!(
        text.contains("SES-0001") && text.contains("SES-0005"),
        "{text}"
    );
    for (other, ..) in &OF_FIRST[1..] {
        assert!(!text.contains(other), "{text}");
    }
    for (id, state, ..) in &OF_FIRST[1..] {
        let rows = ok(&repo, &["list", "sessions", "--state", state, "--json"]).json_lines();
        let ids: Vec<&str> = rows
            .iter()
            .map(|entity| entity["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, [*id], "{state}");
    }
    let refused = repo.run(&["list", "sessions", "--state", "done"]);
    let error = refused.assert_one_line_error();
    assert!(error.contains("running|stale|ended|lost"), "{error}");
}

#[test]
fn show_gives_each_session_its_state() {
    let (repo, now) = seeded();
    for (id, state, role, host) in OF_FIRST {
        let text = ok(&repo, &["show", id]).stdout;
        let first = text.lines().next().unwrap();
        assert_eq!(first, format!("session {id} {state}"));
        assert!(text.contains(role), "{text}");
        assert!(text.contains(host), "{text}");
        assert!(text.contains("MIS-0001"), "{text}");

        let value = ok(&repo, &["show", id, "--json"]).json();
        assert_eq!(value["kind"], "session");
        assert_eq!(value["state"], state);
        assert_eq!(value["snapshot"]["host"], host);
        assert_eq!(value["snapshot"]["role"], role);
        assert_eq!(value["snapshot"]["mission"], "MIS-0001");
        assert_eq!(value["snapshot"]["interval_seconds"], INTERVAL);
        assert_eq!(value["links"][0]["id"], "MIS-0001");
    }
    let running = ok(&repo, &["show", "SES-0001", "--json"]).json();
    assert_eq!(running["snapshot"]["last_heartbeat"], now - 30);
    assert_eq!(running["snapshot"]["started_at"], now - 60);
    assert_eq!(running["snapshot"]["end"], Value::Null);
    let ended = ok(&repo, &["show", "SES-0003", "--json"]).json();
    assert_eq!(
        ended["snapshot"]["end"]["ended"]["how"]["exited"]["code"],
        3
    );
    let lost = ok(&repo, &["show", "SES-0004", "--json"]).json();
    assert_eq!(lost["snapshot"]["end"]["lost"]["at"], now - 1_000);
}

#[test]
fn log_gives_the_events_of_a_session() {
    let (repo, _) = seeded();
    for (id, events) in [
        ("SES-0001", ["created", "heartbeat"]),
        ("SES-0002", ["created", "heartbeat"]),
        ("SES-0003", ["created", "ended"]),
        ("SES-0004", ["created", "lost"]),
    ] {
        let text = ok(&repo, &["log", id]).stdout;
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2, "{text}");
        for (line, event) in lines.iter().zip(events) {
            assert!(line.contains(id) && line.contains(event), "{line}");
        }
        let value = ok(&repo, &["log", id, "--json"]).json();
        let names: Vec<&str> = value
            .as_array()
            .unwrap()
            .iter()
            .map(|event| event["event"].as_str().unwrap())
            .collect();
        assert_eq!(names, events, "{id}");
    }
    // The log of every entity holds the sessions too.
    let all = ok(&repo, &["log"]).stdout;
    assert!(all.contains("SES-0005"), "{all}");
}

#[test]
fn board_lists_the_sessions_of_its_mission() {
    let (repo, now) = seeded();
    let text = ok(&repo, &["show", "MIS-0001"]).stdout;
    let lines: Vec<&str> = text.lines().collect();
    for (id, state, role, _host) in OF_FIRST {
        let line = lines
            .iter()
            .find(|line| line.starts_with(&format!("session {id} ")))
            .unwrap_or_else(|| panic!("{id} not in the sessions of\n{text}"));
        assert!(line.contains(role), "{line}");
        // The plain board says how a session ended, or that it runs or is stale.
        let words = if state == "ended" { "exited 3" } else { state };
        assert!(line.ends_with(words), "{line}");
    }
    assert!(!text.contains("SES-0005"), "{text}");
    assert!(!text.contains("other-host"), "{text}");

    let value = ok(&repo, &["show", "MIS-0001", "--json"]).json();
    let sessions = value["sessions"].as_array().unwrap();
    assert_eq!(sessions.len(), 4);
    for (id, state, role, host) in OF_FIRST {
        let session = entity(sessions, id);
        assert_eq!(session["state"], state, "{session}");
        assert_eq!(session["role"], role, "{session}");
        assert_eq!(session["host"], host, "{session}");
    }
    let running = entity(sessions, "SES-0001");
    assert_eq!(running["started_at"], now - 60);
    assert_eq!(running["last_heartbeat"], now - 30);
    assert_eq!(
        entity(sessions, "SES-0003")["end"]["ended"]["at"],
        now - 10_000
    );

    let other = ok(&repo, &["show", "MIS-0002", "--json"]).json();
    let ids: Vec<&str> = other["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|session| session["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["SES-0005"]);
}

#[test]
fn a_board_without_sessions_says_so() {
    let repo = Repo::new();
    let store = repo.store();
    mission(&store, "Quiet", 1);
    let text = ok(&repo, &["show", "MIS-0001"]).stdout;
    assert!(
        !text.lines().any(|line| line.starts_with("session ")),
        "{text}"
    );
    let value = ok(&repo, &["show", "MIS-0001", "--json"]).json();
    assert_eq!(value["sessions"], Value::Array(Vec::new()));
}

#[test]
fn reading_sessions_writes_nothing() {
    let (repo, _) = seeded();
    let before = state_of(&repo.path);
    for args in [
        &["list", "sessions"][..],
        &["list", "sessions", "--json"],
        &["list", "sessions", "--state", "stale"],
        &["show", "SES-0002"],
        &["show", "SES-0003", "--json"],
        &["log", "SES-0004"],
        &["log", "SES-0001", "--json"],
        &["show", "MIS-0001"],
        &["show", "MIS-0001", "--json"],
    ] {
        ok(&repo, args);
        assert_eq!(state_of(&repo.path), before, "{args:?}");
    }
}

#[test]
fn mission_keeps_the_sessions_of_that_mission() {
    let (repo, _) = seeded();
    let rows = ok(
        &repo,
        &["list", "sessions", "--mission", "MIS-0002", "--json"],
    )
    .json_lines();
    assert_eq!(
        rows.iter()
            .map(|row| row["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["SES-0005"]
    );
    let rows = ok(
        &repo,
        &[
            "list",
            "sessions",
            "--mission",
            "MIS-0001",
            "--state",
            "running",
            "--json",
        ],
    )
    .json_lines();
    assert_eq!(
        rows.iter()
            .map(|row| row["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["SES-0001"]
    );
}
