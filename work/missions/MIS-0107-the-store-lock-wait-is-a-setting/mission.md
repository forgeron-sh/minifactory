+++
id = "MIS-0107"
title = "Store: the lock wait is a store setting, ten seconds by default, which the store tests of a held or stale lock set short"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0034", "DEC-0066"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0066-a-test-has-a-time-budget.md",
  "work/decisions/DEC-0034-which-writes-take-the-store-lock.md",
  "work/spikes/2026-12-02/SPK-MIS-0107.md",
  "crates/minifactory-store/src/lock.rs",
  "crates/minifactory-store/src/write.rs",
]
touches = [
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-store/src/config.rs",
  "crates/minifactory-store/src/lock.rs",
  "crates/minifactory-store/src/write.rs",
  "crates/minifactory-store/tests/store/common.rs",
  "crates/minifactory-store/tests/store/lock.rs",
  "crates/minifactory-store/tests/store/logs.rs",
  "crates/minifactory-store/tests/store/drives.rs",
]
drives = []
+++

## Objective

The store waits a fixed 10 s (`LOCK_WAIT` in `lock.rs`) for another writer's store lock, and for a ref lock in `write.rs`. Seven store tests prove a refusal by waiting those 10 s out: 81.5 s of test time. After this mission, `Store` holds its lock wait as a setting, 10 s for a store made by `Store::open` or `Store::discover` as today, and a store test sets it shorter. The CLI keeps 10 s everywhere. The spike of 2026-12-02 measured the seven at 3.0 s in all with a 300 ms wait, every assertion passing.

## Scope

**Out of scope.** A command-line option or environment variable for the wait: the CLI does not change. Six CLI end-to-end tests also wait the 10 s (about 62 s in all, listed in the spike): they need a way to set the wait through the binary, which DEC-0066 does not decide. `lock::a_push_during_group_writes_never_sends_part_of_a_group` (about 50 s, ten rounds of a race, not a wait); it bounds the store binary's wall time, which this mission therefore does not change.

**Accepted risks.** A store set by a test to a short wait refuses sooner than a real one: accepted, the default is unchanged and tested on both constructors.

**Review focus.** Both places that wait (`Store::lock` and the ref lock in `write.rs`) read the setting: milestone 1. The default stays 10 s for `Store::open` and `Store::discover`: milestone 1. The stores opened inside the threads of `a_stale_store_lock_is_reported_with_its_file`, and both stores of `a_ref_that_cannot_move_leaves_both_unchanged`, get the short wait: milestone 2.

## Milestones

1. **The wait is a setting, tests first.** `Store` gains a lock-wait field, `LOCK_WAIT` by default in both constructors, a public getter `lock_wait()` and a builder `with_lock_wait(Duration) -> Store`. `Store::lock` and the ref-lock wait of `write.rs` read the field. Tests: a store from `Store::open` and one from `Store::discover` report 10 s; a store with 300 ms refuses a held store lock after at least 300 ms and before 2 s with today's refusal; the same for a held ref lock in a write of `write.rs`.
2. **The seven slow store tests set a short wait.** One shared constant in `tests/store/common.rs` (300 ms); the seven tests of Notes use it on every store that waits, and keep every assertion. The coder writes each one's time alone, before and after.

## Checklist

- [ ] A store from `Store::open` and a store from `Store::discover` each report a lock wait of 10 s, shown by store tests that read `lock_wait()` (not by waiting).
- [ ] A store with a 300 ms wait refuses a held store lock with `StoreError::Locked` naming the lock file, after at least 300 ms and before 2 s, shown by a store test.
- [ ] A store with a 300 ms wait refuses a held ref lock in a write of `write.rs` with today's refusal, after at least 300 ms and before 2 s, shown by a store test.
- [ ] The seven tests listed in Notes each take under 3 s alone and keep every assertion, shown by their `finished in` times before and after in the report.
- [ ] Preserved behaviour: no file of `crates/minifactory-cli/` changes, and `cargo test -p minifactory-cli` passes.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- The seven, measured alone on 2026-12-02 (what each waits on, from the spike): `lock::a_stale_store_lock_is_reported_with_its_file` (store lock, 10.1 s), `lock::a_store_that_waits_for_the_lock_does_not_tell_the_hook` (store lock, 10.0 s), `logs::a_stale_store_lock_stops_a_log_write_and_names_its_file` (store lock, 10.0 s), `logs::end_with_log::a_store_lock_held_by_another_writer_stops_the_whole_call` (store lock, 10.0 s), `drives::a_mission_creation_that_fails_leaves_neither_the_mission_nor_its_drive` (ref lock, 10.3 s), `lock::a_stale_ref_lock_is_reported_with_its_file` (ref lock, 10.4 s), `logs::end_with_log::a_ref_that_cannot_move_leaves_both_unchanged` (two ref locks, 20.4 s).
- `Store::discover` in `config.rs` is a second constructor with its own struct literal (exists): it gains the field.
- The spike's prototype is commit `2569550` described in `work/spikes/2026-12-02/SPK-MIS-0107.md`; reuse its shape.
- Update the doc link to `LOCK_WAIT` in `write.rs`.
- Judge the effect by each test alone, not by the store binary's wall time, which the 50-second race test bounds.
