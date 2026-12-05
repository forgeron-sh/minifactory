//! MIS-0194: a decision says what it gains, what it risks and how big it is, and the
//! delta it carries is applied when it is accepted (DEC-0068).

use crate::common::*;

const FEATURE: &str = r#"{"entry":"feature","id":"FEAT-0003","name":"Count words","outcome":"wc-lite prints the words of a file","status":"proposed"}"#;
const CHANGED: &str = r#"{"entry":"feature","id":"FEAT-0003","name":"Count words","outcome":"wc-lite prints words and lines","status":"proposed"}"#;

fn template<'a>(extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec![
        "decision",
        "propose",
        "--title",
        "Words",
        "--body",
        "why",
        "--kind",
        "product",
        "--decided",
        "Count words",
        "--gain",
        "Counts agree",
        "--risk",
        "Slower",
        "--size",
        "S",
        "--review-if",
        "Users count bytes",
        "--from",
        "the human",
    ];
    args.extend_from_slice(extra);
    args
}

#[test]
fn a_template_given_in_part_names_what_is_missing() {
    let repo = Repo::new();
    let run = repo.run(&[
        "decision", "propose", "--title", "T", "--body", "b", "--kind", "product",
    ]);
    assert_eq!(run.code, 1, "{}", run.stderr);
    for option in [
        "--decided",
        "--gain",
        "--risk",
        "--size",
        "--review-if",
        "--from",
    ] {
        assert!(run.stderr.contains(option), "{option}: {}", run.stderr);
    }
}

#[test]
fn a_size_outside_xs_to_xl_is_refused() {
    let repo = Repo::new();
    let mut args = template(&[]);
    let at = args.iter().position(|arg| *arg == "S").unwrap();
    args[at] = "XXL";
    let run = repo.run(&args);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(run.stderr.contains("XXL"), "{}", run.stderr);
}

#[test]
fn a_delta_without_a_template_is_refused() {
    let repo = Repo::new();
    let run = repo.run(&[
        "decision", "propose", "--title", "T", "--body", "b", "--add", FEATURE,
    ]);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(run.stderr.contains("template"), "{}", run.stderr);
}

#[test]
fn accepting_applies_the_delta_and_a_stale_draft_returns_to_draft() {
    let repo = Repo::new();
    assert_eq!(repo.run(&template(&["--add", FEATURE])).code, 0);
    assert_eq!(repo.run(&["decision", "accept", "DEC-0001"]).code, 0);
    let product = repo.run(&["show", "PRD-0001", "--json"]);
    assert_eq!(product.code, 0, "{}", product.stderr);
    assert!(product.stdout.contains("FEAT-0003"), "{}", product.stdout);

    // Two drafts on version 1: the first is accepted, the second is sent back.
    for _ in 0..2 {
        let run = repo.run(&template(&["--change", "FEAT-0003", "1", CHANGED]));
        assert_eq!(run.code, 0, "{}", run.stderr);
    }
    assert_eq!(repo.run(&["decision", "accept", "DEC-0002"]).code, 0);
    let stale = repo.run(&["decision", "accept", "DEC-0003"]);
    assert_eq!(stale.code, 1, "{}", stale.stderr);
    assert!(stale.stderr.contains("FEAT-0003"), "{}", stale.stderr);
    assert!(stale.stderr.contains("redraft"), "{}", stale.stderr);
    let shown = repo.run(&["show", "DEC-0003", "--json"]);
    assert!(shown.stdout.contains("draft"), "{}", shown.stdout);

    // Rewritten on the current version, it is proposed again and accepted.
    let redraft = repo.run(&[
        "decision",
        "redraft",
        "DEC-0003",
        "--change",
        "FEAT-0003",
        "2",
        CHANGED,
    ]);
    assert_eq!(redraft.code, 0, "{}", redraft.stderr);
    assert_eq!(repo.run(&["decision", "accept", "DEC-0003"]).code, 0);
}

const LIBRARY: &str = r#"{"entry":"library","id":"LIB-0001","name":"serde","ring":"adopt","reason":"every record is serialized"}"#;

#[test]
fn an_architecture_entry_is_drafted_by_its_tag_and_applied_on_acceptance() {
    let repo = Repo::new();
    let mut args = template(&["--add", LIBRARY]);
    let at = args.iter().position(|arg| *arg == "product").unwrap();
    args[at] = "architecture";
    let run = repo.run(&args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(repo.run(&["decision", "accept", "DEC-0001"]).code, 0);
    let shown = repo.run(&["show", "ARC-0001", "--json"]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(shown.stdout.contains("LIB-0001"), "{}", shown.stdout);
}
