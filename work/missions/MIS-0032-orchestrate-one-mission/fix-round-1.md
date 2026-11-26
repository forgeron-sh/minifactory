# Fix round 1: MIS-0032

Reviewed commit `35f8734`, brief `fix-brief-1.md`. Both items done; format, clippy `-D warnings` and the whole workspace pass on `6ae12f6`.

Commits since the reviewed head (after merging `origin/claude/mis-0032-review`, 3bdd6a3): `b9c1b8d` tests, `6ae12f6` code.

## Item 1.1: an interrupt at any moment of the run

**Wrong.** `orchestrate` caught INT, TERM and HUP only inside `spawn_and_wait`. After a session the handlers are unregistered without the default action coming back, and a signal caught in the last poll was lost. A Ctrl-C between two sessions or before the merge was swallowed.

**Changed.** `orchestrate.rs` has a `signals::Watch`: flags for INT, TERM and HUP registered once, before the first read, for the whole run (signal-hook runs them beside `run`'s own). A signal the caller started with ignored stays ignored: the mask is read from `/proc/self/status` (`session.rs` keeps `Ignored::has` private and is out of scope). `Ports` gains `interrupted()`; `drive` checks it before every launch (before the 8-session bound) and before the merge, and `Live::launch` checks it before and after making the worktree. Each gives the stop "interrupted", next `minifactory orchestrate <MIS-ID>`, exit 1.

**Tests, failing at the reviewed commit.**
- Unit (`orchestrate/tests.rs`), 4 new: after a coder session that moved ready to review, after a reviewer session that moved review to done (no merge), before the first launch, before the merge of a done mission. Failed on the stubs (`interrupted()` false).
- End to end (`tests/cli/orchestrate.rs`), `a_signal_after_a_session_has_ended_launches_nothing_and_merges_nothing`: `orchestrate` in its own process group; the agent arms a helper that waits for its `run` parent to be gone and then signals the group at once. INT, TERM and HUP, each after the coder (state `review`, no reviewer) and after the reviewer (state `done`, no merge, base tip unchanged). At `b9c1b8d` it failed at the first case: the run went on to the merge, exit 0.

**Siblings checked.** The three signals; both the first and a later session; the interval before a launch, during the worktree, before the merge. Not covered by a test: a signal during `merge::run` (the merge's checks handle their own, item 1.2 covers its failure).

**Side effects.** The two existing interrupt tests (`an_interrupt_stops_the_session_and_the_run`, the signal-death one) pass unchanged: `run` still sees the INT in the session, and the exit-code net is kept. A signal ignored at start is not registered, so nohup behaviour is as `run`'s. Non-Linux unix reads no mask and registers all three, as `session.rs` does.

## Item 1.2: every stop has a next command

**Wrong.** `stop_of` left `next` empty when a merge failure had no fix.

**Changed.** `stop_of(failure, next)` keeps a non-empty fix and otherwise uses `minifactory merge <MIS-ID>`.

**Tests.** Two unit tests: no fix gives the merge command, a fix is kept. The first failed at `b9c1b8d`.

**Siblings.** The other stops (rule, bound, interrupt, question, refused launch) are built with a non-empty next in code and asserted in the existing tests.

## Decisions

- The interrupted check sits in `drive`, not only in `Live`, so the unit tests cover it with no process. Cost if wrong: none seen.
- The `/proc` mask is parsed again in `orchestrate.rs` rather than exposing `Ignored::has`, to stay inside scope. Cost: a second parser of the same line.

## Commands

See `notes/fixes/round-1/commands.md`: 25 unit and 16 end-to-end `orchestrate` tests pass; the end-to-end ones passed five runs in a row (16 each); fmt and clippy clean; workspace 142, 324 (1 ignored, not mine), 237, 185 and 3 passed.

## Not done

The brief's non-goals: restoring the default action in `session.rs`, a pid-only INT during a session, the reason when `run` is killed before it records a session, a refused worktree add ending as an error.

## Notebook candidates

- `orchestrate.rs` (6ae12f6): the `SigIgn` parser duplicates `session.rs`; exposing `Ignored::has` would remove it.
- `tests/cli/orchestrate.rs` (b9c1b8d): dash's builtin `kill` rejects `--`, so the helper uses `/bin/kill`.
