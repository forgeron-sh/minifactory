//! MIS-0031 milestone 2: `minifactory merge`, through the binary (DEC-0022 to DEC-0024).

use std::path::PathBuf;

use minifactory_model::{Declaration, MissionId, MissionSnapshot};

use crate::common::*;
use crate::drive::{code_commit, folder};

const ROLES: [&str; 4] = ["author", "coder", "reviewer", "fixer"];
const BRANCH: &str = "refs/heads/minifactory/MIS-0001";
const FILE: &str = ".minifactory/checks.toml";

/// One `[[check]]` running `script` through `sh -c`.
fn check(name: &str, script: &str) -> String {
    format!("[[check]]\nname = {name:?}\ncommand = [\"sh\", \"-c\", {script:?}]\n\n")
}

/// A repository with a commit, `checks` committed on the base when given, and MIS-0001
/// with its drive, its worktree and one commit of its own (`work.txt`) on its branch. The
/// mission is `done`, or in `review`.
fn setup_in(checks: Option<&str>, done: bool) -> Repo {
    let repo = Repo::new();
    code_commit(&repo);
    if let Some(text) = checks {
        write_file(&repo.path, FILE, text);
        repo.git(&["add", "-f", FILE]);
        repo.git(&["commit", "-q", "-m", "checks"]);
    }
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Merge", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    let store = repo.store();
    let milestones = store
        .read::<MissionSnapshot>(MissionId::new(1))
        .unwrap()
        .unwrap()
        .snapshot
        .mission
        .milestones;
    to_review(&store, MissionId::new(1), &milestones);
    if done {
        declare(&store, MissionId::new(1), vec![Declaration::Valid]);
    }
    let added = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(added.code, 0, "{}", added.stderr);
    let wt = wt_path(&repo);
    write_file(&wt, "work.txt", "work\n");
    git(&wt, &["add", "work.txt"]);
    git(&wt, &["commit", "-q", "-m", "work"]);
    repo
}

fn setup(checks: &str) -> Repo {
    setup_in(Some(checks), true)
}

fn wt_path(repo: &Repo) -> PathBuf {
    repo.path
        .canonicalize()
        .unwrap()
        .join(".minifactory/worktrees/MIS-0001")
}

fn temp_path(repo: &Repo) -> PathBuf {
    repo.path
        .canonicalize()
        .unwrap()
        .join(".minifactory/worktrees/merge-MIS-0001")
}

fn base_ref(repo: &Repo) -> String {
    format!("refs/heads/{}", base(repo))
}

fn base(repo: &Repo) -> String {
    repo.git(&["symbolic-ref", "--short", "HEAD"])
}

fn tip(repo: &Repo) -> String {
    repo.git(&["rev-parse", &base_ref(repo)])
}

fn passing() -> String {
    check("fine", "echo all good")
}

fn failing() -> String {
    check("boom", "echo first line; echo second line; exit 3")
}

/// What a refused merge must leave alone.
fn state(repo: &Repo) -> (String, String, String) {
    (
        tip(repo),
        repo.git(&["status", "--porcelain"]),
        repo.git(&["worktree", "list", "--porcelain"]),
    )
}

#[test]
fn a_done_mission_with_a_passing_check_is_merged_and_both_worktrees_are_removed() {
    let repo = setup(&passing());
    let before = tip(&repo);
    let branch = repo.git(&["rev-parse", BRANCH]);
    let run = repo.run(&["merge", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let after = tip(&repo);
    assert_ne!(after, before, "the base did not advance");
    assert_eq!(
        repo.git(&["rev-list", "--parents", "-n", "1", &after]),
        format!("{after} {before} {branch}")
    );
    assert_eq!(
        repo.git(&["log", "-1", "--format=%s", &after]),
        format!("Merge MIS-0001 into {}", base(&repo))
    );
    assert_eq!(
        std::fs::read(repo.path.join("work.txt")).unwrap(),
        b"work\n"
    );
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), after);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert!(!temp_path(&repo).exists(), "the temporary worktree is left");
    assert!(!wt_path(&repo).exists(), "the mission's worktree is left");
    assert_eq!(repo.git(&["rev-parse", BRANCH]), branch, "the branch stays");
    assert!(run.stdout.contains(&after), "{}", run.stdout);
    assert!(run.stdout.contains(&base(&repo)), "{}", run.stdout);
    assert!(
        run.stdout.contains("fine") && run.stdout.contains("passed"),
        "{}",
        run.stdout
    );
    assert!(run.stdout.contains("removed"), "{}", run.stdout);
    assert_eq!(run.stderr, "");
}

#[test]
fn a_failing_check_leaves_the_base_and_keeps_the_worktree_and_its_log() {
    let repo = setup(&[passing(), failing()].concat());
    let before = state(&repo);
    let run = repo.run(&["merge", "MIS-0001"]);
    run.assert_one_line_error();
    assert!(run.stderr.contains("boom"), "{}", run.stderr);
    assert!(run.stdout.contains("check fine passed "), "{}", run.stdout);
    assert!(run.stdout.contains("check boom failed "), "{}", run.stdout);
    assert!(
        run.stdout.contains("first line") && run.stdout.contains("second line"),
        "{}",
        run.stdout
    );
    let log = temp_path(&repo).join(".minifactory/checks/boom.log");
    assert!(run.stdout.contains(log.to_str().unwrap()), "{}", run.stdout);
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        "first line\nsecond line\n"
    );
    assert_eq!(tip(&repo), before.0);
    assert_eq!(repo.git(&["status", "--porcelain"]), before.1);
    assert!(wt_path(&repo).is_dir(), "the mission's worktree stays");
}

#[test]
fn a_missing_checks_file_is_refused_and_the_base_is_unchanged() {
    let repo = setup_in(None, true);
    let before = tip(&repo);
    let run = repo.run(&["merge", "MIS-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains(FILE), "{line}");
    assert!(line.contains("git add -f"), "{line}");
    assert_eq!(tip(&repo), before);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert!(!repo.path.join("work.txt").exists());
}

#[test]
fn a_conflict_is_refused_with_its_paths_and_the_base_is_unchanged() {
    let repo = setup(&passing());
    let wt = wt_path(&repo);
    write_file(&wt, "README.md", "from the mission\n");
    git(&wt, &["commit", "-q", "-a", "-m", "mission readme"]);
    write_file(&repo.path, "README.md", "from the base\n");
    repo.git(&["commit", "-q", "-a", "-m", "base readme"]);
    let before = (tip(&repo), repo.git(&["status", "--porcelain"]));
    let run = repo.run(&["merge", "MIS-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("README.md"), "{line}");
    // The temporary worktree, which holds the conflict's evidence, is kept.
    assert!(temp_path(&repo).is_dir());
    assert_eq!((tip(&repo), repo.git(&["status", "--porcelain"])), before);
    assert!(
        std::fs::read_to_string(repo.path.join("README.md"))
            .unwrap()
            .contains("from the base")
    );
}

#[test]
fn an_untracked_file_at_a_path_the_merge_writes_is_refused_and_untouched() {
    let repo = setup(&passing());
    write_file(&repo.path, "work.txt", "mine, not the mission's\n");
    let before = tip(&repo);
    let run = repo.run(&["merge", "MIS-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("work.txt"), "{line}");
    assert_eq!(tip(&repo), before);
    assert_eq!(
        std::fs::read(repo.path.join("work.txt")).unwrap(),
        b"mine, not the mission's\n"
    );
    assert!(wt_path(&repo).is_dir(), "the mission's worktree stays");
}

/// NB-0218: the plan files the guide has the human write at the root do not touch the
/// merge, and they are still there after it.
#[test]
fn two_untracked_plan_files_at_the_root_do_not_stop_the_merge() {
    let repo = setup(&passing());
    write_file(&repo.path, "p1.toml", "plan one\n");
    write_file(&repo.path, "p2.toml", "plan two\n");
    let before = tip(&repo);
    let run = repo.run(&["merge", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_ne!(tip(&repo), before, "the base did not advance");
    assert_eq!(
        std::fs::read(repo.path.join("p1.toml")).unwrap(),
        b"plan one\n"
    );
    assert_eq!(
        std::fs::read(repo.path.join("p2.toml")).unwrap(),
        b"plan two\n"
    );
    assert!(repo.path.join("work.txt").is_file());
    assert_eq!(run.stderr, "");
}

/// NB-0220: what the checks generated in the mission's worktree is build output of a
/// branch that is now in the base.
#[test]
fn an_untracked_generated_file_does_not_keep_the_mission_worktree() {
    let repo = setup(&passing());
    let wt = wt_path(&repo);
    write_file(&wt, "Cargo.lock", "generated\n");
    let run = repo.run(&["merge", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert!(!wt.exists(), "the mission's worktree is left");
    assert_eq!(run.stderr, "", "no warning");
    assert!(run.stdout.contains("removed"), "{}", run.stdout);
}

#[test]
fn a_tracked_uncommitted_change_still_keeps_the_mission_worktree_with_the_warning() {
    let repo = setup(&passing());
    let wt = wt_path(&repo);
    write_file(&wt, "work.txt", "changed after the commit\n");
    write_file(&wt, "Cargo.lock", "generated\n");
    let before = tip(&repo);
    let run = repo.run(&["merge", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_ne!(tip(&repo), before, "the base advanced");
    assert!(wt.is_dir(), "the mission's worktree is kept");
    let warnings: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(warnings.len(), 1, "{:?}", run.stderr);
    assert!(warnings[0].contains("work.txt"), "{}", warnings[0]);
    assert!(!warnings[0].contains("Cargo.lock"), "{}", warnings[0]);
    assert!(run.stdout.contains("kept"), "{}", run.stdout);
}

#[test]
fn a_dirty_base_worktree_with_a_modified_file_is_refused_and_untouched() {
    let repo = setup(&passing());
    write_file(&repo.path, "README.md", "my edit\n");
    let before = tip(&repo);
    let run = repo.run(&["merge", "MIS-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("README.md"), "{line}");
    assert_eq!(tip(&repo), before);
    assert_eq!(
        std::fs::read(repo.path.join("README.md")).unwrap(),
        b"my edit\n"
    );
    assert!(!repo.path.join("work.txt").exists());
}

#[test]
fn a_mission_in_review_is_refused_before_any_git_step() {
    let repo = setup_in(Some(&passing()), false);
    let before = state(&repo);
    let run = repo.run(&["merge", "MIS-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("review"), "{line}");
    assert!(line.contains("MIS-0001"), "{line}");
    assert!(!temp_path(&repo).exists());
    assert_eq!(state(&repo), before);
}

#[test]
fn a_mission_that_does_not_exist_is_refused_before_any_git_step() {
    let repo = setup(&passing());
    let before = state(&repo);
    let run = repo.run(&["merge", "MIS-0099"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0099"), "{line}");
    assert!(!temp_path(&repo).exists());
    assert_eq!(state(&repo), before);
}

#[test]
fn an_agent_role_is_refused_with_nothing_made() {
    let repo = setup(&passing());
    let before = state(&repo);
    for role in ROLES {
        let run = run_as(&repo.path, role, &["merge", "MIS-0001"]);
        let line = run.assert_one_line_refusal();
        assert!(line.contains("minifactory merge"), "{role}: {line}");
        assert!(line.contains(&format!("agent:{role}")), "{role}: {line}");
    }
    assert!(!temp_path(&repo).exists());
    assert_eq!(state(&repo), before);
}

#[test]
fn an_unsaved_drive_file_keeps_the_mission_worktree_with_one_warning() {
    let repo = setup(&passing());
    let wt = wt_path(&repo);
    write_file(
        &folder(&wt, "DRV-0001"),
        "findings/unsaved.md",
        "never saved\n",
    );
    let before = tip(&repo);
    let run = repo.run(&["merge", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_ne!(tip(&repo), before, "the base advanced");
    assert!(repo.path.join("work.txt").is_file());
    assert!(!temp_path(&repo).exists());
    assert!(wt.is_dir(), "the mission's worktree is kept");
    let warnings: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(warnings.len(), 1, "{:?}", run.stderr);
    assert!(warnings[0].contains("DRV-0001"), "{}", warnings[0]);
    assert!(
        warnings[0].contains("never saved"),
        "the reason: {}",
        warnings[0]
    );
    assert!(run.stdout.contains("kept"), "{}", run.stdout);
}

#[test]
fn a_mission_worktree_holding_a_read_only_drive_is_removed_by_the_merge() {
    // Run as root, the read-only drive stops nothing: the test then proves nothing.
    let repo = setup(&passing());
    let wt = wt_path(&repo);
    write_file(&folder(&wt, "DRV-0001"), "findings/a.md", "saved\n");
    step_as(&wt, "coder", &["drive", "save", "DRV-0001"]);
    let restored = step_as(&wt, "reviewer", &["--json", "drive", "restore", "DRV-0001"]);
    assert_eq!(restored.json()["read_only"], true);
    let run = repo.run(&["merge", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert!(!wt.exists(), "the mission's worktree is left");
    assert!(
        run.stdout.contains("worktree MIS-0001 removed"),
        "{}",
        run.stdout
    );
    assert_eq!(run.stderr, "");
}

#[test]
fn an_already_merged_mission_exits_0_and_changes_nothing() {
    let repo = setup(&passing());
    repo.git(&["merge", "-q", "--no-edit", BRANCH]);
    let before = state(&repo);
    let run = repo.run(&["merge", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert!(
        run.stdout.contains("already-merged MIS-0001"),
        "{}",
        run.stdout
    );
    assert_eq!(run.stderr, "");
    assert_eq!(state(&repo), before);
    assert!(!temp_path(&repo).exists());
    assert!(wt_path(&repo).is_dir());
}

#[test]
fn json_of_a_success_gives_the_base_the_commit_the_checks_and_the_removal() {
    let repo = setup(&[passing(), check("second", "true")].concat());
    let run = repo.run(&["merge", "MIS-0001", "--json"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let json = run.json();
    assert_eq!(json["mission"], "MIS-0001");
    assert_eq!(json["base"], base(&repo));
    assert_eq!(json["commit"], tip(&repo));
    let checks = json["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 2, "{json}");
    assert_eq!(checks[0]["name"], "fine");
    assert_eq!(checks[0]["result"], "passed");
    assert_eq!(checks[1]["name"], "second");
    assert_eq!(json["worktree_removed"], true);
}

#[test]
fn json_of_a_failing_check_gives_the_failing_check_and_the_error() {
    let repo = setup(&[passing(), failing()].concat());
    let before = tip(&repo);
    let run = repo.run(&["merge", "MIS-0001", "--json"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let json = run.json();
    assert_eq!(json["mission"], "MIS-0001");
    assert_eq!(json["merged"], false);
    let checks = json["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 2, "{json}");
    assert_eq!(checks[1]["name"], "boom");
    assert_eq!(checks[1]["result"], "failed");
    assert_eq!(checks[1]["code"], 3);
    assert!(
        checks[1]["log"].as_str().unwrap().ends_with("boom.log"),
        "{json}"
    );
    assert!(json["error"].is_object(), "{json}");
    assert_eq!(tip(&repo), before);
}

/// A machine that signs commits with a program that fails must not fail a fixture commit
/// before the code under test runs (NB-0124).
#[test]
fn a_fixture_commit_ignores_a_global_configuration_that_signs() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("gitconfig");
    std::fs::write(
        &config,
        "[commit]\n\tgpgsign = true\n[gpg]\n\tprogram = false\n",
    )
    .unwrap();
    let work = dir.path().join("work");
    std::fs::create_dir(&work).unwrap();
    git(&work, &["init", "-q"]);
    std::fs::write(work.join("a.txt"), "a\n").unwrap();
    git(&work, &["add", "a.txt"]);
    let global = config.to_str().unwrap();
    git_with_env(
        &work,
        &["commit", "-q", "-m", "a"],
        &[("GIT_CONFIG_GLOBAL", global)],
    );
}

/// `minifactory merge MIS-0001` as a child of the test, in the group of the test: a signal
/// sent to its pid alone reaches it and nothing else.
fn merging(repo: &Repo) -> std::process::Child {
    std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .env_remove("MINIFACTORY_SESSION")
        .args(["merge", "MIS-0001"])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap()
}

fn after_an_interrupt(repo: &Repo, before: &str, output: &std::process::Output) -> String {
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_ne!(output.status.code(), Some(0), "{text}");
    assert!(text.contains("interrupted"), "{text}");
    assert!(text.contains("minifactory run MIS-0001"), "{text}");
    assert_eq!(tip(repo), before, "the base moved: {text}");
    assert!(
        temp_path(repo).exists(),
        "the temporary worktree is kept: {text}"
    );
    text
}

#[test]
fn an_interrupt_during_a_check_leaves_the_base_and_says_interrupted() {
    let dir = tempfile::tempdir().unwrap();
    let started = dir.path().join("started");
    let repo = setup(&format!(
        "[[check]]\nname = \"slow\"\ncommand = [\"sh\", \"-c\", \"touch {}; sleep 30\"]\ntimeout_seconds = 60\n",
        started.display()
    ));
    let before = tip(&repo);
    let child = merging(&repo);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !started.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(started.exists(), "the check never started");
    let sent = std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let output = wait_with_deadline(
        child,
        "an_interrupt_during_a_check_leaves_the_base_and_says_interrupted",
        WAIT,
    );
    after_an_interrupt(&repo, &before, &output);
}

#[test]
fn an_interrupt_that_comes_with_a_check_stops_the_next_check_and_the_move() {
    // The check signals the merge as its last act and ends at once, before the merge polls
    // it again; a second check follows it.
    let repo = setup(&format!(
        "{}{}",
        check("signalling", "kill -INT $PPID; exit 0"),
        check("after", "touch ../later-ran")
    ));
    let before = tip(&repo);
    let output = wait_with_deadline(
        merging(&repo),
        "an_interrupt_that_comes_with_a_check_stops_the_next_check_and_the_move",
        WAIT,
    );
    after_an_interrupt(&repo, &before, &output);
    assert!(
        !temp_path(&repo)
            .parent()
            .unwrap()
            .join("later-ran")
            .exists(),
        "a later check started"
    );
}

#[test]
fn an_interrupt_that_comes_with_the_last_check_leaves_the_base_unchanged() {
    // Between the last check and the move of the base: nothing moves.
    let repo = setup(&check("signalling", "kill -INT $PPID; exit 0"));
    let before = tip(&repo);
    let output = wait_with_deadline(
        merging(&repo),
        "an_interrupt_that_comes_with_the_last_check_leaves_the_base_unchanged",
        WAIT,
    );
    after_an_interrupt(&repo, &before, &output);
}

// MIS-0056 milestone 2: the push of the mission branch and of the base.

/// A bare authority as `origin`, set as the repository's authority, whose HEAD names
/// `head`. The branch `head` holds the base as it is now, so it exists on the authority.
fn authority_on(repo: &Repo, head: &str) -> PathBuf {
    let bare = repo.outside().join("authority.git");
    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    repo.git(&["remote", "add", "origin", bare.to_str().unwrap()]);
    let set = repo.run(&["init", "--authority", "origin"]);
    assert_eq!(set.code, 0, "{}", set.stderr);
    repo.git(&[
        "push",
        "-q",
        "origin",
        &format!("{}:refs/heads/{head}", base_ref(repo)),
    ]);
    git(
        &bare,
        &["symbolic-ref", "HEAD", &format!("refs/heads/{head}")],
    );
    bare
}

/// A commit on an unrelated history, as an authority holds one that diverged.
fn foreign_commit(bare: &std::path::Path) -> String {
    let tree = git(bare, &["hash-object", "-t", "tree", "-w", "--stdin"]);
    git(bare, &["commit-tree", &tree, "-m", "another history"])
}

#[test]
fn an_authority_whose_head_is_the_base_gets_the_mission_branch_and_not_the_base() {
    let repo = setup(&passing());
    let bare = authority_on(&repo, &base(&repo));
    let before = tip(&repo);
    let branch = repo.git(&["rev-parse", BRANCH]);
    let run = repo.run(&["merge", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_ne!(tip(&repo), before, "the base moved");
    assert_eq!(git(&bare, &["rev-parse", BRANCH]), branch);
    assert_eq!(git(&bare, &["rev-parse", &base_ref(&repo)]), before);
    let base = base(&repo);
    assert!(
        run.stdout.contains("pushed minifactory/MIS-0001 origin\n"),
        "{}",
        run.stdout
    );
    assert!(
        run.stdout.contains(&format!(
            "unpushed {base} origin it is the default branch; git push origin {base} publishes it\n"
        )),
        "{}",
        run.stdout
    );
    assert_eq!(run.stderr, "");
}

#[test]
fn the_json_of_a_merge_lists_the_branches_the_authority_took() {
    let repo = setup(&passing());
    authority_on(&repo, &base(&repo));
    let json = repo.run(&["merge", "MIS-0001", "--json"]).json();
    assert_eq!(json["merged"], true, "{json}");
    assert_eq!(json["pushed"], serde_json::json!(["minifactory/MIS-0001"]));
}

#[test]
fn a_base_that_is_not_the_default_branch_is_pushed_too() {
    let repo = setup(&passing());
    let bare = authority_on(&repo, "trunk");
    let run = repo.run(&["merge", "MIS-0001", "--json"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let base = base(&repo);
    assert_eq!(
        run.json()["pushed"],
        serde_json::json!(["minifactory/MIS-0001", base])
    );
    assert_eq!(git(&bare, &["rev-parse", &base_ref(&repo)]), tip(&repo));
    assert_ne!(
        git(&bare, &["rev-parse", "refs/heads/trunk"]),
        tip(&repo),
        "the default branch is the human's"
    );
}

#[test]
fn the_text_of_a_pushed_base_says_so() {
    let repo = setup(&passing());
    authority_on(&repo, "trunk");
    let run = repo.run(&["merge", "MIS-0001"]);
    assert!(
        run.stdout
            .contains(&format!("pushed {} origin\n", base(&repo))),
        "{}",
        run.stdout
    );
}

#[test]
fn an_authority_whose_head_names_a_missing_branch_gets_no_base() {
    let repo = setup(&passing());
    let bare = authority_on(&repo, "trunk");
    git(&bare, &["update-ref", "-d", "refs/heads/trunk"]);
    let run = repo.run(&["merge", "MIS-0001", "--json"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(
        run.json()["pushed"],
        serde_json::json!(["minifactory/MIS-0001"])
    );
    assert!(
        bare.join("refs/heads")
            .join(base(&repo))
            .metadata()
            .is_err(),
        "the base was pushed"
    );
}

#[test]
fn the_text_names_a_default_branch_that_cannot_be_read() {
    let repo = setup(&passing());
    let bare = authority_on(&repo, "trunk");
    git(&bare, &["update-ref", "-d", "refs/heads/trunk"]);
    let run = repo.run(&["merge", "MIS-0001"]);
    let base = base(&repo);
    assert!(
        run.stdout.contains(&format!(
            "unpushed {base} origin its default branch cannot be read; git push origin {base} publishes it\n"
        )),
        "{}",
        run.stdout
    );
}

#[test]
fn a_mission_branch_the_authority_refuses_is_one_warning_and_the_merge_stands() {
    let repo = setup(&passing());
    let bare = authority_on(&repo, &base(&repo));
    let other = foreign_commit(&bare);
    git(&bare, &["update-ref", BRANCH, &other]);
    let before = tip(&repo);
    let run = repo.run(&["merge", "MIS-0001", "--json"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let json = run.json();
    assert_eq!(json["merged"], true, "{json}");
    assert_eq!(json["pushed"], serde_json::json!([]));
    assert_ne!(tip(&repo), before);
    assert!(!wt_path(&repo).exists(), "the worktree is removed as today");
    let warnings: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(warnings.len(), 1, "{:?}", run.stderr);
    assert!(
        warnings[0].contains("minifactory/MIS-0001 not pushed to origin:")
            && warnings[0].ends_with("; git push origin minifactory/MIS-0001"),
        "{}",
        warnings[0]
    );
    assert_eq!(git(&bare, &["rev-parse", BRANCH]), other);
}

#[test]
fn an_authority_that_cannot_be_reached_warns_once_for_each_branch() {
    let repo = setup(&passing());
    let missing = repo.outside().join("missing.git");
    repo.git(&["remote", "add", "origin", missing.to_str().unwrap()]);
    let set = repo.run(&["init", "--authority", "origin"]);
    assert_eq!(set.code, 0, "{}", set.stderr);
    let before = tip(&repo);
    let run = repo.run(&["merge", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_ne!(tip(&repo), before);
    let base = base(&repo);
    let warnings: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(warnings.len(), 2, "{:?}", run.stderr);
    assert!(
        warnings[0].ends_with("; git push origin minifactory/MIS-0001"),
        "{}",
        warnings[0]
    );
    assert!(
        warnings[1].ends_with(&format!("; git push origin {base}")),
        "{}",
        warnings[1]
    );
}

#[test]
fn an_authority_that_names_no_remote_warns_and_the_merge_stands() {
    let repo = setup(&passing());
    // `init` refuses a name that is no remote, so the key is set by hand.
    repo.git(&["config", "minifactory.authority", "nowhere"]);
    let run = repo.run(&["merge", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains("git push nowhere minifactory/MIS-0001"),
        "{}",
        run.stderr
    );
}

#[test]
fn without_an_authority_nothing_is_pushed_and_the_json_lists_none() {
    let repo = setup(&passing());
    let run = repo.run(&["merge", "MIS-0001", "--json"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(run.json()["pushed"], serde_json::json!([]));
    assert_eq!(run.stderr, "");
}

#[test]
fn a_merge_run_in_the_mission_worktree_names_the_main_root_as_its_fix() {
    let repo = setup(&passing());
    let before = (tip(&repo), repo.git(&["rev-parse", BRANCH]));
    let run = run(&wt_path(&repo), &["merge", "MIS-0001"]);
    let line = run.assert_one_line_error();
    let main = repo.path.canonicalize().unwrap();
    assert!(
        line.contains(&format!(
            "cd {}, then minifactory run MIS-0001",
            main.display()
        )),
        "{line}"
    );
    assert_eq!((tip(&repo), repo.git(&["rev-parse", BRANCH])), before);
}
