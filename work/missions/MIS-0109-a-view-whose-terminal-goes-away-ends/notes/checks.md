# Final checks, MIS-0109

Commit: 98c423b (code); only notes and report were added after it.

| Command | Result | Wall time |
|---|---|---|
| `cargo fmt --check` | passed | 1 s |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed, no warning | 43 s |
| `cargo test --workspace --no-fail-fast` | passed, nothing failed | 10 min 22 s (machine at load 15) |

Test binaries of the last command:

| Binary | Passed | Failed | Ignored |
|---|---|---|---|
| minifactory (unit) | 626 | 0 | 0 |
| cli | 988 | 0 | 1 |
| minifactory-model (unit) | 702 | 0 | 0 |
| minifactory-store (unit) | 0 | 0 | 0 |
| store | 422 | 0 | 0 |
| remaining binaries and doc tests | 0, 1 and 2 | 0 | 0 |

No flaky test (NB-0304, NB-0268) failed, so none was rerun.

`minifactory view` processes left (`ps` on `target-0109/debug/minifactory view`): 0 before the full run, 0 after it. Before my change, on the tests commit, the two new end-to-end tests that fail there ended with the harness' 5 s kill: 0 left after that run too (the base suite's two leftovers were not reproduced).
