+++
id = "MIS-0270"
title = "Drives: every readable drive is loaded by `start` and a watcher keeps its files in sync, telling the agent of conflicts"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = [
  "DEC-0117",
  "DEC-0115",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0117-drives-sync-by-themselves-and-a-session-cannot-finish-with-a-conflict.md",
  "work/decisions/DEC-0115-a-session-starts-in-a-workspace-of-files-made-for-its-mission.md",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/client/sync.rs",
]
touches = [
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/drive/**",
  "crates/minifactory-cli/src/watch.rs",
  "crates/minifactory-cli/src/watch/**",
  "crates/minifactory-cli/src/start.rs",
  "crates/minifactory-cli/src/start/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/client/**",
  "crates/minifactory-protocol/src/**",
  "crates/minifactory-server/src/sync.rs",
  "crates/minifactory-server/src/sync/**",
  "crates/minifactory-server/src/writer/files.rs",
  "crates/minifactory-server/src/project/pages.rs",
  "crates/minifactory-cli/Cargo.toml",
  "Cargo.toml",
  "Cargo.lock",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

`start` puts each drive the role may read under `.minifactory/drives/<scope>-<name>/`. A watcher (`minifactory drive watch`, and what the runner starts) records the version of each file when last in sync, sends a changed file after a few seconds without a new change as one batch, applies the server's changes to files that are clean on disk, and writes `.minifactory/conflicts.md` and one log line when the server reports a conflict or refuses a file. Offline, changes wait and go on return. A write never blocks the agent. A file watcher library may be added with its reason and a licence that is not GPL, AGPL or LGPL.

## Scope

**Out of scope.**
- The server merge: MIS-0269.
- `finish`: MIS-0271.

**Accepted risks.**
- A file changed on both sides while the watcher was down is resolved by the server's merge, so the agent may find a conflict copy it did not expect; the conflicts file says so.

**Review focus.**
- A server change overwriting a local file not yet sent: milestone 1.
- The watcher sending a half-written file: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Load and watch, tests first.** The load at `start`, the quiet-time batching, applying server changes to clean files, the conflicts file.
2. **Large files, tests first.** A file over a page is sent in chunks the server stages and joins to its batch, and read back in chunks when a delta names it (MIS-0274 left the upload side to this mission).

## Checklist

- [x] A file written under `.minifactory/drives/` reaches the server once after the quiet time, not before, and a second write within the time restarts it, shown by a CLI test with a fake clock.
- [x] A server change to a clean file arrives on disk; to a file with unsent local changes it does not overwrite and the merge happens on the server, shown by tests.
- [x] A conflict reported by the server appears in `.minifactory/conflicts.md` and in one log line, shown by a test.
- [x] With the server away the agent's write succeeds and goes on return, in order, shown by a test with a proxy that is cut.
- [x] A file the server refuses is listed with its reason and the rest of the batch goes, shown by a test.
- [x] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [x] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0267, MIS-0269 and MIS-0274.
- Name the branch `claude/mis-0270-...` so CI runs `check mission`.
