+++
id = "MIS-0071"
title = "A merge round whose two sides cannot both stand asks the human, and the merge round coder can write its notes"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0042", "DEC-0017", "DEC-0004", "DEC-0005", "DEC-0037"]
context = ["CLAUDE.md", "work/decisions/DEC-0042-a-merge-conflict-goes-back-to-the-coder.md", "work/notebook/NB-0223-merge-round-coder-could-not-write-its-notes.md", "work/notebook/NB-0224-a-merge-round-dropped-the-other-missions-intent.md", "crates/minifactory-cli/instructions/coder.md", "crates/minifactory-cli/instructions/reviewer.md", "crates/minifactory-cli/src/drive.rs", "crates/minifactory-model/src/drive/content.rs"]
touches = [
  "crates/minifactory-cli/instructions/**",
  "instructions/VERSION",
  "instructions/CHANGELOG.md",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-model/src/drive/**",
  "crates/minifactory-cli/tests/cli/drive.rs",
  "crates/minifactory-cli/tests/cli/merge_round.rs",
  "crates/minifactory-cli/tests/cli/instructions.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

In the human's test from scratch of 2026-12-01, two validated missions rewrote the same line in incompatible ways (`greet` returning "Hi" and "Welcome"). The merge round worked, but its coder chose "Welcome", overriding the other mission, and only said in its log that the human should confirm; the reviewer found it valid and nothing reached the human (NB-0224). The same coder could not write its notes in the drive (NB-0223). The supervisor rules, on the human's delegation:

- **Ask when both cannot stand.** In a merge round, when keeping one side's intent drops the other's (behaviour a user sees, both validated by the human), the coder does not choose: it asks the human with `minifactory question ask` (DEC-0017), naming both missions and both outcomes, and recommending one. The mission waits on the answer; then the coder resumes and finishes the round as answered. When both intents can stand together, it merges without asking, as today.
- **The reviewer checks it.** A merge round that drops either side's intent without an answer from the human is a blocking finding.
- **Notes.** The coder of a merge round can write its notes under `fixes/<round>/` of the mission's drive, as for a fix round. Find the cause of NB-0223 first, from the code (is the drive restored read-only for the coder of a merge round? what `<round>` does a merge round use?) and from the guide's example `--allowedTools` (it lists no `mkdir`). Fix what is Minifactory's. If the cause is the agent's tool permissions, say in the instructions how to write notes with the file tools, and in the guide which permission it needs. Do not guess: state the cause you established in the report.

## Milestones

1. **Instructions.** `coder.md`'s merge round section and `reviewer.md` say the two rules above, with a short example. Bump the set's version and its changelog. The instructions test checks the new text.
2. **Notes in a merge round.** The cause, then the fix and a test: a merge round coder saves a file under `fixes/<round>/`, and `drive save` keeps it.
3. **A merge round that asks.** An integration test with a fake agent: the merge round coder asks a question, the mission waits and `status` shows it under NEEDS YOU, `answer` then `run` resume the round, the merge lands.

## Checklist

- [ ] No test writes large output to the test runner's real stdout or stderr.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] `report.md` in this folder, citing NB-0223 and NB-0224, with the cause of NB-0223.

## Scope

- Out of scope: detecting semantic conflicts without a git conflict; the view; the store's merge.
- Review focus: the established cause of NB-0223, and that a merge that drops an intent cannot pass review.
