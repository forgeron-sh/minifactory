//! MIS-0267 milestone 1: `minifactory start` writes the workspace of DEC-0115 under
//! `.minifactory/` of the worktree, read-only and never committed.

use std::collections::BTreeMap;
use std::path::Path;

use minifactory_model::Declaration;

use crate::common::*;

/// Every file under `dir`, by path relative to it, with its content.
fn tree(dir: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, at: &Path, found: &mut BTreeMap<String, String>) {
        for entry in std::fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, found);
            } else {
                let name = path.strip_prefix(root).unwrap().to_str().unwrap();
                found.insert(
                    name.replace('\\', "/"),
                    std::fs::read_to_string(&path).unwrap(),
                );
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(dir, dir, &mut found);
    found
}

fn workspace(repo: &Repo) -> BTreeMap<String, String> {
    tree(&repo.path.join(".minifactory"))
}

fn started() -> Repo {
    let repo = Repo::new();
    mission(&repo.store(), "Start", 2);
    let run = repo.run(&["start", "MIS-0001"]);
    assert_eq!(
        run.code, 0,
        "stdout: {}\nstderr: {}",
        run.stdout, run.stderr
    );
    repo
}

#[test]
fn start_writes_every_file_of_the_pack_read_only_and_git_does_not_see_the_folder() {
    let repo = Repo::new();
    mission(&repo.store(), "Start", 2);
    let run = repo.run(&["start", "MIS-0001"]);
    assert_eq!(
        run.code, 0,
        "stdout: {}\nstderr: {}",
        run.stdout, run.stderr
    );
    let readme = repo.path.join(".minifactory/README.md");
    assert_eq!(run.stdout.trim_end(), readme.to_str().unwrap());
    let files = workspace(&repo);
    for name in [
        "README.md",
        "mission.md",
        "milestones/01.md",
        "milestones/02.md",
    ] {
        assert!(files.contains_key(name), "{name} in {:?}", files.keys());
        let meta = std::fs::metadata(repo.path.join(".minifactory").join(name)).unwrap();
        assert!(meta.permissions().readonly(), "{name} is writable");
    }
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

#[test]
fn start_run_twice_gives_the_same_files() {
    let repo = started();
    let before = workspace(&repo);
    let run = repo.run(&["start", "MIS-0001"]);
    assert_eq!(
        run.code, 0,
        "stdout: {}\nstderr: {}",
        run.stdout, run.stderr
    );
    assert_eq!(workspace(&repo), before);
}

#[test]
fn refresh_rewrites_the_files_that_changed_and_removes_the_ones_that_went_away() {
    let repo = started();
    // A file of a milestone that no longer exists.
    let stale = repo.path.join(".minifactory/milestones/09.md");
    std::fs::write(&stale, "gone\n").unwrap();
    declare(
        &repo.store(),
        minifactory_model::MissionId::new(1),
        vec![Declaration::Validate],
    );
    let before = workspace(&repo);
    let run = repo.run(&["--json", "start", "MIS-0001", "--refresh"]);
    assert_eq!(
        run.code, 0,
        "stdout: {}\nstderr: {}",
        run.stdout, run.stderr
    );
    let value = run.json();
    assert_eq!(value["removed"], serde_json::json!(["milestones/09.md"]));
    assert_eq!(value["written"], serde_json::json!(["mission.md"]));
    let after = workspace(&repo);
    assert!(!after.contains_key("milestones/09.md"));
    assert_ne!(after["mission.md"], before["mission.md"]);
    assert_eq!(after["README.md"], before["README.md"]);
}

#[test]
fn start_names_the_mission_it_cannot_find() {
    let repo = Repo::new();
    let run = repo.run(&["start", "MIS-0042"]);
    run.assert_one_line_error();
    assert!(!repo.path.join(".minifactory").exists());
}

#[test]
fn a_commit_holding_a_path_of_the_workspace_is_refused_by_check() {
    let repo = Repo::new();
    write_file(
        &repo.path,
        "work/missions/MIS-0007-scratch/mission.md",
        "+++\nid = \"MIS-0007\"\ntitle = \"Scratch\"\ntouches = [\".minifactory/**\"]\n+++\n\n## Milestones\n\n1. **One.** The only one.\n",
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "-c",
        "user.name=T",
        "-c",
        "user.email=t@example.com",
        "commit",
        "-q",
        "-m",
        "base",
    ]);
    repo.git(&["branch", "-M", "main"]);
    repo.git(&["checkout", "-q", "-b", "mission"]);
    write_file(&repo.path, ".minifactory/mission.md", "brief\n");
    repo.git(&["add", "-f", ".minifactory/mission.md"]);
    repo.git(&[
        "-c",
        "user.name=T",
        "-c",
        "user.email=t@example.com",
        "commit",
        "-q",
        "-m",
        "MIS-0007 milestone 1 tests: one",
    ]);
    let run = repo.run(&["check", "mission", "MIS-0007", "--base", "main"]);
    assert_eq!(
        run.code, 1,
        "stdout: {}\nstderr: {}",
        run.stdout, run.stderr
    );
    assert!(
        run.stdout.lines().any(|line| line
            == ".minifactory/mission.md: the workspace is generated and never committed"),
        "{}",
        run.stdout
    );
}
