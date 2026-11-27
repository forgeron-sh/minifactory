//! MIS-0007 milestone 4: who may run which command (DEC-0010). Every test runs the
//! binary with `MINIFACTORY_ROLE` set, as an orchestrated agent session would.

use crate::common::*;

const ROLES: [&str; 4] = ["author", "coder", "reviewer", "fixer"];

/// Runs `args` as `role`, expecting a refusal on one line that names the command and the
/// role, with nothing written.
fn refused_to(repo: &Repo, role: &str, args: &[&str], command: &str) {
    let before = refs(&repo.path);
    let run = run_as(&repo.path, role, args);
    let line = run.assert_one_line_error();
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
            "minifactory board",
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
                "minifactory board",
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
            assert_eq!(run.code, 1);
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
        let line = run.assert_one_line_error();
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
        .run(&["list", "missions", "--where", "state=draft", "--json"])
        .json();
    assert_eq!(missions["entities"].as_array().unwrap().len(), 4);
}
