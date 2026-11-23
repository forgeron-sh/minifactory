# MIS-0001 review

Reviewer: fresh agent, branch `claude/mis-0001-review` (code of `claude/mis-0001-model`), HEAD `f3c7251`.

## Verdict

**valid.** Every checklist line is true and covered by a test I read. No finding blocks. Findings 1 to 9 are improvements for a later mission or the notebook.

## Commands, run by me on the final code

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0, no diff |
| `cargo clippy -p minifactory-model --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test -p minifactory-model` | exit 0, 58 passed, 0 failed, 0 ignored; doc tests 0 |

## Checklist

| Checklist line | Covering test (`crates/minifactory-model/src/...`) |
| --- | --- |
| Every identifier round-trips through text | `id/tests.rs`: `mission_id_round_trips`, `decision_id_round_trips`, `drive_id_round_trips_and_refuses_bad_text`, `identifiers_refuse_wrong_prefix_and_shapes`. `role/tests.rs`: `every_role_round_trips`. `drive/tests.rs`: `field_values_round_trip_through_text`. `progress/tests.rs`: `item_ids_hashes_and_steps_round_trip`. `entity/tests.rs`: `decision_status_round_trips`. |
| A reader role cannot write, a writer can, a role absent from `readers` cannot read when `readers` is set | `drive/tests.rs`: `a_writer_can_write_and_a_reader_cannot`, `a_role_absent_from_set_readers_cannot_read`, `a_new_drive_has_no_writer_and_everyone_reads`, `the_two_human_forms_are_checked_separately`, `the_mission_drive_follows_dec_0004`. |
| The notebook is a plain drive value, no code path names it | `drive/tests.rs`: `the_notebook_is_a_plain_drive_value` and `no_library_source_names_the_notebook`. I also ran `grep -rni notebook crates/minifactory-model`: matches only in `drive/tests.rs` and one string in `id/tests.rs`. None in a library source. |
| "Implementation done" before "tests written" refused | `implementation_before_tests_is_refused`, asserts `OutOfOrder { got: ImplementationDone, expected: TestsWritten }` and the text contains "tests written". |
| A second open milestone refused | `a_second_open_milestone_is_refused` (expects `TestsWritten`), `starting_the_next_milestone_before_the_close_is_refused` (expects `MilestoneDone`). |
| A skipped close refused | `closing_without_tests_is_refused`, `closing_without_the_implementation_is_refused`, `starting_the_next_milestone_before_the_close_is_refused`. |
| A round closed with an untreated item refused | `a_round_closed_with_an_untreated_item_is_refused` (`UntreatedItem F2`), `a_round_closed_with_an_item_in_progress_is_refused`. |
| The refusal names the expected step | The `expected` field is asserted in every refusal test above; `refusals_read_as_one_line_naming_the_expected_step` checks the text. |
| Test hash recorded at "tests written" is part of the state | `the_test_hash_is_kept_so_a_later_change_is_detected` (read after the milestone is Done, compares equal and different), `there_is_no_test_hash_before_tests_are_written`, `the_tree_hash_is_kept_with_the_implementation`. |
| No I/O, no unwrap, panic or unchecked index outside tests, exhaustive matches | No test can prove it. I checked by reading all six sources and by grep (see points e below). Workspace lints `unwrap_used`, `panic`, `indexing_slicing`, `allow_attributes` are `deny` and clippy passes. |
| Clippy passes | Run, exit 0. |
| (milestone 3) A mission with a problem item after the third round is representable | `a_problem_item_after_the_third_round_is_representable`, plus `no_problem_before_the_third_round_is_closed`, `a_fourth_round_is_refused`. |

## Specific points

- **a. Notebook.** True. No library source contains the word. See finding 4 on the weakness of the scanning test.
- **b. Access.** True. `drive.rs:117-126`: `may_read` is `true` for `Everyone`, else membership in `Only`; `may_write` is membership in `writers`, default empty. Tests above cover both directions.
- **c. Refusals.** All four are refused and name the expected step (`progress.rs:444-465`, `469-500`, `612-621`). One refusal path is untested, see finding 3.
- **d. Test hash kept.** True. The hash is a field of `WorkItem` (`progress.rs:308`), set at `TestsWritten` (`:416`) and never cleared. `MilestoneDone` only changes `state` (`:424-425`).
- **e. Code rules.** No `std::fs`, `io`, `net`, `process` or `env` in `src`. No `unwrap`, `expect`, `panic!`, `todo!`, `let _ =` or `#[allow]` in library code (grep over `src` minus `tests.rs`). No indexing. No `_ =>` arm. `drive.rs:46` has an `other =>` binding arm on `&str`, which is not an enum of this project. Matches on `Role`, `HumanForm`, `Readers`, `WorkState`, `Step`, `DecisionStatus` list every variant. The two `unwrap_or(u8::MAX)` calls (`progress.rs:523`, `629`) are saturating conversions, not panics.
- **f. Dependencies.** One: `thiserror` (already declared in the workspace), with a one-line reason in `Cargo.toml`. `Cargo.lock` adds thiserror and its proc-macro dependencies, all MIT or Apache-2.0. No copyleft.
- **g. Touches.** `git diff 35d3168 HEAD --name-only` outside `crates/minifactory-model/`: `Cargo.lock` (allowed) and this mission's `report.md` (the required deliverable). Nothing else, no decision edited.

## History

Order is correct in each milestone: tests commit, then code commit (`efce3c0` then `ba71a6e`, `ace6258` then `47e2228`, `4ba7634` then `5f25735`).

**Milestone 3 "adjusts its state assertions": corrected, not weakened.** The diff of `progress/tests.rs` in `5f25735` is rustfmt reflow plus two real changes:

- `a_milestone_goes_through_its_four_steps` line 109: `WorkState::TestsWritten { tests: hash("aa") }` became `WorkState::TestsWritten`.
- Same test, line 112: `WorkState::ImplementationDone { tests: hash("aa"), tree: hash("bb") }` became `WorkState::ImplementationDone`.

The hashes moved from the state variants to fields of `WorkItem`, so the variants no longer carry data. The information is still asserted: `the_test_hash_is_kept_so_a_later_change_is_detected` and `the_tree_hash_is_kept_with_the_implementation` check both values. The only loss is that the test hash is not read between "tests written" and the close in that test (finding 2). No test was removed and no refusal assertion was changed. The milestone 1 code commit changes test files only by rustfmt (checked line by line). The milestone 2 and 3 code commits add `pub(crate)` on `IdError::new`, exports, and a one-line stub for `progress.rs`.

## Findings

1. **Non blocking. `ItemId` accepts `.` and `..`** (`progress.rs:36-54`). DEC-0004 imposes the layout `milestones/<id>/` and `fixes/<round>/` in the drive folder. Once the CLI turns an item id into a path, `..` escapes the folder. Reject ids made only of dots, or drop `.` from the alphabet, before the CLI mission.
2. **Non blocking. The test hash is not asserted in flight.** `a_milestone_goes_through_its_four_steps` (`progress/tests.rs:103-117`) no longer checks the hash between steps. Add `assert_eq!(progress.tests_hash(&item("J1")), Some(&hash("aa")))` after the tests-written step.
3. **Non blocking. Untested refusal path.** `finish_item` returns `WrongItem` when another item is started (`progress.rs:593-599`). No test declares `ItemDone` on a pending item while another is in progress.
4. **Non blocking. The notebook scan lists its sources by hand** (`drive/tests.rs:116-123`). A new `.rs` file escapes it. It is acceptable now, since the grep is clean, but it does not enforce the rule on future modules.
5. **Non blocking. Unreachable branch with a misleading name** (`progress.rs:482-484`): `open` was selected because its next step is `Some`, so `NothingToReview` cannot occur there. Replace with a restructure that carries the step out of the search.
6. **Non blocking. A writer need not be a reader.** A drive with `readers = Only([Reviewer])` and `writers = [Coder]` lets the coder write but not read (`drive.rs:117-130`). DEC-0004 is silent. Decide in the CLI mission whether a human validating the mission should reject it.
7. **Non blocking. Skipped milestones are invisible.** J1 then J3 is accepted, since the plan is not modelled (the report says so). The mission checklist does not ask for it.
8. **Non blocking. No event ends the flow on a valid verdict**, and no event records a reviewer verdict. `ProblemDeclared` is the only terminal event after round 3. The report lists this under "Not done". The next mission needs it.
9. **Non blocking. Small API nits.** `Timestamp` and `Round` are not re-exported at the crate root though `Event` and `Progress::rounds` expose them (`lib.rs:10-17`). The refusal for a second open milestone reads "J1: cannot declare milestone started, expected tests written" and does not name the rejected J2.

## Notebook candidates

- An id that will become a folder name must exclude `.` and `..`. Check every id alphabet against the layout that will use it.
- A model type that moves data from enum variants to fields can silently drop an in-flight assertion; keep one assertion per intermediate state when you correct tests in a code commit.
- A test that scans sources for a forbidden word needs its file list generated or checked against the directory, or it stops protecting new modules.
