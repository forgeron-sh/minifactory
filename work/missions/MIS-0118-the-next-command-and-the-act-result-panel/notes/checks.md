# Checks (DEC-0093)

Commit: bf4ad7e (the code is that of the last commit; this folder is added after it).
Environment: `CARGO_TARGET_DIR` outside the repository, `--test-threads=2`. Wall time of the three commands: 616 s.

| Command | Result |
|---|---|
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --no-fail-fast -- --test-threads=2` | exit 0 |

Test binaries of the last command (passed / failed / ignored, time):

| Binary | Passed | Failed | Ignored | Time |
|---|---|---|---|---|
| `minifactory` (unit, `src/main.rs`) | 766 | 0 | 0 | 164 s |
| `cli` (`tests/cli/main.rs`) | 1050 | 0 | 1 | 354 s |
| `minifactory_model` (lib) | 724 | 0 | 0 | 0.1 s |
| `minifactory_store` (lib) | 0 | 0 | 0 | 0 s |
| `store` (`tests/store/main.rs`) | 425 | 0 | 0 | 68 s |
| doc-tests `minifactory_model`, `minifactory_store` | 1 + 1 | 0 | 0 | |

`tests/cli/status.rs` is unchanged (`git diff 7150e63 HEAD -- crates/minifactory-cli/tests` is empty) and passes.

Other checks:
- `git grep -n 'minifactory run' -- crates/minifactory-cli/src/status.rs crates/minifactory-cli/src/view ':!*tests.rs'` gives one hit: `status.rs:95`, in `next_command`.
- Milestone 3 tests on the code of milestone 2 (the five source files of the milestone put back): 8 of 23 selected fail (six of the new `act_tests` tests, `shell_tests::the_mission_acts_...` and `ticket_tests::acts_from_...`), 15 pass.
