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

/// A `list --json` that succeeded. The notes beside the entities (a mission that has no
/// drive, a stray ref) are on stderr, so stderr is not required to be empty.
fn listed(repo: &Repo, args: &[&str]) -> Run {
    let run = repo.run(args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    run
}

/// The JSON of a command, and its text: every string in `fields` of every row of the
/// JSON must appear on one line of the text.
fn same_data(repo: &Repo, args: &[&str], rows: impl Fn(&Value) -> Vec<Value>, fields: &[&str]) {
    let text = ok(repo, args).stdout;
    let mut with_json = args.to_vec();
    with_json.push("--json");
    let run = listed(repo, &with_json);
    // A list prints one object per line; everything else prints one value.
    let value = if args.first() == Some(&"list") {
        Value::Array(run.json_lines())
    } else {
        run.json()
    };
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
    value.as_array().unwrap().clone()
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
        let rows = listed(&repo, &["list", kind, "--json"]).json_lines();
        assert_eq!(column(&rows, "id"), ids, "{kind}");
        assert_eq!(column(&rows, "state"), states, "{kind}");
        same_data(&repo, &["list", kind], entities, &["id", "title", "state"]);
    }
}

#[test]
fn list_filters_by_state() {
    let repo = seeded();
    let rows = listed(&repo, &["list", "missions", "--state", "draft", "--json"]).json_lines();
    assert_eq!(column(&rows, "id"), ["MIS-0001"]);
    let text = ok(&repo, &["list", "missions", "--state", "draft"]).stdout;
    assert!(
        text.contains("MIS-0001") && !text.contains("MIS-0002"),
        "{text}"
    );
    let rows = ok(&repo, &["list", "milestones", "--state", "done", "--json"]).json_lines();
    assert_eq!(column(&rows, "id"), ["MIL-0003"]);
    let rows = ok(
        &repo,
        &["list", "decisions", "--state", "accepted", "--json"],
    )
    .json_lines();
    assert_eq!(column(&rows, "id"), ["DEC-0002"]);
    let run = ok(&repo, &["list", "fixes", "--state", "pending", "--json"]);
    assert!(run.json_lines().is_empty());
    assert_eq!(run.stdout, "");

    for (args, named) in [
        (&["list", "missions", "--state", "pending"][..], "pending"),
        (&["list", "drives", "--state", "draft"], "draft"),
    ] {
        let run = repo.run(args);
        let line = run.assert_one_line_error();
        assert!(line.contains(named), "{args:?}: {line}");
    }
    // An unknown type, a filter that is gone and a missing value are the parser's.
    for args in [
        &["list", "widgets"][..],
        &["list", "missions", "--where", "state=draft"],
        &["list", "missions", "--state"],
    ] {
        repo.run(args).assert_usage_error();
    }
}

#[test]
fn list_filters_by_mission_the_types_that_link_to_one() {
    let repo = seeded();
    let rows = ok(
        &repo,
        &["list", "milestones", "--mission", "MIS-0002", "--json"],
    )
    .json_lines();
    assert_eq!(column(&rows, "id"), ["MIL-0003"]);
    let rows = ok(
        &repo,
        &["list", "milestones", "--mission", "MIS-0001", "--json"],
    )
    .json_lines();
    assert_eq!(column(&rows, "id"), ["MIL-0001", "MIL-0002"]);
    let rows = ok(&repo, &["list", "fixes", "--mission", "MIS-0002", "--json"]).json_lines();
    assert_eq!(column(&rows, "id"), ["FIX-0001"]);
    let rows = ok(&repo, &["list", "fixes", "--mission", "MIS-0001", "--json"]).json_lines();
    assert!(rows.is_empty());
    // With a state too: both must hold.
    let rows = ok(
        &repo,
        &[
            "list",
            "milestones",
            "--mission",
            "MIS-0001",
            "--state",
            "done",
            "--json",
        ],
    )
    .json_lines();
    assert!(rows.is_empty());
    let text = ok(&repo, &["list", "milestones", "--mission", "MIS-0002"]).stdout;
    assert!(
        text.contains("MIL-0003") && !text.contains("MIL-0001"),
        "{text}"
    );
    // A type with no link to a mission is refused, with the fix.
    for kind in ["missions", "decisions", "drives"] {
        let run = repo.run(&["list", kind, "--mission", "MIS-0001"]);
        let line = run.assert_one_line_error();
        assert!(line.contains(kind), "{line}");
        assert!(line.contains("fix: "), "{line}");
    }
    // A mission that is not an identifier.
    let run = repo.run(&["list", "milestones", "--mission", "MIS-1"]);
    run.assert_one_line_error();
}

#[test]
fn list_with_json_prints_one_object_per_line() {
    let repo = seeded();
    let run = listed(&repo, &["list", "missions", "--json"]);
    assert_eq!(run.stdout.lines().count(), 2, "{}", run.stdout);
    for line in run.stdout.lines() {
        let value: Value = serde_json::from_str(line).unwrap();
        assert!(value.is_object(), "{line}");
        assert!(value["id"].as_str().unwrap().starts_with("MIS-"), "{line}");
    }
    // One entity: one line. None: nothing on stdout.
    let one = ok(&repo, &["list", "fixes", "--json"]);
    assert_eq!(one.stdout.lines().count(), 1, "{}", one.stdout);
    let none = ok(&repo, &["list", "fixes", "--state", "pending", "--json"]);
    assert_eq!(none.stdout, "");
}

#[test]
fn list_reports_a_stray_ref_and_still_lists_the_others() {
    let repo = seeded();
    let target = repo.git(&["rev-parse", "refs/minifactory/missions/MIS-0001"]);
    repo.git(&["update-ref", "refs/minifactory/missions/junk", &target]);
    // With --json the strays are not entities: they are said on stderr, one line each.
    let run = repo.run(&["list", "missions", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(column(&run.json_lines(), "id"), ["MIS-0001", "MIS-0002"]);
    let strays: Vec<&str> = run
        .stderr
        .lines()
        .filter(|line| line.contains("stray "))
        .collect();
    assert_eq!(strays.len(), 1, "{}", run.stderr);
    assert!(
        strays[0].contains("stray refs/minifactory/missions/junk"),
        "{}",
        run.stderr
    );
    let text = repo.run(&["list", "missions"]).stdout;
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
            let mut rows = Vec::new();
            rows.extend(value["milestones"].as_array().unwrap().iter().cloned());
            for round in value["rounds"].as_array().unwrap() {
                rows.extend(round["fixes"].as_array().unwrap().iter().cloned());
            }
            rows
        },
        &["id", "title", "state"],
    );
    let plain = ok(&repo, &["show", "MIS-0002"]).stdout;
    assert!(
        plain.lines().any(|line| line == "mission MIS-0002 review"),
        "{plain}"
    );
    assert!(plain.lines().any(|line| line == "title Store"), "{plain}");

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
        &["list", "missions", "--state", "draft"],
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
    assert_eq!(first, "mission MIS-0002 review");
    assert!(
        text.lines().any(|line| line.starts_with("round ")),
        "{text}"
    );
    assert!(
        !text.lines().any(|line| line.starts_with("session ")),
        "{text}"
    );
    assert!(
        !text.lines().any(|line| line.starts_with("question ")),
        "{text}"
    );
    assert_eq!(text.lines().last(), Some("next minifactory log MIS-0002"));
}

/// MIS-0074 milestone 1: a debt identifier parses, but the store keeps no debt yet.
#[test]
fn show_of_a_debt_says_debts_are_not_kept_in_the_store_yet() {
    let repo = seeded();
    for args in [&["show", "DBT-0001"][..], &["show", "DBT-0001", "--json"]] {
        let run = repo.run(args);
        assert_eq!(run.code, 1, "{args:?}");
        let line = run.assert_one_line_error();
        assert!(line.contains("DBT-0001"), "{args:?}: {line}");
        assert!(
            line.contains("debts are not kept in the store yet"),
            "{args:?}: {line}"
        );
    }
}

#[test]
fn log_of_a_debt_says_debts_are_not_kept_in_the_store_yet() {
    let repo = seeded();
    let run = repo.run(&["log", "DBT-0001"]);
    assert_eq!(run.code, 1);
    assert_eq!(run.stdout, "");
    let line = run.assert_one_line_error();
    assert!(line.contains("DBT-0001"), "{line}");
    assert!(
        line.contains("debts are not kept in the store yet"),
        "{line}"
    );
}

#[test]
fn logs_of_a_debt_says_only_a_session_or_a_mission_has_a_log() {
    let repo = seeded();
    let run = repo.run(&["logs", "DBT-0001"]);
    assert_eq!(run.code, 1);
    assert_eq!(run.stdout, "");
    let line = run.assert_one_line_error();
    assert!(line.contains("DBT-0001"), "{line}");
    assert!(
        line.contains("only a session or a mission has a log"),
        "{line}"
    );
}

#[test]
fn a_debt_ref_does_not_change_what_list_log_and_search_print_for_the_other_kinds() {
    let repo = seeded();
    let before_log = ok(&repo, &["log"]).stdout;
    let before_list = ok(&repo, &["list", "missions"]).stdout;
    let before_search = ok(&repo, &["search", "CLI"]).stdout;
    // A debt ref made by hand: nothing in this version writes one.
    let commit = repo.git(&["rev-parse", "refs/minifactory/missions/MIS-0001"]);
    repo.git(&["update-ref", "refs/minifactory/debts/DBT-0001", &commit]);
    assert_eq!(ok(&repo, &["log"]).stdout, before_log);
    assert_eq!(ok(&repo, &["list", "missions"]).stdout, before_list);
    assert_eq!(ok(&repo, &["search", "CLI"]).stdout, before_search);
}

/// MIS-0075 milestone 1: a defect and a risk identifier parse, but the store keeps none
/// yet. One case per command and kind.
const NOT_KEPT: [(&str, &str); 2] = [
    ("DEF-0001", "defects are not kept in the store yet"),
    ("RSK-0001", "risks are not kept in the store yet"),
];

#[test]
fn show_of_a_defect_or_a_risk_says_the_kind_is_not_kept_in_the_store_yet() {
    let repo = seeded();
    for (id, message) in NOT_KEPT {
        for args in [&["show", id][..], &["show", id, "--json"]] {
            let run = repo.run(args);
            assert_eq!(run.code, 1, "{args:?}");
            let line = run.assert_one_line_error();
            assert!(line.contains(id), "{args:?}: {line}");
            assert!(line.contains(message), "{args:?}: {line}");
        }
    }
}

#[test]
fn log_of_a_defect_or_a_risk_says_the_kind_is_not_kept_in_the_store_yet() {
    let repo = seeded();
    for (id, message) in NOT_KEPT {
        let run = repo.run(&["log", id]);
        assert_eq!(run.code, 1, "{id}");
        assert_eq!(run.stdout, "", "{id}");
        let line = run.assert_one_line_error();
        assert!(line.contains(id), "{line}");
        assert!(line.contains(message), "{line}");
    }
}

#[test]
fn logs_of_a_defect_or_a_risk_says_only_a_session_or_a_mission_has_a_log() {
    let repo = seeded();
    for (id, _) in NOT_KEPT {
        let run = repo.run(&["logs", id]);
        assert_eq!(run.code, 1, "{id}");
        assert_eq!(run.stdout, "", "{id}");
        let line = run.assert_one_line_error();
        assert!(line.contains(id), "{line}");
        assert!(
            line.contains("only a session or a mission has a log"),
            "{line}"
        );
    }
}

/// MIS-0076 milestone 1: a note, a trap and an alert identifier parse, but the store keeps
/// none yet. One case per command and kind.
const NOTES_NOT_KEPT: [(&str, &str); 3] = [
    ("NTE-0001", "notes are not kept in the store yet"),
    ("TRP-0001", "traps are not kept in the store yet"),
    ("ALR-0001", "alerts are not kept in the store yet"),
];

#[test]
fn show_of_a_note_a_trap_or_an_alert_says_the_kind_is_not_kept_in_the_store_yet() {
    let repo = seeded();
    for (id, message) in NOTES_NOT_KEPT {
        for args in [&["show", id][..], &["show", id, "--json"]] {
            let run = repo.run(args);
            assert_eq!(run.code, 1, "{args:?}");
            let line = run.assert_one_line_error();
            assert!(line.contains(id), "{args:?}: {line}");
            assert!(line.contains(message), "{args:?}: {line}");
        }
    }
}

#[test]
fn log_of_a_note_a_trap_or_an_alert_says_the_kind_is_not_kept_in_the_store_yet() {
    let repo = seeded();
    for (id, message) in NOTES_NOT_KEPT {
        let run = repo.run(&["log", id]);
        assert_eq!(run.code, 1, "{id}");
        assert_eq!(run.stdout, "", "{id}");
        let line = run.assert_one_line_error();
        assert!(line.contains(id), "{line}");
        assert!(line.contains(message), "{line}");
    }
}

#[test]
fn logs_of_a_note_a_trap_or_an_alert_says_only_a_session_or_a_mission_has_a_log() {
    let repo = seeded();
    for (id, _) in NOTES_NOT_KEPT {
        let run = repo.run(&["logs", id]);
        assert_eq!(run.code, 1, "{id}");
        assert_eq!(run.stdout, "", "{id}");
        let line = run.assert_one_line_error();
        assert!(line.contains(id), "{line}");
        assert!(
            line.contains("only a session or a mission has a log"),
            "{line}"
        );
    }
}

#[test]
fn show_of_a_debt_a_defect_or_a_risk_keeps_its_message() {
    let repo = seeded();
    for (id, message) in [
        ("DBT-0001", "debts are not kept in the store yet"),
        ("DEF-0001", "defects are not kept in the store yet"),
        ("RSK-0001", "risks are not kept in the store yet"),
    ] {
        let run = repo.run(&["show", id]);
        assert_eq!(run.code, 1, "{id}");
        let line = run.assert_one_line_error();
        assert!(line.contains(id) && line.contains(message), "{line}");
    }
}
