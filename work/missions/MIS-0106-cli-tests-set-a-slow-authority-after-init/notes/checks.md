# Final checks, MIS-0106

Code commit checked: 31fce76 (tree clean; this file and the report come after it). Machine shared with two other coders, root, 4 cores.

| command | result | wall |
|---|---|---|
| `cargo fmt --check` | passed | 1.4 s |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed | 62 s |
| `cargo test --workspace --no-fail-fast` | one failure, see below | 10 m 23 s |

Per binary of the workspace test run:

| binary | passed | failed | ignored | time |
|---|---|---|---|---|
| minifactory (unit) | 623 | 0 | 0 | 205.5 s |
| cli (tests/cli) | 984 | 1 | 1 | 264.2 s |
| minifactory_model (unit) | 702 | 0 | 0 | 0.05 s |
| minifactory_store (unit) | 0 | 0 | 0 | 0 s |
| store (tests/store) | 419 | 0 | 0 | 98.0 s |
| doc tests (three crates) | 0, 1, 2 | 0 | 0 | 0.35 s |

Failure: `run::a_run_stopped_right_after_its_end_has_already_kept_the_log` (run.rs:2214, `left: None`, expected the bytes of "outputt\n"), open in NB-0268 as having flaked once under load. It is not the NB-0304 test and the mission touches nothing near it. Rerun alone once on the same binary: passed, 4.36 s.
