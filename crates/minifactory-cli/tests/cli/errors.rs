//! MIS-0062 milestone 3: a failure in each form of the reader (DEC-0041).

use std::path::Path;

use crate::common::*;

const FIX: &str = "minifactory list decisions, or minifactory sync to fetch it";

/// `show DEC-0099` in the form `form`, with the colour variables as the caller sets them.
fn failing(dir: &Path, form: &str, extra: &[(&str, &str)], args: &[&str]) -> Run {
    let mut command = minifactory(dir);
    // The runner's own TERM (often `dumb` in CI) would turn colour off.
    command
        .env("MINIFACTORY_FORM", form)
        .env_remove("NO_COLOR")
        .env_remove("TERM");
    for (key, value) in extra {
        command.env(key, value);
    }
    let output = command.args(args).output().unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

#[test]
fn the_plain_form_is_the_one_line_of_today() {
    let repo = Repo::new();
    let run = failing(&repo.path, "plain", &[], &["show", "DEC-0099"]);
    assert_eq!(
        run.stderr.trim_end(),
        format!(
            "minifactory: cannot read DEC-0099: it does not exist in this repository; fix: {FIX}"
        )
    );
    assert_eq!(run.stdout, "");
}

#[test]
fn the_human_form_is_the_failure_the_reason_and_the_fix_on_three_lines() {
    let repo = Repo::new();
    let run = failing(
        &repo.path,
        "human",
        &[("NO_COLOR", "1")],
        &["show", "DEC-0099"],
    );
    assert_eq!(run.code, 1);
    assert_eq!(
        run.stderr,
        format!("✗ cannot read DEC-0099\n  it does not exist in this repository\n  → {FIX}\n")
    );
    assert_eq!(run.stdout, "");
}

#[test]
fn the_human_form_paints_the_failure_in_the_danger_colour() {
    let repo = Repo::new();
    let run = failing(&repo.path, "human", &[], &["show", "DEC-0099"]);
    assert!(
        run.stderr
            .starts_with("\u{1b}[31m✗ cannot read DEC-0099\u{1b}[0m\n"),
        "{:?}",
        run.stderr
    );
}

#[test]
fn the_json_form_writes_the_flat_object_on_stderr_and_keeps_stdout_as_before() {
    let repo = Repo::new();
    let run = failing(&repo.path, "plain", &[], &["--json", "show", "DEC-0099"]);
    assert_eq!(run.code, 1);
    let flat: serde_json::Value = serde_json::from_str(run.stderr.trim_end()).unwrap();
    assert_eq!(flat["error"], "cannot read DEC-0099");
    assert_eq!(flat["why"], "it does not exist in this repository");
    assert_eq!(flat["fix"], FIX);
    // As before: the same failure under `error` on stdout, with what, why and fix.
    let nested = run.json();
    assert_eq!(nested["error"]["what"], "cannot read DEC-0099");
    assert_eq!(
        nested["error"]["why"],
        "it does not exist in this repository"
    );
    assert_eq!(nested["error"]["fix"], FIX);
}

#[test]
fn a_usage_error_speaks_to_its_reader_too() {
    let repo = Repo::new();
    let human = failing(
        &repo.path,
        "human",
        &[("NO_COLOR", "1")],
        &["--no-such-option"],
    );
    assert_eq!(human.code, 2);
    assert!(
        human.stderr.starts_with("✗ invalid command line\n  "),
        "{}",
        human.stderr
    );
    assert!(
        human.stderr.ends_with("  → minifactory --help\n"),
        "{}",
        human.stderr
    );
    let plain = failing(&repo.path, "plain", &[], &["--no-such-option"]);
    assert!(
        plain
            .stderr
            .starts_with("minifactory: invalid command line: ")
    );
    assert_eq!(plain.stderr.trim_end().lines().count(), 1);
    let json = failing(&repo.path, "plain", &[], &["--json", "--no-such-option"]);
    let flat: serde_json::Value = serde_json::from_str(json.stderr.trim_end()).unwrap();
    assert_eq!(flat["error"], "invalid command line");
    assert_eq!(flat["fix"], "minifactory --help");
}

#[test]
fn a_refusal_has_the_same_three_parts_in_the_human_form() {
    let repo = Repo::new();
    step(
        &repo.path,
        &["decision", "propose", "--title", "T", "--body", BODY],
    );
    let mut command = minifactory(&repo.path);
    let output = command
        .env("MINIFACTORY_FORM", "human")
        .env("NO_COLOR", "1")
        .env("MINIFACTORY_ROLE", "coder")
        .args(["decision", "accept", "DEC-0001"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3));
    let stderr = String::from_utf8(output.stderr).unwrap();
    let lines: Vec<&str> = stderr.lines().collect();
    assert_eq!(lines.len(), 3, "{stderr}");
    assert!(lines[0].starts_with("✗ cannot run minifactory"), "{stderr}");
    assert!(lines[1].starts_with("  "), "{stderr}");
    assert!(lines[2].starts_with("  → "), "{stderr}");
}
