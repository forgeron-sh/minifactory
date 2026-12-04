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
    // The project drive (MIS-0090); then the checks file, not tracked yet; then the rules
    // file, written and not tracked either (MIS-0088).
    assert_eq!(run.stdout.trim_end().lines().count(), 5, "{}", run.stdout);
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
    assert_eq!(run.stdout.trim_end().lines().count(), 5, "{}", run.stdout);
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
    let pair = Pair::new();
    let run = run(&pair.authority, &["init", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    let object = json.as_object().unwrap();
    assert!(object.contains_key("checks_tracked"), "{json}");
    assert!(json["checks_tracked"].is_null(), "{json}");
    let text = crate::common::run(&pair.authority, &["init"]);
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
    let pair = Pair::new();
    let run = run(&pair.authority, &["init", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    assert!(json.as_object().unwrap().contains_key("rules"), "{json}");
    assert!(json["rules"].is_null(), "{json}");
    assert!(!pair.authority.join(".minifactory").exists());
    let text = crate::common::run(&pair.authority, &["init"]);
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

/// Writes `reference` in the repository at `dir` as one commit holding `event.json` and
/// `state.json`, with plumbing, as another writer would.
fn write_ref(dir: &std::path::Path, reference: &str, event: &str, state: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let blob = |text: &str| {
        let mut child = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["hash-object", "-w", "--stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    let (event, state) = (blob(event), blob(state));
    let mut child = Command::new("git")
        .arg("-C")
        .arg(dir)
        .arg("mktree")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            format!("100644 blob {event}\tevent.json\n100644 blob {state}\tstate.json\n")
                .as_bytes(),
        )
        .unwrap();
    let tree = String::from_utf8(child.wait_with_output().unwrap().stdout)
        .unwrap()
        .trim()
        .to_owned();
    let commit = git(dir, &["commit-tree", &tree, "-m", "written by a test"]);
    git(dir, &["update-ref", reference, &commit]);
}

#[test]
fn init_creates_the_project_drive_right_after_its_own_line() {
    let repo = Repo::new();
    let run = repo.run(&["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(lines[0].starts_with("init none "), "{}", run.stdout);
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
        serde_json::json!({ "id": "DRV-0001", "state": "created", "sent": null }),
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
    let before = Pair::refs(&repo.path);
    let run = repo.run(&["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(drive_lines(&run), ["drive DRV-0001 kept project project"]);
    assert_eq!(run.stdout.lines().nth(1), Some(drive_lines(&run)[0]));
    let json = repo.run(&["init", "--json"]).json();
    assert_eq!(
        json["drive"],
        serde_json::json!({ "id": "DRV-0001", "state": "kept", "sent": null }),
        "{json}"
    );
    assert!(json["drive_error"].is_null(), "{json}");
    assert_eq!(drives_listed(&repo.path).len(), 1);
    assert_eq!(Pair::refs(&repo.path), before, "nothing was written");
}

#[test]
fn init_keeps_a_drive_stored_as_shared_and_a_project_drive_of_another_name() {
    // Stored as `shared`, the scope of before the four scopes.
    let old = Repo::new();
    let created = old.run(&[
        "drive", "create", "--name", "old", "--scope", "project", "--layout", "free",
    ]);
    assert_eq!(created.code, 0, "{}", created.stderr);
    let reference = "refs/minifactory/drives/DRV-0001";
    let state = old.git(&["show", &format!("{reference}:state.json")]);
    let event = old.git(&["show", &format!("{reference}:event.json")]);
    // The scope as a store of before the four scopes wrote it.
    let as_shared = |text: &str| {
        let changed = text.replace("\"scope\": \"project\"", "\"scope\": \"shared\"");
        assert_ne!(changed, text, "{text}");
        changed
    };
    write_ref(&old.path, reference, &as_shared(&event), &as_shared(&state));
    assert!(
        old.git(&["show", &format!("{reference}:state.json")])
            .contains("shared")
    );
    let run = old.run(&["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(drive_lines(&run), ["drive DRV-0001 kept project old"]);
    assert_eq!(drives_listed(&old.path).len(), 1);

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
    let pair = Pair::new();
    let run = run(&pair.authority, &["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(drive_lines(&run), [CREATED]);
    assert_eq!(
        crate::common::run(&pair.authority, &["--json", "list", "drives"])
            .json_lines()
            .len(),
        1
    );
}

#[test]
fn init_creates_nothing_when_a_drive_ref_cannot_be_read() {
    let repo = Repo::new();
    // DRV-0001 is listed, being a drive's state, but the model refuses it: a project
    // drive that names a session.
    let mut damaged = minifactory_model::Drive::new(
        minifactory_model::DriveId::new(1),
        "project",
        minifactory_model::Scope::Project,
        minifactory_model::Layout::Free,
    );
    damaged.session = Some(minifactory_model::SessionId::new(1));
    let state = serde_json::to_string(&damaged).unwrap();
    let event = serde_json::to_string(&minifactory_store::Record::<
        minifactory_model::Drive,
        minifactory_model::DriveEvent,
    >::Created(damaged))
    .unwrap();
    write_ref(
        &repo.path,
        "refs/minifactory/drives/DRV-0001",
        &event,
        &state,
    );
    let before = Pair::refs(&repo.path);
    let run = repo.run(&["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout
            .lines()
            .any(|line| line.starts_with("note project drive not created: ")),
        "{}",
        run.stdout
    );
    assert!(drive_lines(&run).is_empty(), "{}", run.stdout);
    assert_eq!(Pair::refs(&repo.path), before, "nothing was written");
    let json = repo.run(&["init", "--json"]).json();
    assert!(json["drive"].is_null(), "{json}");
    assert!(json["drive_error"].is_string(), "{json}");
}

// With an authority.

#[test]
fn init_sends_the_drive_and_a_second_clone_keeps_it() {
    let pair = Pair::new();
    let json = run(&pair.a, &["init", "--json"]).json();
    assert_eq!(
        json["drive"],
        serde_json::json!({ "id": "DRV-0001", "state": "created", "sent": true }),
        "{json}"
    );
    let held = Pair::refs(&pair.authority);
    assert!(
        held.iter()
            .any(|line| line.starts_with("refs/minifactory/drives/DRV-0001 ")),
        "{held:?}"
    );
    assert!(
        held.iter()
            .any(|line| line.starts_with("refs/minifactory/counters/drives ")),
        "{held:?}"
    );
    assert_eq!(
        held.len(),
        2,
        "the drive and its counter, nothing else: {held:?}"
    );

    let run = run(&pair.b, &["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(drive_lines(&run), ["drive DRV-0001 kept project project"]);
    assert_eq!(drives_listed(&pair.b).len(), 1);
    let json = crate::common::run(&pair.b, &["init", "--json"]).json();
    assert!(
        json["drive"]["sent"].is_null(),
        "kept sends nothing: {json}"
    );

    for clone in [&pair.a, &pair.b, &pair.a] {
        let sync = crate::common::run(clone, &["sync"]);
        assert_eq!(sync.code, 0, "{}{}", sync.stdout, sync.stderr);
    }
    assert_eq!(Pair::refs(&pair.a), Pair::refs(&pair.b));
}

#[test]
fn an_unreachable_authority_creates_no_drive_and_init_still_exits_0() {
    let repo = Repo::new();
    let missing = repo.outside().join("nowhere.git");
    git(
        &repo.path,
        &["remote", "add", "origin", missing.to_str().unwrap()],
    );
    let run = repo.run(&["init"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let note = run
        .stdout
        .lines()
        .find(|line| line.starts_with("note project drive not created: cannot fetch from origin: "))
        .unwrap_or_else(|| panic!("{}", run.stdout));
    assert!(!note.contains('\n'));
    assert!(drive_lines(&run).is_empty(), "{}", run.stdout);
    let refs = git(&repo.path, &["for-each-ref", "refs/minifactory/"]);
    assert_eq!(refs, "", "no drive, no counter");
    let json = repo.run(&["init", "--json"]).json();
    assert!(json["drive"].is_null(), "{json}");
    assert!(
        json["drive_error"]
            .as_str()
            .unwrap()
            .starts_with("cannot fetch from origin: "),
        "{json}"
    );
    assert_eq!(drives_listed(&repo.path).len(), 0);
    // The next `init`, with the authority back, creates it.
    let pair = Pair::new();
    git(
        &repo.path,
        &[
            "remote",
            "set-url",
            "origin",
            pair.authority.to_str().unwrap(),
        ],
    );
    let again = repo.run(&["init"]);
    assert_eq!(drive_lines(&again), [CREATED], "{}", again.stdout);
}

#[test]
fn a_refused_push_leaves_the_drive_here_and_names_the_sync_that_sends_it() {
    let pair = Pair::new();
    let hook = pair.authority.join("hooks/pre-receive");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(&hook, "#!/bin/sh\necho refused by the test >&2\nexit 1\n").unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let run = run(&pair.a, &["init"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(drive_lines(&run), [CREATED]);
    let note = run
        .stdout
        .lines()
        .find(|line| line.starts_with("note DRV-0001 not sent to origin: "))
        .unwrap_or_else(|| panic!("{}", run.stdout));
    assert!(note.ends_with("; minifactory sync sends it"), "{note}");
    assert_eq!(note.lines().count(), 1);
    assert_eq!(drives_listed(&pair.a).len(), 1, "the drive exists here");
    assert_eq!(Pair::refs(&pair.authority), Vec::<String>::new());
    let human = run_form(&pair.a, "human", &["init"]);
    assert!(
        human
            .stdout
            .lines()
            .any(|line| line == "  project drive DRV-0001 kept"),
        "{}",
        human.stdout
    );

    // The same, as JSON, on a clone that starts again.
    let other = Pair::new();
    let hook = other.authority.join("hooks/pre-receive");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let json = crate::common::run(&other.a, &["init", "--json"]).json();
    assert_eq!(json["drive"]["sent"], false, "{json}");
    assert_eq!(json["drive"]["state"], "created", "{json}");
    assert!(json["drive_error"].is_string(), "{json}");

    // Once the authority takes pushes again, `sync` sends it.
    std::fs::remove_file(&hook).unwrap();
    let sync = crate::common::run(&other.a, &["sync"]);
    assert_eq!(sync.code, 0, "{}{}", sync.stdout, sync.stderr);
    assert!(
        Pair::refs(&other.authority)
            .iter()
            .any(|line| line.starts_with("refs/minifactory/drives/DRV-0001 ")),
    );
}

// MIS-0090 fix round 1: `init` reports what its fetch flagged, as `sync` does.

/// A clone of the pair's authority, named `name`, beside the pair's clones.
fn joining(pair: &Pair, name: &str) -> std::path::PathBuf {
    let parent = pair.a.parent().unwrap();
    git(
        parent,
        &["clone", "-q", pair.authority.to_str().unwrap(), name],
    );
    parent.join(name)
}

/// `write_ref` after `parent`.
fn write_ref_after(dir: &std::path::Path, reference: &str, parent: &str, event: &str, state: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let blob = |text: &str| {
        let mut child = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["hash-object", "-w", "--stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stdout)
            .unwrap()
            .trim()
            .to_owned()
    };
    let (event, state) = (blob(event), blob(state));
    let mut child = Command::new("git")
        .arg("-C")
        .arg(dir)
        .arg("mktree")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            format!("100644 blob {event}\tevent.json\n100644 blob {state}\tstate.json\n")
                .as_bytes(),
        )
        .unwrap();
    let tree = String::from_utf8(child.wait_with_output().unwrap().stdout)
        .unwrap()
        .trim()
        .to_owned();
    let commit = git(
        dir,
        &["commit-tree", &tree, "-p", parent, "-m", "edited by hand"],
    );
    git(dir, &["update-ref", reference, &commit]);
}

const FLAGS: [&str; 3] = ["tampered", "boards", "contents"];

#[test]
fn init_reports_a_tampered_ref_its_fetch_forwarded() {
    use minifactory_model::{Decision, DecisionEvent, DecisionId, DecisionStatus};
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    step(
        &pair.a,
        &["decision", "propose", "--title", "Raced", "--body", BODY],
    );
    step(&pair.a, &["sync"]);
    // By hand in A: DEC-0001 accepted in its history, while state.json says superseded.
    let id = DecisionId::new(1);
    let reference = "refs/minifactory/decisions/DEC-0001";
    let mut superseded = minifactory_store::Store::open(&pair.a)
        .unwrap()
        .read::<Decision>(id)
        .unwrap()
        .unwrap()
        .snapshot;
    superseded.status = DecisionStatus::Superseded;
    let event = serde_json::to_string(
        &minifactory_store::Record::<Decision, DecisionEvent>::Event(DecisionEvent::Accepted {
            decision: id,
        }),
    )
    .unwrap();
    let parent = git(&pair.a, &["rev-parse", reference]);
    write_ref_after(
        &pair.a,
        reference,
        &parent,
        &event,
        &serde_json::to_string(&superseded).unwrap(),
    );
    step(&pair.a, &["sync"]);

    let b = joining(&pair, "b2");
    let run = crate::common::run(&b, &["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let line = run
        .stdout
        .lines()
        .find(|line| line.starts_with(&format!("tampered {reference} ")))
        .unwrap_or_else(|| panic!("{}", run.stdout));
    assert!(
        line.ends_with("; minifactory log DEC-0001 shows its history"),
        "{line}"
    );
    let c = joining(&pair, "c");
    let json = step(&c, &["--json", "init"]).json();
    let tampered = json["tampered"].as_array().unwrap();
    assert_eq!(tampered.len(), 1, "{json}");
    assert_eq!(tampered[0]["reference"], reference);
    assert!(tampered[0]["reason"].is_string());
    let human = run_form(&joining(&pair, "d"), "human", &["init"]);
    assert!(
        human
            .stdout
            .lines()
            .any(|line| line.starts_with("! tampered ")),
        "{}",
        human.stdout
    );
    assert_eq!(run.code, 0);
}

#[test]
fn init_reports_a_board_that_does_not_read_back_yet() {
    use minifactory_model::{Mission, MissionId, MissionSnapshot};
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    // A mission that lists a milestone not written yet: what a clone sees while another is
    // still writing the creation.
    let store = minifactory_store::Store::open(&pair.a).unwrap();
    let id = store.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
    let milestone = store
        .allocate::<minifactory_model::MilestoneId>(HUMAN_ACTOR)
        .unwrap();
    let mut definition = Mission::new(id, "Half created").with_body(BODY);
    definition.milestones.push(milestone);
    store
        .append::<MissionSnapshot>(
            id,
            None,
            &minifactory_store::Record::Created(definition),
            HUMAN_ACTOR,
        )
        .unwrap();
    step(&pair.a, &["sync"]);

    let b = joining(&pair, "b2");
    let run = crate::common::run(&b, &["init"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout
            .lines()
            .any(|line| line.starts_with("board MIS-0001 does not read back yet: ")),
        "{}",
        run.stdout
    );
    let c = joining(&pair, "c");
    let json = step(&c, &["--json", "init"]).json();
    let boards = json["boards"].as_array().unwrap();
    assert_eq!(boards.len(), 1, "{json}");
    assert_eq!(boards[0]["reference"], "refs/minifactory/missions/MIS-0001");
}

#[test]
fn init_with_nothing_flagged_says_nothing_of_it_and_gives_empty_lists() {
    // With an authority (a joining clone included), and without one, and bare.
    let pair = Pair::new();
    let first = run(&pair.a, &["init", "--json"]).json();
    let second = run(&pair.b, &["init", "--json"]).json();
    let alone = Repo::new().run(&["init", "--json"]).json();
    let bare = run(&pair.authority, &["init", "--json"]).json();
    for json in [first, second, alone, bare] {
        for key in FLAGS {
            assert_eq!(json[key], serde_json::json!([]), "{key}: {json}");
        }
    }
    let text = run(&joining(&pair, "e"), &["init"]);
    for line in text.stdout.lines() {
        assert!(
            !["tampered ", "board ", "content "]
                .iter()
                .any(|word| line.starts_with(word)),
            "{line}"
        );
    }
    assert_eq!(text.stdout.trim_end().lines().count(), 5, "{}", text.stdout);
}

#[test]
fn a_failed_fetch_gives_empty_flag_lists() {
    let repo = Repo::new();
    let missing = repo.outside().join("nowhere.git");
    git(
        &repo.path,
        &["remote", "add", "origin", missing.to_str().unwrap()],
    );
    let json = repo.run(&["init", "--json"]).json();
    for key in FLAGS {
        assert_eq!(json[key], serde_json::json!([]), "{key}: {json}");
    }
}
