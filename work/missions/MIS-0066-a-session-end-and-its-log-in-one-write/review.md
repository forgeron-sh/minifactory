# MIS-0066 review

Reviewed head: fbf927d (base ad96eff). Judged against DEC-0044 as amended on `claude/charming-keller-nq6s5p` (commit d43082c): the end takes the lock and falls back to the end alone with one warning.

**Verdict: valid.** No blocking finding. No chores.

## Commands (at fbf927d)

- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 407, cli 615 (1 ignored, as before), store 297 and 294, others 1 and 2; 0 failed.

## Checklist

| Line | Test |
| --- | --- |
| Both refs in one write, same compare-and-swap | store `end_with_log::both_refs_are_there_after_the_call`, `a_ref_that_cannot_move_leaves_both_unchanged` |
| Forced failure leaves both unchanged | same test, four cases: log ref taken, session moved on, ref lock file on the log ref, on the session ref; plus `a_store_lock_held_by_another_writer_stops_the_whole_call`. Each asserts both refs equal their values before. It can fail: the code before `transact` would have moved one ref. |
| Unreadable log gives the end alone | `a_log_that_cannot_be_read_gives_the_end_alone`; missing/empty: `a_missing_or_empty_log_gives_the_end_alone_and_no_fault` |
| `run` stopped right after the end shows the log | cli `a_run_stopped_right_after_its_end_has_already_kept_the_log` (3 rounds, killed as soon as the end is on the ref) |
| Every way a session ends | exit 0, non-zero, timeout: existing run tests, unchanged, check log bytes and pushed refs; signal: `the_log_is_kept_with_the_end_when_a_signal_ends_the_session`; spawn failure and question go through the same `Recorder::end` -> `write_end` (one call site, read in the diff) |
| End-of-session push sends both refs | existing `assert_log_kept` in the exit tests, unchanged; `push()` is called after `write_end` |
| Sessions recorded before read as today | `a_session_ended_without_a_log_reads_as_before` |
| No large output to the runner's streams | new tests spawn `run` with null stdio or use `run_with` (captured); nothing prints to the runner |
| fmt, clippy, tests | above |
| `report.md` citing NB-0205 | present |

## The two points the coder raised

1. **Edit to `tests/cli/run_sessions.rs`, outside touches.** Judged acceptable. The old assertion (end written while another process holds the lock) is false under DEC-0044. The change keeps the `beats >= 3` check under the held lock and the end value (`Exited { code: 5 }`); it moves the end read to after the release. No assertion is weakened beyond what the decision forces. Note only: the file belonged in `touches`.
2. **10 s wait before the end.** Bounded, so the end is never lost and never delayed without bound. `lock()` waits `LOCK_WAIT` = 10 s, then `write_end` falls back to `self.write(event, ...)`, which is `Store::append` with no lock. I ran a probe (a scratch test, since reverted): another process holds the store lock for the whole run, the agent ends after 1 s. Result: the end is on the session ref at 11.0 s with the lock still held, and no log (`PROBE end_at=Some(11.02s) lock_still_held=true log=None`). So a stale lock costs 10 s on the end, once, and the session is never left running.

## What I tried to break

- Lock held for longer than the wait (above): end recorded alone after about 10 s. Holds.
- Log ref already taken: both refs unchanged in the store; `run` records the end alone (`a_log_that_cannot_be_stored_still_leaves_the_end_recorded`). Holds.
- Session ref moved between read and write: conflict, both unchanged. Holds.
- Non-end event passed to the new function: refused, nothing written. Holds.
- Reading the file under the lock: the log kept is the one read after the lock is taken. Holds.

## Process checks

- Tests before code: milestone 1 yes (81f20d9 then 3ec2170). Milestone 2: tests and code are in one commit (96907a9). A note, not a block.
- Files outside touches: only `tests/cli/run_sessions.rs` (above). `read.rs`, `shown.rs`, `view/`, `status.rs` untouched.
- No dependency added. No `unwrap` or `_` match added outside tests.

## Notebook candidates

1. kind `question`, files `run.rs`: the stale-lock fallback (lock held past 10 s, end recorded alone) has no committed test; my probe is not in the tree. Cheap: reuse the heartbeat test with a lock held until the end is on the ref, and assert the end at about 10 s with no log.
2. kind `process`, mission MIS-0066: milestone 2 tests were committed with the code, not before. Disposition suggested: accepted.
3. kind `process`, mission authoring: `tests/cli/run_sessions.rs` asserted DEC-0034's lock rule for the end and was missing from `touches`; a mission that changes a decision's guarantee should list the tests that assert it.
4. kind `observation`, `run.rs`: the end now waits up to 10 s when a push in flight holds the store lock, on every way of ending including the signal path. Bounded and the cost of DEC-0044; the human may want a shorter wait for the end.
5. kind `doc`, DEC-0034: its line "the end is never under the lock" is replaced by DEC-0044 on the supervisor's branch (d43082c); this checkout's copy still lacks it until merged.

## Notebook upkeep

NB-0205: propose `fixed`, with the fixing commit of this mission once merged (96907a9 on this branch). No other open note on touched files was consulted beyond the mission's own list.
