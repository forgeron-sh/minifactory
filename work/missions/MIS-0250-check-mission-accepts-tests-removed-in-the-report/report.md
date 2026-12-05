# Report

Blocked on one line: the version bump of the instructions (milestone 2) needs files outside `touches`; everything else is covered. fmt and the tests of `minifactory-model` (mission_check, 21 passed) and of `minifactory-cli` (check_mission and instructions, 19 passed) pass.

## What was built

Milestone 1: `mission_check.rs` generalises `dependency_section` into `section(report, title)` and reads the report section whose heading holds "tests removed". `gives_reason` accepts a removed test when a line of that section names it as a whole word and holds another word after it that is not the name. `TestRemoved` now tells the coder to list the test under "Tests removed". An ignored test is never accepted. The CLI already passed the report to the check, so `check.rs` is unchanged.

Milestone 2: the coder and reviewer instructions, `implement-mission` and `write-mission` name the section.

## Checklist

| Line | Test | Evidence |
|---|---|---|
| Listed with a reason is accepted | model `a_removed_test_the_report_lists_with_a_reason_is_accepted` | pass |
| No line, bare name, name repeated, other heading refused with the hint | model `a_removed_test_with_no_usable_line_is_refused_with_the_hint` | pass |
| Part of a longer name accepts nothing | model `a_listed_name_that_is_part_of_a_longer_test_name_accepts_nothing` | pass |
| Same name in two files, one line | model `one_line_accepts_a_removed_test_of_the_same_name_in_two_files` | pass |
| Newly ignored refused even when listed | model `a_newly_ignored_test_is_refused_even_when_listed` | pass |
| Scratch repository exits 0 with the list, 1 without | CLI `a_removed_test_the_report_lists_with_a_reason_passes`, `a_removed_or_ignored_test_is_named` | pass |
| Instructions name the section | CLI `the_coder_and_the_reviewer_name_the_tests_removed_section` | pass |
| Instructions version bumped | not done | see below |
| clippy and workspace tests | left to CI (project method) | |

## Tests removed

None.

## Dependencies

None.

## Decisions where the mission left room

The existing CLI test `a_removed_or_ignored_test_is_named` asserted the old message text; its expected line now carries the new hint. No assertion weakened.

## Not done, and why

The version bump (DEC-0011) touches `instructions/VERSION`, `instructions/CHANGELOG.md` and the pinned version in `crates/minifactory-cli/src/instructions.rs`, none of which is in `touches`. `references/report-format.md`, which would also name the section, is outside `touches` too. Stopped per CLAUDE.md. A follow-up should add those four files to a mission's touches and bump to 3.2.0.
