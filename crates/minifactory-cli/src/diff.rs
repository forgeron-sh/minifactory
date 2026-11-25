//! What changed between two saves of a drive, file by file and line by line. Pure: the
//! command reads the two saves from the store and hands their files here.

/// How a file differs between the two saves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Added,
    Removed,
    Modified,
}

impl Change {
    pub const fn as_str(self) -> &'static str {
        match self {
            Change::Added => "added",
            Change::Removed => "removed",
            Change::Modified => "modified",
        }
    }
}

/// Which side of the comparison a line of a hunk belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Context,
    Removed,
    Added,
}

impl LineKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            LineKind::Context => "context",
            LineKind::Removed => "removed",
            LineKind::Added => "added",
        }
    }

    const fn mark(self) -> char {
        match self {
            LineKind::Context => ' ',
            LineKind::Removed => '-',
            LineKind::Added => '+',
        }
    }
}

/// One line of a hunk, without its line break.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub kind: LineKind,
    pub text: String,
    /// The line is the last of its file and has no line break after it.
    pub no_newline: bool,
}

/// A run of changed lines with their context, in the unified form. A start is the
/// number of the first line, from 1; for a count of 0 it is the line before, as git
/// prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub old_start: usize,
    pub old_lines: usize,
    pub new_start: usize,
    pub new_lines: usize,
    pub lines: Vec<Line>,
}

/// A file that differs between the two saves. A binary file has no hunks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDiff {
    pub path: String,
    pub change: Change,
    pub binary: bool,
    pub hunks: Vec<Hunk>,
}

/// The files that differ between `old` and `new`, in path order; an unchanged file is
/// absent.
pub fn compare(_old: &[(String, Vec<u8>)], _new: &[(String, Vec<u8>)]) -> Vec<FileDiff> {
    Vec::new()
}

/// The lines the text output prints for `file`: its own line, then its hunks.
pub fn text(_file: &FileDiff) -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(list: &[(&str, &[u8])]) -> Vec<(String, Vec<u8>)> {
        list.iter()
            .map(|(path, bytes)| ((*path).to_owned(), bytes.to_vec()))
            .collect()
    }

    /// Lines `1` to `count`, each `line <n>`, each with its line break.
    fn numbered(count: usize) -> String {
        (1..=count).map(|n| format!("line {n}\n")).collect()
    }

    /// `numbered(count)` with each line of `changed` replaced.
    fn changed(count: usize, changed: &[usize]) -> String {
        (1..=count)
            .map(|n| {
                if changed.contains(&n) {
                    format!("changed {n}\n")
                } else {
                    format!("line {n}\n")
                }
            })
            .collect()
    }

    fn one(old: &str, new: &str) -> Vec<FileDiff> {
        compare(
            &files(&[("f.txt", old.as_bytes())]),
            &files(&[("f.txt", new.as_bytes())]),
        )
    }

    fn all_text(diffs: &[FileDiff]) -> Vec<String> {
        diffs.iter().flat_map(text).collect()
    }

    fn headers(diffs: &[FileDiff]) -> Vec<(usize, usize, usize, usize)> {
        diffs
            .iter()
            .flat_map(|file| &file.hunks)
            .map(|hunk| {
                (
                    hunk.old_start,
                    hunk.old_lines,
                    hunk.new_start,
                    hunk.new_lines,
                )
            })
            .collect()
    }

    #[test]
    fn added_removed_and_modified_files_in_path_order_and_an_unchanged_one_absent() {
        let old = files(&[
            ("a.txt", b"gone\n"),
            ("b.txt", b"same\n"),
            ("c/d.txt", b"old\n"),
        ]);
        let new = files(&[
            ("b.txt", b"same\n"),
            ("c/d.txt", b"new\n"),
            ("e.txt", b"fresh\n"),
        ]);
        let diffs = compare(&old, &new);
        let listed: Vec<(&str, Change, bool)> = diffs
            .iter()
            .map(|file| (file.path.as_str(), file.change, file.binary))
            .collect();
        assert_eq!(
            listed,
            [
                ("a.txt", Change::Removed, false),
                ("c/d.txt", Change::Modified, false),
                ("e.txt", Change::Added, false),
            ]
        );
        assert_eq!(
            all_text(&diffs),
            [
                "removed a.txt",
                "@@ -1,1 +0,0 @@",
                "-gone",
                "modified c/d.txt",
                "@@ -1,1 +1,1 @@",
                "-old",
                "+new",
                "added e.txt",
                "@@ -0,0 +1,1 @@",
                "+fresh",
            ]
        );
    }

    #[test]
    fn the_order_of_the_input_does_not_change_the_path_order() {
        let old = files(&[("z.txt", b"1\n"), ("a.txt", b"1\n")]);
        let new = files(&[("a.txt", b"2\n"), ("z.txt", b"2\n")]);
        let paths: Vec<String> = compare(&old, &new)
            .into_iter()
            .map(|file| file.path)
            .collect();
        assert_eq!(paths, ["a.txt", "z.txt"]);
    }

    #[test]
    fn an_unchanged_file_is_absent() {
        let same = files(&[("a.txt", b"one\ntwo\n"), ("b.bin", &[0xff, 0x00])]);
        assert!(compare(&same, &same).is_empty());
        assert!(compare(&[], &[]).is_empty());
    }

    #[test]
    fn an_added_file_is_one_hunk_of_added_lines() {
        let diffs = compare(&[], &files(&[("f.txt", numbered(10).as_bytes())]));
        assert_eq!(headers(&diffs), [(0, 0, 1, 10)]);
        let hunk = diffs.iter().flat_map(|file| &file.hunks).next();
        let kinds: Vec<LineKind> = hunk
            .map(|hunk| hunk.lines.iter().map(|line| line.kind).collect())
            .unwrap_or_default();
        assert_eq!(kinds, [LineKind::Added; 10]);
        let printed = all_text(&diffs);
        assert_eq!(printed.first().map(String::as_str), Some("added f.txt"));
        assert_eq!(printed.get(2).map(String::as_str), Some("+line 1"));
        assert_eq!(printed.last().map(String::as_str), Some("+line 10"));
        assert_eq!(printed.len(), 12);
    }

    #[test]
    fn a_removed_file_is_one_hunk_of_removed_lines() {
        let diffs = compare(&files(&[("f.txt", numbered(10).as_bytes())]), &[]);
        assert_eq!(headers(&diffs), [(1, 10, 0, 0)]);
        let printed = all_text(&diffs);
        assert_eq!(printed.first().map(String::as_str), Some("removed f.txt"));
        assert_eq!(printed.get(1).map(String::as_str), Some("@@ -1,10 +0,0 @@"));
        assert!(printed.iter().skip(2).all(|line| line.starts_with('-')));
        assert_eq!(printed.len(), 12);
    }

    #[test]
    fn a_change_on_the_first_line() {
        let diffs = one(&numbered(10), &changed(10, &[1]));
        assert_eq!(
            all_text(&diffs),
            [
                "modified f.txt",
                "@@ -1,4 +1,4 @@",
                "-line 1",
                "+changed 1",
                " line 2",
                " line 3",
                " line 4",
            ]
        );
    }

    #[test]
    fn a_change_on_the_last_line() {
        let diffs = one(&numbered(10), &changed(10, &[10]));
        assert_eq!(
            all_text(&diffs),
            [
                "modified f.txt",
                "@@ -7,4 +7,4 @@",
                " line 7",
                " line 8",
                " line 9",
                "-line 10",
                "+changed 10",
            ]
        );
    }

    #[test]
    fn three_lines_of_context_on_each_side() {
        let diffs = one(&numbered(20), &changed(20, &[10]));
        assert_eq!(
            all_text(&diffs),
            [
                "modified f.txt",
                "@@ -7,7 +7,7 @@",
                " line 7",
                " line 8",
                " line 9",
                "-line 10",
                "+changed 10",
                " line 11",
                " line 12",
                " line 13",
            ]
        );
    }

    #[test]
    fn two_changes_seven_unchanged_lines_apart_give_two_hunks() {
        // Lines 4 to 10 are unchanged: seven lines.
        let diffs = one(&numbered(20), &changed(20, &[3, 11]));
        assert_eq!(headers(&diffs), [(1, 6, 1, 6), (8, 7, 8, 7)]);
        let printed = all_text(&diffs);
        assert_eq!(
            printed
                .get(1..=8)
                .map(<[String]>::to_vec)
                .unwrap_or_default(),
            [
                "@@ -1,6 +1,6 @@",
                " line 1",
                " line 2",
                "-line 3",
                "+changed 3",
                " line 4",
                " line 5",
                " line 6",
            ]
        );
        assert_eq!(printed.get(9).map(String::as_str), Some("@@ -8,7 +8,7 @@"));
    }

    #[test]
    fn two_changes_five_or_six_unchanged_lines_apart_give_one_hunk() {
        // Lines 4 to 8 are unchanged: five lines.
        let diffs = one(&numbered(20), &changed(20, &[3, 9]));
        assert_eq!(headers(&diffs), [(1, 12, 1, 12)]);
        // Lines 4 to 9 are unchanged: six lines, the most that still joins two hunks.
        let diffs = one(&numbered(20), &changed(20, &[3, 10]));
        assert_eq!(headers(&diffs), [(1, 13, 1, 13)]);
    }

    #[test]
    fn a_last_line_without_a_line_break_is_marked() {
        let diffs = one("a\nb", "a\nc");
        assert_eq!(
            all_text(&diffs),
            [
                "modified f.txt",
                "@@ -1,2 +1,2 @@",
                " a",
                "-b",
                "\\ No newline at end of file",
                "+c",
                "\\ No newline at end of file",
            ]
        );
        let marked: Vec<bool> = diffs
            .iter()
            .flat_map(|file| &file.hunks)
            .flat_map(|hunk| &hunk.lines)
            .map(|line| line.no_newline)
            .collect();
        assert_eq!(marked, [false, true, true]);
    }

    #[test]
    fn a_file_whose_only_change_is_its_final_line_break_is_modified() {
        let diffs = one("a\nb", "a\nb\n");
        assert_eq!(
            all_text(&diffs),
            [
                "modified f.txt",
                "@@ -1,2 +1,2 @@",
                " a",
                "-b",
                "\\ No newline at end of file",
                "+b",
            ]
        );
        let diffs = one("a\nb\n", "a\nb");
        assert_eq!(
            all_text(&diffs),
            [
                "modified f.txt",
                "@@ -1,2 +1,2 @@",
                " a",
                "-b",
                "+b",
                "\\ No newline at end of file",
            ]
        );
    }

    #[test]
    fn a_file_that_is_not_utf8_is_binary_with_no_hunk() {
        let old = files(&[("x.bin", &[0xff, 0x00, 0x41]), ("y.txt", b"text\n")]);
        let new = files(&[("x.bin", &[0xfe, 0x42]), ("y.txt", &[0xc3, 0x28])]);
        let diffs = compare(&old, &new);
        let listed: Vec<(&str, Change, bool, usize)> = diffs
            .iter()
            .map(|file| {
                (
                    file.path.as_str(),
                    file.change,
                    file.binary,
                    file.hunks.len(),
                )
            })
            .collect();
        assert_eq!(
            listed,
            [
                ("x.bin", Change::Modified, true, 0),
                ("y.txt", Change::Modified, true, 0),
            ]
        );
        assert_eq!(
            all_text(&diffs),
            ["binary x.bin differs", "binary y.txt differs"]
        );
    }

    #[test]
    fn an_added_or_removed_binary_file_has_no_hunk() {
        let bytes: &[u8] = &[0x80, 0x81];
        let added = compare(&[], &files(&[("a.bin", bytes)]));
        let removed = compare(&files(&[("a.bin", bytes)]), &[]);
        for (diffs, change) in [(added, Change::Added), (removed, Change::Removed)] {
            let listed: Vec<(Change, bool, usize)> = diffs
                .iter()
                .map(|file| (file.change, file.binary, file.hunks.len()))
                .collect();
            assert_eq!(listed, [(change, true, 0)]);
            assert_eq!(all_text(&diffs), ["binary a.bin differs"]);
        }
    }
}
