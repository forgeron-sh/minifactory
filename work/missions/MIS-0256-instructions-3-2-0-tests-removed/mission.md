+++
id = "MIS-0256"
title = "Instructions: version 3.2.0, which names the report section \"Tests removed\" in the report format and in the changelog"
status = "draft"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0011", "DEC-0085", "DEC-0086"]
context = [
  "CLAUDE.md",
  "work/missions/MIS-0250-check-mission-accepts-tests-removed-in-the-report/report.md",
  "instructions/CHANGELOG.md",
  ".claude/skills/implement-mission/references/report-format.md",
  "crates/minifactory-cli/src/instructions.rs",
]
touches = [
  "instructions/VERSION",
  "instructions/CHANGELOG.md",
  "crates/minifactory-cli/src/instructions.rs",
  ".claude/skills/implement-mission/references/report-format.md",
  "crates/minifactory-cli/tests/instructions_version.rs",
]
drives = []
+++

## Objective

MIS-0250 made `minifactory check mission` accept a removed test that the report lists in a section "Tests removed" with a reason, and changed the coder and reviewer instructions and two skills to say so. It stopped before the version bump and the report format, which sat outside its touches. After this mission the instructions set is version 3.2.0 (DEC-0011): `instructions/VERSION` and the version the binary pins say 3.2.0, the changelog has a 3.2.0 entry above 3.1.1 that names the change, and `report-format.md` lists "Tests removed" among the sections of a report, with the same rule as the check: one line per removed test, naming it and giving the reason.

## Scope

**Out of scope.**
- Any change to the check itself or to the instructions' other text: MIS-0250 did them.
- A rewrite of the report format beyond the one section.

**Accepted risks.**
- None.

**Review focus.**
- The pinned version and `instructions/VERSION` disagreeing: milestone 1.
- The changelog entry out of order or missing its expected effect and measure lines: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The version and the format.** The test that pins the version in `instructions.rs` expects 3.2.0 and a changelog whose 3.2.0 entry stands above 3.1.1; then `instructions/VERSION`, the changelog entry (what is added, the expected effect: fewer branches that dodge the check by their name, and the measure: missions whose report holds a "Tests removed" section against missions where `check mission` failed on a removed test) and `report-format.md` (a numbered item for the section, placed before "Dependencies", saying the check reads it by its heading) change to match.

## Checklist

- [ ] `instructions/VERSION` says `3.2.0`, the binary's pinned version is `3.2.0`, and the changelog's `## 3.2.0` stands above `## 3.1.1`, shown by the existing instructions test updated to expect them, which fails before the change.
- [ ] The 3.2.0 entry follows the shape of the 3.1.0 entry (a sentence, `Added:`, `Expected effect`, `Measure`), shown by the changelog in the diff.
- [ ] `report-format.md` names the section "Tests removed", one line per removed test with its reason, and says `minifactory check mission` reads it by its heading, shown by the file in the diff and a test that the skill text holds the heading.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the "Not done" section of the report of MIS-0250: this mission is exactly what it names.
- Existing code to reuse: the test around line 517 of `instructions.rs` that asserts the version and the order of the changelog's headings.
- Needs nothing: MIS-0250 is merged.
