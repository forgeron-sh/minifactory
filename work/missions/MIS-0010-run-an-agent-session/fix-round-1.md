# MIS-0010 fix round 1

The review of round 1 had one blocking finding, B1. I worked only B1; N1 to N7 are notebook candidates and are left as they are.

## B1: `--timeout` panics after the session is spawned and leaves it orphaned

`session.rs` computed the deadline as `Instant::now() + timeout` inside the closure that runs after `spawn`. A value the clock cannot hold, such as `--timeout 18446744073709551615` or `9223372036854775807`, panicked there, so `run` exited 101 while the session kept running in its own process group, with nothing left to stop it.

**Test first.** `run::a_timeout_too_large_for_the_clock_is_refused_before_anything_launches` runs both values, with and without `--dry-run`. It expects a one-line failure with exit code 1 that names `--timeout` and the value and carries a fix. It also expects the fake agent never to have run: nothing was spawned, so no process can be left. It then checks that a long timeout the clock can hold (one year) still launches the session and passes its status on. Committed alone, the test failed on the code before the fix: the agent ran, then `run` panicked with "overflow when adding duration to instant".

**Fix.** `run` now computes the deadline with `checked_add` right after the human gate and the role check. That is before the store is read and before anything is spawned, so it also applies to `--dry-run`. A deadline the clock cannot hold is refused with `--timeout <value> is past what this system's clock can hold`. `session::spawn_and_wait` now takes that deadline, an `Option<Instant>`, rather than a duration, so the session code does no clock arithmetic on user input. The few milliseconds between computing the deadline and the spawn count against the timeout. The grace in `stop_group` was the last unchecked `Instant` addition: it now uses `checked_add` too, and a clock that cannot hold two more seconds skips the grace and sends KILL at once.

I chose refusing over capping: a capped value would silently differ from the one the human typed, and no real session needs a timeout of centuries.

No existing assertion changed.

## Checks

`cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass. The `run::` end-to-end tests passed three times in a row after the fix (24 tests each time).
