+++
id = "MIS-0036"
title = "signals: an interrupt starts nothing new, a write under way finishes, and no signal is lost (DEC-0026)"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0016", "DEC-0021", "DEC-0025", "DEC-0026"]
context = ["CLAUDE.md", "work/decisions/DEC-0026-an-interrupt-starts-nothing-new.md", "work/notebook/NB-0100-a-signal-caught-in-the-last-poll-is-lost.md", "work/notebook/NB-0116-session-wait-leaves-signals-ignored.md", "work/notebook/NB-0120-an-interrupt-during-merge-may-finish-it.md", "work/notebook/NB-0122-a-signal-before-the-fork-misses-the-new-run.md", "work/notebook/NB-0128-a-signal-during-a-hold-still-holds.md", "work/missions/MIS-0032-orchestrate-one-mission/review-4.md", "crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/src/orchestrate.rs"]
touches = ["crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/src/orchestrate/tests.rs", "crates/minifactory-cli/src/merge.rs", "crates/minifactory-cli/src/merge/tests.rs", "crates/minifactory-cli/src/checks.rs", "crates/minifactory-cli/src/checks/tests.rs", "crates/minifactory-cli/tests/cli/orchestrate.rs", "crates/minifactory-cli/tests/cli/orchestrate_queue.rs", "crates/minifactory-cli/tests/cli/merge.rs", "crates/minifactory-cli/tests/cli/checks.rs", "crates/minifactory-cli/tests/cli/run.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/run/tests.rs"]
drives = []
+++

## Objective

DEC-0026 sets one rule for interrupts: after an INT, TERM or HUP, no new step starts, a write already under way finishes, and no signal is lost. The code is short of that in six places, each found by a review and kept in the notebook.

In `session.rs`, shared by `run`, `checks` and `orchestrate`:
- `spawn_and_wait` leaves INT, TERM and HUP ignored once it returns (NB-0116);
- a signal caught during the last poll is never read (NB-0100);
- a signal raised before the fork never reaches the new child (NB-0122).

In `orchestrate`:
- a signal sent to its pid alone is not passed to the running session (NB-0119, the signal part);
- a hold already decided is written after an interrupt (NB-0128).

In `merge`, an interrupt between its steps can let the base move after it (NB-0120).

After this mission each of these follows DEC-0026, shown by tests and by the interrupt stress method of MIS-0032's reviews.

## Scope

**Out of scope.**
- NB-0119's lane: the model has no lane on a mission. A later mission.
- How `refs/heads/` is written (DEC-0026, NB-0111): MIS-0037, in parallel, on the store.
- Any change to what a session records, or to `run`'s exit codes.

**Accepted risks.**
- The in-process write of one record or one ref cannot be split. A signal during it is seen after it, as DEC-0026 says.

**Review focus.**
- After `spawn_and_wait` returns, a Ctrl-C reaching a long-lived caller that ignores it (milestone 1).
- A signal lost: after the last poll, before the fork, or sent to the orchestrator's pid alone (milestones 1 and 2).
- A new step after an interrupt: a hold, a check, the base move or a session (milestone 2).
- A changed behaviour of `run` seen from outside (milestone 1).

## Milestones

1. **`session.rs` loses no signal and leaves none ignored, tests first.** In `session.rs` (exists):
   - `spawn_and_wait` restores, when it returns, the disposition INT, TERM and HUP had before it was called, on every path: normal, error and timeout.
   - After the session has ended, it reads the caught flags once more, so a signal caught after the last poll gives `Interrupted`.
   - A caller can pass signals already raised. They are sent to the child, or to its group when it has one, right after the spawn, and the ending is `Interrupted`. The coder chooses the shape of this argument and names it in the report.

   `run` and `checks` pass none. Their behaviour is unchanged, and their existing tests keep their assertions.

   Tests, written first:
   - a unit or integration test in which a process calls `spawn_and_wait` twice and then receives INT, and is ended by it;
   - a test that a flag raised during the last poll is read, with a delay injected into the poll loop where the existing code allows it; otherwise the coder shows it through `checks` with a check that ends right after the signal;
   - a test that a pre-raised signal reaches the child, which records it in a file.

2. **`orchestrate` and `merge` follow DEC-0026, end to end, tests first.**

   In `orchestrate.rs` (exists):
   - Its watch (exists) is checked right before the hold, and no hold is written once it is raised.
   - A signal the watch has seen before the spawn is passed to the new `run` with the argument of milestone 1.
   - A signal sent to the orchestrator's pid alone during a session is passed to that session's process.

   In `merge.rs` of the CLI (exists), the interrupt is checked between its steps: before the checks, between two checks, and before the move of the base.
   - Seen before the move, it ends with "interrupted", the base unchanged, the temporary worktree kept, and next `minifactory merge <MIS-ID>`.
   - Once the move has started, it finishes. The run then reports "merged, then interrupted" with exit 1.
   - A hold written before the signal is seen is reported as "held, then interrupted" in the queue's summary.

   End-to-end tests, written first:
   - an INT to `orchestrate`'s pid alone during the coder, which reaches the agent (its trap records it) and launches nothing after;
   - an INT during a check of the merge, which leaves the base unchanged and states "interrupted";
   - an INT between the merge's checks and the move (a check that sleeps, then the signal), which leaves the base unchanged;
   - an INT in the queue as an unmoving coder ends, which holds nothing.

   The reviewer re-runs the stress method of MIS-0032 (a driver that resets signal dispositions, six parallel copies) on the queue and on the merge.

## Checklist

- [ ] After `spawn_and_wait` returns, by normal end, error or timeout, INT, TERM and HUP have the disposition they had before the call, shown by a test in which a second Ctrl-C ends the caller, failing before the change.
- [ ] A signal caught after the last poll gives `Interrupted`, shown by a test that fails before the change.
- [ ] A signal raised before the spawn and passed in reaches the child at once, shown by a test whose child records it, failing before the change.
- [ ] `run` and `checks` behave as before: their existing tests pass with their assertions unchanged.
- [ ] An INT sent to `orchestrate`'s pid alone during a session reaches the session and starts nothing after, shown by an end-to-end test that fails before the change.
- [ ] No hold is written once the watch is raised, and the queue's interrupt tests show nothing held, shown by an end-to-end test.
- [ ] An INT during or after the merge's checks and before the move leaves the base unchanged, with "interrupted" and next `minifactory merge <MIS-ID>`, shown by end-to-end tests that fail before the change.
- [ ] A move of the base under way when the signal comes finishes and is reported "merged, then interrupted", exit 1, shown by a unit test of the merge's step order.
- [ ] The existing tests of `run`, `checks`, `merge` and `orchestrate` pass with their assertions unchanged, apart from the lines the changed behaviour above requires, each named in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `orchestrate`, `merge` and `checks` end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0026 is the rule. The five notes are the defects.
- MIS-0032's review 4 holds the stress driver (`notes/reviews/round-4/` of that mission). Use it before you push.
- `session.rs` and `orchestrate.rs` are the code.

**Choices made by the author.**
- The fixes for the three notes on `session.rs` live in `session.rs`, so `run`, `checks` and `orchestrate` share them.
- Restoring the previous disposition, rather than the default one, so a caller started with a signal ignored (as `nohup`) keeps it ignored.

**Stop conditions.**
- If restoring the disposition needs `unsafe` (forbidden in this workspace), stop and say so in the report, with the closest safe option you found.
- If a change is needed outside `touches`, stop and say so.

**Notebook.** NB-0100, NB-0116, NB-0120, NB-0122 and NB-0128 are settled here, along with the signal part of NB-0119. The reviewer proposes them fixed; NB-0119 stays open for the lane.

**Parallel work.** MIS-0037 changes the store and the test fixtures' git configuration. If both touch a fixture line, the merge keeps both.

Widened on 2026-11-26 after review 1 (`not valid, needs a human`). On the human's delegation, the supervisor ruled for option (a) under DEC-0026, since a write under way finishes. `run.rs` and its tests join `touches` so that `run` holds a watch from before its spawn to its exit. See `fix-brief-1.md`.
