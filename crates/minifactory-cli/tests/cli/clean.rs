//! MIS-0018 milestone 4: `minifactory drive clean`, through the binary (DEC-0014).

use std::path::Path;

use minifactory_model::{
    Declaration, MAX_FIX_ROUNDS, MilestoneId, MissionId, MissionSnapshot, Resolution,
};

use crate::common::*;
use crate::drive::{files_of, folder};

const ROLES: [&str; 4] = ["author", "coder", "reviewer", "fixer"];

fn content(id: &str) -> String {
    format!("refs/minifactory/drive-content/{id}")
}

/// Mission `n`, created from a plan with its own drive, saved once by the human: DRV-000n
/// where nothing made a drive before it, the project drive `init` makes (MIS-0090) coming
/// first otherwise. Returns its milestones.
fn mission_with_drive(dir: &Path, n: u32) -> Vec<MilestoneId> {
    let outside = dir.parent().unwrap();
    let plan = plan_file(outside, &format!("plan-{n}"), &plan_text("Clean", &[]));
    step(dir, &["mission", "new", "--from", &plan]);
    let store = minifactory_store::Store::open(dir).unwrap();
    let mission = store
        .read::<MissionSnapshot>(MissionId::new(n))
        .unwrap()
        .unwrap()
        .snapshot
        .mission;
    let drive = mission.drive.unwrap().to_string();
    write_file(&folder(dir, &drive), "findings/a.md", "# A\n");
    step(dir, &["drive", "save", &drive]);
    mission.milestones
}

/// Mission `n` with its drive, found valid: done.
fn done(dir: &Path, n: u32) {
    let milestones = mission_with_drive(dir, n);
    let store = minifactory_store::Store::open(dir).unwrap();
    to_review(&store, MissionId::new(n), &milestones);
    declare(&store, MissionId::new(n), vec![Declaration::Valid]);
}

/// Mission `n` with its drive, refused after its last round and given up: abandoned.
fn abandoned(dir: &Path, n: u32) {
    let milestones = mission_with_drive(dir, n);
    let store = minifactory_store::Store::open(dir).unwrap();
    let id = MissionId::new(n);
    to_review(&store, id, &milestones);
    for round_number in 1..=MAX_FIX_ROUNDS {
        round(&store, id, round_number);
    }
    declare(
        &store,
        id,
        vec![
            not_valid(Vec::new()),
            Declaration::Resolve {
                resolution: Resolution::Abandoned,
            },
        ],
    );
}

/// Mission `n` with its drive, validated by the human: ready.
fn ready(dir: &Path, n: u32) {
    mission_with_drive(dir, n);
    step(dir, &["mission", "ready", &format!("MIS-{n:04}")]);
}

/// The permanent notebook drive, created by the human.
fn notebook(dir: &Path) {
    step(
        dir,
        &[
            "drive", "create", "--name", "notebook", "--scope", "shared", "--layout", "free",
        ],
    );
}

fn lines(run: &Run) -> Vec<&str> {
    run.stdout.lines().collect()
}

#[test]
fn one_drive_is_cleaned_and_its_folder_left() {
    let repo = Repo::new();
    done(&repo.path, 1);
    let drive_folder = folder(&repo.path, "DRV-0001");
    let before = files_of(&drive_folder);
    assert!(
        refs(&repo.path)
            .iter()
            .any(|r| r.starts_with(&content("DRV-0001")))
    );

    let run = step(&repo.path, &["drive", "clean", "DRV-0001"]);

    let line = run.stdout.trim_end();
    assert!(line.starts_with("cleaned DRV-0001 "), "{line}");
    assert!(
        line.ends_with(&drive_folder.display().to_string()),
        "{line}"
    );
    assert!(line.contains(" none "), "no authority: {line}");
    assert!(
        !refs(&repo.path)
            .iter()
            .any(|r| r.starts_with(&content("DRV-0001")))
    );
    // The folder is the user's: it is left as it was.
    assert_eq!(files_of(&drive_folder), before);

    let repo = Repo::new();
    done(&repo.path, 1);
    let run = step(&repo.path, &["--json", "drive", "clean", "DRV-0001"]);
    let json = run.json();
    assert_eq!(json["cleaned"][0]["id"], "DRV-0001");
    assert_eq!(
        json["cleaned"][0]["folder"],
        folder(&repo.path, "DRV-0001").display().to_string()
    );
    assert!(json["cleaned"][0]["content"].is_string(), "{json}");
    assert_eq!(json["skipped"], serde_json::json!([]));
    assert_eq!(json["authority"], serde_json::Value::Null);
    assert_eq!(json["reached"], false);
}

#[test]
fn with_an_authority_the_clean_reaches_it() {
    let pair = Pair::new();
    step(&pair.a, &["init", "--authority", "origin"]);
    done(&pair.a, 1);
    step(&pair.a, &["sync"]);
    assert!(
        Pair::refs(&pair.authority)
            .iter()
            .any(|r| r.starts_with(&content("DRV-0002")))
    );

    let run = step(&pair.a, &["--json", "drive", "clean", "DRV-0002"]);

    let json = run.json();
    assert_eq!(json["cleaned"][0]["id"], "DRV-0002");
    assert_eq!(json["authority"], "origin");
    assert_eq!(json["reached"], true);
    assert!(
        !Pair::refs(&pair.authority)
            .iter()
            .any(|r| r.starts_with(&content("DRV-0002")))
    );
    assert!(
        !refs(&pair.a)
            .iter()
            .any(|r| r.starts_with(&content("DRV-0002")))
    );

    // The text says so too, for a drive cleaned the same way.
    let pair = Pair::new();
    step(&pair.a, &["init", "--authority", "origin"]);
    done(&pair.a, 1);
    step(&pair.a, &["sync"]);
    let run = step(&pair.a, &["drive", "clean", "DRV-0002"]);
    assert!(run.stdout.contains(" origin "), "{}", run.stdout);
}

#[test]
fn all_eligible_drives_are_cleaned_and_the_others_listed() {
    let repo = Repo::new();
    done(&repo.path, 1);
    abandoned(&repo.path, 2);
    ready(&repo.path, 3);
    notebook(&repo.path);

    let run = crate::common::run(&repo.path, &["drive", "clean"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let text = lines(&run);
    assert_eq!(text.len(), 4, "{text:?}");
    assert!(text[0].starts_with("cleaned DRV-0001 "), "{text:?}");
    assert!(text[1].starts_with("cleaned DRV-0002 "), "{text:?}");
    assert!(text[2].starts_with("skipped DRV-0003 "), "{text:?}");
    assert!(
        text[2].contains("MIS-0003") && text[2].contains("ready"),
        "{text:?}"
    );
    assert!(text[3].starts_with("skipped DRV-0004 "), "{text:?}");
    assert!(text[3].contains("permanent"), "{text:?}");
    let left: Vec<String> = refs(&repo.path)
        .into_iter()
        .filter(|r| r.starts_with("refs/minifactory/drive-content/"))
        .map(|r| r.split(' ').next().unwrap().to_owned())
        .collect();
    assert_eq!(left, [content("DRV-0003")]);

    // Again: nothing left to clean, each drive listed with why.
    let run = crate::common::run(&repo.path, &["--json", "drive", "clean"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    assert_eq!(json["cleaned"], serde_json::json!([]));
    let skipped: Vec<(String, String)> = json["skipped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            (
                entry["id"].as_str().unwrap().to_owned(),
                entry["reason"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let ids: Vec<&str> = skipped.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, ["DRV-0001", "DRV-0002", "DRV-0003", "DRV-0004"]);
    assert!(skipped[0].1.contains("already cleaned"), "{skipped:?}");
    assert!(skipped[1].1.contains("already cleaned"), "{skipped:?}");
    assert!(skipped[3].1.contains("permanent"), "{skipped:?}");
}

/// Asserts the clean of `id` exits 1 with one line containing `expected`, writing nothing.
fn refused(dir: &Path, id: &str, expected: &str) {
    let before = refs(dir);
    let run = run(dir, &["drive", "clean", id]);
    let line = run.assert_one_line_error();
    assert!(line.contains(id) && line.contains(expected), "{line}");
    assert_eq!(refs(dir), before);
}

#[test]
fn a_permanent_drive_is_refused() {
    let repo = Repo::new();
    notebook(&repo.path);
    refused(&repo.path, "DRV-0001", "permanent");
}

#[test]
fn a_drive_of_a_ready_mission_is_refused() {
    let repo = Repo::new();
    ready(&repo.path, 1);
    refused(&repo.path, "DRV-0001", "ready");
}

#[test]
fn drive_clean_is_a_human_gate_refused_to_every_agent_role() {
    let repo = Repo::new();
    done(&repo.path, 1);
    let before = refs(&repo.path);
    for role in ROLES {
        for args in [&["drive", "clean", "DRV-0001"][..], &["drive", "clean"][..]] {
            let run = run_as(&repo.path, role, args);
            let line = run.assert_one_line_refusal();
            assert!(line.contains("minifactory drive clean"), "{role}: {line}");
            assert!(line.contains(&format!("agent:{role}")), "{role}: {line}");
            assert!(line.contains("human gate"), "{role}: {line}");
            assert_eq!(refs(&repo.path), before, "{role} {args:?} wrote something");
        }
    }
}

#[test]
fn restore_save_and_diff_refuse_a_cleaned_drive() {
    let repo = Repo::new();
    done(&repo.path, 1);
    step(&repo.path, &["drive", "clean", "DRV-0001"]);
    let before = refs(&repo.path);
    for args in [
        &["drive", "restore", "DRV-0001"][..],
        &["drive", "save", "DRV-0001"][..],
        &["diff", "DRV-0001"][..],
        &["diff", "DRV-0001", "--from", "0", "--to", "1"][..],
    ] {
        let run = run(&repo.path, args);
        let line = run.assert_one_line_error();
        assert!(line.contains("DRV-0001 was cleaned on"), "{args:?}: {line}");
        assert_eq!(refs(&repo.path), before, "{args:?}");
    }
}

#[test]
fn status_on_a_drive_not_cleaned_keeps_its_line_and_adds_a_null_cleaned() {
    let repo = Repo::new();
    done(&repo.path, 1);
    let run = repo.run(&["drive", "status", "DRV-0001"]);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(lines[0], "drive DRV-0001 unchanged", "{lines:?}");
    assert!(lines[1].starts_with("since "), "{lines:?}");
    assert_eq!(lines[2], "ref unmoved", "{lines:?}");
    let json = step(&repo.path, &["--json", "drive", "status", "DRV-0001"]).json();
    assert_eq!(
        json.get("cleaned"),
        Some(&serde_json::Value::Null),
        "{json}"
    );
    assert_eq!(json["id"], "DRV-0001");
    assert_eq!(json["moved"], false);
}

#[test]
fn status_on_a_cleaned_drive_says_so_with_or_without_its_folder() {
    for remove_folder in [false, true] {
        let repo = Repo::new();
        done(&repo.path, 1);
        step(&repo.path, &["drive", "clean", "DRV-0001"]);
        if remove_folder {
            std::fs::remove_dir_all(folder(&repo.path, "DRV-0001")).unwrap();
        }
        let before = refs(&repo.path);
        let run = step(&repo.path, &["drive", "status", "DRV-0001"]);
        let line = run.stdout.trim_end();
        let at = line
            .strip_prefix("drive DRV-0001 cleaned ")
            .unwrap_or_else(|| panic!("{line}"));
        assert!(!at.is_empty() && !at.contains('\n'), "{line}");
        assert_eq!(run.stdout.lines().count(), 1, "{}", run.stdout);
        let json = step(&repo.path, &["--json", "drive", "status", "DRV-0001"]).json();
        assert_eq!(json["id"], "DRV-0001");
        assert_eq!(json["cleaned"], at, "{json}");
        assert_eq!(json.as_object().map(serde_json::Map::len), Some(2));
        assert_eq!(refs(&repo.path), before);
    }
}

// MIS-0048 milestone 3: `drive clean` with no identifier fetches once (NB-0077).

/// Runs `drive clean` in `dir` with git's trace written to a file, and returns the trace.
fn traced_clean(dir: &Path) -> (Run, String) {
    let trace = dir.parent().unwrap().join("trace.txt");
    let _removed = std::fs::remove_file(&trace);
    let output = minifactory(dir)
        .env("GIT_TRACE", &trace)
        .args(["drive", "clean"])
        .output()
        .unwrap();
    let run = Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    };
    (run, std::fs::read_to_string(&trace).unwrap_or_default())
}

#[test]
fn with_an_authority_and_several_drives_the_clean_fetches_once() {
    let pair = Pair::new();
    step(&pair.a, &["init", "--authority", "origin"]);
    done(&pair.a, 1);
    done(&pair.a, 2);
    ready(&pair.a, 3);
    step(&pair.a, &["sync"]);

    let (run, trace) = traced_clean(&pair.a);

    assert_eq!(run.code, 0, "{}", run.stderr);
    for id in ["DRV-0002", "DRV-0003"] {
        assert!(
            run.stdout.contains(&format!("cleaned {id} ")),
            "{}",
            run.stdout
        );
    }
    assert!(run.stdout.contains("DRV-0004"), "{}", run.stdout);
    assert!(
        trace.contains("push"),
        "the trace covers the pushes: {trace}"
    );
    let fetches = trace
        .lines()
        .filter(|line| line.contains("built-in: git fetch"))
        .count();
    assert_eq!(fetches, 1, "{trace}");
    assert!(
        !Pair::refs(&pair.authority)
            .iter()
            .any(|r| r.starts_with(&content("DRV-0002")) || r.starts_with(&content("DRV-0003"))),
    );
}

// MIS-0055 (DEC-0032): the human gates of the drive commands name the human.

#[test]
fn drive_create_caps_and_clean_name_the_human() {
    let repo = Repo::new();
    notebook(&repo.path);
    step(
        &repo.path,
        &["drive", "caps", "DRV-0001", "--bytes", "1048576"],
    );
    assert_eq!(actors(&repo.path, "DRV-0001"), ["human", "human"]);
    let other = Repo::new();
    done(&other.path, 1);
    step(&other.path, &["drive", "clean", "DRV-0001"]);
    let found = actors(&other.path, "DRV-0001");
    assert_eq!(found.last().unwrap(), "human", "{found:?}");
    assert!(found.iter().all(|actor| actor == "human"), "{found:?}");
}

// MIS-0085 milestone 3: `drive clean` judges initiative and session drives (DEC-0047).

use crate::drive::{agent, bare_initiative};
use crate::questions::session;
use minifactory_model::Role;

/// Creates a drive by the human and returns its identifier.
fn created(dir: &Path, args: &[&str]) -> String {
    let mut all = vec!["--json", "drive", "create", "--layout", "free"];
    all.extend_from_slice(args);
    let run = step(dir, &all);
    let id = run.json()["id"].as_str().unwrap().to_owned();
    write_file(&folder(dir, &id), "note.md", "# Note\n");
    step(dir, &["drive", "save", &id]);
    id
}

#[test]
fn clean_judges_project_initiative_and_session_drives() {
    let repo = Repo::new();
    let dir = &repo.path;
    // A project drive, kept.
    let project = created(dir, &["--name", "refs", "--scope", "project"]);
    // An initiative drive of an initiative that stays active, kept.
    let active = bare_initiative(&repo);
    let open = created(
        dir,
        &[
            "--name",
            "open",
            "--scope",
            "initiative",
            "--initiative",
            &active,
        ],
    );
    // An initiative drive of a done initiative, cleaned.
    let finished = bare_initiative(&repo);
    let over = created(
        dir,
        &[
            "--name",
            "over",
            "--scope",
            "initiative",
            "--initiative",
            &finished,
        ],
    );
    step(dir, &["initiative", "done", &finished]);
    // A session drive of a running mission, kept; of a done mission, cleaned.
    let store = repo.store();
    let milestones = mission_with_drive(dir, 1);
    step(dir, &["mission", "ready", "MIS-0001"]);
    step_as(
        dir,
        "coder",
        &["milestone", "start", &milestones[0].to_string()],
    );
    let running_mission = MissionId::new(1);
    let running_session = session(&store, running_mission, Role::Coder, &[]);
    let kept_session = created(
        dir,
        &[
            "--name",
            "scratch",
            "--scope",
            "session",
            "--session",
            &running_session.to_string(),
        ],
    );
    done(dir, 2);
    let done_session = session(&store, MissionId::new(2), Role::Coder, &[]);
    let swept_session = created(
        dir,
        &[
            "--name",
            "swept",
            "--scope",
            "session",
            "--session",
            &done_session.to_string(),
        ],
    );

    let run = crate::common::run(dir, &["drive", "clean"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let text = lines(&run);
    let line_of = |prefix: &str, id: &str| -> String {
        text.iter()
            .find(|line| line.starts_with(&format!("{prefix} {id} ")))
            .unwrap_or_else(|| panic!("no {prefix} {id}: {text:?}"))
            .to_string()
    };
    assert!(
        line_of("skipped", &project).contains("permanent"),
        "{text:?}"
    );
    let open_line = line_of("skipped", &open);
    assert!(
        open_line.contains(&active) && open_line.contains("active"),
        "{open_line}"
    );
    let kept_line = line_of("skipped", &kept_session);
    assert!(
        kept_line.contains("MIS-0001") && kept_line.contains("running"),
        "{kept_line}"
    );
    line_of("cleaned", &over);
    line_of("cleaned", &swept_session);
    let left: Vec<String> = refs(dir)
        .into_iter()
        .filter(|r| r.starts_with("refs/minifactory/drive-content/"))
        .map(|r| r.split(' ').next().unwrap().to_owned())
        .collect();
    for kept in [&project, &open, &kept_session] {
        assert!(left.contains(&content(kept)), "{kept}: {left:?}");
    }
    for gone in [&over, &swept_session] {
        assert!(!left.contains(&content(gone)), "{gone}: {left:?}");
    }
}

#[test]
fn cleaning_the_drive_of_an_active_initiative_names_its_initiative() {
    let repo = Repo::new();
    let active = bare_initiative(&repo);
    let drive = created(
        &repo.path,
        &[
            "--name",
            "open",
            "--scope",
            "initiative",
            "--initiative",
            &active,
        ],
    );
    let before = refs(&repo.path);
    let run = run(&repo.path, &["drive", "clean", &drive]);
    let line = run.assert_one_line_error();
    assert!(
        line.contains(&format!("minifactory show {active}")),
        "{line}"
    );
    assert_eq!(refs(&repo.path), before);
    // An agent role is refused, as for any drive.
    for role in ROLES {
        let run = agent(&repo.path, role, None, &["drive", "clean", &drive]);
        let line = run.assert_one_line_with_code(3);
        assert!(line.contains("human gate"), "{role}: {line}");
        assert_eq!(refs(&repo.path), before);
    }
}

// MIS-0090 milestone 3: `drive clean` and the drives `init` and `run` create (DEC-0052,
// DEC-0047).

#[test]
fn clean_skips_the_project_drive_and_a_running_missions_session_drive_then_cleans_it() {
    use crate::run::{CODER, Setup};
    let setup = Setup::new();
    let dir = &setup.repo.path;
    // MIS-0001's own drive is DRV-0001; `init` makes the project drive DRV-0002.
    step(dir, &["init"]);
    step_as(dir, "coder", &["milestone", "start", "MIL-0001"]);
    // The session `run` records, with its drive DRV-0003, never saved.
    let launched = setup.run(&CODER);
    assert_eq!(launched.code, 0, "{}", launched.stderr);

    let run = crate::common::run(dir, &["drive", "clean"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let text = lines(&run);
    let skipped = |id: &str| -> String {
        text.iter()
            .find(|line| line.starts_with(&format!("skipped {id} ")))
            .unwrap_or_else(|| panic!("no skipped {id}: {text:?}"))
            .to_string()
    };
    assert!(skipped("DRV-0002").contains("permanent"), "{text:?}");
    let session_line = skipped("DRV-0003");
    assert!(
        session_line.contains("MIS-0001") && session_line.contains("running"),
        "{session_line}"
    );
    assert!(
        !text.iter().any(|line| line.starts_with("cleaned ")),
        "{text:?}"
    );

    // The mission found valid: done. Its session drives are cleaned, the project's is not.
    write_file(dir, "tests/a.rs", "#[test] fn a() {}\n");
    commit_tests(dir);
    step_as(
        dir,
        "coder",
        &["milestone", "tests-written", "MIL-0001", "--files", "tests"],
    );
    step_as(
        dir,
        "coder",
        &[
            "milestone",
            "implementation-done",
            "MIL-0001",
            "--files",
            ".",
        ],
    );
    step_as(dir, "coder", &["milestone", "done", "MIL-0001"]);
    run_milestone(dir, "MIL-0002", "tests");
    step_as(dir, "reviewer", &["review", "valid", "MIS-0001"]);
    let run = crate::common::run(dir, &["drive", "clean"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let text = lines(&run);
    let cleaned = text
        .iter()
        .find(|line| line.starts_with("cleaned DRV-0003 "))
        .unwrap_or_else(|| panic!("{text:?}"));
    assert!(
        cleaned.starts_with("cleaned DRV-0003 never-saved "),
        "{cleaned}"
    );
    assert!(
        text.iter()
            .any(|line| line.starts_with("skipped DRV-0002 ") && line.contains("permanent")),
        "{text:?}"
    );
    assert!(
        !text.iter().any(|line| line.contains("cleaned DRV-0002")),
        "{text:?}"
    );
}
