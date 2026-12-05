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
