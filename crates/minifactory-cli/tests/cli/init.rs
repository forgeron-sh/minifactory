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
    // The second line is the checks file, not tracked yet.
    assert_eq!(run.stdout.trim_end().lines().count(), 2, "{}", run.stdout);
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
    assert_eq!(first.stdout, second.stdout);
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
    assert_eq!(run.stdout.trim_end().lines().count(), 2, "{}", run.stdout);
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
    assert_eq!(run.stdout.lines().count(), 1, "{}", run.stdout);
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
