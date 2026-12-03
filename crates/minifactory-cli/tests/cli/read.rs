//! MIS-0006 milestone 3: `list`, `show`, `log` and `board`, as text and as JSON, and
//! nothing written by any of them.

use minifactory_model::{
    DecisionEvent, Drive, DriveId, Layout, MilestoneSnapshot, MissionSnapshot, Scope,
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
                Scope::Project,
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
    run.assert_one_line_with_code(2);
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
    // A malformed identifier is a usage error (DEC-0053); a well-formed one that names
    // nothing is a failure.
    for (args, named, code) in [
        (&["show", "MIS-12x"][..], "MIS-12x", 2),
        (&["show", "MIS-0099"], "MIS-0099", 1),
        (&["show", "XYZ"], "XYZ", 2),
        (&["show", "MIS-0000"], "MIS-0000", 2),
        (&["show", ""], "identifier", 2),
        (&["log", "MIL-0099"], "MIL-0099", 1),
        (&["log", "nope"], "nope", 2),
        (&["show", "MIS-0099"], "MIS-0099", 1),
        (&["show", "junk"], "junk", 2),
    ] {
        let run = repo.run(args);
        let line = run.assert_one_line_with_code(code);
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

/// MIS-0078 milestone 3: the six note types are kept in the store, so a note that is not
/// there is missing like any entity, and `show` and `log` read the ones that are (their
/// tests are in `notes.rs`).
const NOTE_IDS: [&str; 6] = [
    "DBT-0001", "DEF-0001", "RSK-0001", "NTE-0001", "TRP-0001", "ALR-0001",
];

#[test]
fn show_and_log_of_a_note_that_does_not_exist_fail_naming_it() {
    let repo = seeded();
    for id in NOTE_IDS {
        for args in [
            &["show", id][..],
            &["show", id, "--json"],
            &["log", id],
            &["log", id, "--json"],
        ] {
            let run = repo.run(args);
            assert_eq!(run.code, 1, "{args:?}");
            // With --json the error is also the object stdout holds.
            if !args.contains(&"--json") {
                assert_eq!(run.stdout, "", "{args:?}");
            }
            let line = run.assert_one_line_error();
            assert!(line.contains(id), "{args:?}: {line}");
            assert!(line.contains("does not exist"), "{args:?}: {line}");
            assert!(!line.contains("not kept"), "{args:?}: {line}");
        }
    }
}

#[test]
fn what_to_run_for_a_missing_note_is_notes_and_not_list() {
    let repo = seeded();
    for (id, kind) in [
        ("DBT-0001", "debt"),
        ("DEF-0001", "defect"),
        ("RSK-0001", "risk"),
        ("NTE-0001", "note"),
        ("TRP-0001", "trap"),
        ("ALR-0001", "alert"),
    ] {
        let line = repo.run(&["show", id]).assert_one_line_error().to_owned();
        assert!(
            line.contains(&format!("minifactory notes --type {kind}")),
            "{line}"
        );
        assert!(!line.contains("minifactory list"), "{line}");
    }
}

#[test]
fn logs_of_a_note_says_only_a_session_or_a_mission_has_a_log() {
    let repo = seeded();
    for id in NOTE_IDS {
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
fn a_hand_made_debt_ref_is_a_stray_search_reports_and_log_skips() {
    let repo = seeded();
    let before_log = ok(&repo, &["log"]).stdout;
    let before_list = ok(&repo, &["list", "missions"]).stdout;
    let before_search = ok(&repo, &["search", "CLI"]).stdout;
    // A ref the layout would not give a debt: it holds a mission.
    let commit = repo.git(&["rev-parse", "refs/minifactory/missions/MIS-0001"]);
    repo.git(&["update-ref", "refs/minifactory/debts/DBT-0001", &commit]);
    assert_eq!(ok(&repo, &["log"]).stdout, before_log);
    assert_eq!(ok(&repo, &["list", "missions"]).stdout, before_list);
    let search = ok(&repo, &["search", "CLI"]).stdout;
    let added = search
        .strip_prefix(&before_search)
        .unwrap_or_else(|| panic!("search changed what it printed before:\n{search}"));
    assert_eq!(added.lines().count(), 1, "{added}");
    assert!(
        added.starts_with("stray refs/minifactory/debts/DBT-0001 "),
        "{added}"
    );
    // `log` of that identifier reads no event, as for any entity that is not there.
    let run = repo.run(&["log", "DBT-0001"]);
    run.assert_one_line_error();
}

// MIS-0090 milestone 4: `show <SES-ID>` names the drive made with the session
// (DEC-0052), the one way an agent learns which drive is its own.

#[test]
fn show_of_a_session_run_recorded_lists_its_drive_after_its_mission_link() {
    use crate::run::{CODER, Setup};
    let setup = Setup::new();
    let run = setup.run(&CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let text = setup.repo.run(&["show", "SES-0001"]).stdout;
    let links: Vec<&str> = text.lines().filter(|l| l.starts_with("link ")).collect();
    assert_eq!(links.len(), 2, "{text}");
    assert!(links[0].starts_with("link mission MIS-0001 "), "{links:?}");
    assert!(links[1].starts_with("link drive DRV-0002 "), "{links:?}");
    assert!(
        links[1].ends_with(" SES-0001"),
        "the drive is named after it: {links:?}"
    );
    let value = setup.repo.run(&["show", "SES-0001", "--json"]).json();
    let found = value["links"].as_array().unwrap();
    assert_eq!(column(found, "id"), ["MIS-0001", "DRV-0002"]);
    assert_eq!(found[1]["relation"], "drive");
    // A second session's drive is its own: SES-0001 lists only the first.
    let run = setup.run(&CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = setup.repo.run(&["show", "SES-0002", "--json"]).json();
    assert_eq!(
        column(value["links"].as_array().unwrap(), "id"),
        ["MIS-0001", "DRV-0003"]
    );
    let value = setup.repo.run(&["show", "SES-0001", "--json"]).json();
    assert_eq!(
        column(value["links"].as_array().unwrap(), "id"),
        ["MIS-0001", "DRV-0002"]
    );
}

#[test]
fn show_of_a_session_written_through_the_store_without_a_drive_lists_none() {
    use minifactory_model::{Role, Session, SessionId};
    let repo = Repo::new();
    let store = repo.store();
    let (mission, _) = self::mission(&store, "Sessioned", 1);
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Session>(
            id,
            None,
            &Record::Created(
                Session::start(id, mission, Role::Coder, "box", at(1_000), 300).unwrap(),
            ),
            HUMAN_ACTOR,
        )
        .unwrap();
    let text = ok(&repo, &["show", "SES-0001"]).stdout;
    let links: Vec<&str> = text.lines().filter(|l| l.starts_with("link ")).collect();
    assert_eq!(links.len(), 1, "{text}");
    assert!(links[0].starts_with("link mission MIS-0001 "), "{links:?}");
    let value = ok(&repo, &["show", "SES-0001", "--json"]).json();
    assert_eq!(
        column(value["links"].as_array().unwrap(), "id"),
        ["MIS-0001"]
    );
}

/// The twelve words of the note types, each with the singular `notes --type` takes.
pub const NOTE_WORDS: [(&str, &str); 12] = [
    ("debt", "debt"),
    ("debts", "debt"),
    ("defect", "defect"),
    ("defects", "defect"),
    ("risk", "risk"),
    ("risks", "risk"),
    ("note", "note"),
    ("notes", "note"),
    ("trap", "trap"),
    ("traps", "trap"),
    ("alert", "alert"),
    ("alerts", "alert"),
];

#[test]
fn list_of_a_note_type_is_a_usage_error_naming_notes_and_other_values_keep_the_parsers_line() {
    let repo = seeded();
    for (word, singular) in NOTE_WORDS {
        let run = repo.run(&["list", word]);
        let line = run.assert_usage_error();
        assert!(line.contains(word), "{word}: {line}");
        assert!(
            line.ends_with(&format!("; fix: minifactory notes --type {singular}")),
            "{word}: {line}"
        );
        assert_eq!(run.stdout, "", "{word}");
    }
    let run = repo.run(&["list", "nothing"]);
    let line = run.assert_usage_error();
    assert!(line.contains("nothing"), "{line}");
    assert!(line.ends_with("; fix: minifactory --help"), "{line}");
    assert!(!line.contains("notes --type"), "{line}");
}

// MIS-0115 milestone 5 (NB-0197): the human `show` of a mission has one row for each of
// touches, lane, difficulty and model, the values in one column.

#[test]
fn human_show_of_a_mission_aligns_its_four_fields_in_one_column() {
    let repo = Repo::new();
    let plan = plan_text("Counting", &[]).replace(
        "decided = []",
        "decided = []\ntouches = [\"crates/a/src/lib.rs\", \"docs/**\"]",
    );
    step(
        &repo.path,
        &[
            "mission",
            "new",
            "--from",
            &plan_file(&repo.outside(), "plan", &plan),
        ],
    );
    let run = run_form(&repo.path, "human", &["show", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let rows: Vec<&str> = run
        .stdout
        .lines()
        .filter(|line| {
            ["touches ", "lane ", "difficulty ", "model "]
                .iter()
                .any(|name| line.starts_with(name))
        })
        .collect();
    assert_eq!(
        rows,
        [
            "touches     crates/a/src/lib.rs  docs/**",
            "lane        full",
            "difficulty  medium",
            "model       sonnet",
        ]
    );
    // The values start in the same column: the width of `difficulty` and two spaces.
    for row in &rows {
        assert!(row.chars().nth(12).is_some_and(|c| c != ' '), "{row}");
        assert_eq!(row.chars().nth(11), Some(' '), "{row}");
    }
}

#[test]
fn human_show_of_a_mission_dims_the_names_and_not_the_values() {
    let repo = Repo::new();
    step(
        &repo.path,
        &[
            "mission",
            "new",
            "--from",
            &plan_file(&repo.outside(), "plan", &plan_text("Counting", &[])),
        ],
    );
    let run = run_form_colour(&repo.path, "human", &["show", "MIS-0001"]);
    let row = run
        .stdout
        .lines()
        .find(|line| line.contains("difficulty"))
        .unwrap_or_else(|| panic!("no difficulty row: {:?}", run.stdout));
    let (name, value) = row.split_once("medium").unwrap();
    assert!(name.starts_with("\u{1b}[2m"), "{row:?}");
    assert!(
        name.contains("\u{1b}[0m"),
        "the name ends before the value: {row:?}"
    );
    assert!(
        !value.contains('\u{1b}'),
        "the value is normal text: {row:?}"
    );
}

#[test]
fn the_plain_and_json_show_of_a_mission_keep_their_lines_and_fields() {
    let repo = Repo::new();
    let plan = plan_text("Counting", &[]).replace(
        "decided = []",
        "decided = []\ntouches = [\"crates/a/src/lib.rs\", \"docs/**\"]",
    );
    step(
        &repo.path,
        &[
            "mission",
            "new",
            "--from",
            &plan_file(&repo.outside(), "plan", &plan),
        ],
    );
    let plain = run_form(&repo.path, "plain", &["show", "MIS-0001"]);
    for line in [
        "touches crates/a/src/lib.rs",
        "touches docs/**",
        "lane full",
        "difficulty medium",
        "model sonnet",
    ] {
        assert!(
            plain.stdout.lines().any(|each| each == line),
            "{line}: {}",
            plain.stdout
        );
    }
    let json = run_form(&repo.path, "json", &["show", "MIS-0001"]).json();
    assert_eq!(
        json["touches"],
        serde_json::json!(["crates/a/src/lib.rs", "docs/**"])
    );
    assert_eq!(json["lane"], "full");
    assert_eq!(json["difficulty"], "medium");
    assert_eq!(json["model"], "sonnet");
}
