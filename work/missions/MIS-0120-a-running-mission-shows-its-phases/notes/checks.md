# Checks, MIS-0120

Commit: 23ba616 (last code commit; later commits only add files under this mission folder)

| Command | Result | Wall time |
| --- | --- | --- |
| `cargo fmt --all -- --check` | clean | 1s |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean | 19s |
| `cargo test --workspace --no-fail-fast -- --test-threads=2` | all pass | 578s |

Test binaries of the last command (passed, failed, ignored):

- minifactory unit tests (`src/main.rs`): 737, 0, 0
- cli (`tests/cli/main.rs`, includes `run_screen.rs`): 1050, 0, 1
- minifactory_model (lib): 724, 0, 0
- minifactory_store (lib): 0, 0, 0
- store (`tests/store/main.rs`): 425, 0, 0
- doc-tests: model 1, store 1, 0 failed

No test failed; none was rerun. CARGO_TARGET_DIR was the scratchpad `target-0120`.
