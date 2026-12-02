//! MIS-0006 milestone 2: the binary, `init`, and the one-line error.

use crate::common::*;

#[test]
fn init_records_origin_when_it_exists_and_says_where_it_writes() {
    let pair = Pair::new();
    let run = run(&pair.a, &["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        git(&pair.a, &["config", "--get", "minifactory.authority"]),
        "origin"
    );
    // The second line is the checks file, not tracked yet; then the rules file, written
    // and not tracked either (MIS-0088).
    assert_eq!(run.stdout.trim_end().lines().count(), 4, "{}", run.stdout);
    assert!(run.stdout.starts_with("init origin "), "{}", run.stdout);
    assert!(run.stdout.contains("origin"), "{}", run.stdout);
    let git_dir = std::fs::canonicalize(pair.a.join(".git")).unwrap();
    assert!(
        run.stdout.contains(git_dir.to_str().unwrap()),
        "{}",
        run.stdout
    );
}

#[test]
fn init_is_idempotent() {
    let pair = Pair::new();
    let first = run(&pair.a, &["init"]);
    let config = std::fs::read(pair.a.join(".git/config")).unwrap();
    let second = run(&pair.a, &["init"]);
    assert_eq!(second.code, 0, "{}", second.stderr);
    // The rules file is written once, then kept (MIS-0088): the only line that differs.
    assert_eq!(
        first.stdout.replace("rules written ", "rules kept "),
        second.stdout
    );
    assert_eq!(std::fs::read(pair.a.join(".git/config")).unwrap(), config);
    let values = git(&pair.a, &["config", "--get-all", "minifactory.authority"]);
    assert_eq!(values, "origin", "recorded once");

    let third = run(&pair.a, &["init", "--authority", "origin"]);
    assert_eq!(third.code, 0, "{}", third.stderr);
    assert_eq!(std::fs::read(pair.a.join(".git/config")).unwrap(), config);
}

#[test]
fn init_without_origin_records_no_authority_and_says_so() {
    let repo = Repo::new();
    let run = repo.run(&["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout.trim_end().lines().count(), 4, "{}", run.stdout);
    assert!(run.stdout.starts_with("init none "), "{}", run.stdout);
    let config = std::fs::read_to_string(repo.path.join(".git/config")).unwrap();
    assert!(!config.contains("minifactory"), "{config}");
}

#[test]
fn init_records_another_remote_by_name() {
    let pair = Pair::new();
    git(
        &pair.a,
        &[
            "remote",
            "add",
            "upstream",
            pair.authority.to_str().unwrap(),
        ],
    );
    let run = run(&pair.a, &["init", "--authority", "upstream"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        git(&pair.a, &["config", "--get", "minifactory.authority"]),
        "upstream"
    );
    assert!(run.stdout.contains("upstream"), "{}", run.stdout);
}

#[test]
fn init_refuses_a_remote_that_does_not_exist_and_names_those_that_do() {
    let pair = Pair::new();
    git(
        &pair.a,
        &[
            "remote",
            "add",
            "upstream",
            pair.authority.to_str().unwrap(),
        ],
    );
    let config = std::fs::read(pair.a.join(".git/config")).unwrap();
    let run = run(&pair.a, &["init", "--authority", "nowhere"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("nowhere"), "{line}");
    assert!(
        line.contains("origin") && line.contains("upstream"),
        "{line}"
    );
    assert!(line.contains("git remote add"), "the fix is named: {line}");
    assert_eq!(std::fs::read(pair.a.join(".git/config")).unwrap(), config);
}

#[test]
fn init_refuses_a_url_or_a_path_and_says_it_needs_a_remote_name() {
    let pair = Pair::new();
    let config = std::fs::read(pair.a.join(".git/config")).unwrap();
    for authority in [
        pair.authority.to_str().unwrap(),
        "https://example.com/minifactory.git",
        "../authority.git",
        "-x",
    ] {
        let run = run(&pair.a, &["init", "--authority", authority]);
        let line = run.assert_one_line_error();
        assert!(line.contains("remote name"), "{line}");
        assert!(line.contains("git remote add"), "the fix is named: {line}");
    }
    assert_eq!(std::fs::read(pair.a.join(".git/config")).unwrap(), config);
}

#[test]
fn init_prints_one_json_value_with_json() {
    let pair = Pair::new();
    let run = run(&pair.a, &["init", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    assert_eq!(value["authority"], "origin");
    assert_eq!(value["refs"], "refs/minifactory/");

    let repo = Repo::new();
    let value = repo.run(&["init", "--json"]).json();
    assert!(value["authority"].is_null(), "{value}");
}

#[test]
fn outside_a_repository_every_command_fails_on_one_line() {
    let repo = Repo::new();
    let outside = repo.outside();
    for args in [&["init"][..], &["status"], &["list", "missions"]] {
        let run = run(&outside, args);
        let line = run.assert_one_line_error();
        assert!(line.contains("git"), "{line}");
    }
}

#[test]
fn the_repository_is_found_from_a_subdirectory() {
    let pair = Pair::new();
    let sub = pair.a.join("deep/er");
    std::fs::create_dir_all(&sub).unwrap();
    let run = run(&sub, &["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        git(&pair.a, &["config", "--get", "minifactory.authority"]),
        "origin"
    );
}

#[test]
fn a_usage_error_is_one_line_and_exit_code_2() {
    let repo = Repo::new();
    for args in [&["frobnicate"][..], &["list"], &["init", "--authority"]] {
        repo.run(args).assert_usage_error();
    }
    let help = repo.run(&["--help"]);
    assert_eq!(help.code, 0);
}

/// NB-0029: the global config names the same remote, and `init` still records it in the
/// repository's own config, so the repository keeps its authority without that file.
#[test]
fn init_records_the_authority_locally_when_the_global_config_names_it() {
    let pair = Pair::new();
    let home = pair.a.parent().unwrap().join("home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(
        home.join(".gitconfig"),
        "[minifactory]\n\tauthority = origin\n",
    )
    .unwrap();
    let run = minifactory(&pair.a)
        .arg("init")
        .env("HOME", &home)
        .env_remove("XDG_CONFIG_HOME")
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    assert_eq!(
        git(
            &pair.a,
            &["config", "--local", "--get", "minifactory.authority"]
        ),
        "origin"
    );
}

// MIS-0056 milestone 5: `init` says that its exclusion hides the tracked checks file.

const HIDES: &str = "note merge reads .minifactory/checks.toml, which this exclusion hides: once it exists, git add -f .minifactory/checks.toml";

#[test]
fn an_untracked_checks_file_is_named_with_the_command_that_tracks_it() {
    let repo = Repo::new();
    let run = repo.run(&["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout.lines().any(|line| line == HIDES),
        "{}",
        run.stdout
    );
    let json = repo.run(&["init", "--json"]).json();
    assert_eq!(json["checks_tracked"], false, "{json}");
}

#[test]
fn a_tracked_checks_file_adds_no_line_and_the_json_says_true() {
    let repo = Repo::new();
    repo.run(&["init"]);
    write_file(&repo.path, ".minifactory/checks.toml", "");
    repo.git(&["add", "-f", ".minifactory/checks.toml"]);
    let run = repo.run(&["init"]);
    // No line about the checks file: the first is `init`, the others are the rules file's.
    assert!(
        !run.stdout.lines().any(|line| line == HIDES),
        "{}",
        run.stdout
    );
    assert!(!run.stdout.contains("checks.toml"), "{}", run.stdout);
    let json = repo.run(&["init", "--json"]).json();
    assert_eq!(json["checks_tracked"], true, "{json}");
}

#[test]
fn a_repository_with_no_working_tree_gets_no_line_and_null() {
    let pair = Pair::new();
    let run = run(&pair.authority, &["init", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    assert!(json["checks_tracked"].is_null(), "{json}");
    let text = crate::common::run(&pair.authority, &["init"]);
    assert_eq!(text.stdout.lines().count(), 1, "{}", text.stdout);
}

// MIS-0088 milestone 4: `init` writes the example rules, commented out.

const RULES: &str = ".minifactory/rules.toml";

/// The text of the rules file with the `# ` prefix of each line taken off, as a person
/// activating the examples would do.
fn uncommented(text: &str) -> String {
    text.lines()
        .map(|line| line.strip_prefix("# ").unwrap_or(line))
        .map(|line| format!("{line}\n"))
        .collect()
}

#[test]
fn init_writes_the_example_rules_commented_out_and_says_so() {
    let repo = Repo::new();
    let run = repo.run(&["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout
            .lines()
            .any(|line| line == "rules written .minifactory/rules.toml"),
        "{}",
        run.stdout
    );
    let text = std::fs::read_to_string(repo.path.join(RULES)).unwrap();
    assert!(
        text.lines()
            .all(|line| line.is_empty() || line.starts_with('#')),
        "a line is not commented:\n{text}"
    );
    let first = text.lines().next().unwrap();
    assert!(
        first.contains("DEC-0050") || text.lines().nth(1).unwrap().contains("DEC-0050"),
        "{text}"
    );
    assert!(text.contains("examples"), "{text}");
    for name in [
        "small-debts-on-one-file",
        "critical-defect-or-risk",
        "question-left-open",
    ] {
        assert!(
            text.contains(&format!("# name = \"{name}\"")),
            "{name}\n{text}"
        );
    }
    assert_eq!(repo.run(&["init", "--json"]).json()["rules"], "kept");
    let fresh = Repo::new();
    assert_eq!(fresh.run(&["init", "--json"]).json()["rules"], "written");
}

#[test]
fn the_written_rules_do_nothing_until_they_are_uncommented() {
    let repo = Repo::new();
    repo.run(&["init"]);
    let run = repo.run(&["rules", "check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(!run.stdout.contains("rule "), "{}", run.stdout);
}

#[test]
fn the_written_file_without_its_prefixes_passes_rules_check_and_lists_the_three_rules() {
    let repo = Repo::new();
    repo.run(&["init"]);
    let text = std::fs::read_to_string(repo.path.join(RULES)).unwrap();
    write_file(&repo.path, RULES, &uncommented(&text));
    let run = repo.run(&["rules", "check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        run.stdout,
        "rule small-debts-on-one-file none\nrule critical-defect-or-risk none\nrule question-left-open none\n"
    );
}

#[test]
fn a_rules_file_already_there_is_left_byte_for_byte_whatever_it_holds() {
    for content in ["", "not toml at all [[", "[[rule]]\nname = \"mine\"\n"] {
        let repo = Repo::new();
        write_file(&repo.path, RULES, content);
        let run = repo.run(&["init"]);
        assert_eq!(run.code, 0, "{}", run.stderr);
        assert!(
            run.stdout
                .lines()
                .any(|line| line == "rules kept .minifactory/rules.toml"),
            "{}",
            run.stdout
        );
        assert_eq!(
            std::fs::read_to_string(repo.path.join(RULES)).unwrap(),
            content
        );
        assert_eq!(repo.run(&["init", "--json"]).json()["rules"], "kept");
    }
}

#[test]
fn init_run_again_leaves_the_rules_file_it_wrote_and_says_kept() {
    let repo = Repo::new();
    repo.run(&["init"]);
    let first = std::fs::read(repo.path.join(RULES)).unwrap();
    let run = repo.run(&["init"]);
    assert!(
        run.stdout
            .lines()
            .any(|line| line == "rules kept .minifactory/rules.toml"),
        "{}",
        run.stdout
    );
    assert_eq!(std::fs::read(repo.path.join(RULES)).unwrap(), first);
}

#[test]
fn an_untracked_rules_file_is_named_with_the_command_that_tracks_it() {
    let repo = Repo::new();
    let run = repo.run(&["init"]);
    assert!(
        run.stdout
            .lines()
            .any(|line| line.starts_with("note ")
                && line.contains("git add -f .minifactory/rules.toml")),
        "{}",
        run.stdout
    );
    repo.git(&["add", "-f", RULES]);
    let again = repo.run(&["init"]);
    assert!(
        !again.stdout.contains("git add -f .minifactory/rules.toml"),
        "{}",
        again.stdout
    );
}

#[test]
fn a_bare_repository_gets_no_rules_file_and_the_json_says_null() {
    let pair = Pair::new();
    let run = run(&pair.authority, &["init", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.json()["rules"].is_null(), "{}", run.stdout);
    assert!(!pair.authority.join(".minifactory").exists());
    let text = crate::common::run(&pair.authority, &["init"]);
    assert!(!text.stdout.contains("rules"), "{}", text.stdout);
}
