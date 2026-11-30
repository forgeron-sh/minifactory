//! MIS-0006 milestone 3: `list`, `show`, `log` and `board`, as text and as JSON, and
//! nothing written by any of them.

use minifactory_model::{
    DecisionEvent, Drive, DriveId, Layout, Lifetime, MilestoneSnapshot, MissionSnapshot, Scope,
};
use minifactory_store::Record;
use serde_json::Value;

use crate::common::*;

/// DEC-0001 proposed, DEC-0002 accepted; MIS-0001 in draft with MIL-0001 and MIL-0002;
/// MIS-0002 in review after a round of fix, with MIL-0003 and FIX-0001; DRV-0001.
fn seeded() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    decision(&store, "One ref per entity");
    let accepted = decision(&store, "Text on entities");
    decide(
        &store,
        accepted,
        DecisionEvent::Accepted { decision: accepted },
    );
    mission(&store, "CLI", 2);
    let (second, milestones) = mission(&store, "Store", 1);
    to_review(&store, second, &milestones);
    round(&store, second, 1);
    let drive = store.allocate::<DriveId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Drive>(
            drive,
            None,
            &Record::Created(Drive::new(
                drive,
                "references",
                Scope::Shared,
                Lifetime::Permanent,
                Layout::Free,
            )),
            HUMAN_ACTOR,
        )
        .unwrap();
    repo
}

fn ok(repo: &Repo, args: &[&str]) -> Run {
    let run = repo.run(args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    assert!(run.stderr.is_empty(), "{args:?}: {}", run.stderr);
    run
}

/// The JSON of a command, and its text: every string in `fields` of every row of the
/// JSON must appear on one line of the text.
fn same_data(repo: &Repo, args: &[&str], rows: impl Fn(&Value) -> Vec<Value>, fields: &[&str]) {
    let text = ok(repo, args).stdout;
    let mut with_json = args.to_vec();
    with_json.push("--json");
    let value = ok(repo, &with_json).json();
    let rows = rows(&value);
    for row in &rows {
        let wanted: Vec<String> = fields
            .iter()
            .map(|field| match &row[*field] {
                Value::String(text) => text.clone(),
                Value::Null => "-".to_owned(),
                other => other.to_string(),
            })
            .collect();
        assert!(
            text.lines()
                .any(|line| wanted.iter().all(|field| line.contains(field.as_str()))),
            "{args:?}: no line holds {wanted:?} in\n{text}"
        );
    }
}

fn entities(value: &Value) -> Vec<Value> {
    value["entities"].as_array().unwrap().clone()
}

fn column(rows: &[Value], field: &str) -> Vec<String> {
    rows.iter()
        .map(|row| row[field].as_str().unwrap_or("-").to_owned())
        .collect()
}

#[test]
fn list_prints_every_type_as_text_and_as_json() {
    let repo = seeded();
    for (kind, ids, states) in [
        (
            "missions",
            vec!["MIS-0001", "MIS-0002"],
            vec!["draft", "review"],
        ),
        (
            "milestones",
            vec!["MIL-0001", "MIL-0002", "MIL-0003"],
            vec!["planned", "planned", "done"],
        ),
        ("fixes", vec!["FIX-0001"], vec!["done"]),
        (
            "decisions",
            vec!["DEC-0001", "DEC-0002"],
            vec!["proposed", "accepted"],
        ),
        ("drives", vec!["DRV-0001"], vec!["-"]),
    ] {
        let value = ok(&repo, &["list", kind, "--json"]).json();
        assert_eq!(value["type"], kind);
        let rows = entities(&value);
        assert_eq!(column(&rows, "id"), ids, "{kind}");
        assert_eq!(column(&rows, "state"), states, "{kind}");
        assert_eq!(value["strays"], Value::Array(Vec::new()), "{kind}");
        same_data(&repo, &["list", kind], entities, &["id", "title", "state"]);
    }
}

#[test]
fn list_filters_by_state() {
    let repo = seeded();
    let value = ok(
        &repo,
        &["list", "missions", "--where", "state=draft", "--json"],
    )
    .json();
    assert_eq!(column(&entities(&value), "id"), ["MIS-0001"]);
    let text = ok(&repo, &["list", "missions", "--where", "state=draft"]).stdout;
    assert!(
        text.contains("MIS-0001") && !text.contains("MIS-0002"),
        "{text}"
    );
    let value = ok(
        &repo,
        &["list", "milestones", "--where", "state=done", "--json"],
    )
    .json();
    assert_eq!(column(&entities(&value), "id"), ["MIL-0003"]);
    let value = ok(
        &repo,
        &["list", "decisions", "--where", "state=accepted", "--json"],
    )
    .json();
    assert_eq!(column(&entities(&value), "id"), ["DEC-0002"]);
    let value = ok(
        &repo,
        &["list", "fixes", "--where", "state=pending", "--json"],
    )
    .json();
    assert!(entities(&value).is_empty());

    for (args, named) in [
        (
            &["list", "missions", "--where", "state=pending"][..],
            "pending",
        ),
        (&["list", "missions", "--where", "title=CLI"], "title"),
        (&["list", "missions", "--where", "state"], "state"),
        (&["list", "drives", "--where", "state=draft"], "draft"),
        (&["list", "widgets"], "widgets"),
    ] {
        let run = repo.run(args);
        // An unknown type is refused by the parser, any other filter by the command.
        let line = if args == &["list", "widgets"][..] {
            run.assert_usage_error()
        } else {
            run.assert_one_line_error()
        };
        assert!(line.contains(named), "{args:?}: {line}");
    }
}

#[test]
fn list_reports_a_stray_ref_and_still_lists_the_others() {
    let repo = seeded();
    let target = repo.git(&["rev-parse", "refs/minifactory/missions/MIS-0001"]);
    repo.git(&["update-ref", "refs/minifactory/missions/junk", &target]);
    let value = ok(&repo, &["list", "missions", "--json"]).json();
    assert_eq!(column(&entities(&value), "id"), ["MIS-0001", "MIS-0002"]);
    let strays = value["strays"].as_array().unwrap();
    assert_eq!(strays.len(), 1);
    assert_eq!(strays[0]["reference"], "refs/minifactory/missions/junk");
    let text = ok(&repo, &["list", "missions"]).stdout;
    assert!(text.contains("refs/minifactory/missions/junk"), "{text}");
}

#[test]
fn show_prints_the_snapshot_the_body_and_the_links() {
    let repo = seeded();
    let store = repo.store();

    let value = ok(&repo, &["show", "MIS-0002", "--json"]).json();
    assert_eq!(value["id"], "MIS-0002");
    assert_eq!(value["kind"], "mission");
    assert_eq!(value["title"], "Store");
    assert_eq!(value["state"], "review");
    assert_eq!(value["body"], BODY);
    let snapshot = store
        .read::<MissionSnapshot>(minifactory_model::MissionId::new(2))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(value["snapshot"], serde_json::to_value(&snapshot).unwrap());
    let links = value["links"].as_array().unwrap();
    assert_eq!(column(links, "id"), ["MIL-0003", "FIX-0001"]);
    assert_eq!(column(links, "state"), ["done", "done"]);
    let text = ok(&repo, &["show", "MIS-0002"]).stdout;
    for line in BODY.lines().filter(|line| !line.is_empty()) {
        assert!(text.contains(line), "{text}");
    }
    same_data(
        &repo,
        &["show", "MIS-0002"],
        |value| value["links"].as_array().unwrap().clone(),
        &["id", "title", "state"],
    );

    let value = ok(&repo, &["show", "MIL-0001", "--json"]).json();
    assert_eq!(value["kind"], "milestone");
    assert_eq!(value["state"], "planned");
    assert_eq!(value["body"], BODY);
    let snapshot = store
        .read::<MilestoneSnapshot>(minifactory_model::MilestoneId::new(1))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(value["snapshot"], serde_json::to_value(&snapshot).unwrap());
    assert_eq!(
        column(value["links"].as_array().unwrap(), "id"),
        ["MIS-0001"]
    );

    let value = ok(&repo, &["show", "FIX-0001", "--json"]).json();
    assert_eq!(value["kind"], "fix item");
    assert_eq!(value["body"], BODY);
    assert_eq!(
        column(value["links"].as_array().unwrap(), "id"),
        ["MIS-0002"]
    );

    let value = ok(&repo, &["show", "DEC-0001", "--json"]).json();
    assert_eq!(value["state"], "proposed");
    assert_eq!(value["body"], BODY);
    let text = ok(&repo, &["show", "DEC-0001"]).stdout;
    assert!(
        text.contains("One ref per entity") && text.contains("proposed"),
        "{text}"
    );

    let value = ok(&repo, &["show", "DRV-0001", "--json"]).json();
    assert_eq!(value["kind"], "drive");
    assert_eq!(value["title"], "references");
}

fn events(value: &Value) -> Vec<Value> {
    value.as_array().unwrap().clone()
}

#[test]
fn log_prints_the_events_of_one_entity_oldest_first() {
    let repo = seeded();
    let value = ok(&repo, &["log", "MIS-0002", "--json"]).json();
    let rows = events(&value);
    assert_eq!(
        column(&rows, "event"),
        [
            "created",
            "validated",
            "started",
            "review_requested",
            "verdict",
            "review_requested"
        ]
    );
    assert!(rows.iter().all(|row| row["id"] == "MIS-0002"));
    let times: Vec<u64> = rows.iter().map(|row| row["at"].as_u64().unwrap()).collect();
    assert!(times.windows(2).all(|pair| pair[0] <= pair[1]), "{times:?}");
    assert_eq!(rows[0]["record"]["created"]["body"], BODY);
    same_data(
        &repo,
        &["log", "MIS-0002"],
        events,
        &["id", "event", "head"],
    );
    let text = ok(&repo, &["log", "MIS-0002"]).stdout;
    let order: Vec<usize> = ["created", "validated", "started", "verdict"]
        .iter()
        .map(|event| text.find(event).unwrap())
        .collect();
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{text}");
}

#[test]
fn log_without_an_identifier_prints_every_event_oldest_first() {
    let repo = seeded();
    let value = ok(&repo, &["log", "--json"]).json();
    let rows = events(&value);
    let times: Vec<u64> = rows.iter().map(|row| row["at"].as_u64().unwrap()).collect();
    assert!(times.windows(2).all(|pair| pair[0] <= pair[1]), "{times:?}");
    let mut expected = 0;
    for id in [
        "MIS-0001", "MIS-0002", "MIL-0001", "MIL-0002", "MIL-0003", "FIX-0001", "DEC-0001",
        "DEC-0002", "DRV-0001",
    ] {
        let one = events(&ok(&repo, &["log", id, "--json"]).json());
        assert!(!one.is_empty(), "{id}");
        let mine: Vec<&Value> = rows.iter().filter(|row| row["id"] == id).collect();
        assert_eq!(mine.len(), one.len(), "{id}");
        // Within one entity, the order of its own history.
        assert_eq!(
            mine.iter()
                .map(|row| row["head"].clone())
                .collect::<Vec<_>>(),
            one.iter()
                .map(|row| row["head"].clone())
                .collect::<Vec<_>>(),
            "{id}"
        );
        expected += one.len();
    }
    assert_eq!(rows.len(), expected);
    same_data(&repo, &["log"], events, &["id", "event", "head"]);
}

#[test]
fn board_prints_the_mission_its_milestones_and_its_fix_items_by_round() {
    let repo = seeded();
    let value = ok(&repo, &["show", "MIS-0002", "--json"]).json();
    assert_eq!(value["mission"]["id"], "MIS-0002");
    assert_eq!(value["mission"]["state"], "review");
    assert_eq!(value["mission"]["round"], 1);
    let milestones = value["milestones"].as_array().unwrap();
    assert_eq!(column(milestones, "id"), ["MIL-0003"]);
    assert_eq!(column(milestones, "state"), ["done"]);
    let rounds = value["rounds"].as_array().unwrap();
    assert_eq!(rounds.len(), 1);
    assert_eq!(rounds[0]["round"], 1);
    let fixes = rounds[0]["fixes"].as_array().unwrap();
    assert_eq!(column(fixes, "id"), ["FIX-0001"]);
    assert_eq!(column(fixes, "state"), ["done"]);
    same_data(
        &repo,
        &["show", "MIS-0002"],
        |value| {
            let mut rows = vec![value["mission"].clone()];
            rows.extend(value["milestones"].as_array().unwrap().iter().cloned());
            for round in value["rounds"].as_array().unwrap() {
                rows.extend(round["fixes"].as_array().unwrap().iter().cloned());
            }
            rows
        },
        &["id", "title", "state"],
    );

    let value = ok(&repo, &["show", "MIS-0001", "--json"]).json();
    assert_eq!(
        column(value["milestones"].as_array().unwrap(), "id"),
        ["MIL-0001", "MIL-0002"]
    );
    assert!(value["rounds"].as_array().unwrap().is_empty());
}

#[test]
fn an_unknown_or_malformed_identifier_is_refused_on_one_line() {
    let repo = seeded();
    for (args, named) in [
        (&["show", "MIS-12x"][..], "MIS-12x"),
        (&["show", "MIS-0099"], "MIS-0099"),
        (&["show", "XYZ"], "XYZ"),
        (&["show", "MIS-0000"], "MIS-0000"),
        (&["show", ""], "identifier"),
        (&["log", "MIL-0099"], "MIL-0099"),
        (&["log", "nope"], "nope"),
        (&["show", "MIS-0099"], "MIS-0099"),
        (&["show", "junk"], "junk"),
    ] {
        let run = repo.run(args);
        let line = run.assert_one_line_error();
        assert!(line.contains(named), "{args:?}: {line}");
        assert!(line.contains("fix:"), "{args:?} names its fix: {line}");
    }
    // With --json, the failure is also one JSON value on stdout.
    let run = repo.run(&["show", "MIS-0099", "--json"]);
    run.assert_one_line_error();
    assert!(run.json()["error"]["why"].is_string());
}

#[test]
fn no_read_command_writes_anything() {
    let repo = seeded();
    let before = state_of(&repo.path);
    for args in [
        &["list", "missions"][..],
        &["list", "milestones"],
        &["list", "fixes"],
        &["list", "decisions"],
        &["list", "drives"],
        &["list", "missions", "--where", "state=draft"],
        &["show", "MIS-0001"],
        &["show", "MIL-0003"],
        &["show", "FIX-0001"],
        &["show", "DEC-0001"],
        &["show", "DRV-0001"],
        &["show", "MIS-0099"],
        &["log"],
        &["log", "MIS-0002"],
        &["show", "MIS-0002"],
        &["show", "MIS-0099"],
    ] {
        repo.run(args);
        let mut with_json = args.to_vec();
        with_json.push("--json");
        repo.run(&with_json);
    }
    assert_eq!(state_of(&repo.path), before);
}

// MIS-0061 milestone 3: `show` of a mission prints what `board` printed.

#[test]
fn show_of_a_mission_prints_its_board_first() {
    let repo = seeded();
    let value = ok(&repo, &["show", "MIS-0002", "--json"]).json();
    for key in ["mission", "milestones", "rounds", "sessions", "questions"] {
        assert!(value.get(key).is_some(), "{key} missing in {value}");
    }
    assert_eq!(value["mission"]["id"], "MIS-0002", "{value}");
    assert_eq!(value["mission"]["state"], "review", "{value}");
    let text = ok(&repo, &["show", "MIS-0002"]).stdout;
    let first = text.lines().next().unwrap();
    assert!(first.starts_with("MIS-0002  review  round "), "{first}");
    assert!(text.contains("sessions: none"), "{text}");
    assert!(text.contains("questions: none"), "{text}");
}
