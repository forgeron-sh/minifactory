# MIS-0122 checks (DEC-0093)

Worktree branch `mis-0122`, code at d9bedb4 (milestone 4 code; the four milestones' tests and code precede it, and the files after it are this mission's notes and report only). Every cargo command ran with `CARGO_TARGET_DIR` set to the scratchpad's `target-0122` and at most 2 test threads, because MIS-0118 and MIS-0120 build in parallel.

## Full run at d9bedb4

`cargo test --workspace --no-fail-fast -- --test-threads 2`, wall time 10m53s (653 s), no failure.

| binary | passed | failed | ignored |
|---|---|---|---|
| minifactory (bin, src unit tests) | 790 | 0 | 0 |
| tests/cli | 1050 | 0 | 1 |
| minifactory-model | 724 | 0 | 0 |
| minifactory-store (lib) | 0 | 0 | 0 |
| minifactory-store tests/store | 440 | 0 | 0 |
| doctests | 1, 1 and 2 | 0 | 0 |

`cargo fmt --all` left no change; `cargo clippy --workspace --all-targets -- -D warnings`: clean.

## Unchanged outputs

`git diff 7150e63 --stat -- crates/minifactory-cli/tests` is empty: `tests/cli/run.rs`, `rules.rs`, `init.rs` and `sync.rs` are unmodified and pass in the run above (tests/cli: 1050 passed).

## Searches

`git grep -n "from_key\|Page::ALL\|Questions\"" -- crates/minifactory-cli/src/view` gives 27 hits; the ones whose test changed are listed in `report.md`.

## Full run at 59db2a9 (fix round 1)

`cargo test --workspace --no-fail-fast -- --test-threads 2`, wall time 617 s, no failure (a first attempt under a 595 s timeout was cut during tests/cli and is not counted).

| binary | passed | failed | ignored |
|---|---|---|---|
| minifactory (bin, src unit tests) | 793 | 0 | 0 |
| tests/cli | 1050 | 0 | 1 |
| minifactory-model | 724 | 0 | 0 |
| minifactory-store (lib) | 0 | 0 | 0 |
| minifactory-store tests/store | 440 | 0 | 0 |
| doctests | 1, 1 and 2 | 0 | 0 |

`cargo fmt --all` left no change; `cargo clippy --workspace --all-targets -- -D warnings`: clean. `crates/minifactory-cli/tests` still has no diff against 7150e63.
