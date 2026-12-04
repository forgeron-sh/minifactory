# Review of MIS-0108

Reviewed head: `22d0dd5` (last code commit `e092c34`, base `89992d9`). Lane `light`.

Verdict: **valid**. No blocking finding, no chore.

## Commands

- The full workspace run was reused: `notes/checks.md` records fmt, clippy and `cargo test --workspace --no-fail-fast` on `e092c34`, and the later commits only add mission files (checked with `git diff --stat`).
- Re-run here: `cargo fmt --all --check` passed; `cargo clippy --workspace --all-targets -- -D warnings` passed.
- The test alone, idle: 1 passed, finished in 0.24 s.
- Under four busy loops (load average 8.5): the test alone 20 runs, 0 failures; the `checks::` module 5 runs, 0 failures.
- `pkill -9 -f "target-0108/debug/minifactory view"` run after the `cli` binary runs; the busy loops were killed.

## Checklist

| line | covered by | result |
|---|---|---|
| loaded series | `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` | confirmed alone and module; the whole-binary series was not rerun (the full run was reused); the `run::a_run_stopped_right_after...` failures are NB-0268, outside this mission |
| fails when a check starts after an INT | same test | see below |
| fewer than 5 rounds counted fails with the count | the final `assert!(counted >= WANTED, ...)`, read; the coder shows a forced run in the report | not rerun, the code is plain |
| under 10 s | `finished in 0.24 s` | yes |
| fmt, clippy, tests | `notes/checks.md`, rerun of fmt and clippy | yes |

## What I tried to break

The coder's second skip rule (marker exists and the summary says `check second interrupted`) against a product that starts a check after an INT. Scratch edits of `crates/minifactory-cli/src/checks.rs`, reverted with `git checkout` (worktree clean), 3 runs each, output in `0108-review-break.txt` in the scratchpad:

- Both guards removed (`stop()` before a check starts, `break` of `run_all`): the test fails 3 of 3, after 20.4 s, in 4 rounds each, with `check first interrupted / check second passed 5.0s / check third passed`, exit 256, second=true later=true. The late-started check is reported `passed`, not `interrupted`, so the second rule does not hide it.
- Only the `stop()` guard removed: the test passes 3 of 3. Only the `break` removed: the test passes 3 of 3. Each guard alone leaves the other one ending the run, so the product's observable behaviour is unchanged; this matches the spike and the report.

Judgement of the deviation: the second rule skips only a round where the second check was reported interrupted, which means it was running when the signal reached `checks`. A check started after the signal is not given the signal (it goes to the `checks` process only), so it ends `passed` and fails the round, as shown. A product that starts a check after the INT and also reports it interrupted would need a path that does not exist; the deviation is sound and DEC-0026 allows what it skips. It stays inside the mission's Objective ("rounds where the second check had started before the signal was sent").

## Process checks

- Only `crates/minifactory-cli/tests/cli/checks.rs` changed outside the mission folder: inside `touches`.
- No dependency added (`rustix` was already a dev-dependency). No unwrap rule broken: `unwrap` in a test file is allowed.
- No assertion weakened: the exit code, `interrupted`, no second start and no later check are asserted as before; the round count went from 15 to up to 5 counted rounds, with a floor that fails.
- The tests-before-code order does not apply: the change is the test itself.

## Notebook candidates

- kind `question`, `crates/minifactory-cli/tests/cli/checks.rs`: the test shares one 20 s deadline between the polling loops of all rounds, so a very slow machine counts fewer rounds and fails with the count message instead of waiting. That is the intended safety net; no action.

## Notebook upkeep

- NB-0304: propose `fixed` by `e092c34`, for the orchestrator to close.
- NB-0268 (`run::a_run_stopped_right_after_its_end_has_already_kept_the_log`): still open, not touched by this mission.
