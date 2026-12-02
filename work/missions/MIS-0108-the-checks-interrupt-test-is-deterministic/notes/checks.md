# Final checks (DEC-0063)

Commit e092c34 (code); the commits after it only add files under this mission folder. CARGO_TARGET_DIR outside the repository. Machine shared with two other coders' builds (load average 9 to 13).

| command | result | wall time |
|---|---|---|
| `cargo fmt --all --check` | passed | seconds |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed | 7 s (after earlier checks) |
| `cargo test --workspace --no-fail-fast` | passed, exit 0 | 538 s |

Per binary of the test run:

| binary | passed | failed | ignored |
|---|---|---|---|
| minifactory (unit) | 623 | 0 | 0 |
| cli | 985 | 0 | 1 |
| minifactory_model (unit) | 702 | 0 | 0 |
| minifactory_store (unit) | 0 | 0 | 0 |
| store | 419 | 0 | 0 |
| doc-tests model, store | 0, 1 | 0 | 0 |
| one more binary (last line of the log) | 2 | 0 | 0 |
