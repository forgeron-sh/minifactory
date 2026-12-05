//! MIS-0008 milestone 3: the drive commands, through the binary. A drive's folder is
//! `.minifactory/drives/<DRV>/` at the root of the working tree.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::common::*;

const ROLES: [&str; 4] = ["author", "coder", "reviewer", "fixer"];

/// The folder of drive `id` in the working tree at `root`.
pub fn folder(root: &Path, id: &str) -> PathBuf {
    root.join(".minifactory/drives").join(id)
}

/// Removes the folder of a drive, read-only or not. A restore refused write access leaves
/// the folder read-only, and only root can unlink files from one, so each directory is made
/// writable for its owner first; a removal that still fails fails the test.
pub fn remove_folder(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    fn open_up(dir: &Path) {
        let mode = std::fs::metadata(dir).unwrap().permissions().mode();
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode | 0o700)).unwrap();
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            // `is_dir` follows links: a link to a directory is not entered.
            if path.is_dir() && !path.is_symlink() {
                open_up(&path);
            }
        }
    }
    if dir.exists() {
        open_up(dir);
        std::fs::remove_dir_all(dir)
            .unwrap_or_else(|error| panic!("cannot remove {}: {error}", dir.display()));
    }
}

/// Every file under `dir`, by its path from it with `/`, and its bytes.
pub fn files_of(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                let name = path
                    .strip_prefix(root)
                    .unwrap()
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/");
                files.insert(name, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(dir, dir, &mut files);
    files
}

/// A commit on the code branch, so that worktrees can be added.
pub fn code_commit(repo: &Repo) {
    write_file(&repo.path, "README.md", "code\n");
    repo.git(&["add", "README.md"]);
    repo.git(&["commit", "-q", "-m", "code"]);
}

/// A second worktree of `repo`, sharing its refs, with a working tree of its own.
pub fn worktree(repo: &Repo, name: &str) -> PathBuf {
    let path = repo.outside().join(name);
    repo.git(&["worktree", "add", "-q", "--detach", path.to_str().unwrap()]);
    path
}

/// The human creates a free shared drive whose writers and readers are given.
fn create(dir: &Path, name: &str, writers: &[&str], readers: &[&str]) -> Run {
    let mut args = vec![
        "drive", "create", "--name", name, "--scope", "shared", "--layout", "free",
    ];
    for writer in writers {
        args.extend(["--writer", writer]);
    }
    for reader in readers {
        args.extend(["--reader", reader]);
    }
    step(dir, &args)
}

/// Asserts a refusal on one line naming the command and the role, with nothing written.
fn refused_to(dir: &Path, role: &str, args: &[&str], command: &str) -> String {
    refused_with(dir, role, args, command, 3)
}

fn refused_with(dir: &Path, role: &str, args: &[&str], command: &str, code: i32) -> String {
    let before = refs(dir);
    let run = run_as(dir, role, args);
    let line = run.assert_one_line_with_code(code).to_owned();
    assert!(
        line.contains(&format!("minifactory {command}")),
        "{role} {args:?}: {line}"
    );
    assert!(
        line.contains(&format!("agent:{role}")),
        "{role} {args:?}: {line}"
    );
    assert_eq!(refs(dir), before, "{role} {args:?} wrote something");
    line
}

#[test]
fn drive_create_is_a_human_gate_refused_to_every_agent_role() {
    let repo = Repo::new();
    for role in ROLES {
        refused_to(
            &repo.path,
            role,
            &[
                "drive", "create", "--name", "notes", "--scope", "shared", "--layout", "free",
            ],
            "drive create",
        );
    }
    assert_eq!(refs(&repo.path), Vec::<String>::new());
}

#[test]
fn drive_create_records_the_fields_given() {
    let repo = Repo::new();
    let run = create(&repo.path, "notebook", &["reviewer"], &[]);
    assert!(
        run.stdout.starts_with("drive DRV-0001 created "),
        "{}",
        run.stdout
    );
    assert!(run.stdout.contains("notebook"), "{}", run.stdout);

    let run = step(
        &repo.path,
        &[
            "--json",
            "drive",
            "create",
            "--name",
            "reference",
            "--scope",
            "mission",
            "--layout",
            "imposed",
            "--writer",
            "coder",
            "--writer",
            "fixer",
            "--reader",
            "coder",
            "--reader",
            "reviewer",
        ],
    );
    let json = run.json();
    assert_eq!(json["id"], "DRV-0002");
    assert_eq!(json["name"], "reference");
    assert_eq!(json["scope"], "mission");
    assert_eq!(json["lifetime"], "mission");
    assert_eq!(json["layout"], "imposed");
    assert_eq!(json["writers"], serde_json::json!(["coder", "fixer"]));
    assert_eq!(json["readers"], serde_json::json!(["coder", "reviewer"]));

    let shown = repo.run(&["--json", "show", "DRV-0001"]).json();
    assert_eq!(
        shown["snapshot"]["writers"],
        serde_json::json!(["reviewer"])
    );
    assert_eq!(shown["snapshot"]["readers"], "everyone");
    assert_eq!(shown["snapshot"]["scope"], "project");

    // A value the model does not parse is refused on one line, writing nothing.
    let before = refs(&repo.path);
    for (option, value) in [
        ("--scope", "global"),
        ("--layout", "loose"),
        ("--writer", "robot"),
    ] {
        let mut args = vec!["drive", "create", "--name", "bad"];
        for (name, good) in [("--scope", "shared"), ("--layout", "free")] {
            if name != option {
                args.extend([name, good]);
            }
        }
        args.extend([option, value]);
        let run = repo.run(&args);
        let line = run.assert_usage_error();
        assert!(line.contains(value), "{option}: {line}");
    }
    assert_eq!(refs(&repo.path), before);
}

#[test]
fn a_save_writes_the_folder_and_a_restore_elsewhere_reproduces_it() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    create(&repo.path, "notes", &["coder"], &[]);
    let here = folder(&repo.path, "DRV-0002");
    write_file(&here, "notes.md", "# Notes\n");
    write_file(&here, "a/deep.md", "deep\n");

    let run = step_as(
        &repo.path,
        "coder",
        &["--json", "drive", "save", "DRV-0002"],
    );
    let head = run.json()["head"].as_str().unwrap().to_owned();
    assert_eq!(run.json()["written"], true);
    assert_eq!(run.json()["files"], 2);
    assert_eq!(
        repo.git(&["rev-parse", "refs/minifactory/drive-content/DRV-0002"]),
        head
    );
    assert_eq!(
        repo.git(&["ls-tree", "-r", "--name-only", &head]),
        "a/deep.md\nnotes.md"
    );
    // Unchanged: no second commit.
    let run = step_as(
        &repo.path,
        "coder",
        &["--json", "drive", "save", "DRV-0002", "--message", "again"],
    );
    assert_eq!(run.json()["written"], false);
    assert_eq!(run.json()["head"], head.as_str());
    assert_eq!(
        repo.git(&[
            "rev-list",
            "--count",
            "refs/minifactory/drive-content/DRV-0002"
        ]),
        "1"
    );

    // Another worktree restores it, read-only for a reader that may not write.
    let other = worktree(&repo, "other");
    let run = step_as(
        &other,
        "reviewer",
        &["--json", "drive", "restore", "DRV-0002"],
    );
    assert_eq!(run.json()["head"], head.as_str());
    assert_eq!(run.json()["read_only"], true);
    let there = folder(&other, "DRV-0002");
    assert_eq!(files_of(&there), files_of(&here));
    assert!(
        std::fs::metadata(there.join("notes.md"))
            .unwrap()
            .permissions()
            .readonly()
    );
    // The writer gets it writable.
    let third = worktree(&repo, "third");
    let run = step_as(&third, "coder", &["--json", "drive", "restore", "DRV-0002"]);
    assert_eq!(run.json()["read_only"], false);
    assert!(
        !std::fs::metadata(folder(&third, "DRV-0002").join("notes.md"))
            .unwrap()
            .permissions()
            .readonly()
    );
    // The project's code history never sees a drive's folder.
    for root in [&repo.path, &other, &third] {
        assert_eq!(
            git(root, &["status", "--porcelain"]),
            "",
            "{}",
            root.display()
        );
    }
}

#[test]
fn a_save_or_restore_by_a_role_the_drive_does_not_allow_is_refused_naming_it() {
    let repo = Repo::new();
    code_commit(&repo);
    create(&repo.path, "notes", &["coder"], &["coder", "reviewer"]);
    write_file(&folder(&repo.path, "DRV-0001"), "a.md", "a\n");

    for role in ["reviewer", "fixer", "author"] {
        let line = refused_to(
            &repo.path,
            role,
            &["drive", "save", "DRV-0001"],
            "drive save",
        );
        assert!(line.contains("DRV-0001"), "{line}");
    }
    // The human may save any drive.
    step(&repo.path, &["drive", "save", "DRV-0001"]);
    for role in ["fixer", "author"] {
        let other = worktree(&repo, role);
        let line = refused_to(
            &other,
            role,
            &["drive", "restore", "DRV-0001"],
            "drive restore",
        );
        assert!(line.contains("DRV-0001"), "{line}");
        assert!(!folder(&other, "DRV-0001").exists(), "{role}");
    }
    for role in ["coder", "reviewer"] {
        let other = worktree(&repo, &format!("as-{role}"));
        step_as(&other, role, &["drive", "restore", "DRV-0001"]);
        assert_eq!(
            files_of(&folder(&other, "DRV-0001")),
            files_of(&folder(&repo.path, "DRV-0001"))
        );
    }
    let human = worktree(&repo, "human");
    step(&human, &["drive", "restore", "DRV-0001"]);
    assert_eq!(
        files_of(&folder(&human, "DRV-0001")),
        files_of(&folder(&repo.path, "DRV-0001"))
    );
}

#[test]
fn a_save_from_a_folder_restored_before_another_save_is_refused_naming_the_new_head() {
    let repo = Repo::new();
    code_commit(&repo);
    create(&repo.path, "notes", &["coder"], &[]);
    let other = worktree(&repo, "other");
    step_as(&other, "coder", &["drive", "restore", "DRV-0001"]);
    write_file(&folder(&repo.path, "DRV-0001"), "first.md", "first\n");
    let head = step_as(
        &repo.path,
        "coder",
        &["--json", "drive", "save", "DRV-0001"],
    )
    .json()["head"]
        .as_str()
        .unwrap()
        .to_owned();

    write_file(&folder(&other, "DRV-0001"), "second.md", "second\n");
    let before = refs(&repo.path);
    let run = run_as(&other, "coder", &["drive", "save", "DRV-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains(&head), "{line}");
    assert!(line.contains("drive restore DRV-0001"), "{line}");
    assert_eq!(refs(&repo.path), before);
}

#[test]
fn a_save_of_a_folder_outside_the_rules_is_refused_naming_the_files() {
    let repo = Repo::new();
    create(&repo.path, "notes", &["coder"], &[]);
    let here = folder(&repo.path, "DRV-0001");
    write_file(&here, ".env", "TOKEN=1\n");
    std::fs::write(here.join("blob.bin"), b"\0\x01").unwrap();
    let before = refs(&repo.path);
    let run = run_as(&repo.path, "coder", &["drive", "save", "DRV-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains(".env") && line.contains("blob.bin"), "{line}");
    assert_eq!(refs(&repo.path), before);

    // No folder at all.
    std::fs::remove_dir_all(&here).unwrap();
    let line = run_as(&repo.path, "coder", &["drive", "save", "DRV-0001"])
        .assert_one_line_error()
        .to_owned();
    assert!(line.contains("drive restore DRV-0001"), "{line}");
    // No such drive.
    let line = repo
        .run(&["drive", "save", "DRV-0002"])
        .assert_one_line_error()
        .to_owned();
    assert!(line.contains("DRV-0002"), "{line}");
}

#[test]
fn a_save_of_a_folder_holding_an_id_ed25519_key_is_refused_naming_it() {
    let repo = Repo::new();
    create(&repo.path, "notes", &["coder"], &[]);
    let here = folder(&repo.path, "DRV-0001");
    write_file(&here, "findings/id_ed25519", "key\n");
    write_file(&here, "findings/a.md", "a\n");
    let before = refs(&repo.path);
    let run = run_as(&repo.path, "coder", &["drive", "save", "DRV-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("findings/id_ed25519"), "{line}");
    assert_eq!(refs(&repo.path), before);
}

#[test]
fn a_reviewer_naming_another_roles_session_is_bound_to_nothing() {
    let repo = Repo::new();
    let store = repo.store();
    let initiative = bare_initiative(&repo);
    let initiative_drive = create_scope(
        &repo.path,
        "goal",
        "initiative",
        &["--initiative", &initiative],
    )
    .json()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let (mission, _) = mission_of(&store, "One", 1, Some(initiative.parse().unwrap()));
    let coder_ses = session(&store, mission, Role::Coder, &[]).to_string();
    let reviewer_ses = session(&store, mission, Role::Reviewer, &[]).to_string();
    saves(
        &repo,
        &initiative_drive,
        "reviewer",
        Some(&coder_ses),
        false,
    );
    saves(
        &repo,
        &initiative_drive,
        "reviewer",
        Some(&reviewer_ses),
        true,
    );

    let session_drive = create_scope(&repo.path, "scratch", "session", &["--session", &coder_ses])
        .json()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    saves(&repo, &session_drive, "reviewer", Some(&coder_ses), false);
    saves(&repo, &session_drive, "coder", Some(&coder_ses), true);
}

#[test]
fn a_restore_does_not_drop_changes_that_were_never_saved() {
    let repo = Repo::new();
    create(&repo.path, "notes", &["coder"], &[]);
    let here = folder(&repo.path, "DRV-0001");
    write_file(&here, "a.md", "a\n");
    step_as(&repo.path, "coder", &["drive", "save", "DRV-0001"]);
    write_file(&here, "a.md", "changed, not saved\n");

    let line = run_as(&repo.path, "coder", &["drive", "restore", "DRV-0001"])
        .assert_one_line_error()
        .to_owned();
    assert!(line.contains("a.md"), "{line}");
    assert_eq!(
        std::fs::read_to_string(here.join("a.md")).unwrap(),
        "changed, not saved\n"
    );
    // Once saved, a restore goes through.
    step_as(&repo.path, "coder", &["drive", "save", "DRV-0001"]);
    step_as(&repo.path, "coder", &["drive", "restore", "DRV-0001"]);
}

#[test]
fn drive_status_names_what_changed_and_whether_the_ref_moved() {
    let repo = Repo::new();
    code_commit(&repo);
    create(&repo.path, "notes", &["coder"], &[]);
    let here = folder(&repo.path, "DRV-0001");
    write_file(&here, "a.md", "a\n");
    write_file(&here, "b.md", "b\n");
    step_as(&repo.path, "coder", &["drive", "save", "DRV-0001"]);
    let clean = step(&repo.path, &["--json", "drive", "status", "DRV-0001"]).json();
    assert_eq!(clean["added"], serde_json::json!([]));
    assert_eq!(clean["modified"], serde_json::json!([]));
    assert_eq!(clean["removed"], serde_json::json!([]));
    assert_eq!(clean["moved"], false);

    write_file(&here, "a.md", "a, changed\n");
    write_file(&here, "c.md", "c\n");
    std::fs::remove_file(here.join("b.md")).unwrap();
    let run = repo.run(&["drive", "status", "DRV-0001"]);
    for name in ["a.md", "b.md", "c.md"] {
        assert!(run.stdout.contains(name), "{}", run.stdout);
    }
    let json = step(&repo.path, &["--json", "drive", "status", "DRV-0001"]).json();
    assert_eq!(json["added"], serde_json::json!(["c.md"]));
    assert_eq!(json["modified"], serde_json::json!(["a.md"]));
    assert_eq!(json["removed"], serde_json::json!(["b.md"]));
    assert_eq!(json["moved"], false);

    // Another worktree saves: the ref moved since this folder was restored.
    let other = worktree(&repo, "other");
    step_as(&other, "coder", &["drive", "restore", "DRV-0001"]);
    write_file(&folder(&other, "DRV-0001"), "d.md", "d\n");
    let moved = step_as(&other, "coder", &["--json", "drive", "save", "DRV-0001"]).json();
    let json = step(&repo.path, &["--json", "drive", "status", "DRV-0001"]).json();
    assert_eq!(json["moved"], true);
    assert_eq!(json["head"], moved["head"]);
    let run = repo.run(&["drive", "status", "DRV-0001"]);
    assert!(
        run.stdout.lines().any(|line| line == "ref moved"),
        "{}",
        run.stdout
    );
    assert!(
        run.stdout
            .lines()
            .any(|line| line == "next minifactory drive restore DRV-0001"),
        "{}",
        run.stdout
    );
}

#[test]
fn a_plain_drive_row_has_head_files_and_bytes_before_its_title() {
    // `<kind> <id> <state> head files bytes <title>`: the head is seven characters.
    let repo = Repo::new();
    create(&repo.path, "notes", &["coder"], &[]);
    create(&repo.path, "empty drive", &["coder"], &[]);
    write_file(&folder(&repo.path, "DRV-0001"), "a.md", "12345\n");
    let head = step_as(
        &repo.path,
        "coder",
        &["--json", "drive", "save", "DRV-0001"],
    )
    .json()["head"]
        .as_str()
        .unwrap()
        .to_owned();
    let text = repo.run(&["list", "drives"]).stdout;
    let rows: Vec<Vec<&str>> = text.lines().map(|line| line.split(' ').collect()).collect();
    assert_eq!(rows[0][0..2], ["drive", "DRV-0001"]);
    assert_eq!(rows[0][3..], [&head[..7], "1", "6", "notes"]);
    // Never saved: no head, and no file.
    assert_eq!(rows[1][0..2], ["drive", "DRV-0002"]);
    assert_eq!(rows[1][3..], ["-", "0", "0", "empty", "drive"]);
    // A content ref that cannot be read leaves every field empty and is still listed.
    let tree = repo.git(&["write-tree"]);
    repo.git(&[
        "update-ref",
        "refs/minifactory/drive-content/DRV-0002",
        &tree,
    ]);
    let text = repo.run(&["list", "drives"]).stdout;
    let broken = text.lines().find(|line| line.contains("DRV-0002")).unwrap();
    assert!(broken.ends_with(" - - - empty drive"), "{broken}");
}

#[test]
fn list_drives_and_show_give_the_head_and_the_size() {
    let repo = Repo::new();
    create(&repo.path, "notes", &["coder"], &[]);
    create(&repo.path, "empty", &["coder"], &[]);
    write_file(&folder(&repo.path, "DRV-0001"), "a.md", "12345\n");
    let head = step_as(
        &repo.path,
        "coder",
        &["--json", "drive", "save", "DRV-0001"],
    )
    .json()["head"]
        .as_str()
        .unwrap()
        .to_owned();

    let entities = repo.run(&["--json", "list", "drives"]).json_lines();
    assert_eq!(entities.len(), 2);
    assert_eq!(entities[0]["head"], head.as_str());
    assert_eq!(entities[0]["files"], 1);
    assert_eq!(entities[0]["bytes"], 6);
    assert_eq!(entities[1]["head"], serde_json::Value::Null);
    assert_eq!(entities[1]["files"], 0);
    let text = repo.run(&["show", "DRV-0001"]).stdout;
    assert!(text.contains(&head[..12]), "{text}");

    let shown = repo.run(&["--json", "show", "DRV-0001"]).json();
    assert_eq!(shown["head"], head.as_str());
    assert_eq!(shown["files"], 1);
    assert_eq!(shown["bytes"], 6);
    let text = repo.run(&["show", "DRV-0001"]).stdout;
    assert!(text.contains(&head), "{text}");

    // A content ref that cannot be restored is reported; every drive is still listed.
    let tree = repo.git(&["write-tree"]);
    repo.git(&[
        "update-ref",
        "refs/minifactory/drive-content/DRV-0002",
        &tree,
    ]);
    repo.git(&[
        "update-ref",
        "refs/minifactory/drive-content/DRV-0009",
        &head,
    ]);
    let run = repo.run(&["--json", "list", "drives"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let entities = run.json_lines();
    assert_eq!(entities.len(), 2);
    // With --json the strays are not entities: they are said on stderr, one line each.
    let strays: Vec<&str> = run.stderr.lines().collect();
    assert_eq!(strays.len(), 2, "{}", run.stderr);
    assert!(
        strays[0].contains("stray refs/minifactory/drive-content/DRV-0002"),
        "{strays:?}"
    );
    assert!(
        strays[1].contains("stray refs/minifactory/drive-content/DRV-0009"),
        "{strays:?}"
    );
    assert_eq!(entities[1]["head"], serde_json::Value::Null);
    assert!(entities[1]["unreadable"].is_string());
    let run = repo.run(&["show", "DRV-0002"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
}

#[test]
fn init_excludes_the_drives_folder_from_the_code_once() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    step(&repo.path, &["init"]);
    let exclude = std::fs::read_to_string(repo.path.join(".git/info/exclude")).unwrap();
    assert_eq!(
        exclude
            .lines()
            .filter(|line| *line == "/.minifactory/")
            .count(),
        1,
        "{exclude}"
    );
    write_file(&folder(&repo.path, "DRV-0001"), "a.md", "a\n");
    assert_eq!(
        repo.git(&["status", "--porcelain", "--untracked-files=all"]),
        ""
    );
    // A worktree shares the exclusion.
    let other = worktree(&repo, "other");
    write_file(&folder(&other, "DRV-0001"), "a.md", "a\n");
    assert_eq!(
        git(&other, &["status", "--porcelain", "--untracked-files=all"]),
        ""
    );
}

#[test]
fn two_writers_racing_on_one_drive_never_corrupt_its_ref() {
    let repo = Repo::new();
    code_commit(&repo);
    let a = worktree(&repo, "a");
    let b = worktree(&repo, "b");
    for round in 1..=5 {
        let id = format!("DRV-{round:04}");
        create(&repo.path, &format!("race {round}"), &["coder"], &[]);
        for (root, name) in [(&a, "a.md"), (&b, "b.md")] {
            step_as(root, "coder", &["drive", "restore", &id]);
            write_file(&folder(root, &id), name, name);
        }
        let runs: Vec<Run> = std::thread::scope(|scope| {
            let first = scope.spawn(|| run_as(&a, "coder", &["drive", "save", &id]));
            let second = scope.spawn(|| run_as(&b, "coder", &["drive", "save", &id]));
            vec![first.join().unwrap(), second.join().unwrap()]
        });
        let won: Vec<usize> = (0..2).filter(|i| runs[*i].code == 0).collect();
        assert_eq!(
            won.len(),
            1,
            "round {round}: {:?}",
            runs.iter().map(|r| &r.stderr).collect::<Vec<_>>()
        );
        let winner = won[0];
        let line = runs[1 - winner].assert_one_line_error();
        assert!(line.contains("moved"), "round {round}: {line}");
        let reference = format!("refs/minifactory/drive-content/{id}");
        assert_eq!(repo.git(&["rev-list", "--count", &reference]), "1");
        assert_eq!(
            repo.git(&["ls-tree", "-r", "--name-only", &reference]),
            ["a.md", "b.md"][winner]
        );
        repo.git(&["fsck", "--no-dangling"]);
    }
}

// MIS-0086: images beside text.

pub const PNG_BYTES: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\xff\0";
pub const JPEG_BYTES: &[u8] = b"\xff\xd8\xff\xe0\0\x10JFIF\0\xff\xd9";
pub const WEBP_BYTES: &[u8] = b"RIFF\x0c\0\0\0WEBPVP8 \0\xff";

/// Writes the three images and a note into the folder of drive `id` under `root`.
pub fn write_images(root: &Path, id: &str) {
    let here = folder(root, id);
    std::fs::create_dir_all(here.join("shots")).unwrap();
    std::fs::write(here.join("shots/a.png"), PNG_BYTES).unwrap();
    std::fs::write(here.join("shots/b.JPG"), JPEG_BYTES).unwrap();
    std::fs::write(here.join("c.webp"), WEBP_BYTES).unwrap();
    write_file(&here, "notes.md", "# Notes\n");
}

#[test]
fn the_three_images_are_saved_and_restored_in_a_second_clone_unchanged() {
    let repo = Repo::new();
    let other = repo.outside().join("clone");
    std::fs::create_dir_all(&other).unwrap();
    git(&other, &["init", "-q"]);
    git(
        &other,
        &[
            "config",
            "minifactory.server",
            &format!("{}/p/{PROJECT}", repo.served.url),
        ],
    );
    step(&repo.path, &["init"]);
    create(&repo.path, "shots", &[], &[]);
    write_images(&repo.path, "DRV-0002");
    step(&repo.path, &["drive", "save", "DRV-0002"]);
    let restored = step(&other, &["drive", "restore", "DRV-0002"]);
    assert_eq!(restored.code, 0, "{}", restored.stderr);
    let there = files_of(&folder(&other, "DRV-0002"));
    assert_eq!(there, files_of(&folder(&repo.path, "DRV-0002")));
    assert_eq!(there.get("shots/a.png").map(Vec::as_slice), Some(PNG_BYTES));
    assert_eq!(
        there.get("shots/b.JPG").map(Vec::as_slice),
        Some(JPEG_BYTES)
    );
    assert_eq!(there.get("c.webp").map(Vec::as_slice), Some(WEBP_BYTES));
}

#[test]
fn a_save_of_a_gif_exits_1_naming_it_and_leaves_the_head() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    create(&repo.path, "shots", &[], &[]);
    let here = folder(&repo.path, "DRV-0002");
    write_images(&repo.path, "DRV-0002");
    step(&repo.path, &["drive", "save", "DRV-0002"]);
    let before = refs(&repo.path);
    std::fs::write(here.join("anim.gif"), b"GIF89a\x01\0\x01\0\x80\0\0").unwrap();
    let run = repo.run(&["drive", "save", "DRV-0002"]);
    assert_eq!(run.code, 1, "{}", run.stdout);
    let line = run.assert_one_line_error();
    assert!(line.contains("anim.gif"), "{line}");
    assert_eq!(refs(&repo.path), before);
}

// MIS-0008 milestone 4: every mission has a drive.

#[test]
fn mission_new_creates_the_mission_drive_with_the_mission() {
    let repo = Repo::new();
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Driven", &[]));
    let value = step(&repo.path, &["--json", "mission", "new", "--from", &plan]).json();
    assert_eq!(value["id"], "MIS-0001");
    assert_eq!(value["drive"], "DRV-0001");
    let run = step(
        &repo.path,
        &[
            "mission",
            "new",
            "--from",
            &plan_file(&repo.outside(), "second", &plan_text("Second", &[])),
        ],
    );
    assert!(run.stdout.contains("DRV-0002"), "{}", run.stdout);

    let drive = repo.run(&["--json", "show", "DRV-0001"]).json();
    assert_eq!(drive["title"], "MIS-0001");
    assert_eq!(drive["snapshot"]["scope"], "mission");
    assert_eq!(drive["snapshot"]["lifetime"], "mission");
    assert_eq!(drive["snapshot"]["layout"], "imposed");
    assert_eq!(
        drive["snapshot"]["writers"],
        serde_json::json!(["coder", "fixer"])
    );
    assert_eq!(drive["snapshot"]["readers"], "everyone");
    let mission = repo.run(&["--json", "show", "MIS-0001"]).json();
    assert_eq!(mission["snapshot"]["mission"]["drive"], "DRV-0001");

    let board = repo.run(&["--json", "show", "MIS-0001"]).json();
    assert_eq!(board["mission"]["drive"], "DRV-0001");
    let text = repo.run(&["show", "MIS-0001"]).stdout;
    assert!(text.lines().any(|line| line == "drive DRV-0001"), "{text}");
    let listed = repo.run(&["--json", "list", "missions"]);
    assert_eq!(listed.stderr, "", "every mission has a drive");
}

#[test]
fn a_mission_new_that_fails_leaves_neither_the_mission_nor_its_drive() {
    let repo = Repo::new();
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Locked", &[]));
    // Another writer holds the mission's ref while the creation writes.
    let lock = repo
        .path
        .join(".git/refs/minifactory/missions/MIS-0001.lock");
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "").unwrap();
    let run = repo.run(&["mission", "new", "--from", &plan]);
    run.assert_one_line_error();
    let names: Vec<String> = refs(&repo.path)
        .iter()
        .map(|line| line.split(' ').next().unwrap().to_owned())
        .collect();
    assert!(
        !names
            .iter()
            .any(|name| name.starts_with("refs/minifactory/missions/")),
        "{names:?}"
    );
    assert!(
        !names
            .iter()
            .any(|name| name.starts_with("refs/minifactory/drives/")),
        "{names:?}"
    );

    // The retry finishes the creation, with a drive of its own.
    std::fs::remove_file(&lock).unwrap();
    let value = step(&repo.path, &["--json", "mission", "new", "--from", &plan]).json();
    assert_eq!(value["id"], "MIS-0001");
    let drive = value["drive"].as_str().unwrap().to_owned();
    let shown = repo.run(&["--json", "show", &drive]).json();
    assert_eq!(shown["title"], "MIS-0001");
    let drives = repo.run(&["--json", "list", "drives"]).json_lines();
    assert_eq!(drives.len(), 1, "{drives:?}");
}

#[test]
fn a_mission_created_without_a_drive_is_reported_by_list_never_an_error() {
    let repo = Repo::new();
    let (id, _) = mission(&repo.store(), "Older", 1);
    let run = repo.run(&["list", "missions"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout
            .lines()
            .any(|line| line.contains(&id.to_string()) && line.contains("no drive")),
        "{}",
        run.stdout
    );
    let listed = repo.run(&["--json", "list", "missions"]);
    assert!(
        listed.stderr.contains(&format!("no drive {id}")),
        "{}",
        listed.stderr
    );
    let board = repo.run(&["--json", "show", &id.to_string()]);
    assert_eq!(board.code, 0, "{}", board.stderr);
    assert_eq!(board.json()["mission"]["drive"], serde_json::Value::Null);
}

// MIS-0085 milestone 3: `drive create`, `save` and `restore` know the four scopes
// (DEC-0047).

use minifactory_model::{
    Ending, Initiative, InitiativeEvent, InitiativeId, MissionId, Role, SessionEvent,
};
use minifactory_store::Record;

use crate::questions::{now, session};

/// An active initiative that has no drive, as one activated before MIS-0085 is: made by
/// the CLI, then activated by appending `Activated` through the store.
pub fn bare_initiative(repo: &Repo) -> String {
    let created = step(
        &repo.path,
        &["initiative", "new", "--title", "Bare", "--goal", "A goal."],
    );
    let id = created.stdout.split_whitespace().nth(1).unwrap().to_owned();
    let initiative: InitiativeId = id.parse().unwrap();
    let store = repo.store();
    let head = store.head(initiative).unwrap();
    store
        .append::<Initiative>(
            initiative,
            head,
            &Record::Event(InitiativeEvent::Activated { initiative }),
            HUMAN_ACTOR,
        )
        .unwrap();
    id
}

/// The binary as an agent of `role`, with `MINIFACTORY_SESSION` set to `session` when
/// given and removed otherwise.
pub fn agent(dir: &Path, role: &str, session: Option<&str>, args: &[&str]) -> Run {
    let mut command = minifactory(dir);
    command.env("MINIFACTORY_ROLE", role);
    command.env_remove("MINIFACTORY_SESSION");
    if let Some(session) = session {
        command.env("MINIFACTORY_SESSION", session);
    }
    let output = command.args(args).output().unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn create_scope(dir: &Path, name: &str, scope: &str, extra: &[&str]) -> Run {
    let mut args = vec![
        "--json", "drive", "create", "--name", name, "--scope", scope, "--layout", "free",
    ];
    args.extend_from_slice(extra);
    step(dir, &args)
}

#[test]
fn drive_create_gives_each_scope_its_lifetime_and_its_default_writers() {
    let repo = Repo::new();
    let run = step(
        &repo.path,
        &[
            "drive", "create", "--name", "refs", "--scope", "project", "--layout", "free",
        ],
    );
    assert_eq!(
        run.stdout.trim_end(),
        "drive DRV-0001 created project permanent free reviewer everyone refs"
    );
    let run = step(
        &repo.path,
        &[
            "drive", "create", "--name", "old", "--scope", "shared", "--layout", "free",
        ],
    );
    assert_eq!(
        run.stdout.trim_end(),
        "drive DRV-0002 created project permanent free reviewer everyone old"
    );
    // --writer replaces the default.
    let json = create_scope(&repo.path, "mine", "project", &["--writer", "coder"]).json();
    assert_eq!(json["writers"], serde_json::json!(["coder"]));
    assert_eq!(json["initiative"], serde_json::Value::Null);
    assert_eq!(json["session"], serde_json::Value::Null);

    let json = create_scope(&repo.path, "work", "mission", &[]).json();
    assert_eq!(json["scope"], "mission");
    assert_eq!(json["lifetime"], "mission");
    assert_eq!(json["writers"], serde_json::json!([]));

    let initiative = bare_initiative(&repo);
    let json = create_scope(
        &repo.path,
        "goal",
        "initiative",
        &["--initiative", &initiative],
    )
    .json();
    assert_eq!(json["scope"], "initiative");
    assert_eq!(json["lifetime"], "initiative");
    assert_eq!(json["writers"], serde_json::json!(["author", "reviewer"]));
    assert_eq!(json["initiative"], initiative.as_str());
    assert_eq!(json["session"], serde_json::Value::Null);
    let id = json["id"].as_str().unwrap().to_owned();
    let shown = repo.run(&["--json", "show", &id]).json();
    assert_eq!(shown["snapshot"]["initiative"], initiative.as_str());

    let store = repo.store();
    let (mission, _) = mission_of(&store, "Work", 1, None);
    let coder = session(&store, mission, Role::Coder, &[]);
    let json = create_scope(
        &repo.path,
        "scratch",
        "session",
        &["--session", &coder.to_string()],
    )
    .json();
    assert_eq!(json["scope"], "session");
    assert_eq!(json["lifetime"], "mission");
    assert_eq!(json["writers"], serde_json::json!(["coder"]));
    assert_eq!(json["session"], coder.to_string().as_str());
    assert_eq!(json["initiative"], serde_json::Value::Null);
}

#[test]
fn drive_create_has_no_lifetime_option() {
    let repo = Repo::new();
    let before = state_of(&repo.path);
    for value in ["permanent", "mission"] {
        let run = repo.run(&[
            "drive",
            "create",
            "--name",
            "x",
            "--scope",
            "project",
            "--lifetime",
            value,
            "--layout",
            "free",
        ]);
        let line = run.assert_usage_error();
        assert!(line.contains("--lifetime"), "{line}");
    }
    assert_eq!(state_of(&repo.path), before);
}

/// `drive create` refused with exit 1 on one line, naming `needle`, with the repository
/// as it was.
fn refused_create(repo: &Repo, args: &[&str], needle: &str) {
    let before = state_of(&repo.path);
    let mut all = vec!["drive", "create", "--name", "x", "--layout", "free"];
    all.extend_from_slice(args);
    let run = repo.run(&all);
    let line = run.assert_one_line_error();
    assert!(line.contains(needle), "{args:?}: {line}");
    assert_eq!(state_of(&repo.path), before, "{args:?} wrote something");
}

#[test]
fn drive_create_refuses_a_scope_its_binding_does_not_fit() {
    let repo = Repo::new();
    let draft = step(
        &repo.path,
        &["initiative", "new", "--title", "D", "--goal", "g"],
    );
    let draft = draft.stdout.split_whitespace().nth(1).unwrap().to_owned();
    let done = bare_initiative(&repo);
    step(&repo.path, &["initiative", "done", &done]);
    let abandoned = bare_initiative(&repo);
    step(&repo.path, &["initiative", "abandon", &abandoned]);
    let active = bare_initiative(&repo);

    refused_create(&repo, &["--scope", "initiative"], "--initiative");
    refused_create(
        &repo,
        &["--scope", "initiative", "--initiative", "INI-0099"],
        "INI-0099",
    );
    refused_create(
        &repo,
        &["--scope", "initiative", "--initiative", &draft],
        "draft",
    );
    refused_create(
        &repo,
        &["--scope", "initiative", "--initiative", &done],
        "done",
    );
    refused_create(
        &repo,
        &["--scope", "initiative", "--initiative", &abandoned],
        "abandoned",
    );
    // An initiative that has a drive: the line names it.
    step(
        &repo.path,
        &[
            "drive",
            "create",
            "--name",
            "goal",
            "--scope",
            "initiative",
            "--initiative",
            &active,
            "--layout",
            "free",
        ],
    );
    refused_create(
        &repo,
        &["--scope", "initiative", "--initiative", &active],
        "DRV-0001",
    );

    let store = repo.store();
    let (mission, _) = mission_of(&store, "Work", 1, None);
    let ended = session(
        &store,
        mission,
        Role::Coder,
        &[SessionEvent::Ended {
            at: at(now()),
            how: Ending::Exited { code: 0 },
        }],
    );
    refused_create(&repo, &["--scope", "session"], "--session");
    refused_create(
        &repo,
        &["--scope", "session", "--session", "SES-0099"],
        "SES-0099",
    );
    refused_create(
        &repo,
        &["--scope", "session", "--session", &ended.to_string()],
        &ended.to_string(),
    );
    let live = session(&store, mission, Role::Coder, &[]);
    refused_create(
        &repo,
        &[
            "--scope",
            "session",
            "--session",
            &live.to_string(),
            "--writer",
            "coder",
        ],
        "--writer",
    );
    // A binding the scope does not take.
    refused_create(
        &repo,
        &["--scope", "project", "--initiative", &active],
        "--initiative",
    );
    refused_create(
        &repo,
        &["--scope", "mission", "--session", &live.to_string()],
        "--session",
    );
    refused_create(
        &repo,
        &["--scope", "mission", "--initiative", &active],
        "--initiative",
    );
    refused_create(
        &repo,
        &[
            "--scope",
            "initiative",
            "--initiative",
            &active,
            "--session",
            &live.to_string(),
        ],
        "--session",
    );
    refused_create(
        &repo,
        &[
            "--scope",
            "session",
            "--session",
            &live.to_string(),
            "--initiative",
            &active,
        ],
        "--initiative",
    );
}

/// The human saves one file in drive `id` and leaves its folder restored.
fn restored_with_a_file(repo: &Repo, id: &str) {
    static WRITES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    step(&repo.path, &["drive", "restore", id]);
    write_file(
        &folder(&repo.path, id),
        "note.md",
        &format!("# A note {n}\n"),
    );
}

/// Asserts `drive save id` as `role` with `session` writes one commit, or is refused on
/// one line naming the drive with nothing written.
fn saves(repo: &Repo, id: &str, role: &str, session: Option<&str>, saved: bool) {
    restored_with_a_file(repo, id);
    let before = refs(&repo.path);
    let run = agent(&repo.path, role, session, &["drive", "save", id]);
    if saved {
        assert_eq!(run.code, 0, "{role} {session:?}: {}", run.stderr);
        assert!(run.stdout.starts_with(&format!("drive {id} saved ")));
        assert_ne!(refs(&repo.path), before);
    } else {
        let line = run.assert_one_line_with_code(3);
        assert!(line.contains(id), "{role} {session:?}: {line}");
        assert_eq!(refs(&repo.path), before, "{role} {session:?} wrote");
    }
    // Restoring says the same: read-only where the save is refused.
    let restored = agent(&repo.path, role, session, &["drive", "restore", id]);
    // The folder holds a file the save did not take: drop it before the restore.
    let restored = if restored.code == 0 {
        restored
    } else {
        remove_folder(&folder(&repo.path, id));
        agent(&repo.path, role, session, &["drive", "restore", id])
    };
    assert_eq!(restored.code, 0, "{role} {session:?}: {}", restored.stderr);
    let access = if saved { "writable" } else { "read-only" };
    assert!(
        restored.stdout.contains(&format!(" {access} ")),
        "{role} {session:?}: {}",
        restored.stdout
    );
    // Leave the folder as it was found for the next case.
    remove_folder(&folder(&repo.path, id));
    std::fs::remove_file(repo.path.join(".minifactory/heads").join(id)).ok();
}

#[test]
fn an_initiative_drive_is_saved_by_the_human_the_author_and_a_reviewer_of_its_initiative() {
    let repo = Repo::new();
    let store = repo.store();
    let one = bare_initiative(&repo);
    let two = bare_initiative(&repo);
    let id = create_scope(&repo.path, "goal", "initiative", &["--initiative", &one]).json()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let (of_one, _) = mission_of(&store, "One", 1, Some(one.parse().unwrap()));
    let (of_two, _) = mission_of(&store, "Two", 1, Some(two.parse().unwrap()));
    let (of_none, _) = mission_of(&store, "None", 1, None);
    let reviewer_of = |mission: MissionId| session(&store, mission, Role::Reviewer, &[]);
    let (ses_one, ses_two, ses_none) = (
        reviewer_of(of_one).to_string(),
        reviewer_of(of_two).to_string(),
        reviewer_of(of_none).to_string(),
    );
    let author_ses = session(&store, of_none, Role::Author, &[]).to_string();
    let coder_ses = session(&store, of_one, Role::Coder, &[]).to_string();
    let fixer_ses = session(&store, of_one, Role::Fixer, &[]).to_string();

    // The human is bound by nothing.
    restored_with_a_file(&repo, &id);
    let run = run(&repo.path, &["drive", "save", &id]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    remove_folder(&folder(&repo.path, &id));
    std::fs::remove_file(repo.path.join(".minifactory/heads").join(&id)).unwrap();

    saves(&repo, &id, "author", None, true);
    saves(&repo, &id, "author", Some(&author_ses), true);
    saves(&repo, &id, "reviewer", Some(&ses_one), true);
    saves(&repo, &id, "reviewer", Some(&ses_two), false);
    saves(&repo, &id, "reviewer", Some(&ses_none), false);
    saves(&repo, &id, "reviewer", None, false);
    // A variable that names no session, or is no identifier, binds like none.
    saves(&repo, &id, "reviewer", Some("SES-0099"), false);
    saves(&repo, &id, "reviewer", Some("garbage"), false);
    saves(&repo, &id, "coder", Some(&coder_ses), false);
    saves(&repo, &id, "coder", None, false);
    saves(&repo, &id, "fixer", Some(&fixer_ses), false);
}

#[test]
fn a_session_drive_is_saved_from_its_session_only() {
    let repo = Repo::new();
    let store = repo.store();
    let (mission, _) = mission_of(&store, "Work", 1, None);
    let mine = session(&store, mission, Role::Coder, &[]).to_string();
    let other = session(&store, mission, Role::Coder, &[]).to_string();
    let id = create_scope(&repo.path, "scratch", "session", &["--session", &mine]).json()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    saves(&repo, &id, "coder", Some(&mine), true);
    saves(&repo, &id, "coder", Some(&other), false);
    saves(&repo, &id, "coder", None, false);
    saves(&repo, &id, "reviewer", Some(&mine), false);
}

#[test]
fn a_project_and_a_mission_drive_do_not_read_the_session_variable() {
    let repo = Repo::new();
    let store = repo.store();
    let (mission, _) = mission_of(&store, "Work", 1, None);
    let other = session(&store, mission, Role::Reviewer, &[]).to_string();
    let project = create_scope(&repo.path, "refs", "project", &[]).json()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let work = create_scope(&repo.path, "work", "mission", &["--writer", "coder"]).json()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for session in [None, Some(other.as_str()), Some("garbage")] {
        saves(&repo, &project, "reviewer", session, true);
        saves(&repo, &project, "coder", session, false);
        saves(&repo, &work, "coder", session, true);
        saves(&repo, &work, "reviewer", session, false);
    }
}
