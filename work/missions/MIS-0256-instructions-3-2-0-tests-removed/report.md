# Report

Complete: 5 of 5 checklist lines covered; fmt passes and the tests of `minifactory-cli` named below pass; clippy and the workspace suite are left to CI (project method).

## What was built

Milestone 1: the instructions are version 4.1.0, not 3.2.0: main moved to 4.0.0 (reviewer rule) while this mission waited, so the entry is a minor bump above it. `instructions/VERSION` and the changelog say 4.1.0, and `report-format.md` gains item 7 "Tests removed" before Dependencies, with the rule of the check. The later items are renumbered.

## Checklist

| Line | Test or command | Evidence |
|---|---|---|
| VERSION and changelog order | `tests/instructions_version.rs` `the_version_is_4_1_0_and_its_changelog_entry_stands_above_4_0_0` | fails at the tests commit, passes after |
| Entry shape | changelog in the diff | sentence, Added, Expected effect, Measure |
| Report format section | `the_report_format_names_the_tests_removed_section_before_dependencies` | pass |
| fmt, tests | `cargo fmt`, `cargo test -p minifactory-cli` instructions tests | pass; clippy left to CI |
| This report | this table | |

## Tests removed

- `instructions::tests::the_author_reads_notes_and_the_changelog_opens_with_the_major_version` (renamed `the_author_reads_notes`): its version and changelog order assertions moved to `tests/instructions_version.rs`, which pins only the current version and the order of the newest entry, so a later bump no longer edits a code file. The older history order checks are dropped as they asserted a fixed past.

## Dependencies

None.

## Decisions where the mission left room

The mission put the test in `instructions.rs`, which `check mission` classes as code, so no test could precede the code. With the coordinator's agreement the touches gain `crates/minifactory-cli/tests/instructions_version.rs` and the test lives there. The version is 4.1.0 for the same reason as above.
