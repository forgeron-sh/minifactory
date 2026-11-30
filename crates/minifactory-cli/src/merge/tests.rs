use std::path::Path;

use super::*;
use crate::checks::tail;

fn log_of(lines: usize) -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().unwrap();
    let text: String = (1..=lines).map(|n| format!("line {n}\n")).collect();
    std::fs::write(file.path(), text).unwrap();
    file
}

#[test]
fn the_tail_of_a_long_log_is_its_last_20_lines() {
    let file = log_of(25);
    let lines = tail(file.path());
    assert_eq!(lines.len(), 20, "{lines:?}");
    assert_eq!(lines.first().map(String::as_str), Some("line 6"));
    assert_eq!(lines.last().map(String::as_str), Some("line 25"));
}

#[test]
fn the_tail_of_a_short_log_is_all_of_it() {
    let file = log_of(3);
    assert_eq!(tail(file.path()), ["line 1", "line 2", "line 3"]);
}

#[test]
fn the_tail_of_a_log_that_cannot_be_read_says_so() {
    let lines = tail(Path::new("/nonexistent/merge.log"));
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("cannot read the log"), "{lines:?}");
}

/// Steps that record the order they ran in, and raise an interrupt after `raise_after` of
/// them (none: never).
struct Fake {
    ran: Vec<&'static str>,
    /// How many times the push ran, apart from `ran`, which the order tests compare.
    pushed: u32,
    raise_after: Option<usize>,
    verdict: Verdict,
}

impl Fake {
    fn new(raise_after: Option<usize>) -> Self {
        Self {
            ran: Vec::new(),
            pushed: 0,
            raise_after,
            verdict: Verdict::Passed,
        }
    }

    fn step(&mut self, name: &'static str) {
        self.ran.push(name);
    }
}

impl Steps for Fake {
    fn interrupted(&mut self) -> Option<u8> {
        self.raise_after
            .is_some_and(|after| self.ran.len() >= after)
            .then_some(130)
    }

    fn checks(&mut self) -> Result<Vec<Outcome>> {
        self.step("checks");
        Ok(vec![Outcome {
            name: "fine".to_owned(),
            verdict: self.verdict.clone(),
            duration: std::time::Duration::ZERO,
            log: std::path::PathBuf::from("fine.log"),
        }])
    }

    fn move_base(&mut self) -> Result<()> {
        self.step("move");
        Ok(())
    }

    fn push(&mut self) -> Pushes {
        self.pushed += 1;
        Pushes {
            pushed: vec!["pushed".to_owned()],
            ..Pushes::default()
        }
    }
}

#[test]
fn without_an_interrupt_the_checks_run_and_then_the_base_moves() {
    let mut fake = Fake::new(None);
    let course = proceed(&mut fake).unwrap();
    assert_eq!(fake.ran, ["checks", "move"]);
    assert!(
        matches!(course, Course::Moved { then: None, .. }),
        "{course:?}"
    );
}

#[test]
fn an_interrupt_before_the_checks_starts_nothing() {
    let mut fake = Fake::new(Some(0));
    let course = proceed(&mut fake).unwrap();
    assert!(fake.ran.is_empty(), "{:?}", fake.ran);
    assert!(
        matches!(course, Course::Interrupted { code: 130, .. }),
        "{course:?}"
    );
}

#[test]
fn an_interrupt_after_the_checks_leaves_the_base_unmoved() {
    let mut fake = Fake::new(Some(1));
    let course = proceed(&mut fake).unwrap();
    assert_eq!(fake.ran, ["checks"]);
    assert!(
        matches!(course, Course::Interrupted { code: 130, .. }),
        "{course:?}"
    );
}

#[test]
fn an_interrupt_once_the_move_has_started_lets_it_finish_and_is_reported_after() {
    // Raised the moment the move starts: seen only after it.
    let mut fake = Fake::new(Some(2));
    let course = proceed(&mut fake).unwrap();
    assert_eq!(fake.ran, ["checks", "move"]);
    assert!(
        matches!(
            course,
            Course::Moved {
                then: Some(130),
                ..
            }
        ),
        "{course:?}"
    );
}

#[test]
fn a_failing_check_is_a_failure_whatever_was_raised_after_it() {
    let mut fake = Fake::new(Some(1));
    fake.verdict = Verdict::Failed(3);
    let course = proceed(&mut fake).unwrap();
    assert_eq!(fake.ran, ["checks"]);
    assert!(matches!(course, Course::Failed { .. }), "{course:?}");
}

#[test]
fn a_lost_check_is_a_failure_and_the_base_does_not_move() {
    let mut fake = Fake::new(None);
    fake.verdict = Verdict::Lost("the poll failed".to_owned());
    let course = proceed(&mut fake).unwrap();
    assert_eq!(fake.ran, ["checks"]);
    assert!(matches!(course, Course::Failed { .. }), "{course:?}");
}

#[test]
fn the_push_runs_once_after_the_move() {
    let mut fake = Fake::new(None);
    let course = proceed(&mut fake).unwrap();
    assert_eq!(fake.pushed, 1);
    match course {
        Course::Moved { pushes, .. } => assert_eq!(pushes.pushed, ["pushed"]),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_push_does_not_run_when_an_interrupt_was_seen_after_the_move() {
    let mut fake = Fake::new(Some(2));
    let course = proceed(&mut fake).unwrap();
    assert_eq!(fake.ran, ["checks", "move"]);
    assert_eq!(fake.pushed, 0);
    match course {
        Course::Moved { pushes, then, .. } => {
            assert_eq!(then, Some(130));
            assert!(pushes.pushed.is_empty());
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_push_does_not_run_when_the_base_did_not_move() {
    for (raise_after, verdict) in [
        (Some(0), Verdict::Passed),
        (Some(1), Verdict::Passed),
        (None, Verdict::Failed(1)),
    ] {
        let mut fake = Fake::new(raise_after);
        fake.verdict = verdict;
        proceed(&mut fake).unwrap();
        assert_eq!(fake.pushed, 0, "{raise_after:?}");
    }
}
