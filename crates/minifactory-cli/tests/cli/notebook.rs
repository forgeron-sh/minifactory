//! MIS-0019 milestone 2: `notebook` lists the notes of the drive named `notebook`, open
//! ones by default, every status with `--all`, those a mission's touches match with
//! `--for`, unreadable ones always, under the drive's readers rule, and writes nothing.

use std::path::Path;

use serde_json::Value;

use crate::common::*;
use crate::drive::{code_commit, folder};

const NOTEBOOK: &str = "DRV-0002";

/// The notes saved in the notebook, by path. The four NB notes are readable; the others
/// are each unreadable for one reason.
const NOTES: [(&str, &str); 9] = [
    (
        "NB-0001-open.md",
        "+++\nid = \"NB-0001\"\nstatus = \"open\"\nfile = \"crates/a/src/lib.rs\"\ncommit = \"abc1234\"\n+++\n\nOpen in a.\n\nMore text.\n",
    ),
    (
        "NB-0002-fixed.md",
        "+++\nid = \"NB-0002\"\nstatus = \"fixed\"  # was open\nfile = \"crates/b/src/lib.rs\"\n+++\n\nFixed in b.\n",
    ),
    (
        "NB-0003-obsolete.md",
        "+++\nid = \"NB-0003\"\nstatus = \"obsolete\"\nfile = \"docs/x.md\"\n+++\n\nObsolete in docs.\n",
    ),
    (
        "NB-0004-open.md",
        "+++\nid = \"NB-0004\"\nstatus = \"open\"\nfile = \"crates/b/src/main.rs\"\n+++\n\nOpen in b.\n",
    ),
    (
        "broken.md",
        "+++\nid = \"NB-0005\"\nstatus = open\n+++\n\nNot TOML.\n",
    ),
    (
        "no-file.md",
        "+++\nid = \"NB-0006\"\nstatus = \"open\"\n+++\n\nNo file.\n",
    ),
    (
        "no-status.md",
        "+++\nid = \"NB-0007\"\nfile = \"crates/b/src/lib.rs\"\n+++\n\nNo status.\n",
    ),
    ("plain.md", "Just text, no front matter.\n"),
    (
        "weird-status.md",
        "+++\nid = \"NB-0008\"\nstatus = \"closed\"\nfile = \"crates/b/src/lib.rs\"\n+++\n\nClosed.\n",
    ),
];

/// The unreadable notes, by path, and a word their reason must hold.
const UNREADABLE: [(&str, &str); 5] = [
    ("broken.md", "TOML"),
    ("no-file.md", "file"),
    ("no-status.md", "status"),
    ("plain.md", "front matter"),
    ("weird-status.md", "closed"),
];

const OPEN: [&str; 2] = [
    "note NB-0001 open crates/a/src/lib.rs Open in a.",
    "note NB-0004 open crates/b/src/main.rs Open in b.",
];

const EVERY: [&str; 4] = [
    "note NB-0001 open crates/a/src/lib.rs Open in a.",
    "note NB-0002 fixed crates/b/src/lib.rs Fixed in b.",
    "note NB-0003 obsolete docs/x.md Obsolete in docs.",
    "note NB-0004 open crates/b/src/main.rs Open in b.",
];

/// The human creates the notebook, written by the reviewer and read by `readers` (all
/// when empty).
fn create_notebook(dir: &Path, readers: &[&str]) {
    let mut args = vec![
        "drive", "create", "--name", "notebook", "--scope", "shared", "--layout", "free",
        "--writer", "reviewer",
    ];
    for reader in readers {
        args.extend(["--reader", reader]);
    }
    step(dir, &args);
}

/// A repository whose notebook, DRV-0002 read by `readers`, holds `NOTES` in its last
/// save, after a first save that held other notes.
fn with_notebook(readers: &[&str]) -> Repo {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    create_notebook(&repo.path, readers);
    let here = folder(&repo.path, NOTEBOOK);
    write_file(
        &here,
        "NB-0009-earlier.md",
        "+++\nid = \"NB-0009\"\nstatus = \"open\"\nfile = \"x\"\n+++\n\nOnly in the first save.\n",
    );
    step(
        &repo.path,
        &["drive", "save", NOTEBOOK, "--message", "first"],
    );
    std::fs::remove_file(here.join("NB-0009-earlier.md")).unwrap();
    for (path, text) in NOTES {
        write_file(&here, path, text);
    }
    step(
        &repo.path,
        &["drive", "save", NOTEBOOK, "--message", "second"],
    );
    repo
}

/// A mission created from a plan with `touches`, none when empty.
fn mission(repo: &Repo, name: &str, touches: &[&str]) {
    let quoted: Vec<String> = touches.iter().map(|touch| format!("{touch:?}")).collect();
    let text = plan_text(name, &[]).replacen(
        "decided = []",
        &format!("decided = []\ntouches = [{}]", quoted.join(", ")),
        1,
    );
    let plan = plan_file(&repo.outside(), name, &text);
    step(&repo.path, &["mission", "new", "--from", &plan]);
}

/// Runs `args` as `role` (the human when `None`), asserting the repository is left as
/// it was.
fn notebook_as(repo: &Repo, role: Option<&str>, args: &[&str]) -> Run {
    let before = state_of(&repo.path);
    let run = match role {
        Some(role) => run_as(&repo.path, role, args),
        None => repo.run(args),
    };
    assert_eq!(state_of(&repo.path), before, "{role:?} {args:?} wrote");
    run
}

/// The text and the JSON of `notebook` with `options`, as the human; both must
/// succeed and carry the same notes. Returns the text lines and the JSON.
fn listed(repo: &Repo, options: &[&str]) -> (Vec<String>, Value) {
    let mut args = vec!["notebook"];
    args.extend(options);
    let run = notebook_as(repo, None, &args);
    assert_eq!(run.code, 0, "{args:?}: {}\n{}", run.stderr, run.stdout);
    let lines: Vec<String> = run.stdout.lines().map(str::to_owned).collect();
    args.push("--json");
    let run = notebook_as(repo, None, &args);
    assert_eq!(run.code, 0, "{args:?}: {}\n{}", run.stderr, run.stdout);
    let json = run.json();

    let notes: Vec<String> = json["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|note| {
            format!(
                "note {} {} {} {}",
                note["id"].as_str().unwrap(),
                note["status"].as_str().unwrap(),
                note["file"].as_str().unwrap(),
                note["text"].as_str().unwrap()
            )
        })
        .collect();
    let unreadable: Vec<String> = json["unreadable"]
        .as_array()
        .unwrap()
        .iter()
        .map(|note| {
            format!(
                "unreadable {}: {}",
                note["path"].as_str().unwrap(),
                note["reason"].as_str().unwrap()
            )
        })
        .collect();
    let text_notes: Vec<String> = lines
        .iter()
        .filter(|line| line.starts_with("note NB-"))
        .cloned()
        .collect();
    let text_unreadable: Vec<String> = lines
        .iter()
        .filter(|line| line.starts_with("unreadable "))
        .cloned()
        .collect();
    assert_eq!(text_notes, notes, "text and JSON differ");
    assert_eq!(text_unreadable, unreadable, "text and JSON differ");
    (lines, json)
}

/// The lines of `lines` that are notes.
fn notes(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .map(String::as_str)
        .filter(|line| line.starts_with("note NB-"))
        .collect()
}

/// Asserts every unreadable note is listed, in path order, each with its reason.
fn assert_unreadable(lines: &[String], json: &Value) {
    let listed: Vec<&str> = lines
        .iter()
        .map(String::as_str)
        .filter(|line| line.starts_with("unreadable "))
        .collect();
    assert_eq!(listed.len(), UNREADABLE.len(), "{lines:?}");
    for (line, (path, word)) in listed.iter().zip(UNREADABLE) {
        assert!(
            line.starts_with(&format!("unreadable {path}: ")),
            "{line} for {path}"
        );
        assert!(line.contains(word), "{line} lacks {word:?}");
    }
    let paths: Vec<&str> = json["unreadable"]
        .as_array()
        .unwrap()
        .iter()
        .map(|note| note["path"].as_str().unwrap())
        .collect();
    assert_eq!(
        paths,
        UNREADABLE.iter().map(|(path, _)| *path).collect::<Vec<_>>()
    );
}

#[test]
fn open_notes_by_default_and_all_adds_fixed_and_obsolete() {
    let repo = with_notebook(&[]);
    let (lines, json) = listed(&repo, &[]);
    assert_eq!(notes(&lines), OPEN, "{lines:?}");
    assert_unreadable(&lines, &json);
    assert_eq!(json["drive"], NOTEBOOK);
    let paths: Vec<&str> = json["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|note| note["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["NB-0001-open.md", "NB-0004-open.md"]);

    let (lines, json) = listed(&repo, &["--all"]);
    assert_eq!(notes(&lines), EVERY, "{lines:?}");
    assert_unreadable(&lines, &json);
}

#[test]
fn unreadable_notes_are_listed_in_every_mode() {
    let repo = with_notebook(&[]);
    mission(&repo, "Touching", &["crates/b/**"]);
    mission(&repo, "Plain", &[]);
    for options in [
        &[][..],
        &["--all"],
        &["--for", "MIS-0001"],
        &["--for", "MIS-0001", "--all"],
        &["--for", "MIS-0002"],
    ] {
        let (lines, json) = listed(&repo, options);
        assert_unreadable(&lines, &json);
    }
}

#[test]
fn the_save_count_is_the_second_save_and_its_files_are_the_last_save_only() {
    let repo = with_notebook(&[]);
    let (_, json) = listed(&repo, &["--all"]);
    assert_eq!(json["save"], 2);
    let ids: Vec<&str> = json["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|note| note["id"].as_str().unwrap())
        .collect();
    assert!(!ids.contains(&"NB-0009"), "{ids:?}");
}

#[test]
fn for_a_mission_keeps_the_notes_its_touches_match() {
    let repo = with_notebook(&[]);
    mission(&repo, "Touching", &["crates/b/**"]);
    let (lines, json) = listed(&repo, &["--for", "MIS-0001"]);
    assert_eq!(
        notes(&lines),
        ["note NB-0004 open crates/b/src/main.rs Open in b."],
        "{lines:?}"
    );
    assert_unreadable(&lines, &json);
    assert_eq!(json["for"], "MIS-0001");
    assert_eq!(json["touches"], serde_json::json!(["crates/b/**"]));

    let (lines, _) = listed(&repo, &["--for", "MIS-0001", "--all"]);
    assert_eq!(
        notes(&lines),
        [
            "note NB-0002 fixed crates/b/src/lib.rs Fixed in b.",
            "note NB-0004 open crates/b/src/main.rs Open in b.",
        ],
        "{lines:?}"
    );

    // A glob that matches no note's file keeps none of them.
    mission(&repo, "Elsewhere", &["src/*.rs"]);
    let (lines, json) = listed(&repo, &["--for", "MIS-0002"]);
    assert_eq!(notes(&lines), Vec::<&str>::new(), "{lines:?}");
    assert_unreadable(&lines, &json);
}

#[test]
fn for_a_mission_without_touches_says_so_and_lists_every_open_note() {
    let repo = with_notebook(&[]);
    mission(&repo, "Plain", &[]);
    let (lines, json) = listed(&repo, &["--for", "MIS-0001"]);
    assert_eq!(
        lines.first().map(String::as_str),
        Some("MIS-0001 has no touches: every note is listed"),
        "{lines:?}"
    );
    assert_eq!(notes(&lines), OPEN, "{lines:?}");
    assert_unreadable(&lines, &json);
    assert_eq!(json["touches"], serde_json::json!([]));
}

#[test]
fn for_a_mission_that_does_not_exist_fails_with_one_line() {
    let repo = with_notebook(&[]);
    let run = notebook_as(&repo, None, &["notebook", "--for", "MIS-0042"]);
    assert_eq!(run.code, 1, "{}", run.stdout);
    let error = run.assert_one_line_error();
    assert!(error.contains("MIS-0042"), "{error}");
}

#[test]
fn no_notebook_drive_says_there_is_no_archive_and_points_to_notes() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    // A drive with another name is not the notebook.
    step(
        &repo.path,
        &[
            "drive", "create", "--name", "notes", "--scope", "shared", "--layout", "free",
        ],
    );
    let run = notebook_as(&repo, None, &["notebook"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout.lines().count(), 1, "{}", run.stdout);
    assert!(
        run.stdout.contains("no drive named notebook"),
        "{}",
        run.stdout
    );
    assert_eq!(
        run.stdout.trim_end(),
        "no drive named notebook: this project has no notebook archive; minifactory notes lists the notes"
    );
    assert!(!run.stdout.contains("drive create"), "{}", run.stdout);
    let run = notebook_as(&repo, None, &["notebook", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    assert_eq!(json["drive"], Value::Null);
    assert_eq!(json["notes"], serde_json::json!([]));
}

#[test]
fn a_notebook_never_saved_lists_no_note() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    create_notebook(&repo.path, &[]);
    let (lines, json) = listed(&repo, &[]);
    assert_eq!(lines, ["DRV-0002 was never saved: no note"], "{lines:?}");
    assert_eq!(json["notes"], serde_json::json!([]));
}

#[test]
fn a_reader_restricted_notebook_refuses_a_role_outside_its_readers() {
    let repo = with_notebook(&["reviewer"]);
    for role in ["coder", "author", "fixer"] {
        let run = notebook_as(&repo, Some(role), &["notebook"]);
        assert_eq!(run.code, 3, "{role}: {}", run.stdout);
        assert_eq!(run.stdout, "", "{role}");
        let error = run.assert_one_line_refusal();
        assert!(error.contains(role), "{error}");
        assert!(error.contains(NOTEBOOK), "{error}");
    }
    let run = notebook_as(&repo, Some("reviewer"), &["notebook"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<String> = run.stdout.lines().map(str::to_owned).collect();
    assert_eq!(notes(&lines), OPEN, "{lines:?}");
}

/// A drive ref whose commit holds no entity: the store cannot read it.
fn unreadable_drive(repo: &Repo) {
    let tree = repo.git(&["mktree"]);
    let commit = repo.git(&["commit-tree", &tree, "-m", "not an entity"]);
    repo.git(&["update-ref", "refs/minifactory/drives/DRV-0009", &commit]);
}

#[test]
fn a_note_with_a_byte_order_mark_or_a_blank_after_its_fence_is_listed_open() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    create_notebook(&repo.path, &[]);
    let here = folder(&repo.path, NOTEBOOK);
    for (path, fence, eol) in [
        ("NB-0001-bom.md", "\u{feff}+++", "\n"),
        ("NB-0002-bom-crlf.md", "\u{feff}+++ ", "\r\n"),
        ("NB-0003-blank.md", "+++\t ", "\n"),
    ] {
        let id = &path[..7];
        let text = format!(
            "{fence}{eol}id = \"{id}\"{eol}status = \"open\"{eol}file = \"x\"{eol}+++{eol}{eol}Note {id}.{eol}"
        );
        write_file(&here, path, &text);
    }
    step(
        &repo.path,
        &["drive", "save", NOTEBOOK, "--message", "notes"],
    );
    let (lines, json) = listed(&repo, &[]);
    assert_eq!(
        notes(&lines),
        [
            "note NB-0001 open x Note NB-0001.",
            "note NB-0002 open x Note NB-0002.",
            "note NB-0003 open x Note NB-0003."
        ],
        "{lines:?}"
    );
    assert_eq!(json["unreadable"], serde_json::json!([]));
}

#[test]
fn an_unreadable_drive_and_no_notebook_fails_without_advising_a_second_one() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    unreadable_drive(&repo);
    let run = notebook_as(&repo, None, &["notebook"]);
    assert_eq!(run.code, 1, "{}", run.stdout);
    assert_eq!(run.stdout, "");
    let error = run.assert_one_line_error();
    assert!(error.contains("DRV-0009"), "{error}");
    assert!(error.contains("minifactory list drives"), "{error}");
    assert!(!error.contains("drive create"), "{error}");
    let run = notebook_as(&repo, None, &["notebook", "--json"]);
    assert_eq!(run.code, 1, "{}", run.stdout);
    let text = run.stdout;
    assert!(text.contains("DRV-0009") && text.contains("minifactory list drives"));
    assert!(!text.contains("drive create"), "{text}");
}

#[test]
fn an_unreadable_drive_beside_a_readable_notebook_leaves_the_notes_listed() {
    let repo = with_notebook(&[]);
    unreadable_drive(&repo);
    let (lines, _) = listed(&repo, &[]);
    assert_eq!(notes(&lines), OPEN, "{lines:?}");
}

// MIS-0095 milestone 4 (NB-0157): a ref the layout would not name as a drive is not the
// notebook, so it does not stop the search for it.

/// A ref under the drives' folder whose name is no drive's.
fn misnamed_drive(repo: &Repo) {
    let tree = repo.git(&["mktree"]);
    let commit = repo.git(&["commit-tree", &tree, "-m", "not a drive"]);
    repo.git(&["update-ref", "refs/minifactory/drives/notebook", &commit]);
}

#[test]
fn a_misnamed_drive_ref_alone_answers_as_with_no_notebook() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    misnamed_drive(&repo);
    let run = notebook_as(&repo, None, &["notebook"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout.contains("no drive named notebook"),
        "{}",
        run.stdout
    );
    let run = notebook_as(&repo, None, &["notebook", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.json()["drive"], Value::Null);
}

#[test]
fn a_misnamed_drive_ref_beside_a_notebook_leaves_the_notes_listed() {
    let repo = with_notebook(&[]);
    misnamed_drive(&repo);
    let (lines, _) = listed(&repo, &[]);
    assert_eq!(notes(&lines), OPEN, "{lines:?}");
}
