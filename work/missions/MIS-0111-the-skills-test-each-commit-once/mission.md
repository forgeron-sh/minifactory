+++
id = "MIS-0111"
title = "Skills 2.2.0: the coder tests each commit in full once and records it, the reviewer reuses it, the author lists the tests a mission makes false, the reviewer checks the time budget"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0011", "DEC-0063", "DEC-0064", "DEC-0066"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0063-a-commit-is-tested-in-full-once.md",
  "work/decisions/DEC-0064-the-author-lists-the-tests-a-mission-makes-false.md",
  "work/decisions/DEC-0066-a-test-has-a-time-budget.md",
  "instructions/CHANGELOG.md",
  ".claude/skills/implement-mission/SKILL.md",
]
touches = [
  ".claude/skills/implement-mission/**",
  ".claude/skills/apply-fixes/**",
  ".claude/skills/review-mission/**",
  ".claude/skills/write-mission/**",
  "instructions/VERSION",
  "instructions/CHANGELOG.md",
  "crates/minifactory-cli/src/instructions.rs",
]
drives = []
+++

## Objective

The skills of `.claude/skills/` make the coder run the whole crate after each milestone and the whole workspace at the end, and the reviewer run the whole workspace again on the same commit; the author has no step that finds the existing tests a mission will make false. DEC-0063, DEC-0064 and DEC-0066 change that. After this mission, `implement-mission`, `apply-fixes`, `review-mission` and `write-mission` say what those decisions say, the set is at 2.2.0 with a changelog entry, and the version test of `instructions.rs` reads 2.2.0.

## Scope

**Out of scope.** The texts shipped by the binary (`crates/minifactory-cli/instructions/*.md`): they run `minifactory checks` in a project's store, and reusing a recorded result there needs a product change and its own decision. `work/FLOW.md` and `work/prompts/`: MIS-0112. Any wording change not required by the three decisions.

**Accepted risks.** None.

**Review focus.** A sentence of a skill that still asks for a whole-crate or whole-workspace run where DEC-0063 asks for less: milestone 1. A reviewer path where the head differs from the recorded commit and the skill no longer asks for the full run: milestone 2.

## Milestones

1. **Coder and fixer.** `implement-mission`: after each milestone, the milestone's tests and the narrowest test modules of the files it changed, by `cargo test` filter (the skill's example is a narrow module such as `view::ticket_draw`, not `view::`, which is as slow as the whole binary), in place of "the crate's"; at the end, one run of fmt, clippy and `cargo test --workspace --no-fail-fast` on the final commit, recorded in `notes/checks.md` (commit, command, counts per binary, wall time); a flaky test named in an open notebook note rerun alone once, both results recorded; a tests-only commit after the record followed by the binaries it touched. `apply-fixes`: the same record for the fix round's final commit.
2. **Reviewer.** `review-mission`: when the head is the commit of `notes/checks.md`, fmt, clippy, the tests the mission adds or changes, the old-code runs and the attacks, and no rerun of the whole suite; the whole suite when the head differs, the record is missing or incomplete, or CI on that commit is red. The review states which case applied. The time budget of DEC-0066: the reviewer measures the tests the mission adds and writes a finding for each over 10 s with no reason in the mission or report.
3. **Author, version and changelog.** `write-mission`: before the checklist, the search of DEC-0064 and its outcome in Notes; the self-check gains its line. `instructions/VERSION` reads 2.2.0; `instructions/CHANGELOG.md` gains a 2.2.0 entry in the form of 2.1.0's (Added, Changed, Not changed, Expected effect, Measure); the version assertion of `the_author_reads_notes_and_the_changelog_opens_with_the_major_version` in `instructions.rs` reads 2.2.0 and checks that 2.2.0 comes before 2.1.0.

## Checklist

- [ ] `grep -n "the crate's" .claude/skills/implement-mission/SKILL.md` finds no instruction to run the crate's tests after a milestone, and the milestone step names the milestone's tests and the changed files' test modules, shown by the command's output and the step's text quoted in the report.
- [ ] `implement-mission` and `apply-fixes` name `notes/checks.md` with its four fields and `--no-fail-fast`, shown by the lines quoted in the report.
- [ ] `review-mission` names the three cases where the reviewer runs the whole suite (head differs, record missing or incomplete, CI red) and the case where it does not, shown by the lines quoted in the report.
- [ ] `review-mission` names the 10-second budget and the finding for a test over it with no reason, shown by the line quoted.
- [ ] `write-mission` has the search step and the self-check line of DEC-0064, shown by the lines quoted.
- [ ] `instructions/VERSION` reads `2.2.0`, `CHANGELOG.md` opens with `## 2.2.0 (`, and `cargo test -p minifactory-cli --bin minifactory instructions::` passes with the version assertion at 2.2.0.
- [ ] Preserved behaviour: no file under `crates/minifactory-cli/instructions/` changes, shown by `git diff --stat`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Existing test made false by this mission (DEC-0064): `the_author_reads_notes_and_the_changelog_opens_with_the_major_version` in `crates/minifactory-cli/src/instructions.rs` asserts `version == "2.1.0"`; it changes to 2.2.0, and its order checks gain 2.2.0 before 2.1.0.
- The skills are English and follow `CLAUDE.md`'s writing rules: say why, not session history.
- Keep each skill's structure and numbering; change the sentences the decisions require.
