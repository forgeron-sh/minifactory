+++
id = "MIS-0039"
title = "finishing: the merge commit is never signed, the ref guard names refs/heads, run reads a signal raised before its handlers, and three tests say what their brief said"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0024", "DEC-0026"]
context = ["CLAUDE.md", "work/decisions/DEC-0026-an-interrupt-starts-nothing-new.md", "work/notebook/NB-0132-the-product-merge-commit-reads-commit-signing.md", "work/notebook/NB-0133-the-ref-guard-allows-any-update-ref-in-merge-rs.md", "work/notebook/NB-0134-the-run-end-test-has-no-drive.md", "work/notebook/NB-0135-a-signal-between-pending-and-the-handlers-is-missed.md", "work/notebook/NB-0136-two-signal-tests-are-wider-than-their-brief.md", "work/missions/MIS-0036-an-interrupt-starts-nothing-new/fix-brief-1.md", "crates/minifactory-store/src/merge.rs", "crates/minifactory-store/tests/store/append.rs", "crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/src/run.rs"]
touches = ["crates/minifactory-store/src/merge.rs", "crates/minifactory-store/tests/store/merge.rs", "crates/minifactory-store/tests/store/append.rs", "crates/minifactory-store/tests/store/common.rs", "crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/run/tests.rs", "crates/minifactory-cli/tests/cli/run.rs", "crates/minifactory-cli/tests/cli/run_sessions.rs", "crates/minifactory-cli/tests/cli/orchestrate_queue.rs", "crates/minifactory-cli/tests/cli/checks.rs", "crates/minifactory-cli/tests/cli/common.rs"]
drives = []
+++

## Objective

The reviews of MIS-0036 and MIS-0037 left five small notes on the store's merge and on `run`'s signals. Each is cheap, and none needs a decision beyond DEC-0026:
- NB-0132: the merge commit the store makes reads the user's global `commit.gpgsign`. A machine that signs with a failing program cannot merge, and the failure reads as a conflict.
- NB-0133: the ref guard lets any `update-ref` text through in any file named `merge.rs`, for any ref.
- NB-0135: a signal that lands between `run` reading its watch and `spawn_and_wait_with` setting its handlers is lost.
- NB-0134 and NB-0136: three tests are wider than the brief they answer.

After this mission:
- the merge commit runs with `commit.gpgsign=false` and is never signed;
- the guard allows `update-ref` only on `refs/heads/`, in the store's `src/merge.rs`;
- a signal raised at any moment before the spawn gives an `interrupted` session;
- the three tests check what their brief said.

## Scope

**Out of scope.**
- The lane of a mission in the model (NB-0119). No decision puts the lane, the difficulty or the model in the store. A later decision.
- `checks`' interrupted code (NB-0101).
- `minifactory view`: MIS-0040, in parallel.

**Accepted risks.** None beyond those of DEC-0026.

**Review focus.**
- A merge commit still signed, or a signing failure still read as a conflict (milestone 1).
- A guard that lets a write to `refs/minifactory/` or a comment through (milestone 1).
- A signal before the spawn that still launches an agent whose session does not end `interrupted` (milestone 2).
- A `run` whose behaviour changes seen from outside (milestone 2).

## Milestones

1. **The store's merge commit is never signed, and the guard names `refs/heads/`, tests first.**

   In the store's `src/merge.rs` (exists), the `git merge --no-ff` that makes the merge commit runs with `-c commit.gpgsign=false`, through the config pairs the helper already takes. Every other git command of the store already runs with an isolated configuration, and a signature is a person's act, not the store's. So the store makes no signed commit.

   A store test in `tests/store/merge.rs` (exists), written first, sets `GIT_CONFIG_GLOBAL` to a file with `commit.gpgsign=true` and `gpg.program=false`. It then runs the existing happy-path merge, which succeeds and makes an unsigned commit (no `gpgsig` header).

   In `tests/store/append.rs` (exists), `nothing_writes_a_ref_but_the_one_transaction` allows `update-ref` only when both hold:
   - the file is `crates/minifactory-store/src/merge.rs`, by its path from the crate, not by its name;
   - the line names `refs/heads` or the full ref built from it.

   A comment holding `update-ref` in that file fails the guard. The coder shows the guard failing on a planted line in a scratch copy, then reverts it, and names the output in the report.

2. **`run` reads a signal raised before its handlers, and three tests say what their brief said, tests first.**

   In `session.rs` and `run.rs` (exist): after `spawn_and_wait_with` has set its own handlers, and before the fork, it reads the caller's watch once more and adds what it finds to the relay. The coder chooses the shape: a reference to the watch, or a closure. `checks` and `orchestrate` keep their behaviour.

   A test, written first, makes the window deterministic, with a hook already in the code or one the coder adds under `cfg(test)`. A signal raised in it gives a session that ends `interrupted` and an agent that receives it.

   Tests:
   - NB-0134: `a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code` in `tests/cli/run.rs` (exists) gets a drive and a slow authority hook, as MIS-0036's fix brief 1 asked. It checks the end save as well as the `Ended` record. A sibling test in `run_sessions.rs` is allowed instead.
   - NB-0136, queue: in `orchestrate_queue.rs` (exists), the test where MIS-0001 is held pairs MIS-0001's line with MIS-0002's. "held, then interrupted" goes with "not reached", and plain "held" with the line that follows it in the code. The never-seen pair is no longer accepted.
   - NB-0136, checks: in `tests/cli/checks.rs` (exists), the test asserts that the second check does not start, as the brief said, and not only the third.

## Checklist

- [ ] A merge under a global configuration that signs with a failing program succeeds and makes an unsigned commit, shown by a store test that fails before the change.
- [ ] The guard allows `update-ref` only on `refs/heads/` in `crates/minifactory-store/src/merge.rs`, and a planted comment fails it, shown by the guard passing and by the scratch output in the report.
- [ ] A signal raised after `run` read its watch and before the handlers were set gives an `interrupted` session whose agent receives it, shown by a test that fails before the change.
- [ ] The `run` end test has a drive and a slow authority, and checks the end save, shown by the test.
- [ ] The queue test pairs the two missions' lines, and the checks test asserts that the second check does not start, shown by the tests passing five times in a row.
- [ ] Preserved behaviour: the existing tests of the store's `merge`, `run`, `checks` and `orchestrate` pass with their assertions unchanged, apart from the three tests above, each named in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the store `merge::` tests and the `run`, `checks` and `orchestrate_queue` end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0026 is the signal rule.
- The five notes are the defects. Fix brief 1 of MIS-0036 is the wording the tests must meet.
- `merge.rs`, `append.rs`, `session.rs` and `run.rs` are the code.

**Choices made by the author.**
- An unsigned merge commit, rather than following the user's signing. The store's git commands run isolated from the user's configuration (DEC-0026), and a signing that fails cannot be told from a conflict today.
- Re-reading the watch in `spawn_and_wait_with` rather than in `run`, so `orchestrate`, which also holds a watch, gets the same fix when it passes one.

**Stop conditions.**
- If a change is needed outside `touches`, stop and say so.
- If the window of NB-0135 cannot be made deterministic without `unsafe`, stop and say so with the closest test you found.

**Notebook.** NB-0132 to NB-0136 are settled here; the reviewer proposes them fixed.

**Parallel work.** MIS-0040 changes the view and the commands' functions (`read.rs`, `question.rs`, `mission.rs`, `decision.rs`). The two missions touch no file in common.
