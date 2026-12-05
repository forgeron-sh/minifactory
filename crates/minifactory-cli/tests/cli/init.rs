//! MIS-0006 milestone 2: the binary, `init`, and the one-line error.

use crate::common::*;

#[test]
fn init_says_where_it_writes_and_the_server_it_reaches() {
    let repo = Repo::new();
    let run = repo.run(&["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    // The project drive (MIS-0090); then the checks file, not tracked yet; then the rules
    // file, written and not tracked either (MIS-0088).
    assert_eq!(run.stdout.trim_end().lines().count(), 5, "{}", run.stdout);
    assert!(run.stdout.starts_with("init "), "{}", run.stdout);
    let git_dir = std::fs::canonicalize(repo.path.join(".git")).unwrap();
    assert!(
        run.stdout.contains(git_dir.to_str().unwrap()),
        "{}",
        run.stdout
    );
}

#[test]
fn init_is_idempotent() {
    let repo = Repo::new();
    let first = repo.run(&["init"]);
    let config = std::fs::read(repo.path.join(".git/config")).unwrap();
    let second = repo.run(&["init"]);
    assert_eq!(second.code, 0, "{}", second.stderr);
    // The rules file is written once, then kept (MIS-0088), and the project drive is
    // created once, then kept (MIS-0090): the only lines that differ.
    assert_eq!(
        first
            .stdout
            .replace("rules written ", "rules kept ")
            .replace(
                "drive DRV-0001 created project permanent free reviewer everyone project",
                "drive DRV-0001 kept project project"
            ),
        second.stdout
    );
    assert_eq!(
        std::fs::read(repo.path.join(".git/config")).unwrap(),
        config
    );
}

#[test]
fn init_without_a_server_creates_no_drive_and_says_how_to_connect() {
    let repo = Repo::unconnected();
    let run = repo.run(&["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout.lines().any(|line| line.starts_with(
            "note project drive not created: this repository is not a project of a server: run minifactory project add <url>"
        )),
        "{}",
        run.stdout
    );
    assert!(run.stdout.starts_with("init "), "{}", run.stdout);
    let json = repo.run(&["init", "--json"]).json();
    assert!(json["server"].is_null(), "{json}");
    assert!(json["drive"].is_null(), "{json}");
}

#[test]
fn init_prints_one_json_value_with_json() {
    let repo = Repo::new();
    let run = repo.run(&["init", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    assert_eq!(
        value["server"],
        format!("{}/p/{PROJECT}", repo.served.url),
        "{value}"
    );
    assert!(value.get("authority").is_none(), "{value}");
    assert!(value.get("refs").is_none(), "{value}");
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
    let repo = Repo::new();
    let sub = repo.path.join("deep/er");
    std::fs::create_dir_all(&sub).unwrap();
    let run = run(&sub, &["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout.contains("DRV-0001"),
        "the project drive of the repository: {}",
        run.stdout
    );
}

#[test]
fn a_usage_error_is_one_line_and_exit_code_2() {
    let repo = Repo::new();
    for args in [&["frobnicate"][..], &["list"], &["init", "--bogus"]] {
        repo.run(args).assert_usage_error();
    }
    let help = repo.run(&["--help"]);
    assert_eq!(help.code, 0);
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
    // No line about the checks file: the first is `init`, then the drive's, the others are
    // the rules file's.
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
    let bare = Repo::bare();
    let run = run(&bare.path, &["init", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    let object = json.as_object().unwrap();
    assert!(object.contains_key("checks_tracked"), "{json}");
    assert!(json["checks_tracked"].is_null(), "{json}");
    let text = crate::common::run(&bare.path, &["init"]);
    // The `init` line and the project drive's.
    assert_eq!(text.stdout.lines().count(), 2, "{}", text.stdout);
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
        "rule small-debts-on-one-file none\nrule critical-defect-or-risk none\nrule question-left-open none\nsteward every 20 done 0 launch no\n"
    );
}

#[test]
fn the_written_file_shows_the_steward_table_commented_out_after_the_header() {
    let repo = Repo::new();
    repo.run(&["init"]);
    let text = std::fs::read_to_string(repo.path.join(RULES)).unwrap();
    assert!(text.contains("# [steward]\n# every = 20\n"), "{text}");
    let lines: Vec<&str> = text.lines().collect();
    let table = lines
        .iter()
        .position(|line| *line == "# [steward]")
        .unwrap();
    let first_rule = lines.iter().position(|line| *line == "# [[rule]]").unwrap();
    assert!(table < first_rule, "{text}");
    let note = lines[..table]
        .iter()
        .rev()
        .find(|line| line.starts_with("## "))
        .unwrap();
    assert!(
        note.contains("DEC-0051") && note.contains("orchestrate"),
        "{note}"
    );
    assert!(lines[3..table].iter().any(|line| line.contains("DEC-0051")));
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
    let bare = Repo::bare();
    let run = run(&bare.path, &["init", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    assert!(json.as_object().unwrap().contains_key("rules"), "{json}");
    assert!(json["rules"].is_null(), "{json}");
    assert!(!bare.path.join(".minifactory").exists());
    let text = crate::common::run(&bare.path, &["init"]);
    assert!(!text.stdout.contains("rules"), "{}", text.stdout);
}

// MIS-0090 milestone 2: `init` creates the project drive once, or keeps the one there
// (DEC-0052).

const CREATED: &str = "drive DRV-0001 created project permanent free reviewer everyone project";

fn drive_lines(run: &Run) -> Vec<&str> {
    run.stdout
        .lines()
        .filter(|line| line.starts_with("drive "))
        .collect()
}

/// The ids `list drives` gives.
fn drives_listed(dir: &std::path::Path) -> Vec<String> {
    run(dir, &["--json", "list", "drives"])
        .json_lines()
        .iter()
        .map(|row| row["id"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn init_creates_the_project_drive_right_after_its_own_line() {
    let repo = Repo::new();
    let run = repo.run(&["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(lines[0].starts_with("init "), "{}", run.stdout);
    assert_eq!(lines[1], CREATED, "{}", run.stdout);
    assert_eq!(drive_lines(&run), [CREATED]);
    assert_eq!(drives_listed(&repo.path).len(), 1);
    let drive = &repo
        .store()
        .read::<minifactory_model::Drive>(minifactory_model::DriveId::new(1))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(drive.scope, minifactory_model::Scope::Project);
    assert_eq!(drive.name, "project");
    assert_eq!(drive.writers, vec![minifactory_model::Role::Reviewer]);
    assert_eq!(drive.layout, minifactory_model::Layout::Free);
}

#[test]
fn init_json_gives_the_drive_and_a_null_drive_error() {
    let repo = Repo::new();
    let json = repo.run(&["init", "--json"]).json();
    assert_eq!(
        json["drive"],
        serde_json::json!({ "id": "DRV-0001", "state": "created" }),
        "{json}"
    );
    assert!(json["drive_error"].is_null(), "{json}");
    assert!(json.as_object().unwrap().contains_key("drive_error"));
}

#[test]
fn init_in_the_human_form_says_the_drive_was_created_then_kept() {
    let repo = Repo::new();
    let human = run_form(&repo.path, "human", &["init"]);
    let out: Vec<&str> = human.stdout.lines().collect();
    assert!(out[0].starts_with("✓ initialised "), "{}", human.stdout);
    assert!(
        out.contains(&"✓ project drive DRV-0001 created"),
        "{}",
        human.stdout
    );
    let again = run_form(&repo.path, "human", &["init"]);
    assert!(
        again
            .stdout
            .lines()
            .any(|line| line == "  project drive DRV-0001 kept"),
        "{}",
        again.stdout
    );
    assert!(!again.stdout.contains("created"), "{}", again.stdout);
}

#[test]
fn init_run_again_keeps_the_drive_and_creates_no_other() {
    let repo = Repo::new();
    repo.run(&["init"]);
    let run = repo.run(&["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(drive_lines(&run), ["drive DRV-0001 kept project project"]);
    assert_eq!(run.stdout.lines().nth(1), Some(drive_lines(&run)[0]));
    let json = repo.run(&["init", "--json"]).json();
    assert_eq!(
        json["drive"],
        serde_json::json!({ "id": "DRV-0001", "state": "kept" }),
        "{json}"
    );
    assert!(json["drive_error"].is_null(), "{json}");
    assert_eq!(drives_listed(&repo.path).len(), 1);
}

#[test]
fn init_keeps_a_project_drive_of_another_name() {
    // A project drive of another name.
    let notebook = Repo::new();
    notebook.run(&[
        "drive", "create", "--name", "notebook", "--scope", "project", "--layout", "free",
    ]);
    let run = notebook.run(&["init"]);
    assert_eq!(drive_lines(&run), ["drive DRV-0001 kept project notebook"]);
    let json = notebook.run(&["init", "--json"]).json();
    assert_eq!(json["drive"]["state"], "kept", "{json}");
    assert_eq!(json["drive"]["id"], "DRV-0001", "{json}");
    assert_eq!(drives_listed(&notebook.path).len(), 1);
}

#[test]
fn a_bare_repository_gets_its_project_drive() {
    let bare = Repo::bare();
    let run = run(&bare.path, &["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(drive_lines(&run), [CREATED]);
    assert_eq!(
        crate::common::run(&bare.path, &["--json", "list", "drives"])
            .json_lines()
            .len(),
        1
    );
}

// MIS-0090 fix round 1: `init` reports what its fetch flagged, as `sync` does.

const FLAGS: [&str; 3] = ["tampered", "boards", "contents"];
