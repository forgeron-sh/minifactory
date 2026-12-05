# Report of MIS-0165

`next_step` and what it needs now live in `crates/minifactory-model/src/schedule.rs`: `Turn`, `turn`, `Seen`, `Launched`, `Stop`, `Step`. The CLI's `next_step.rs` is deleted, since nothing in the CLI called it. `run.rs` re-exports `Turn` and `turn` from the model for the view and its tests, and its `held_why`, `hold_reason` and `held_fix` helpers left with the only caller.

One choice: the model has no output form, so a held mission's reason is always in the plain form (`MIS-0007 held: ...`), which is what the moved test asserts. The human form of that sentence had no remaining reader.

Search run: `git grep -n "next_step" crates/` now hits only the model's `schedule.rs` and its tests, and the unrelated `Snapshot::next_step` in `progress.rs`.

Checklist:
- Same step for every case of the existing tests, in the model: `cargo test -p minifactory-model schedule` gives 12 passed, 0 failed.
- The CLI still builds and its `run::` tests pass: `cargo test -p minifactory-cli --bin minifactory run::` gives 39 passed. The workspace clippy and full suite are left to the CI, as the project method says.

Files that were outside the mission's touches, now added to them by the coordinator because the CI check requires it: `crates/minifactory-cli/src/main.rs` (drops `mod next_step` and a leftover `expect(dead_code)` that had sat on it), `crates/minifactory-cli/src/run.rs` (re-export of `Turn` and `turn`, removal of the three held helpers) and `crates/minifactory-cli/src/run/tests.rs` (one import). Without them the CLI does not build, since `turn` moved with `next_step`.

Hits of `git grep -n "next_step" crates/` after the move: `crates/minifactory-model/src/schedule.rs` (the function and its doc), `crates/minifactory-model/src/schedule/tests.rs` (its tests), and `crates/minifactory-model/src/progress.rs` (the unrelated `Snapshot::next_step`).

`cargo fmt` was run on both crates. Clippy and the workspace suite are left to the CI, as the project's method says.
