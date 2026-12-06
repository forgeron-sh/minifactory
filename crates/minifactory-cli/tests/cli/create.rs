//! MIS-0007 milestone 1: decisions and missions created and validated from the
//! command line, through the compiled binary.

use std::num::NonZeroU32;

use minifactory_model::{
    Milestone, MilestoneId, MilestoneSnapshot, Mission, MissionId, MissionSnapshot,
};
use minifactory_store::Record;

use crate::common::*;

fn propose(repo: &Repo, title: &str) -> String {
    let run = step(
        &repo.path,
        &[
            "decision", "propose", "--title", title, "--body", BODY, "--json",
        ],
    );
    run.json()["id"].as_str().unwrap().to_owned()
}

#[test]
fn decision_propose_allocates_an_identifier_and_creates_it_proposed() {
    let repo = Repo::new();
    let run = step(
        &repo.path,
        &["decision", "propose", "--title", "First", "--body", BODY],
    );
    assert!(run.stdout.contains("DEC-0001"), "{}", run.stdout);
    let value = step(
        &repo.path,
        &[
            "decision", "propose", "--title", "Second", "--body", "Why.", "--json",
        ],
    )
    .json();
    assert_eq!(value["id"], "DEC-0002");
    assert_eq!(value["state"], "proposed");

    let shown = repo.run(&["show", "DEC-0001", "--json"]).json();
    assert_eq!(shown["state"], "proposed");
    assert_eq!(shown["title"], "First");
    assert_eq!(shown["body"], BODY);
    let inbox = repo.run(&["--json"]).json();
    assert_eq!(inbox["items"].as_array().unwrap().len(), 2, "{inbox}");
}

#[test]
fn decisions_are_accepted_rejected_and_superseded_by_an_accepted_one() {
    let repo = Repo::new();
    let first = propose(&repo, "First");
    let second = propose(&repo, "Second");
    let third = propose(&repo, "Third");
    step(&repo.path, &["decision", "accept", &first]);
    step(&repo.path, &["decision", "reject", &second]);

    // The decision that supersedes must be accepted: refused, naming its status.
    let before = refs(&repo.path);
    let refused = repo.run(&["decision", "supersede", &first, "--by", &third]);
    let line = refused.assert_one_line_error();
    assert!(
        line.contains("DEC-0003") && line.contains("proposed"),
        "{line}"
    );
    assert_eq!(refs(&repo.path), before, "a refusal writes nothing");
    let refused = repo.run(&["decision", "supersede", &first, "--by", &first]);
    let line = refused.assert_one_line_error();
    assert!(line.contains("itself"), "{line}");
    assert_eq!(refs(&repo.path), before);

    step(&repo.path, &["decision", "accept", &third]);
    let run = step(
        &repo.path,
        &["decision", "supersede", &first, "--by", &third, "--json"],
    );
    assert_eq!(run.json()["state"], "superseded");
    assert_eq!(run.json()["by"], "DEC-0003");
    for (id, state) in [
        (&first, "superseded"),
        (&second, "rejected"),
        (&third, "accepted"),
    ] {
        assert_eq!(repo.run(&["show", id, "--json"]).json()["state"], state);
    }
    let log = repo.run(&["log", &first, "--json"]).json();
    let last = log.as_array().unwrap().last().unwrap();
    assert_eq!(last["record"]["event"]["superseded"]["by"], "DEC-0003");
}

#[test]
fn a_decision_step_the_model_refuses_writes_nothing_and_names_the_status() {
    let repo = Repo::new();
    let id = propose(&repo, "Once");
    step(&repo.path, &["decision", "accept", &id]);
    let before = refs(&repo.path);
    for args in [
        ["decision", "accept", id.as_str()],
        ["decision", "reject", id.as_str()],
    ] {
        let refused = repo.run(&args);
        let line = refused.assert_one_line_error();
        assert!(line.contains(&id) && line.contains("accepted"), "{line}");
        assert_eq!(refs(&repo.path), before);
    }
    for (args, code) in [
        (vec!["decision", "accept", "DEC-0009"], 1),
        (vec!["decision", "accept", "MIS-0001"], 2),
        (vec!["decision", "accept", "DEC-1"], 2),
        (
            vec!["decision", "supersede", id.as_str(), "--by", "DEC-0009"],
            1,
        ),
    ] {
        repo.run(&args).assert_one_line_with_code(code);
        assert_eq!(refs(&repo.path), before, "{args:?}");
    }
}

#[test]
fn mission_new_creates_the_milestones_then_the_mission_as_a_draft() {
    let repo = Repo::new();
    let decided = propose(&repo, "Decided");
    let plan = plan_file(
        &repo.outside(),
        "plan",
        &plan_text("Two milestones", &[&decided]),
    );
    let run = step(&repo.path, &["mission", "new", "--from", &plan, "--json"]);
    let value = run.json();
    assert_eq!(value["id"], "MIS-0001");
    assert_eq!(value["state"], "draft");
    assert_eq!(
        value["milestones"],
        serde_json::json!(["MIL-0001", "MIL-0002"])
    );

    let board = repo.run(&["show", "MIS-0001", "--json"]).json();
    assert_eq!(board["mission"]["state"], "draft");
    assert_eq!(board["mission"]["title"], "Two milestones");
    let milestones = board["milestones"].as_array().unwrap();
    assert_eq!(milestones.len(), 2);
    for (milestone, (id, title, position)) in milestones
        .iter()
        .zip([("MIL-0001", "First", 1), ("MIL-0002", "Second", 2)])
    {
        assert_eq!(milestone["id"], id);
        assert_eq!(milestone["title"], title);
        assert_eq!(milestone["position"], position);
        assert_eq!(milestone["state"], "planned");
    }
    let shown = repo.run(&["show", "MIL-0002", "--json"]).json();
    assert_eq!(shown["body"], "The second milestone.");
    let shown = repo.run(&["show", "MIS-0001", "--json"]).json();
    assert!(
        shown["body"]
            .as_str()
            .unwrap()
            .contains("through the binary"),
        "{shown}"
    );
    assert_eq!(
        shown["snapshot"]["mission"]["decided"],
        serde_json::json!([decided])
    );

    // A second plan gets the next identifiers.
    let plan = plan_file(&repo.outside(), "again", &plan_text("Again", &[]));
    let value = step(&repo.path, &["mission", "new", "--from", &plan, "--json"]).json();
    assert_eq!(value["id"], "MIS-0002");
    assert_eq!(
        value["milestones"],
        serde_json::json!(["MIL-0003", "MIL-0004"])
    );
}

#[test]
fn mission_new_refuses_a_plan_with_a_gap_or_a_duplicate_naming_the_issue() {
    let repo = Repo::new();
    let outside = repo.outside();
    let good = plan_text("Bad plan", &[]);
    let gap = good.replace("position = 2", "position = 3");
    let duplicate = good.replace("position = 2", "position = 1");
    let before = refs(&repo.path);
    for (name, text, expected) in [
        ("gap", gap.as_str(), "position 2"),
        ("duplicate", duplicate.as_str(), "position 1"),
    ] {
        let plan = plan_file(&outside, name, text);
        let refused = repo.run(&["mission", "new", "--from", &plan]);
        let line = refused.assert_one_line_error();
        assert!(line.contains(expected), "{name}: {line}");
        assert_eq!(
            refs(&repo.path),
            before,
            "{name}: nothing written, not even a counter"
        );
    }
    let swapped = good
        .replace("position = 1", "position = X")
        .replace("position = 2", "position = 1")
        .replace("position = X", "position = 2");
    let unknown = plan_text("Unknown decision", &["DEC-0007"]);
    let malformed = plan_text("Malformed decision", &["DEC-7"]);
    let empty = "title = \"Empty\"\nbody = \"\"\ndecided = []\ndifficulty = \"medium\"\nmodel = \"sonnet\"\nmilestones = []\n";
    let untitled = good.replace("title = \"First\"", "title = \"  \"");
    let extra = format!("{good}\nreviewer = \"me\"\n");
    for (name, text, expected) in [
        ("swapped", swapped.as_str(), "order"),
        ("unknown", unknown.as_str(), "DEC-0007"),
        ("malformed", malformed.as_str(), "DEC-7"),
        ("empty", empty, "milestone"),
        ("untitled", untitled.as_str(), "title"),
        ("extra", extra.as_str(), "reviewer"),
        ("not toml", "title = ", "plan"),
    ] {
        let plan = plan_file(&outside, name, text);
        let refused = repo.run(&["mission", "new", "--from", &plan]);
        let line = refused.assert_one_line_error();
        assert!(line.contains(expected), "{name}: {line}");
        assert_eq!(refs(&repo.path), before, "{name}");
    }
    let missing = outside.join("missing.toml");
    repo.run(&["mission", "new", "--from", missing.to_str().unwrap()])
        .assert_one_line_error();
    assert_eq!(refs(&repo.path), before);
}

#[test]
fn there_is_no_command_that_adds_a_milestone_to_a_mission() {
    let repo = Repo::new();
    for args in [
        vec!["milestone", "add", "MIS-0001"],
        vec!["mission", "add-milestone", "MIS-0001"],
        vec!["mission", "edit", "MIS-0001"],
    ] {
        let run = repo.run(&args);
        let line = run.assert_usage_error();
        assert!(line.contains("invalid command line"), "{args:?}: {line}");
    }
    let help = repo.run(&["milestone", "--help"]);
    assert_eq!(help.code, 0);
    assert!(!help.stdout.contains("add"), "{}", help.stdout);
}

/// What a `mission new` that stopped after its first milestone leaves: MIS-0001 and two
/// milestone numbers allocated, MIL-0001 created for MIS-0001, nothing else.
fn half_created(repo: &Repo) {
    let store = repo.store();
    let mission = store.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
    let first = store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap();
    store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap();
    store
        .append::<MilestoneSnapshot>(
            first,
            None,
            &Record::Created(
                Milestone::new(first, mission, NonZeroU32::new(1).unwrap(), "First")
                    .with_body("The first milestone."),
            ),
            HUMAN_ACTOR,
        )
        .unwrap();
}

#[test]
fn a_creation_that_stopped_half_way_is_listed_and_a_retry_finishes_it() {
    let repo = Repo::new();
    half_created(&repo);
    let listed = repo.run(&["list", "milestones"]);
    assert_eq!(listed.code, 0, "{}", listed.stderr);
    assert!(
        listed.stdout.lines().any(|line| line.contains("MIL-0001")
            && line.contains("MIS-0001")
            && line.contains("does not exist")),
        "{}",
        listed.stdout
    );
    // With --json the orphans are not entities: they are said on stderr.
    let run = repo.run(&["list", "milestones", "--json"]);
    assert!(
        run.stderr
            .contains("orphan MIL-0001: its mission MIS-0001 does not exist yet"),
        "{}",
        run.stderr
    );

    let plan = plan_file(&repo.outside(), "plan", &plan_text("Retried", &[]));
    let value = step(&repo.path, &["mission", "new", "--from", &plan, "--json"]).json();
    assert_eq!(value["id"], "MIS-0001", "the allocated mission is reused");
    assert_eq!(
        value["milestones"],
        serde_json::json!(["MIL-0001", "MIL-0003"]),
        "MIL-0001 is reused, not created twice"
    );
    let listed = repo.run(&["list", "milestones", "--json"]);
    let rows = listed.json_lines();
    let ids: Vec<&str> = rows.iter().map(|row| row["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["MIL-0001", "MIL-0003"]);
    assert_eq!(listed.stderr, "");
    let board = repo.run(&["show", "MIS-0001", "--json"]).json();
    assert_eq!(board["mission"]["state"], "draft");
    assert_eq!(board["milestones"][1]["title"], "Second");

    // A plan that does not match the orphans makes a new mission and leaves them alone.
    half_created(&repo);
    let other = plan_text("Other", &[]).replace("\"First\"", "\"Another first\"");
    let plan = plan_file(&repo.outside(), "other", &other);
    let value = step(&repo.path, &["mission", "new", "--from", &plan, "--json"]).json();
    assert_eq!(value["id"], "MIS-0003");
    let listed = repo.run(&["list", "milestones", "--json"]);
    assert!(
        listed.stderr.contains("orphan MIL-0004"),
        "{}",
        listed.stderr
    );
}

fn new_mission(repo: &Repo, decided: &[&str]) -> String {
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Validated", decided));
    step(&repo.path, &["mission", "new", "--from", &plan, "--json"]).json()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn mission_ready_validates_a_draft_whose_decisions_are_accepted() {
    let repo = Repo::new();
    let decided = propose(&repo, "Decided");
    step(&repo.path, &["decision", "accept", &decided]);
    let id = new_mission(&repo, &[&decided]);
    let value = step(&repo.path, &["mission", "ready", &id, "--json"]).json();
    assert_eq!(value["id"], id);
    assert_eq!(value["state"], "ready");
    assert_eq!(repo.run(&["show", &id, "--json"]).json()["state"], "ready");
    let inbox = repo.run(&["--json"]).json();
    assert_eq!(inbox["items"], serde_json::json!([]), "{inbox}");

    // A second validation is refused by the model, naming the state.
    let before = refs(&repo.path);
    let line = repo
        .run(&["mission", "ready", &id])
        .assert_one_line_error()
        .to_owned();
    assert!(line.contains("ready") && line.contains(&id), "{line}");
    assert_eq!(refs(&repo.path), before);
}

#[test]
fn mission_ready_refuses_a_decision_that_is_not_accepted_naming_it() {
    let repo = Repo::new();
    let proposed = propose(&repo, "Proposed");
    let rejected = propose(&repo, "Rejected");
    let accepted = propose(&repo, "Accepted");
    step(&repo.path, &["decision", "reject", &rejected]);
    step(&repo.path, &["decision", "accept", &accepted]);
    let id = new_mission(&repo, &[&accepted, &proposed, &rejected]);
    let before = refs(&repo.path);
    let refused = repo.run(&["mission", "ready", &id]);
    let line = refused.assert_one_line_error();
    assert!(
        line.contains(&proposed) && line.contains("proposed"),
        "{line}"
    );
    assert!(
        line.contains(&rejected) && line.contains("rejected"),
        "{line}"
    );
    assert!(!line.contains(&accepted), "{line}");
    assert_eq!(refs(&repo.path), before);
    assert_eq!(repo.run(&["show", &id, "--json"]).json()["state"], "draft");
}

#[test]
fn mission_ready_refuses_a_plan_with_issues_naming_them() {
    let repo = Repo::new();
    // Written through the store, since `mission new` refuses such a plan: the mission
    // lists three milestones, the second was never created and the third claims
    // position 3.
    let store = repo.store();
    let mission = store.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
    let ids: Vec<MilestoneId> = (0..3)
        .map(|_| store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap())
        .collect();
    let mut definition = Mission::new(mission, "Broken plan").with_body(BODY);
    definition.milestones.clone_from(&ids);
    store
        .append::<MissionSnapshot>(mission, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    for (id, position) in [(ids[0], 1), (ids[2], 3)] {
        store
            .append::<MilestoneSnapshot>(
                id,
                None,
                &Record::Created(Milestone::new(
                    id,
                    mission,
                    NonZeroU32::new(position).unwrap(),
                    "milestone",
                )),
                HUMAN_ACTOR,
            )
            .unwrap();
    }
    let before = refs(&repo.path);
    let refused = repo.run(&["mission", "ready", "MIS-0001"]);
    let line = refused.assert_one_line_error();
    assert!(line.contains("position 2"), "{line}");
    assert_eq!(refs(&repo.path), before);
}

/// MIS-0019 milestone 1: a plan's `touches` are kept by the mission and printed by `show`,
/// as a `touches:` line and a JSON field; a plan without them gives a mission with none.
#[test]
fn a_plan_with_touches_shows_them_and_one_without_shows_none() {
    let repo = Repo::new();
    let text = plan_text("Touching", &[]).replacen(
        "decided = []",
        "decided = []\ntouches = [\"crates/a/src/lib.rs\", \"docs/**\"]",
        1,
    );
    let plan = plan_file(&repo.outside(), "touching", &text);
    step(&repo.path, &["mission", "new", "--from", &plan]);
    let plan = plan_file(&repo.outside(), "plain", &plan_text("Plain", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);

    let shown = repo.run(&["show", "MIS-0001", "--json"]).json();
    let touches = serde_json::json!(["crates/a/src/lib.rs", "docs/**"]);
    assert_eq!(shown["touches"], touches, "{shown}");
    assert_eq!(shown["snapshot"]["mission"]["touches"], touches, "{shown}");
    let run = repo.run(&["show", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(
        lines.contains(&"touches crates/a/src/lib.rs") && lines.contains(&"touches docs/**"),
        "{}",
        run.stdout
    );

    let shown = repo.run(&["show", "MIS-0002", "--json"]).json();
    assert_eq!(shown["touches"], serde_json::json!([]), "{shown}");
    // The snapshot of a mission without touches does not write the field.
    assert!(
        shown["snapshot"]["mission"].get("touches").is_none(),
        "{shown}"
    );
    let run = repo.run(&["show", "MIS-0002"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(lines.contains(&"touches none"), "{}", run.stdout);
}

/// MIS-0042: the plan holds the difficulty and the model, and `show` prints them.
#[test]
fn a_mission_created_with_the_two_fields_shows_them() {
    let repo = Repo::new();
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Fields", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    let shown = repo.run(&["show", "MIS-0001"]);
    for line in ["difficulty medium", "model sonnet"] {
        assert!(
            shown.stdout.lines().any(|l| l == line),
            "{line}: {}",
            shown.stdout
        );
    }
    let json = repo.run(&["show", "MIS-0001", "--json"]).json();
    assert_eq!(json["difficulty"], "medium");
    assert_eq!(json["model"], "sonnet");
}

#[test]
fn mission_new_refuses_a_plan_without_the_two_fields_with_a_bad_one_or_with_a_lane() {
    let repo = Repo::new();
    let outside = repo.outside();
    let good = plan_text("Fields", &[]);
    let before = refs(&repo.path);
    let without = |key: &str| {
        good.lines()
            .filter(|line| !line.starts_with(&format!("{key} =")))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let no_difficulty = without("difficulty");
    let no_model = without("model");
    // The plan key went with DEC-0085: a plan that still gives a lane is told so.
    let lane = format!("lane = \"full\"\n{good}");
    let bad_difficulty = good.replace("difficulty = \"medium\"", "difficulty = \"hard\"");
    let bad_model = good.replace("model = \"sonnet\"", "model = \"-x\"");
    for (name, text, key) in [
        ("no difficulty", no_difficulty.as_str(), "difficulty"),
        ("no model", no_model.as_str(), "model"),
        ("a lane", lane.as_str(), "lane"),
        ("bad difficulty", bad_difficulty.as_str(), "difficulty"),
        ("bad model", bad_model.as_str(), "model"),
    ] {
        let plan = plan_file(&outside, name, text);
        let refused = repo.run(&["mission", "new", "--from", &plan]);
        let line = refused.assert_one_line_error();
        assert!(line.contains(key), "{name}: {line}");
        assert_eq!(refs(&repo.path), before, "{name}: nothing written");
        let listed = repo.run(&["list", "missions"]);
        assert!(!listed.stdout.contains("MIS-"), "{name}: {}", listed.stdout);
    }
    // The same plan with both fields is accepted, so each refusal above was
    // about its own key and not about the plan as a whole.
    let plan = plan_file(&outside, "good", &good);
    step(&repo.path, &["mission", "new", "--from", &plan]);
}

/// MIS-0276 milestone 1: a plan's `context` paths are kept by the mission, and a path
/// that leaves the repository refuses the plan before anything is written.
#[test]
fn a_plan_keeps_its_context_paths_and_refuses_one_outside_the_repository() {
    let repo = Repo::new();
    let text = plan_text("Context", &[]).replacen(
        "decided = []",
        "decided = []\ncontext = [\"CLAUDE.md\", \"docs/a.md\"]",
        1,
    );
    let plan = plan_file(&repo.outside(), "context", &text);
    step(&repo.path, &["mission", "new", "--from", &plan]);
    let shown = repo.run(&["show", "MIS-0001", "--json"]).json();
    assert_eq!(
        shown["snapshot"]["mission"]["context"],
        serde_json::json!(["CLAUDE.md", "docs/a.md"]),
        "{shown}"
    );

    let text = plan_text("Leaky", &[]).replacen(
        "decided = []",
        "decided = []\ncontext = [\"../secret\"]",
        1,
    );
    let plan = plan_file(&repo.outside(), "leaky", &text);
    let refused = repo.run(&["mission", "new", "--from", &plan]);
    let line = refused.assert_one_line_error();
    assert!(line.contains("../secret"), "{line}");
}
