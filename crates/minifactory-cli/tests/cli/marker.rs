//! MIS-0013: a role marker that is set but is not exactly an agent role is refused by
//! every command that derives its actor (DEC-0012), and ignored by the read commands.

use crate::common::*;
use crate::drive::{code_commit, folder};

/// Every command that derives its actor, with arguments the human could run it with.
const DERIVING: [&[&str]; 19] = [
    &["decision", "accept", "DEC-0001"],
    &["decision", "reject", "DEC-0001"],
    &["decision", "supersede", "DEC-0002", "--by", "DEC-0003"],
    &["mission", "ready", "MIS-0001"],
    &["mission", "resolve", "MIS-0001", "done"],
    &["milestone", "start", "MIL-0001"],
    &["milestone", "tests-written", "MIL-0001", "--files", "tests"],
    &[
        "milestone",
        "implementation-done",
        "MIL-0001",
        "--files",
        ".",
    ],
    &["milestone", "done", "MIL-0001"],
    &["review", "valid", "MIS-0001"],
    &["review", "not-valid", "MIS-0001", "--finding", "one"],
    &["fix", "start", "FIX-0001"],
    &["fix", "done", "FIX-0001"],
    &[
        "drive",
        "create",
        "--name",
        "other",
        "--scope",
        "shared",
        "--lifetime",
        "permanent",
        "--layout",
        "free",
    ],
    &["drive", "save", "DRV-0001"],
    &["drive", "restore", "DRV-0001"],
    &["drive", "status", "DRV-0001"],
    &["diff", "DRV-0001"],
    &["run", "MIS-0001", "coder", "--lane", "full"],
];

/// The values DEC-0012 refuses that look most like a marker.
const MALFORMED: [&str; 7] = [
    "",
    "human",
    "human via mcp",
    "Coder",
    " coder",
    "coder ",
    "agent:coder",
];

/// A repository where DEC-0001 is proposed, DEC-0002 and DEC-0003 accepted, MIS-0001 a
/// draft with a test file, and its drive DRV-0001 saved once with a file in its folder.
fn repository() -> Repo {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    for title in ["Open", "Old", "New"] {
        step(
            &repo.path,
            &["decision", "propose", "--title", title, "--body", BODY],
        );
    }
    step(&repo.path, &["decision", "accept", "DEC-0002"]);
    step(&repo.path, &["decision", "accept", "DEC-0003"]);
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Marked", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    write_file(&repo.path, "tests/a.rs", "#[test] fn a() {}\n");
    write_file(&folder(&repo.path, "DRV-0001"), "findings/a.md", "a\n");
    step(&repo.path, &["drive", "save", "DRV-0001"]);
    repo
}

/// Runs `args` with the marker `value`, expecting the refusal of DEC-0012 on one line
/// naming the value, and the repository left as it was.
fn refused(repo: &Repo, value: &str, args: &[&str]) {
    let before = state_of(&repo.path);
    let run = run_as(&repo.path, value, args);
    let line = run.assert_one_line_error();
    assert!(
        line.contains(&format!("MINIFACTORY_ROLE={value:?}")),
        "{value:?} {args:?}: {line}"
    );
    assert!(
        line.contains("author, coder, reviewer, fixer"),
        "{value:?} {args:?}: {line}"
    );
    assert_eq!(state_of(&repo.path), before, "{value:?} {args:?} wrote");
}

#[test]
fn every_command_that_derives_its_actor_refuses_a_malformed_marker_and_writes_nothing() {
    let repo = repository();
    for args in DERIVING {
        refused(&repo, "Coder", args);
    }
}

#[test]
fn decision_accept_refuses_each_malformed_marker() {
    let repo = repository();
    for value in MALFORMED {
        refused(&repo, value, &["decision", "accept", "DEC-0001"]);
    }
}

#[test]
fn with_no_marker_decision_accept_still_passes_as_the_human() {
    let repo = repository();
    step(&repo.path, &["decision", "accept", "DEC-0001"]);
    let shown = repo.run(&["show", "DEC-0001", "--json"]).json();
    assert_eq!(shown["snapshot"]["status"], "accepted", "{shown}");
}

#[test]
fn a_read_command_ignores_a_malformed_marker() {
    let repo = repository();
    let args = ["list", "missions"];
    let unset = repo.run(&args);
    assert_eq!(unset.code, 0, "{}", unset.stderr);
    let marked = run_as(&repo.path, "Coder", &args);
    assert_eq!(marked.code, 0, "{}", marked.stderr);
    assert_eq!(marked.stdout, unset.stdout);
    assert_eq!(marked.stderr, unset.stderr);
}
