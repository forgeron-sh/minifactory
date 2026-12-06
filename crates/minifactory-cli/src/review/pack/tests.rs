//! MIS-0198 milestone 1, on scratch repositories: the rules come from the base and a
//! rebase with the same changes is the same diff.

use std::fs;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

use super::*;

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(output.status.success(), "git {args:?}");
    String::from_utf8(output.stdout).expect("utf8")
}

fn commit(dir: &Path, file: &str, text: &str, message: &str) {
    fs::write(dir.join(file), text).expect("write");
    git(dir, &["add", file]);
    git(dir, &["commit", "-q", "-m", message]);
}

fn scratch() -> TempDir {
    let dir = TempDir::new().expect("tempdir");
    git(dir.path(), &["init", "-q"]);
    commit(dir.path(), "CLAUDE.md", "base rules\n", "base");
    commit(dir.path(), "lib.txt", "one\n", "lib");
    fs::create_dir(dir.path().join("work")).expect("dir");
    commit(
        dir.path(),
        "work/DEC-0001.md",
        "base decision\n",
        "decision",
    );
    dir
}

#[test]
fn the_pack_holds_the_rules_from_the_base_even_when_the_branch_changed_them() {
    let dir = scratch();
    git(dir.path(), &["checkout", "-q", "-b", "mission"]);
    commit(
        dir.path(),
        "CLAUDE.md",
        "weakened rules\n",
        "change the rules",
    );
    let paths = vec!["CLAUDE.md".to_owned(), "absent.md".to_owned()];
    let rules = rules_from_base(dir.path(), "main", &paths).expect("rules");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].text, "base rules\n");
    let base = git(dir.path(), &["rev-parse", "main"]);
    assert_eq!(rules[0].read_at, base.trim());
    // The branch itself holds the changed text: the base is what made the difference.
    assert_eq!(
        fs::read_to_string(dir.path().join("CLAUDE.md")).expect("read"),
        "weakened rules\n"
    );
}

#[test]
fn a_rebase_with_the_same_changes_has_the_same_diff_id_and_a_changed_diff_does_not() {
    let dir = scratch();
    git(dir.path(), &["checkout", "-q", "-b", "mission"]);
    commit(dir.path(), "lib.txt", "one\ntwo\n", "work");
    let first = diff_id(dir.path(), "main", "mission").expect("id");

    git(dir.path(), &["checkout", "-q", "main"]);
    commit(dir.path(), "other.txt", "x\n", "main moves");
    git(dir.path(), &["checkout", "-q", "mission"]);
    git(dir.path(), &["rebase", "-q", "main"]);
    let rebased = diff_id(dir.path(), "main", "mission").expect("id");
    assert_eq!(first, rebased);

    commit(dir.path(), "lib.txt", "one\ntwo\nthree\n", "more work");
    let changed = diff_id(dir.path(), "main", "mission").expect("id");
    assert_ne!(first, changed);
}

#[test]
fn the_log_and_the_callers_are_read_from_the_change() {
    let dir = scratch();
    git(dir.path(), &["checkout", "-q", "-b", "mission"]);
    commit(dir.path(), "lib.txt", "fn target()\n", "touch target");
    commit(dir.path(), "user.txt", "call target()\n", "use target");
    assert!(
        log(dir.path(), "main", "mission")
            .expect("log")
            .contains("use target")
    );
    let changed = vec!["lib.txt".to_owned()];
    let callers =
        callers_of(dir.path(), "mission", &["target".to_owned()], &changed).expect("callers");
    assert_eq!(callers.len(), 1);
    assert_eq!(callers[0].path, "user.txt");
    assert_eq!(callers[0].line, 1);
}

#[test]
fn rules_read_from_the_base_make_a_pack_with_a_listed_decision() {
    use minifactory_model::MissionId;
    use minifactory_model::review::{ContextPack, MissionParts, PackInputs};

    let dir = scratch();
    git(dir.path(), &["checkout", "-q", "-b", "mission"]);
    commit(
        dir.path(),
        "work/DEC-0001.md",
        "rewritten decision\n",
        "edit",
    );
    let base = git(dir.path(), &["rev-parse", "main"]).trim().to_owned();
    let paths = vec!["CLAUDE.md".to_owned(), "work/DEC-0001.md".to_owned()];
    let pack = ContextPack::assemble(PackInputs {
        base: base.clone(),
        diff: diff(dir.path(), "main", "mission").expect("diff"),
        log: log(dir.path(), "main", "mission").expect("log"),
        mission: MissionParts {
            id: MissionId::new(1),
            objective: String::new(),
            scope: String::new(),
            checklist: Vec::new(),
            touches: Vec::new(),
            decisions: vec!["DEC-0001".to_owned()],
        },
        rules: rules_from_base(dir.path(), &base, &paths).expect("rules"),
        checks: String::new(),
        callers: Vec::new(),
        earlier: Vec::new(),
        declined: Vec::new(),
        claims: Vec::new(),
    })
    .expect("pack");
    let text = pack.render();
    assert!(text.contains("base decision") && text.contains("base rules"));
    assert!(!text.contains("rewritten decision\n\n## "));
}

#[test]
fn an_unknown_head_is_an_error_not_no_callers() {
    let dir = scratch();
    let found = callers_of(dir.path(), "no-such-rev", &["one".to_owned()], &[]);
    assert!(found.is_err());
}
