//! MIS-0023 milestone 3: `minifactory drive caps`, the human's command that changes a
//! drive's size caps (DEC-0018), and the caps as `show` and a refused save print them.

use std::path::Path;

use crate::common::*;
use crate::drive::folder;

const ROLES: [&str; 4] = ["author", "coder", "reviewer", "fixer"];

/// The human creates a free shared drive named `name`.
fn create(dir: &Path, name: &str) {
    step(
        dir,
        &[
            "drive",
            "create",
            "--name",
            name,
            "--scope",
            "shared",
            "--lifetime",
            "permanent",
            "--layout",
            "free",
        ],
    );
}

/// The caps `show` prints for `id`, from its JSON, after checking its text names them.
fn shown_caps(dir: &Path, id: &str) -> (u64, u64) {
    let json = run(dir, &["--json", "show", id]).json();
    let caps = (
        json["caps"]["bytes"].as_u64().unwrap(),
        json["caps"]["files"].as_u64().unwrap(),
    );
    let text = run(dir, &["show", id]).stdout;
    for line in [
        format!("caps bytes {}", caps.0),
        format!("caps files {}", caps.1),
    ] {
        assert!(text.lines().any(|l| l == line), "{line}: {text}");
    }
    caps
}

/// Writes `files` into the drive's folder, made by a restore first.
fn write(dir: &Path, id: &str, files: &[(&str, &str)]) {
    let folder = folder(dir, id);
    if !folder.exists() {
        step(dir, &["drive", "restore", id]);
    }
    for (name, text) in files {
        std::fs::write(folder.join(name), text).unwrap();
    }
}

#[test]
fn show_prints_the_default_caps_of_a_new_drive_and_of_the_notebook() {
    let repo = Repo::new();
    create(&repo.path, "references");
    create(&repo.path, "notebook");
    assert_eq!(shown_caps(&repo.path, "DRV-0001"), (10_485_760, 1_000));
    assert_eq!(shown_caps(&repo.path, "DRV-0002"), (52_428_800, 10_000));
}

#[test]
fn drive_caps_changes_either_cap_or_both_and_prints_them() {
    let repo = Repo::new();
    create(&repo.path, "references");
    let dir = &repo.path;

    let out = step(dir, &["drive", "caps", "DRV-0001", "--bytes", "20971520"]);
    assert!(
        out.stdout.contains("20971520 bytes, 1000 files"),
        "{}",
        out.stdout
    );
    assert_eq!(shown_caps(dir, "DRV-0001"), (20_971_520, 1_000));

    let out = step(dir, &["drive", "caps", "DRV-0001", "--files", "2000"]);
    assert!(
        out.stdout.contains("20971520 bytes, 2000 files"),
        "{}",
        out.stdout
    );
    assert_eq!(shown_caps(dir, "DRV-0001"), (20_971_520, 2_000));

    let json = run_ok_json(
        dir,
        &[
            "--json", "drive", "caps", "DRV-0001", "--bytes", "300", "--files", "4",
        ],
    );
    assert_eq!(json["id"], "DRV-0001");
    assert_eq!(json["caps"]["bytes"], 300);
    assert_eq!(json["caps"]["files"], 4);
    assert_eq!(shown_caps(dir, "DRV-0001"), (300, 4));

    // Each change is one event on the drive's ref, which log shows.
    let log = run_ok_json(dir, &["--json", "log", "DRV-0001"]);
    let events: Vec<&str> = log
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["event"].as_str().unwrap())
        .collect();
    assert_eq!(
        events,
        ["created", "caps_changed", "caps_changed", "caps_changed"]
    );
}

fn run_ok_json(dir: &Path, args: &[&str]) -> serde_json::Value {
    let run = run(dir, args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    run.json()
}

#[test]
fn drive_caps_without_an_option_or_with_a_zero_cap_is_refused_with_nothing_written() {
    let repo = Repo::new();
    create(&repo.path, "references");
    let before = refs(&repo.path);
    for (args, named) in [
        (&["drive", "caps", "DRV-0001"][..], "--bytes"),
        (&["drive", "caps", "DRV-0001", "--bytes", "0"][..], "bytes"),
        (&["drive", "caps", "DRV-0001", "--files", "0"][..], "files"),
    ] {
        let run = run(&repo.path, args);
        let line = run.assert_one_line_error();
        assert!(line.contains(named), "{args:?}: {line}");
        assert_eq!(refs(&repo.path), before, "{args:?} wrote something");
    }
    assert_eq!(shown_caps(&repo.path, "DRV-0001"), (10_485_760, 1_000));
}

#[test]
fn drive_caps_is_a_human_gate_refused_to_every_agent_role() {
    let repo = Repo::new();
    create(&repo.path, "references");
    let before = refs(&repo.path);
    for role in ROLES {
        for args in [
            &["drive", "caps", "DRV-0001", "--bytes", "20971520"][..],
            &["drive", "caps", "DRV-0001", "--files", "2000"][..],
            &[
                "drive", "caps", "DRV-0001", "--bytes", "20971520", "--files", "2000",
            ][..],
        ] {
            let run = run_as(&repo.path, role, args);
            let line = run.assert_one_line_refusal();
            assert!(line.contains("minifactory drive caps"), "{role}: {line}");
            assert!(line.contains(&format!("agent:{role}")), "{role}: {line}");
            assert!(line.contains("human gate"), "{role}: {line}");
            assert_eq!(refs(&repo.path), before, "{role} {args:?} wrote something");
        }
    }
    assert_eq!(shown_caps(&repo.path, "DRV-0001"), (10_485_760, 1_000));
}

#[test]
fn a_save_over_a_cap_names_the_cap_and_the_command() {
    let repo = Repo::new();
    let dir = &repo.path;
    create(dir, "references");
    step(dir, &["drive", "caps", "DRV-0001", "--bytes", "10"]);
    write(dir, "DRV-0001", &[("a.md", "0123456789a")]);
    let before = refs(dir);
    let run = run(dir, &["drive", "save", "DRV-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("11 bytes, over the cap of 10"), "{line}");
    assert!(
        line.contains("minifactory drive caps DRV-0001 --bytes"),
        "{line}"
    );
    assert!(!line.contains("--files"), "{line}");
    assert_eq!(refs(dir), before);

    step(
        dir,
        &[
            "drive", "caps", "DRV-0001", "--bytes", "100", "--files", "1",
        ],
    );
    write(dir, "DRV-0001", &[("b.md", "b")]);
    let before = refs(dir);
    let run = crate::common::run(dir, &["drive", "save", "DRV-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("2 files, over the cap of 1"), "{line}");
    assert!(
        line.contains("minifactory drive caps DRV-0001 --files"),
        "{line}"
    );
    assert!(!line.contains("--bytes"), "{line}");
    assert_eq!(refs(dir), before);
}

#[test]
fn raised_caps_let_a_refused_save_pass() {
    let repo = Repo::new();
    let dir = &repo.path;
    create(dir, "references");
    step(
        dir,
        &["drive", "caps", "DRV-0001", "--bytes", "10", "--files", "1"],
    );
    write(dir, "DRV-0001", &[("a.md", "0123456789a"), ("b.md", "b")]);
    run(dir, &["drive", "save", "DRV-0001"]).assert_one_line_error();

    step(
        dir,
        &["drive", "caps", "DRV-0001", "--bytes", "12", "--files", "2"],
    );
    let run = step(dir, &["drive", "save", "DRV-0001"]);
    assert!(run.stdout.contains("2 files, 12 bytes"), "{}", run.stdout);
}

/// A free shared drive named `name` saved with 11 bytes, then its cap lowered to 10, as
/// the human does after a save: the save is now over the caps of today.
fn saved_then_lowered(dir: &Path, name: &str) {
    create(dir, name);
    write(dir, "DRV-0001", &[("a.md", "0123456789a")]);
    step(dir, &["drive", "save", "DRV-0001"]);
    step(dir, &["drive", "caps", "DRV-0001", "--bytes", "10"]);
}

fn assert_cap_fix(line: &str) {
    assert!(line.contains("over the cap of 10"), "{line}");
    assert!(
        line.contains("minifactory drive caps DRV-0001 --bytes"),
        "{line}"
    );
    assert!(line.contains("then runs this command again"), "{line}");
    assert!(!line.contains("--files"), "{line}");
}

#[test]
fn restore_and_diff_name_the_caps_command_for_a_save_over_lowered_caps() {
    let repo = Repo::new();
    let dir = &repo.path;
    saved_then_lowered(dir, "references");
    for args in [
        &["drive", "restore", "DRV-0001"][..],
        &["diff", "DRV-0001"][..],
    ] {
        let before = refs(dir);
        let run = run(dir, args);
        assert_eq!(run.code, 1, "{args:?}: {}", run.stdout);
        assert_cap_fix(run.assert_one_line_error());
        assert_eq!(refs(dir), before, "{args:?}");
    }
    step(dir, &["drive", "caps", "DRV-0001", "--bytes", "11"]);
    step(dir, &["drive", "restore", "DRV-0001"]);
    let after = crate::common::run(dir, &["diff", "DRV-0001"]);
    assert_eq!(after.code, 0, "{}", after.stderr);
}

#[test]
fn notebook_names_the_caps_command_for_a_save_over_lowered_caps() {
    let repo = Repo::new();
    let dir = &repo.path;
    saved_then_lowered(dir, "notebook");
    let before = refs(dir);
    let run = run(dir, &["notebook"]);
    assert_eq!(run.code, 1, "{}", run.stdout);
    assert_cap_fix(run.assert_one_line_error());
    assert_eq!(refs(dir), before);
    step(dir, &["drive", "caps", "DRV-0001", "--bytes", "11"]);
    let after = crate::common::run(dir, &["notebook"]);
    assert_eq!(after.code, 0, "{}", after.stderr);
}
