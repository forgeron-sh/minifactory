+++
id = "MIS-0028"
title = "run: a failed launch is its own ending, and the answers wait for a session that runs"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0016", "DEC-0017"]
context = ["CLAUDE.md", "work/notebook/NB-0085-a-spawn-failure-is-recorded-as-exited-1.md", "work/notebook/NB-0096-answers-are-lost-after-a-failed-relaunch.md", "work/missions/MIS-0025-run-waits-on-questions/review.md", "crates/minifactory-model/src/session.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/tests/cli/run_questions.rs"]
touches = ["crates/minifactory-model/src/session.rs", "crates/minifactory-model/src/session/tests.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/run/tests.rs", "crates/minifactory-cli/src/shown.rs", "crates/minifactory-cli/tests/cli/run_questions.rs", "crates/minifactory-cli/tests/cli/run_sessions.rs", "crates/minifactory-cli/tests/cli/run_push.rs"]
drives = []
+++

## Objective

When `run` cannot launch or wait for the agent after the session was created, it records the session as `exited 1` (`LAUNCH_FAILED` in `run.rs`). This happens with a program missing from `agent.toml`'s `command`, a deadline the clock cannot hold at the spawn, or a wait that fails. A reader cannot tell this from an agent that exited 1 (NB-0085).

A worse consequence follows (NB-0096, reproduced in MIS-0025's review). `run` gives `MINIFACTORY_ANSWERS` only when the role's latest session on the mission ended `waiting`. A failed relaunch after the human answered becomes the latest session, so the next agent that runs is never told the answers.

After this mission:
- the model has an ending `failed`, which means `run` could not launch or wait for the agent, and `run` records it on those paths;
- `MINIFACTORY_ANSWERS` reaches the first session whose agent actually runs after a `waiting` session.

## Scope

**Out of scope.**
- Telling a failed spawn from a failed wait: `spawn_and_wait` (`session.rs`) returns one error for both, and both mean the agent's run is unknown to `run`. One ending covers both.
- Rewriting existing `matches!` on `Ending` or `SessionEnd`: CLAUDE.md now allows them where the default answer is safe (NB-0097, fixed); this mission uses exhaustive matches where it adds code.
- Answers given to more than one session: once a session whose agent ran to an exit of its own has started after the `waiting` one, the answers are not given again.

**Accepted risks.**
- A session that timed out or was interrupted after receiving the answers passes them on to the next session again. Accepted: the agent may not have read them, and reading an answer twice is harmless.

**Review focus.**
- A path in `run` that still records `exited 1` for a launch that did not happen: milestone 2. The paths are the deadline at the spawn, `spawn_and_wait` failing, and any other the code shows.
- The answers lost after each kind of non-running session, or given to a session after one that exited on its own: milestone 2.

## Milestones

1. **The ending and the rule, tests first.** In `crates/minifactory-model/src/session.rs` (exists), `Ending` gains `Failed`, serialized `failed`. The exhaustive match in `shown.rs` (exists) shows it as `failed to launch or wait`, and the summary `status` match at the end of `run` in `run.rs` gains its arm (see Notes).

   In `run.rs` (exists), `answers` (exists) changes its rule. It walks the role's sessions on the mission from the most recent backward:
   - it skips each session that ended `failed`, `timed out` or `interrupted`, or was recorded `lost`;
   - it stops at the first session that ended `waiting`, and gives that session's questions;
   - it stops at the first session that ended `exited`, or is still running, and gives nothing.

   The new code matches exhaustively on `SessionEnd` and `Ending`, with no `_` and no `matches!`.

   Unit tests in `run/tests.rs`, written first, cover each case:
   - waiting then failed;
   - waiting then timed out then interrupted;
   - waiting then lost;
   - waiting then exited;
   - waiting then a running session;
   - waiting alone;
   - no session.

   A model test in `session/tests.rs` shows that `Failed` is an end.

2. **run records `failed`, end to end, tests first.** Every path of `run` that records an end without the agent having run to an exit records `Failed` instead of `Exited { code: 1 }`. Today these are the two `LAUNCH_FAILED` sites. `run`'s own exit code and failure line are unchanged. The `LAUNCH_FAILED` constant is removed if nothing uses it any more.

   End-to-end tests, written first:
   - In `tests/cli/run_sessions.rs` (exists): a command that does not exist leaves its session ended `failed` in `show` and in JSON. The existing test `a_launch_that_fails_still_ends_the_session` asserts only that the session ended, and keeps its assertions.
   - In `tests/cli/run_questions.rs` (exists): an agent asks and exits; the human answers; a relaunch with a missing program fails; the config is fixed; the next run gives `MINIFACTORY_ANSWERS` with the question. This is NB-0096's reproduction.
   - In `tests/cli/run_questions.rs`: the same sequence, followed by one more run after a session that exited on its own, gives no `MINIFACTORY_ANSWERS`.

## Checklist

- [ ] `Ending::Failed` exists, is serialized `failed`, is an end in the model, and is shown as `failed to launch or wait`, shown by unit tests that fail before the code.
- [ ] `answers` skips `failed`, `timed out`, `interrupted` and `lost` sessions, stops at `waiting` with its questions, and stops at `exited` or a running session with none. Each case listed in milestone 1 is shown by a unit test that fails before the change where the old rule differs.
- [ ] A launch with a missing program records the session `failed`, not `exited 1`, and `run`'s exit code and message are unchanged, shown by an end-to-end test that fails before the change.
- [ ] After a `waiting` session whose question is answered, a failed relaunch, then a working one, the working one gets `MINIFACTORY_ANSWERS`, shown by an end-to-end test that fails before the change.
- [ ] The answers are not given again after a session that exited on its own, shown by an end-to-end test.
- [ ] The new code in `answers` matches exhaustively on `SessionEnd` and `Ending`, shown by reading `run.rs` at the reviewed head.
- [ ] Preserved behaviour: every other existing test of `run`, `run_sessions` and `run_questions` passes with its assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `run` end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- NB-0085 and NB-0096 are the defects. MIS-0025's review reproduces NB-0096.
- `session.rs` (model) holds `Ending`.
- `run.rs` holds `answers` and the `LAUNCH_FAILED` sites.
- `run_questions.rs` has the ask, answer and relaunch setup to follow.

**Choices made by the author.**
- One ending for a failed spawn and a failed wait, for the reason in Scope.
- The answers walk past every session whose agent did not run to its own end: the human answered for an agent that has not yet read the answer.
- Exhaustive matches in `answers`: each new ending must be placed on the skip or the stop side, so a catch-all there would decide for a future variant.

The exhaustive matches on `Ending` at MIS-0027's fix round 1 (`c110104`) are two: the one in `shown.rs`, and the summary `status` in `run.rs`'s end of `run`, on the path where the agent ran. `Failed` never reaches that path. Its arm there gives the exit code, as the other endings of a process do, so the match stays exhaustive in milestone 1. Re-check with `git grep` at the base commit; a match not listed here and outside `touches` is a stop condition.

**Notebook.** NB-0085 and NB-0096 are settled here; the reviewer proposes them `fixed`.

**Stop condition.** If a change is needed outside `touches`, stop and say so in the report. No new dependency.

Widened on 2026-11-26 at the coder's question. `tests/cli/run_push.rs` (added by MIS-0027) joins `touches` for one change: in `a_launch_failure_prints_the_push_warning_with_it`, the assertion `Ending::Exited { code: 1 }` becomes `Ending::Failed`. That assertion states the behaviour this mission replaces, so it is the one existing assertion that changes. The `run_push` end-to-end tests then pass five times in a row.
