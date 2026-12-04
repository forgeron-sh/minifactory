//! MIS-0008 milestone 5: the commands at the boundaries of a work item save the mission
//! drive when its folder exists, a failed save never changes what the command did, and
//! `sync` carries the drives' content to the other clones.

use std::path::Path;

use crate::common::*;
use crate::drive::{files_of, folder};

const CONTENT: &str = "refs/minifactory/drive-content/DRV-0002";

fn content_commits(dir: &Path) -> usize {
    let found = git(dir, &["for-each-ref", "--format=%(objectname)", CONTENT]);
    if found.is_empty() {
        return 0;
    }
    git(dir, &["rev-list", "--count", CONTENT]).parse().unwrap()
}

/// A sync that must go through; it prints a line per ref it moved.
fn sync(dir: &Path, json: bool) -> Run {
    let args: &[&str] = if json { &["--json", "sync"] } else { &["sync"] };
    let run = run(dir, args);
    assert_eq!(run.code, 0, "{}\n{}", run.stdout, run.stderr);
    run
}

/// MIS-0001 ready, with its drive DRV-0002, and the coder's tests written.
fn ready(dir: &Path) {
    step(dir, &["init"]);
    ready_mission(dir);
    write_file(dir, "tests/a.rs", "#[test] fn a() {}\n");
}

#[test]
fn the_coders_boundaries_save_the_mission_drive_when_its_folder_exists() {
    let repo = Repo::new();
    ready(&repo.path);
    // No folder: nothing to save, and nothing said.
    let run = step_as(&repo.path, "coder", &["milestone", "start", "MIL-0001"]);
    assert_eq!(run.stderr, "");
    assert_eq!(content_commits(&repo.path), 0);

    let drive = folder(&repo.path, "DRV-0002");
    write_file(&drive, "milestones/MIL-0001/notes.md", "tests first\n");
    // Not a boundary: no save.
    commit_tests(&repo.path);
    step_as(
        &repo.path,
        "coder",
        &["milestone", "tests-written", "MIL-0001", "--files", "tests"],
    );
    step_as(
        &repo.path,
        "coder",
        &[
            "milestone",
            "implementation-done",
            "MIL-0001",
            "--files",
            "tests",
        ],
    );
    assert_eq!(content_commits(&repo.path), 0);
    let run = step_as(&repo.path, "coder", &["milestone", "done", "MIL-0001"]);
    assert_eq!(run.stderr, "");
    assert_eq!(content_commits(&repo.path), 1);
    assert_eq!(
        repo.git(&["ls-tree", "-r", "--name-only", CONTENT]),
        "milestones/MIL-0001/notes.md"
    );

    write_file(&drive, "milestones/MIL-0002/notes.md", "second\n");
    step_as(&repo.path, "coder", &["milestone", "start", "MIL-0002"]);
    assert_eq!(content_commits(&repo.path), 2);
    // A boundary with nothing new writes no commit.
    commit_tests(&repo.path);
    step_as(
        &repo.path,
        "coder",
        &["milestone", "tests-written", "MIL-0002", "--files", "tests"],
    );
    step_as(
        &repo.path,
        "coder",
        &[
            "milestone",
            "implementation-done",
            "MIL-0002",
            "--files",
            "tests",
        ],
    );
    step_as(&repo.path, "coder", &["milestone", "done", "MIL-0002"]);
    assert_eq!(content_commits(&repo.path), 2);

    // The reviewer may not write the mission drive: its verdict saves nothing and says
    // nothing. The fixer's last step saves.
    write_file(
        &drive,
        "findings/reviewer.md",
        "not the reviewer's to save\n",
    );
    let run = step_as(
        &repo.path,
        "reviewer",
        &["review", "not-valid", "MIS-0001", "--finding", "one"],
    );
    assert_eq!(run.stderr, "");
    assert_eq!(content_commits(&repo.path), 2);
    step_as(&repo.path, "fixer", &["fix", "start", "FIX-0001"]);
    assert_eq!(content_commits(&repo.path), 2);
    write_file(&drive, "fixes/1/notes.md", "fixed\n");
    let run = step_as(&repo.path, "fixer", &["fix", "done", "FIX-0001"]);
    assert_eq!(run.stderr, "");
    assert_eq!(content_commits(&repo.path), 3);
    assert!(
        repo.git(&["ls-tree", "-r", "--name-only", CONTENT])
            .contains("fixes/1/notes.md")
    );
    // The human's verdict saves, as the human may write any drive.
    write_file(&drive, "findings/human.md", "the human\n");
    step(
        &repo.path,
        &["review", "not-valid", "MIS-0001", "--finding", "two"],
    );
    assert_eq!(content_commits(&repo.path), 4);
}

/// Runs `args` as `role`, or as the human when it is `None`, in both repositories and checks the second, whose save fails,
/// prints the same stdout with the same exit code, and one line more on stderr.
fn same_but_warned(good: &Path, bad: &Path, role: Option<&str>, args: &[&str]) {
    // No marker is the human (DEC-0012).
    let at = |dir: &Path| match role {
        Some(role) => run_as(dir, role, args),
        None => run(dir, args),
    };
    let expected = at(good);
    let warned = at(bad);
    assert_eq!(expected.code, 0, "{args:?}: {}", expected.stderr);
    assert_eq!(warned.code, expected.code, "{args:?}: {}", warned.stderr);
    assert_eq!(warned.stdout, expected.stdout, "{args:?}");
    assert_eq!(expected.stderr, "", "{args:?}");
    let line = warned.stderr.trim_end();
    assert_eq!(line.lines().count(), 1, "{args:?}: {line}");
    assert!(
        line.contains("DRV-0002") && line.contains(".env"),
        "{args:?}: {line}"
    );
}

#[test]
fn a_failed_boundary_save_leaves_the_exit_code_and_stdout_unchanged() {
    let good = Repo::new();
    let bad = Repo::new();
    for repo in [&good, &bad] {
        ready(&repo.path);
        write_file(&folder(&repo.path, "DRV-0002"), "findings/a.md", "a\n");
    }
    // A file named like a secret: every save of this folder is refused.
    write_file(&folder(&bad.path, "DRV-0002"), "findings/.env", "TOKEN=1\n");

    for json in [false, true] {
        let flag: &[&str] = if json { &["--json"] } else { &[] };
        let with = |args: &[&str]| -> Vec<String> {
            flag.iter()
                .chain(args)
                .map(|arg| (*arg).to_owned())
                .collect()
        };
        let milestone = if json { "MIL-0002" } else { "MIL-0001" };
        for args in [
            with(&["milestone", "start", milestone]),
            with(&["milestone", "tests-written", milestone, "--files", "tests"]),
            with(&[
                "milestone",
                "implementation-done",
                milestone,
                "--files",
                "tests",
            ]),
        ] {
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            if args.contains(&"tests-written") {
                commit_tests(&good.path);
                commit_tests(&bad.path);
            }
            if args.contains(&"start") {
                same_but_warned(&good.path, &bad.path, Some("coder"), &args);
            } else {
                step_as(&good.path, "coder", &args);
                step_as(&bad.path, "coder", &args);
            }
        }
        let done = with(&["milestone", "done", milestone]);
        let done: Vec<&str> = done.iter().map(String::as_str).collect();
        same_but_warned(&good.path, &bad.path, Some("coder"), &done);
    }
    same_but_warned(
        &good.path,
        &bad.path,
        None,
        &["review", "not-valid", "MIS-0001", "--finding", "one"],
    );
    step_as(&good.path, "fixer", &["fix", "start", "FIX-0001"]);
    step_as(&bad.path, "fixer", &["fix", "start", "FIX-0001"]);
    same_but_warned(
        &good.path,
        &bad.path,
        Some("fixer"),
        &["fix", "done", "FIX-0001"],
    );
    // The commands' own writes went through: both boards read the same.
    assert_eq!(
        run(&good.path, &["--json", "show", "MIS-0001"]).stdout,
        run(&bad.path, &["--json", "show", "MIS-0001"]).stdout
    );
    assert_eq!(content_commits(&bad.path), 0);
    assert!(content_commits(&good.path) > 0);
}

#[test]
fn sync_carries_a_drive_to_a_second_clone_whose_restore_equals_it() {
    let pair = Pair::new();
    ready(&pair.a);
    // Initialised before the first sync: `init` fetches what the authority holds
    // (MIS-0090), so after it the clone would have the drive already.
    step(&pair.b, &["init"]);
    let drive = folder(&pair.a, "DRV-0002");
    write_file(&drive, "milestones/MIL-0001/notes.md", "what I tried\n");
    write_file(&drive, "findings/fragile.md", "this module is fragile\n");
    run_milestone(&pair.a, "MIL-0001", "tests");
    assert_eq!(content_commits(&pair.a), 1);
    sync(&pair.a, false);

    let run = sync(&pair.b, true);
    let forwarded = run.json()["forwarded"].clone();
    assert!(
        forwarded
            .as_array()
            .unwrap()
            .iter()
            .any(|reference| reference == CONTENT),
        "{forwarded}"
    );
    let restored = step_as(
        &pair.b,
        "reviewer",
        &["--json", "drive", "restore", "DRV-0002"],
    );
    assert_eq!(restored.json()["read_only"], true);
    assert_eq!(files_of(&folder(&pair.b, "DRV-0002")), files_of(&drive));
    assert_eq!(
        std::fs::read_to_string(folder(&pair.b, "DRV-0002").join("findings/fragile.md")).unwrap(),
        "this module is fragile\n"
    );
    // The drives' folders stay out of the code's history in both clones.
    for root in [&pair.a, &pair.b] {
        let status = git(root, &["status", "--porcelain", "--untracked-files=all"]);
        assert!(
            !status.contains(".minifactory"),
            "{}: {status}",
            root.display()
        );
    }
}

#[test]
fn a_diverged_content_ref_is_reported_by_sync_and_left_alone() {
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    step(
        &pair.a,
        &[
            "drive", "create", "--name", "shared", "--scope", "shared", "--layout", "free",
            "--writer", "coder",
        ],
    );
    sync(&pair.a, false);
    step(&pair.b, &["init"]);
    sync(&pair.b, false);
    // Both clones save from nothing.
    for (root, text) in [(&pair.a, "a\n"), (&pair.b, "b\n")] {
        write_file(&folder(root, "DRV-0002"), "notes.md", text);
        step_as(root, "coder", &["drive", "save", "DRV-0002"]);
    }
    sync(&pair.a, false);
    let ours = git(&pair.b, &["rev-parse", CONTENT]);
    let authority = git(&pair.authority, &["rev-parse", CONTENT]);

    let run = run(&pair.b, &["sync"]);
    assert_eq!(run.code, 1, "{}", run.stdout);
    assert!(
        run.stdout
            .lines()
            .any(|line| line.starts_with(&format!("diverged {CONTENT}"))),
        "{}",
        run.stdout
    );
    let line = run.assert_one_line_error();
    assert!(
        line.contains(&format!(
            "git update-ref {CONTENT} refs/remotes/origin/minifactory/drive-content/DRV-0002"
        )),
        "{line}"
    );
    assert!(line.contains("drops the saves made here"), "{line}");
    assert_eq!(git(&pair.b, &["rev-parse", CONTENT]), ours);
    assert_eq!(git(&pair.authority, &["rev-parse", CONTENT]), authority);
}

#[test]
fn sync_reports_content_that_cannot_be_restored() {
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    step(
        &pair.a,
        &[
            "drive", "create", "--name", "shared", "--scope", "shared", "--layout", "free",
        ],
    );
    sync(&pair.a, false);
    // A commit of a binary file, written on the authority by another hand.
    let blob = {
        let mut child = std::process::Command::new("git")
            .arg("-C")
            .arg(&pair.authority)
            .args(["hash-object", "-w", "--stdin"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"\0\x01").unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stdout)
            .unwrap()
            .trim()
            .to_owned()
    };
    let tree = {
        let mut child = std::process::Command::new("git")
            .arg("-C")
            .arg(&pair.authority)
            .arg("mktree")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        std::io::Write::write_all(
            &mut child.stdin.take().unwrap(),
            format!("100644 blob {blob}\timage.png\n").as_bytes(),
        )
        .unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stdout)
            .unwrap()
            .trim()
            .to_owned()
    };
    let commit = git(&pair.authority, &["commit-tree", &tree, "-m", "binary"]);
    git(&pair.authority, &["update-ref", CONTENT, &commit]);

    // A clone joining now is told by `init`, whose fetch forwards the ref: a later `sync`
    // has nothing left to forward. Another joining clone gets it in JSON.
    let init = run(&pair.b, &["init"]);
    assert_eq!(init.code, 0, "{}", init.stderr);
    assert!(
        init.stdout.lines().any(|line| line
            .starts_with(&format!("content {CONTENT} cannot be restored: "))
            && line.contains("image.png")),
        "{}",
        init.stdout
    );
    let third = pair.b.parent().unwrap().join("c");
    git(
        pair.b.parent().unwrap(),
        &["clone", "-q", pair.authority.to_str().unwrap(), "c"],
    );
    let joined = step(&third, &["--json", "init"]).json();
    let contents = joined["contents"].as_array().unwrap();
    assert_eq!(contents.len(), 1, "{joined}");
    assert_eq!(contents[0]["reference"], CONTENT);
    assert!(
        contents[0]["reason"]
            .as_str()
            .unwrap()
            .contains("image.png"),
        "{joined}"
    );
    let json = sync(&pair.b, true).json();
    assert!(json["contents"].is_array(), "{json}");
    let restore = run_as(&pair.b, "coder", &["drive", "restore", "DRV-0002"]);
    let line = restore.assert_one_line_error();
    assert!(line.contains("image.png"), "{line}");
    assert!(!folder(&pair.b, "DRV-0002").exists());
}
