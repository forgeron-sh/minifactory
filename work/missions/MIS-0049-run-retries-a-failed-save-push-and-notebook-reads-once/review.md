# MIS-0049 review

Reviewed head: `f19a37e4876b2be82a251317c0307c1d9fce593f` (base `4c29c057670361e208616e2fe86c23123e0fc154`).

**Verdict: valid.** No blocking finding, no chore.

DEC-0020 says "a push that fails is retried at the next heartbeat and at the end". At this head a failed full push keeps `saved` set, so the next push the thread starts (heartbeat, plain request or `finish`) is full again. The session ref still moves through the one-ref push that follows each failed full push.

## Commands (at `f19a37e`)

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: all green. cli unit tests 270, `tests/cli` 247, store 290, 411 in the other binary test suite; 0 failed, 1 ignored (not touched by the mission).
- `run::push` unit tests run three more times: 14 passed each time.
- `grep -n "drive_history\|drive_save_files" crates/minifactory-cli/src/notebook.rs`: no output.

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| Next push full after a failed full one, plain after success, failed plain leaves plain | `a_failed_full_push_makes_the_next_pushes_full_until_one_succeeds` (`[true,false,true,false]`), `finish_after_a_failed_full_push_is_a_full_push` (`[true,false,true]`), `a_failed_plain_push_leaves_the_next_one_plain` (`[false,false]`) | pass |
| One-ref push right after a failed full push; `wait` returns after both | `wait_after_a_failed_full_push_returns_once_its_one_ref_push_completed` (`completed` 2, one failure) | pass |
| Refused save sent at the next heartbeat and at the end | `a_save_refused_once_reaches_the_authority_at_the_next_heartbeat`, `..._at_the_end_when_no_heartbeat_comes` (subjects of `CONTENT` exactly one, so no end-save commit) | pass; both FAIL with `push.rs` of `4c29c05` (my run: 1 passed, 2 FAILED) |
| Broken ref: one line naming it and `minifactory sync`, session ref arrives | `a_broken_ref_after_a_drive_save_is_named_once_and_the_session_ref_still_arrives` | pass; FAILS when the `push(false)` call is removed (my run) |
| Existing tests unchanged | whole workspace green; diff only adds tests | pass |
| `notebook` through `drive_read`, `"save": 2` | `the_save_count_is_the_second_save_and_its_files_are_the_last_save_only`; existing notebook tests (refused role, never saved) | pass |
| fmt, clippy, tests | above | pass |
| Report maps lines to tests | `report.md` | yes |

## What I tried to break

- Review focus, flag handling: read the thread. `saved` is taken at the start; on a failed full push it is set again before the one-ref push; a failed plain push does not touch it. Unit tests cover each case.
- `wait`/`finish` between the two pushes: `running` stays true until both are done and the failures are recorded under one lock. The `completed == 2` test would fail otherwise.
- Retry test passing on old code through an end-save commit: (b) asserts the subjects of `CONTENT`; I restored the old `push.rs` and (a) and (b) failed.
- `notebook` error order: `drive_read` replaces the save-0 check, the count and the file read; errors still go through `failure`. Existing refused-role and never-saved tests pass unchanged.
- Process: tests committed before code for each milestone (`ca0975c` then `23f4ee9`, `8534381` then `3def143`, milestone 2 tests only, as the mission says); every touched file is in `touches`; no dependency added; no assertion changed; no `run.rs` or store change.

## Notebook candidates

None.

## Notebook upkeep

- NB-0163: propose `fixed` by `23f4ee9`.
- NB-0162: propose `fixed` by `1c5b37a` (binary test now shows it).
- NB-0164: propose `fixed` by `3def143`.
- NB-0114: stays open, untouched.
