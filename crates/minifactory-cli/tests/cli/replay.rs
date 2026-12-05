//! MIS-0232 milestone 1: `replay` checks a frozen case and asks the server to run it under
//! an instructions version and a model. It never runs a session here (DEC-0110) and writes
//! nothing, so the store is the same after it.

use crate::common::*;

const CASE: &str = r#"name = "fix-round-loop"
kind = "regression"
base = "c6041899"
mission = "Make the round loop stop."

[reference]
tests_pass = true
blocks = 0
"#;

fn refs_and_objects(repo: &Repo) -> (String, String) {
    (
        repo.git(&["for-each-ref", "--format=%(refname) %(objectname)"]),
        repo.git(&["count-objects", "-v"]),
    )
}

fn case_file(repo: &Repo, text: &str) -> String {
    let path = repo.path.join("case.toml");
    std::fs::write(&path, text).expect("the case file is written");
    path.display().to_string()
}

#[test]
fn a_valid_case_is_a_request_the_server_cannot_queue_yet_and_writes_nothing() {
    let repo = Repo::new();
    let case = case_file(&repo, CASE);
    let before = refs_and_objects(&repo);
    let result = repo.run(&[
        "replay",
        &case,
        "--instructions",
        "3.0.0",
        "--model",
        "sonnet",
    ]);
    assert_ne!(result.code, 0);
    assert!(
        result.stderr.contains("queue not available yet"),
        "{}",
        result.stderr
    );
    assert_eq!(refs_and_objects(&repo), before);
}

#[test]
fn an_invalid_case_is_refused_before_anything_is_asked() {
    let repo = Repo::new();
    let case = case_file(&repo, &CASE.replace("c6041899", "main"));
    let result = repo.run(&[
        "replay",
        &case,
        "--instructions",
        "3.0.0",
        "--model",
        "sonnet",
    ]);
    assert_ne!(result.code, 0);
    assert!(result.stderr.contains("main"), "{}", result.stderr);
    assert!(
        !result.stderr.contains("queue not available"),
        "{}",
        result.stderr
    );
}
