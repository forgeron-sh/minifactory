//! MIS-0006 milestone 4: `inbox` lists what waits on a human, oldest first.

use minifactory_model::{DecisionEvent, Declaration, Drive, DriveId, Layout, Lifetime, Scope};
use minifactory_store::Record;
use serde_json::Value;

use crate::common::*;

/// MIS-0001 in problem first, then DEC-0001 proposed, then MIS-0002 in draft, then
/// entities that wait on nobody, then DEC-0004 proposed last. Each step a second apart.
fn waiting() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    in_problem(&store, "Stuck after three rounds");
    next_second();
    decision(&store, "Proposed early");
    next_second();
    mission(&store, "Still a draft", 1);
    next_second();

    let accepted = decision(&store, "Accepted");
    decide(
        &store,
        accepted,
        DecisionEvent::Accepted { decision: accepted },
    );
    let rejected = decision(&store, "Rejected");
    decide(
        &store,
        rejected,
        DecisionEvent::Rejected { decision: rejected },
    );
    let (ready, _) = mission(&store, "Ready", 1);
    declare(&store, ready, vec![Declaration::Validate]);
    let (review, milestones) = mission(&store, "In review", 2);
    to_review(&store, review, &milestones);
    let (done, milestones) = mission(&store, "Done", 1);
    to_review(&store, done, &milestones);
    declare(&store, done, vec![Declaration::Valid]);
    let drive = store.allocate::<DriveId>().unwrap();
    store
        .append::<Drive>(
            drive,
            None,
            &Record::Created(Drive::new(
                drive,
                "notes",
                Scope::Shared,
                Lifetime::Permanent,
                Layout::Free,
            )),
        )
        .unwrap();
    next_second();
    decision(&store, "Proposed last");
    repo
}

#[test]
fn inbox_lists_exactly_what_waits_on_a_human_oldest_first() {
    let repo = waiting();
    let run = repo.run(&["inbox", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    let items = value["items"].as_array().unwrap();
    let ids: Vec<&str> = items
        .iter()
        .map(|item| item["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["MIS-0001", "DEC-0001", "MIS-0002", "DEC-0004"]);
    let states: Vec<&str> = items
        .iter()
        .map(|item| item["state"].as_str().unwrap())
        .collect();
    assert_eq!(states, ["problem", "proposed", "draft", "proposed"]);
    let since: Vec<u64> = items
        .iter()
        .map(|item| item["since"].as_u64().unwrap())
        .collect();
    assert!(since.windows(2).all(|pair| pair[0] < pair[1]), "{since:?}");
    assert!(items.iter().all(|item| item["waits_for"].is_string()));

    // The text holds the same items, in the same order.
    let run = repo.run(&["inbox"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(lines.len(), 4, "{}", run.stdout);
    for (line, item) in lines.iter().zip(items) {
        for field in ["id", "title", "state", "waits_for"] {
            let Value::String(text) = &item[field] else {
                panic!("{field} is text")
            };
            assert!(line.contains(text.as_str()), "{line} lacks {text}");
        }
    }
}

#[test]
fn an_empty_inbox_says_so() {
    let repo = Repo::new();
    let run = repo.run(&["inbox"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout.trim_end().lines().count(), 1, "{}", run.stdout);
    let value = repo.run(&["inbox", "--json"]).json();
    assert_eq!(value["items"], Value::Array(Vec::new()));
}

#[test]
fn inbox_writes_nothing() {
    let repo = waiting();
    let before = state_of(&repo.path);
    repo.run(&["inbox"]);
    repo.run(&["inbox", "--json"]);
    assert_eq!(state_of(&repo.path), before);
}
