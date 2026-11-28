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
    let id = a.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
    let milestone = a.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap();
    let mut definition = Mission::new(id, "Half created").with_body(BODY);
    definition.milestones.push(milestone);
    a.append::<MissionSnapshot>(id, None, &Record::Created(definition), HUMAN_ACTOR)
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

// MIS-0007: the git configuration the CLI runs git with for the store.

/// A pair whose authority runs no automatic gc, so a trace of a sync shows only what
/// this clone's own git runs.
fn traced_pair() -> Pair {
    let pair = Pair::new();
    git(&pair.authority, &["config", "receive.autogc", "false"]);
    ok(&pair.a, &["init"]);
    decision(&store(&pair.a), "Traced");
    pair
}

/// Runs `sync` in `dir` with git's trace written to a file, and returns the trace.
fn traced_sync(dir: &std::path::Path) -> (Run, String) {
    let trace = dir.parent().unwrap().join("trace.txt");
    let _removed = std::fs::remove_file(&trace);
    let output = minifactory(dir)
        .env("GIT_TRACE", &trace)
        .arg("sync")
        .output()
        .unwrap();
    let run = Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    };
    (run, std::fs::read_to_string(&trace).unwrap_or_default())
}

#[test]
fn a_users_push_negotiate_is_overridden() {
    let pair = traced_pair();
    git(&pair.a, &["config", "push.negotiate", "true"]);
    let (run, trace) = traced_sync(&pair.a);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        trace.contains("receive-pack"),
        "the trace covers the push: {trace}"
    );
    assert!(!trace.contains("--negotiate-only"), "{trace}");
    assert_eq!(Pair::refs(&pair.authority), Pair::refs(&pair.a));
}

#[test]
fn a_users_automatic_gc_and_maintenance_are_overridden() {
    let pair = traced_pair();
    git(&pair.a, &["config", "gc.auto", "1"]);
    git(&pair.a, &["config", "maintenance.auto", "true"]);
    let (run, trace) = traced_sync(&pair.a);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(trace.contains("fetch"), "{trace}");
    assert!(!trace.contains("gc --auto"), "{trace}");
    assert!(!trace.contains("maintenance run --auto"), "{trace}");
}

#[test]
fn a_users_push_signing_is_overridden() {
    let pair = traced_pair();
    git(&pair.a, &["config", "push.gpgSign", "true"]);
    let run = run(&pair.a, &["sync"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(Pair::refs(&pair.authority), Pair::refs(&pair.a));
}

#[test]
fn a_users_pre_push_hook_does_not_run_for_the_store() {
    use std::os::unix::fs::PermissionsExt;
    let pair = traced_pair();
    let hook = pair.a.join(".git/hooks/pre-push");
    std::fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    let run = run(&pair.a, &["sync"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(Pair::refs(&pair.authority), Pair::refs(&pair.a));
}

#[test]
fn a_users_url_rewrite_is_kept() {
    let pair = traced_pair();
    // The remote names a URL that only the user's rewrite turns into the authority.
    git(&pair.a, &["remote", "set-url", "origin", "authority:"]);
    let base = format!("{}", pair.authority.display());
    git(
        &pair.a,
        &["config", &format!("url.{base}.insteadOf"), "authority:"],
    );
    let run = run(&pair.a, &["sync"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(Pair::refs(&pair.authority), Pair::refs(&pair.a));
}

// NB-0028: the fix printed for a diverged counter must be one that runs.

/// A and B each create a decision between two syncs: both the counter and the decision
/// diverge in B.
fn diverged_counter_and_decision() -> Pair {
    let pair = Pair::new();
    ok(&pair.a, &["init"]);
    ok(&pair.b, &["init"]);
    decision(&store(&pair.a), "From A");
    decision(&store(&pair.b), "From B");
    ok(&pair.a, &["sync"]);
    pair
}

#[test]
fn a_diverged_counter_gets_only_the_update_ref_and_log_names_an_entity() {
    let pair = diverged_counter_and_decision();
    let refused = run(&pair.b, &["sync"]);
    let line = refused.assert_one_line_error();
    assert!(
        line.contains("refs/minifactory/counters/decisions"),
        "{line}"
    );
    assert!(line.contains(DEC), "{line}");
    assert!(line.contains("minifactory log DEC-0001"), "{line}");
    assert!(!line.contains("minifactory log decisions"), "{line}");
    assert!(
        line.contains(
            "git update-ref refs/minifactory/counters/decisions refs/remotes/origin/minifactory/counters/decisions"
        ),
        "{line}"
    );
    // Every command the fix names runs.
    ok(&pair.b, &["log", "DEC-0001"]);
}

#[test]
fn a_counter_that_diverged_alone_gets_no_log_command() {
    let pair = Pair::new();
    ok(&pair.a, &["init"]);
    ok(&pair.b, &["init"]);
    decision(&store(&pair.a), "From A");
    // B allocates a number and creates nothing with it.
    store(&pair.b).allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
    ok(&pair.a, &["sync"]);
    let refused = run(&pair.b, &["sync"]);
    let line = refused.assert_one_line_error();
    assert!(
        line.contains("refs/minifactory/counters/decisions"),
        "{line}"
    );
    assert!(!line.contains("minifactory log"), "{line}");
    assert!(
        line.contains(
            "git update-ref refs/minifactory/counters/decisions refs/remotes/origin/minifactory/counters/decisions"
        ),
        "{line}"
    );
    // The fix it names makes the next sync go through.
    git(
        &pair.b,
        &[
            "update-ref",
            "refs/minifactory/counters/decisions",
            "refs/remotes/origin/minifactory/counters/decisions",
        ],
    );
    ok(&pair.b, &["sync"]);
}

/// NB-0090: two clones answered one question, so `sync` shows both answers on its
/// diverged line, in the text and under `"answers"` in the JSON. A diverged decision keeps
/// its line (`sync_reports_a_diverged_ref_instead_of_rewriting_it`).
#[test]
fn sync_shows_the_two_answers_of_a_question_answered_in_two_clones() {
    use crate::questions::{ask, session};
    use minifactory_model::Role;

    const QST: &str = "refs/minifactory/questions/QST-0001";
    let pair = Pair::new();
    ok(&pair.a, &["init"]);
    ok(&pair.b, &["init"]);
    let (mission, _) = crate::common::mission(&store(&pair.a), "Asking", 1);
    let coder = session(&store(&pair.a), mission, Role::Coder, &[]);
    ask(&pair.a, "coder", coder, &["Keep the old flag?"]);
    ok(&pair.a, &["sync"]);
    ok(&pair.b, &["sync"]);
    step(&pair.a, &["question", "answer", "QST-0001", "yes"]);
    step(&pair.b, &["question", "answer", "QST-0001", "no\nnot now"]);
    ok(&pair.a, &["sync"]);
    let authority = Pair::refs(&pair.authority);
    let local = Pair::refs(&pair.b);

    let refused = run(&pair.b, &["sync"]);

    refused.assert_one_line_error();
    let diverged: Vec<&str> = refused
        .stdout
        .lines()
        .filter(|line| line.starts_with("diverged"))
        .collect();
    assert_eq!(diverged.len(), 1, "{}", refused.stdout);
    // The line stays one line: each answer is quoted, a line break in one is escaped.
    assert!(
        diverged[0].ends_with(r#"; answered here: "no\nnot now"; on origin: "yes""#),
        "{}",
        diverged[0]
    );
    assert!(diverged[0].contains(QST), "{}", diverged[0]);
    assert_eq!(Pair::refs(&pair.b), local);
    assert_eq!(Pair::refs(&pair.authority), authority);

    let value = run(&pair.b, &["sync", "--json"]).json();
    assert_eq!(value["diverged"], serde_json::json!([QST]));
    assert_eq!(
        value["answers"],
        serde_json::json!([{
            "reference": QST,
            "here": "no\nnot now",
            "authority": "yes",
        }])
    );
}

// MIS-0056 milestone 4: a relative authority URL is read against the main root.

#[test]
fn sync_from_a_subdirectory_reads_a_relative_authority_url_against_the_main_root() {
    let pair = Pair::new();
    ok(&pair.a, &["init"]);
    git(
        &pair.a,
        &["remote", "set-url", "origin", "../authority.git"],
    );
    decision(&store(&pair.a), "Pushed from below");
    let sub = pair.a.join("sub");
    std::fs::create_dir(&sub).unwrap();
    let run = ok(&sub, &["sync"]);
    assert_eq!(run.stderr, "");
    assert_eq!(Pair::refs(&pair.authority), Pair::refs(&pair.a));
    assert!(
        Pair::refs(&pair.authority)
            .iter()
            .any(|line| line.starts_with(DEC))
    );
}

// MIS-0056 milestone 5: a human gate says that the authority has not seen what it wrote.

const NOT_SENT: &str = "not sent to origin: minifactory sync sends it";

/// A clone with a decision to accept, one to reject and one to supersede, a draft mission,
/// a mission in problem, an open question, and everything pushed. With `authority`, its
/// remote `origin` is the authority; without, it has no remote at all.
fn gated(authority: bool) -> (Option<Pair>, Repo, std::path::PathBuf) {
    use minifactory_model::{DecisionEvent, Role};
    let (pair, repo, dir) = if authority {
        let pair = Pair::new();
        let dir = pair.a.clone();
        (Some(pair), Repo::new(), dir)
    } else {
        let repo = Repo::new();
        let dir = repo.path.clone();
        (None, repo, dir)
    };
    ok(&dir, &["init"]);
    let store = store(&dir);
    for title in ["One", "Two", "Three", "Four"] {
        decision(&store, title);
    }
    for number in [3, 4] {
        decide(
            &store,
            DecisionId::new(number),
            DecisionEvent::Accepted {
                decision: DecisionId::new(number),
            },
        );
    }
    let (first, _) = mission(&store, "Draft", 1);
    in_problem(&store, "Problem");
    let coder = crate::questions::session(&store, first, Role::Coder, &[]);
    crate::questions::ask(&dir, "coder", coder, &["Which name?"]);
    if authority {
        ok(&dir, &["sync"]);
    }
    (pair, repo, dir)
}

/// Each human gate of the milestone, in an order every one of them accepts.
const GATES: [&[&str]; 10] = [
    &["decision", "accept", "DEC-0001"],
    &["decision", "reject", "DEC-0002"],
    &["decision", "supersede", "DEC-0003", "--by", "DEC-0004"],
    &["mission", "ready", "MIS-0001"],
    &["mission", "hold", "MIS-0001", "why", "--next", "cmd"],
    &["mission", "release", "MIS-0001"],
    &["mission", "resolve", "MIS-0002", "abandoned"],
    &["question", "answer", "QST-0001", "yes"],
    &[
        "drive",
        "create",
        "--name",
        "d",
        "--scope",
        "shared",
        "--lifetime",
        "permanent",
        "--layout",
        "free",
    ],
    &["drive", "caps", "DRV-0001", "--bytes", "1000000"],
];

#[test]
fn each_human_gate_with_an_authority_ends_by_saying_it_sent_nothing() {
    let (pair, _repo, dir) = gated(true);
    let pair = pair.unwrap();
    let before = Pair::refs(&pair.authority);
    for gate in GATES {
        let run = ok(&dir, gate);
        assert_eq!(
            run.stdout.lines().last(),
            Some(NOT_SENT),
            "{gate:?}: {}",
            run.stdout
        );
        assert_eq!(
            Pair::refs(&pair.authority),
            before,
            "{gate:?} reached the authority"
        );
    }
}

#[test]
fn each_human_gate_with_an_authority_has_sent_false_in_json() {
    let (pair, _repo, dir) = gated(true);
    let pair = pair.unwrap();
    let before = Pair::refs(&pair.authority);
    for gate in GATES {
        let mut args = gate.to_vec();
        args.push("--json");
        let run = ok(&dir, &args);
        assert_eq!(run.json()["sent"], false, "{gate:?}: {}", run.stdout);
        assert_eq!(
            Pair::refs(&pair.authority),
            before,
            "{gate:?} reached the authority"
        );
    }
}

#[test]
fn without_an_authority_a_human_gate_prints_what_it_printed_before() {
    let (_, _repo, dir) = gated(false);
    for gate in GATES {
        let run = ok(&dir, gate);
        assert!(!run.stdout.contains("not sent"), "{gate:?}: {}", run.stdout);
    }
    let (_, _repo, dir) = gated(false);
    for gate in GATES {
        let mut args = gate.to_vec();
        args.push("--json");
        let run = ok(&dir, &args);
        assert!(run.json().get("sent").is_none(), "{gate:?}: {}", run.stdout);
    }
}

#[test]
fn drive_clean_with_an_authority_prints_no_such_line() {
    let (_pair, _repo, dir) = gated(true);
    ok(&dir, GATES[8]);
    for args in [&["drive", "clean"][..], &["drive", "clean", "--json"][..]] {
        let run = ok(&dir, args);
        assert!(!run.stdout.contains("not sent"), "{}", run.stdout);
        assert!(!run.stdout.contains("\"sent\""), "{}", run.stdout);
    }
}
