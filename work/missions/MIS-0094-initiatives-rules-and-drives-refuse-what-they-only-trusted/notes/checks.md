# Checks, commit 764cd38

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean, 17 s.
- `cargo test --workspace --no-fail-fast`, 5m49s wall (other agents building):
  - minifactory (unit): 662 passed, 0 failed, 0 ignored
  - cli: 997 passed, 0 failed, 1 ignored
  - minifactory_model (lib): 706 passed, 0 failed
  - minifactory_store (lib): 0; store: 425 passed, 0 failed
  - doc-tests: model 1 passed (the `Rule` compile_fail), store 1 passed; one more binary 2 passed
- No unexpected failure, nothing rerun.
