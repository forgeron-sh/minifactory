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

/// The lines of the log, each as the agent wrote it: a cut line shows as a longer or a
/// shorter one.
fn log_lines(log: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(log).expect("the log exists");
    text.lines().map(str::to_owned).collect()
}

#[test]
fn a_stdout_line_written_in_pieces_is_never_cut_by_stderr_lines() {
    let dir = temp();
    let log = dir.path().join("s.log");
    // Three pieces of one stdout line, a stderr line between each: the stdout line is not
    // finished when the stderr lines arrive. The whole line stays under `PIECE`: a longer
    // one may be cut by design, and `err3` could then land between its pieces.
    let status = run_captured(
        "head -c 20000 /dev/zero | tr '\\0' o; sleep 0.3; echo err1 >&2; sleep 0.3; \
         head -c 20000 /dev/zero | tr '\\0' o; sleep 0.3; echo err2 >&2; sleep 0.3; \
         head -c 20000 /dev/zero | tr '\\0' o; echo; echo err3 >&2",
        &log,
    );
    assert!(status.success());
    let lines = log_lines(&log);
    let whole = "o".repeat(60_000);
    assert_eq!(lines.len(), 4, "{}", lines.len());
    assert_eq!(lines.iter().filter(|line| **line == whole).count(), 1);
    let mut errors: Vec<&str> = lines
        .iter()
        .map(String::as_str)
        .filter(|line| line.starts_with("err"))
        .collect();
    errors.sort_unstable();
    assert_eq!(errors, ["err1", "err2", "err3"]);
}

#[test]
fn a_last_line_without_a_newline_is_in_the_log_after_the_session() {
    let dir = temp();
    let log = dir.path().join("s.log");
    let status = run_captured("printf 'first\\nlast'", &log);
    assert!(status.success());
    assert_eq!(std::fs::read(&log).expect("the log exists"), b"first\nlast");
    let log = dir.path().join("e.log");
    let status = run_captured("printf 'oops' >&2", &log);
    assert!(status.success());
    assert_eq!(std::fs::read(&log).expect("the log exists"), b"oops");
}

#[test]
fn a_line_of_200_kib_is_in_the_log_whole_and_in_order() {
    let dir = temp();
    let log = dir.path().join("s.log");
    let status = run_captured(
        "awk 'BEGIN { for (i = 0; i < 25600; i++) printf \"%08d\", i; printf \"\\n\" }'",
        &log,
    );
    assert!(status.success());
    let bytes = std::fs::read(&log).expect("the log exists");
    let expected: String = (0..25_600)
        .map(|i| format!("{i:08}"))
        .chain(std::iter::once("\n".to_owned()))
        .collect();
    assert_eq!(bytes.len(), 204_801);
    assert_eq!(bytes, expected.as_bytes());
}

#[test]
fn what_is_ready_is_the_complete_lines_and_the_rest_waits_for_its_newline() {
    let mut buffer = LineBuffer::default();
    assert_eq!(buffer.push(b"ab"), b"");
    assert_eq!(buffer.push(b"c\nd"), b"abc\n");
    assert_eq!(buffer.push(b"e\nf\ng"), b"de\nf\n");
    assert_eq!(buffer.rest(), b"g");
}

#[test]
fn a_line_over_64_kib_is_ready_in_full_pieces_and_the_rest_waits() {
    let mut buffer = LineBuffer::default();
    let ready = buffer.push(&vec![b'x'; 70_000]);
    assert_eq!(ready.len(), 64 * 1024);
    assert_eq!(buffer.rest().len(), 70_000 - 64 * 1024);
}

#[test]
fn a_write_is_made_in_pieces_of_at_most_64_kib() {
    struct Sizes(Vec<usize>);
    impl Write for Sizes {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.push(bytes.len());
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut sizes = Sizes(Vec::new());
    write_pieces(&mut sizes, &vec![b'x'; 200 * 1024]).expect("the write works");
    assert_eq!(sizes.0.iter().sum::<usize>(), 200 * 1024);
    assert!(
        sizes.0.iter().all(|size| *size <= 64 * 1024),
        "{:?}",
        sizes.0
    );
}
