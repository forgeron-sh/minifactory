//! MIS-0083 milestone 2: `minifactory initiative` creates, moves, shows and lists
//! initiatives (DEC-0048); the three moves are human gates (DEC-0010).

use serde_json::Value;

use crate::common::*;

const AGENTS: [&str; 4] = ["author", "coder", "reviewer", "fixer"];
const GOAL: &str = "Notes keep their kind.\nThey are read by type.";

/// A repository with its store initialised.
fn repo() -> Repo {
    let repo = Repo::new();
    crate::drive::code_commit(&repo);
    step(&repo.path, &["init"]);
    repo
}

/// `initiative new` as the human; the id it printed.
fn new(repo: &Repo, title: &str) -> String {
    let run = step(
        &repo.path,
        &[
            "initiative",
            "new",
            "--title",
            title,
            "--goal",
            GOAL,
            "--json",
        ],
    );
    run.json()["id"].as_str().unwrap().to_owned()
}

fn status_of(repo: &Repo, id: &str) -> String {
    let shown = repo.run(&["show", id, "--json"]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    shown.json()["state"].as_str().unwrap().to_owned()
}

#[test]
fn the_human_creates_a_draft_initiative_and_is_told_what_to_run_next() {
    let repo = repo();
    let run = step(
        &repo.path,
        &[
            "initiative",
            "new",
            "--title",
            "Typed notes",
            "--goal",
            GOAL,
        ],
    );
    assert_eq!(
        run.stdout,
        "initiative INI-0001 draft Typed notes\nnext minifactory initiative activate INI-0001\n"
    );
    let run = step(
        &repo.path,
        &[
            "initiative",
            "new",
            "--title",
            "Second",
            "--goal",
            GOAL,
            "--json",
        ],
    );
    let value = run.json();
    assert_eq!(value["id"], "INI-0002");
    assert_eq!(value["state"], "draft");
    assert_eq!(value["title"], "Second");
    assert_eq!(value["goal"], GOAL);
    assert_eq!(status_of(&repo, "INI-0001"), "draft");
}

#[test]
fn each_agent_role_creates_an_initiative_under_its_marker() {
    let repo = repo();
    for (index, role) in AGENTS.iter().enumerate() {
        // Each role creates two: the plain run, then the JSON one.
        let id = format!("INI-{:04}", index * 2 + 1);
        let args = [
            "initiative",
            "new",
            "--title",
            "From an agent",
            "--goal",
            GOAL,
        ];
        let run = run_as(&repo.path, role, &args);
        assert_eq!(run.code, 0, "{role}: {}", run.stderr);
        assert_eq!(
            run.stdout,
            format!(
                "initiative {id} draft From an agent\nnext minifactory initiative activate {id}\n"
            ),
            "{role}"
        );
        let json = run_as(&repo.path, role, &[args.as_slice(), &["--json"]].concat());
        assert_eq!(json.code, 0, "{role}: {}", json.stderr);
        let value = json.json();
        for key in ["id", "state", "title", "goal"] {
            assert!(value.get(key).is_some(), "{role}: {key} in {value}");
        }
        assert_eq!(value["state"], "draft");
    }
}

#[test]
fn a_title_or_a_goal_the_model_refuses_is_refused_before_an_identifier_is_allocated() {
    let repo = repo();
    let long_title = "t".repeat(121);
    let long_goal = "g".repeat(2049);
    let cases: [(&str, &str); 6] = [
        ("", GOAL),
        ("  ", GOAL),
        (&long_title, GOAL),
        ("two\nlines", GOAL),
        ("Title", ""),
        ("Title", &long_goal),
    ];
    for (title, goal) in cases {
        let before = state_of(&repo.path);
        let run = repo.run(&["initiative", "new", "--title", title, "--goal", goal]);
        run.assert_one_line_error();
        assert_eq!(state_of(&repo.path), before, "{title:.20?} {goal:.20?}");
    }
    let blank_goal = repo.run(&["initiative", "new", "--title", "Title", "--goal", " \n "]);
    blank_goal.assert_one_line_error();
    // No counter moved: the first valid one is INI-0001.
    assert_eq!(new(&repo, "Fits"), "INI-0001");
    // The limits themselves are accepted.
    let run = repo.run(&[
        "initiative",
        "new",
        "--title",
        &"t".repeat(120),
        "--goal",
        &"g".repeat(2048),
    ]);
    assert_eq!(run.code, 0, "{}", run.stderr);
}

#[test]
fn the_three_gates_are_refused_to_every_agent_role_before_the_store_is_opened() {
    let repo = repo();
    new(&repo, "Typed notes");
    let outside = repo.outside();
    for gate in ["activate", "done", "abandon"] {
        for role in AGENTS {
            for id in ["INI-0001", "INI-0099"] {
                let before = state_of(&repo.path);
                let run = run_as(&repo.path, role, &["initiative", gate, id]);
                let line = run.assert_one_line_refusal();
                assert!(
                    line.contains(&format!("initiative {gate}")) && line.contains("DEC-0010"),
                    "{role} {gate} {id}: {line}"
                );
                assert_eq!(state_of(&repo.path), before, "{role} {gate} {id} wrote");
                // Outside a repository the refusal is the same: the gate comes first.
                let run = run_as(&outside, role, &["initiative", gate, id]);
                let line = run.assert_one_line_refusal();
                assert!(line.contains("DEC-0010"), "{role} {gate} {id}: {line}");
                assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
            }
        }
    }
    assert_eq!(status_of(&repo, "INI-0001"), "draft");
}

#[test]
fn the_human_activates_then_finishes_and_abandons() {
    let repo = repo();
    let first = new(&repo, "Typed notes");
    let run = step(&repo.path, &["initiative", "activate", &first]);
    assert_eq!(run.stdout, "initiative INI-0001 active Typed notes\n");
    assert_eq!(status_of(&repo, &first), "active");
    let run = step(&repo.path, &["initiative", "done", &first]);
    assert_eq!(run.stdout, "initiative INI-0001 done Typed notes\n");
    assert_eq!(status_of(&repo, &first), "done");

    let draft = new(&repo, "A draft");
    let run = step(&repo.path, &["initiative", "abandon", &draft]);
    assert_eq!(run.stdout, "initiative INI-0002 abandoned A draft\n");
    let live = new(&repo, "A live one");
    step(&repo.path, &["initiative", "activate", &live]);
    let run = step(&repo.path, &["initiative", "abandon", &live, "--json"]);
    let value = run.json();
    assert_eq!(value["state"], "abandoned");
    assert_eq!(value["id"], "INI-0003");
    assert_eq!(value["title"], "A live one");
    assert_eq!(status_of(&repo, &live), "abandoned");
}

#[test]
fn with_an_authority_a_gate_ends_with_the_unsent_lines() {
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    let id = step(
        &pair.a,
        &[
            "initiative",
            "new",
            "--title",
            "T",
            "--goal",
            GOAL,
            "--json",
        ],
    )
    .json()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for (gate, line) in [
        ("activate", "initiative INI-0001 active T"),
        ("done", "initiative INI-0001 done T"),
    ] {
        let run = step(&pair.a, &["initiative", gate, &id]);
        assert_eq!(
            run.stdout,
            format!("{line}\nunsent origin\nnext minifactory sync\n"),
            "{gate}"
        );
    }
    let other = step(
        &pair.a,
        &["initiative", "new", "--title", "U", "--goal", GOAL],
    );
    assert!(other.stdout.contains("initiative INI-0002 draft U"));
    let run = step(&pair.a, &["initiative", "abandon", "INI-0002"]);
    assert_eq!(
        run.stdout,
        "initiative INI-0002 abandoned U\nunsent origin\nnext minifactory sync\n"
    );
}

#[test]
fn a_move_the_life_cycle_does_not_allow_is_refused_naming_the_status_and_writes_nothing() {
    let repo = repo();
    let draft = new(&repo, "Draft");
    let activated = active_second(&repo);
    let done = finished(&repo);
    let abandoned = abandoned(&repo);
    let cases: Vec<(&str, &str, &str)> = vec![
        (&activated, "activate", "active"),
        (&draft, "done", "draft"),
        (&done, "activate", "done"),
        (&done, "done", "done"),
        (&done, "abandon", "done"),
        (&abandoned, "activate", "abandoned"),
        (&abandoned, "done", "abandoned"),
        (&abandoned, "abandon", "abandoned"),
    ];
    for (id, gate, status) in cases {
        let before = state_of(&repo.path);
        let run = repo.run(&["initiative", gate, id]);
        let line = run.assert_one_line_error();
        assert!(line.contains(status), "{id} {gate}: {line}");
        assert!(line.contains(id), "{id} {gate}: {line}");
        assert_eq!(state_of(&repo.path), before, "{id} {gate} wrote");
    }
}

fn active_second(repo: &Repo) -> String {
    let id = new(repo, "Active");
    step(&repo.path, &["initiative", "activate", &id]);
    id
}

fn finished(repo: &Repo) -> String {
    let id = active_second(repo);
    step(&repo.path, &["initiative", "done", &id]);
    id
}

fn abandoned(repo: &Repo) -> String {
    let id = new(repo, "Given up");
    step(&repo.path, &["initiative", "abandon", &id]);
    id
}

#[test]
fn an_identifier_that_names_nothing_or_another_kind_is_refused_and_writes_nothing() {
    let repo = repo();
    new(&repo, "Typed notes");
    crate::common::step(
        &repo.path,
        &["decision", "propose", "--title", "D", "--body", BODY],
    );
    let plan = plan_file(&repo.outside(), "plan", &plan_text("A mission", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    for gate in ["activate", "done", "abandon"] {
        for id in ["INI-0099", "MIS-0001", "DEC-0001", "INI-1", "nope"] {
            let before = state_of(&repo.path);
            let run = repo.run(&["initiative", gate, id]);
            run.assert_one_line_error();
            assert_eq!(state_of(&repo.path), before, "{gate} {id} wrote");
        }
    }
}

#[test]
fn show_and_initiative_show_print_the_same_text_and_json() {
    let repo = repo();
    let id = new(&repo, "Typed notes");
    step(&repo.path, &["initiative", "activate", &id]);
    let generic = repo.run(&["show", &id]);
    let specific = repo.run(&["initiative", "show", &id]);
    assert_eq!(generic.code, 0, "{}", generic.stderr);
    assert_eq!(specific.stdout, generic.stdout);
    assert!(generic.stdout.contains("Typed notes"), "{}", generic.stdout);
    assert!(generic.stdout.contains("active"), "{}", generic.stdout);
    assert!(generic.stdout.contains("They are read by type."));
    let generic = repo.run(&["show", &id, "--json"]).json();
    let specific = repo.run(&["initiative", "show", &id, "--json"]).json();
    assert_eq!(generic, specific);
    assert_eq!(generic["kind"], "initiative");
    assert_eq!(generic["state"], "active");
    assert_eq!(generic["title"], "Typed notes");
    assert_eq!(generic["body"], GOAL);
    assert_eq!(
        repo.run(&["initiative", "show", "INI-0099"]).code,
        repo.run(&["show", "INI-0099"]).code
    );
    // Another kind's identifier is read by `show` as well, so it is by `initiative show`.
    assert_eq!(
        repo.run(&["initiative", "show", "INI-0099"]).stderr,
        repo.run(&["show", "INI-0099"]).stderr
    );
}

#[test]
fn list_initiatives_and_initiative_list_print_the_same_rows() {
    let repo = repo();
    let empty = repo.run(&["list", "initiatives"]);
    assert_eq!(empty.code, 0, "{}", empty.stderr);
    assert_eq!(empty.stdout, "none initiatives\n");
    assert_eq!(
        repo.run(&["initiative", "list"]).stdout,
        "none initiatives\n"
    );

    new(&repo, "First");
    let second = new(&repo, "Second");
    step(&repo.path, &["initiative", "activate", &second]);
    let list = repo.run(&["list", "initiatives"]);
    assert_eq!(
        list.stdout,
        "initiative INI-0001 draft First\ninitiative INI-0002 active Second\n"
    );
    assert_eq!(repo.run(&["initiative", "list"]).stdout, list.stdout);
    assert_eq!(
        repo.run(&["initiative", "list", "--json"]).stdout,
        repo.run(&["list", "initiatives", "--json"]).stdout
    );
    let active = repo.run(&["list", "initiatives", "--state", "active"]);
    assert_eq!(active.stdout, "initiative INI-0002 active Second\n");
    let bad = repo.run(&["list", "initiatives", "--state", "proposed"]);
    bad.assert_one_line_error();
}

#[test]
fn log_prints_the_creation_then_the_events_of_an_initiative() {
    let repo = repo();
    let id = new(&repo, "Typed notes");
    step(&repo.path, &["initiative", "activate", &id]);
    step(&repo.path, &["initiative", "done", &id]);
    let rows = repo.run(&["log", &id, "--json"]).json();
    let events: Vec<&str> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["event"].as_str().unwrap())
        .collect();
    assert_eq!(events, ["created", "activated", "done"]);
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .all(|row| row["id"] == "INI-0001")
    );
    let all = repo.run(&["log", "--json"]).json();
    let mine: Vec<&Value> = all
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["id"] == "INI-0001")
        .collect();
    assert_eq!(mine.len(), 3);
}

#[test]
fn search_finds_an_initiative_by_a_word_of_its_goal_with_and_without_a_type() {
    let repo = repo();
    new(&repo, "Typed notes");
    for args in [
        &["search", "kind"][..],
        &["search", "kind", "--type", "initiatives"],
    ] {
        let run = repo.run(args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
        assert!(run.stdout.contains("INI-0001"), "{args:?}: {}", run.stdout);
    }
    let by_title = repo.run(&["search", "Typed"]);
    assert!(by_title.stdout.contains("INI-0001"), "{}", by_title.stdout);
    let json = repo.run(&["search", "kind", "--json"]).json();
    assert!(json.to_string().contains("INI-0001"), "{json}");
    let none = repo.run(&["search", "nothing-like-this", "--type", "initiatives"]);
    assert_eq!(none.code, 0, "{}", none.stderr);
    assert!(!none.stdout.contains("INI-0001"));
}

#[test]
fn the_generic_reads_and_note_moves_know_the_initiative_kind() {
    let repo = repo();
    new(&repo, "Typed notes");
    let missing = repo.run(&["show", "INI-0099"]);
    let line = missing.assert_one_line_error();
    assert!(line.contains("minifactory list initiatives"), "{line}");

    let link = run(
        &repo.path,
        &[
            "note", "write", "note", "--title", "About it", "--scope", "project", "--link",
            "INI-0001",
        ],
    );
    assert_eq!(link.code, 0, "{}", link.stderr);
    let before = state_of(&repo.path);
    let dangling = run(
        &repo.path,
        &[
            "note",
            "write",
            "note",
            "--title",
            "About none",
            "--scope",
            "project",
            "--link",
            "INI-0099",
        ],
    );
    dangling.assert_one_line_error();
    assert_eq!(state_of(&repo.path), before);

    let fix = repo.run(&["note", "fix", "INI-0001"]);
    let line = fix.assert_one_line_error();
    assert!(line.contains("not a note"), "{line}");
    for args in [
        &["note", "claim", "INI-0001", "--link", "MIL-0001"][..],
        &["note", "archive", "INI-0001"],
        &["note", "accept", "INI-0001"],
        &["note", "close", "INI-0001"],
    ] {
        let run = repo.run(args);
        let line = run.assert_one_line_error();
        assert!(line.contains("not a note"), "{args:?}: {line}");
    }

    let logs = repo.run(&["logs", "INI-0001"]);
    let line = logs.assert_one_line_error();
    assert!(
        line.contains("only a session or a mission has a log"),
        "{line}"
    );
    // `--scope initiative` is still refused, naming DEC-0048.
    let scope = repo.run(&[
        "note",
        "write",
        "note",
        "--title",
        "T",
        "--scope",
        "initiative",
    ]);
    assert!(
        scope.code != 0 && scope.stderr.contains("DEC-0048"),
        "{}",
        scope.stderr
    );
}
