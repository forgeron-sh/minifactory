# MIS-0049 report

All three milestones are done. Final checks ran on `1c5b37a`: `cargo fmt --check` clean, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo test --workspace` green (270 unit tests in the cli binary, 247 binary tests in `tests/cli`, the other crates' tests all pass). The push-thread unit tests were run three more times in a row, 14 passed each time.

## Commits

- Milestone 3: tests `8534381`, code `3def143`. Milestone 1: tests then code `23f4ee9`. Milestone 2: tests only. `git log --oneline 4c29c05..HEAD` lists them.

## Changes

- `run/push.rs`: when the push given `true` fails, the thread sets `saved` again and, in the same turn with `running` still true, calls the push once with `false`; both failures are recorded. A failed push given `false` changes nothing.
- `notebook.rs`: reads through `Store::drive_read` once; the count is `history().len()`, the files are `files(count)`. Errors still go through `failure`.
- Tests: four unit tests in `run/push/tests.rs`, three binary tests in `tests/cli/run_sessions.rs`, one in `tests/cli/notebook.rs`. No existing test changed.

## Checklist, with evidence

1. Next push full after a failed full push; plain after success; failed plain push leaves the next plain. `a_failed_full_push_makes_the_next_pushes_full_until_one_succeeds` gives `[true, false, true, false]`; `finish_after_a_failed_full_push_is_a_full_push` gives `[true, false, true]`; `a_failed_plain_push_leaves_the_next_one_plain` gives `[false, false]`. Before the change the first two failed; the third passed (it guards behaviour that was kept).
2. Failed full push followed at once by the one-ref push; `wait` returns after both. `wait_after_a_failed_full_push_returns_once_its_one_ref_push_completed`: `completed` is 2, one failure recorded. It failed before the change.
3. Refused save reaches the authority at the next heartbeat and at the end. `a_save_refused_once_reaches_the_authority_at_the_next_heartbeat` and `a_save_refused_once_reaches_the_authority_at_the_end_when_no_heartbeat_comes` (heartbeat 3600, subjects of `CONTENT` exactly `["DRV-0001: SES-0001 while running"]`). Both fail with `push.rs` restored from `8534381` (in a separate worktree: `git checkout 8534381 -- crates/minifactory-cli/src/run/push.rs`, then `cargo test -p minifactory-cli --test cli -- a_save_refused_once a_broken_ref_after`: 1 passed, 2 FAILED), and pass now.
4. Broken ref, drive save: `a_broken_ref_after_a_drive_save_is_named_once_and_the_session_ref_still_arrives` passes before and after, and fails when the `push(false)` call is removed from the new code (checked in the same way: 1 FAILED).
5. Existing tests of `run/push/tests.rs`, `tests/cli/run_sessions.rs`, `tests/cli/run_push.rs` pass unchanged (workspace run above).
6. `grep -n "drive_history\|drive_save_files" crates/minifactory-cli/src/notebook.rs` prints nothing. `the_save_count_is_the_second_save_and_its_files_are_the_last_save_only` checks `"save": 2` and no `NB-0009`; it passes before and after. Existing notebook tests pass unchanged.
7. fmt, clippy, tests: see the first paragraph.

## Rulings

- The new `finish` unit test waits for the save's push to start before calling `finish`; without that, the two requests can coalesce into one push and the test would be racy. That edit went into the milestone 1 code commit, not its tests commit.
- Test (b) relies on the existing five-second quiet period to trigger the while-running save, not on a heartbeat.

## Notebook candidates

None.
