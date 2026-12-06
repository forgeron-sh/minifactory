+++
id = "MIS-0280"
title = "Skills: `review-contract`, `review-defects` and `verify-finding` carry the Debrief section the skills test requires"
status = "draft"
difficulty = "low"
model = "sonnet"
decided = [
  "DEC-0011",
  "DEC-0085",
]
context = [
  "CLAUDE.md",
  ".claude/skills/review-mission/SKILL.md",
  "crates/minifactory-cli/tests/debrief.rs",
]
touches = [
  ".claude/skills/review-contract/**",
  ".claude/skills/review-defects/**",
  ".claude/skills/verify-finding/**",
  "crates/minifactory-cli/tests/debrief.rs",
]
drives = []
+++

## Objective

The test of the Debrief section fails because the three skills of the review pipeline have none, while the other skills end with one. After this mission each of the three ends with a `## Debrief` section in the shape the other skills use, written for a finder or a verifier (what it reports about the method, not the code), and the test passes.

## Scope

**Out of scope.**
- Any change to the method of the three skills.

**Accepted risks.**
- None.

**Review focus.**
- A Debrief that asks for what the role must not write (a verdict from a finder): milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The sections, tests first.** Run the test to see it fail, then add the three sections.

## Checklist

- [ ] `cargo test -p minifactory-cli --test debrief` fails before and passes after, shown by the two outputs in the report.
- [ ] Each of the three skills ends with a Debrief that fits its role, shown by the diff.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing. Read the Debrief of `review-mission` and `implement-mission` first.
- Name the branch `claude/mis-0280-...` so CI runs `check mission`.
