#![cfg(unix)]
// The tests spawn `sh` to hold the binary back until the pipe's read end is closed.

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
    // The pipe is made here, not by `spawn`: another test's child forked in the same moment
    // holds a copy of the read end until it execs, and the write would not fail. The read
    // end is closed, and the pipe is probed until a write to it fails, before the binary
    // gets it.
    let (reader, mut writer) = std::io::pipe().unwrap();
    drop(reader);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while writer.write(b"x").is_ok() {
        assert!(
            std::time::Instant::now() < until,
            "the read end of the pipe stays open"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let mut command = Process::new("sh");
    command
        .args(["-c", "read _; exec \"$0\" \"$@\""])
        .arg(binary)
        .args(args)
        .current_dir(dir)
        .env_remove("MINIFACTORY_ROLE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match closed {
        Closed::Stdout => command.stdout(Stdio::from(writer)),
        Closed::Stderr => command.stderr(Stdio::from(writer)),
    };
    let mut child = command.spawn().unwrap();
    drop(command);
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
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
    let status = wait_with_deadline(&mut child, "run_closed", WAIT).status;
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

/// The whole of `decision --help`, as the binary at the base commit of MIS-0046 prints it.
const DECISION_HELP: &str = "Propose a decision, or pass one of its human gates

Usage: minifactory decision [OPTIONS] <COMMAND>

Commands:
  propose    Allocate a decision identifier and create the decision, proposed
  redraft    Rewrite the delta of a decision that went back to draft, and propose it again
  accept     Accept a proposed decision. A human gate
  reject     Reject a proposed decision. A human gate
  supersede  Supersede an accepted decision by another accepted one. A human gate
  help       Print this message or the help of the given subcommand(s)

Options:
      --json  Print one JSON value instead of text
  -h, --help  Print help
";

#[test]
fn help_with_both_streams_open_exits_0_and_prints_the_help() {
    let repo = Repo::new();
    let run = repo.run(&["decision", "--help"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout, DECISION_HELP);
    assert_eq!(run.stderr, "");
}
