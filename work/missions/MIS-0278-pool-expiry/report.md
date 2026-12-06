# MIS-0278 report

A pool now carries the time of its runner's last claim or heartbeat, and the sweep drops pools unseen for the lease expiry plus a margin from Settings. A job that only a dropped pool could have met shows its Inbox entry again.

## What was built

**Model.** `sweep.rs` gains `PoolSeen` and `lapsed_pools`, a pure function: a pool lapses once `now - seen` reaches `LEASE_SECONDS + margin`, unless its runner still holds a lease. Settings gains `flow.pool_margin_seconds` (default 600), the `PoolMargin` setting and the CLI key `pool-margin`.

**Server.** `Work::Expire` (the sweep) now also deletes lapsed pools, then runs the unmeetable check again, which the claim path shares through `say_unmeetable`. A heartbeat refreshes `seen` for every pool of its runner. A runner that claims again registers its pools again, as before.

## Touches widened

Settings needed a new variant, so `crates/minifactory-model/src/settings.rs`, `crates/minifactory-model/src/settings/tests.rs`, `crates/minifactory-cli/src/settings.rs` and `crates/minifactory-cli/src/view/factory.rs` were touched (exhaustive matches). A decision card was posted in the thread.

## Checklist

- Pool dropped or kept, fake clock: model tests `a_pool_unseen_past_the_lease_and_the_margin_is_dropped_and_others_are_not` and `a_pool_whose_runner_holds_a_live_lease_is_never_dropped`.
- Inbox entry shown again: server test `jobs::a_job_that_waited_only_for_a_dropped_pool_shows_its_inbox_entry`.
- Claim registers again: `jobs::a_runner_that_claims_again_registers_its_pools_again`; a live lease keeps its pools: `jobs::a_pool_unseen_is_dropped_but_a_runner_with_a_live_lease_keeps_its_pools`.
- Gates: `cargo fmt`; `cargo test -p minifactory-model --lib` 938 passed; server `jobs::` 19 passed and `sweep` 8 passed; `cargo check -p minifactory-cli --all-targets` clean. Clippy left to CI.
