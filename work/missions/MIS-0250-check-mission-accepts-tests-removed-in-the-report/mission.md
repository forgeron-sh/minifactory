+++
id = "MIS-0250"
title = "Check: `check mission` accepts a removed test that the report's section \"Tests removed\" names with its justification, and still fails on any other removed test"
status = "draft"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0085", "DEC-0086", "DEC-0094"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0085-no-lanes-the-review-reads-the-diff-and-the-checks-run-the-code.md",
  "work/decisions/DEC-0094-the-author-lists-the-tests-a-mission-makes-false.md",
  "crates/minifactory-model/src/mission_check.rs",
  "crates/minifactory-cli/src/check.rs",
]
touches = [
  "crates/minifactory-model/src/mission_check.rs",
  "crates/minifactory-model/src/mission_check/**",
  "crates/minifactory-cli/src/check.rs",
  "crates/minifactory-cli/tests/**",
  ".claude/skills/implement-mission/SKILL.md",
  ".claude/skills/write-mission/SKILL.md",
  "crates/minifactory-cli/instructions/**",
]
drives = []
+++

## Objective

`minifactory check mission <MIS-ID>` fails when a test function is removed in the mission's diff (MIS-0124). A mission that retires a behaviour on purpose, such as MIS-0147 removing the git-refs state or MIS-0240 removing four note kinds, must remove the tests of that behaviour, and had to dodge the check by naming its branch without `mis-NNNN`. After this mission the coder lists each intentionally removed test in a section "Tests removed" of the mission's `report.md`, one line per test with the test's name and why it goes, and the check accepts a removed test that such a line names with a justification. A removed test that no line names still fails, so the check keeps catching tests removed by accident.

## Scope

**Out of scope.**
- Tests that are ignored or newly `#[ignore]`d: they still fail the check, listed or not.
- Judging whether a justification is good: the reviewer does that (DEC-0085); the check only requires that one exists.
- The rule on files outside `touches`, on milestone order and on dependencies: unchanged.

**Accepted risks.**
- A coder can list any test with a vague reason. Accepted: the report is read by the reviewer, and the list is in the diff.

**Review focus.**
- A test that is listed in the section but not removed passing silently, or hiding another test with the same name elsewhere: milestone 1.
- A name that only contains the listed name as part of a longer identifier being accepted: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The section and the rule.** The model reads the report's section whose heading says "tests removed" (case-insensitive, any heading level, up to the next heading of the same level or above, as `dependency_section` does for dependencies). A line of the section accepts one removed test when it names the test as a whole word, as the dependency check names a package, and holds at least one more word after the name that is not the name itself. `TestRemoved` is reported for each removed test no line accepts, and its message tells the coder to list it under "Tests removed". The CLI passes the report to the rule, as it already does for dependencies.
2. **The instructions.** The coder's skill and the reviewer's checklist say where to list a test removed on purpose, and `write-mission` says the mission's Notes name the tests the mission makes false (DEC-0094) so the coder can list them. The instructions version is bumped (DEC-0011).

## Checklist

- [ ] A removed test named on a line of "Tests removed" that also holds a reason is accepted, shown by a model test.
- [ ] A removed test with no line, a line that names it with no other word, or a line under another heading is refused with the "Tests removed" hint, shown by model tests.
- [ ] A listed name that is only part of a longer test name does not accept the removal of the shorter or longer one, shown by a model test.
- [ ] Two removed tests with the same name in two files are accepted only if the section names the test, and both are accepted by one line, shown by a model test.
- [ ] A test that is newly `#[ignore]`d is refused even when the section names it, shown by a model test.
- [ ] `check mission` on a scratch repository with a mission branch that removes one test and lists it in the report exits 0, and without the list exits 1 with the test's name and path on one line, shown by CLI tests.
- [ ] The coder and reviewer instructions name the section, and the instructions version is bumped, shown by a test on the files.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Why `mission_check.rs`: `dependency_section` and `names` already read a report section and match a name as a whole word; reuse them rather than parse twice.
- Why `check.rs`: it already reads `report.md` at HEAD for the dependency check; `MissionCheck.report` carries it.
- Tests made false: none expected. If a test of the "test removed" rule asserts a removal fails with no report at all, it still holds.
- Stop if the existing parser cannot tell a heading at another level from a line of the section; say so in the report.
