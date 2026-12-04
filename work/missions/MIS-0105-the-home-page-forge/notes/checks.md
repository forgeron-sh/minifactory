# Checks on 6a00a31

Commit: 6a00a31 (the commits after it change only this folder).
Environment: CARGO_TARGET_DIR outside the worktree, another agent building at the same time.

| Command | Result |
| --- | --- |
| cargo fmt --all -- --check | no output, passes |
| cargo clippy --workspace --all-targets -- -D warnings | passes, no warning |
| cargo test --workspace --no-fail-fast | all pass; wall time 6m14s |

Test binaries: minifactory (unit) 680 passed 0 failed 0 ignored; cli integration 988 passed 0 failed 1 ignored; model 702 passed; store unit 0; store integration 422 passed; doc tests 0 and 1 and 2 passed.
No test failed, so no rerun.
