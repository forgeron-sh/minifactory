use std::process::{Command, Stdio};

use super::*;

fn temp() -> tempfile::TempDir {
    tempfile::tempdir().expect("a temporary directory")
}

fn tail_of(content: &[u8], count: usize) -> Vec<String> {
    let dir = temp();
    let file = dir.path().join("s.log");
    std::fs::write(&file, content).expect("the log is written");
    tail(&file, count).expect("the log is read")
}

#[test]
fn the_path_is_under_the_common_dir_by_session() {
    let path = path(Path::new("/r/.git"), SessionId::new(7));
    assert_eq!(path, Path::new("/r/.git/minifactory/sessions/SES-0007.log"));
}

#[test]
fn tail_gives_the_last_lines() {
    assert_eq!(tail_of(b"a\nb\nc\nd\n", 2), ["c", "d"]);
}

#[test]
fn a_log_with_fewer_lines_gives_them_all() {
    assert_eq!(tail_of(b"a\nb\n", 10), ["a", "b"]);
}

#[test]
fn a_last_line_without_a_newline_is_given() {
    assert_eq!(tail_of(b"a\nb\nc", 2), ["b", "c"]);
}

#[test]
fn an_empty_log_gives_no_line_and_blank_lines_count() {
    assert_eq!(tail_of(b"", 3), Vec::<String>::new());
    assert_eq!(tail_of(b"a\n\nb\n", 3), ["a", "", "b"]);
}

#[test]
fn tail_of_a_long_log_reads_the_end() {
    let mut content = String::new();
    for n in 0..200_000 {
        content.push_str(&format!("line {n}\n"));
    }
    assert_eq!(
        tail_of(content.as_bytes(), 3),
        ["line 199997", "line 199998", "line 199999"]
    );
}

fn run_captured(script: &str, log: &Path) -> std::process::ExitStatus {
    let mut command = Command::new("sh");
    command.args(["-c", script]);
    command.stdin(Stdio::null());
    let capture = capture_to(&mut command, log, Forward::Nowhere);
    let status = command.status().expect("the stand-in agent runs");
    drop(command);
    capture.finish();
    status
}

#[test]
fn the_log_holds_both_streams_once_the_copy_finished() {
    let dir = temp();
    let log = dir.path().join("sessions").join("s.log");
    let status = run_captured("printf 'out\\n'; printf 'err\\n' >&2", &log);
    assert!(status.success());
    let text = std::fs::read_to_string(&log).expect("the log exists");
    let mut lines: Vec<&str> = text.lines().collect();
    lines.sort_unstable();
    assert_eq!(lines, ["err", "out"]);
}

#[test]
fn a_child_that_fills_both_pipes_is_not_blocked_and_all_is_kept() {
    let dir = temp();
    let log = dir.path().join("s.log");
    let status = run_captured(
        "head -c 1000000 /dev/zero | tr '\\0' o; head -c 1000000 /dev/zero | tr '\\0' e >&2",
        &log,
    );
    assert!(status.success());
    let bytes = std::fs::read(&log).expect("the log exists");
    assert_eq!(bytes.iter().filter(|b| **b == b'o').count(), 1_000_000);
    assert_eq!(bytes.iter().filter(|b| **b == b'e').count(), 1_000_000);
}

#[test]
fn a_log_that_cannot_be_written_does_not_stop_the_session() {
    let dir = temp();
    let blocker = dir.path().join("file");
    std::fs::write(&blocker, "x").expect("a file");
    let log = blocker.join("s.log");
    let status = run_captured("printf 'out\\n'; exit 3", &log);
    assert_eq!(status.code(), Some(3));
    assert!(!log.exists());
}
