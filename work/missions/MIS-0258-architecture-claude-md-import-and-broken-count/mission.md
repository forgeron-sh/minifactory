+++
id = "MIS-0258"
title = "Architecture: apply the `CLAUDE.md` import as a proposed decision, and count the reviews that found a convention broken"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0070", "DEC-0089", "DEC-0109", "DEC-0110"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0070-the-architecture-is-a-current-state-in-the-store.md",
  "work/decisions/DEC-0089-knowledge-cites-the-code-and-is-checked-at-every-change.md",
  "work/missions/MIS-0204-architecture-in-the-model/report.md",
  "work/missions/MIS-0199-findings-and-verdicts-as-data/report.md",
  "work/missions/MIS-0205-architecture-derivation-check-and-page/mission.md",
  "crates/minifactory-model/src/architecture.rs",
  "crates/minifactory-model/src/architecture/claude_md.rs",
]
touches = [
  "crates/minifactory-model/src/architecture.rs",
  "crates/minifactory-model/src/architecture/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/architecture.rs",
  "crates/minifactory-cli/src/architecture/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/tests/**",
]
drives = []
# Nanofactory 0.3.0 (migration of 2026-12-06):
delivery = "DLV-0001"
mode = "afk"
review = ["contract", "data"]
depends_on = ["MIS-0204", "MIS-0199", "MIS-0205"]
budget = 180
+++

## Objective

MIS-0204 left two things nobody calls. `architecture::claude_md::conventions_from` returns drafts of conventions from the `CLAUDE.md` code rules, and no command or decision applies them. `Convention.broken`, the count of reviews that found a convention broken, has no write path, so `wants_a_lint` is never true. After this mission `minifactory architecture import-claude-md` reads the file and proposes one decision carrying those drafts as an architecture delta, which the human accepts like any other, and the server raises `broken` of a convention each time a verified review finding names it, once per review.

## Scope

**Out of scope.**
- Generating `CLAUDE.md` from conventions.
- The check, the lint ticket and the page: MIS-0205, which reads `broken`.
- Any migration of stored rows (DEC-0109).

**Accepted risks.**
- `broken` is a counter outside the delta rule of DEC-0070: it changes in the write that records the finding, and says so in the entry's version history. A reader sees the count rise without a decision; that is the point of the measure.

**Review focus.**
- Running the import twice proposing the same conventions twice: milestone 1.
- One review counting a convention several times because several findings name it: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The import as a decision.** The command proposes a decision whose delta adds one convention per code rule, numbering from the next free `CNV` id, and proposes nothing for a rule already present with source `CLAUDE.md` and the same text. Acceptance stays with the human.
2. **The count.** When a finding verified by the review pipeline (MIS-0199) names a `CNV` entry, the server increments its `broken` in the same write, at most once per review for one convention. Read the report of MIS-0199 for how a finding names the entries it relies on; if it cannot name a convention, say so in the report and stop at the point where a finding gains that field.

## Checklist

- [ ] `architecture import-claude-md` on this repository proposes one decision with every code rule as a convention, and a second run proposes none, shown by CLI tests and the command's output in the report.
- [ ] A verified finding naming a convention raises its `broken` by one, a second finding of the same review naming it adds nothing, and a finding of another review adds one, shown by server tests.
- [ ] A convention with review as its enforcer reaches `wants_a_lint` after three reviews, shown by a test over the server write.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0204, MIS-0199 (both merged) and MIS-0205 (the check that reads the count; it can merge before or after, the two touch different files except `architecture.rs`).
- Name the branch `claude/mis-0258-...` so CI runs `check mission`.
