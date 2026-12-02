# MIS-0107 report

`Store` now holds its lock wait: `lock_wait()` and `with_lock_wait(Duration)`, 10 s from both `Store::open` and `Store::discover`. `Store::lock` and the ref-lock wait in `write.rs` read it; the doc link in `write.rs` points at `Store::lock_wait`. The seven slow store tests set `SHORT_LOCK_WAIT` (300 ms, in `tests/store/common.rs`) on every store that waits and keep every assertion. No file of `minifactory-cli` changed.

## Checklist

1. Defaults: `lock::a_store_from_either_constructor_waits_ten_seconds_by_default` reads `lock_wait()` from `open` and `discover` (10 s), no waiting.
2. Store lock: `lock::a_short_wait_refuses_a_held_store_lock_after_its_length` asserts `StoreError::Locked` naming the file, waited >= 300 ms and < 2 s. Passes in 0.49 s together with the next one.
3. Ref lock: `lock::a_short_wait_refuses_a_held_ref_lock_after_its_length`, same bounds, through `append`, which goes through `write.rs`. Before the code commit it failed with a 10.08 s wait.
4. The seven, alone, `finished in` before / after:
   - lock::a_stale_store_lock_is_reported_with_its_file 10.25 s / 0.53 s
   - lock::a_store_that_waits_for_the_lock_does_not_tell_the_hook 10.07 / 0.37
   - logs::a_stale_store_lock_stops_a_log_write_and_names_its_file 10.07 / 0.36
   - logs::end_with_log::a_store_lock_held_by_another_writer_stops_the_whole_call 10.08 / 0.40
   - drives::a_mission_creation_that_fails_leaves_neither_the_mission_nor_its_drive 11.10 / 0.51
   - lock::a_stale_ref_lock_is_reported_with_its_file 10.70 / 0.45
   - logs::end_with_log::a_ref_that_cannot_move_leaves_both_unchanged 21.17 / 1.24
5. CLI preserved: `git diff --stat` shows no file under `crates/minifactory-cli/`; the workspace run passed the cli binary (985 passed, 1 ignored).
6. fmt, clippy and the workspace test run passed on d0801d9: see `notes/checks.md`.

## Rulings and notes

- The store binary's wall time stays about 87 s, bounded by the 50 s race test, as the mission says.
- `SHORT_LOCK_WAIT` is also used by the new tests of milestone 1, so it was added in the tests commit of milestone 1.
- The milestone 1 tests commit has stub `lock_wait`/`with_lock_wait` so it compiles alone; the new tests failed there for the right reason (10 s wait).

## Notebook candidates

None.
