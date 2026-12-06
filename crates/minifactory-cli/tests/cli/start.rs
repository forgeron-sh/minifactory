//! MIS-0267 milestone 1: `minifactory start` writes the workspace of DEC-0115 under
//! `.minifactory/` of the worktree, read-only and never committed.

use std::collections::BTreeMap;
use std::path::Path;

use minifactory_model::{
    Declaration, Milestone, MilestoneId, MilestoneSnapshot, Mission, MissionId, MissionSnapshot,
};
use minifactory_store::Record;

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

// MIS-0268 milestone 1: the role's method is a skill `start` loads next to the workspace
// (DEC-0116), kept out of commits, and a tool with no skills folder gets a file instead.

/// `start` run with `config` as the `agent.toml` of a fresh configuration directory.
fn start_with(repo: &Repo, config: Option<&str>, args: &[&str]) -> Run {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("minifactory");
    std::fs::create_dir_all(&home).unwrap();
    if let Some(text) = config {
        std::fs::write(home.join("agent.toml"), text).unwrap();
    }
    let output = minifactory(&repo.path)
        .env("XDG_CONFIG_HOME", dir.path())
        .arg("start")
        .arg("MIS-0001")
        .args(args)
        .output()
        .unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

const CODEX: &str = "command = [\"codex\", \"exec\"]\nprompt = \"p\"\n";

fn repo_with_mission() -> Repo {
    let repo = Repo::new();
    mission(&repo.store(), "Start", 1);
    repo
}

#[test]
fn start_as_coder_writes_the_implement_mission_skill_and_git_does_not_see_it() {
    let repo = repo_with_mission();
    let run = start_with(&repo, None, &["--role", "coder"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let skill = repo
        .path
        .join(".claude/skills/minifactory-implement-mission/SKILL.md");
    let text = std::fs::read_to_string(&skill).unwrap();
    assert!(text.starts_with("---\nname: minifactory-implement-mission\ndescription: "));
    assert!(text.contains("You are the `coder`"));
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert!(!workspace(&repo).contains_key("INSTRUCTIONS.md"));
}

#[test]
fn each_agent_role_gets_its_own_skill_and_no_other() {
    for (role, skill) in [
        ("author", "minifactory-write-mission"),
        ("reviewer", "minifactory-review-mission"),
        ("fixer", "minifactory-apply-fixes"),
    ] {
        let repo = repo_with_mission();
        let run = start_with(&repo, None, &["--role", role]);
        assert_eq!(run.code, 0, "{role}: {}", run.stderr);
        let held: Vec<String> = std::fs::read_dir(repo.path.join(".claude/skills"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(held, [skill], "{role}");
        assert_eq!(repo.git(&["status", "--porcelain"]), "", "{role}");
    }
}

#[test]
fn a_session_started_again_leaves_one_skill_and_refresh_keeps_it() {
    let repo = repo_with_mission();
    for args in [
        &["--role", "coder"][..],
        &["--role", "coder"],
        &["--refresh"],
    ] {
        let run = start_with(&repo, None, args);
        assert_eq!(run.code, 0, "{}", run.stderr);
    }
    let folder = repo.path.join(".claude/skills");
    assert_eq!(std::fs::read_dir(folder).unwrap().count(), 1);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

#[test]
fn an_agent_declaring_a_skills_folder_gets_the_skill_there() {
    let repo = repo_with_mission();
    let config = format!("{CODEX}skills = \".codex/skills\"\n");
    let run = start_with(&repo, Some(&config), &["--role", "coder"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        repo.path
            .join(".codex/skills/minifactory-implement-mission/SKILL.md")
            .is_file()
    );
    assert!(!repo.path.join(".claude").exists());
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

#[test]
fn a_skills_folder_outside_the_worktree_is_refused() {
    let repo = repo_with_mission();
    for folder in ["../skills", "/tmp/skills", ""] {
        let config = format!("{CODEX}skills = \"{folder}\"\n");
        let run = start_with(&repo, Some(&config), &["--role", "coder"]);
        assert_eq!(run.code, 1, "{folder:?}");
        let line = run.assert_one_line_error();
        assert!(line.contains("skills"), "{line}");
    }
}

#[test]
fn an_agent_declaring_no_skills_folder_gets_instructions_md_and_the_readme_names_it() {
    let repo = repo_with_mission();
    let run = start_with(&repo, Some(CODEX), &["--role", "coder"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let files = workspace(&repo);
    let text = &files["INSTRUCTIONS.md"];
    assert!(text.contains("# Instructions for the coder"));
    assert!(files["README.md"].contains("INSTRUCTIONS.md"));
    assert!(!repo.path.join(".claude").exists());
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    // The same files after a refresh: the pointer is part of what is written.
    let again = start_with(&repo, Some(CODEX), &["--refresh", "--role", "coder"]);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(workspace(&repo), files);
}

#[test]
fn a_claude_command_without_a_skills_key_uses_the_claude_folder() {
    let repo = repo_with_mission();
    let config = "command = [\"claude\", \"-p\"]\nprompt = \"p\"\n";
    let run = start_with(&repo, Some(config), &["--role", "coder"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        repo.path
            .join(".claude/skills/minifactory-implement-mission/SKILL.md")
            .is_file()
    );
}

/// A mission whose `mission.md` lists `context`, in a repository that holds `files`
/// committed on its base.
fn with_context(files: &[(&str, &[u8])], context: &[&str]) -> Repo {
    let repo = Repo::new();
    for (path, bytes) in files {
        let target = repo.path.join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, bytes).unwrap();
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "base"]);
    let store = repo.store();
    let id = store.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
    let milestone = store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap();
    let mut definition = Mission::new(id, "Context");
    definition.context = context.iter().map(|path| (*path).to_owned()).collect();
    definition.milestones = vec![milestone];
    store
        .append::<MissionSnapshot>(id, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    store
        .append::<MilestoneSnapshot>(
            milestone,
            None,
            &Record::Created(Milestone::new(
                milestone,
                id,
                std::num::NonZeroU32::MIN,
                "one",
            )),
            HUMAN_ACTOR,
        )
        .unwrap();
    repo
}

/// MIS-0276 milestone 2: each listed file is written from the base, read-only, with its
/// path preserved; a file the base lacks is a placeholder naming it.
#[test]
fn start_writes_the_context_files_from_the_base_and_a_placeholder_for_a_missing_one() {
    let repo = with_context(
        &[("CLAUDE.md", b"rules\n"), ("docs/a/b.md", b"deep\n")],
        &["CLAUDE.md", "docs/a/b.md", "docs/gone.md"],
    );
    // The working tree moves after the base: the pack holds the base's file.
    std::fs::write(repo.path.join("CLAUDE.md"), "edited\n").unwrap();
    let run = repo.run(&["start", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let files = workspace(&repo);
    assert_eq!(files["context/CLAUDE.md"], "rules\n");
    assert_eq!(files["context/docs/a/b.md"], "deep\n");
    assert!(files["context/docs/gone.md"].contains("docs/gone.md"));
    assert!(files["README.md"].contains("`context/`"));
    for name in ["context/CLAUDE.md", "context/docs/a/b.md"] {
        let meta = std::fs::metadata(repo.path.join(".minifactory").join(name)).unwrap();
        assert!(meta.permissions().readonly(), "{name} is writable");
    }
}

/// MIS-0276 milestone 2: a file over the cap, or one that is not text, is replaced by a
/// note naming the path and why.
#[test]
fn a_context_file_over_the_cap_or_not_text_is_replaced_by_a_note() {
    let big = vec![b'x'; 262_145];
    let repo = with_context(
        &[("big.txt", &big), ("logo.png", &[0x89, 0x50, 0xff, 0xfe])],
        &["big.txt", "logo.png"],
    );
    let run = repo.run(&["start", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let files = workspace(&repo);
    let note = &files["context/big.txt"];
    assert!(
        note.contains("big.txt") && note.contains("262144"),
        "{note}"
    );
    assert!(note.len() < 1000, "the note holds no part of the file");
    let binary = &files["context/logo.png"];
    assert!(
        binary.contains("logo.png") && binary.contains("not text"),
        "{binary}"
    );
}
