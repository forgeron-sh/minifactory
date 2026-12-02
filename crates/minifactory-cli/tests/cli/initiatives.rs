//! MIS-0074 milestone 2: `initiative new`, `add` and `remove` (DEC-0047). They are open to
//! every actor as `mission new` is, refuse a malformed role marker before any write, and
//! refuse a bad request with one line and nothing written.

use std::path::Path;

use minifactory_model::{Initiative, InitiativeId};

use crate::common::*;

const AGENTS: [&str; 4] = ["author", "coder", "reviewer", "fixer"];

/// A repository with `count` draft missions, MIS-0001 to MIS-000N.
fn repository(count: u32) -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    for number in 1..=count {
        mission(&store, &format!("Mission {number}"), 1);
    }
    repo
}

fn new_initiative(dir: &Path, title: &str) -> Run {
    run(
        dir,
        &[
            "initiative",
            "new",
            "--title",
            title,
            "--body",
            "Say hello.",
        ],
    )
}

fn first_line(run: &Run) -> &str {
    run.stdout.lines().next().unwrap_or_default()
}

fn members(repo: &Repo, id: u32) -> Vec<String> {
    repo.store()
        .read::<Initiative>(InitiativeId::new(id))
        .unwrap()
        .unwrap()
        .snapshot
        .missions
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn new_allocates_ini_0001_then_ini_0002_each_one_ref() {
    let repo = repository(0);
    let first = new_initiative(&repo.path, "Greetings");
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_eq!(first_line(&first), "initiative INI-0001 created");
    let next = first.stdout.lines().nth(1).unwrap_or_default();
    assert!(next.starts_with("next "), "{}", first.stdout);
    let second = new_initiative(&repo.path, "Command line");
    assert_eq!(first_line(&second), "initiative INI-0002 created");

    let found = refs(&repo.path);
    let initiatives: Vec<&String> = found
        .iter()
        .filter(|line| line.starts_with("refs/minifactory/initiatives/"))
        .collect();
    assert_eq!(initiatives.len(), 2, "{found:?}");
    assert!(initiatives[0].starts_with("refs/minifactory/initiatives/INI-0001 "));
    assert!(initiatives[1].starts_with("refs/minifactory/initiatives/INI-0002 "));
    assert!(
        found
            .iter()
            .any(|line| line.starts_with("refs/minifactory/counters/initiatives "))
    );
    // Created with a title, a body and no mission.
    let read = repo
        .store()
        .read::<Initiative>(InitiativeId::new(1))
        .unwrap()
        .unwrap();
    assert_eq!(read.snapshot.title, "Greetings");
    assert_eq!(read.snapshot.body, "Say hello.");
    assert!(read.snapshot.missions.is_empty());
}

#[test]
fn new_prints_one_json_value_with_the_identifier() {
    let repo = repository(0);
    let run = run(
        &repo.path,
        &[
            "initiative",
            "new",
            "--title",
            "Greetings",
            "--body",
            "b",
            "--json",
        ],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    assert_eq!(value["id"], "INI-0001", "{value}");
    assert_eq!(value["title"], "Greetings", "{value}");
}

#[test]
fn new_refuses_a_blank_title_and_a_title_of_two_lines_before_allocating() {
    let repo = repository(0);
    let before = state_of(&repo.path);
    for title in ["", "   ", "two\nlines"] {
        let run = new_initiative(&repo.path, title);
        run.assert_one_line_error();
        assert_eq!(run.stdout, "");
    }
    assert_eq!(state_of(&repo.path), before);
    assert_eq!(
        first_line(&new_initiative(&repo.path, "Greetings")),
        "initiative INI-0001 created"
    );
}

#[test]
fn add_adds_every_mission_given_and_prints_one_line_each() {
    let repo = repository(2);
    new_initiative(&repo.path, "Greetings");
    let run = repo.run(&["initiative", "add", "INI-0001", "MIS-0001", "MIS-0002"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(lines[0], "initiative INI-0001 added MIS-0001");
    assert_eq!(lines[1], "initiative INI-0001 added MIS-0002");
    assert!(lines[2].starts_with("next "), "{}", run.stdout);
    assert_eq!(members(&repo, 1), ["MIS-0001", "MIS-0002"]);
}

#[test]
fn add_prints_one_json_value_listing_what_it_added() {
    let repo = repository(2);
    new_initiative(&repo.path, "Greetings");
    let run = repo.run(&[
        "initiative",
        "add",
        "INI-0001",
        "MIS-0001",
        "MIS-0002",
        "--json",
    ]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    assert_eq!(value["id"], "INI-0001", "{value}");
    assert_eq!(value["added"], serde_json::json!(["MIS-0001", "MIS-0002"]));
}

#[test]
fn add_refuses_a_mission_in_another_initiative_naming_it_and_writes_nothing() {
    let repo = repository(2);
    new_initiative(&repo.path, "Greetings");
    new_initiative(&repo.path, "Command line");
    step(&repo.path, &["initiative", "add", "INI-0001", "MIS-0001"]);
    let before = state_of(&repo.path);
    let run = repo.run(&["initiative", "add", "INI-0002", "MIS-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0001"), "{line}");
    assert!(line.contains("INI-0001"), "{line}");
    assert!(line.contains("INI-0002"), "{line}");
    assert_eq!(run.stdout, "");
    assert_eq!(state_of(&repo.path), before);
    assert!(members(&repo, 2).is_empty());
}

#[test]
fn add_with_one_unknown_mission_adds_none_of_them() {
    let repo = repository(3);
    new_initiative(&repo.path, "Greetings");
    let before = state_of(&repo.path);
    let run = repo.run(&["initiative", "add", "INI-0001", "MIS-0003", "MIS-0099"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0099"), "{line}");
    assert_eq!(run.stdout, "");
    assert_eq!(state_of(&repo.path), before);
    assert!(members(&repo, 1).is_empty());
}

#[test]
fn add_with_one_mission_in_another_initiative_adds_none_of_them() {
    let repo = repository(3);
    new_initiative(&repo.path, "Greetings");
    new_initiative(&repo.path, "Command line");
    step(&repo.path, &["initiative", "add", "INI-0002", "MIS-0002"]);
    let before = state_of(&repo.path);
    let run = repo.run(&["initiative", "add", "INI-0001", "MIS-0001", "MIS-0002"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("INI-0002"), "{line}");
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn add_refuses_a_mission_already_in_the_same_initiative_and_writes_nothing() {
    let repo = repository(2);
    new_initiative(&repo.path, "Greetings");
    step(&repo.path, &["initiative", "add", "INI-0001", "MIS-0001"]);
    let before = state_of(&repo.path);
    let run = repo.run(&["initiative", "add", "INI-0001", "MIS-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("already in INI-0001"), "{line}");
    assert_eq!(run.stdout, "");
    // The same mission twice in one request is the same refusal, and nothing is added.
    let twice = repo.run(&["initiative", "add", "INI-0001", "MIS-0002", "MIS-0002"]);
    twice.assert_one_line_error();
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn an_unknown_initiative_is_refused_by_add_and_by_remove() {
    let repo = repository(1);
    let before = state_of(&repo.path);
    for args in [
        ["initiative", "add", "INI-0001", "MIS-0001"],
        ["initiative", "remove", "INI-0001", "MIS-0001"],
    ] {
        let run = repo.run(&args);
        let line = run.assert_one_line_error();
        assert!(line.contains("INI-0001"), "{line}");
        assert_eq!(run.stdout, "");
    }
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn a_malformed_identifier_is_refused_with_one_line() {
    let repo = repository(1);
    new_initiative(&repo.path, "Greetings");
    let before = state_of(&repo.path);
    // Each request with the identifier it names wrong, quoted by the refusal.
    for (args, wrong) in [
        (["initiative", "add", "INI-1", "MIS-0001"], "INI-1"),
        (["initiative", "add", "MIS-0001", "MIS-0001"], "MIS-0001"),
        (["initiative", "add", "INI-0001", "MIS-1"], "MIS-1"),
        (["initiative", "add", "INI-0001", "INI-0001"], "INI-0001"),
        (["initiative", "remove", "INI-0001", "DEC-0001"], "DEC-0001"),
    ] {
        let run = repo.run(&args);
        assert_ne!(run.code, 0, "{args:?}");
        assert_eq!(
            run.stderr.trim_end().lines().count(),
            1,
            "{args:?}: {}",
            run.stderr
        );
        assert!(run.stderr.contains(wrong), "{args:?}: {}", run.stderr);
        assert!(
            !run.stderr.contains("unrecognized"),
            "{args:?}: {}",
            run.stderr
        );
        assert_eq!(run.stdout, "", "{args:?}");
    }
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn an_unknown_mission_is_refused_by_remove_too() {
    let repo = repository(1);
    new_initiative(&repo.path, "Greetings");
    let before = state_of(&repo.path);
    let run = repo.run(&["initiative", "remove", "INI-0001", "MIS-0099"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0099"), "{line}");
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn remove_refuses_a_mission_not_in_the_initiative_and_writes_nothing() {
    let repo = repository(2);
    new_initiative(&repo.path, "Greetings");
    new_initiative(&repo.path, "Command line");
    step(&repo.path, &["initiative", "add", "INI-0002", "MIS-0002"]);
    let before = state_of(&repo.path);
    // Existing, in no initiative; and existing, in another one.
    for mission in ["MIS-0001", "MIS-0002"] {
        let run = repo.run(&["initiative", "remove", "INI-0001", mission]);
        let line = run.assert_one_line_error();
        assert!(
            line.contains(&format!("{mission} is not in INI-0001")),
            "{line}"
        );
        assert_eq!(run.stdout, "");
    }
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn remove_takes_a_mission_out_and_it_can_then_join_another_initiative() {
    let repo = repository(2);
    new_initiative(&repo.path, "Greetings");
    new_initiative(&repo.path, "Command line");
    step(&repo.path, &["initiative", "add", "INI-0001", "MIS-0001"]);
    step(&repo.path, &["initiative", "add", "INI-0001", "MIS-0002"]);
    let run = repo.run(&["initiative", "remove", "INI-0001", "MIS-0002"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(first_line(&run), "initiative INI-0001 removed MIS-0002");
    assert!(
        run.stdout
            .lines()
            .nth(1)
            .unwrap_or_default()
            .starts_with("next "),
        "{}",
        run.stdout
    );
    assert_eq!(members(&repo, 1), ["MIS-0001"]);
    let moved = repo.run(&["initiative", "add", "INI-0002", "MIS-0002"]);
    assert_eq!(moved.code, 0, "{}", moved.stderr);
    assert_eq!(members(&repo, 2), ["MIS-0002"]);
    let json = repo.run(&["initiative", "remove", "INI-0002", "MIS-0002", "--json"]);
    assert_eq!(json.json()["removed"], "MIS-0002");
}

#[test]
fn every_agent_role_and_the_human_run_the_three_commands() {
    for marker in AGENTS.iter().copied().map(Some).chain([None]) {
        let repo = repository(1);
        let at = |args: &[&str]| match marker {
            Some(role) => run_as(&repo.path, role, args),
            None => repo.run(args),
        };
        let made = at(&["initiative", "new", "--title", "Greetings", "--body", "b"]);
        assert_eq!(made.code, 0, "{marker:?}: {}", made.stderr);
        let added = at(&["initiative", "add", "INI-0001", "MIS-0001"]);
        assert_eq!(added.code, 0, "{marker:?}: {}", added.stderr);
        let removed = at(&["initiative", "remove", "INI-0001", "MIS-0001"]);
        assert_eq!(removed.code, 0, "{marker:?}: {}", removed.stderr);
        assert!(members(&repo, 1).is_empty(), "{marker:?}");
    }
}

#[test]
fn a_malformed_marker_is_refused_by_each_command_before_any_write() {
    let repo = repository(1);
    new_initiative(&repo.path, "Greetings");
    step(&repo.path, &["initiative", "add", "INI-0001", "MIS-0001"]);
    let before = state_of(&repo.path);
    let reference = run_as(&repo.path, "koder", &["decision", "accept", "DEC-0001"]);
    for value in ["koder", "Coder", "", "human", "coder "] {
        for args in [
            &["initiative", "new", "--title", "T", "--body", "b"][..],
            &["initiative", "add", "INI-0001", "MIS-0001"][..],
            &["initiative", "remove", "INI-0001", "MIS-0001"][..],
        ] {
            let run = run_as(&repo.path, value, args);
            let line = run.assert_one_line_refusal();
            assert!(
                line.contains(&format!("MINIFACTORY_ROLE={value:?}")),
                "{value:?} {args:?}: {line}"
            );
            assert_eq!(run.stdout, "", "{value:?} {args:?}");
            assert_eq!(state_of(&repo.path), before, "{value:?} {args:?} wrote");
        }
    }
    // The same refusal as `mission new` gives, byte for byte.
    let run = run_as(
        &repo.path,
        "koder",
        &["initiative", "add", "INI-0001", "MIS-0001"],
    );
    assert_eq!(run.stderr, reference.stderr);
}

#[test]
fn an_initiative_is_written_by_the_actor_who_ran_the_command() {
    let repo = repository(1);
    step_as(
        &repo.path,
        "author",
        &["initiative", "new", "--title", "Greetings", "--body", "b"],
    );
    step_as(
        &repo.path,
        "coder",
        &["initiative", "add", "INI-0001", "MIS-0001"],
    );
    step(
        &repo.path,
        &["initiative", "remove", "INI-0001", "MIS-0001"],
    );
    let found = actors(&repo.path, "INI-0001");
    assert_eq!(found, ["agent:author", "agent:coder", "human"]);
}
