stress (scratch script, 6 parallel copies of the interrupt test, signals to the group, INT/TERM/HUP per run):
  at ea0a78d code with the new test: 16 failures of 36 runs
  at the fix: 0 failures of 72 runs
cargo test -p minifactory-cli --test cli orchestrate, five runs: 16 passed each
cargo fmt --all; cargo clippy --workspace --all-targets -- -D warnings: clean
cargo test --workspace: 142 + 324 (1 ignored, not mine) + 237 + 185 + 3 passed, 0 failed
