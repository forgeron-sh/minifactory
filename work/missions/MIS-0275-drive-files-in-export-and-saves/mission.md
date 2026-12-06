+++
id = "MIS-0275"
title = "Drives: the files of a drive are in the project export and import, and `drive save` and `restore` work on them"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0117",
  "DEC-0109",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0117-drives-sync-by-themselves-and-a-session-cannot-finish-with-a-conflict.md",
  "work/missions/MIS-0269-drive-file-merge-on-the-server/report.md",
  "crates/minifactory-cli/src/drive.rs",
]
touches = [
  "crates/minifactory-server/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-model/src/drive.rs",
  "crates/minifactory-model/src/drive/**",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/drive/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-cli/src/client/mod.rs",
  "crates/minifactory-cli/src/project/transfer.rs",
]
drives = []
+++

## Objective

The files of a drive on the server are not in the export and import of a project (JSONL and files, DEC-0109), and `drive save` and `restore` still work on the old saves only (report of MIS-0269). After this mission the export carries each drive's files with their versions, the import restores them, and `drive save` records the drive's current file set as a named snapshot while `drive restore` applies a snapshot as ordinary changes, so the watcher and the other holders follow and a conflict is kept as usual.

## Scope

**Out of scope.**
- The watcher: MIS-0270.
- Pruning the batch log.

**Accepted risks.**
- A restore over files changed since is a set of ordinary changes, so a conflict copy may appear; that is the intended answer.

**Review focus.**
- A file of a drive missing from an import: milestone 1.
- A restore that overwrites a newer version without a conflict copy: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **Export and import, tests first.**
2. **Save and restore on files.** A snapshot is the list of paths and versions; restore sends the differences as changes.

## Checklist

- [ ] A project with a drive of ten files exports and imports into a fresh server with the same files and versions, shown by a server test.
- [ ] `drive save` then edits then `drive restore` returns the files to the snapshot as changes the other holders receive, shown by a test.
- [ ] A restore over a file edited by someone else keeps both versions, shown by a test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing: MIS-0269 is merged.
- Name the branch `claude/mis-0275-...` so CI runs `check mission`.
