# Checks, MIS-0116

Commit: b39f571 (milestone 4 code; nothing after it changes code).

Commands, with `CARGO_TARGET_DIR` set and `--test-threads=2` (another coder builds in parallel):
1. `cargo fmt --all -- --check`: exit 0.
2. `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
3. `cargo test --workspace --no-fail-fast -- --test-threads=2`: exit 0.

| Test binary | Passed | Failed | Ignored |
|---|---|---|---|
| minifactory-cli unit (src/main.rs) | 714 | 0 | 0 |
| minifactory-cli `tests/cli` | 1050 | 0 | 1 |
| minifactory-model unit | 724 | 0 | 0 |
| minifactory-store unit | 0 | 0 | 0 |
| minifactory-store `tests/store` | 425 | 0 | 0 |
| doc tests (3 crates) | 1, 1, 2 | 0 | 0 |

Wall time of clippy and the test run: 606 s (the CLI binary 353 s at 2 threads).
No flaky failure; nothing rerun.
