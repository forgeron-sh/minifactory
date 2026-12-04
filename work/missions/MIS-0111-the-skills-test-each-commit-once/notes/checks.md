# Final checks

Commit: 3294090 (the commit after it adds only this file).

| Command | Result | Wall time |
|---|---|---|
| `cargo fmt --check` | passed | under 5 s |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed | 38 s |
| `cargo test --workspace --no-fail-fast` | passed | 412 s |

Counts of the test run (passed / failed / ignored):

- `minifactory-cli` unit tests (`src/main.rs`): 623 / 0 / 0
- `minifactory-cli` `tests/cli`: 985 / 0 / 1
- `minifactory-model` unit tests: 702 / 0 / 0
- `minifactory-store` unit tests: 0 / 0 / 0
- `minifactory-store` `tests/store`: 422 / 0 / 0
- doc-tests: `minifactory-model` 0 / 0 / 0, `minifactory-store` 1 / 0 / 0, last doc-test binary 2 / 0 / 0

No test failed, so no flaky test (NB-0304, NB-0268) was rerun. The machine was shared with other builds, so wall times are upper bounds.

Before the skill edits, `cargo test -p minifactory-cli --bin minifactory instructions::` failed on the version test at the tests commit e9e05b1 (expected) and passed 17 / 0 / 0 at 3294090.
