# Fix round 3: MIS-0032

Reviewed commit `c1d10f1` (brief on `6a8eda1`), brief `fix-brief-3.md`, fresh fixer. Item 3.1 done: the test first, then the fix. Format, clippy `-D warnings`, three workspace runs and five `orchestrate` runs pass on the last code commit.

## Commits since the reviewed head

- `6a8eda1` review 3 and fix brief 3 (the base of this branch).
- `91cf065` test: the e2e test fails when a `run` is forked after the signal.
- `532d52b` code: one more watch check right before the spawn.
- The commit that adds this file and `notes/fixes/round-3/`.

## Item 3.1: launch no session once the watch has seen a signal

**Wrong.** `Live::start_session` checked the watch once after `worktree::run`, then opened the store, read the worktree and the session ids, found its own binary and read `/proc/self/status` before `spawn_and_wait`. A signal in that stretch set the flag, but `run` was forked anyway; the signal had gone to the group before the child existed, so the reviewer's agent did its whole step. The e2e test accepted it: it allowed any prefix of coder, reviewer and no longer checked the mission's state.

**Test (`91cf065`).** In `a_signal_after_a_session_has_ended_launches_nothing_and_merges_nothing`, as the brief suggests:
- the helper sends the signal from a session of its own (`setsid`), so it survives it, and records `killed <tick>`: field 22 of `/proc/self/stat` of a `cut` forked after `kill` returned;
- each agent records `run <tick>`, the start tick of its parent `run`;
- `Fx::ticks` waits up to 10 s for the `killed` line (the helper outlives `orchestrate`), and the test asserts that no `run` tick is greater than the `killed` tick. Equal ticks pass;
- when only the coder was launched, `fx.mission().state == Review` is asserted again.

Every earlier assertion is kept: the stop, no "merged", base unchanged, and the prefix check of roles.

**How it fails at `c1d10f1`.** The suite passes there in a single run (the window is a few ms). Under the stress (6 parallel copies, 90 calls of the test, `notes/fixes/round-3/`), 7 calls of 90 fail, all on the new assertion, all with the reviewer's `run` one tick (10 ms) after the kill, for INT, TERM and HUP, for example `INT after the coder: a run started at tick 16032, after the kill at 16031 ([16006, 16032], ["coder", "reviewer"])`.

**Fix (`532d52b`).** `start_session` checks `self.watch.raised()` once more after `drop(store)`, right before `spawn_and_wait`, and returns the stop "interrupted" (next `minifactory orchestrate MIS-0001`), as the brief suggested. Five lines in `orchestrate.rs`.

**After.** Stress at `532d52b`: first run 89 of 90 OK. The one failure is the fixture's `git commit` refused by this sandbox's commit-signing server (502) before `orchestrate` started, not the code. Second run: 90 of 90 OK.

**Siblings checked.** INT, TERM and HUP, each in the e2e test and the stress. The three paths to the spawn: watch raised before `worktree::run`, after it, and now after the store reads (the gap of the finding). The signal during the coder (`an_interrupt_stops_the_session_and_the_run`, `an_agent_ended_by_an_interrupt_stops_the_run_even_if_run_missed_it`) is unchanged and passes.

**Side effects checked.** The new check only returns a stop that `start_session` already returned earlier with the same value; a run with no signal never sees it raised, so every launching e2e test (merge, fix rounds, question, unmoved state, timeout, worktree directory) passes five times. The store is already closed at that point, so nothing is left open. `Live::launch`'s mapping of errors is untouched.

## What I decided

- Kept the prefix check of roles: a reviewer forked before the signal and interrupted by it stays acceptable (brief, Non-goals). The tick assertion is what now rejects a reviewer forked after it.
- `Fx::ticks` panics on an unknown line or after 10 s without the `killed` line, rather than passing silently: a helper that never killed would otherwise make the assertion vacuous.

## Commands

`notes/fixes/round-3/commands.md` holds the outputs. On `532d52b`: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace` three times, 142, 324 (1 ignored, not mine), 237, 185, 1 and 2 passed, 0 failed each time; `cargo test -p minifactory-cli --test cli orchestrate` five times, 16 passed each. Stress: `notes/fixes/round-3/stress.patch` (appended, never committed to the crate) and `drive.py`, which resets INT, TERM and HUP to default before exec.

## Not done

Non-goals of the brief: the microsecond window between this last check and the fork (review 3, note 1), and a signal during `merge::run` (review 2, note 1).

## Notebook candidates

- The test fixture's `git commit` uses the machine's global git config, so a commit-signing setup that fails (here a 502 from the signing server) fails a test before the code under test runs. Setting `commit.gpgsign=false` in `common::git` would make the suite independent of it. Seen once in 180 calls.
- `Fx::log` parses four words per line and `Fx::ticks` a second file; two log formats for one fake agent. A single tagged format would be simpler if the agent grows again.
