//! MIS-0011 milestone 2: `search`, as text and as JSON, for every kind, and nothing
//! written by it.

use minifactory_cli::state::Store;
use minifactory_model::{
    Decision, DecisionId, Drive, DriveId, FixId, FixItem, Layout, MilestoneId, MilestoneSnapshot,
    Mission, MissionId, MissionSnapshot, Role, Scope,
};
use minifactory_store::Record;
use serde_json::Value;

use crate::common::*;
use crate::questions::{ask, session};

const QUERY: &str = "needle";

/// A body whose second line holds the query, in another case.
fn matching_body(what: &str) -> String {
    format!("## Objective\nthe NEEDLE of a {what}\n\nend\n")
}

/// A mission with the given milestones, each `(title, body)`, created as `mission`
/// does in `common`.
fn mission_with(
    store: &Store,
    title: &str,
    body: &str,
    milestones: &[(&str, &str)],
) -> (MissionId, Vec<MilestoneId>) {
    let id = store.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
    let ids: Vec<MilestoneId> = milestones
        .iter()
        .map(|_| store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap())
        .collect();
    let mut definition = Mission::new(id, title).with_body(body);
    definition.milestones.clone_from(&ids);
    store
        .append::<MissionSnapshot>(id, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    for (index, (milestone, (title, body))) in ids.iter().zip(milestones).enumerate() {
        let position = std::num::NonZeroU32::new(u32::try_from(index).unwrap() + 1).unwrap();
        store
            .append::<MilestoneSnapshot>(
                *milestone,
                None,
                &Record::Created(
                    minifactory_model::Milestone::new(*milestone, id, position, *title)
                        .with_body(*body),
                ),
                HUMAN_ACTOR,
            )
            .unwrap();
    }
    (id, ids)
}

fn decision_with(store: &Store, title: &str, body: &str) {
    let id = store.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Decision>(
            id,
            None,
            &Record::Created(Decision::new(id, title).with_body(body)),
            HUMAN_ACTOR,
        )
        .unwrap();
}

fn drive_named(store: &Store, name: &str) {
    let drive = store.allocate::<DriveId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Drive>(
            drive,
            None,
            &Record::Created(Drive::new(drive, name, Scope::Project, Layout::Free)),
            HUMAN_ACTOR,
        )
        .unwrap();
}

/// Per kind, one entity that holds "needle" and one that does not:
/// MIS-0001 in its title and on lines 2 and 4 of its body, MIS-0002 not;
/// MIL-0001 on line 2 of its body, MIL-0002 and MIL-0003 not;
/// FIX-0001 on line 2 of its body, FIX-0002 not;
/// DEC-0001 on line 2 of its body, DEC-0002 not;
/// DRV-0001 in its name, DRV-0002 not.
fn seeded() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    let milestone_body = matching_body("milestone");
    let (first, milestones) = mission_with(
        &store,
        "Needle mission",
        "## Objective\nfind the NEEDLE here\n\nand a needle again\n",
        &[("milestone 1", &milestone_body), ("milestone 2", BODY)],
    );
    to_review(&store, first, &milestones);
    let matching = store.allocate::<FixId>(HUMAN_ACTOR).unwrap();
    let plain = store.allocate::<FixId>(HUMAN_ACTOR).unwrap();
    declare(
        &store,
        first,
        vec![not_valid(vec![
            FixItem::new(matching, first, 1, "finding one").with_body(matching_body("fix")),
            FixItem::new(plain, first, 1, "finding two").with_body(BODY),
        ])],
    );
    mission_with(&store, "Plain mission", BODY, &[("milestone 1", BODY)]);
    decision_with(&store, "One ref per entity", &matching_body("decision"));
    decision_with(&store, "Text on entities", BODY);
    drive_named(&store, "needle-store");
    drive_named(&store, "references");
    repo
}

/// Every match of the seeded repository, in the order `search` prints them: id, kind,
/// and each hit as (field, line, text).
type Expected = (
    &'static str,
    &'static str,
    Vec<(&'static str, u64, &'static str)>,
);

fn expected() -> Vec<Expected> {
    vec![
        (
            "MIS-0001",
            "mission",
            vec![
                ("title", 1, "Needle mission"),
                ("body", 2, "find the NEEDLE here"),
                ("body", 4, "and a needle again"),
            ],
        ),
        (
            "MIL-0001",
            "milestone",
            vec![("body", 2, "the NEEDLE of a milestone")],
        ),
        (
            "FIX-0001",
            "fix item",
            vec![("body", 2, "the NEEDLE of a fix")],
        ),
        (
            "DEC-0001",
            "decision",
            vec![("body", 2, "the NEEDLE of a decision")],
        ),
        ("DRV-0001", "drive", vec![("name", 1, "needle-store")]),
    ]
}

fn ok(repo: &Repo, args: &[&str]) -> Run {
    let run = repo.run(args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    assert!(run.stderr.is_empty(), "{args:?}: {}", run.stderr);
    run
}

fn matches(value: &Value) -> Vec<Value> {
    value["matches"].as_array().unwrap().clone()
}

fn ids(value: &Value) -> Vec<String> {
    matches(value)
        .iter()
        .map(|found| found["id"].as_str().unwrap().to_owned())
        .collect()
}

/// The hits of one match as (field, line, text).
fn hits(found: &Value) -> Vec<(String, u64, String)> {
    found["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| {
            (
                hit["field"].as_str().unwrap().to_owned(),
                hit["line"].as_u64().unwrap(),
                hit["text"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn search_finds_every_kind_by_title_or_body() {
    let repo = seeded();
    let value = ok(&repo, &["search", QUERY, "--json"]).json();
    assert_eq!(value["query"], QUERY);
    assert_eq!(value["type"], Value::Null);
    assert_eq!(value["strays"], Value::Array(Vec::new()));
    let found = matches(&value);
    let expected = expected();
    assert_eq!(
        ids(&value),
        expected.iter().map(|(id, _, _)| *id).collect::<Vec<_>>()
    );
    for (found, (id, kind, wanted)) in found.iter().zip(&expected) {
        assert_eq!(found["kind"], *kind, "{id}");
        assert_eq!(
            hits(found),
            wanted
                .iter()
                .map(|(field, line, text)| ((*field).to_owned(), *line, (*text).to_owned()))
                .collect::<Vec<_>>(),
            "{id}"
        );
    }
    assert_eq!(found[0]["title"], "Needle mission");
    assert_eq!(found[1]["title"], "milestone 1");
    assert_eq!(found[2]["state"], "pending");
    assert_eq!(found[3]["state"], "proposed");
    assert_eq!(found[4]["title"], "needle-store");
    assert_eq!(found[4]["state"], Value::Null);

    // The entities that do not hold the text, of every kind, are not printed.
    let text = ok(&repo, &["search", QUERY]).stdout;
    for id in [
        "MIS-0002", "MIL-0002", "MIL-0003", "FIX-0002", "DEC-0002", "DRV-0002",
    ] {
        assert!(!text.contains(id), "{id} printed:\n{text}");
    }
}

/// The text a search prints, rebuilt from its JSON: each match's row, then its hits
/// indented by two spaces, then the strays.
fn text_of(value: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    for found in matches(value) {
        let state = found["state"].as_str().unwrap_or("-");
        let id = found["id"].as_str().unwrap();
        let kind = match &id[..3] {
            "MIS" => "mission",
            "MIL" => "milestone",
            "FIX" => "fix",
            "DEC" => "decision",
            "DRV" => "drive",
            "SES" => "session",
            "QST" => "question",
            other => panic!("{other}"),
        };
        lines.push(format!(
            "{kind} {id} {state} {}",
            found["title"].as_str().unwrap()
        ));
        for (field, line, text) in hits(&found) {
            lines.push(format!("hit {id} {field} {line} {text}"));
        }
    }
    for stray in value["strays"].as_array().unwrap() {
        lines.push(format!(
            "stray {} {}",
            stray["reference"].as_str().unwrap(),
            stray["reason"].as_str().unwrap()
        ));
    }
    lines
}

#[test]
fn text_and_json_carry_the_same_data() {
    let repo = seeded();
    for args in [
        &["search", QUERY][..],
        &["search", "NEEDLE"],
        &["search", QUERY, "--type", "missions"],
        &["search", QUERY, "--type", "drives"],
    ] {
        let text = ok(&repo, args).stdout;
        let mut with_json = args.to_vec();
        with_json.push("--json");
        let value = ok(&repo, &with_json).json();
        assert!(!matches(&value).is_empty(), "{args:?}");
        assert_eq!(
            text.lines().map(str::to_owned).collect::<Vec<_>>(),
            text_of(&value),
            "{args:?}"
        );
    }
}

#[test]
fn type_keeps_one_kind_only() {
    let repo = seeded();
    for (kind, id) in [
        ("missions", "MIS-0001"),
        ("milestones", "MIL-0001"),
        ("fixes", "FIX-0001"),
        ("decisions", "DEC-0001"),
        ("drives", "DRV-0001"),
    ] {
        let value = ok(&repo, &["search", QUERY, "--type", kind, "--json"]).json();
        assert_eq!(value["type"], kind);
        assert_eq!(ids(&value), [id], "{kind}");
        let text = ok(&repo, &["search", QUERY, "--type", kind]).stdout;
        let printed: Vec<&str> = text
            .lines()
            .filter(|line| !line.starts_with("hit "))
            .collect();
        assert_eq!(printed.len(), 1, "{kind}:\n{text}");
        assert_eq!(printed[0].split(' ').nth(1), Some(id), "{kind}:\n{text}");
    }
}

#[test]
fn an_unknown_type_is_a_usage_error() {
    let repo = seeded();
    let run = repo.run(&["search", QUERY, "--type", "widgets"]);
    let line = run.assert_usage_error();
    assert!(line.contains("widgets"), "{line}");
}

#[test]
fn no_match_prints_so_and_exits_0() {
    let repo = seeded();
    let text = ok(&repo, &["search", "haystack"]).stdout;
    assert_eq!(text, "matches 0 haystack\n");
    let value = ok(&repo, &["search", "haystack", "--json"]).json();
    assert_eq!(value["matches"], Value::Array(Vec::new()));
    assert_eq!(value["query"], "haystack");
    // A text found in another kind only is no match in this one.
    let text = ok(&repo, &["search", "needle-store", "--type", "missions"]).stdout;
    assert_eq!(text, "matches 0 needle-store\n");
    let value = ok(
        &repo,
        &["search", "needle-store", "--type", "missions", "--json"],
    )
    .json();
    assert_eq!(value["matches"], Value::Array(Vec::new()));
}

#[test]
fn a_refused_query_is_one_line_on_stderr() {
    let repo = seeded();
    // Outside a repository too: the query is checked before anything is read.
    let outside = repo.outside();
    for (query, reason) in [
        ("", "empty"),
        ("   ", "whitespace"),
        ("a\nb", "line break"),
        ("a\rb", "line break"),
    ] {
        for dir in [&repo.path, &outside] {
            let run = run(dir, &["search", query]);
            let line = run.assert_one_line_error();
            assert!(line.contains(reason), "{query:?} in {dir:?}: {line}");
            assert!(run.stdout.is_empty(), "{query:?}: {}", run.stdout);
        }
    }
}

#[test]
fn a_stray_ref_is_reported_and_the_others_still_searched() {
    let repo = seeded();
    let target = repo.git(&["rev-parse", "refs/minifactory/missions/MIS-0001"]);
    repo.git(&["update-ref", "refs/minifactory/missions/junk", &target]);
    let value = ok(&repo, &["search", QUERY, "--type", "missions", "--json"]).json();
    assert_eq!(ids(&value), ["MIS-0001"]);
    let strays = value["strays"].as_array().unwrap();
    assert_eq!(strays.len(), 1);
    assert_eq!(strays[0]["reference"], "refs/minifactory/missions/junk");
    assert!(strays[0]["reason"].as_str().is_some_and(|r| !r.is_empty()));
    let text = ok(&repo, &["search", QUERY]).stdout;
    assert!(
        text.lines()
            .any(|line| line.starts_with("stray refs/minifactory/missions/junk ")),
        "{text}"
    );
    assert!(text.starts_with("mission MIS-0001 "), "{text}");
    let value = ok(&repo, &["search", QUERY, "--json"]).json();
    assert_eq!(ids(&value).len(), expected().len());
    assert_eq!(
        text.lines().map(str::to_owned).collect::<Vec<_>>(),
        text_of(&value)
    );
}

#[test]
fn a_lone_carriage_return_in_a_body_splits_the_hits_and_prints_none() {
    let repo = Repo::new();
    decision_with(&repo.store(), "carriage", "one needle\rtwo needle\r\nthree");
    let value = ok(&repo, &["search", QUERY, "--type", "decisions", "--json"]).json();
    let found = matches(&value);
    assert_eq!(found.len(), 1);
    assert_eq!(
        hits(&found[0]),
        [
            ("body".to_owned(), 1, "one needle".to_owned()),
            ("body".to_owned(), 2, "two needle".to_owned()),
        ]
    );
    let run = ok(&repo, &["search", QUERY, "--type", "decisions", "--json"]);
    assert!(!run.stdout.contains("\\r") && !run.stdout.contains('\r'));
    let text = ok(&repo, &["search", QUERY, "--type", "decisions"]).stdout;
    assert!(!text.contains('\r'), "{text:?}");
}

#[test]
fn an_unreadable_mission_is_reported_and_the_others_still_searched() {
    let repo = seeded();
    let tree = repo.git(&["mktree"]);
    let commit = repo.git(&["commit-tree", &tree, "-m", "not an entity"]);
    repo.git(&["update-ref", "refs/minifactory/missions/MIS-0003", &commit]);
    let value = ok(&repo, &["search", QUERY, "--type", "missions", "--json"]).json();
    assert_eq!(ids(&value), ["MIS-0001"]);
    let strays = value["strays"].as_array().unwrap();
    assert_eq!(strays.len(), 1, "{strays:?}");
    assert_eq!(strays[0]["reference"], "refs/minifactory/missions/MIS-0003");
    let text = ok(&repo, &["search", QUERY, "--type", "missions"]).stdout;
    assert!(
        text.contains("stray refs/minifactory/missions/MIS-0003 "),
        "{text}"
    );
}

#[test]
fn search_writes_nothing() {
    let repo = seeded();
    let target = repo.git(&["rev-parse", "refs/minifactory/missions/MIS-0001"]);
    repo.git(&["update-ref", "refs/minifactory/missions/junk", &target]);
    let before = state_of(&repo.path);
    for args in [
        &["search", QUERY][..],
        &["search", "haystack"],
        &["search", ""],
        &["search", QUERY, "--type", "missions"],
        &["search", QUERY, "--type", "milestones"],
        &["search", QUERY, "--type", "fixes"],
        &["search", QUERY, "--type", "decisions"],
        &["search", QUERY, "--type", "drives"],
        &["search", QUERY, "--type", "widgets"],
    ] {
        repo.run(args);
        let mut with_json = args.to_vec();
        with_json.push("--json");
        repo.run(&with_json);
    }
    assert_eq!(state_of(&repo.path), before);
}

/// MIS-0026: a decision, a question and a drive that each hold "zebra", and a live
/// coder session whose title holds "coder".
fn with_question() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    let (mission, _) = mission(&store, "First", 1);
    decision_with(&store, "A zebra rule", BODY);
    drive_named(&store, "zebra-store");
    let coder = session(&store, mission, Role::Coder, &[]);
    ask(&repo.path, "coder", coder, &["Is the zebra striped?"]);
    repo
}

#[test]
fn a_search_without_type_finds_an_open_question_in_text_and_json() {
    let repo = with_question();
    let value = ok(&repo, &["search", "striped", "--json"]).json();
    assert_eq!(ids(&value), ["QST-0001"]);
    assert_eq!(matches(&value)[0]["kind"], "question");
    let text = ok(&repo, &["search", "striped"]).stdout;
    assert!(text.starts_with("question QST-0001 "), "{text}");
}

#[test]
fn a_search_without_type_prints_decisions_then_questions_then_drives() {
    let repo = with_question();
    let value = ok(&repo, &["search", "zebra", "--json"]).json();
    assert_eq!(ids(&value), ["DEC-0001", "QST-0001", "DRV-0001"]);
    let text = ok(&repo, &["search", "zebra"]).stdout;
    let firsts: Vec<&str> = text
        .lines()
        .filter(|line| !line.starts_with("hit "))
        .filter_map(|line| line.split_whitespace().nth(1))
        .collect();
    assert_eq!(firsts, ["DEC-0001", "QST-0001", "DRV-0001"], "{text}");
}

#[test]
fn a_search_without_type_leaves_sessions_out_and_type_sessions_finds_them() {
    let repo = with_question();
    let value = ok(&repo, &["search", "coder", "--json"]).json();
    assert!(ids(&value).is_empty(), "{value}");
    let value = ok(&repo, &["search", "coder", "--type", "sessions", "--json"]).json();
    assert_eq!(ids(&value), ["SES-0001"]);
}

#[test]
fn search_of_a_note_type_is_a_usage_error_naming_notes_and_other_values_keep_the_parsers_line() {
    let repo = seeded();
    for (word, singular) in crate::read::NOTE_WORDS {
        let run = repo.run(&["search", QUERY, "--type", word]);
        let line = run.assert_usage_error();
        assert!(line.contains(word), "{word}: {line}");
        assert!(
            line.ends_with(&format!("; fix: minifactory notes --type {singular}")),
            "{word}: {line}"
        );
        assert_eq!(run.stdout, "", "{word}");
    }
    let run = repo.run(&["search", QUERY, "--type", "nothing"]);
    let line = run.assert_usage_error();
    assert!(line.contains("nothing"), "{line}");
    assert!(line.ends_with("; fix: minifactory --help"), "{line}");
    assert!(!line.contains("notes --type"), "{line}");
}
