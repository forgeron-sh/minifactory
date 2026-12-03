# Checks, MIS-0113

Commit: d78bda9 (the commit after it only adds this file and report.md).

- `cargo fmt --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo test --workspace --no-fail-fast`: passed, wall time 393 s, load average at start in `loadfinal`: about 6 (MIS-0094 builds on the machine).
  - minifactory unit tests: 682 passed, 0 failed, 0 ignored
  - cli: 992 passed, 0 failed, 1 ignored
  - minifactory-model: 702 passed
  - minifactory-store: 0 unit, 422 in `tests/store`
  - doc tests: 0 + 1 + 2 passed
- The `pipe` test that failed under load in runs 1 and 3 passed here, with no busy loop (see `load-runs/causes.md`).
- NB-0213 test alone, `--report-time`: 11.256 s.
