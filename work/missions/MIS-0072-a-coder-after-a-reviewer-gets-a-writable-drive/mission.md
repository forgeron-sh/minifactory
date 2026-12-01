+++
id = "MIS-0072"
title = "A writer launched after a reader in the same worktree gets the mission drive writable again, and a stop is printed once"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0004", "DEC-0020", "DEC-0022", "DEC-0041"]
context = ["CLAUDE.md", "work/notebook/NB-0225-appending-to-milestone-notes-was-denied.md", "work/decisions/DEC-0004-*.md", "crates/minifactory-cli/src/drive.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-store/src/drive.rs", "crates/minifactory-cli/src/live.rs"]
touches = [
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/live.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-store/src/drive.rs",
  "crates/minifactory-store/tests/store/drives.rs",
  "crates/minifactory-cli/tests/cli/**",
]
drives = []
+++

## Objective

Twice in the human's tests (2026-12-01), the coder of a merge round found the mission drive's folder read-only and could not write its notes (NB-0225). Both times the session before it in the same worktree was the reviewer, a reader of the drive (DEC-0004). The supervisor's hypothesis, not proven: the drive is restored read-only for the reviewer, and the next writer's restore does not make it writable again. If so, the fixer of every ordinary fix round has the same problem. Establish the cause first from the code and a test, and state it in the report; fix it so that every session gets the drive with the access of its own role (DEC-0004), whatever the session before it.

In the same test, `run` printed a stop twice: the live screen's `stopped <reason>` and `→` line, then the final `✗ run MIS-0006 stopped` with the same reason and `→` line. The human form says a stop once.

## Milestones

1. **The cause.** A test that reproduces it on the current code: reviewer then coder (merge round), and reviewer then fixer (fix round 1), in one worktree; the second session's drive folder must be writable and a file it writes there must be kept by `drive save`. Then the fix, and the reverse case: a reader after a writer still gets it read-only.

2. **A stop printed once.** In the human form, when `run` stops, the reason and the `→` line appear once. The plain and JSON forms are unchanged. Tests in the three forms, with a long reason.

## Checklist

- [ ] No test writes large output to the test runner's real stdout or stderr.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] `report.md` in this folder, citing NB-0225, with the cause established.

## Scope

- Out of scope: drive layout, the instructions, the view.
- Review focus: the established cause, and that read-only for readers still holds.
