# Checks, MIS-0092

Commit: 726c6b4 (final code commit; the commit after it adds only this folder's notes and report).

Commands, with CARGO_TARGET_DIR outside the repository:
- `cargo fmt --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo test --workspace --no-fail-fast`: passed, 414 s wall.

Counts (passed / failed / ignored):
- minifactory (bin unit tests): 686 / 0 / 0
- cli (tests/cli): 1014 / 0 / 1
- minifactory_model (lib): 721 / 0 / 0
- minifactory_store (lib): 0 / 0 / 0
- store (tests/store): 425 / 0 / 0
- doc tests: 1, 1, 2 passed

No failure, so no rerun. The machine was shared with MIS-0113 during the run.

End-to-end steward tests alone (tests/cli/orchestrate_steward.rs), seconds: no-session 2.0, refused file 2.3, running steward 1.0, exit 7 3.3, queue empty 1.3, interrupt 3.0, three missions 3.5, timeout 1.3, every 1 with JSON 3.1, no table 6.1 (builds four fixtures). All under 10 s.
