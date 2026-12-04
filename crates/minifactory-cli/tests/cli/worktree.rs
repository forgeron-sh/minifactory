//! MIS-0030 milestone 2: `minifactory worktree`, through the binary (DEC-0022).

use std::path::PathBuf;

use minifactory_model::{Drive, DriveEvent, DriveId, Mission, MissionId, MissionSnapshot};
use minifactory_store::Record;

use crate::common::*;
use crate::drive::{code_commit, files_of, folder};

const ROLES: [&str; 4] = ["author", "coder", "reviewer", "fixer"];
const BRANCH: &str = "refs/heads/minifactory/MIS-0001";

/// A repository with a commit, two shared drives (DRV-0001 saved once with `notes.md`,
/// DRV-0002 never saved) and MIS-0001, which declares both.
fn setup() -> Repo {
    let repo = Repo::new();
    code_commit(&repo);
    for name in ["saved", "unsaved"] {
        step(
            &repo.path,
            &[
                "drive", "create", "--name", name, "--scope", "shared", "--layout", "free",
            ],
        );
    }
    write_file(&folder(&repo.path, "DRV-0001"), "notes.md", "saved notes\n");
    step(&repo.path, &["drive", "save", "DRV-0001"]);
    add_mission(&repo, vec![DriveId::new(1), DriveId::new(2)]);
    repo
}

fn add_mission(repo: &Repo, drives: Vec<DriveId>) {
    let store = repo.store();
    let id = store.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
    let mut mission = Mission::new(id, "Worktree");
    mission.drives = drives;
    store
        .append::<MissionSnapshot>(id, None, &Record::Created(mission), HUMAN_ACTOR)
        .unwrap();
}

/// Where the worktree of MIS-0001 is.
fn wt_path(repo: &Repo) -> PathBuf {
    repo.path
        .canonicalize()
        .unwrap()
        .join(".minifactory/worktrees/MIS-0001")
}

/// The main worktree's tracked state and HEAD. Untracked files are left out: the drives'
/// folders of the main worktree are untracked until the first add excludes them.
fn main_state(repo: &Repo) -> (String, String) {
    (
        repo.git(&["status", "--porcelain", "--untracked-files=no"]),
        repo.git(&["rev-parse", "HEAD"]),
    )
}

fn branch(repo: &Repo) -> String {
    repo.git(&["for-each-ref", "--format=%(objectname)", BRANCH])
}

#[test]
fn an_add_restores_each_drive_of_the_mission_in_the_worktree() {
    let repo = setup();
    let before = main_state(&repo);
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let path = wt_path(&repo);
    assert!(path.is_dir());
    assert!(
        run.stdout.contains(path.to_str().unwrap()),
        "{}",
        run.stdout
    );
    assert!(run.stdout.contains("created"), "{}", run.stdout);
    assert!(
        run.stdout.contains("DRV-0001") && run.stdout.contains("DRV-0002"),
        "{}",
        run.stdout
    );
    assert!(!branch(&repo).is_empty());
    let saved = files_of(&folder(&path, "DRV-0001"));
    assert_eq!(saved.len(), 1, "{saved:?}");
    assert_eq!(saved["notes.md"], b"saved notes\n");
    let never = folder(&path, "DRV-0002");
    assert!(never.is_dir(), "a never-saved drive is an empty folder");
    assert!(files_of(&never).is_empty());
    assert_eq!(main_state(&repo), before);
}

#[test]
fn a_second_add_leaves_a_file_written_in_a_drive_folder_in_place() {
    let repo = setup();
    step_text(&repo, &["worktree", "MIS-0001"]);
    let path = wt_path(&repo);
    write_file(&folder(&path, "DRV-0001"), "extra.md", "unsaved\n");
    write_file(&folder(&path, "DRV-0001"), "notes.md", "edited\n");
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("exists"), "{}", run.stdout);
    let files = files_of(&folder(&path, "DRV-0001"));
    assert_eq!(files["extra.md"], b"unsaved\n");
    assert_eq!(files["notes.md"], b"edited\n");
}

/// `Cleaned` on drive `id`, written with git as a history written by hand would be: the
/// store's own `append` refuses the event, since `clean_drive` writes it.
fn clean_by_hand(repo: &Repo, id: DriveId) {
    use minifactory_model::Snapshot;
    use std::io::Write;
    use std::process::{Command, Stdio};

    let entry = repo.store().read::<Drive>(id).unwrap().unwrap();
    let event = DriveEvent::Cleaned { at: at(5) };
    let state = entry.snapshot.apply(&event).unwrap();
    let blob = |text: String| {
        let mut child = Command::new("git")
            .current_dir(&repo.path)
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
        let output = child.wait_with_output().unwrap();
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    let event = blob(serde_json::to_string(&Record::<Drive, DriveEvent>::Event(event)).unwrap());
    let state = blob(serde_json::to_string(&state).unwrap());
    let mut mktree = Command::new("git")
        .current_dir(&repo.path)
        .arg("mktree")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    mktree
        .stdin
        .take()
        .unwrap()
        .write_all(
            format!("100644 blob {event}\tevent.json\n100644 blob {state}\tstate.json\n")
                .as_bytes(),
        )
        .unwrap();
    let tree = String::from_utf8(mktree.wait_with_output().unwrap().stdout).unwrap();
    let parent = entry.head.to_string();
    let commit = repo.git(&[
        "commit-tree",
        tree.trim(),
        "-p",
        &parent,
        "-m",
        "written by a test",
    ]);
    repo.git(&[
        "update-ref",
        &format!("refs/minifactory/drives/{id}"),
        &commit,
    ]);
}

fn step_text(repo: &Repo, args: &[&str]) -> Run {
    let run = repo.run(args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    run
}

#[test]
fn a_cleaned_drive_is_skipped_with_one_warning_naming_it() {
    let repo = setup();
    clean_by_hand(&repo, DriveId::new(2));
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(lines.len(), 1, "{:?}", run.stderr);
    assert!(lines[0].contains("DRV-0002"), "{}", lines[0]);
    assert!(
        !folder(&wt_path(&repo), "DRV-0002").exists(),
        "a cleaned drive got a folder"
    );
    assert!(folder(&wt_path(&repo), "DRV-0001").is_dir());
}

#[test]
fn a_mission_that_does_not_exist_is_refused_with_nothing_made() {
    let repo = setup();
    let before = refs(&repo.path);
    let run = repo.run(&["worktree", "MIS-0099"]);
    assert!(run.assert_one_line_error().contains("MIS-0099"));
    assert!(!repo.path.join(".minifactory/worktrees").exists());
    assert_eq!(refs(&repo.path), before);
    assert_eq!(
        repo.git(&["for-each-ref", "refs/heads/minifactory"]),
        "",
        "a branch was made"
    );
}

#[test]
fn an_agent_role_is_refused_with_nothing_made() {
    let repo = setup();
    for role in ROLES {
        for args in [
            &["worktree", "MIS-0001"][..],
            &["worktree", "MIS-0001", "--remove"][..],
        ] {
            let run = run_as(&repo.path, role, args);
            let line = run.assert_one_line_refusal();
            assert!(line.contains("minifactory worktree"), "{role}: {line}");
            assert!(line.contains(&format!("agent:{role}")), "{role}: {line}");
        }
    }
    assert!(!repo.path.join(".minifactory/worktrees").exists());
    assert_eq!(branch(&repo), "");
}

#[test]
fn an_agent_role_may_not_remove_an_existing_worktree() {
    let repo = setup();
    step_text(&repo, &["worktree", "MIS-0001"]);
    let run = run_as(&repo.path, "coder", &["worktree", "MIS-0001", "--remove"]);
    run.assert_one_line_refusal();
    assert!(wt_path(&repo).is_dir());
}

#[cfg(unix)]
#[test]
fn run_dry_run_started_in_the_worktree_plans_the_launch_of_the_repositorys_mission() {
    let setup = crate::run::Setup::new();
    code_commit(&setup.repo);
    step_text(&setup.repo, &["worktree", "MIS-0001"]);
    let path = wt_path(&setup.repo);
    let run = setup.run_with(
        &path,
        None,
        &[],
        &[
            "run",
            "MIS-0001",
            "--launch",
            "coder",
            "--lane",
            "full",
            "--dry-run",
        ],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout.contains("You are the coder of MIS-0001"),
        "{}",
        run.stdout
    );
    assert!(!setup.ran(), "a dry run launched the agent");
}

fn unsaved_in_worktree(repo: &Repo) -> PathBuf {
    step_text(repo, &["worktree", "MIS-0001"]);
    let path = wt_path(repo);
    write_file(&folder(&path, "DRV-0001"), "new.md", "never saved\n");
    path
}

#[test]
fn remove_is_refused_while_a_drive_folder_holds_unsaved_changes() {
    let repo = setup();
    let path = unsaved_in_worktree(&repo);
    let run = repo.run(&["worktree", "MIS-0001", "--remove"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("DRV-0001"), "{line}");
    assert!(line.contains("minifactory drive save"), "{line}");
    assert!(path.is_dir());
    assert_eq!(
        std::fs::read(folder(&path, "DRV-0001").join("new.md")).unwrap(),
        b"never saved\n"
    );
}

#[test]
fn remove_succeeds_once_the_drives_are_saved_and_keeps_the_branch() {
    let repo = setup();
    let path = unsaved_in_worktree(&repo);
    let before = main_state(&repo);
    let kept = branch(&repo);
    let save = run(&path, &["drive", "save", "DRV-0001"]);
    assert_eq!(save.code, 0, "{}", save.stderr);
    let run = repo.run(&["worktree", "MIS-0001", "--remove"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("removed"), "{}", run.stdout);
    assert!(!path.exists());
    assert_eq!(branch(&repo), kept);
    assert_eq!(main_state(&repo), before);
    // The save reached the shared content ref.
    let again = repo.run(&["drive", "restore", "DRV-0001"]);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(
        files_of(&folder(&repo.path, "DRV-0001")).contains_key("new.md"),
        "the save was lost"
    );
}

#[test]
fn remove_is_refused_while_the_worktree_holds_uncommitted_code() {
    let repo = setup();
    step_text(&repo, &["worktree", "MIS-0001"]);
    let path = wt_path(&repo);
    write_file(&path, "src.rs", "wip\n");
    let run = repo.run(&["worktree", "MIS-0001", "--remove"]);
    assert!(run.assert_one_line_error().contains("src.rs"));
    assert!(path.join("src.rs").is_file());
}

#[test]
fn remove_with_no_worktree_succeeds() {
    let repo = setup();
    let run = repo.run(&["worktree", "MIS-0001", "--remove"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(!wt_path(&repo).exists());
}

#[test]
fn json_prints_the_path_the_state_and_the_drives_for_an_add_and_the_removal_for_a_remove() {
    let repo = setup();
    let path = wt_path(&repo);
    let added = repo.run(&["--json", "worktree", "MIS-0001"]).json();
    assert_eq!(added["mission"], "MIS-0001", "{added}");
    assert_eq!(added["path"], path.to_str().unwrap(), "{added}");
    assert_eq!(added["created"], true, "{added}");
    let drives = added["drives"].as_array().unwrap();
    let ids: Vec<&str> = drives.iter().map(|d| d["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["DRV-0001", "DRV-0002"], "{added}");
    assert!(drives.iter().all(|d| d["restored"] == true), "{added}");
    let again = repo.run(&["--json", "worktree", "MIS-0001"]).json();
    assert_eq!(again["created"], false, "{again}");
    assert!(
        again["drives"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["restored"] == false),
        "{again}"
    );
    let removed = repo
        .run(&["--json", "worktree", "MIS-0001", "--remove"])
        .json();
    assert_eq!(removed["mission"], "MIS-0001", "{removed}");
    assert_eq!(removed["path"], path.to_str().unwrap(), "{removed}");
    assert_eq!(removed["removed"], true, "{removed}");
    let none = repo
        .run(&["--json", "worktree", "MIS-0001", "--remove"])
        .json();
    assert_eq!(none["removed"], false, "{none}");
}

// Fix round 1: the mission's own drive is restored, and checked on remove, like the others.

/// A repository with a commit and MIS-0001 made by `mission new`, so DRV-0001 is its own
/// drive, saved once with `findings/a.md`. No drive is declared.
fn own_setup() -> Repo {
    let repo = Repo::new();
    code_commit(&repo);
    let plan = plan_file(&repo.outside(), "own-plan", &plan_text("Own", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    write_file(
        &folder(&repo.path, "DRV-0001"),
        "findings/a.md",
        "own notes\n",
    );
    step(&repo.path, &["drive", "save", "DRV-0001"]);
    repo
}

#[test]
fn an_add_restores_the_missions_own_drive_in_the_worktree() {
    let repo = own_setup();
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let files = files_of(&folder(&wt_path(&repo), "DRV-0001"));
    assert_eq!(files.len(), 1, "{files:?}");
    assert_eq!(files["findings/a.md"], b"own notes\n");
    assert!(run.stdout.contains("DRV-0001"), "{}", run.stdout);
}

#[test]
fn a_second_add_leaves_an_unsaved_file_in_the_own_drive_folder() {
    let repo = own_setup();
    step_text(&repo, &["worktree", "MIS-0001"]);
    let own = folder(&wt_path(&repo), "DRV-0001");
    write_file(&own, "findings/extra.md", "unsaved\n");
    step_text(&repo, &["worktree", "MIS-0001"]);
    let files = files_of(&own);
    assert_eq!(files["findings/extra.md"], b"unsaved\n");
    assert_eq!(files["findings/a.md"], b"own notes\n");
}

#[test]
fn a_cleaned_own_drive_gets_one_warning_naming_it() {
    let repo = own_setup();
    clean_by_hand(&repo, DriveId::new(1));
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(lines.len(), 1, "{:?}", run.stderr);
    assert!(lines[0].contains("DRV-0001"), "{}", lines[0]);
    assert!(!folder(&wt_path(&repo), "DRV-0001").exists());
}

#[test]
fn remove_is_refused_for_an_unsaved_file_in_the_own_drive_until_it_is_saved() {
    let repo = own_setup();
    step_text(&repo, &["worktree", "MIS-0001"]);
    let path = wt_path(&repo);
    write_file(
        &folder(&path, "DRV-0001"),
        "findings/new.md",
        "never saved\n",
    );
    let refused = repo.run(&["worktree", "MIS-0001", "--remove"]);
    let line = refused.assert_one_line_error();
    assert!(line.contains("DRV-0001"), "{line}");
    assert!(line.contains("minifactory drive save"), "{line}");
    assert!(path.is_dir());
    let save = run(&path, &["drive", "save", "DRV-0001"]);
    assert_eq!(save.code, 0, "{}", save.stderr);
    let removed = repo.run(&["worktree", "MIS-0001", "--remove"]);
    assert_eq!(removed.code, 0, "{}", removed.stderr);
    assert!(!path.exists());
}

#[test]
fn an_own_drive_also_declared_is_restored_once_and_listed_first_in_json() {
    let repo = Repo::new();
    code_commit(&repo);
    step(
        &repo.path,
        &[
            "drive", "create", "--name", "shared", "--scope", "shared", "--layout", "free",
        ],
    );
    let store = repo.store();
    let id = store.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
    let own = store.allocate::<DriveId>(HUMAN_ACTOR).unwrap();
    let mut mission = Mission::new(id, "Both");
    mission.drive = Some(own);
    mission.drives = vec![DriveId::new(1), own, DriveId::new(1)];
    store
        .create_mission_with_drive(&mission, &Drive::for_mission(own, id), HUMAN_ACTOR)
        .unwrap();
    let added = repo.run(&["--json", "worktree", "MIS-0001"]).json();
    let ids: Vec<&str> = added["drives"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["DRV-0002", "DRV-0001"], "{added}");
    assert!(
        added["drives"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["restored"] == true),
        "{added}"
    );
}

#[test]
fn a_save_over_lowered_caps_names_the_caps_command_and_a_raise_lets_the_add_pass() {
    let repo = setup();
    step(&repo.path, &["drive", "caps", "DRV-0001", "--bytes", "10"]);
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 1, "{}", run.stdout);
    let line = run.assert_one_line_error();
    assert!(line.contains("over the cap of 10"), "{line}");
    assert!(
        line.contains("minifactory drive caps DRV-0001 --bytes"),
        "{line}"
    );
    assert!(line.contains("then runs this command again"), "{line}");
    step(&repo.path, &["drive", "caps", "DRV-0001", "--bytes", "100"]);
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let saved = files_of(&folder(&wt_path(&repo), "DRV-0001"));
    assert_eq!(saved["notes.md"], b"saved notes\n");
}

/// The marker of drive `id` in the worktree, removed as a crash between a restore's
/// rename and its marker would leave it.
fn remove_marker(repo: &Repo, id: &str) {
    let marker = wt_path(repo).join(".minifactory/heads").join(id);
    assert!(marker.is_file(), "{}", marker.display());
    std::fs::remove_file(marker).unwrap();
}

#[test]
fn a_drive_folder_with_no_marker_and_no_entry_is_restored() {
    let repo = setup();
    step_text(&repo, &["worktree", "MIS-0001"]);
    remove_marker(&repo, "DRV-0002");
    let run = repo.run(&["--json", "worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    let drives = json["drives"].as_array().unwrap();
    let second = drives.iter().find(|d| d["id"] == "DRV-0002").unwrap();
    assert_eq!(second["restored"], true, "{json}");
    assert!(wt_path(&repo).join(".minifactory/heads/DRV-0002").is_file());
}

#[test]
fn a_drive_folder_with_no_marker_and_an_entry_is_kept_with_a_warning() {
    let repo = setup();
    step_text(&repo, &["worktree", "MIS-0001"]);
    let here = folder(&wt_path(&repo), "DRV-0001");
    write_file(&here, "notes.md", "edited\n");
    write_file(&here, "extra.md", "unsaved\n");
    remove_marker(&repo, "DRV-0001");
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout
            .lines()
            .any(|line| line == format!("drive DRV-0001 kept {}", here.display())),
        "{}",
        run.stdout
    );
    let warning = run.stderr.trim_end();
    assert_eq!(warning.lines().count(), 1, "{warning}");
    assert!(warning.contains("DRV-0001"), "{warning}");
    assert!(warning.contains(&here.display().to_string()), "{warning}");
    assert!(warning.contains("no restore marker"), "{warning}");
    let files = files_of(&here);
    assert_eq!(files["notes.md"], b"edited\n");
    assert_eq!(files["extra.md"], b"unsaved\n");
    let json = repo.run(&["--json", "worktree", "MIS-0001"]).json();
    let first = json["drives"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["id"] == "DRV-0001")
        .unwrap()
        .clone();
    assert_eq!(first["restored"], false);
}

// MIS-0085 milestone 5: the worktree of a mission of an initiative restores the drive of
// that initiative (DEC-0048), after the mission's own and declared drives.

use minifactory_model::InitiativeId;

/// A repository with a commit, the project drive DRV-0001 saved once, INI-0001 active
/// with its drive DRV-0002 saved once, and MIS-0001 naming INI-0001 and declaring
/// `declares`. Returns the repository.
fn with_initiative_drive(declares: Vec<DriveId>) -> Repo {
    let repo = Repo::new();
    code_commit(&repo);
    step(
        &repo.path,
        &[
            "drive", "create", "--name", "refs", "--scope", "project", "--layout", "free",
        ],
    );
    write_file(&folder(&repo.path, "DRV-0001"), "refs.md", "project\n");
    step(&repo.path, &["drive", "save", "DRV-0001"]);
    let initiative = crate::drive::bare_initiative(&repo);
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
            &initiative,
            "--layout",
            "free",
        ],
    );
    write_file(&folder(&repo.path, "DRV-0002"), "goal.md", "initiative\n");
    step(&repo.path, &["drive", "save", "DRV-0002"]);
    mission_naming(&repo, Some(initiative.parse().unwrap()), declares);
    repo
}

fn mission_naming(repo: &Repo, initiative: Option<InitiativeId>, drives: Vec<DriveId>) {
    let store = repo.store();
    let id = store.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
    let mut mission = Mission::new(id, "Worktree");
    mission.initiative = initiative;
    mission.drives = drives;
    store
        .append::<MissionSnapshot>(id, None, &Record::Created(mission), HUMAN_ACTOR)
        .unwrap();
}

/// The `drive DRV-n restored` and `kept` lines of an add, in order.
fn drive_lines(run: &Run) -> Vec<String> {
    run.stdout
        .lines()
        .filter(|line| line.starts_with("drive "))
        .map(|line| {
            line.split_whitespace()
                .take(3)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

#[test]
fn the_initiatives_drive_is_restored_after_the_missions_own_and_declared_ones() {
    let repo = with_initiative_drive(vec![DriveId::new(1)]);
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        drive_lines(&run),
        ["drive DRV-0001 restored", "drive DRV-0002 restored"]
    );
    let path = wt_path(&repo);
    assert_eq!(
        files_of(&folder(&path, "DRV-0002"))["goal.md"],
        b"initiative\n"
    );
    let json = repo.run(&["worktree", "MIS-0001", "--json"]).json();
    let ids: Vec<&str> = json["drives"]
        .as_array()
        .unwrap()
        .iter()
        .map(|drive| drive["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["DRV-0001", "DRV-0002"]);
}

#[test]
fn a_drive_the_mission_declares_and_the_initiative_owns_is_restored_once() {
    let repo = with_initiative_drive(vec![DriveId::new(2), DriveId::new(1)]);
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        drive_lines(&run),
        ["drive DRV-0002 restored", "drive DRV-0001 restored"]
    );
}

#[test]
fn a_cleaned_initiative_drive_is_skipped_with_one_warning_naming_it() {
    let repo = with_initiative_drive(vec![DriveId::new(1)]);
    clean_by_hand(&repo, DriveId::new(2));
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(lines.len(), 1, "{:?}", run.stderr);
    assert!(
        lines[0].contains("DRV-0002") && lines[0].contains("cleaned"),
        "{}",
        lines[0]
    );
    assert_eq!(drive_lines(&run), ["drive DRV-0001 restored"]);
    assert!(!folder(&wt_path(&repo), "DRV-0002").exists());
}

#[test]
fn a_mission_of_no_initiative_or_of_one_without_a_drive_restores_what_it_did_before() {
    // No initiative: only the declared drive, though an initiative drive exists.
    let repo = with_initiative_drive(vec![]);
    mission_naming(&repo, None, vec![DriveId::new(1)]);
    let run = repo.run(&["worktree", "MIS-0002"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(drive_lines(&run), ["drive DRV-0001 restored"]);
    assert_eq!(run.stderr, "");
    // An initiative with no drive.
    let bare = crate::drive::bare_initiative(&repo);
    mission_naming(&repo, Some(bare.parse().unwrap()), vec![DriveId::new(1)]);
    let run = repo.run(&["worktree", "MIS-0003"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(drive_lines(&run), ["drive DRV-0001 restored"]);
    assert_eq!(run.stderr, "");
}

// MIS-0090 milestone 4: `worktree` restores a mission's session drives after the
// initiative's, and checks them before a removal (DEC-0052).

use crate::run::{CODER, Setup};
use minifactory_model::{Role, Session, SessionId};

/// A repository with a commit and a ready MIS-0001, run twice by the coder: its own drive
/// is DRV-0001, and the drives of SES-0001 and SES-0002 are DRV-0002 and DRV-0003.
fn after_two_sessions() -> Setup {
    let setup = Setup::new();
    code_commit(&setup.repo);
    for _ in 0..2 {
        let run = setup.run(&CODER);
        assert_eq!(run.code, 0, "{}", run.stderr);
    }
    setup
}

/// Session `n` of MIS-0001 with its own drive `drive`, written through the store.
fn session_with_drive(repo: &Repo, n: u32, drive: u32) {
    let store = repo.store();
    let session = SessionId::new(n);
    let drive = DriveId::new(drive);
    store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Session>(
            session,
            None,
            &Record::Created(
                Session::start(
                    session,
                    MissionId::new(1),
                    Role::Coder,
                    "box",
                    at(1_000),
                    300,
                )
                .unwrap(),
            ),
            HUMAN_ACTOR,
        )
        .unwrap();
    while store.allocate::<DriveId>(HUMAN_ACTOR).unwrap() < drive {}
    store
        .append::<Drive>(
            drive,
            None,
            &Record::Created(Drive::for_session(
                drive,
                session.to_string(),
                session,
                Role::Coder,
            )),
            HUMAN_ACTOR,
        )
        .unwrap();
}

#[test]
fn an_add_restores_the_session_drives_of_the_mission_after_its_own() {
    let setup = after_two_sessions();
    let repo = &setup.repo;
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        drive_lines(&run),
        [
            "drive DRV-0001 restored",
            "drive DRV-0002 restored",
            "drive DRV-0003 restored"
        ]
    );
    let path = wt_path(repo);
    for id in ["DRV-0002", "DRV-0003"] {
        let here = folder(&path, id);
        assert!(here.is_dir(), "{id}");
        assert!(files_of(&here).is_empty(), "{id}");
    }
    let json = repo.run(&["worktree", "MIS-0001", "--json"]).json();
    let ids: Vec<&str> = json["drives"]
        .as_array()
        .unwrap()
        .iter()
        .map(|drive| drive["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["DRV-0001", "DRV-0002", "DRV-0003"]);
}

#[test]
fn a_cleaned_session_drive_is_skipped_with_its_line() {
    let setup = after_two_sessions();
    let repo = &setup.repo;
    clean_by_hand(repo, DriveId::new(2));
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(lines.len(), 1, "{:?}", run.stderr);
    assert!(
        lines[0].contains("DRV-0002") && lines[0].contains("cleaned"),
        "{}",
        lines[0]
    );
    assert_eq!(
        drive_lines(&run),
        ["drive DRV-0001 restored", "drive DRV-0003 restored"]
    );
    assert!(!folder(&wt_path(repo), "DRV-0002").exists());
}

#[test]
fn a_session_drive_the_mission_declares_is_restored_once() {
    let repo = Repo::new();
    code_commit(&repo);
    session_with_drive(&repo, 1, 1);
    add_mission(&repo, vec![DriveId::new(1)]);
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(drive_lines(&run), ["drive DRV-0001 restored"]);
    // And listed once in JSON.
    let json = repo.run(&["worktree", "MIS-0001", "--json"]).json();
    assert_eq!(json["drives"].as_array().unwrap().len(), 1, "{json}");
}

#[test]
fn the_session_drives_come_after_the_initiatives() {
    let repo = with_initiative_drive(vec![]);
    session_with_drive(&repo, 1, 3);
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        drive_lines(&run),
        ["drive DRV-0002 restored", "drive DRV-0003 restored"]
    );
}

#[test]
fn a_session_drive_of_another_mission_is_not_restored() {
    let repo = Repo::new();
    code_commit(&repo);
    add_mission(&repo, vec![]);
    // SES-0001 belongs to MIS-0002.
    let store = repo.store();
    store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Session>(
            SessionId::new(1),
            None,
            &Record::Created(
                Session::start(
                    SessionId::new(1),
                    MissionId::new(2),
                    Role::Coder,
                    "box",
                    at(1_000),
                    300,
                )
                .unwrap(),
            ),
            HUMAN_ACTOR,
        )
        .unwrap();
    store.allocate::<DriveId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Drive>(
            DriveId::new(1),
            None,
            &Record::Created(Drive::for_session(
                DriveId::new(1),
                "SES-0001",
                SessionId::new(1),
                Role::Coder,
            )),
            HUMAN_ACTOR,
        )
        .unwrap();
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(drive_lines(&run), Vec::<String>::new());
}

#[test]
fn remove_is_refused_while_a_session_drive_holds_an_unsaved_file() {
    let setup = after_two_sessions();
    let repo = &setup.repo;
    step_text(repo, &["worktree", "MIS-0001"]);
    let path = wt_path(repo);
    write_file(&folder(&path, "DRV-0003"), "never-saved.md", "lost?\n");
    let refused = repo.run(&["worktree", "MIS-0001", "--remove"]);
    let line = refused.assert_one_line_error();
    assert!(line.contains("DRV-0003"), "{line}");
    assert!(line.contains("minifactory drive save"), "{line}");
    assert!(path.is_dir(), "nothing was removed");
    assert_eq!(
        std::fs::read(folder(&path, "DRV-0003").join("never-saved.md")).unwrap(),
        b"lost?\n"
    );
    // Saved, the worktree goes.
    let save = run(&path, &["drive", "save", "DRV-0003"]);
    assert_eq!(save.code, 0, "{}", save.stderr);
    let removed = repo.run(&["worktree", "MIS-0001", "--remove"]);
    assert_eq!(removed.code, 0, "{}", removed.stderr);
    assert!(!path.exists());
}

// MIS-0095 milestone 4 (NB-0158): a file where a drive's folder should be is an entry.

#[test]
fn a_file_where_a_drive_folder_should_be_is_kept_with_the_warning() {
    let repo = setup();
    step_text(&repo, &["worktree", "MIS-0001"]);
    let here = folder(&wt_path(&repo), "DRV-0001");
    std::fs::remove_dir_all(&here).unwrap();
    std::fs::write(&here, b"a plain file\n").unwrap();
    remove_marker(&repo, "DRV-0001");
    let run = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout
            .lines()
            .any(|line| line == format!("drive DRV-0001 kept {}", here.display())),
        "{}",
        run.stdout
    );
    let warning = run.stderr.trim_end();
    assert_eq!(warning.lines().count(), 1, "{warning}");
    assert!(warning.contains("no restore marker"), "{warning}");
    assert_eq!(std::fs::read(&here).unwrap(), b"a plain file\n");
}
