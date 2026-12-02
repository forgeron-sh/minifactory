//! MIS-0062 milestones 4 and 5, the commands `forms.rs` leaves: the drive commands, `sync`,
//! `merge`, `worktree`, `checks`, `agents`, `init`, `diff`, `search`, `instructions`,
//! `view --all` without a terminal, `question ask` and `answer`. Each is checked in its
//! plain form and its human form (with `NO_COLOR`, so the layout is compared). Every
//! output is a handful of lines.

use crate::common::*;
use crate::drive::{code_commit, folder};

const CREATE: [&str; 7] = [
    "drive", "create", "--name", "notes", "--scope", "shared", "--layout",
];

/// A repository with `DRV-0001`, a free shared drive named `notes`.
fn drive_repo() -> Repo {
    let repo = Repo::new();
    let mut args = CREATE.to_vec();
    args.push("free");
    step(&repo.path, &args);
    repo
}

fn lines(run: &Run) -> Vec<&str> {
    run.stdout.lines().collect()
}

fn create_args() -> Vec<&'static str> {
    let mut args = CREATE.to_vec();
    args.push("free");
    args
}

// The drive commands.

#[test]
fn drive_create_in_the_plain_form_is_one_line_with_the_name_last() {
    let repo = Repo::new();
    let run = run_form(&repo.path, "plain", &create_args());
    assert_eq!(
        run.stdout,
        "drive DRV-0001 created project permanent free reviewer everyone notes\n"
    );
}

#[test]
fn drive_create_in_the_human_form_names_the_drive_and_its_settings() {
    let repo = Repo::new();
    let run = run_form(&repo.path, "human", &create_args());
    assert_eq!(
        run.stdout,
        "✓ DRV-0001 created  notes\n  project · permanent · free · writers reviewer · readers everyone\n"
    );
}

#[test]
fn drive_save_in_the_plain_form_gives_the_state_the_head_the_files_and_the_bytes() {
    let repo = drive_repo();
    code_commit(&repo);
    repo.run(&["drive", "restore", "DRV-0001"]);
    write_file(&folder(&repo.path, "DRV-0001"), "a.md", "hello");
    let first = run_form(&repo.path, "plain", &["drive", "save", "DRV-0001"]);
    let line = lines(&first)[0].split(' ').collect::<Vec<_>>();
    assert_eq!(first.stdout.lines().count(), 1, "{}", first.stdout);
    assert_eq!(&line[..3], ["drive", "DRV-0001", "saved"]);
    assert_eq!((line[4], line[5]), ("1", "5"), "{line:?}");
    let again = run_form(&repo.path, "plain", &["drive", "save", "DRV-0001"]);
    assert_eq!(
        again.stdout,
        format!("drive DRV-0001 unchanged {} 1 5\n", line[3])
    );
}

#[test]
fn drive_save_in_the_human_form_is_one_check_line() {
    let repo = drive_repo();
    repo.run(&["drive", "restore", "DRV-0001"]);
    write_file(&folder(&repo.path, "DRV-0001"), "a.md", "hello");
    let run = run_form(&repo.path, "human", &["drive", "save", "DRV-0001"]);
    let text = run.stdout.trim_end();
    assert!(
        text.starts_with("✓ DRV-0001 saved  ") && text.ends_with("  1 file · 5 bytes"),
        "{text:?}"
    );
    assert_eq!(run.stdout.lines().count(), 1, "{}", run.stdout);
}

#[test]
fn drive_restore_says_the_head_the_files_the_access_and_the_folder() {
    let repo = drive_repo();
    let plain = run_form(&repo.path, "plain", &["drive", "restore", "DRV-0001"]);
    let folder = folder(&repo.path, "DRV-0001");
    assert_eq!(
        plain.stdout,
        format!(
            "drive DRV-0001 restored none 0 writable {}\n",
            folder.display()
        )
    );
    let human = run_form(&repo.path, "human", &["drive", "restore", "DRV-0001"]);
    assert_eq!(
        human.stdout,
        format!(
            "✓ DRV-0001 restored  nothing  0 files · writable\n  {}\n",
            folder.display()
        )
    );
}

#[test]
fn drive_status_lists_each_changed_path_and_where_the_ref_stands() {
    let repo = drive_repo();
    repo.run(&["drive", "restore", "DRV-0001"]);
    let unchanged = run_form(&repo.path, "plain", &["drive", "status", "DRV-0001"]);
    assert_eq!(
        unchanged.stdout,
        "drive DRV-0001 unchanged\nsince none\nref unmoved\n"
    );
    write_file(&folder(&repo.path, "DRV-0001"), "a.md", "hello");
    let plain = run_form(&repo.path, "plain", &["drive", "status", "DRV-0001"]);
    assert_eq!(
        plain.stdout,
        "drive DRV-0001 changed\nsince none\nref unmoved\nadded a.md\n"
    );
    let human = run_form(&repo.path, "human", &["drive", "status", "DRV-0001"]);
    assert_eq!(
        human.stdout,
        "DRV-0001  changed since nothing\n  added     a.md\n"
    );
}

#[test]
fn drive_caps_prints_the_two_caps() {
    let repo = drive_repo();
    let plain = run_form(
        &repo.path,
        "plain",
        &[
            "drive", "caps", "DRV-0001", "--bytes", "2048", "--files", "7",
        ],
    );
    assert_eq!(plain.stdout, "drive DRV-0001 caps 2048 7\n");
    let human = run_form(
        &repo.path,
        "human",
        &["drive", "caps", "DRV-0001", "--bytes", "4096"],
    );
    assert_eq!(human.stdout, "✓ DRV-0001 caps  4096 bytes · 7 files\n");
}

#[test]
fn drive_clean_says_what_was_skipped_and_when_there_is_nothing() {
    let repo = drive_repo();
    let plain = run_form(&repo.path, "plain", &["drive", "clean"]);
    assert_eq!(plain.code, 0, "{}", plain.stderr);
    assert!(
        plain
            .stdout
            .starts_with("skipped DRV-0001 DRV-0001 is permanent: "),
        "{}",
        plain.stdout
    );
    let human = run_form(&repo.path, "human", &["drive", "clean"]);
    assert!(
        human
            .stdout
            .starts_with("! DRV-0001 skipped  DRV-0001 is permanent: "),
        "{}",
        human.stdout
    );
    let empty = Repo::new();
    let none = run_form(&empty.path, "plain", &["drive", "clean"]);
    assert_eq!(none.stdout, "cleaned none\n", "{}", none.stderr);
    let none = run_form(&empty.path, "human", &["drive", "clean"]);
    assert_eq!(none.stdout, "  no drive to clean\n");
}

// The gates tell the human what sends them.

#[test]
fn a_gate_in_a_repository_with_an_authority_says_it_sent_nothing_in_each_form() {
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    let plain = run_form(&pair.a, "plain", &create_args());
    assert_eq!(
        plain.stdout,
        "drive DRV-0002 created project permanent free reviewer everyone notes\nunsent origin\nnext minifactory sync\n"
    );
    let human = run_form(&pair.a, "human", &create_args());
    assert_eq!(
        human.stdout,
        "✓ DRV-0003 created  notes\n  project · permanent · free · writers reviewer · readers everyone\n  not sent to origin\n  → minifactory sync\n"
    );
}

// `sync`.

#[test]
fn sync_in_the_plain_form_names_each_ref_it_moved_and_the_push() {
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    step(&pair.b, &["init"]);
    step(
        &pair.a,
        &["decision", "propose", "--title", "Sent", "--body", BODY],
    );
    let first = run_form(&pair.a, "plain", &["sync"]);
    assert_eq!(first.stdout, "pushed origin\n");
    let there = run_form(&pair.b, "plain", &["sync"]);
    assert_eq!(
        there.stdout,
        "fetched refs/minifactory/counters/decisions\nfetched refs/minifactory/decisions/DEC-0001\npushed origin\n"
    );
}

#[test]
fn sync_in_the_human_form_marks_what_moved_and_the_push() {
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    step(&pair.b, &["init"]);
    step(
        &pair.a,
        &["decision", "propose", "--title", "Sent", "--body", BODY],
    );
    let first = run_form(&pair.a, "human", &["sync"]);
    assert_eq!(first.stdout, "✓ pushed to origin\n");
    let there = run_form(&pair.b, "human", &["sync"]);
    assert_eq!(
        there.stdout,
        "✓ fetched refs/minifactory/counters/decisions\n✓ fetched refs/minifactory/decisions/DEC-0001\n✓ pushed to origin\n"
    );
}

// `init`.

#[test]
fn init_in_the_plain_form_gives_the_authority_and_where_it_writes() {
    let pair = Pair::new();
    let run = run_form(&pair.a, "plain", &["init"]);
    let git_dir = std::fs::canonicalize(pair.a.join(".git")).unwrap();
    assert_eq!(lines(&run)[0], format!("init origin {}", git_dir.display()));
    assert!(
        lines(&run)[1].starts_with("drive DRV-0001 created project "),
        "{}",
        run.stdout
    );
    assert!(
        lines(&run)[2].starts_with("note merge reads .minifactory/checks.toml"),
        "{}",
        run.stdout
    );
}

#[test]
fn init_in_the_human_form_says_it_is_initialised_and_with_which_remote() {
    let pair = Pair::new();
    let run = run_form(&pair.a, "human", &["init"]);
    let git_dir = std::fs::canonicalize(pair.a.join(".git")).unwrap();
    let out = lines(&run);
    assert_eq!(
        out[0],
        format!("✓ initialised  refs/minifactory/ in {}", git_dir.display())
    );
    assert_eq!(out[1], "  synced with remote origin");
}

// `agents`.

fn one_accepted() -> Repo {
    let repo = Repo::new();
    step(
        &repo.path,
        &["decision", "propose", "--title", "Old", "--body", BODY],
    );
    step(&repo.path, &["decision", "accept", "DEC-0001"]);
    repo
}

#[test]
fn agents_in_each_form_says_it_wrote_and_then_that_the_file_is_current() {
    let repo = one_accepted();
    let plain = run_form(&repo.path, "plain", &["agents"]);
    assert!(
        lines(&plain)[0].starts_with("agents ") && lines(&plain)[0].ends_with("AGENTS.md wrote 1"),
        "{}",
        plain.stdout
    );
    let check = run_form(&repo.path, "plain", &["agents", "--check"]);
    assert!(
        check.stdout.starts_with("agents ") && check.stdout.ends_with("AGENTS.md current 1\n"),
        "{}",
        check.stdout
    );
    let human = run_form(&repo.path, "human", &["agents", "--check"]);
    assert!(
        human.stdout.starts_with("✓ ")
            && human
                .stdout
                .ends_with("AGENTS.md is current  1 accepted decisions\n"),
        "{}",
        human.stdout
    );
    let written = run_form(&repo.path, "human", &["agents"]);
    assert!(
        lines(&written)[0].ends_with("AGENTS.md written  1 accepted decisions"),
        "{}",
        written.stdout
    );
}

// `checks`.

fn checks_repo(script: &str) -> Repo {
    let repo = Repo::new();
    write_file(
        &repo.path,
        ".minifactory/checks.toml",
        &format!("[[check]]\nname = \"unit\"\ncommand = [\"sh\", \"-c\", {script:?}]\n"),
    );
    repo
}

fn without_seconds(line: &str) -> String {
    line.split(' ')
        .filter(|field| !field.ends_with('s') || field.len() < 3 || !field.contains('.'))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn checks_in_the_plain_form_gives_a_check_line_and_the_evidence_of_a_failure() {
    let passing = checks_repo("true");
    let run = run_form(&passing.path, "plain", &["checks"]);
    assert_eq!(without_seconds(lines(&run)[0]), "check unit passed");
    assert_eq!(run.stdout.lines().count(), 1, "{}", run.stdout);
    let failing = checks_repo("echo broke; exit 3");
    let run = run_form(&failing.path, "plain", &["checks"]);
    assert_eq!(run.code, 1, "{}", run.stderr);
    let out = lines(&run);
    assert_eq!(without_seconds(out[0]), "check unit failed code 3");
    assert_eq!(out[1], "output broke");
    assert!(out[2].starts_with("log "), "{out:?}");
}

#[test]
fn checks_in_the_human_form_marks_each_check_and_dims_the_evidence() {
    let passing = checks_repo("true");
    let run = run_form(&passing.path, "human", &["checks"]);
    let line = lines(&run)[0];
    assert!(
        line.starts_with("✓ unit  ") && line.ends_with('s'),
        "{line}"
    );
    let failing = checks_repo("echo broke; exit 3");
    let run = run_form(&failing.path, "human", &["checks"]);
    let out = lines(&run);
    assert!(out[0].starts_with("✗ unit  failed  "), "{out:?}");
    assert!(out[0].ends_with("  code 3"), "{out:?}");
    assert_eq!(out[1], "  broke");
    assert!(out[2].starts_with("  log "), "{out:?}");
}

// `worktree` and `merge`.

fn mission_repo(checks: &str) -> Repo {
    let repo = Repo::new();
    code_commit(&repo);
    write_file(&repo.path, ".minifactory/checks.toml", checks);
    repo.git(&["add", "-f", ".minifactory/checks.toml"]);
    repo.git(&["commit", "-q", "-m", "checks"]);
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Merge", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    let store = repo.store();
    let milestones = store
        .read::<minifactory_model::MissionSnapshot>(minifactory_model::MissionId::new(1))
        .unwrap()
        .unwrap()
        .snapshot
        .mission
        .milestones;
    to_review(&store, minifactory_model::MissionId::new(1), &milestones);
    declare(
        &store,
        minifactory_model::MissionId::new(1),
        vec![minifactory_model::Declaration::Valid],
    );
    repo
}

const PASSING: &str = "[[check]]\nname = \"unit\"\ncommand = [\"true\"]\n";

#[test]
fn worktree_add_and_remove_in_each_form() {
    let repo = mission_repo(PASSING);
    let path = repo
        .path
        .canonicalize()
        .unwrap()
        .join(".minifactory/worktrees/MIS-0001");
    let drive = path.join(".minifactory/drives/DRV-0001");
    let plain = run_form(&repo.path, "plain", &["worktree", "MIS-0001"]);
    assert_eq!(
        plain.stdout,
        format!(
            "worktree MIS-0001 created {}\ndrive DRV-0001 restored {}\n",
            path.display(),
            drive.display()
        )
    );
    let again = run_form(&repo.path, "human", &["worktree", "MIS-0001"]);
    assert_eq!(
        again.stdout,
        format!(
            "✓ MIS-0001 worktree exists\n  {}\n  DRV-0001 kept in {}\n",
            path.display(),
            drive.display()
        )
    );
    let removed = run_form(&repo.path, "plain", &["worktree", "MIS-0001", "--remove"]);
    assert_eq!(
        removed.stdout,
        format!("worktree MIS-0001 removed {}\n", path.display())
    );
    let none = run_form(&repo.path, "human", &["worktree", "MIS-0001", "--remove"]);
    assert_eq!(
        none.stdout,
        format!("✓ MIS-0001 has no worktree\n  {}\n", path.display())
    );
}

fn with_work(repo: &Repo) {
    let added = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(added.code, 0, "{}", added.stderr);
    let wt = repo
        .path
        .canonicalize()
        .unwrap()
        .join(".minifactory/worktrees/MIS-0001");
    write_file(&wt, "work.txt", "work\n");
    git(&wt, &["add", "work.txt"]);
    git(&wt, &["commit", "-q", "-m", "work"]);
}

#[test]
fn merge_in_the_plain_form_gives_the_merge_the_checks_and_the_worktree() {
    let repo = mission_repo(PASSING);
    with_work(&repo);
    let run = run_form(&repo.path, "plain", &["merge", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let out = lines(&run);
    assert!(out[0].starts_with("merged MIS-0001 into "), "{out:?}");
    assert_eq!(without_seconds(out[1]), "check unit passed");
    assert_eq!(out[2], "worktree MIS-0001 removed");
    assert_eq!(out.len(), 3, "{out:?}");
    let again = run_form(&repo.path, "plain", &["merge", "MIS-0001"]);
    assert_eq!(again.stdout, "already-merged MIS-0001\n");
}

#[test]
fn merge_in_the_human_form_is_one_check_line_per_check() {
    let repo = mission_repo(PASSING);
    with_work(&repo);
    let run = run_form(&repo.path, "human", &["merge", "MIS-0001"]);
    let out = lines(&run);
    assert!(out[0].starts_with("✓ merged MIS-0001 into "), "{out:?}");
    assert!(out[1].starts_with("✓ unit  "), "{out:?}");
    assert_eq!(out[2], "  MIS-0001 worktree removed");
    let again = run_form(&repo.path, "human", &["merge", "MIS-0001"]);
    assert_eq!(
        again.stdout,
        "✓ MIS-0001 already merged\n  its branch is in the base, and nothing changed\n"
    );
}

#[test]
fn a_failed_merge_check_has_the_evidence_in_each_form() {
    let repo = mission_repo(
        "[[check]]\nname = \"unit\"\ncommand = [\"sh\", \"-c\", \"echo broke; exit 4\"]\n",
    );
    with_work(&repo);
    let plain = run_form(&repo.path, "plain", &["merge", "MIS-0001"]);
    assert_eq!(plain.code, 1, "{}", plain.stderr);
    let out = lines(&plain);
    assert_eq!(without_seconds(out[0]), "check unit failed code 4");
    assert_eq!(out[1], "output broke");
    assert!(out[2].starts_with("log "), "{out:?}");
    let human = run_form(&repo.path, "human", &["merge", "MIS-0001"]);
    let out = lines(&human);
    assert!(out[0].starts_with("✗ unit  failed  "), "{out:?}");
    assert_eq!(out[1], "  broke");
}

// `diff`.

fn two_saves() -> Repo {
    let repo = drive_repo();
    repo.run(&["drive", "restore", "DRV-0001"]);
    write_file(&folder(&repo.path, "DRV-0001"), "a.md", "one\n");
    step(&repo.path, &["drive", "save", "DRV-0001"]);
    write_file(&folder(&repo.path, "DRV-0001"), "a.md", "two\n");
    step(&repo.path, &["drive", "save", "DRV-0001"]);
    repo
}

#[test]
fn diff_in_the_plain_form_keeps_the_unified_lines_under_keyword_heads() {
    let repo = two_saves();
    let run = run_form(&repo.path, "plain", &["diff", "DRV-0001"]);
    assert_eq!(
        run.stdout,
        "diff DRV-0001 1 2\nfile modified a.md\n@@ -1,1 +1,1 @@\n-one\n+two\n"
    );
    let same = run_form(
        &repo.path,
        "plain",
        &["diff", "DRV-0001", "--from", "2", "--to", "2"],
    );
    assert_eq!(same.stdout, "diff DRV-0001 2 2\nunchanged\n");
}

#[test]
fn diff_in_the_human_form_has_a_heading_and_indented_hunks() {
    let repo = two_saves();
    let run = run_form(&repo.path, "human", &["diff", "DRV-0001"]);
    assert_eq!(
        run.stdout,
        "DRV-0001  SAVE 1 → SAVE 2\n  modified a.md\n  @@ -1,1 +1,1 @@\n    -one\n    +two\n"
    );
}

// `search`.

#[test]
fn search_in_each_form_gives_the_row_and_the_line_that_holds_the_text() {
    let repo = Repo::new();
    step(
        &repo.path,
        &["decision", "propose", "--title", "Open", "--body", BODY],
    );
    let plain = run_form(&repo.path, "plain", &["search", "inbox"]);
    assert_eq!(
        plain.stdout,
        "decision DEC-0001 proposed Open\nhit DEC-0001 body 5 - [ ] inbox\n"
    );
    let human = run_form(&repo.path, "human", &["search", "inbox"]);
    assert_eq!(
        human.stdout,
        "DEC-0001  ◆ proposed  Open\n  body:5  - [ ] inbox\n"
    );
    let none = run_form(&repo.path, "plain", &["search", "absent"]);
    assert_eq!(none.stdout, "matches 0 absent\n");
    let none = run_form(&repo.path, "human", &["search", "absent"]);
    assert_eq!(none.stdout, "  no match for \"absent\"\n");
}

// `instructions`.

#[test]
fn instructions_is_the_same_document_in_every_form() {
    let repo = Repo::new();
    let plain = run_form(&repo.path, "plain", &["instructions", "coder"]);
    let human = run_form(&repo.path, "human", &["instructions", "coder"]);
    assert_eq!(plain.code, 0, "{}", plain.stderr);
    assert_eq!(plain.stdout, human.stdout);
    assert_eq!(
        plain.stdout,
        include_str!("../../instructions/coder.md"),
        "the role's text, as it is"
    );
}

// `view --all` without a terminal.

#[test]
fn view_all_without_a_terminal_has_a_project_line_in_each_form() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("alpha");
    std::fs::create_dir(&project).unwrap();
    git(&project, &["init", "-q"]);
    let config = root.path().join("config/minifactory");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(
        config.join("projects.toml"),
        format!(
            "[[projects]]\nname = \"alpha\"\npath = \"{}\"\n",
            project.display()
        ),
    )
    .unwrap();
    let go = |form: &str| {
        let output = minifactory(root.path())
            .args(["view", "--all"])
            .env("MINIFACTORY_FORM", form)
            .env("NO_COLOR", "1")
            .env("XDG_CONFIG_HOME", root.path().join("config"))
            .env("HOME", root.path())
            .output()
            .unwrap();
        String::from_utf8(output.stdout).unwrap()
    };
    assert_eq!(
        go("plain"),
        format!(
            "project alpha running 0 waiting 0 queued 0 done 0 strays 0 {}\n",
            project.display()
        )
    );
    assert_eq!(
        go("human"),
        format!(
            "alpha  ● 0 running  ◆ 0 waiting  0 queued  0 done  {}\n",
            project.display()
        )
    );
}

// `question ask` and `answer`.

#[test]
fn a_question_is_asked_and_answered_in_each_form() {
    use crate::questions::{ask, session};
    use minifactory_model::{MissionId, Role};
    let repo = Repo::new();
    let store = repo.store();
    mission(&store, "First", 1);
    let coder = session(&store, MissionId::new(1), Role::Coder, &[]);
    let line = ask(&repo.path, "coder", coder, &["Which?"]);
    assert_eq!(
        line.stdout.trim_end(),
        format!("question QST-0001 asked MIS-0001 {coder} Which?")
    );
    let human = {
        let mut command = minifactory(&repo.path);
        command
            .env("MINIFACTORY_FORM", "human")
            .env("NO_COLOR", "1")
            .env("MINIFACTORY_ROLE", "coder")
            .env("MINIFACTORY_SESSION", coder.to_string())
            .args(["question", "ask", "Why?"]);
        String::from_utf8(command.output().unwrap().stdout).unwrap()
    };
    assert_eq!(
        human,
        format!("✓ QST-0002 asked  on MIS-0001 by {coder}\n  Why?\n")
    );
    let plain = run_form(&repo.path, "plain", &["answer", "QST-0001", "Yes"]);
    assert!(
        plain.stdout.starts_with("question QST-0001 answered "),
        "{}",
        plain.stdout
    );
    let shown = run_form(&repo.path, "human", &["answer", "QST-0002", "No"]);
    assert!(
        shown.stdout.starts_with("✓ QST-0002 answered  "),
        "{}",
        shown.stdout
    );
}
