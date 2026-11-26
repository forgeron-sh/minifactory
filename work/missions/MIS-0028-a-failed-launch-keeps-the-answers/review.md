# MIS-0028 review 1

Reviewed head: `6deea1b` on `claude/mis-0028-failed-launch`. Lane: full. Branch not moving.

**Verdict: valid.** No blocking finding, no chore.

The mission's changes are the commits `44b585d`, `62cd884`, `e80da1b` and `6deea1b`, over the base `049d8a0`. The other commits on the branch are MIS-0030 and DEC-0024 merges and are not part of the review.

## Commands (at 6deea1b, own build directory)

- `cargo fmt --check`: ok.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 237 pass; bin 114 pass; cli 278 pass, 1 ignored; others pass (155, 1, 2). 0 failed.
- `cargo test -p minifactory-cli --test cli -- run_` five times in a row: 57 pass, 1 ignored each time, 57 s each. This covers `run_push`, `run_sessions` and `run_questions`.

## Checklist

| Line | Covered by | Result |
| --- | --- | --- |
| `Ending::Failed` exists, serialized `failed`, an end, shown `failed to launch or wait` | `session::tests::failed_is_an_end_serialized_failed`; shown text by `run_sessions::a_launch_that_fails_ends_the_session_failed` (`show`) | ok. See process note 1 on the model test. |
| `answers` skips failed, timed out, interrupted, lost; stops at waiting; stops at exited or running | `run::tests::the_answers_skip_sessions_whose_agent_did_not_run_to_its_own_end` (all seven listed cases plus two more) | ok. Fails on the old rule: `left: None, right: Some("QST-0001 QST-0002")`. |
| Missing program records `failed`, exit code and message unchanged | `run_sessions::a_launch_that_fails_ends_the_session_failed`; `a_launch_that_fails_still_ends_the_session` unchanged | ok. Fails on the old sites. |
| Failed relaunch, then a working one, gets the answers | `run_questions::a_failed_relaunch_keeps_the_answers_for_the_next_agent` | ok. Fails on the old sites. |
| No answers after a session that exited on its own | last step of the same test (fourth run sees none); unit case waiting, failed, exited | ok. Not a separate test, as the mission asked for "a test"; the sequence is the one it describes. |
| Exhaustive match on `SessionEnd` and `Ending` in `answers` | `run.rs` lines 470-490 at the head: no `_`, no `matches!` | ok. The loop's `None`, `Lost`, `Ended` and the five endings are all named. |
| Preserved behaviour | the whole suite passes. The only changed existing assertion is in `run_push.rs`. | ok, see below. |
| fmt, clippy, tests; code rules; five runs | commands above | ok. No unwrap, panic, `_` or `allow` in the diff. No dependency added. |
| Report maps each line to a test | `report.md` | ok. Its "Checks at 62cd884" line is superseded by its own later paragraph, which matches my numbers. |

## What I tried to break

- **Old code against the new tests (full lane, step 2).** In a separate worktree at `049d8a0` with its own target directory, the new tests do not compile (no `Failed`). With the model and `shown.rs` taken from the head but the old `run.rs` (only the summary arm added), `a_launch_that_fails_ends_the_session_failed` and `a_failed_relaunch_keeps_the_answers_for_the_next_agent` fail (assertions at `run_sessions.rs:197` and `run_questions.rs:376`), and the `answers` unit test fails as quoted above. The existing `a_launch_that_fails_still_ends_the_session` passes there, as it should.
- **Other paths that record an end without the agent running.** `grep` for `recorder.end` in `run.rs`: three sites. Two are the former `LAUNCH_FAILED` sites, now `Failed`. The third (line 831) records `how` from the wait's own result, so the agent ran. No other path found. No other `Ending::` match outside `run.rs`, `shown.rs`, `session.rs` and tests.
- **Answers after each non-running session** (waiting then failed, timed out, interrupted, lost, running, exited, and failed then exited): all in the unit test, all correct.
- **Public API bypass (step 4).** `answers` is `pub` but takes slices and returns identifiers. No second function reaches the same data. Nothing found.

## Process checks

- `touches`: the diff touches only listed files (`run.rs`, `run/tests.rs`, `shown.rs`, `session/tests.rs`, `session.rs`, `run_questions.rs`, `run_sessions.rs`, `run_push.rs`). The `run_push.rs` change is one assertion, `Exited { code: 1 }` to `Failed`, as the mission's widening note says. It states the behaviour this mission replaces, so this is not a weakened assertion.
- No existing assertion weakened: the diffs of the three test files only add lines, apart from that one.
- Tests before code: milestone 1 yes (`44b585d`; its tests commit also declares `Failed` and its two arms so it compiles, so the model test passes there; the `answers` test fails there). Milestone 2: **no**. The code and its end-to-end tests are in one commit (`62cd884`), and the report says so. I proved the tests guard the fix by running them on the old code. A note, not a block: the mission's checklist says "fails before the change", not "committed before".
- Each tests commit compiles alone: `44b585d` compiles with the declared variant (the report says why); I did not build it separately.
- No dependency added.

## Notebook candidates

- None. The attempts above found nothing outside the mission's scope.

## Notebook upkeep

- NB-0085 (a spawn failure is recorded as `exited 1`): propose `fixed`, commit `62cd884`.
- NB-0096 (answers are lost after a failed relaunch): propose `fixed`, commit `62cd884`.
- Other open notes on `run.rs` (NB-0049, NB-0086, NB-0087, NB-0091, NB-0093, NB-0095, NB-0099, NB-0100 and others) concern code this mission did not change. No change proposed.
