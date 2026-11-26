//! `diff`: what changed between two saves of a drive, file by file and line by line.
//! It writes nothing. The comparison is pure: `run` reads the two saves from the store,
//! under the drive's readers rule, and hands their files to `compare`.

use std::collections::{BTreeMap, BTreeSet};

use similar::{ChangeTag, DiffOp, TextDiff};

use anyhow::Result;
use minifactory_model::{DriveId, EntityKind};
use minifactory_store::{DriveSave, Store, StoreError};
use serde_json::{Value, json};

use crate::actor::Actor;
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;

/// Lines of context around a change, as git prints by default.
const CONTEXT: usize = 3;

/// What git prints after a last line that has no line break.
const NO_NEWLINE: &str = "\\ No newline at end of file";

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

fn by_path(files: &[(String, Vec<u8>)]) -> BTreeMap<&str, &[u8]> {
    files
        .iter()
        .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
        .collect()
}

/// Why reading a save failed, with the command that fixes it.
fn failure(id: DriveId, actor: Actor, err: &StoreError) -> Failure {
    let what = format!("cannot diff {id}");
    match err {
        StoreError::DriveRefused { .. } => Failure::new(
            format!("cannot run minifactory diff as {actor}"),
            err,
            Some(format!(
                "a reader of {id} runs minifactory diff {id}, or the human does"
            )),
        ),
        StoreError::Missing { .. } => shown::missing(&id, EntityKind::Drive),
        StoreError::DriveCleaned { at, .. } => crate::drive::cleaned(what, id, *at),
        StoreError::NoSuchSave { saves, .. } => Failure::new(
            what,
            err,
            Some(format!("give --from and --to from 0 to {saves}")),
        ),
        StoreError::Git { .. }
        | StoreError::Corrupt { .. }
        | StoreError::Invalid { .. }
        | StoreError::Board(_)
        | StoreError::Refused(_)
        | StoreError::Conflict { .. }
        | StoreError::Exhausted(_)
        | StoreError::Transport { .. }
        | StoreError::Rejected { .. }
        | StoreError::WorktreeHeld { .. }
        | StoreError::WorktreeDirty { .. }
        | StoreError::MergeDetached
        | StoreError::MergeOntoMissionBranch { .. }
        | StoreError::MissionBranchMissing { .. }
        | StoreError::MergeConflict { .. }
        | StoreError::BaseDirty { .. }
        | StoreError::BaseMoved { .. }
        | StoreError::NeedsGroup { .. }
        | StoreError::CounterLowered { .. }
        | StoreError::NotAllocated { .. }
        | StoreError::Locked { .. }
        | StoreError::NoRepository { .. }
        | StoreError::NotARemote { .. }
        | StoreError::UnreadableItem { .. }
        | StoreError::Unhashable { .. }
        | StoreError::WrongRecord { .. }
        | StoreError::DriveContent { .. }
        | StoreError::DriveMoved { .. }
        | StoreError::DriveFolder { .. }
        | StoreError::NotCleanable(_)
        | StoreError::CleanNotPushed { .. } => Failure::store_or(
            what,
            err,
            format!(
                "minifactory show {id}; minifactory list drives reports a content ref that cannot be read"
            ),
        ),
    }
}

/// A save as the JSON names it: its number, and its time and message above 0.
fn save_json(number: usize, history: &[DriveSave]) -> Value {
    match number.checked_sub(1).and_then(|index| history.get(index)) {
        Some(save) => json!({
            "save": number,
            "at": crate::time::utc(save.at),
            "message": save.message,
        }),
        None => json!({ "save": number }),
    }
}

fn file_json(file: &FileDiff) -> Value {
    json!({
        "path": file.path,
        "change": file.change.as_str(),
        "binary": file.binary,
        "hunks": file.hunks.iter().map(|hunk| json!({
            "old_start": hunk.old_start,
            "old_lines": hunk.old_lines,
            "new_start": hunk.new_start,
            "new_lines": hunk.new_lines,
            "lines": hunk.lines.iter().map(|line| json!({
                "kind": line.kind.as_str(),
                "text": line.text,
                "no_newline": line.no_newline,
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    })
}

pub fn run(input: &str, from: Option<usize>, to: Option<usize>) -> Result<Output> {
    let actor = Actor::from_env()?;
    let id: DriveId = shown::parse(input, EntityKind::Drive)?;
    let store = crate::init::open()?;
    let role = role_of(actor);
    let read = |save: usize| {
        store
            .drive_save_files(id, save, role)
            .map_err(|err| failure(id, actor, &err))
    };
    // Save 0 reads nothing, so this checks only that the drive exists and that the
    // role may read it, before its saves are counted.
    read(0)?;
    let history = history(&store, id, actor)?;
    let to = to.unwrap_or(history.len());
    let from = from.unwrap_or_else(|| to.saturating_sub(1));
    if history.is_empty() && from == 0 && to == 0 {
        return Ok(Output::new(
            vec![format!("{id} was never saved")],
            json!({
                "drive": id.to_string(),
                "from": save_json(0, &history),
                "to": save_json(0, &history),
                "files": [],
            }),
        ));
    }
    let files = compare(&read(from)?, &read(to)?);
    let mut text = vec![format!("{id}: save {from} -> save {to}")];
    if files.is_empty() {
        text.push(format!("no change between save {from} and save {to}"));
    }
    text.extend(files.iter().flat_map(self::text));
    Ok(Output::new(
        text,
        json!({
            "drive": id.to_string(),
            "from": save_json(from, &history),
            "to": save_json(to, &history),
            "files": files.iter().map(file_json).collect::<Vec<_>>(),
        }),
    ))
}

fn history(store: &Store, id: DriveId, actor: Actor) -> Result<Vec<DriveSave>, Failure> {
    store
        .drive_history(id)
        .map_err(|err| failure(id, actor, &err))
}

/// The files that differ between `old` and `new`, in path order; an unchanged file is
/// absent.
pub fn compare(old: &[(String, Vec<u8>)], new: &[(String, Vec<u8>)]) -> Vec<FileDiff> {
    let old = by_path(old);
    let new = by_path(new);
    let paths: BTreeSet<&str> = old.keys().chain(new.keys()).copied().collect();
    paths
        .into_iter()
        .filter_map(|path| {
            let (change, before, after) = match (old.get(path), new.get(path)) {
                (None, None) => return None,
                (None, Some(&after)) => (Change::Added, &[][..], after),
                (Some(&before), None) => (Change::Removed, before, &[][..]),
                (Some(before), Some(after)) if before == after => return None,
                (Some(&before), Some(&after)) => (Change::Modified, before, after),
            };
            let (binary, hunks) = match (std::str::from_utf8(before), std::str::from_utf8(after)) {
                (Ok(before), Ok(after)) => (false, hunks(before, after)),
                // Bytes that are not text are never split into lines, so never printed.
                (Err(_), _) | (_, Err(_)) => (true, Vec::new()),
            };
            Some(FileDiff {
                path: path.to_owned(),
                change,
                binary,
                hunks,
            })
        })
        .collect()
}

/// The first line of a range, from 1; for an empty range the line before it, as git
/// numbers it.
const fn start(range: &std::ops::Range<usize>) -> usize {
    if range.start == range.end {
        range.start
    } else {
        range.start + 1
    }
}

fn hunks(old: &str, new: &str) -> Vec<Hunk> {
    let diff = TextDiff::from_lines(old, new);
    diff.grouped_ops(CONTEXT)
        .iter()
        .filter_map(|group| {
            let (first, last) = (group.first()?, group.last()?);
            let old_range = first.old_range().start..last.old_range().end;
            let new_range = first.new_range().start..last.new_range().end;
            let lines = group
                .iter()
                .flat_map(|op: &DiffOp| diff.iter_changes(op))
                .map(|change| Line {
                    kind: match change.tag() {
                        ChangeTag::Equal => LineKind::Context,
                        ChangeTag::Delete => LineKind::Removed,
                        ChangeTag::Insert => LineKind::Added,
                    },
                    text: change
                        .value()
                        .strip_suffix('\n')
                        .unwrap_or(change.value())
                        .to_owned(),
                    no_newline: change.missing_newline(),
                })
                .collect();
            Some(Hunk {
                old_start: start(&old_range),
                old_lines: old_range.len(),
                new_start: start(&new_range),
                new_lines: new_range.len(),
                lines,
            })
        })
        .collect()
}

/// The lines the text output prints for `file`: its own line, then its hunks.
pub fn text(file: &FileDiff) -> Vec<String> {
    let head = if file.binary {
        format!("binary {} differs", file.path)
    } else {
        format!("{} {}", file.change.as_str(), file.path)
    };
    let mut lines = vec![head];
    for hunk in &file.hunks {
        lines.push(format!(
            "@@ -{},{} +{},{} @@",
            hunk.old_start, hunk.old_lines, hunk.new_start, hunk.new_lines
        ));
        for line in &hunk.lines {
            lines.push(format!("{}{}", line.kind.mark(), line.text));
            if line.no_newline {
                lines.push(NO_NEWLINE.to_owned());
            }
        }
    }
    lines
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
