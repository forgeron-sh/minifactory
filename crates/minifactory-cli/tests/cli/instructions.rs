//! `minifactory instructions <role>`: the embedded text of one agent role.

use crate::common::{minifactory, run};

const AUTHOR: &str = include_str!("../../instructions/author.md");
const CODER: &str = include_str!("../../instructions/coder.md");
const REVIEWER: &str = include_str!("../../instructions/reviewer.md");
const FIXER: &str = include_str!("../../instructions/fixer.md");
const TRIAGE: &str = include_str!("../../instructions/triage.md");

const ROLES: [(&str, &str); 5] = [
    ("author", AUTHOR),
    ("coder", CODER),
    ("reviewer", REVIEWER),
    ("fixer", FIXER),
    ("triage", TRIAGE),
];

/// A directory that is not a git repository.
fn outside() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

#[test]
fn each_agent_role_prints_its_file_outside_a_repository() {
    let dir = outside();
    for (role, text) in ROLES {
        let result = run(dir.path(), &["instructions", role]);
        assert_eq!(result.code, 0, "{role}: {}", result.stderr);
        assert_eq!(result.stdout, text, "{role}");
        assert_eq!(result.stderr, "", "{role}");
    }
}

#[test]
fn a_malformed_role_marker_does_not_stop_a_read_command() {
    let dir = outside();
    for (role, text) in ROLES {
        let output = minifactory(dir.path())
            .env("MINIFACTORY_ROLE", "Coder")
            .args(["instructions", role])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{role}");
        assert_eq!(String::from_utf8(output.stdout).unwrap(), text, "{role}");
        assert!(output.stderr.is_empty(), "{role}");
    }
}

#[test]
fn human_is_not_an_agent_role() {
    let dir = outside();
    let result = run(dir.path(), &["instructions", "human"]);
    let line = result.assert_one_line_error();
    assert!(line.contains("human"), "{line}");
    assert!(line.contains("not an agent role"), "{line}");
    for role in ["author", "coder", "reviewer", "fixer", "triage"] {
        assert!(line.contains(role), "{line}");
    }
    assert_eq!(result.stdout, "");
}

#[test]
fn an_unknown_or_capitalized_word_prints_nothing() {
    let dir = outside();
    for word in ["robot", "Coder"] {
        let result = run(dir.path(), &["instructions", word]);
        result.assert_usage_error();
        assert_eq!(result.stdout, "", "{word}");
    }
}

#[test]
fn no_role_is_a_usage_error() {
    let dir = outside();
    let result = run(dir.path(), &["instructions"]);
    result.assert_usage_error();
    assert_eq!(result.stdout, "");
}

#[test]
fn json_holds_the_role_and_the_text() {
    let dir = outside();
    for (role, text) in ROLES {
        let result = run(dir.path(), &["instructions", role, "--json"]);
        assert_eq!(result.code, 0, "{role}: {}", result.stderr);
        let value = result.json();
        assert_eq!(value["role"], role);
        assert_eq!(value["text"], text);
    }
}

#[test]
fn the_text_files_end_with_one_newline_and_hold_no_carriage_return() {
    for (role, text) in ROLES {
        assert!(text.ends_with('\n') && !text.ends_with("\n\n"), "{role}");
        assert!(!text.contains('\r'), "{role}");
    }
}

/// NB-0224: a merge round whose two sides cannot both stand asks the human; the reviewer
/// blocks a merge that dropped a side with no answer.
#[test]
fn the_coder_asks_and_the_reviewer_blocks_a_merge_round_that_drops_a_side() {
    let merge = CODER
        .split("## A merge round")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("the coder's merge round section");
    for text in [
        "you do not choose",
        "minifactory question ask",
        "name both missions and both outcomes",
        "put your recommendation first",
        "When both intents can stand together, merge them",
        "MINIFACTORY_ANSWERS",
        "`greet`",
        "fixes/merge-<n>/notes.md",
        "file tools",
    ] {
        assert!(merge.contains(text), "coder: {text}");
    }
    let after = REVIEWER
        .split("## After a merge round")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("the reviewer's merge round section");
    assert!(
        after.contains("without an answer from the human"),
        "{after}"
    );
    assert!(after.contains("blocking finding"), "{after}");
    assert!(after.contains("greet"), "{after}");
}

/// MIS-0250: the coder and the reviewer, and the skills they mirror, name the report
/// section that explains a test removed on purpose.
#[test]
fn the_coder_and_the_reviewer_name_the_tests_removed_section() {
    let skill = |name: &str| {
        let path = format!("{}/../../.claude/skills/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
    };
    for (name, text) in [
        ("coder", CODER.to_owned()),
        ("reviewer", REVIEWER.to_owned()),
        ("implement-mission", skill("implement-mission/SKILL.md")),
        ("write-mission", skill("write-mission/SKILL.md")),
    ] {
        assert!(text.contains("Tests removed"), "{name}");
    }
}

/// MIS-0241: the coder's last step pushes the branch, and nothing is merged or checked
/// locally any more.
#[test]
fn the_coder_ends_with_the_push_of_its_last_done_and_merges_nothing() {
    assert!(
        CODER.contains("the last `minifactory milestone done` pushes"),
        "push"
    );
    assert!(CODER.contains("no local merge"), "no merge");
    assert!(!CODER.contains("You never push"), "old rule");
}

#[test]
fn the_author_is_told_to_answer_a_routed_question_from_the_record_or_say_why_not() {
    for needle in [
        "minifactory question answer",
        "--from-record",
        "--to",
        "minifactory question decline",
    ] {
        assert!(
            AUTHOR.contains(needle),
            "the author's instructions lack {needle}"
        );
    }
    for (role, text) in ROLES {
        if role != "author" {
            assert!(
                !text.contains("minifactory question decline"),
                "{role} is not routed questions"
            );
        }
    }
}

#[test]
fn the_triage_recommends_with_a_command_and_asks_no_question_for_it() {
    assert!(
        TRIAGE.contains("minifactory ticket recommend"),
        "no command"
    );
    for old in ["Recommend accept for", "Recommend won't do for"] {
        assert!(!TRIAGE.contains(old), "the text still asks: {old}");
    }
    // Five ways to write now: the three of a ticket and the two that stay.
    for way in ["accept", "wontdo", "duplicate"] {
        assert!(
            TRIAGE.contains(&format!("minifactory ticket recommend <ID> {way}")),
            "{way}"
        );
    }
}
