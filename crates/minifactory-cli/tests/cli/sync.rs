//! MIS-0006 milestone 4: `sync` between clones and a bare authority, run through the
//! compiled binary.

use minifactory_model::{
    DecisionEvent, DecisionId, MilestoneId, Mission, MissionId, MissionSnapshot,
};
use minifactory_store::{Record, Store};

use crate::common::*;

fn store(path: &std::path::Path) -> Store {
    Store::open(path).unwrap()
}

fn ok(path: &std::path::Path, args: &[&str]) -> Run {
    let run = run(path, args);
    assert_eq!(run.code, 0, "{args:?}: {}\n{}", run.stderr, run.stdout);
    run
}

const DEC: &str = "refs/minifactory/decisions/DEC-0001";

#[test]
fn sync_moves_refs_between_a_clone_and_the_authority() {
    let pair = Pair::new();
    ok(&pair.a, &["init"]);
    ok(&pair.b, &["init"]);
    decision(&store(&pair.a), "Pushed by A");

    let value = ok(&pair.a, &["sync", "--json"]).json();
    assert_eq!(value["authority"], "origin");
    assert_eq!(value["pushed"], true);
    assert_eq!(Pair::refs(&pair.authority), Pair::refs(&pair.a));
    assert!(
        Pair::refs(&pair.authority)
            .iter()
            .any(|line| line.starts_with(DEC))
    );

    let run = ok(&pair.b, &["sync"]);
    assert!(run.stdout.contains(DEC), "{}", run.stdout);
    assert_eq!(Pair::refs(&pair.b), Pair::refs(&pair.authority));
    let value = ok(&pair.b, &["sync", "--json"]).json();
    assert_eq!(value["forwarded"], serde_json::json!([]));

    // And back: B's event reaches A through the authority.
    decide(
        &store(&pair.b),
        DecisionId::new(1),
        DecisionEvent::Accepted {
            decision: DecisionId::new(1),
        },
    );
    ok(&pair.b, &["sync"]);
    let value = ok(&pair.a, &["sync", "--json"]).json();
    assert!(
        value["forwarded"]
            .as_array()
            .unwrap()
            .iter()
            .any(|reference| reference == DEC),
        "{value}"
    );
    assert_eq!(Pair::refs(&pair.a), Pair::refs(&pair.authority));
    let shown = ok(&pair.a, &["show", "DEC-0001", "--json"]).json();
    assert_eq!(shown["state"], "accepted");
}

#[test]
fn sync_reports_a_diverged_ref_instead_of_rewriting_it() {
    let pair = Pair::new();
    ok(&pair.a, &["init"]);
    ok(&pair.b, &["init"]);
    let id = decision(&store(&pair.a), "Disputed");
    ok(&pair.a, &["sync"]);
    ok(&pair.b, &["sync"]);
    decide(
        &store(&pair.a),
        id,
        DecisionEvent::Accepted { decision: id },
    );
    decide(
        &store(&pair.b),
        id,
        DecisionEvent::Rejected { decision: id },
    );
    ok(&pair.a, &["sync"]);
    let authority = Pair::refs(&pair.authority);
    let local = Pair::refs(&pair.b);

    let refused = run(&pair.b, &["sync"]);
    let line = refused.assert_one_line_error();
    assert!(line.contains(DEC), "{line}");
    assert!(
        refused.stdout.contains("diverged") && refused.stdout.contains(DEC),
        "{}",
        refused.stdout
    );
    assert_eq!(Pair::refs(&pair.b), local, "B keeps its own head");
    assert_eq!(
        Pair::refs(&pair.authority),
        authority,
        "nothing moves there"
    );

    let again = run(&pair.b, &["sync", "--json"]);
    assert_eq!(again.code, 1);
    let value = again.json();
    assert_eq!(value["diverged"], serde_json::json!([DEC]));
    assert_eq!(value["pushed"], false);
    assert!(value["error"]["why"].is_string(), "{value}");
    assert_eq!(Pair::refs(&pair.b), local);
    assert_eq!(Pair::refs(&pair.authority), authority);
}

#[test]
fn sync_without_an_authority_says_so_and_does_nothing() {
    let pair = Pair::new();
    decision(&store(&pair.a), "Not pushed");
    let before = state_of(&pair.a);
    let run = run(&pair.a, &["sync"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("no authority"), "{line}");
    assert!(line.contains("minifactory init"), "{line}");
    assert_eq!(state_of(&pair.a), before);
    assert!(Pair::refs(&pair.authority).is_empty());
}

#[test]
fn sync_refuses_an_authority_that_is_not_a_remote_name() {
    let pair = Pair::new();
    decision(&store(&pair.a), "Not pushed");
    // Set by hand, as init would refuse it (NB-0016).
    git(
        &pair.a,
        &[
            "config",
            "minifactory.authority",
            pair.authority.to_str().unwrap(),
        ],
    );
    let run = run(&pair.a, &["sync"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("remote name"), "{line}");
    assert!(line.contains("minifactory init --authority"), "{line}");
    assert!(Pair::refs(&pair.authority).is_empty());
}

#[test]
fn sync_reports_junk_refs_it_would_carry() {
    let pair = Pair::new();
    ok(&pair.a, &["init"]);
    decision(&store(&pair.a), "Real");
    let target = git(&pair.a, &["rev-parse", DEC]);
    git(
        &pair.a,
        &["update-ref", "refs/minifactory/missions/junk", &target],
    );
    let run = run(&pair.a, &["sync"]);
    assert!(
        run.stdout.contains("refs/minifactory/missions/junk"),
        "{}",
        run.stdout
    );
    let value = run_json(&pair.a);
    assert!(
        value["junk"]
            .as_array()
            .unwrap()
            .iter()
            .any(|junk| junk["reference"] == "refs/minifactory/missions/junk"),
        "{value}"
    );
}

fn run_json(path: &std::path::Path) -> serde_json::Value {
    run(path, &["sync", "--json"]).json()
}

#[test]
fn a_mission_whose_creation_is_in_progress_is_not_called_tampered() {
    let pair = Pair::new();
    ok(&pair.a, &["init"]);
    ok(&pair.b, &["init"]);
    // A creates the mission, which lists its milestone, but not the milestone yet: what
    // another clone sees while A is still writing the creation.
    let a = store(&pair.a);
    let id = a.allocate::<MissionId>().unwrap();
    let milestone = a.allocate::<MilestoneId>().unwrap();
    let mut definition = Mission::new(id, "Half created").with_body(BODY);
    definition.milestones.push(milestone);
    a.append::<MissionSnapshot>(id, None, &Record::Created(definition))
        .unwrap();
    ok(&pair.a, &["sync"]);

    let run = ok(&pair.b, &["sync"]);
    assert!(run.stdout.contains("MIS-0001"), "{}", run.stdout);
    assert!(run.stdout.contains("sync again"), "{}", run.stdout);
    assert!(!run.stdout.contains("tamper"), "{}", run.stdout);
    let value = ok(&pair.b, &["sync", "--json"]).json();
    assert_eq!(
        value["boards"],
        serde_json::json!([]),
        "nothing moved this time"
    );
}

#[test]
fn a_stale_lock_is_named_with_the_file_to_remove() {
    let pair = Pair::new();
    ok(&pair.a, &["init"]);
    let lock = pair.a.join(".git/minifactory.lock");
    std::fs::write(&lock, b"").unwrap();
    let run = run(&pair.a, &["sync"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("minifactory.lock"), "{line}");
    assert!(line.contains("remove"), "{line}");
}
