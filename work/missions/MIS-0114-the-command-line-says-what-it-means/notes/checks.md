# Checks, MIS-0114

Commit: 0b3822d (the final code commit; the commits after it change only this folder).

Commands, in order, each on that commit, with `CARGO_TARGET_DIR` set outside the repository:
- `cargo fmt --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo test --workspace --no-fail-fast`: passed, 303 s wall.

| binary | passed | failed | ignored |
|---|---|---|---|
| minifactory (unit, src/main.rs) | 687 | 0 | 0 |
| cli (tests/cli) | 1021 | 0 | 1 |
| minifactory-model (unit) | 721 | 0 | 0 |
| minifactory-store (unit) | 0 | 0 | 0 |
| store (tests/store) | 425 | 0 | 0 |
| doc and other small binaries | 1, 1, 2 | 0 | 0 |

An earlier full run on 11c72e6 failed 17 `cli` tests (13 from the stand-in agent's `git commit` with nothing new, 4 from exit 2 for a malformed identifier in `run.rs`, `run_missions.rs` and `notes.rs`); they were fixed in 0b3822d and the 53 passed alone before the run above. No flaky test was met; the machine load was 2 to 8.
