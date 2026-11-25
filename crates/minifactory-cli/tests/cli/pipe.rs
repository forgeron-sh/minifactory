//! MIS-0015: help, version and failures written into a closed pipe end with exit code 1
//! and no panic. The read end is closed before the binary writes, so the write fails
//! with a broken pipe, which a closed file descriptor would not (std ignores that).

use std::io::Write;
use std::path::Path;
use std::process::{Command as Process, Stdio};

use crate::common::*;

/// Which of the binary's streams has its read end closed.
#[derive(Clone, Copy)]
enum Closed {
    Stdout,
    Stderr,
}

/// Runs the binary with one stream connected to a pipe whose read end is already closed.
/// A shell holds the binary back until the read end is dropped, then execs it.
fn run_closed(dir: &Path, closed: Closed, args: &[&str]) -> Run {
    let binary = assert_cmd::cargo::cargo_bin("minifactory");
    let mut child = Process::new("sh")
        .args(["-c", "read _; exec \"$0\" \"$@\""])
        .arg(binary)
        .args(args)
        .current_dir(dir)
        .env_remove("MINIFACTORY_ROLE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    match closed {
        Closed::Stdout => drop(stdout.take()),
        Closed::Stderr => drop(stderr.take()),
    }
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(b"\n").unwrap();
    drop(stdin);
    // The open stream is read to its end so the child never blocks on it.
    let read = |stream: Option<&mut dyn std::io::Read>| {
        let mut text = String::new();
        if let Some(stream) = stream {
            stream.read_to_string(&mut text).unwrap();
        }
        text
    };
    let out = read(stdout.as_mut().map(|s| s as &mut dyn std::io::Read));
    let err = read(stderr.as_mut().map(|s| s as &mut dyn std::io::Read));
    let status = child.wait().unwrap();
    Run {
        code: status.code().unwrap_or(-1),
        stdout: out,
        stderr: err,
    }
}

fn initialised() -> Repo {
    let repo = Repo::new();
    let init = repo.run(&["init"]);
    assert_eq!(init.code, 0, "{}", init.stderr);
    repo
}

#[test]
fn help_into_a_closed_stdout_exits_1_without_a_panic() {
    let repo = Repo::new();
    let run = run_closed(&repo.path, Closed::Stdout, &["decision", "--help"]);
    assert_eq!(run.code, 1, "stderr: {}", run.stderr);
    assert!(!run.stderr.contains("panicked"), "{}", run.stderr);
}

#[test]
fn version_into_a_closed_stdout_exits_1_without_a_panic() {
    let repo = Repo::new();
    let run = run_closed(&repo.path, Closed::Stdout, &["--version"]);
    assert_eq!(run.code, 1, "stderr: {}", run.stderr);
    assert!(!run.stderr.contains("panicked"), "{}", run.stderr);
}

#[test]
fn a_failure_into_a_closed_stderr_exits_1_without_a_panic() {
    let repo = initialised();
    let run = run_closed(&repo.path, Closed::Stderr, &["show", "MIS-9999"]);
    assert_eq!(run.code, 1, "stdout: {}", run.stdout);
}

#[test]
fn a_json_failure_into_a_closed_stdout_exits_1_without_a_panic() {
    let repo = initialised();
    let run = run_closed(&repo.path, Closed::Stdout, &["--json", "show", "MIS-9999"]);
    assert_eq!(run.code, 1, "stderr: {}", run.stderr);
    assert!(!run.stderr.contains("panicked"), "{}", run.stderr);
}

#[test]
fn help_with_both_streams_open_exits_0_and_prints_the_help() {
    let repo = Repo::new();
    let run = repo.run(&["decision", "--help"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.starts_with("Usage") || run.stdout.contains("Usage:"));
    assert!(run.stdout.contains("propose"), "{}", run.stdout);
    assert_eq!(run.stderr, "");
}
