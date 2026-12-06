//! A job's log as the view shows it (DEC-0078): the host's raw text with its escape
//! sequences removed, cut into windows so a 50,000-line job is never held whole by a
//! screen, and the lines that failed picked out. Pure: the server reads the text from the
//! code host and the view draws what this returns.

use serde::{Deserialize, Serialize};

/// The most lines one window holds, whatever a caller asks.
pub const WINDOW_MAX: usize = 500;

/// A slice of one job's log: `total` lines in all, those from `start` on that fit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogWindow {
    pub job: String,
    pub total: usize,
    pub start: usize,
    pub lines: Vec<String>,
}

impl LogWindow {
    /// The window of `text` from line `start`, of at most `limit` lines and never more
    /// than [`WINDOW_MAX`]. A start past the end gives no lines.
    pub fn of(job: &str, text: &str, start: usize, limit: usize) -> Self {
        let clean = strip_escapes(text);
        let total = clean.lines().count();
        let lines = clean
            .lines()
            .skip(start)
            .take(limit.min(WINDOW_MAX))
            .map(str::to_owned)
            .collect();
        Self {
            job: job.to_owned(),
            total,
            start,
            lines,
        }
    }

    /// The last `limit` lines of `text`, which is what a running job's reader wants.
    pub fn tail(job: &str, text: &str, limit: usize) -> Self {
        let total = strip_escapes(text).lines().count();
        Self::of(
            job,
            text,
            total.saturating_sub(limit.min(WINDOW_MAX)),
            limit,
        )
    }

    /// The line number a window after this one starts at, none at the end of the log.
    pub fn next_start(&self) -> Option<usize> {
        let next = self.start.saturating_add(self.lines.len());
        (next < self.total && !self.lines.is_empty()).then_some(next)
    }
}

/// `text` without ANSI escape sequences: CSI (`ESC [ ... final`), OSC (`ESC ] ... BEL` or
/// `ESC \`), and a lone `ESC` with the character after it. Other control characters but
/// the newline and the tab go too, so a log cannot move the cursor of the terminal.
pub fn strip_escapes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' => match chars.next() {
                Some('[') => {
                    // Parameters and intermediates run to a byte of 0x40 to 0x7e.
                    for next in chars.by_ref() {
                        if ('\u{40}'..='\u{7e}').contains(&next) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    while let Some(next) = chars.next() {
                        if next == '\u{7}' {
                            break;
                        }
                        if next == '\u{1b}' {
                            chars.next_if_eq(&'\\');
                            break;
                        }
                    }
                }
                Some(_) | None => {}
            },
            '\r' => {}
            '\n' => out.push(c),
            // A tab has no width on a screen, so it becomes the spaces a reader sees.
            '\t' => out.push_str("    "),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// Whether a line of a log says something failed: the host's own error annotation, or
/// what a compiler, a test runner or a shell prints for a failure.
pub fn is_failing(line: &str) -> bool {
    // GitHub puts a timestamp before the text of each line.
    let body = line
        .split_once(' ')
        .filter(|(stamp, _)| stamp.ends_with('Z') && stamp.contains('T'))
        .map_or(line, |(_, rest)| rest)
        .trim_start();
    body.starts_with("##[error]")
        || body.starts_with("error:")
        || body.starts_with("error[")
        || body.starts_with("Error:")
        || body.starts_with("FAILED")
        || body.contains("panicked at")
}

/// The first line of `text` that failed, escapes removed, as the graph shows it under a
/// failed job.
pub fn first_failing_line(text: &str) -> Option<String> {
    strip_escapes(text)
        .lines()
        .find(|line| is_failing(line))
        .map(|line| line.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_and_cursor_sequences_are_removed_and_the_text_stays() {
        let raw = "\u{1b}[31;1merror\u{1b}[0m: no\r\n\u{1b}]0;title\u{7}ok\u{1b}[2K\n";
        assert_eq!(strip_escapes(raw), "error: no\nok\n");
        assert!(!strip_escapes(raw).contains('\u{1b}'));
    }

    #[test]
    fn a_cut_escape_at_the_end_is_dropped_without_panicking() {
        assert_eq!(strip_escapes("a\u{1b}[3"), "a");
        assert_eq!(strip_escapes("a\u{1b}"), "a");
    }

    #[test]
    fn a_window_of_a_fifty_thousand_line_log_holds_the_lines_asked_and_the_total() {
        let text: String = (0..50_000).map(|n| format!("line {n}\n")).collect();
        let window = LogWindow::of("build", &text, 49_990, 100);
        assert_eq!(window.total, 50_000);
        assert_eq!(window.lines.len(), 10);
        assert_eq!(window.lines.first().map(String::as_str), Some("line 49990"));
        assert_eq!(window.next_start(), None);
        let first = LogWindow::of("build", &text, 0, 10_000);
        assert_eq!(first.lines.len(), WINDOW_MAX);
        assert_eq!(first.next_start(), Some(WINDOW_MAX));
    }

    #[test]
    fn the_tail_is_the_last_lines_and_ends_the_log() {
        let text: String = (0..1_000).map(|n| format!("line {n}\n")).collect();
        let tail = LogWindow::tail("build", &text, 3);
        assert_eq!(tail.lines, ["line 997", "line 998", "line 999"]);
        assert_eq!(
            (tail.start, tail.total, tail.next_start()),
            (997, 1_000, None)
        );
        assert_eq!(LogWindow::tail("b", "a\nb\n", 10).start, 0);
    }

    #[test]
    fn a_start_past_the_end_gives_no_lines() {
        let window = LogWindow::of("j", "a\nb\n", 9, 10);
        assert_eq!(window.total, 2);
        assert!(window.lines.is_empty());
        assert_eq!(window.next_start(), None);
    }

    #[test]
    fn failing_lines_are_found_after_the_hosts_timestamp() {
        assert!(is_failing(
            "2026-12-05T10:00:00.1234567Z ##[error]Process completed with exit code 1."
        ));
        assert!(is_failing("error[E0308]: mismatched types"));
        assert!(is_failing("thread 'x' panicked at src/lib.rs:1:1"));
        assert!(!is_failing("2026-12-05T10:00:00Z Compiling a v0.1.0"));
        assert!(!is_failing("no errors here"));
    }

    #[test]
    fn the_first_failing_line_ignores_escapes() {
        let log = "ok\n\u{1b}[31merror\u{1b}[0m: boom\nerror: later\n";
        assert_eq!(first_failing_line(log).as_deref(), Some("error: boom"));
        assert_eq!(first_failing_line("fine\n"), None);
    }
}
