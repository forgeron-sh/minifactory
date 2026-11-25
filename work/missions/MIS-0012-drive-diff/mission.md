+++
id = "MIS-0012"
title = "CLI: diff two saves of a drive"
status = "ready"
lane = "full"
difficulty = "medium"
model = "opus"
decided = ["DEC-0004", "DEC-0006"]
context = ["CLAUDE.md", "work/decisions/DEC-0004-drives.md", "work/missions/MIS-0008-drives/mission.md", "crates/minifactory-store/src/drive.rs", "crates/minifactory-cli/src/drive.rs", "crates/minifactory-cli/src/search.rs", "crates/minifactory-cli/tests/cli/drive.rs"]
touches = ["crates/minifactory-store/src/drive.rs", "crates/minifactory-store/src/error.rs", "crates/minifactory-cli/src/failure.rs", "crates/minifactory-cli/src/drive.rs", "crates/minifactory-cli/src/init.rs", "crates/minifactory-cli/src/read.rs", "crates/minifactory-store/tests/store/diffs.rs", "crates/minifactory-store/tests/store/main.rs", "crates/minifactory-cli/src/diff.rs", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/Cargo.toml", "crates/minifactory-cli/tests/cli/diff.rs", "crates/minifactory-cli/tests/cli/main.rs", "crates/minifactory-cli/tests/cli/common.rs", "Cargo.lock"]
drives = []
+++

## Objective

A drive's content is saved as commits of a content ref (DEC-0004, MIS-0008), and GitHub shows none of it (DEC-0006). Today `drive status` lists the files a folder changed since its restore, but nothing shows what changed between two saves, line by line. After this mission, `minifactory diff <DRV-ID> [--from <N>] [--to <N>]` prints, for two saves of a drive, every file added, removed or modified, with a unified line diff of each text file, as text and as one `--json` value. It reads only, and it applies the drive's readers rule exactly as `drive restore` does. Entities other than drives are not diffed: their bodies are written once at creation (MIS-0006), and `log` already shows their events.

## Scope

**Out of scope.**
- Diffing the folder on disk against a save: `drive status` lists those files; line diffs of a folder are a later mission if use asks for it.
- Diffing missions, milestones, fixes or decisions: their text does not change after creation; `log` shows their events.
- A command that lists the saves of a drive with their numbers: `diff` prints the numbers and messages of the two saves it compares; a listing is a later mission.
- Renames and moves detected as such: a moved file is one file removed and one added.
- Word-level or character-level diffs, colour, a pager, options for the number of context lines.
- Any change to `drive save`, `drive restore`, `drive status` or the store's write paths.

**Accepted risks.**
- A save written before the drive's current limits may fail the content check that restore applies; `diff` then refuses it with the same error as `drive restore`. Accepted: one rule for reading a save.
- A large text file is diffed in memory; the drive's size cap (DEC-0004) bounds it.
- Content refs built by hand with git plumbing outside the store: accepted, as in MIS-0008, the store trusts its own clones; `diff` reports what the store reports.

**Review focus.**
- The readers rule on the new read path: an agent role not among a drive's readers reads nothing through `diff`, in the store and through the binary: milestones 1 and 3.
- Save numbering at its edges: save 0 (nothing), save 1, the last save, one past the last, and a drive never saved: milestones 1 and 3.
- Hunk boundaries: context of three lines, two changes far apart give two hunks, near ones merge, a change on the first or the last line, a last line without a line break: milestone 2.
- Binary files: a file whose bytes are not UTF-8 is reported without lines and never printed raw: milestone 2.

## Milestones

1. **The files of one save, with the readers rule, tests first.** A new public method on `Store` in `crates/minifactory-store/src/drive.rs`: `drive_save_files(&self, id: DriveId, save: usize, role: Role) -> Result<Vec<(String, Vec<u8>)>, StoreError>`, returning every file of save number `save` with its bytes, sorted by path. Saves are numbered from 1, oldest first, in the order `drive_history` (exists, reuse) returns them; save 0 is the empty content and returns no file. A role that `Drive::may_restore` refuses gets `StoreError::DriveRefused` with `action: "read"`, the same check `restore_drive` makes first (exists, follow it); a save number past the last gets a new `StoreError` variant that names the drive and the number of saves (in `error.rs`, with its arm in each exhaustive match on `StoreError` in the CLI: `failure.rs`, `drive.rs`, `init.rs` and `read.rs`, the only change allowed in those four files); a drive that does not exist gets the error `restore_drive` gives. The content check is the one restore applies (`checked_files`, exists, reuse). Store tests in `tests/store/diffs.rs`, written first: two saves of a drive with files added, modified and removed between them return exactly their files and bytes; save 0 returns nothing; a drive never saved returns nothing for save 0 and refuses save 1; one past the last is refused; a drive whose readers are only `reviewer` refuses `coder` and accepts `reviewer`; nothing is written by any call (refs compared before and after). Leaves the comparison to milestone 2.

2. **The comparison of two sets of files, tests first.** A module `crates/minifactory-cli/src/diff.rs` holds pure functions that take the files of two saves and return the changed files in path order, each `added`, `removed` or `modified`, with its hunks; unchanged files are absent. A file is text when its bytes are UTF-8, and binary otherwise; a binary file has a change and no hunks. Lines are compared with the `similar` crate (MIT or Apache-2.0; a new dependency of `minifactory-cli` only, with its reason in `Cargo.toml`), with three lines of context, in the unified form: a hunk header `@@ -<old start>,<old count> +<new start>,<new count> @@` with line numbers from 1, then lines marked ` `, `-` or `+`. An added text file is one hunk of `+` lines, a removed one one hunk of `-` lines. When a last line has no line break, the line `\ No newline at end of file` follows it in the hunk, as git prints it. Unit tests in the module, written first, each failing before the code: added, removed and modified files; a change on the first line and on the last line; two changes seven unchanged lines apart give two hunks, and five lines apart give one; a file whose only change is the final line break; a non-UTF-8 file modified; an unchanged file absent. Leaves the command to milestone 3.

3. **The `diff` command, end to end.** `minifactory diff <DRV-ID> [--from <N>] [--to <N>]`: `--to` defaults to the last save, `--from` to the save before `--to` (0 when `--to` is 1); any pair in 0 to the last save is accepted, `--from` greater than `--to` included. The role is the caller's, as `drive restore` derives it (`role_of` in `crates/minifactory-cli/src/drive.rs`, exists and is public, reuse it). Text output: a first line `<DRV-ID>: save <from> -> save <to>`, then for each changed file a line `added <path>`, `removed <path>`, `modified <path>` or `binary <path> differs` followed, for a text file, by its hunks. Two equal saves print `no change between save <from> and save <to>`. A drive never saved prints `<DRV-ID> was never saved` and exits 0. A refused role, a save number out of range, an unknown or malformed drive exit 1 with the one-line error of `crate::failure::Failure` (exists, reuse). `--json` prints one value: `drive`, `from` and `to` (each `save`, and `at` and `message` from `drive_history` for a save above 0), and `files` (each `path`, `change`, `binary`, and `hunks`, each `old_start`, `old_lines`, `new_start`, `new_lines` and `lines`, each `kind` (`context`, `removed`, `added`) and `text`). End-to-end tests in `tests/cli/diff.rs`, through the compiled binary, written first: three saves made with `drive save`, then the default pair, `--from 0`, `--from 3 --to 1`, out of range, never saved, unknown drive, an agent role refused by the readers and the human accepted, text and JSON carrying the same data, and `state_of` unchanged after every form.

## Checklist

- [ ] `Store::drive_save_files` returns exactly the files and bytes of a given save, sorted by path, for save 0, save 1 and the last save of a drive with added, modified and removed files between saves, shown by store tests that fail before the method exists.
- [ ] Readers rule, in the store and through the binary: for a drive whose readers are only `reviewer`, the `coder` role is refused by `Store::drive_save_files` with `DriveRefused` and by `minifactory diff` run with `MINIFACTORY_ROLE=coder` with exit 1 and one line; `reviewer` is accepted in both; on a drive with readers everyone, the human and each agent role (`author`, `coder`, `reviewer`, `fixer`) are accepted, shown by store and end-to-end tests.
- [ ] Save numbers: a number past the last save is refused with an error naming the drive and its number of saves, in the store and through the binary; a drive never saved prints `<DRV-ID> was never saved` and exits 0, shown by store and end-to-end tests.
- [ ] Defaults: with no option, `diff` compares the save before the last with the last; with `--to 1` and no `--from`, it compares save 0 with save 1; `--from 3 --to 1` shows the changes reversed, shown by end-to-end tests.
- [ ] Each changed file is listed once, in path order, as `added`, `removed`, `modified` or `binary ... differs`, and an unchanged file is not listed, shown by unit tests in `diff.rs` and by the end-to-end test.
- [ ] Hunks: three lines of context; headers with line numbers from 1; two changes seven unchanged lines apart give two hunks and five apart give one; a change on the first and on the last line; an added file is all `+`, a removed file all `-`, shown by unit tests that fail before the code.
- [ ] A last line without a line break is followed by `\ No newline at end of file`, and a file whose only change is its final line break is listed as modified, shown by unit tests.
- [ ] A file whose bytes are not UTF-8 is listed as `binary <path> differs` with no hunk, and its bytes are never printed, in text and in JSON, shown by a unit test and an end-to-end test.
- [ ] Two equal saves print `no change between save <from> and save <to>` and exit 0; an unknown drive and a malformed identifier exit 1 with one line on stderr, shown by end-to-end tests.
- [ ] Text and `--json` carry the same data: every `path`, `change` and line `text` of the JSON appears in the text, and the JSON parses, shown by an end-to-end test.
- [ ] `diff` and `drive_save_files` write no ref, no object and nothing in the working tree, shown by comparing the repository before and after in the store test and `state_of` in the end-to-end tests.
- [ ] Preserved behaviour: the existing tests of `drive save`, `drive restore` and `drive status`, in the store and through the binary, pass with their assertions unchanged.
- [ ] The only new dependency is `similar` in `minifactory-cli`, with its reason in `Cargo.toml` and a licence that is MIT or Apache-2.0.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

Context: DEC-0004 gives the readers rule that `diff` must apply. MIS-0008 built drives: `restore_drive`, `drive_history` and `checked_files` in `crates/minifactory-store/src/drive.rs` are the read path to follow, and `crates/minifactory-cli/src/drive.rs` shows how the CLI derives the role and reports a refusal. `search.rs` (MIS-0011) is a recent example of a read command with a pure module and its end-to-end tests. `tests/cli/drive.rs` shows how a test creates and saves a drive through the binary.

Choices made by the author:
- `diff` works on drives only, because the text of the other entities is written once; the direction's "diff" is read as "what changed in what agents write".
- Saves are numbered from 1 in `drive_history` order, with 0 as the empty content, so a human can type them; heads are not accepted as arguments, so no head from another ref can be passed.
- Reading a save takes the role and applies `may_restore`, the rule of restore: a diff shows the content, so it is a read.
- `similar` rather than a hand-written line diff: a unified diff with correct hunk merging is easy to get wrong, and `similar` is the common crate for it. If its licence is not MIT or Apache-2.0, or it pulls a copyleft crate, stop and say so in the report.
- The store returns bytes, not text: binary detection is presentation and lives in the CLI.
- Exit 0 when nothing changed or the drive was never saved: the read commands all exit 0 on an empty result.

Lane `full`: the mission adds a read path to the store that must enforce a role rule. A role-check bypass through another public store function is a finding only for functions this mission adds.

Notebook notes that apply: NB-0043 (verify misses a tree that cannot be written to disk) and NB-0044 (a save follows a drive folder that is a symbolic link) are open and not settled here. NB-0046 (catch-all bindings on `StoreError` hide new variants): the new variant gets its own arm, never a catch-all. Widened on 2026-11-25 after the coder stopped: `drive.rs`, `init.rs` and `read.rs` of the CLI are in `touches` for that arm only; if another match outside `touches` stops compiling, stop and say so in the report.
