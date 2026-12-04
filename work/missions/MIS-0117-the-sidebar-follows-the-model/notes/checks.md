# MIS-0117 checks (DEC-0093)

Worktree branch `mis-0117`, code at 43410fd, then df60ae5 (tests only: the `,` page and help assertions, and the running-steward test). Every cargo command ran with `CARGO_TARGET_DIR` set to the scratchpad's `target-0117` and at most 2 test threads, because MIS-0116 builds in parallel.

## Full run at 43410fd

`cargo test --workspace --no-fail-fast -- --test-threads=2`, wall time 9m46s, no failure.

| binary | passed | failed | ignored |
|---|---|---|---|
| minifactory (bin, src unit tests) | 736 | 0 | 0 |
| tests/cli | 1039 | 0 | 1 |
| minifactory-model | 724 | 0 | 0 |
| minifactory-store (lib) | 0 | 0 | 0 |
| minifactory-store tests/store | 425 | 0 | 0 |
| doctests | 1, 1 and 2 | 0 | 0 |

`cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings`: clean.

## After df60ae5

- `cargo clippy -p minifactory-cli --all-targets -- -D warnings`: clean.
- `cargo test -p minifactory-cli --bin minifactory -- --test-threads=2 view::ledger_draw view::place`: 31 passed, 0 failed.

df60ae5 changes two test files only, so the other binaries are as in the full run.

## Searches

- `git grep -n "NEEDS YOU\|four sections" -- crates/minifactory-cli/src/view crates/minifactory-cli/src/view.rs`: no hit.
- `git grep -n "Notebooks\|notes::notebook" -- crates/minifactory-cli/src docs/getting-started.md`: no hit.
- `git grep -n -i "read-only" -- crates/minifactory-cli/src/view.rs`: no hit.
- `git diff 26a4ce9 --stat` over `tests/cli`, `src/overview` and `src/status.rs`: empty, so those tests are unmodified.
