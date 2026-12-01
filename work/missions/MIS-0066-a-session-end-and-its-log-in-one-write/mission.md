+++
id = "MIS-0066"
title = "The end of a session and its kept log are one write (DEC-0044)"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0044", "DEC-0039", "DEC-0038", "DEC-0034"]
context = ["CLAUDE.md", "work/decisions/DEC-0044-a-session-end-and-its-log-are-one-write.md", "work/decisions/DEC-0039-a-session-log-is-kept-in-the-store-and-shared.md", "work/notebook/NB-0205-a-log-is-kept-after-the-session-end.md", "work/missions/MIS-0060-*/report.md", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/logs.rs", "crates/minifactory-store/src/write.rs", "crates/minifactory-store/src/log.rs", "crates/minifactory-store/src/transport.rs"]
touches = [
  "crates/minifactory-store/src/**",
  "crates/minifactory-store/tests/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/logs/**",
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-cli/tests/cli/logs.rs",
]
drives = []
+++

## Objective

Build DEC-0044 (accepted). Today `run` records a session's end, then keeps its log on `refs/minifactory/logs/<SES-ID>` in a second write (MIS-0060), so a reader can see an ended session with no log, for good if `run` is killed between the two (NB-0205). After this mission both refs move in one reference transaction under one hold of the store lock. Another mission (MIS-0065) changes the read side and the view at the same time: do not touch `read.rs`, `shown.rs`, `view/`, `status.rs`.

## Milestones

1. **The store writes both.** A store function records a session's end and its log blob in one transaction: both refs, under one lock hold, with the same compare-and-swap guarantees the store's writes have today; if either cannot move, neither does. A log file that cannot be read gives the end alone. Store tests: both refs present after the call; a forced failure on one ref leaves both unchanged; the unreadable log case.

2. **`run` uses it.** `run` ends every session through it, in every way a session ends (exit, timeout, signal), and the end-of-session push still sends both refs atomically. A test that stops `run` right after the end shows the log present; tests for each way of ending.

## Checklist

- [ ] Sessions recorded before (end without log) read as today: a test.
- [ ] No test writes large output to the test runner's real stdout or stderr.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] `report.md` in this folder, citing NB-0205.

## Scope

- Out of scope: a size limit or removal of logs (DEC-0039 leaves both to later), the read side of `logs`.
- Review focus: atomicity under the lock and the forced-failure test.
