//! MIS-0124 milestone 2: `minifactory check mission` on a scratch repository whose
//! missions are plain files, as this repository's are (DEC-0001).

use std::path::Path;

use crate::common::*;

const MISSION: &str = r#"+++
id = "MIS-0007"
title = "Scratch"
touches = ["src/**", "tests/**", "Cargo.lock"]
+++

## Milestones

1. **One.** The only one.
"#;

const LOCK: &str = "version = 4\n\n[[package]]\nname = \"scratch\"\nversion = \"0.1.0\"\n";

fn commit(dir: &Path, subject: &str) {
    git(dir, &["add", "-A"]);
    git(
        dir,
        &[
            "-c",
            "user.name=T",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "-m",
            subject,
        ],
    );
}

/// A repository whose `main` holds the mission, a test and the code, and a branch
/// `mission` checked out from it.
fn scratch() -> Repo {
    let repo = Repo::new();
    write_file(
        &repo.path,
        "work/missions/MIS-0007-scratch/mission.md",
        MISSION,
    );
    write_file(&repo.path, "src/lib.rs", "pub fn one() -> u8 {\n    1\n}\n");
    write_file(
        &repo.path,
        "tests/one.rs",
        "#[test]\nfn one_is_one() {\n    assert_eq!(scratch::one(), 1);\n}\n",
    );
    write_file(&repo.path, "Cargo.lock", LOCK);
    commit(&repo.path, "base");
    repo.git(&["branch", "-M", "main"]);
    repo.git(&["checkout", "-q", "-b", "mission"]);
    repo
}

/// The branch done right: the milestone's tests, then its code, then the report.
fn good_branch(repo: &Repo) {
    write_file(
        &repo.path,
        "tests/two.rs",
        "#[test]\nfn two_is_two() {\n    assert_eq!(scratch::two(), 2);\n}\n",
    );
    commit(&repo.path, "MIS-0007 milestone 1 tests: two");
    write_file(
        &repo.path,
        "src/lib.rs",
        "pub fn one() -> u8 {\n    1\n}\n\npub fn two() -> u8 {\n    2\n}\n",
    );
    commit(&repo.path, "MIS-0007 milestone 1: two");
    write_file(
        &repo.path,
        "work/missions/MIS-0007-scratch/report.md",
        "# Report\n\nTwo.\n",
    );
    commit(&repo.path, "MIS-0007: report");
}

fn check(repo: &Repo) -> Run {
    repo.run(&["check", "mission", "MIS-0007", "--base", "main"])
}

/// The lines of a failed check, which exits 1.
fn failed(run: &Run) -> Vec<String> {
    assert_eq!(
        run.code, 1,
        "stdout: {}\nstderr: {}",
        run.stdout, run.stderr
    );
    assert!(!run.stderr.contains("panicked"), "{}", run.stderr);
    run.stdout.lines().map(str::to_owned).collect()
}

#[test]
fn a_branch_that_breaks_no_rule_passes_and_prints_nothing() {
    let repo = scratch();
    good_branch(&repo);
    let run = check(&repo);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "");
    assert_eq!(run.stderr, "");
}

#[test]
fn a_file_outside_touches_is_named() {
    let repo = scratch();
    good_branch(&repo);
    write_file(&repo.path, "docs/notes.md", "Notes.\n");
    commit(&repo.path, "MIS-0007: notes");
    assert_eq!(
        failed(&check(&repo)),
        ["docs/notes.md: changed, and outside the mission's touches"]
    );
}

#[test]
fn a_rename_whose_new_path_is_outside_touches_is_named() {
    let repo = scratch();
    good_branch(&repo);
    std::fs::create_dir(repo.path.join("docs")).unwrap();
    repo.git(&["mv", "tests/one.rs", "docs/one.rs"]);
    commit(&repo.path, "MIS-0007: move");
    let lines = failed(&check(&repo));
    assert!(
        lines.contains(&"docs/one.rs: changed, and outside the mission's touches".to_owned()),
        "{lines:?}"
    );
}

#[test]
fn a_milestone_whose_code_comes_before_its_tests_is_named_and_passes_the_other_way() {
    let repo = scratch();
    write_file(
        &repo.path,
        "src/lib.rs",
        "pub fn one() -> u8 {\n    1\n}\n\npub fn two() -> u8 {\n    2\n}\n",
    );
    commit(&repo.path, "MIS-0007 milestone 1: two");
    let code_first = repo.git(&["rev-parse", "--short", "HEAD"]);
    write_file(
        &repo.path,
        "tests/two.rs",
        "#[test]\nfn two_is_two() {\n    assert_eq!(scratch::two(), 2);\n}\n",
    );
    commit(&repo.path, "MIS-0007 milestone 1 tests: two");
    let lines = failed(&check(&repo));
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("milestone 1: "), "{lines:?}");
    assert!(lines[0].contains(&code_first), "{lines:?}");
    assert!(lines[0].contains("changes code and no test"), "{lines:?}");

    let repo = scratch();
    good_branch(&repo);
    assert_eq!(check(&repo).code, 0);
}

#[test]
fn a_removed_or_ignored_test_is_named() {
    let repo = scratch();
    good_branch(&repo);
    write_file(
        &repo.path,
        "tests/one.rs",
        "#[test]\n#[ignore]\nfn one_is_one() {\n    assert_eq!(scratch::one(), 1);\n}\n",
    );
    commit(&repo.path, "MIS-0007: slow");
    assert_eq!(
        failed(&check(&repo)),
        ["tests/one.rs: the test one_is_one is ignored"]
    );
    repo.git(&["rm", "-q", "tests/one.rs"]);
    commit(&repo.path, "MIS-0007: gone");
    assert_eq!(
        failed(&check(&repo)),
        [
            "tests/one.rs: the test one_is_one is removed, and the report's \"Tests removed\" section does not list it with a reason"
        ]
    );
}

#[test]
fn a_removed_test_the_report_lists_with_a_reason_passes() {
    let repo = scratch();
    good_branch(&repo);
    repo.git(&["rm", "-q", "tests/one.rs"]);
    commit(&repo.path, "MIS-0007: retire one");
    let lines = failed(&check(&repo));
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("tests/one.rs: the test one_is_one"));
    assert!(lines[0].contains("Tests removed"), "{lines:?}");
    write_file(
        &repo.path,
        "work/missions/MIS-0007-scratch/report.md",
        "# Report\n\nTwo.\n\n## Tests removed\n\n- `one_is_one`: `one` is retired.\n",
    );
    commit(&repo.path, "MIS-0007: list the removed test");
    let run = check(&repo);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
}

#[test]
fn an_added_package_needs_its_line_in_the_reports_dependencies() {
    let repo = scratch();
    good_branch(&repo);
    write_file(
        &repo.path,
        "Cargo.lock",
        &format!(
            "{LOCK}\n[[package]]\nname = \"left-pad\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n"
        ),
    );
    commit(&repo.path, "MIS-0007: left-pad");
    assert_eq!(
        failed(&check(&repo)),
        ["Cargo.lock: left-pad is added, and the report's dependencies section does not name it"]
    );
    write_file(
        &repo.path,
        "work/missions/MIS-0007-scratch/report.md",
        "# Report\n\n## Dependencies\n\n- `left-pad`: pads the columns.\n",
    );
    commit(&repo.path, "MIS-0007: report the dependency");
    assert_eq!(check(&repo).code, 0);
}

#[test]
fn a_mission_with_no_folder_or_a_bad_base_is_one_line_naming_it() {
    let repo = scratch();
    good_branch(&repo);
    let run = repo.run(&["check", "mission", "MIS-0008", "--base", "main"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0008"), "{line}");
    assert!(line.contains("work/missions"), "{line}");
    let run = repo.run(&["check", "mission", "MIS-0007", "--base", "nowhere"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("nowhere"), "{line}");
    // Another kind of identifier is a usage error (DEC-0053).
    repo.run(&["check", "mission", "MIL-0001"])
        .assert_usage_error();
}
