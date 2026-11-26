cargo test -p minifactory-cli --bin minifactory orchestrate: 25 passed (6 new)
cargo test -p minifactory-cli --test cli orchestrate: 16 passed (1 new), five runs in a row
cargo fmt --all; cargo clippy --workspace --all-targets -- -D warnings: clean
cargo test --workspace: 142 + 324 (1 ignored, not mine) + 237 + 185 + 3 passed, 0 failed
