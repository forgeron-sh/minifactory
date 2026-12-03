//! MIS-0012 milestone 3: `diff` compares two saves of a drive, as text and as JSON,
//! under the drive's readers rule, and writes nothing.

use std::path::Path;

use serde_json::Value;

use crate::common::*;
use crate::drive::{PNG_BYTES, code_commit, folder, write_images};

const DRV: &str = "DRV-0002";

const AGENTS: [&str; 4] = ["author", "coder", "reviewer", "fixer"];

/// The human creates a free shared drive written by the coder, read by `readers` (all
/// when empty).
fn create(dir: &Path, readers: &[&str]) {
    let mut args = vec![
        "drive", "create", "--name", "notes", "--scope", "shared", "--layout", "free", "--writer",
        "coder",
    ];
    for reader in readers {
        args.extend(["--reader", reader]);
    }
    step(dir, &args);
}

/// A repository with drive DRV-0002 read by `readers`, saved three times by the human:
/// save 1 holds `a.md`, `gone.md` and `keep.md`; save 2 appends to `a.md`, removes
/// `gone.md` and adds `new.md`; save 3 adds a last line without a line break to `a.md`
/// and adds `b/c.md`.
fn three_saves(readers: &[&str]) -> Repo {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    create(&repo.path, readers);
    let here = folder(&repo.path, DRV);
    write_file(&here, "a.md", "one\n");
    write_file(&here, "gone.md", "gone\n");
    write_file(&here, "keep.md", "keep\n");
    step(&repo.path, &["drive", "save", DRV, "--message", "first"]);
    write_file(&here, "a.md", "one\ntwo\n");
    std::fs::remove_file(here.join("gone.md")).unwrap();
    write_file(&here, "new.md", "new\n");
    step(&repo.path, &["drive", "save", DRV, "--message", "second"]);
    write_file(&here, "a.md", "one\ntwo\nthree");
    write_file(&here, "b/c.md", "c\n");
    step(&repo.path, &["drive", "save", DRV, "--message", "third"]);
    repo
}

/// A run that succeeded, its stdout as lines.
fn lines(run: &Run) -> Vec<String> {
    assert_eq!(
        run.code, 0,
        "stdout: {}\nstderr: {}",
        run.stdout, run.stderr
    );
    run.stdout.lines().map(str::to_owned).collect()
}

/// The lines of a diff that name a file.
fn file_lines(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .map(String::as_str)
        .filter(|line| {
            [
                "file added ",
                "file removed ",
                "file modified ",
                "file binary ",
            ]
            .iter()
            .any(|kind| line.starts_with(kind))
        })
        .collect()
}

/// Runs `args` as the human, asserting the repository is left as it was.
fn diff(repo: &Repo, args: &[&str]) -> Run {
    diff_as(repo, None, args)
}

fn diff_as(repo: &Repo, role: Option<&str>, args: &[&str]) -> Run {
    let before = state_of(&repo.path);
    let run = match role {
        Some(role) => run_as(&repo.path, role, args),
        None => repo.run(args),
    };
    assert_eq!(state_of(&repo.path), before, "{role:?} {args:?} wrote");
    run
}

#[test]
fn with_no_option_the_save_before_the_last_is_compared_with_the_last() {
    let repo = three_saves(&[]);
    let run = diff(&repo, &["diff", DRV]);
    assert_eq!(
        lines(&run),
        [
            "diff DRV-0002 2 3",
            "file modified a.md",
            "@@ -1,2 +1,3 @@",
            " one",
            " two",
            "+three",
            "\\ No newline at end of file",
            "file added b/c.md",
            "@@ -0,0 +1,1 @@",
            "+c",
        ]
    );
}

#[test]
fn from_zero_and_to_one_compare_with_the_empty_content() {
    let repo = three_saves(&[]);
    let printed = lines(&diff(&repo, &["diff", DRV, "--from", "0"]));
    assert_eq!(
        printed.first().map(String::as_str),
        Some("diff DRV-0002 0 3")
    );
    assert_eq!(
        file_lines(&printed),
        [
            "file added a.md",
            "file added b/c.md",
            "file added keep.md",
            "file added new.md"
        ]
    );

    let printed = lines(&diff(&repo, &["diff", DRV, "--to", "1"]));
    assert_eq!(
        printed,
        [
            "diff DRV-0002 0 1",
            "file added a.md",
            "@@ -0,0 +1,1 @@",
            "+one",
            "file added gone.md",
            "@@ -0,0 +1,1 @@",
            "+gone",
            "file added keep.md",
            "@@ -0,0 +1,1 @@",
            "+keep",
        ]
    );
}

#[test]
fn from_a_later_save_to_an_earlier_one_shows_the_changes_reversed() {
    let repo = three_saves(&[]);
    let printed = lines(&diff(&repo, &["diff", DRV, "--from", "3", "--to", "1"]));
    assert_eq!(
        printed,
        [
            "diff DRV-0002 3 1",
            "file modified a.md",
            "@@ -1,3 +1,1 @@",
            " one",
            "-two",
            "-three",
            "\\ No newline at end of file",
            "file removed b/c.md",
            "@@ -1,1 +0,0 @@",
            "-c",
            "file added gone.md",
            "@@ -0,0 +1,1 @@",
            "+gone",
            "file removed new.md",
            "@@ -1,1 +0,0 @@",
            "-new",
        ]
    );
    let forward = lines(&diff(&repo, &["diff", DRV, "--from", "1", "--to", "3"]));
    assert_eq!(
        file_lines(&forward),
        [
            "file modified a.md",
            "file added b/c.md",
            "file removed gone.md",
            "file added new.md"
        ]
    );
}

#[test]
fn two_equal_saves_print_no_change() {
    let repo = three_saves(&[]);
    for (from, to) in [("2", "2"), ("0", "0"), ("3", "3")] {
        let printed = lines(&diff(&repo, &["diff", DRV, "--from", from, "--to", to]));
        assert_eq!(
            printed,
            [format!("diff DRV-0002 {from} {to}"), "unchanged".to_owned(),]
        );
        let run = diff(&repo, &["--json", "diff", DRV, "--from", from, "--to", to]);
        assert_eq!(run.code, 0, "{}", run.stderr);
        assert_eq!(run.json()["files"], Value::Array(Vec::new()));
    }
}

#[test]
fn a_save_number_past_the_last_is_refused_naming_the_drive_and_its_saves() {
    let repo = three_saves(&[]);
    for args in [
        &["diff", DRV, "--to", "4"][..],
        &["diff", DRV, "--from", "4"],
        &["diff", DRV, "--from", "5", "--to", "1"],
        &["diff", DRV, "--from", "1", "--to", "99"],
    ] {
        let run = diff(&repo, args);
        let line = run.assert_one_line_error();
        assert!(
            line.contains("DRV-0002") && line.contains("3 saves"),
            "{args:?}: {line}"
        );
        assert_eq!(run.stdout, "", "{args:?}");
        let mut json = vec!["--json"];
        json.extend_from_slice(args);
        let run = diff(&repo, &json);
        assert_eq!(run.code, 1, "{json:?}");
        assert!(
            run.json()["error"]["why"]
                .as_str()
                .unwrap()
                .contains("3 saves")
        );
    }
}

#[test]
fn a_drive_never_saved_says_so_and_exits_zero() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    create(&repo.path, &[]);
    assert_eq!(
        lines(&diff(&repo, &["diff", DRV])),
        ["diff DRV-0002 never-saved"]
    );
    assert_eq!(
        lines(&diff(&repo, &["diff", DRV, "--from", "0", "--to", "0"])),
        ["diff DRV-0002 never-saved"]
    );
    let run = diff(&repo, &["--json", "diff", DRV]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.json()["drive"], DRV);
    assert_eq!(run.json()["files"], Value::Array(Vec::new()));
    // A save number above 0 is out of range: it has 0 saves.
    let run = diff(&repo, &["diff", DRV, "--to", "1"]);
    let line = run.assert_one_line_error();
    assert!(
        line.contains("DRV-0002") && line.contains("0 saves"),
        "{line}"
    );
}

#[test]
fn an_unknown_drive_exits_one_and_a_malformed_identifier_two_with_one_line() {
    let repo = three_saves(&[]);
    for (input, named, code) in [
        ("DRV-0009", "DRV-0009", 1),
        ("DRV-x", "DRV-x", 2),
        ("MIS-0001", "MIS-0001", 2),
        ("", "\"\"", 2),
    ] {
        let run = diff(&repo, &["diff", input]);
        let line = run.assert_one_line_with_code(code);
        assert!(line.contains(named), "{input:?}: {line}");
        assert_eq!(run.stdout, "", "{input:?}");
    }
}

#[test]
fn an_agent_role_outside_the_readers_reads_nothing_and_the_human_and_a_reader_read() {
    let repo = three_saves(&["reviewer"]);
    let expected = lines(&diff(&repo, &["diff", DRV]));
    assert_eq!(
        expected.first().map(String::as_str),
        Some("diff DRV-0002 2 3")
    );
    for role in ["author", "coder", "fixer"] {
        for args in [
            &["diff", DRV][..],
            &["diff", DRV, "--from", "0", "--to", "0"],
            &["diff", DRV, "--to", "9"],
        ] {
            let run = diff_as(&repo, Some(role), args);
            let line = run.assert_one_line_refusal();
            assert!(
                line.contains("minifactory diff")
                    && line.contains(&format!("agent:{role}"))
                    && line.contains("DRV-0002")
                    && line.contains("reviewer"),
                "{role} {args:?}: {line}"
            );
            // Nothing of the drive's content is printed.
            assert_eq!(run.stdout, "", "{role} {args:?}");
            assert!(!line.contains("three"), "{role} {args:?}: {line}");
        }
    }
    let run = diff_as(&repo, Some("reviewer"), &["diff", DRV]);
    assert_eq!(lines(&run), expected);
}

#[test]
fn an_agent_role_outside_the_readers_is_refused_on_a_drive_never_saved() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    create(&repo.path, &["reviewer"]);
    let run = diff_as(&repo, Some("coder"), &["diff", DRV]);
    let line = run.assert_one_line_refusal();
    assert!(line.contains("agent:coder"), "{line}");
    assert_eq!(
        lines(&diff_as(&repo, Some("reviewer"), &["diff", DRV])),
        ["diff DRV-0002 never-saved"]
    );
}

#[test]
fn on_a_drive_everyone_reads_the_human_and_every_agent_role_read() {
    let repo = three_saves(&[]);
    let expected = lines(&diff(&repo, &["diff", DRV]));
    assert_eq!(
        file_lines(&expected),
        ["file modified a.md", "file added b/c.md"],
        "the human reads"
    );
    for role in AGENTS {
        assert_eq!(
            lines(&diff_as(&repo, Some(role), &["diff", DRV])),
            expected,
            "{role}"
        );
    }
}

/// Every line a JSON file stands for in the text: its own line, then its hunks.
fn text_of(file: &Value) -> Vec<String> {
    let path = file["path"].as_str().unwrap();
    let change = file["change"].as_str().unwrap();
    let head = if file["binary"].as_bool().unwrap() {
        format!("file binary {path}")
    } else {
        format!("file {change} {path}")
    };
    let mut lines = vec![head];
    for hunk in file["hunks"].as_array().unwrap() {
        lines.push(format!(
            "@@ -{},{} +{},{} @@",
            hunk["old_start"], hunk["old_lines"], hunk["new_start"], hunk["new_lines"]
        ));
        for line in hunk["lines"].as_array().unwrap() {
            let mark = match line["kind"].as_str().unwrap() {
                "context" => ' ',
                "removed" => '-',
                "added" => '+',
                other => panic!("unknown kind {other}"),
            };
            lines.push(format!("{mark}{}", line["text"].as_str().unwrap()));
            if line["no_newline"].as_bool().unwrap() {
                lines.push("\\ No newline at end of file".to_owned());
            }
        }
    }
    lines
}

#[test]
fn text_and_json_carry_the_same_data() {
    let repo = three_saves(&[]);
    for args in [
        &["diff", DRV][..],
        &["diff", DRV, "--from", "0"],
        &["diff", DRV, "--from", "3", "--to", "1"],
        &["diff", DRV, "--from", "1", "--to", "1"],
    ] {
        let text = lines(&diff(&repo, args));
        let mut with_json = vec!["--json"];
        with_json.extend_from_slice(args);
        let run = diff(&repo, &with_json);
        assert_eq!(run.code, 0, "{}", run.stderr);
        let json = run.json();
        assert_eq!(json["drive"], DRV);
        let (from, to) = (&json["from"]["save"], &json["to"]["save"]);
        assert_eq!(
            text.first().cloned(),
            Some(format!("diff DRV-0002 {from} {to}")),
            "{args:?}"
        );
        // Every file, change and line of the JSON is in the text, in the same order.
        let files = json["files"].as_array().unwrap();
        let rendered: Vec<String> = files.iter().flat_map(text_of).collect();
        if files.is_empty() {
            assert_eq!(text.len(), 2, "{args:?}");
        } else {
            assert_eq!(text.get(1..).unwrap(), rendered, "{args:?}");
        }
    }

    // The fields of each save, and of each file, line and hunk.
    let json = diff(&repo, &["--json", "diff", DRV]).json();
    assert_eq!(json["from"]["save"], 2);
    assert_eq!(json["from"]["message"], "second");
    assert_eq!(json["to"]["save"], 3);
    assert_eq!(json["to"]["message"], "third");
    for side in ["from", "to"] {
        let at = json[side]["at"].as_str().unwrap();
        assert!(at.ends_with('Z') && at.len() == 20, "{at}");
    }
    assert_eq!(
        json["files"][1],
        serde_json::json!({
            "path": "b/c.md",
            "change": "added",
            "binary": false,
            "hunks": [{
                "old_start": 0,
                "old_lines": 0,
                "new_start": 1,
                "new_lines": 1,
                "lines": [{ "kind": "added", "text": "c", "no_newline": false }],
            }],
        })
    );
    // Save 0 has no time and no message.
    let json = diff(&repo, &["--json", "diff", DRV, "--to", "1"]).json();
    assert_eq!(json["from"], serde_json::json!({ "save": 0 }));
    assert_eq!(json["to"]["message"], "first");
}

/// Moves the content ref of DRV-0002 to a commit, built with git plumbing after its
/// head, that adds `raw.bin` holding bytes that are not UTF-8: `drive save` refuses such
/// a file, so only a hand-built save can hold one.
fn hand_built_binary_save(repo: &Repo) {
    let reference = "refs/minifactory/drive-content/DRV-0002";
    let head = repo.git(&["rev-parse", reference]);
    let blob = git_with_stdin(&repo.path, &["hash-object", "-w", "--stdin"], RAW);
    let mut listing = repo.git(&["ls-tree", &head]);
    listing.push_str(&format!("\n100644 blob {blob}\traw.bin\n"));
    let tree = git_with_stdin(&repo.path, &["mktree"], listing.as_bytes());
    let commit = repo.git(&["commit-tree", &tree, "-p", &head, "-m", "DRV-0002: raw"]);
    repo.git(&["update-ref", reference, &commit]);
}

const RAW: &[u8] = b"\xff\xferaw-bytes-never-printed\n";

fn git_with_stdin(dir: &Path, args: &[&str], input: &[u8]) -> String {
    use std::io::Write;
    let mut child = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "git {args:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn a_save_holding_a_file_that_is_not_utf8_is_refused_and_its_bytes_never_printed() {
    let repo = three_saves(&[]);
    hand_built_binary_save(&repo);
    for args in [
        &["diff", DRV][..],
        &["diff", DRV, "--from", "4", "--to", "1"],
        &["--json", "diff", DRV],
    ] {
        // `diff` decodes stdout and stderr as UTF-8: raw bytes would fail the run.
        let run = diff(&repo, args);
        assert_eq!(run.code, 1, "{args:?}: {}", run.stdout);
        let printed = format!("{}{}", run.stdout, run.stderr);
        assert!(
            !printed.contains("raw-bytes-never-printed"),
            "{args:?}: {printed}"
        );
        assert!(printed.contains("raw.bin"), "{args:?}: {printed}");
        if args.first() != Some(&"--json") {
            run.assert_one_line_error();
        }
    }
    // The restore of the same save is refused for the same reason.
    let restore = repo.run(&["drive", "restore", DRV]);
    let line = restore.assert_one_line_error();
    assert!(
        line.contains("raw.bin") && line.contains("not valid UTF-8"),
        "{line}"
    );
}

#[test]
fn a_changed_image_is_listed_as_binary_with_no_hunk() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    create(&repo.path, &[]);
    write_images(&repo.path, DRV);
    step(&repo.path, &["drive", "save", DRV, "--message", "first"]);
    let mut changed = PNG_BYTES.to_vec();
    changed.extend_from_slice(b"\x01more");
    std::fs::write(folder(&repo.path, DRV).join("shots/a.png"), changed).unwrap();
    step(&repo.path, &["drive", "save", DRV, "--message", "second"]);
    let run = diff(&repo, &["diff", DRV]);
    let found = lines(&run);
    assert_eq!(file_lines(&found), ["file binary shots/a.png"], "{found:?}");
    assert!(
        !found
            .iter()
            .any(|line| line.starts_with("hunk") || line.starts_with("@@")),
        "{found:?}"
    );
}
