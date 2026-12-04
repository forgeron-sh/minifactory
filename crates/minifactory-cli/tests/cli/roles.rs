//! MIS-0007 milestone 4: who may run which command (DEC-0010). Every test runs the
//! binary with `MINIFACTORY_ROLE` set, as an orchestrated agent session would.

use std::path::Path;

use crate::common::*;

const ROLES: [&str; 4] = ["author", "coder", "reviewer", "fixer"];

/// Runs `args` as `role`, expecting a refusal on one line that names the command and the
/// role, with nothing written.
fn refused_to(repo: &Repo, role: &str, args: &[&str], command: &str) {
    let before = refs(&repo.path);
    let run = run_as(&repo.path, role, args);
    let line = run.assert_one_line_refusal();
    assert!(
        line.contains(&format!("minifactory {command}")),
        "{role} {args:?}: {line}"
    );
    assert!(
        line.contains(&format!("agent:{role}")),
        "{role} {args:?}: {line}"
    );
    assert_eq!(refs(&repo.path), before, "{role} {args:?} wrote something");
}

#[test]
fn every_human_gate_is_refused_to_every_agent_role() {
    let repo = Repo::new();
    // DEC-0001 proposed; DEC-0002 and DEC-0003 accepted; MIS-0001 a draft; MIS-0002 in
    // problem: every gate is one the human could pass right now.
    for title in ["Open", "Old", "New"] {
        step(
            &repo.path,
            &["decision", "propose", "--title", title, "--body", BODY],
        );
    }
    step(&repo.path, &["decision", "accept", "DEC-0002"]);
    step(&repo.path, &["decision", "accept", "DEC-0003"]);
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Gated", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    in_problem(&repo.store(), "In problem");
    // MIS-0003 is ready, so the human may hold it; MIS-0004 is held, so the human may
    // release it.
    for title in ["Holdable", "Held"] {
        let plan = plan_file(&repo.outside(), title, &plan_text(title, &[]));
        step(&repo.path, &["mission", "new", "--from", &plan]);
    }
    step(&repo.path, &["mission", "ready", "MIS-0003"]);
    step(&repo.path, &["mission", "ready", "MIS-0004"]);
    step(
        &repo.path,
        &[
            "mission",
            "hold",
            "MIS-0004",
            "paused",
            "--next",
            "minifactory show",
        ],
    );

    let gates: [(&[&str], &str); 8] = [
        (&["decision", "accept", "DEC-0001"], "decision accept"),
        (&["decision", "reject", "DEC-0001"], "decision reject"),
        (
            &["decision", "supersede", "DEC-0002", "--by", "DEC-0003"],
            "decision supersede",
        ),
        (&["mission", "ready", "MIS-0001"], "mission ready"),
        (
            &["mission", "resolve", "MIS-0002", "done"],
            "mission resolve",
        ),
        (
            &["mission", "resolve", "MIS-0002", "abandoned"],
            "mission resolve",
        ),
        (
            &[
                "mission",
                "hold",
                "MIS-0003",
                "paused",
                "--next",
                "minifactory show",
            ],
            "mission hold",
        ),
        (&["mission", "release", "MIS-0004"], "mission release"),
    ];
    for role in ROLES {
        for (args, command) in gates {
            refused_to(&repo, role, args, command);
            let mut json = args.to_vec();
            json.push("--json");
            let run = run_as(&repo.path, role, &json);
            assert_eq!(run.code, 3);
            assert!(run.json()["error"]["what"].is_string(), "{}", run.stdout);
        }
    }
    // The human passes each of them.
    for (args, _) in [gates[0], gates[2], gates[3], gates[5], gates[6], gates[7]] {
        step(&repo.path, args);
    }
}

#[test]
fn the_coders_commands_are_refused_to_the_other_roles() {
    let repo = Repo::new();
    ready_mission(&repo.path);
    write_file(&repo.path, "tests/a.rs", "");
    commit_tests(&repo.path);
    let start = ["milestone", "start", "MIL-0001"];
    for role in ["author", "reviewer", "fixer"] {
        refused_to(&repo, role, &start, "milestone start");
    }
    step_as(&repo.path, "coder", &start);
    let steps: [(&[&str], &str); 3] = [
        (
            &["milestone", "tests-written", "MIL-0001", "--files", "tests"],
            "milestone tests-written",
        ),
        (
            &[
                "milestone",
                "implementation-done",
                "MIL-0001",
                "--files",
                "tests",
            ],
            "milestone implementation-done",
        ),
        (&["milestone", "done", "MIL-0001"], "milestone done"),
    ];
    for (args, command) in steps {
        for role in ["author", "reviewer", "fixer"] {
            refused_to(&repo, role, args, command);
        }
        step_as(&repo.path, "coder", args);
    }
}

#[test]
fn the_reviewers_and_the_fixers_commands_are_refused_to_the_other_roles() {
    let repo = Repo::new();
    in_review(&repo.path);
    let not_valid = ["review", "not-valid", "MIS-0001", "--finding", "wrong"];
    for role in ["author", "coder", "fixer"] {
        refused_to(&repo, role, &not_valid, "review not-valid");
        refused_to(
            &repo,
            role,
            &["review", "valid", "MIS-0001"],
            "review valid",
        );
    }
    step_as(&repo.path, "reviewer", &not_valid);
    for (args, command) in [
        (["fix", "start", "FIX-0001"], "fix start"),
        (["fix", "done", "FIX-0001"], "fix done"),
    ] {
        for role in ["author", "coder", "reviewer"] {
            refused_to(&repo, role, &args, command);
        }
        step_as(&repo.path, "fixer", &args);
    }
    for role in ["author", "coder", "fixer"] {
        refused_to(
            &repo,
            role,
            &["review", "valid", "MIS-0001"],
            "review valid",
        );
    }
    step_as(&repo.path, "reviewer", &["review", "valid", "MIS-0001"]);
}

#[test]
fn the_human_can_take_every_step() {
    let repo = Repo::new();
    ready_mission(&repo.path);
    write_file(&repo.path, "tests/a.rs", "");
    commit_tests(&repo.path);
    for milestone in ["MIL-0001", "MIL-0002"] {
        step(&repo.path, &["milestone", "start", milestone]);
        step(
            &repo.path,
            &["milestone", "tests-written", milestone, "--files", "tests"],
        );
        step(
            &repo.path,
            &[
                "milestone",
                "implementation-done",
                milestone,
                "--files",
                ".",
            ],
        );
        step(&repo.path, &["milestone", "done", milestone]);
    }
    step(
        &repo.path,
        &["review", "not-valid", "MIS-0001", "--finding", "one"],
    );
    step(&repo.path, &["fix", "start", "FIX-0001"]);
    step(&repo.path, &["fix", "done", "FIX-0001"]);
    step(&repo.path, &["review", "valid", "MIS-0001"]);
    assert_eq!(
        repo.run(&["show", "MIS-0001", "--json"]).json()["state"],
        "done"
    );
}

#[test]
fn a_marker_that_is_not_an_agent_role_passes_no_human_gate() {
    // DEC-0012: a marker that is set must be an agent role; anything else is refused.
    let repo = Repo::new();
    step(
        &repo.path,
        &["decision", "propose", "--title", "Open", "--body", BODY],
    );
    for marker in ["human", "", "orchestrator", "Coder", "agent:coder"] {
        let before = refs(&repo.path);
        let run = run_as(&repo.path, marker, &["decision", "accept", "DEC-0001"]);
        let line = run.assert_one_line_refusal();
        assert!(
            line.contains(&format!("MINIFACTORY_ROLE={marker:?}")),
            "{marker:?}: {line}"
        );
        assert_eq!(refs(&repo.path), before, "{marker:?} wrote something");
    }
    // The human, with no marker, passes it.
    step(&repo.path, &["decision", "accept", "DEC-0001"]);
}

#[test]
fn proposing_and_planning_are_open_to_every_role() {
    let repo = Repo::new();
    for role in ROLES {
        step_as(
            &repo.path,
            role,
            &["decision", "propose", "--title", role, "--body", BODY],
        );
        let plan = plan_file(&repo.outside(), role, &plan_text(role, &[]));
        step_as(&repo.path, role, &["mission", "new", "--from", &plan]);
    }
    let missions = repo
        .run(&["list", "missions", "--state", "draft", "--json"])
        .json_lines();
    assert_eq!(missions.len(), 4);
}

// MIS-0055 (DEC-0032): every commit the store writes names its actor, and `log` prints it.

/// A last paragraph that names `role` as the writer, then the nonce.
fn written_by(dir: &Path, reference: &str, role: &str) {
    let paragraph = last_paragraph(dir, reference);
    assert!(
        paragraph.starts_with(&format!("Written-by: {role}\nNonce: ")),
        "{reference}: {paragraph:?}"
    );
}

#[test]
fn a_decision_proposed_names_its_proposer_and_so_does_its_counter() {
    let repo = Repo::new();
    step_as(
        &repo.path,
        "coder",
        &[
            "decision",
            "propose",
            "--title",
            "By the coder",
            "--body",
            BODY,
        ],
    );
    step(
        &repo.path,
        &[
            "decision",
            "propose",
            "--title",
            "By the human",
            "--body",
            BODY,
        ],
    );
    assert_eq!(actors(&repo.path, "DEC-0001"), ["agent:coder"]);
    assert_eq!(actors(&repo.path, "DEC-0002"), ["human"]);
    // The counter's commit of the first number was the coder's, the second one the human's.
    let counter = "refs/minifactory/counters/decisions";
    written_by(&repo.path, counter, "human");
    written_by(&repo.path, &format!("{counter}~1"), "coder");
}

#[test]
fn the_decision_and_mission_gates_name_the_human() {
    let repo = Repo::new();
    for title in ["Accepted", "Rejected", "Superseded", "Superseding"] {
        step(
            &repo.path,
            &["decision", "propose", "--title", title, "--body", BODY],
        );
    }
    step(&repo.path, &["decision", "accept", "DEC-0001"]);
    step(&repo.path, &["decision", "reject", "DEC-0002"]);
    step(&repo.path, &["decision", "accept", "DEC-0003"]);
    step(&repo.path, &["decision", "accept", "DEC-0004"]);
    step(
        &repo.path,
        &["decision", "supersede", "DEC-0003", "--by", "DEC-0004"],
    );
    for id in ["DEC-0001", "DEC-0002", "DEC-0003"] {
        assert_actor_after(&repo.path, id, 0, "human");
    }
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Gated", &[]));
    step_as(&repo.path, "author", &["mission", "new", "--from", &plan]);
    step(&repo.path, &["mission", "ready", "MIS-0001"]);
    step(
        &repo.path,
        &[
            "mission",
            "hold",
            "MIS-0001",
            "paused",
            "--next",
            "minifactory show",
        ],
    );
    step(&repo.path, &["mission", "release", "MIS-0001"]);
    // Ready, held, released: the author's creation, then three records of the human.
    assert_actor_after(&repo.path, "MIS-0001", 1, "human");
    let other = Repo::new();
    in_problem(&other.store(), "In problem");
    let before = actors(&other.path, "MIS-0001").len();
    step(&other.path, &["mission", "resolve", "MIS-0001", "done"]);
    let after = actors(&other.path, "MIS-0001");
    assert!(after.len() > before, "{after:?}");
    assert_eq!(after.last().unwrap(), "human");
}

#[test]
fn a_mission_planned_by_the_author_names_it_on_every_record_and_counter() {
    let repo = Repo::new();
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Planned", &[]));
    step_as(&repo.path, "author", &["mission", "new", "--from", &plan]);
    for id in ["MIS-0001", "MIL-0001", "MIL-0002", "DRV-0001"] {
        assert_eq!(actors(&repo.path, id), ["agent:author"], "{id}");
    }
    for counter in ["missions", "milestones", "drives"] {
        written_by(
            &repo.path,
            &format!("refs/minifactory/counters/{counter}"),
            "author",
        );
    }
}

#[test]
fn the_coders_milestone_steps_name_the_coder_and_the_human_without_a_marker() {
    let repo = Repo::new();
    ready_mission(&repo.path);
    step(&repo.path, &["milestone", "start", "MIL-0001"]);
    assert_eq!(actors(&repo.path, "MIL-0001").last().unwrap(), "human");
    let coder = Repo::new();
    in_review(&coder.path);
    for milestone in ["MIL-0001", "MIL-0002"] {
        // Created by the human's `mission new`, then four steps of the coder.
        let found = actors(&coder.path, milestone);
        assert_eq!(found.len(), 5, "{found:?}");
        assert_actor_after(&coder.path, milestone, 1, "agent:coder");
    }
    // The last done also requested the review.
    assert_eq!(
        actors(&coder.path, "MIS-0001").last().unwrap(),
        "agent:coder"
    );
}

#[test]
fn the_reviewers_verdicts_and_the_fixers_steps_name_their_role() {
    let repo = Repo::new();
    in_review(&repo.path);
    step_as(
        &repo.path,
        "reviewer",
        &[
            "review",
            "not-valid",
            "MIS-0001",
            "--finding",
            "one",
            "--finding",
            "two",
        ],
    );
    assert_eq!(
        actors(&repo.path, "MIS-0001").last().unwrap(),
        "agent:reviewer"
    );
    for item in ["FIX-0001", "FIX-0002"] {
        assert_eq!(actors(&repo.path, item), ["agent:reviewer"], "{item}");
    }
    fix_all(&repo.path, &["FIX-0001", "FIX-0002"]);
    for item in ["FIX-0001", "FIX-0002"] {
        assert_actor_after(&repo.path, item, 1, "agent:fixer");
    }
    step_as(&repo.path, "reviewer", &["review", "valid", "MIS-0001"]);
    assert_eq!(
        actors(&repo.path, "MIS-0001").last().unwrap(),
        "agent:reviewer"
    );
    let valid = Repo::new();
    in_review(&valid.path);
    step_as(&valid.path, "reviewer", &["review", "valid", "MIS-0001"]);
    assert_eq!(
        actors(&valid.path, "MIS-0001").last().unwrap(),
        "agent:reviewer"
    );
}

#[test]
fn log_ends_each_event_line_with_its_actor() {
    let repo = Repo::new();
    in_review(&repo.path);
    step_as(
        &repo.path,
        "reviewer",
        &["review", "not-valid", "MIS-0001", "--finding", "one"],
    );
    fix_all(&repo.path, &["FIX-0001"]);
    let known = [
        "human",
        "agent:author",
        "agent:coder",
        "agent:reviewer",
        "agent:fixer",
    ];
    for args in [&["log"][..], &["log", "MIS-0001"][..]] {
        let run = repo.run(args);
        let events: Vec<&str> = run
            .stdout
            .lines()
            .filter(|line| line.starts_with("event "))
            .collect();
        assert!(!events.is_empty());
        for line in events {
            let (_, actor) = line.rsplit_once(' ').unwrap();
            assert!(known.contains(&actor), "{line}");
        }
    }
}

// MIS-0095 milestone 3: `sync` is the human's, the author's and the reviewer's; the
// coder's and the fixer's records are sent when their session ends (DEC-0053).

/// A pair where clone `a` has a decision the authority lacks and the authority has one
/// that `a` lacks, so a `sync` of `a` would both fetch and push. The two are of different kinds,
/// so no counter diverges.
fn pair_with_work_on_both_sides() -> Pair {
    let pair = Pair::new();
    for clone in [&pair.a, &pair.b] {
        let init = run(clone, &["init"]);
        assert_eq!(init.code, 0, "{}", init.stderr);
    }
    decision(&minifactory_store::Store::open(&pair.b).unwrap(), "From B");
    let sent = run(&pair.b, &["sync"]);
    assert_eq!(sent.code, 0, "{}", sent.stderr);
    mission(
        &minifactory_store::Store::open(&pair.a).unwrap(),
        "From A",
        1,
    );
    pair
}

#[test]
fn sync_is_refused_to_the_coder_and_the_fixer_with_and_without_an_authority() {
    for role in ["coder", "fixer"] {
        for args in [&["sync"][..], &["sync", "--json"][..]] {
            // With no authority configured the refusal is the same.
            refused_to(&Repo::new(), role, args, "sync");

            let pair = pair_with_work_on_both_sides();
            let (here, there) = (refs(&pair.a), refs(&pair.authority));
            let run = run_as(&pair.a, role, args);
            let line = run.assert_one_line_refusal();
            assert!(line.contains("minifactory sync"), "{role} {args:?}: {line}");
            assert!(line.contains(&format!("agent:{role}")), "{line}");
            assert!(line.contains("the human runs minifactory sync"), "{line}");
            assert_eq!(refs(&pair.a), here, "{role} {args:?} fetched");
            assert_eq!(refs(&pair.authority), there, "{role} {args:?} pushed");
        }
    }
}

#[test]
fn sync_is_open_to_the_author_the_reviewer_and_the_human() {
    for role in [Some("author"), Some("reviewer"), None] {
        let pair = pair_with_work_on_both_sides();
        let run = match role {
            Some(role) => run_as(&pair.a, role, &["sync"]),
            None => crate::common::run(&pair.a, &["sync"]),
        };
        assert_eq!(run.code, 0, "{role:?}: {}", run.stderr);
        assert_eq!(refs(&pair.authority), refs(&pair.a), "{role:?}");
    }
}
