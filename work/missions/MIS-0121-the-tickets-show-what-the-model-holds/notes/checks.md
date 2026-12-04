# Checks, MIS-0121

Commit: f506262 (code of milestone 4; this file and report.md are committed after it and change no code).

Commands, run once in this order with CARGO_TARGET_DIR outside the repository:

1. `cargo fmt --all --check`: exit 0.
2. `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
3. `cargo test --workspace --no-fail-fast -- --test-threads=2`: exit 0.

| Test binary | Passed | Failed | Ignored |
| --- | --- | --- | --- |
| minifactory (unit, src/main.rs) | 813 | 0 | 0 |
| cli (tests/cli) | 1050 | 0 | 1 |
| minifactory_model (unit) | 724 | 0 | 0 |
| minifactory_store (unit) | 0 | 0 | 0 |
| store (tests/store) | 425 | 0 | 0 |
| doc tests (three binaries) | 4 | 0 | 0 |

Wall time of the three commands: 723 seconds.
Narrow runs during the work (view::ticket, ticket_facts) are not recorded here.
