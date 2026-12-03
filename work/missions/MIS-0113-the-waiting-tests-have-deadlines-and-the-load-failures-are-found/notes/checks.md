# Checks, MIS-0113

Commit: 88c1798 (the commits after it change only this file and report.md).

- `cargo fmt --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo test --workspace --no-fail-fast`: passed, wall time 411 s. Load average at start 8.06 (another agent building at the same time).
  - minifactory unit tests: 682 passed, 0 failed, 0 ignored
  - cli: 992 passed, 0 failed, 1 ignored
  - minifactory-model: 702 passed
  - minifactory-store: 0 unit, 422 in `tests/store`
  - doc tests: 0 + 1 + 2 passed
- NB-0213 test alone, `--report-time`: 11.256 s.
