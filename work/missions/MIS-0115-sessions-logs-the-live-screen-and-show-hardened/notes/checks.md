# Checks on 9a126f4

Commit: 9a126f4 (final code commit). Later commits change only this folder.

| command | result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace --no-fail-fast` | exit 0, wall 325 s |

Counts per test binary:

| binary | passed | failed | ignored |
| --- | --- | --- | --- |
| minifactory-cli unit (src/main.rs) | 706 | 0 | 0 |
| minifactory-cli tests/cli | 1039 | 0 | 1 |
| minifactory-model unit | 724 | 0 | 0 |
| minifactory-store unit | 0 | 0 | 0 |
| minifactory-store tests/store | 425 | 0 | 0 |
| doc-tests (model 1, store 1, one more 2) | 4 | 0 | 0 |

No test failed, so no rerun was needed. Environment: the sandbox has no `/usr/bin/time`, so
the wall time is from `date`.
