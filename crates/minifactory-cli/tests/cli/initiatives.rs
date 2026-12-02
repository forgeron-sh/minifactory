//! MIS-0074 milestone 2: `initiative new`, `add` and `remove` (DEC-0047). They are open to
//! every actor as `mission new` is, refuse a malformed role marker before any write, and
//! refuse a bad request with one line and nothing written.

use std::path::Path;

use minifactory_model::{Declaration, Initiative, InitiativeEvent, InitiativeId, MissionId};
use minifactory_store::Record;

use minifactory_store::Store;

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

// Milestone 3: list, show, log, search and help.

/// MIS-0001 done and MIS-0002 a draft, both in INI-0001 "Greetings".
fn greetings() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    let (done, milestones) = mission(&store, "Mission 1", 1);
    to_review(&store, done, &milestones);
    declare(&store, done, vec![Declaration::Valid]);
    mission(&store, "Mission 2", 1);
    new_initiative(&repo.path, "Greetings");
    step(&repo.path, &["initiative", "add", "INI-0001", "MIS-0001"]);
    step(&repo.path, &["initiative", "add", "INI-0001", "MIS-0002"]);
    repo
}

fn plain(repo: &Repo, args: &[&str]) -> Run {
    let run = run_form(&repo.path, "plain", args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    run
}

#[test]
fn list_prints_one_plain_row_for_an_initiative_with_one_done_and_one_draft() {
    let repo = greetings();
    let run = plain(&repo, &["list", "initiatives"]);
    assert_eq!(run.stdout, "initiative INI-0001 active 1/2 Greetings\n");
}

#[test]
fn list_derives_each_state_and_filters_by_it() {
    let repo = greetings();
    new_initiative(&repo.path, "Command line");
    let run = plain(&repo, &["list", "initiatives"]);
    assert_eq!(
        run.stdout,
        "initiative INI-0001 active 1/2 Greetings\ninitiative INI-0002 planned 0/0 Command line\n"
    );
    let planned = plain(&repo, &["list", "initiatives", "--state", "planned"]);
    assert_eq!(
        planned.stdout,
        "initiative INI-0002 planned 0/0 Command line\n"
    );
    let done = plain(&repo, &["list", "initiatives", "--state", "done"]);
    assert_eq!(done.stdout, "none initiatives\n");
    let bad = repo.run(&["list", "initiatives", "--state", "open"]);
    bad.assert_one_line_error();
    let linked = repo.run(&["list", "initiatives", "--mission", "MIS-0001"]);
    linked.assert_one_line_error();
}

#[test]
fn list_with_no_initiative_says_so() {
    let repo = Repo::new();
    assert_eq!(
        plain(&repo, &["list", "initiatives"]).stdout,
        "none initiatives\n"
    );
}

#[test]
fn list_in_the_json_form_has_one_object_per_initiative() {
    let repo = greetings();
    let run = repo.run(&["list", "initiatives", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let rows = run.json_lines();
    assert_eq!(rows.len(), 1, "{}", run.stdout);
    let row = &rows[0];
    assert_eq!(row["id"], "INI-0001", "{row}");
    assert_eq!(row["title"], "Greetings", "{row}");
    assert_eq!(row["state"], "active", "{row}");
    assert_eq!(row["done"], 1, "{row}");
    assert_eq!(row["total"], 2, "{row}");
}

#[test]
fn list_in_the_human_form_shows_the_state_the_title_and_the_progress() {
    let repo = greetings();
    let run = run_form(&repo.path, "human", &["list", "initiatives"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let line = run.stdout.lines().next().unwrap_or_default();
    for part in ["INI-0001", "active", "Greetings", "1/2"] {
        assert!(line.contains(part), "{part}: {line}");
    }
    assert!(
        !run.stdout.contains("initiative INI-0001"),
        "{}",
        run.stdout
    );
}

#[test]
fn show_prints_the_row_then_a_member_line_for_each_mission_then_the_body() {
    let repo = greetings();
    let run = plain(&repo, &["show", "INI-0001"]);
    assert_eq!(
        run.stdout,
        "initiative INI-0001 active 1/2 Greetings\n\
         member MIS-0001 done Mission 1\n\
         member MIS-0002 draft Mission 2\n\
         body Say hello.\n"
    );
}

#[test]
fn show_in_the_json_form_carries_the_same_fields() {
    let repo = greetings();
    let run = repo.run(&["show", "INI-0001", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    assert_eq!(value["id"], "INI-0001", "{value}");
    assert_eq!(value["kind"], "initiative", "{value}");
    assert_eq!(value["title"], "Greetings", "{value}");
    assert_eq!(value["state"], "active", "{value}");
    assert_eq!(value["done"], 1, "{value}");
    assert_eq!(value["total"], 2, "{value}");
    assert_eq!(value["body"], "Say hello.", "{value}");
    let members = value["members"].as_array().unwrap();
    assert_eq!(members.len(), 2, "{value}");
    assert_eq!(members[0]["id"], "MIS-0001", "{value}");
    assert_eq!(members[0]["state"], "done", "{value}");
    assert_eq!(members[0]["title"], "Mission 1", "{value}");
    assert_eq!(members[0]["also_in"], serde_json::json!([]), "{value}");
    assert_eq!(members[1]["state"], "draft", "{value}");
}

#[test]
fn show_in_the_human_form_lists_the_missions_and_the_body() {
    let repo = greetings();
    let run = run_form(&repo.path, "human", &["show", "INI-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    for part in [
        "INI-0001",
        "Greetings",
        "1/2",
        "MIS-0001",
        "done",
        "Mission 1",
        "MIS-0002",
        "draft",
        "Mission 2",
        "Say hello.",
    ] {
        assert!(run.stdout.contains(part), "{part}: {}", run.stdout);
    }
    assert!(!run.stdout.contains("member "), "{}", run.stdout);
}

#[test]
fn show_of_an_initiative_without_a_mission_is_planned_and_an_unknown_one_is_refused() {
    let repo = Repo::new();
    new_initiative(&repo.path, "Greetings");
    assert_eq!(
        plain(&repo, &["show", "INI-0001"]).stdout,
        "initiative INI-0001 planned 0/0 Greetings\nbody Say hello.\n"
    );
    let run = repo.run(&["show", "INI-0002"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("INI-0002"), "{line}");
}

#[test]
fn a_mission_that_cannot_be_read_is_shown_missing_and_keeps_the_initiative_active() {
    let repo = Repo::new();
    new_initiative(&repo.path, "Greetings");
    let store = repo.store();
    let head = store
        .read::<Initiative>(InitiativeId::new(1))
        .unwrap()
        .unwrap()
        .head;
    store
        .append::<Initiative>(
            InitiativeId::new(1),
            Some(head),
            &Record::Event(InitiativeEvent::MissionAdded {
                mission: MissionId::new(9),
            }),
            HUMAN_ACTOR,
        )
        .unwrap();
    assert_eq!(
        plain(&repo, &["show", "INI-0001"]).stdout,
        "initiative INI-0001 active 0/1 Greetings\nmember MIS-0009 missing\nbody Say hello.\n"
    );
}

#[test]
fn log_lists_created_added_and_removed_in_order() {
    let repo = greetings();
    step(
        &repo.path,
        &["initiative", "remove", "INI-0001", "MIS-0002"],
    );
    let run = plain(&repo, &["log", "INI-0001"]);
    let names: Vec<&str> = run
        .stdout
        .lines()
        .map(|line| line.split_whitespace().nth(2).unwrap_or_default())
        .collect();
    assert_eq!(
        names,
        [
            "created",
            "mission_added",
            "mission_added",
            "mission_removed"
        ],
        "{}",
        run.stdout
    );
    assert!(
        run.stdout
            .lines()
            .all(|line| line.starts_with("event INI-0001 "))
    );
    let json = repo.run(&["log", "INI-0001", "--json"]).json();
    let events: Vec<&str> = json
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["event"].as_str().unwrap())
        .collect();
    assert_eq!(events, names);
}

#[test]
fn log_of_every_entity_includes_the_initiatives() {
    let repo = greetings();
    let run = plain(&repo, &["log"]);
    assert!(
        run.stdout.contains("event INI-0001 created "),
        "{}",
        run.stdout
    );
}

#[test]
fn search_finds_an_initiative_by_its_title_and_by_its_body() {
    let repo = greetings();
    let by_title = plain(&repo, &["search", "Greetings"]);
    assert!(
        by_title
            .stdout
            .lines()
            .any(|line| line == "initiative INI-0001 active 1/2 Greetings"),
        "{}",
        by_title.stdout
    );
    assert!(by_title.stdout.contains("hit INI-0001 title 1 Greetings"));
    let by_body = plain(&repo, &["search", "say hello"]);
    assert!(
        by_body.stdout.contains("hit INI-0001 body 1 Say hello."),
        "{}",
        by_body.stdout
    );
    let typed = plain(&repo, &["search", "Greetings", "--type", "initiatives"]);
    assert!(typed.stdout.contains("INI-0001"), "{}", typed.stdout);
    let other = plain(&repo, &["search", "Greetings", "--type", "missions"]);
    assert!(!other.stdout.contains("INI-0001"), "{}", other.stdout);
    let json = repo.run(&["search", "Greetings", "--json"]).json();
    let found = &json["matches"][0];
    assert_eq!(found["id"], "INI-0001", "{json}");
    assert_eq!(found["kind"], "initiative", "{json}");
    assert_eq!(found["state"], "active", "{json}");
}

#[test]
fn help_lists_initiative_with_the_humans_commands() {
    let repo = Repo::new();
    let run = repo.run(&["--help"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let work: Vec<&str> = run
        .stdout
        .lines()
        .skip_while(|line| *line != "Work:")
        .skip(1)
        .take_while(|line| line.starts_with("  "))
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    assert!(work.contains(&"initiative"), "{}", run.stdout);
    let agent: Vec<&str> = run
        .stdout
        .lines()
        .skip_while(|line| *line != "Agent:")
        .skip(1)
        .take_while(|line| line.starts_with("  "))
        .collect();
    assert!(
        !agent.iter().any(|line| line.contains("initiative")),
        "{}",
        run.stdout
    );
}

/// An authority with two clones that both know INI-0001, INI-0002 and MIS-0001.
fn clones() -> Pair {
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    mission(&Store::open(&pair.a).unwrap(), "Shared", 1);
    new_initiative(&pair.a, "Greetings");
    new_initiative(&pair.a, "Command line");
    synced(&pair.a);
    step(&pair.b, &["init"]);
    synced(&pair.b);
    pair
}

/// `sync` prints a line for each ref it moves, so it is run, not stepped.
fn synced(path: &Path) {
    let run = run(path, &["sync"]);
    assert_eq!(run.code, 0, "{}\n{}", run.stderr, run.stdout);
}

fn sync_all(pair: &Pair) {
    // Each clone pushes what it has, then fetches what the other pushed.
    for path in [&pair.a, &pair.b, &pair.a] {
        synced(path);
    }
}

#[test]
fn an_initiative_created_in_one_clone_appears_in_the_other_after_sync() {
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    step(&pair.b, &["init"]);
    mission(&Store::open(&pair.a).unwrap(), "Shared", 1);
    new_initiative(&pair.a, "Greetings");
    step(&pair.a, &["initiative", "add", "INI-0001", "MIS-0001"]);
    assert_eq!(
        run(&pair.b, &["list", "initiatives", "--json"]).stdout,
        "",
        "the other clone knows nothing before the sync"
    );
    synced(&pair.a);
    synced(&pair.b);
    let listed = run_form(&pair.b, "plain", &["list", "initiatives"]);
    assert_eq!(listed.stdout, "initiative INI-0001 planned 0/1 Greetings\n");
    let shown = run_form(&pair.b, "plain", &["show", "INI-0001"]);
    assert!(
        shown.stdout.contains("member MIS-0001 draft Shared"),
        "{}",
        shown.stdout
    );
    assert!(
        refs(&pair.b)
            .iter()
            .any(|line| line.starts_with("refs/minifactory/initiatives/INI-0001 "))
    );
}

#[test]
fn two_clones_that_add_one_mission_to_two_initiatives_see_it_marked_until_one_removes_it() {
    let pair = clones();
    step(&pair.a, &["initiative", "add", "INI-0001", "MIS-0001"]);
    step(&pair.b, &["initiative", "add", "INI-0002", "MIS-0001"]);
    sync_all(&pair);
    for path in [&pair.a, &pair.b] {
        let first = run_form(path, "plain", &["show", "INI-0001"]);
        assert!(
            first
                .stdout
                .contains("member MIS-0001 draft Shared also in INI-0002"),
            "{}",
            first.stdout
        );
        let second = run_form(path, "plain", &["show", "INI-0002"]);
        assert!(
            second
                .stdout
                .contains("member MIS-0001 draft Shared also in INI-0001"),
            "{}",
            second.stdout
        );
    }
    // While it is in either, a third initiative cannot take it.
    new_initiative(&pair.a, "Third");
    let refused = run(&pair.a, &["initiative", "add", "INI-0003", "MIS-0001"]);
    refused.assert_one_line_error();
    let json = run(&pair.a, &["show", "INI-0001", "--json"]).json();
    assert_eq!(
        json["members"][0]["also_in"],
        serde_json::json!(["INI-0002"])
    );

    step(&pair.a, &["initiative", "remove", "INI-0001", "MIS-0001"]);
    let cleared = run_form(&pair.a, "plain", &["show", "INI-0002"]);
    assert!(!cleared.stdout.contains("also in"), "{}", cleared.stdout);
    assert!(
        cleared.stdout.contains("member MIS-0001 draft Shared"),
        "{}",
        cleared.stdout
    );
}
