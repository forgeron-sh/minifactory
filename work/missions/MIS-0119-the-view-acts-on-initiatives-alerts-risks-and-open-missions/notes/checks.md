# Checks (DEC-0063)

Commit: 73b48f0 (code last changed at the milestone 2 code commit; later commits only add tests).

Commands, with CARGO_TARGET_DIR outside the repository and at most 2 test threads:
- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0, 32s.
- `cargo test --workspace --no-fail-fast -- --test-threads=2`: 691s.

Counts per test binary:
- minifactory (unit, src/main.rs): 804 passed, 0 failed, 0 ignored, 254s.
- tests/cli: 1049 passed, 1 failed, 1 ignored, 356s.
- minifactory_model: 724 passed. minifactory_store unit: 0. tests/store: 425 passed (48s). Doc/other: 1, 1, 2 passed.

The one failure: `common::deadline_tests::a_child_that_never_ends_is_killed_with_its_group_and_its_output_is_in_the_panic`
(tests/cli/common.rs:846, "no end within 1s"), a 1 second deadline of the harness missed under load.
Rerun alone: `cargo test -p minifactory-cli --test cli -- deadline_tests`: 3 passed. It is not in this diff.

Targeted runs while working:
- `view::act_tests` after milestone 1 code: 27 passed. `tests/cli` initiatives, notes, abandon: unchanged and passing (run before milestone 2).
- `view::` after milestone 2 code: 378 passed (191s).
- `view::act_tests` at the end: 38 passed.

Old-code run (milestone 3 tests against the app.rs of the milestone 2 tests commit, 840eb29): 13 of the
39 act_tests fail there, among them the five milestone 3 tests (each_new_act_asks_first..., y_carries_each...,
a_record_that_moved..., an_agent_role_is_refused_by_every_gate..., and the key tests). Two tests pass on old code by
design, as guards: a_done_mission_whose_merge_is_to_do_is_held_and_not_abandoned and
read_only_and_a_project_opened_from_the_selector_bind_none_of_the_new_keys.
