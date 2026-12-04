# SPK-MIS-0107: the store lock wait is a setting

Prototype: commit 2569550 on `spike-0107-local` (worktree `spk-0107`). Not kept.

## Verdict

The mission has the effect it claims, and the design works as drafted. The seven tests go from 81.5 s alone (sum of the seven run one by one) to 3.0 s, all assertions kept, all seven pass. The CLI is unchanged by it. Three limits the mission must say:

1. The store binary's wall time does not move (55.3 s before, 54.9 s after). It is bounded by `lock::a_push_during_group_writes_never_sends_part_of_a_group` (50 to 52 s) and the tests run in parallel. The claim "shown by --report-time on the store binary" is true for the per-test times and for the sum of test times, not for the wall.
2. The "70 s of CPU" in DEC-0096 is test-thread time, not CPU. The wait polls every 2 ms and sleeps. Process user+sys CPU of the store binary was 62.3+44.9 = 107.2 s before, 60.1+48.4 = 108.5 s after (no change, within noise). Say "test time" in the report, not "CPU".
3. Six CLI end-to-end tests wait the 10 s store/ref lock out and stay (about 62 s), because the mission keeps the CLI unchanged. That is as much as the store side saves. Name them as left over (list below).

## The seven store tests

Alone, `cargo test -p minifactory-store --test store -- --exact <name>`, `finished in` (s). "300 ms" = scratch edit `LOCK_WAIT` = 300 ms, no other change. "After" = prototype (setting 300 ms in the test).

| test | waits on | before | 300 ms const | after (setting) | passes at 300 ms |
|---|---|---|---|---|---|
| drives::a_mission_creation_that_fails_leaves_neither_the_mission_nor_its_drive | ref lock (`DRV-0001.lock`), write.rs `transact` | 10.46 | 0.39 | 0.36 | yes |
| lock::a_stale_store_lock_is_reported_with_its_file | store lock, 3 threads in parallel (write_group, push, sync) | 10.05 | 0.34 | 0.35 | yes |
| lock::a_stale_ref_lock_is_reported_with_its_file | ref lock (decision ref) | 10.58 | 0.35 | 0.39 | yes |
| lock::a_store_that_waits_for_the_lock_does_not_tell_the_hook | store lock | 10.01 | 0.31 | 0.31 | yes |
| logs::a_stale_store_lock_stops_a_log_write_and_names_its_file | store lock | 10.01 | 0.31 | 0.31 | yes |
| logs::end_with_log::a_store_lock_held_by_another_writer_stops_the_whole_call | store lock | 10.02 | 0.32 | 0.33 | yes |
| logs::end_with_log::a_ref_that_cannot_move_leaves_both_unchanged | ref locks, two of them: the log ref and the session ref (two 10 s waits) | 20.35 | 0.78 | 0.92 | yes |
| sum | | 81.5 | 2.8 | 3.0 | |

None of the seven waits on something other than a lock, so the stop condition does not apply. No test depends on the length of the wait: all seven pass at 300 ms, and so does the whole binary with the prototype (421 passed, 0 failed, with 2 new tests).

Load, `uptime` 1-minute figure at each run: baseline per-test runs 0.7 to 4.2 (my own cargo/compile runs included; the two other spikes ran beside me), 300 ms runs 2.0, after runs 3.0 to 3.4.

## The store binary, before and after

| | before | after |
|---|---|---|
| `cargo test ... --test store`, `finished in` | 55.31 s (load 2.1 at start) | 54.86 s (load 2.2 at start, 4.1 at end) |
| sum of per-test `exec_time` (`--report-time --format json`) | 264.8 s, 419 tests (load 3.6 to 5.4) | 215.0 s, 421 tests (load 4.1 to 5.4) |
| of which the seven | 83.4 s | 3.3 s |
| of which all the others | 181.4 s | 211.4 s |
| process user + sys | 62.3 + 44.9 s | 60.1 + 48.4 s |

The others got 30 s slower between the two runs because the other spikes loaded the machine more (load 2 to 5.4), so the raw difference of the sums (-49.8 s) understates the gain. The clean figure is the seven alone: 83.4 s to 3.3 s, -80 s. DEC-0096 expects "about 70 s": the true figure is about 80 s.

Binary: `target-spk-0107/debug/deps/store-109d64dbd1f3e9f0`, run from `crates/minifactory-store`.

## CLI tests that wait out the 10 s lock (the mission leaves them)

Alone, `cli-fe9abf7242ad0562 --exact <name>` (load 3.1 to 4.2):

| test | alone (s) | in full CLI binary run (s, load 3 to 5.7) |
|---|---|---|
| race::every_write_command_waits_for_the_store_lock | 10.27 | 10.7 |
| coder::the_last_done_and_the_review_request_move_together_or_not_at_all | 10.34 | 10.4 |
| drive::a_mission_new_that_fails_leaves_neither_the_mission_nor_its_drive | 10.31 | 10.7 |
| sync::a_stale_lock_is_named_with_the_file_to_remove | 10.09 | not reached (see below) |
| rules::a_proposal_that_cannot_be_written_is_named_and_the_command_still_succeeds | 10.25 | 11.2 |
| rules::a_note_that_cannot_be_set_fixed_is_named_and_the_verdict_stands | 10.84 | 11.5 |

About 62 s of test time remain in the CLI. `sync::signals::a_term_while_waiting_for_another_writers_lock_leaves_that_lock` holds a lock but takes 0.39 s (it sends TERM during the wait), so it is not one. I found these by searching for tests that write a `.lock` file; the full CLI run (290 s timeout, 937 of 986 tests finished) lists no other test at 10 to 11 s except `run_sessions::a_save_refused_once_reaches_the_authority_at_the_next_heartbeat` (10.4 s), which holds no lock file (a push wait, other cause, not checked further). The 49 unfinished tests may hide another, but the sync one is the only one my search found there. A CLI test cannot shorten the wait without an option or variable, which the mission puts out of scope: say so in the report as the remaining cost (DEC-0096 allows "a test over budget may stay when its mission names why").

## Corrections the mission needs

- Touches miss `crates/minifactory-store/src/config.rs`: `Store::discover` is a second constructor with a struct literal, so adding a field does not compile without it (`error[E0063]` seen). The CLI uses `discover` as well as `open`, so the 10 s default of "every path the CLI uses" goes through that file. Add `src/config.rs` to touches, and the unit test of the default must cover `Store::discover` too (my prototype's test does).
- Notes: "`logs::end_with_log::a_ref_that_cannot_move_leaves_both_unchanged` (20.9 s)" waits twice, a log ref lock and a session ref lock; the first two subcases (existing ref, moved session) do not wait; the last two (a lock on the log ref, a lock on the session ref) wait 10 s each. The coder must set the short wait on the stores of those two subcases (the prototype does). Worth saying: "two lock subcases".
- Notes list the first three words of tests but `lock::a_stale_store_lock_is_reported_with_its_file` opens its stores inside three threads with `Store::open`: the setting is set there, not on a shared `store`. Worth a line in Notes.
- The test helper `Repo::store()` is in `tests/store/common.rs`, which is not in touches. Without it, each test file defines its own short wait (3 copies of one constant, 3 lines each) and sets it with the builder. If a shared `SHORT_WAIT` is wanted, add `tests/store/common.rs`. The prototype chose the copies.
- Checklist line 4 ("each take under 3 s ... before and after"): provable, but measure alone, not inside a full run under load; measured in the full binary under load 4 to 5 they went 0.3 to 1.1 s. Fine as written.
- Checklist line 1 ("waits 10 s ... shown by a unit test that reads the setting"): needs a public getter (`Store::lock_wait`) since the store tests are an integration binary (`tests/store/`), or an in-crate `#[cfg(test)]` test. Say which, or the coder will add a public method only for the test. Prototype: `pub const fn lock_wait(&self) -> Duration`, plus `with_lock_wait(self, Duration) -> Self` (builder, keeps `open`'s signature).
- Milestone 1 tests "refuses ... after at least 300 ms and before 2 s": works (a store test in the prototype passes for the store lock). I did not write the held ref lock one; it is the same shape with a `.git/refs/.../X.lock` file and `append`, and the seven tests already show the ref-lock refusal at 300 ms in about 0.35 s.
- Doc comment in `write.rs` names `[`LOCK_WAIT`]` for the ref lock wait: update it (the prototype points to `Store::lock_wait`), already inside touches.
- Checklist line "`cargo test --workspace --no-fail-fast` pass": I did not run it (CLI and other crates not rebuilt beyond the store and the CLI test binary). Not provable by this spike. The CLI test binary does compile and the six lock tests above pass with the prototype.

## How the reviewer should measure it

1. On an idle 4-core container (no other build; the check is noisy at load above 2): `cargo test -p minifactory-store --test store --no-run`, then from `crates/minifactory-store`: `RUSTC_BOOTSTRAP=1 <binary> -Z unstable-options --report-time --format json`, on the base commit and on the mission's commit.
2. Compare the seven names one by one (each under 3 s after, about 10 s or 20 s before), and the sum of `exec_time` of the seven, not the total of the binary (the others vary by 30 s with load) and not the binary's wall (bounded by the 50 s race test, unchanged by this mission).
3. Run each of the seven alone with `--exact` for a figure free of contention.
4. Check `Store::open` and `Store::discover` both report 10 s, and `git diff --stat` shows nothing under `crates/minifactory-cli/`.

## What I did not do

No clippy on the whole workspace, no `cargo test --workspace`. `cargo clippy -p minifactory-store --all-targets -- -D warnings` passed and `cargo fmt -p minifactory-store` was applied on the prototype. Stdout of the 49 unfinished CLI tests is unknown (timeout).
