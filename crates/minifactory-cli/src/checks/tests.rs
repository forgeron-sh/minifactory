use super::*;

const FILE: &str = ".minifactory/checks.toml";

fn refused(text: &str) -> String {
    let failure = parse(text, FILE).expect_err(text);
    let line = failure.to_string();
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.contains(FILE), "{line}");
    line
}

fn one(name: &str) -> String {
    format!("[[check]]\nname = {name:?}\ncommand = [\"true\"]\n")
}

#[test]
fn three_checks_are_read_in_file_order_with_their_timeouts() {
    let text = r#"
[[check]]
name = "fmt"
command = ["cargo", "fmt", "--all", "--", "--check"]

[[check]]
name = "clippy-2"
command = ["cargo", "clippy"]
timeout_seconds = 600

[[check]]
name = "test"
command = ["sh", "-c", "cargo test && echo ok"]
timeout_seconds = 86400
"#;
    let checks = parse(text, FILE).unwrap();
    let names: Vec<_> = checks.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["fmt", "clippy-2", "test"]);
    assert_eq!(
        checks[0].command,
        ["cargo", "fmt", "--all", "--", "--check"]
    );
    assert_eq!(checks[2].command[0], "sh");
    let timeouts: Vec<_> = checks
        .iter()
        .map(|c| c.timeout_seconds.map(NonZeroU64::get))
        .collect();
    assert_eq!(timeouts, [None, Some(600), Some(86400)]);
}

#[test]
fn a_name_of_forty_characters_is_accepted() {
    let name = format!("a{}", "-".repeat(39));
    assert_eq!(parse(&one(&name), FILE).unwrap()[0].name, name);
    assert!(parse(&one("0"), FILE).is_ok());
}

#[test]
fn an_unknown_key_at_the_top_level_is_refused() {
    let line = refused(&format!("version = 1\n{}", one("a")));
    assert!(line.contains("version"), "{line}");
}

#[test]
fn an_unknown_key_in_a_check_is_refused() {
    let line = refused(&format!("{}cwd = \"x\"\n", one("a")));
    assert!(line.contains("cwd"), "{line}");
}

#[test]
fn a_file_without_a_check_is_refused() {
    refused("");
    refused("# nothing\n");
}

#[test]
fn two_checks_with_one_name_are_refused() {
    let line = refused(&format!("{}{}", one("a"), one("a")));
    assert!(line.contains("\"a\"") || line.contains('a'), "{line}");
    assert!(
        line.contains("twice") || line.contains("duplicate"),
        "{line}"
    );
}

#[test]
fn a_name_outside_the_rule_is_refused() {
    let long = "a".repeat(41);
    for name in [
        "../x",
        "a/b",
        "A",
        "-x",
        "",
        "a b",
        "é",
        "a.b",
        long.as_str(),
    ] {
        let line = refused(&one(name));
        assert!(line.contains("name"), "{name:?}: {line}");
    }
}

#[test]
fn an_empty_command_is_refused() {
    refused("[[check]]\nname = \"a\"\ncommand = []\n");
}

#[test]
fn a_missing_command_or_name_is_refused() {
    refused("[[check]]\nname = \"a\"\n");
    refused("[[check]]\ncommand = [\"true\"]\n");
}

#[test]
fn a_timeout_out_of_range_is_refused() {
    for timeout in ["0", "-1", "86401"] {
        let line = refused(&format!("{}timeout_seconds = {timeout}\n", one("a")));
        assert!(line.contains("timeout_seconds"), "{timeout}: {line}");
    }
}

#[test]
fn text_that_is_not_toml_is_refused() {
    refused("[[check]\nname = ");
}

#[test]
fn a_bad_check_after_good_ones_refuses_the_whole_file() {
    assert!(parse(&format!("{}{}", one("a"), one("../b")), FILE).is_err());
}

#[cfg(unix)]
#[test]
fn a_check_is_not_started_once_the_stop_says_so_and_ends_in_interrupted() {
    let root = tempfile::tempdir().unwrap();
    let checks = [
        Check {
            name: "first".to_owned(),
            command: vec!["true".to_owned()],
            timeout_seconds: None,
        },
        Check {
            name: "second".to_owned(),
            command: vec![
                "touch".to_owned(),
                root.path().join("ran").display().to_string(),
            ],
            timeout_seconds: None,
        },
    ];
    let asked = std::cell::Cell::new(0);
    let stop = || {
        asked.set(asked.get() + 1);
        (asked.get() > 1).then_some(130)
    };
    let outcomes = run_all(root.path(), &checks, Ignored::default(), &stop).unwrap();
    assert_eq!(outcomes.len(), 2, "{outcomes:?}");
    assert_eq!(outcomes[0].verdict, Verdict::Passed);
    assert_eq!(
        outcomes[1].verdict,
        Verdict::Interrupted {
            exited: None,
            code: 130
        }
    );
    assert!(
        !root.path().join("ran").exists(),
        "the second check started"
    );
    assert!(outcomes[1].log.exists(), "its log is made, empty");
}

#[cfg(unix)]
#[test]
fn a_check_whose_wait_fails_after_its_spawn_is_lost_and_the_next_does_not_run() {
    let root = tempfile::tempdir().unwrap();
    let checks = [
        Check {
            name: "first".to_owned(),
            command: vec!["true".to_owned()],
            timeout_seconds: None,
        },
        Check {
            name: "second".to_owned(),
            command: vec![
                "touch".to_owned(),
                root.path().join("ran").display().to_string(),
            ],
            timeout_seconds: None,
        },
    ];
    crate::session::fail_next_poll();
    let outcomes = run_all(root.path(), &checks, Ignored::default(), &|| None).unwrap();
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    assert!(
        matches!(&outcomes[0].verdict, Verdict::Lost(_)),
        "{outcomes:?}"
    );
    assert!(!root.path().join("ran").exists(), "the second check ran");
    let output = report(&outcomes, checks.len());
    let text = output.text();
    assert!(text.contains("check first lost "), "{text}");
    assert!(!text.contains("not started"), "{text}");
    let json: serde_json::Value = serde_json::from_str(&output.json_line()).unwrap();
    assert_eq!(json["checks"][0]["result"], "lost", "{json}");
    assert!(json["checks"][0].get("code").is_none(), "{json}");
    assert_eq!(json["passed"], false);
}

fn json_of(output: &Output) -> serde_json::Value {
    serde_json::from_str(&output.json_line()).unwrap()
}

fn outcome(name: &str, verdict: Verdict) -> Outcome {
    Outcome {
        name: name.to_owned(),
        verdict,
        duration: Duration::ZERO,
        log: PathBuf::from(format!("{name}.log")),
    }
}

#[test]
fn an_interrupted_check_shows_its_own_exit_code_and_the_command_ends_with_the_other() {
    let outcomes = [outcome(
        "a",
        Verdict::Interrupted {
            exited: Some(0),
            code: 130,
        },
    )];
    let output = report(&outcomes, 1);
    let json = json_of(&output);
    assert_eq!(json["checks"][0]["result"], "interrupted", "{json}");
    assert_eq!(json["checks"][0]["code"], 0, "{json}");
    assert_eq!(output.code(), Some(130));
    assert!(
        output.text().starts_with("check a interrupted "),
        "{}",
        output.text()
    );
}

#[test]
fn a_check_stopped_before_it_starts_has_no_code_in_the_report() {
    let outcomes = [outcome(
        "a",
        Verdict::Interrupted {
            exited: None,
            code: 130,
        },
    )];
    let output = report(&outcomes, 1);
    let json = json_of(&output);
    assert_eq!(json["checks"][0]["result"], "interrupted", "{json}");
    assert!(json["checks"][0].get("code").is_none(), "{json}");
    assert_eq!(output.code(), Some(130));
}

#[cfg(unix)]
#[test]
fn a_bad_name_refuses_the_run_before_any_check_runs_or_any_log_is_written() {
    let root = tempfile::tempdir().unwrap();
    let ran = root.path().join("ran");
    let checks = [
        Check {
            name: "first".to_owned(),
            command: vec!["touch".to_owned(), ran.display().to_string()],
            timeout_seconds: None,
        },
        Check {
            name: "../x".to_owned(),
            command: vec!["true".to_owned()],
            timeout_seconds: None,
        },
    ];
    let failure = run_all(root.path(), &checks, Ignored::default(), &|| None).unwrap_err();
    let line = failure.to_string();
    assert!(line.contains("cannot run the checks"), "{line}");
    assert!(line.contains("../x"), "{line}");
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(!ran.exists(), "the first check ran");
    let written: Vec<_> = std::fs::read_dir(root.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert!(written.is_empty(), "{written:?}");
}
