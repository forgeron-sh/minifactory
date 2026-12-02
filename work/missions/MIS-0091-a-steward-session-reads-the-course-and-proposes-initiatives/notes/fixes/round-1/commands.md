Run with CARGO_TARGET_DIR set to the scratchpad target.

- `cargo test -p minifactory-store --test store sessions::` : 23 passed.
- `cargo test -p minifactory-cli --test cli steward::` : 31 passed.
- `cargo test -p minifactory-model` : 702 passed.
- `cargo test --workspace` : all pass but `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` (flaky, see fix-round-1.md).
- `cargo fmt --all --check` : clean. `cargo clippy --workspace --all-targets -- -D warnings` : clean.
