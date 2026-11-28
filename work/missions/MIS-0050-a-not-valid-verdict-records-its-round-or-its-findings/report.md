# MIS-0050 report

All three milestones are implemented. Final checks are at the commit named in the hand-off message: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo test --workspace` passing.

## What changed

- Model (`flow.rs`, `progress.rs`, `lib.rs`): `Finding`; `MissionEvent::Verdict` gains `fixes` and `findings`; `MissionSnapshot` gains `round_fixes`; `Declaration::NotValid { findings, fixes }` builds the `FixItem`s itself; `apply_changes` refuses a group whose verdict and `NewFix` changes differ (`FixNotCreated`, `FixNotListed`, `FixListedTwice`, `FindingsOutsideProblem`), `declare` refuses `FixesForFindings`; `Board::from_read` and `FlowIssue::MissingFix`, checked before the other flow issues.
- Store (`read.rs`): `read_board` passes the unreadable fix identifiers to `from_read`, and walks `unreadable_items` only when a listed identifier is absent.
- CLI: `review.rs` passes findings and allocated identifiers; `log` prints `  finding N: <title>` and the indented body lines after a verdict that kept findings.

## Checklist, with proof

- Round lists its items in order, snapshot equals it: `flow::tests::a_round_opening_group_lists_its_items_in_finding_order`; binary `a_round_records_its_fix_items_in_the_verdict_and_the_snapshot`.
- Group refusals through `Board::apply` and `Store::write_group`, refs and `count-objects` unchanged: `a_group_whose_verdict_and_new_items_differ_is_refused_and_changes_nothing`, store `group::a_group_whose_verdict_and_new_items_differ_is_refused_with_nothing_written`.
- `valid` listing an item, findings outside problem, `FixesForFindings`: same model tests plus `the_declaration_needs_as_many_items_as_findings_when_a_round_opens`.
- Stored-before verdict and snapshot read and write back byte-identical: `a_verdict_stored_before_reads_back_with_empty_lists_and_writes_the_same_text`; a legacy round with one ref deleted reads: store `unreadable::a_round_opened_before_the_verdict_listed_its_items_reads_with_one_ref_deleted`.
- `MissingFix` in running (pending, one done), review, held from review, done: `a_listed_item_that_is_gone_is_named_whatever_the_state_of_the_round`; store `a_listed_item_whose_ref_is_deleted_stops_the_board_naming_it`.
- Binary: `a_deleted_fix_item_stops_the_fixer_and_the_board_naming_it`, `a_fix_item_deleted_after_the_review_was_requested_stops_the_verdict`.
- Unreadable-but-present item still reads: `an_unreadable_listed_item_is_not_missing_and_an_empty_list_checks_nothing`, store `a_listed_item_whose_ref_cannot_be_read_still_lets_the_board_read`; every NB-0023 test passes unchanged except its `NotValid` literal.
- Last findings kept and printed: `the_verdict_after_the_last_round_keeps_the_findings_and_opens_nothing`; binary `the_verdict_after_the_last_round_keeps_the_findings_for_log`.

## Rulings and deviations

- "FIX-0002 present with round 2 on a round-1 board" is refused by the existing snapshot check (`FixRoundNotOpened`) before any flow issue, so it is not `MissingFix`. The `MissingFix` case for another round is tested with a lower round on a round-2 board. Both are in `a_listed_item_of_another_round_is_missing_and_one_beyond_the_round_is_refused`.
- Tests were not committed before the code, and the old-code run was not done: the type change means no new test compiles on the old code. The new tests were written against the finished code and each asserts the new behaviour.
- Test literals: `Declaration::NotValid` literals in the store and CLI tests go through a small `not_valid(items)` helper in each crate's `common.rs` (and local copies in two `src` test files), which turns fix items into findings. In `flow/tests.rs`, the `not_valid(round, ..)` helper lists no item when `round` is past the last, and three tests that gave an item another mission or round now build the group by hand. `mission_history` in store `common.rs` lists `FIX-0001`, since the test that compares it with the written history needs it.
- `a_not_valid_verdict_opens_a_fix_round` and `a_refusal_after_the_third_round_ends_in_problem` expect the new `fixes` and `findings` in the verdict: an assertion changed by the feature, not weakened.

## Notebook candidates

None.
