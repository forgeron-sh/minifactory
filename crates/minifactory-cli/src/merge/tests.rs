use super::*;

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
