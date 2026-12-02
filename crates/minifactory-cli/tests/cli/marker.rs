//! MIS-0013: a role marker that is set but is not exactly an agent role is refused by
//! every command that writes (DEC-0012, DEC-0035), and ignored by the read commands.

use std::path::Path;

use crate::common::*;
use crate::drive::{code_commit, folder};

/// Every command that writes (DEC-0035), with arguments the human could run it with.
const WRITING: [&[&str]; 47] = [
    &["init"],
    &["agents"],
    &["sync"],
    &["checks"],
    &["decision", "propose", "--title", "T", "--body", BODY],
    &["decision", "accept", "DEC-0001"],
    &["decision", "reject", "DEC-0001"],
    &["decision", "supersede", "DEC-0002", "--by", "DEC-0003"],
    &["initiative", "new", "--title", "T", "--goal", "G"],
    &["initiative", "activate", "INI-0001"],
    &["initiative", "done", "INI-0001"],
    &["initiative", "abandon", "INI-0001"],
    &["mission", "new", "--from", "plan.toml"],
    &["mission", "ready", "MIS-0001"],
    &["mission", "resolve", "MIS-0001", "done"],
    &["mission", "hold", "MIS-0001", "why", "--next", "go"],
    &["mission", "release", "MIS-0001"],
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
    &["question", "ask", "why"],
    &["answer", "QST-0001", "yes"],
    &[
        "note", "write", "note", "--title", "T", "--scope", "project",
    ],
    &["note", "claim", "DBT-0001", "--link", "MIL-0001"],
    &["note", "fix", "DBT-0001"],
    &["note", "mitigate", "RSK-0001"],
    &["note", "obsolete", "DBT-0001", "gone"],
    &["note", "archive", "NTE-0001"],
    &["note", "move-to-project", "DBT-0001"],
    &["note", "accept", "RSK-0001"],
    &["note", "acknowledge", "ALR-0001"],
    &["note", "close", "ALR-0001"],
    &["note", "import"],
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
    &["drive", "clean"],
    &["drive", "caps", "DRV-0001", "--bytes", "10"],
    &["run", "MIS-0001", "--launch", "coder", "--lane", "full"],
    &["worktree", "MIS-0001"],
    &["merge", "MIS-0001"],
    &["run", "MIS-0001"],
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
/// naming the value, equal byte for byte to that of `decision accept`, nothing on
/// stdout, and the repository left as it was.
fn refused(repo: &Repo, value: &str, args: &[&str]) {
    let before = state_of(&repo.path);
    let run = run_as(&repo.path, value, args);
    let line = run.assert_one_line_refusal();
    assert!(
        line.contains(&format!("MINIFACTORY_ROLE={value:?}")),
        "{value:?} {args:?}: {line}"
    );
    assert!(
        line.contains("author, coder, reviewer, fixer"),
        "{value:?} {args:?}: {line}"
    );
    let reference = run_as(&repo.path, value, &["decision", "accept", "DEC-0001"]);
    assert_eq!(run.stderr, reference.stderr, "{value:?} {args:?}");
    assert_eq!(run.stdout, "", "{value:?} {args:?}");
    assert_eq!(state_of(&repo.path), before, "{value:?} {args:?} wrote");
}

/// `sync` under a malformed marker, in a repository whose authority holds its refs:
/// neither side moves.
fn sync_refused(value: &str) {
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    step(
        &pair.a,
        &["decision", "propose", "--title", "Open", "--body", BODY],
    );
    step(&pair.a, &["sync"]);
    let authority = Pair::refs(&pair.authority);
    assert!(!authority.is_empty(), "the authority holds no ref");
    let repo_state = state_of(&pair.a);
    let run = run_as(&pair.a, value, &["sync"]);
    let line = run.assert_one_line_refusal();
    assert!(
        line.contains(&format!("MINIFACTORY_ROLE={value:?}")),
        "{value:?}: {line}"
    );
    assert_eq!(Pair::refs(&pair.authority), authority, "sync pushed");
    assert_eq!(state_of(&pair.a), repo_state, "sync wrote");
}

#[test]
fn every_command_that_writes_refuses_a_malformed_marker_and_writes_nothing() {
    let repo = repository();
    for args in WRITING {
        if args == ["sync"] {
            sync_refused("Coder");
        } else {
            refused(&repo, "Coder", args);
        }
    }
}

#[test]
fn decision_propose_refuses_each_malformed_marker() {
    let repo = repository();
    for value in MALFORMED {
        refused(
            &repo,
            value,
            &["decision", "propose", "--title", "T", "--body", BODY],
        );
    }
}

#[test]
fn decision_propose_with_json_prints_the_failure_of_decision_accept() {
    let repo = repository();
    let propose = run_as(
        &repo.path,
        "Coder",
        &[
            "decision", "propose", "--title", "T", "--body", BODY, "--json",
        ],
    );
    let accept = run_as(
        &repo.path,
        "Coder",
        &["decision", "accept", "DEC-0001", "--json"],
    );
    assert_eq!(propose.code, 3, "{}", propose.stderr);
    assert!(!propose.stdout.is_empty());
    assert_eq!(propose.stdout, accept.stdout);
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

/// `args` in `dir` with `marker` set, or unset, and a configuration directory of its own.
fn run_marked(dir: &Path, home: &Path, marker: Option<&str>, args: &[&str]) -> Run {
    let mut command = minifactory(dir);
    command
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("HOME", home);
    if let Some(marker) = marker {
        command.env("MINIFACTORY_ROLE", marker);
    }
    let output = command.args(args).output().unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

#[test]
fn a_read_command_ignores_a_malformed_marker() {
    let repo = repository();
    let home = repo.outside();
    // The read commands that derive no actor (DEC-0035).
    let reads: [&[&str]; 9] = [
        &["list", "missions"],
        &["notes", "--all"],
        &["show", "DEC-0001"],
        &["search", "Marked"],
        &["log"],
        &["show", "MIS-0001"],
        &["status"],
        &["view", "--all"],
        &["agents", "--check"],
    ];
    for args in reads {
        let unset = run_marked(&repo.path, &home, None, args);
        let marked = run_marked(&repo.path, &home, Some("Coder"), args);
        assert_eq!(marked.code, unset.code, "{args:?}: {}", marked.stderr);
        assert_eq!(marked.stdout, unset.stdout, "{args:?}");
        assert_eq!(marked.stderr, unset.stderr, "{args:?}");
        assert!(!marked.stderr.contains("MINIFACTORY_ROLE"), "{args:?}");
    }
    // list missions must itself succeed, so the comparison is not of two refusals.
    assert_eq!(run_marked(&repo.path, &home, None, reads[0]).code, 0);
}

#[test]
fn the_read_commands_that_derive_their_actor_still_refuse_a_malformed_marker() {
    let repo = repository();
    for args in [
        &["notebook", "--all"][..],
        &["diff", "DRV-0001"],
        &["drive", "status", "DRV-0001"],
    ] {
        refused(&repo, "Coder", args);
    }
}

#[test]
fn init_and_agents_pass_with_an_exact_role_and_with_no_marker() {
    let init_with = |marker: Option<&str>| {
        let repo = Repo::new();
        code_commit(&repo);
        let run = run_marked(&repo.path, &repo.outside(), marker, &["init"]);
        assert_eq!(run.code, 0, "{marker:?}: {}", run.stderr);
        // The repository's own path differs between runs.
        run.stdout.replace(repo.path.to_str().unwrap(), "<repo>")
    };
    assert_eq!(init_with(Some("coder")), init_with(None));
    let agents_with = |marker: Option<&str>| {
        let repo = repository();
        let run = run_marked(&repo.path, &repo.outside(), marker, &["agents"]);
        assert_eq!(run.code, 0, "{marker:?}: {}", run.stderr);
        assert!(repo.path.join("AGENTS.md").is_file(), "{marker:?}");
        run.stdout.replace(repo.path.to_str().unwrap(), "<repo>")
    };
    assert_eq!(agents_with(Some("coder")), agents_with(None));
}
