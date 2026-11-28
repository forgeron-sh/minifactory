# MIS-0052 report

Two tests now pin DEC-0034 (one append takes no store lock), and `lock.rs` states the rule. No behaviour changed; NB-0104 is settled by these tests. Tests are in commit 20c44bb, the comment in ea00700.

## Checklist

- **Store test** (`tests/store/sessions.rs`, `an_append_while_another_store_holds_the_lock_is_not_held_up`). Store A holds a `Writer`; store B appends a heartbeat and the end with `Store::append`, each under 2 s; the history is creation, heartbeat, end; `.git/minifactory.lock` exists after both appends and is gone after the writer is dropped. Passes on the current code.
- **Binary test** (`tests/cli/run_sessions.rs`, `run_records_heartbeats_and_its_end_while_another_process_holds_the_lock`). The test process holds `Store::writer()` while `minifactory run MIS-0001 coder` runs (agent pause 5, exit 5, no authority, no drive folder). Heartbeats, the end `Exited { code: 5 }` and the lock file are read while the writer is still held; then exit code 5 and empty stderr. Passes on the current code.
- **Red.** Temporary edit in `crates/minifactory-store/src/write.rs`, in `Store::append` before `append_unchecked`: `let _red = if self.holds_lock.get() { None } else { Some(self.lock()?) };`.
  - Store test: `cargo test -p minifactory-store --test store an_append_while` fails with `Err(Locked { file: ".../.git/minifactory.lock" })` after 10.10 s.
  - Binary test: `cargo test -p minifactory-cli --test cli run_records_heartbeats` fails with `0 heartbeats while the lock was held` after 10.19 s.
  - The edit was reverted before the commits; the diff touches no file of `crates/minifactory-store/src/` except `lock.rs`.
- **`lock.rs`.** The module comment gains three lines citing DEC-0034; comment lines only.
- **Existing tests** pass unchanged, `an_agent_that_exits_while_the_store_lock_is_held_ends_exited` included.
- **Final checks.** `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass: 290, 412 (1 ignored, as before), 270, 248, 1 and 2 tests.

## For the human

- DEC-0034 lists lost sessions among `run`'s records "never under the lock", but `Recorder::start` writes them through the `Writer` that allocates the new session. Left as is, untested, as the mission says.
- The binary test relies on timing (at least 3 heartbeats in about 5 s), an accepted risk of the mission.
