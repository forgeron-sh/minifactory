+++
id = "MIS-0107"
title = "Store: the lock wait is a store setting, ten seconds by default, which the store tests of a held or stale lock set short"
status = "draft"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0034", "DEC-0066"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0066-a-test-has-a-time-budget.md",
  "work/decisions/DEC-0034-which-writes-take-the-store-lock.md",
  "crates/minifactory-store/src/lock.rs",
  "crates/minifactory-store/src/write.rs",
]
touches = [
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-store/src/lock.rs",
  "crates/minifactory-store/src/write.rs",
  "crates/minifactory-store/tests/store/lock.rs",
  "crates/minifactory-store/tests/store/logs.rs",
  "crates/minifactory-store/tests/store/drives.rs",
]
drives = []
+++

## Objective

The store waits a fixed 10 s (`LOCK_WAIT` in `lock.rs`) for another writer's store lock, and for a ref lock in `write.rs`. Seven store tests prove a refusal by waiting those 10 s out, which costs about 80 s of every full run. After this mission, `Store` holds its lock wait as a setting, 10 s when opened with `Store::open` as today, and a store test sets it shorter. The CLI keeps 10 s everywhere. Shown by `--report-time` on the `store` binary.

## Scope

**Out of scope.** A command-line option or environment variable for the wait: the CLI does not change. `lock::a_push_during_group_writes_never_sends_part_of_a_group` (52 s, ten rounds of a race, not a wait). The 6-second `sync::a_push_sends_the_refs_as_they_were_when_it_began`.

**Accepted risks.** A store opened by a test with a short wait refuses sooner than a real one: accepted, the default is unchanged and tested.

**Review focus.** The two places that wait (`Store::lock` and the ref lock in `write.rs`) both read the setting: milestone 1. The default stays 10 s on every path the CLI uses: milestone 1.

## Milestones

1. **The wait is a setting, tests first.** `Store` gains a setting for the lock wait, 10 s by default; `Store::lock` and the ref-lock wait of `write.rs` read it in place of `LOCK_WAIT`. Tests: a store opened by `Store::open` reports a wait of 10 s; a store set to 300 ms refuses a held store lock after at least 300 ms and before 2 s; the same for a held ref lock in `write.rs`.
2. **The slow store tests set a short wait.** The seven tests listed in Notes set the wait to at most 1 s and keep every assertion. The coder writes their `--report-time` before and after.

## Checklist

- [ ] A store opened with `Store::open` waits 10 s for a held store lock and for a held ref lock, shown by a unit test that reads the setting (not by waiting 10 s).
- [ ] A store set to 300 ms refuses a held store lock with the refusal of today (`StoreError::Locked` naming the lock file) after at least 300 ms and before 2 s, shown by a store test.
- [ ] A store set to 300 ms refuses a held ref lock in a write of `write.rs` with today's refusal after at least 300 ms and before 2 s, shown by a store test.
- [ ] The seven tests listed in Notes each take under 3 s and keep every assertion, shown by `--report-time` before and after in the report.
- [ ] Preserved behaviour: no file of `crates/minifactory-cli/` changes, and `cargo test -p minifactory-cli` passes.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- The seven tests, measured on 2026-12-02: `drives::a_mission_creation_that_fails_leaves_neither_the_mission_nor_its_drive` (10.3 s), `lock::a_stale_store_lock_is_reported_with_its_file` (10.1 s), `lock::a_stale_ref_lock_is_reported_with_its_file` (10.4 s), `lock::a_store_that_waits_for_the_lock_does_not_tell_the_hook` (10.0 s), `logs::a_stale_store_lock_stops_a_log_write_and_names_its_file` (10.0 s), `logs::end_with_log::a_store_lock_held_by_another_writer_stops_the_whole_call` (10.0 s), `logs::end_with_log::a_ref_that_cannot_move_leaves_both_unchanged` (20.9 s).
- How the setting is set (a method on `Store`, an argument of a second constructor) is yours; `Store::open` keeps its signature, since the CLI calls it in many places.
- `LOCK_WAIT` exists; keep it as the default's name.
- Stop condition: if one of the seven waits for something other than a lock, leave it, and say which and why in the report.
