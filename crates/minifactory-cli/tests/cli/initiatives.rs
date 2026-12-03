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
    assert_eq!(
        run.stdout,
        "initiative INI-0001 active Typed notes\ndrive DRV-0002 INI-0001\n"
    );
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
        (
            "activate",
            "initiative INI-0001 active T\ndrive DRV-0002 INI-0001",
        ),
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
        // Another kind or a malformed identifier is a usage error; a well-formed one
        // that names nothing is a failure.
        for (id, code) in [
            ("INI-0099", 1),
            ("MIS-0001", 2),
            ("DEC-0001", 2),
            ("INI-1", 2),
            ("nope", 2),
        ] {
            let before = state_of(&repo.path);
            let run = repo.run(&["initiative", gate, id]);
            run.assert_one_line_with_code(code);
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
    // The bare word `initiative` names no initiative: a usage error.
    let scope = repo.run(&[
        "note",
        "write",
        "note",
        "--title",
        "T",
        "--scope",
        "initiative",
    ]);
    assert!(scope.assert_usage_error().contains("INI-0001"));
}

// MIS-0083 milestone 3: a mission names one initiative, which lists it and cannot be
// done while a mission of it is under way.

use minifactory_model::{
    Declaration, Drive, DriveId, InitiativeId, MAX_FIX_ROUNDS, MissionId, MissionSnapshot,
    MissionState,
};
use minifactory_store::{Record, Store};

const STATES: [&str; 8] = [
    "draft",
    "ready",
    "running",
    "review",
    "problem",
    "held",
    "done",
    "abandoned",
];

fn ini(n: u32) -> InitiativeId {
    InitiativeId::new(n)
}

/// A mission in the state `state`, written through the store, naming `initiative`.
fn in_state(store: &Store, state: &str, initiative: Option<InitiativeId>) -> MissionId {
    let (id, milestones) = mission_of(store, state, 2, initiative);
    match state {
        "draft" => {}
        "ready" => declare(store, id, vec![Declaration::Validate]),
        "running" => {
            let mut start = vec![Declaration::Validate];
            start.extend(steps(milestones[0]).into_iter().take(1));
            declare(store, id, start);
        }
        "review" => to_review(store, id, &milestones),
        "held" => declare(
            store,
            id,
            vec![
                Declaration::Validate,
                Declaration::Hold {
                    reason: "stopped".to_owned(),
                    next: "minifactory show MIS-0001".to_owned(),
                },
            ],
        ),
        "problem" => {
            to_review(store, id, &milestones);
            for n in 1..=MAX_FIX_ROUNDS {
                round(store, id, n);
            }
            declare(store, id, vec![not_valid(Vec::new())]);
        }
        "done" => {
            to_review(store, id, &milestones);
            declare(store, id, vec![Declaration::Valid]);
        }
        "abandoned" => declare(store, id, vec![Declaration::Abandon]),
        other => panic!("no state {other}"),
    }
    id
}

fn mission_state(repo: &Repo, id: MissionId) -> MissionState {
    repo.store()
        .read::<MissionSnapshot>(id)
        .unwrap()
        .unwrap()
        .snapshot
        .state
}

/// A repository with INI-0001 active.
fn with_active() -> Repo {
    let repo = repo();
    let id = new(&repo, "Typed notes");
    step(&repo.path, &["initiative", "activate", &id]);
    repo
}

fn done_is_refused_by_a_mission(state: &str) {
    let repo = with_active();
    let store = repo.store();
    let mission = in_state(&store, state, Some(ini(1)));
    assert_eq!(mission_state(&repo, mission).as_str(), state);
    let before = state_of(&repo.path);
    let run = repo.run(&["initiative", "done", "INI-0001"]);
    let line = run.assert_one_line_error();
    assert!(
        line.contains(&mission.to_string()) && line.contains(state),
        "{state}: {line}"
    );
    assert_eq!(state_of(&repo.path), before, "{state}: the refusal wrote");
    assert_eq!(status_of(&repo, "INI-0001"), "active");
}

macro_rules! under_way {
    ($($name:ident: $state:literal),* $(,)?) => {$(
        #[test]
        fn $name() {
            done_is_refused_by_a_mission($state);
        }
    )*};
}

under_way! {
    done_is_refused_by_a_draft_mission: "draft",
    done_is_refused_by_a_ready_mission: "ready",
    done_is_refused_by_a_running_mission: "running",
    done_is_refused_by_a_mission_in_review: "review",
    done_is_refused_by_a_mission_in_problem: "problem",
    done_is_refused_by_a_held_mission: "held",
}

#[test]
fn done_names_every_mission_under_way_with_its_state_on_one_line() {
    let repo = with_active();
    let store = repo.store();
    let draft = in_state(&store, "draft", Some(ini(1)));
    let held = in_state(&store, "held", Some(ini(1)));
    let line = repo.run(&["initiative", "done", "INI-0001"]);
    let line = line.assert_one_line_error();
    assert!(line.contains(&format!("{draft} draft")), "{line}");
    assert!(line.contains(&format!("{held} held")), "{line}");
}

#[test]
fn done_is_accepted_with_only_done_and_abandoned_missions_with_none_and_with_others_under_way() {
    // Done and abandoned missions of the initiative.
    let repo = with_active();
    let store = repo.store();
    in_state(&store, "done", Some(ini(1)));
    in_state(&store, "abandoned", Some(ini(1)));
    let run = repo.run(&["initiative", "done", "INI-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(status_of(&repo, "INI-0001"), "done");

    // No mission at all.
    let repo = with_active();
    assert_eq!(repo.run(&["initiative", "done", "INI-0001"]).code, 0);

    // A mission of another initiative, or of none, under way.
    let repo = with_active();
    step(
        &repo.path,
        &["initiative", "new", "--title", "Other", "--goal", GOAL],
    );
    let store = repo.store();
    for state in STATES {
        in_state(&store, state, Some(ini(2)));
        in_state(&store, state, None);
    }
    let run = repo.run(&["initiative", "done", "INI-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(status_of(&repo, "INI-0001"), "done");
}

#[test]
fn abandon_checks_no_mission_and_leaves_the_missions_as_they_are() {
    for state in ["draft", "running", "held"] {
        let repo = with_active();
        let store = repo.store();
        let mission = in_state(&store, state, Some(ini(1)));
        let run = repo.run(&["initiative", "abandon", "INI-0001"]);
        assert_eq!(run.code, 0, "{state}: {}", run.stderr);
        assert_eq!(status_of(&repo, "INI-0001"), "abandoned");
        assert_eq!(mission_state(&repo, mission).as_str(), state);
    }
}

/// Writes a commit holding `state` as `state.json` and an empty `event.json` and moves
/// `reference` to it: a ref as another writer, or damage, could leave.
fn plant(repo: &Repo, reference: &str, state: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let blob = |text: &str| {
        let mut child = Command::new("git")
            .current_dir(&repo.path)
            .args(["hash-object", "-w", "--stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stdout)
            .unwrap()
            .trim()
            .to_owned()
    };
    let listing = format!(
        "100644 blob {}\tevent.json\n100644 blob {}\tstate.json\n",
        blob("{}"),
        blob(state)
    );
    let mut child = Command::new("git")
        .current_dir(&repo.path)
        .arg("mktree")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(listing.as_bytes())
        .unwrap();
    let tree = String::from_utf8(child.wait_with_output().unwrap().stdout)
        .unwrap()
        .trim()
        .to_owned();
    let commit = git_with_env(
        &repo.path,
        &["commit-tree", &tree, "-m", "planted by a test"],
        &[
            ("GIT_AUTHOR_NAME", "t"),
            ("GIT_AUTHOR_EMAIL", "t@t"),
            ("GIT_COMMITTER_NAME", "t"),
            ("GIT_COMMITTER_EMAIL", "t@t"),
        ],
    );
    repo.git(&["update-ref", reference, &commit]);
}

#[test]
fn done_is_refused_naming_a_mission_ref_that_cannot_be_read() {
    // A snapshot that parses but breaks a rule between its fields.
    let repo = with_active();
    in_state(&repo.store(), "done", Some(ini(1)));
    plant(
        &repo,
        "refs/minifactory/missions/MIS-0002",
        r#"{"mission":{"id":"MIS-0002","title":"Broken","decided":[],"drives":[],"milestones":[],"body":"","initiative":"INI-0001"},"state":"running","round":99}"#,
    );
    let before = state_of(&repo.path);
    let run = repo.run(&["initiative", "done", "INI-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0002"), "{line}");
    assert_eq!(state_of(&repo.path), before);

    // A ref that holds no snapshot at all.
    let repo = with_active();
    in_state(&repo.store(), "done", Some(ini(1)));
    plant(&repo, "refs/minifactory/missions/MIS-0003", "not json");
    let before = state_of(&repo.path);
    let run = repo.run(&["initiative", "done", "INI-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0003"), "{line}");
    assert_eq!(state_of(&repo.path), before);
    assert_eq!(status_of(&repo, "INI-0001"), "active");
}

#[test]
fn done_names_the_status_of_an_initiative_that_cannot_be_finished_before_its_missions() {
    // INI-0001 draft, INI-0003 done, INI-0004 abandoned, each with a mission under way.
    let repo = with_four();
    let store = repo.store();
    for (initiative, status) in [(1, "draft"), (3, "done"), (4, "abandoned")] {
        let mission = in_state(&store, "draft", Some(ini(initiative)));
        let name = format!("INI-{initiative:04}");
        let before = state_of(&repo.path);
        let line = repo
            .run(&["initiative", "done", &name])
            .assert_one_line_error()
            .to_owned();
        assert!(line.contains(status), "{status}: {line}");
        assert!(!line.contains(&mission.to_string()), "{status}: {line}");
        assert_eq!(state_of(&repo.path), before, "{status}: the refusal wrote");
        assert_eq!(status_of(&repo, &name), status);
    }
}

#[test]
fn done_ignores_a_ref_under_missions_that_is_no_mission_identifier() {
    let repo = with_active();
    for name in ["junk", "MIS-1"] {
        plant(
            &repo,
            &format!("refs/minifactory/missions/{name}"),
            "not json",
        );
    }
    let run = repo.run(&["initiative", "done", "INI-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(status_of(&repo, "INI-0001"), "done");
}

/// `text` with the key of `initiative` added to the plan's top level.
fn plan_naming(title: &str, initiative: &str) -> String {
    plan_text(title, &[]).replacen(
        "model = \"sonnet\"\n",
        &format!("model = \"sonnet\"\ninitiative = \"{initiative}\"\n"),
        1,
    )
}

/// A repository holding INI-0001 draft, INI-0002 active, INI-0003 done and INI-0004
/// abandoned.
fn with_four() -> Repo {
    let repo = repo();
    for title in ["Draft", "Active", "Done", "Gone"] {
        new(&repo, title);
    }
    step(&repo.path, &["initiative", "activate", "INI-0002"]);
    step(&repo.path, &["initiative", "activate", "INI-0003"]);
    step(&repo.path, &["initiative", "done", "INI-0003"]);
    step(&repo.path, &["initiative", "abandon", "INI-0004"]);
    repo
}

#[test]
fn a_plan_naming_a_draft_or_an_active_initiative_creates_a_mission_that_records_it() {
    let repo = with_four();
    for (index, initiative) in ["INI-0001", "INI-0002"].into_iter().enumerate() {
        let plan = plan_file(&repo.outside(), "plan", &plan_naming("Named", initiative));
        let run = step(&repo.path, &["mission", "new", "--from", &plan, "--json"]);
        assert_eq!(run.json()["initiative"], initiative);
        let id = format!("MIS-{:04}", index + 1);
        let shown = repo.run(&["show", &id, "--json"]).json();
        assert_eq!(shown["snapshot"]["mission"]["initiative"], initiative);
        let link = shown["links"]
            .as_array()
            .unwrap()
            .iter()
            .find(|link| link["relation"] == "initiative")
            .unwrap_or_else(|| panic!("no initiative link in {shown}"));
        assert_eq!(link["id"], initiative);
    }
}

#[test]
fn a_plan_naming_nothing_creates_the_mission_as_before() {
    let repo = with_four();
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Plain", &[]));
    let run = step(&repo.path, &["mission", "new", "--from", &plan]);
    assert_eq!(
        run.stdout,
        "mission MIS-0001 draft DRV-0004 Plain\nnext minifactory mission ready MIS-0001\n"
    );
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Plain", &[]));
    let run = step(&repo.path, &["mission", "new", "--from", &plan, "--json"]);
    let value = run.json();
    assert!(
        value.get("initiative").is_some_and(Value::is_null),
        "{value}"
    );
    let shown = repo.run(&["show", "MIS-0001", "--json"]).json();
    assert!(
        shown["snapshot"]["mission"].get("initiative").is_none(),
        "{shown}"
    );
    let text = repo.run(&["show", "MIS-0001"]).stdout;
    assert!(!text.contains("link initiative"), "{text}");
}

#[test]
fn a_plan_naming_an_initiative_that_does_not_exist_or_is_closed_is_refused_and_writes_nothing() {
    let repo = with_four();
    let cases = [
        ("INI-0099", "does not exist"),
        ("INI-0003", "done"),
        ("INI-0004", "abandoned"),
    ];
    for (initiative, why) in cases {
        let plan = plan_file(&repo.outside(), "plan", &plan_naming("Refused", initiative));
        let before = state_of(&repo.path);
        let run = repo.run(&["mission", "new", "--from", &plan]);
        let line = run.assert_one_line_error();
        assert!(line.contains(initiative) || line.contains(why), "{line}");
        assert!(line.contains(why), "{initiative}: {line}");
        if initiative == "INI-0099" {
            assert!(line.contains("minifactory list initiatives"), "{line}");
        }
        assert_eq!(state_of(&repo.path), before, "{initiative} wrote");
    }
}

#[test]
fn a_malformed_initiative_in_a_plan_is_a_plan_that_cannot_be_read() {
    let repo = with_four();
    for value in ["INI-1", "MIS-0001", ""] {
        let plan = plan_file(&repo.outside(), "plan", &plan_naming("Bad", value));
        let before = state_of(&repo.path);
        let run = repo.run(&["mission", "new", "--from", &plan]);
        let line = run.assert_one_line_error();
        assert!(line.contains("cannot read the plan"), "{line}");
        // The plan format names the key.
        assert!(line.contains("initiative = \"INI-"), "{line}");
        assert_eq!(state_of(&repo.path), before, "{value:?} wrote");
    }
}

#[test]
fn show_of_an_initiative_lists_the_missions_naming_it_in_identifier_order() {
    let repo = with_active();
    step(
        &repo.path,
        &["initiative", "new", "--title", "Other", "--goal", GOAL],
    );
    let store = repo.store();
    let first = in_state(&store, "running", Some(ini(1)));
    in_state(&store, "draft", Some(ini(2)));
    in_state(&store, "draft", None);
    let third = in_state(&store, "done", Some(ini(1)));
    let text = repo.run(&["show", "INI-0001"]).stdout;
    let links: Vec<&str> = text.lines().filter(|l| l.starts_with("link ")).collect();
    assert_eq!(
        links,
        [
            format!("link mission {first} running running"),
            format!("link mission {third} done done"),
            "link drive DRV-0002 - INI-0001".to_owned(),
        ]
    );
    // The initiative's own text is still there.
    assert!(
        text.starts_with("initiative INI-0001 active\ntitle Typed notes\n"),
        "{text}"
    );
    let json = repo.run(&["show", "INI-0001", "--json"]).json();
    let ids: Vec<&str> = json["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| link["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        [first.to_string(), third.to_string(), "DRV-0002".to_owned()]
    );
    assert!(
        json["links"]
            .as_array()
            .unwrap()
            .iter()
            .take(2)
            .all(|link| link["relation"] == "mission")
    );
    // The other initiative lists its one.
    let other = repo.run(&["show", "INI-0002"]).stdout;
    assert_eq!(other.lines().filter(|l| l.starts_with("link ")).count(), 1);
    // `initiative show` is the same read.
    assert_eq!(repo.run(&["initiative", "show", "INI-0001"]).stdout, text);
    // An initiative nothing names lists nothing.
    let none = repo.run(&["initiative", "new", "--title", "Alone", "--goal", GOAL]);
    assert_eq!(none.code, 0);
    assert!(
        !repo
            .run(&["show", "INI-0003"])
            .stdout
            .lines()
            .any(|l| l.starts_with("link "))
    );
}

#[test]
fn show_of_a_mission_ends_its_links_with_its_initiative() {
    let repo = with_active();
    let plan = plan_file(&repo.outside(), "plan", &plan_naming("Named", "INI-0001"));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    let text = repo.run(&["show", "MIS-0001"]).stdout;
    let links: Vec<&str> = text.lines().filter(|l| l.starts_with("link ")).collect();
    assert_eq!(
        links.last(),
        Some(&"link initiative INI-0001 active Typed notes")
    );
    assert!(links.len() > 1, "{links:?}");
    assert_eq!(
        links
            .iter()
            .filter(|link| link.starts_with("link initiative"))
            .count(),
        1
    );
}

#[test]
fn a_mission_ref_naming_an_initiative_that_does_not_exist_shows_it_as_missing() {
    let repo = repo();
    let store = repo.store();
    let id = in_state(&store, "draft", Some(ini(99)));
    let text = repo.run(&["show", &id.to_string()]).stdout;
    assert!(
        text.lines()
            .any(|line| line.starts_with("link initiative INI-0099 missing")),
        "{text}"
    );
}

// MIS-0084 milestone 2: the status of an initiative is checked when a note is written.

#[test]
fn a_note_at_an_initiative_stays_when_it_is_done_and_no_other_is_written_there() {
    let repo = with_initiatives();
    step(
        &repo.path,
        &[
            "note", "write", "trap", "--title", "Kept", "--scope", "INI-0002",
        ],
    );
    // MIS-0002 is a draft: an initiative with only draft missions can be finished.
    step(&repo.path, &["mission", "abandon", "MIS-0002"]);
    step(&repo.path, &["initiative", "done", "INI-0002"]);
    let before = state_of(&repo.path);
    let run = repo.run(&[
        "note", "write", "trap", "--title", "Late", "--scope", "INI-0002",
    ]);
    let line = run.assert_one_line_error();
    assert!(line.contains("done"), "{line}");
    let run = repo.run(&["question", "ask", "Late?", "--scope", "INI-0002"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("done"), "{line}");
    assert_eq!(state_of(&repo.path), before);
    // The note written while it was active is still there.
    let shown = repo.run(&["show", "TRP-0001"]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(shown.stdout.contains("INI-0002"), "{}", shown.stdout);
}

// MIS-0084 milestone 3: `show` of an initiative lists its live notes after its missions.

/// The `link` lines of `show <id>`.
fn link_lines(repo: &Repo, id: &str) -> Vec<String> {
    repo.run(&["show", id])
        .stdout
        .lines()
        .filter(|line| line.starts_with("link "))
        .map(str::to_owned)
        .collect()
}

#[test]
fn show_of_an_initiative_lists_its_live_notes_and_open_questions_after_its_missions() {
    let repo = with_initiatives();
    let write = |kind: &str, title: &str, scope: &str, extra: &[&str]| -> String {
        let mut args = vec!["note", "write", kind, "--title", title, "--scope", scope];
        args.extend_from_slice(extra);
        let run = step(&repo.path, &args);
        run.stdout.split_whitespace().nth(1).unwrap().to_owned()
    };
    let debt = ["--priority", "low", "--effort", "S"];
    write("debt", "Debt one", "INI-0001", &debt);
    let gone = write("debt", "Debt gone", "INI-0001", &debt);
    step(&repo.path, &["note", "obsolete", &gone, "not needed"]);
    let archived = write("note", "Note gone", "INI-0001", &[]);
    step(&repo.path, &["note", "archive", &archived]);
    write("trap", "Trap one", "INI-0001", &[]);
    let alert = write(
        "alert",
        "Alert one",
        "INI-0001",
        &["--level", "warning", "--link", "MIS-0001"],
    );
    step(&repo.path, &["note", "acknowledge", &alert]);
    let ask = |text: &str, scope: &str| {
        step(&repo.path, &["question", "ask", text, "--scope", scope]);
    };
    ask("Question one", "INI-0001");
    ask("Question gone", "INI-0001");
    step(&repo.path, &["answer", "QST-0002", "Done"]);
    // Not at INI-0001: the project, another initiative, a mission.
    write("note", "At the project", "project", &[]);
    write("trap", "At another", "INI-0002", &[]);
    write("debt", "At a mission", "MIS-0001", &debt);
    ask("At the project?", "project");
    ask("At another?", "INI-0002");

    let lines = link_lines(&repo, "INI-0001");
    assert!(lines[0].starts_with("link mission MIS-0001 "), "{lines:?}");
    // The drive made with the activation comes after the missions.
    assert!(lines[1].starts_with("link drive DRV-0002 "), "{lines:?}");
    let notes: Vec<&String> = lines[2..].iter().collect();
    // The set, then the order of `notes`.
    let mut listed: Vec<String> = notes.iter().map(|line| (*line).clone()).collect();
    listed.sort();
    assert_eq!(
        listed,
        [
            "link alert ALR-0001 acknowledged Alert one",
            "link debt DBT-0001 open Debt one",
            "link question QST-0001 open Question one",
            "link trap TRP-0001 active Trap one",
        ]
    );
    let order: Vec<String> = repo
        .run(&["notes", "--scope", "INI-0001"])
        .stdout
        .lines()
        .map(|line| line.split_whitespace().nth(1).unwrap().to_owned())
        .collect();
    let shown: Vec<String> = notes
        .iter()
        .map(|line| line.split_whitespace().nth(2).unwrap().to_owned())
        .collect();
    assert_eq!(shown, order);
    // `initiative show` is the same read.
    assert_eq!(
        repo.run(&["initiative", "show", "INI-0001"]).stdout,
        repo.run(&["show", "INI-0001"]).stdout
    );
    // JSON links: the missions, then the notes, with id, title and state.
    let json = repo.run(&["show", "INI-0001", "--json"]).json();
    let links = json["links"].as_array().unwrap();
    assert_eq!(links.len(), 1 + 1 + 4);
    assert_eq!(links[0]["relation"], "mission");
    assert_eq!(links[1]["relation"], "drive");
    let json_ids: Vec<&str> = links[2..]
        .iter()
        .map(|link| link["id"].as_str().unwrap())
        .collect();
    assert_eq!(json_ids, order);
    let alert_link = links.iter().find(|link| link["id"] == "ALR-0001").unwrap();
    assert_eq!(alert_link["relation"], "alert");
    assert_eq!(alert_link["title"], "Alert one");
    assert_eq!(alert_link["state"], "acknowledged");
    // The other initiative lists its own, and a draft one with nothing lists nothing.
    let other = link_lines(&repo, "INI-0002");
    assert!(other[0].starts_with("link mission MIS-0002 "), "{other:?}");
    assert!(other[1].starts_with("link drive DRV-0003 "), "{other:?}");
    assert_eq!(other.len(), 1 + 1 + 2, "{other:?}");
    // An initiative with no mission lists its drive only.
    let alone = link_lines(&repo, "INI-0004");
    assert_eq!(alone.len(), 1, "{alone:?}");
    assert!(alone[0].starts_with("link drive "), "{alone:?}");
}

#[test]
fn a_note_written_at_an_initiative_is_still_listed_when_it_is_done() {
    let repo = with_initiatives();
    step(
        &repo.path,
        &[
            "note", "write", "trap", "--title", "Kept", "--scope", "INI-0002",
        ],
    );
    step(&repo.path, &["mission", "abandon", "MIS-0002"]);
    step(&repo.path, &["initiative", "done", "INI-0002"]);
    let lines = link_lines(&repo, "INI-0002");
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[1].starts_with("link drive DRV-0003 "), "{lines:?}");
    assert_eq!(lines[2], "link trap TRP-0001 active Kept");
    let listed = repo.run(&["notes", "--scope", "INI-0002"]).stdout;
    assert!(listed.contains("TRP-0001"), "{listed}");
}

#[test]
fn status_lists_a_raised_alert_and_an_open_question_at_an_initiative_with_no_mission() {
    let repo = with_initiatives();
    step(
        &repo.path,
        &[
            "note",
            "write",
            "alert",
            "--title",
            "Disk full",
            "--scope",
            "INI-0001",
            "--level",
            "critical",
            "--link",
            "MIS-0001",
        ],
    );
    step(
        &repo.path,
        &["question", "ask", "Which way?", "--scope", "INI-0001"],
    );
    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == "waits ALR-0001 raised acknowledge Disk full")
        .unwrap_or_else(|| panic!("no waits line for the alert in {}", run.stdout));
    assert_eq!(lines[at + 1], "next minifactory note acknowledge ALR-0001");
    assert!(
        lines.contains(&"waits QST-0001 open a-non-blocking-answer Which way?"),
        "{}",
        run.stdout
    );
    let json = repo.run(&["status", "--json"]).json();
    for id in ["ALR-0001", "QST-0001"] {
        let item = json["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["id"] == id)
            .unwrap_or_else(|| panic!("{id} is not in {json}"));
        assert!(item.get("mission").is_none(), "{item}");
    }
}

// MIS-0085 milestone 4: an active initiative has its drive (DEC-0048), made with it.

use crate::drive::bare_initiative;

fn drive_ref(id: &str) -> String {
    format!("refs/minifactory/drives/{id}")
}

#[test]
fn activate_creates_the_drive_of_the_initiative_and_says_so() {
    let repo = repo();
    let first = new(&repo, "Typed notes");
    let run = step(&repo.path, &["initiative", "activate", &first]);
    assert_eq!(
        run.stdout,
        "initiative INI-0001 active Typed notes\ndrive DRV-0002 INI-0001\n"
    );
    let shown = repo.run(&["show", "DRV-0002", "--json"]).json();
    let drive = &shown["snapshot"];
    assert_eq!(drive["scope"], "initiative");
    assert_eq!(drive["lifetime"], "initiative");
    assert_eq!(drive["layout"], "free");
    assert_eq!(drive["writers"], serde_json::json!(["author", "reviewer"]));
    assert_eq!(drive["initiative"], "INI-0001");
    assert_eq!(drive["name"], "INI-0001");

    let second = new(&repo, "Second");
    let run = step(&repo.path, &["initiative", "activate", &second, "--json"]);
    let value = run.json();
    assert_eq!(value["drive"], "DRV-0003");
    assert_eq!(value["state"], "active");
    assert_eq!(value["id"], "INI-0002");

    let text = repo.run(&["show", "INI-0001"]).stdout;
    assert!(
        text.lines()
            .any(|line| line.starts_with("link drive DRV-0002")),
        "{text}"
    );
}

#[test]
fn activate_in_the_human_form_has_one_note_line_naming_the_drive() {
    let repo = repo();
    let id = new(&repo, "Typed notes");
    let run = run_form(&repo.path, "human", &["initiative", "activate", &id]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[1].contains("DRV-0002"), "{lines:?}");
    assert!(lines[1].starts_with("  "), "{lines:?}");
}

#[test]
fn a_refused_activation_writes_nothing_and_moves_no_counter() {
    let repo = repo();
    let draft = new(&repo, "Draft");
    let active = active_second(&repo);
    let done = finished(&repo);
    let abandoned = abandoned(&repo);
    for id in [&active, &done, &abandoned, "INI-0099"] {
        let before = state_of(&repo.path);
        let run = repo.run(&["initiative", "activate", id]);
        run.assert_one_line_error();
        assert_eq!(state_of(&repo.path), before, "{id} wrote");
    }
    for role in AGENTS {
        let before = state_of(&repo.path);
        let run = run_as(&repo.path, role, &["initiative", "activate", &draft]);
        run.assert_one_line_refusal();
        assert_eq!(state_of(&repo.path), before, "{role} wrote");
    }
    assert_eq!(status_of(&repo, &draft), "draft");
    // The next activation takes the next drive number: none was burnt.
    let run = step(&repo.path, &["initiative", "activate", &draft]);
    assert!(run.stdout.contains("drive DRV-0004 "), "{}", run.stdout);
}

#[test]
fn done_and_abandon_leave_the_drive_as_it_is() {
    let repo = repo();
    let first = new(&repo, "One");
    let second = new(&repo, "Two");
    step(&repo.path, &["initiative", "activate", &first]);
    step(&repo.path, &["initiative", "activate", &second]);
    let before = repo.git(&[
        "for-each-ref",
        "--format=%(refname) %(objectname)",
        "refs/minifactory/drives",
    ]);
    step(&repo.path, &["initiative", "done", &first]);
    step(&repo.path, &["initiative", "abandon", &second]);
    let after = repo.git(&[
        "for-each-ref",
        "--format=%(refname) %(objectname)",
        "refs/minifactory/drives",
    ]);
    assert_eq!(after, before);
    assert!(after.contains(&drive_ref("DRV-0002")));
    assert!(after.contains(&drive_ref("DRV-0003")));
}

#[test]
fn an_initiative_that_already_has_a_drive_is_activated_without_a_second_one() {
    let repo = repo();
    let id = new(&repo, "Typed notes");
    // A drive of the initiative made by hand before its activation.
    let store = repo.store();
    let drive = store.allocate::<DriveId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Drive>(
            drive,
            None,
            &Record::Created(Drive::for_initiative(drive, ini(1))),
            HUMAN_ACTOR,
        )
        .unwrap();
    let run = step(&repo.path, &["initiative", "activate", &id, "--json"]);
    assert_eq!(run.json()["drive"], "DRV-0002");
    // The project drive `init` made, and the one made by hand.
    assert_eq!(repo.store().list::<DriveId>().unwrap().ids.len(), 2);
    assert_eq!(status_of(&repo, &id), "active");
}

#[test]
fn show_lists_each_drive_of_the_initiative_after_its_missions() {
    let repo = with_active();
    let store = repo.store();
    let first = in_state(&store, "running", Some(ini(1)));
    // Two drives name INI-0001, as two clones can make before a sync.
    let other = store.allocate::<DriveId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Drive>(
            other,
            None,
            &Record::Created(Drive::for_initiative(other, ini(1))),
            HUMAN_ACTOR,
        )
        .unwrap();
    let links = link_lines(&repo, "INI-0001");
    assert_eq!(links.len(), 3, "{links:?}");
    assert!(
        links[0].starts_with(&format!("link mission {first} ")),
        "{links:?}"
    );
    assert!(links[1].starts_with("link drive DRV-0002"), "{links:?}");
    assert!(
        links[2].starts_with(&format!("link drive {other}")),
        "{links:?}"
    );
    let json = repo.run(&["show", "INI-0001", "--json"]).json();
    let relations: Vec<&str> = json["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| link["relation"].as_str().unwrap())
        .collect();
    assert_eq!(relations, ["mission", "drive", "drive"]);
    // An initiative with no drive lists none.
    let bare = bare_initiative(&repo);
    assert!(
        !link_lines(&repo, &bare)
            .iter()
            .any(|line| line.starts_with("link drive"))
    );
}

// MIS-0091 milestone 3: an initiative gathers notes by link (DEC-0051).

/// A debt at the project, written by the human; its id.
fn debt(repo: &Repo, title: &str) -> String {
    let run = step(
        &repo.path,
        &[
            "note",
            "write",
            "debt",
            "--title",
            title,
            "--scope",
            "project",
            "--priority",
            "high",
            "--effort",
            "S",
            "--json",
        ],
    );
    run.json()["id"].as_str().unwrap().to_owned()
}

/// An open question at the project, asked by the human; its id.
fn question(repo: &Repo, text: &str) -> String {
    let run = step(
        &repo.path,
        &["question", "ask", text, "--scope", "project", "--json"],
    );
    run.json()["id"].as_str().unwrap().to_owned()
}

fn new_with(repo: &Repo, title: &str, links: &[&str], extra: &[&str]) -> Run {
    let mut args = vec!["initiative", "new", "--title", title, "--goal", GOAL];
    for link in links {
        args.push("--link");
        args.push(link);
    }
    args.extend_from_slice(extra);
    repo.run(&args)
}

/// A repository with a debt (DBT-0001) and a question (QST-0001) at the project.
fn with_notes() -> Repo {
    let repo = repo();
    assert_eq!(debt(&repo, "Rename the helper"), "DBT-0001");
    assert_eq!(question(&repo, "Keep the old flag?"), "QST-0001");
    repo
}

#[test]
fn an_initiative_gathers_a_debt_and_a_question_and_says_so_in_json_and_show() {
    let repo = with_notes();
    let run = new_with(&repo, "Clean up", &["DBT-0001", "QST-0001"], &["--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    assert_eq!(value["id"], "INI-0001", "{value}");
    assert_eq!(value["state"], "draft", "{value}");
    assert_eq!(value["links"], serde_json::json!(["DBT-0001", "QST-0001"]));
    let shown = repo.run(&["show", "INI-0001", "--json"]).json();
    assert_eq!(
        shown["snapshot"]["links"],
        serde_json::json!(["DBT-0001", "QST-0001"]),
        "{shown}"
    );
    let gathered: Vec<(String, String)> = shown["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| {
            (
                link["relation"].as_str().unwrap().to_owned(),
                link["id"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        gathered,
        [
            ("debt".to_owned(), "DBT-0001".to_owned()),
            ("question".to_owned(), "QST-0001".to_owned())
        ]
    );
    let text = repo.run(&["show", "INI-0001"]).stdout;
    let lines: Vec<&str> = text.lines().filter(|l| l.starts_with("link ")).collect();
    assert_eq!(
        lines,
        [
            "link debt DBT-0001 open Rename the helper",
            "link question QST-0001 open Keep the old flag?"
        ],
        "{text}"
    );
}

#[test]
fn the_plain_lines_of_initiative_new_do_not_change_with_links() {
    let repo = with_notes();
    let run = new_with(&repo, "Clean up", &["DBT-0001"], &[]);
    assert_eq!(
        run.stdout,
        "initiative INI-0001 draft Clean up\nnext minifactory initiative activate INI-0001\n"
    );
    // Without a link the JSON holds an empty list.
    let run = new_with(&repo, "Plain", &[], &["--json"]);
    assert_eq!(run.json()["links"], serde_json::json!([]), "{}", run.stdout);
}

#[test]
fn the_links_are_listed_in_the_order_given() {
    let repo = with_notes();
    let run = new_with(&repo, "Clean up", &["QST-0001", "DBT-0001"], &["--json"]);
    assert_eq!(
        run.json()["links"],
        serde_json::json!(["QST-0001", "DBT-0001"])
    );
    let text = repo.run(&["show", "INI-0001"]).stdout;
    let lines: Vec<&str> = text.lines().filter(|l| l.starts_with("link ")).collect();
    assert!(lines[0].starts_with("link question QST-0001"), "{text}");
    assert!(lines[1].starts_with("link debt DBT-0001"), "{text}");
}

#[test]
fn the_gathered_notes_follow_the_mission_links_and_come_before_the_live_notes_of_the_scope() {
    let repo = with_notes();
    step(
        &repo.path,
        &["initiative", "new", "--title", "Scope", "--goal", GOAL],
    );
    step(&repo.path, &["initiative", "activate", "INI-0001"]);
    step(
        &repo.path,
        &[
            "note", "write", "note", "--title", "At scope", "--scope", "INI-0001",
        ],
    );
    let run = new_with(&repo, "Gatherer", &["DBT-0001"], &[]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    step(&repo.path, &["initiative", "activate", "INI-0002"]);
    step(
        &repo.path,
        &[
            "note", "write", "note", "--title", "Own", "--scope", "INI-0002",
        ],
    );
    let text = repo.run(&["show", "INI-0002"]).stdout;
    let positions: Vec<usize> = ["link debt DBT-0001", "link note NTE-0002"]
        .iter()
        .map(|needle| {
            text.find(needle)
                .unwrap_or_else(|| panic!("{needle} in {text}"))
        })
        .collect();
    assert!(positions[0] < positions[1], "{text}");
}

/// Every refusal of `--link` exits 1 naming the cause, writes nothing and allocates no
/// identifier: the state of the repository is the same after it.
fn refused(repo: &Repo, links: &[&str], cause: &str) {
    let before = state_of(&repo.path);
    let run = new_with(repo, "Refused", links, &[]);
    let line = run.assert_one_line_error();
    assert!(line.contains(cause), "{links:?}: {line}");
    assert_eq!(state_of(&repo.path), before, "{links:?} wrote");
}

#[test]
fn a_link_to_a_missing_note_is_refused_naming_it_and_notes() {
    let repo = with_notes();
    refused(&repo, &["DBT-0009"], "DBT-0009");
    refused(&repo, &["DBT-0001", "QST-0009"], "QST-0009");
    let line = new_with(&repo, "Refused", &["DBT-0009"], &[]).stderr;
    assert!(line.contains("minifactory notes"), "{line}");
}

#[test]
fn a_link_to_a_note_that_is_no_longer_live_is_refused_naming_its_status() {
    let repo = with_notes();
    step(&repo.path, &["note", "fix", "DBT-0001"]);
    refused(&repo, &["DBT-0001"], "fixed");
    refused(&repo, &["QST-0001", "DBT-0001"], "DBT-0001");
    // An answered question is not live either.
    step(&repo.path, &["answer", "QST-0001", "yes"]);
    refused(&repo, &["QST-0001"], "answered");
}

#[test]
fn a_link_to_a_mission_or_another_entity_is_refused() {
    let repo = with_notes();
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Linked", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    refused(&repo, &["MIS-0001"], "MIS-0001");
    refused(&repo, &["DBT-0001", "DRV-0001"], "DRV-0001");
}

#[test]
fn a_link_given_twice_is_refused() {
    let repo = with_notes();
    refused(&repo, &["DBT-0001", "QST-0001", "DBT-0001"], "DBT-0001");
}

#[test]
fn a_value_that_is_no_identifier_is_refused_as_note_write_refuses_it() {
    let repo = with_notes();
    let before = state_of(&repo.path);
    let run = new_with(&repo, "Refused", &["banana"], &[]);
    assert_eq!(run.code, 2, "{}", run.stderr);
    let note = repo.run(&[
        "note", "write", "note", "--title", "T", "--scope", "project", "--link", "banana",
    ]);
    assert_eq!(note.code, 2, "{}", note.stderr);
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn a_note_gathered_by_a_draft_or_an_active_initiative_is_refused_naming_it() {
    let repo = with_notes();
    assert_eq!(new_with(&repo, "First", &["DBT-0001"], &[]).code, 0);
    refused(&repo, &["DBT-0001"], "INI-0001");
    refused(&repo, &["QST-0001", "DBT-0001"], "INI-0001");
    step(&repo.path, &["initiative", "activate", "INI-0001"]);
    refused(&repo, &["DBT-0001"], "INI-0001");
    // Another note is free, and is then gathered too.
    assert_eq!(new_with(&repo, "Second", &["QST-0001"], &[]).code, 0);
    refused(&repo, &["QST-0001"], "INI-0002");
}

#[test]
fn a_note_gathered_only_by_a_done_or_an_abandoned_initiative_is_accepted() {
    let repo = with_notes();
    assert_eq!(new_with(&repo, "First", &["DBT-0001"], &[]).code, 0);
    assert_eq!(new_with(&repo, "Second", &["QST-0001"], &[]).code, 0);
    step(&repo.path, &["initiative", "abandon", "INI-0001"]);
    step(&repo.path, &["initiative", "activate", "INI-0002"]);
    step(&repo.path, &["initiative", "done", "INI-0002"]);
    let run = new_with(&repo, "Third", &["DBT-0001", "QST-0001"], &["--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.json()["id"], "INI-0003");
}

#[test]
fn an_initiative_ref_that_cannot_be_read_refuses_naming_the_ref() {
    let repo = with_notes();
    assert_eq!(new_with(&repo, "First", &["DBT-0001"], &[]).code, 0);
    let reference = "refs/minifactory/initiatives/INI-0002";
    plant(&repo, reference, "not json");
    let before = state_of(&repo.path);
    let run = new_with(&repo, "Second", &["QST-0001"], &[]);
    let line = run.assert_one_line_error();
    assert!(line.contains(reference), "{line}");
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn a_gathered_note_that_is_also_at_the_initiatives_scope_is_printed_once_among_the_gathered() {
    // The CLI never makes this: a note at an initiative's scope is written after the
    // initiative, whose links are written at its creation. The store can, so the rule of
    // `show` is held here.
    use minifactory_model::note::{NoteAuthor, NoteScope};
    use minifactory_model::plain_note::Note;
    use minifactory_model::{Initiative, InitiativeId, NoteId};
    use minifactory_store::Record;

    let repo = repo();
    let store = repo.store();
    let note_id = store.allocate::<NoteId>(HUMAN_ACTOR).unwrap();
    let note = Note::write(
        note_id,
        "Gathered and local",
        "",
        NoteScope::Initiative(InitiativeId::new(1)),
        NoteAuthor {
            role: HUMAN_ACTOR,
            session: None,
        },
        None,
        Vec::new(),
        at(1_000),
    )
    .unwrap();
    store
        .append::<Note>(note_id, None, &Record::Created(note), HUMAN_ACTOR)
        .unwrap();
    let id = store.allocate::<InitiativeId>(HUMAN_ACTOR).unwrap();
    let initiative = Initiative::new(id, "Both", GOAL)
        .unwrap()
        .with_links(vec![minifactory_model::EntityId::Note(note_id)])
        .unwrap();
    store
        .append::<Initiative>(id, None, &Record::Created(initiative), HUMAN_ACTOR)
        .unwrap();
    // Active, so its scope takes notes in the listing too.
    step(&repo.path, &["initiative", "activate", "INI-0001"]);
    let text = repo.run(&["show", "INI-0001"]).stdout;
    assert_eq!(text.matches("NTE-0001").count(), 1, "{text}");
    let json = repo.run(&["show", "INI-0001", "--json"]).json();
    let ids: Vec<&str> = json["links"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|link| link["id"].as_str())
        .collect();
    assert_eq!(
        ids.iter().filter(|id| **id == "NTE-0001").count(),
        1,
        "{json}"
    );
}
