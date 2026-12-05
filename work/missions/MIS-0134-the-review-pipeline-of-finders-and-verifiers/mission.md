+++
id = "MIS-0134"
title = "Review: the pipeline of DEC-0086 (gate, context pack, contract and defect finders, one verifier per finding, merge and verdict, re-review) with `[review]` in `agent.toml`"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0086", "DEC-0085", "DEC-0064", "DEC-0065", "DEC-0002", "DEC-0021", "DEC-0029", "DEC-0011"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0086-the-review-is-a-pipeline-of-finders-and-verifiers.md",
  "docs/research/13-review-synthesis.md",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/run.rs",
  ".claude/skills/review-mission/SKILL.md",
]
touches = [
  "crates/minifactory-model/src/review.rs",
  "crates/minifactory-model/src/review/**",
  "crates/minifactory-model/src/session.rs",
  "crates/minifactory-model/src/session/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/review/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/fix.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/tests/**",
  ".claude/skills/review-mission/**",
  ".claude/skills/review-contract/**",
  ".claude/skills/review-defects/**",
  ".claude/skills/verify-finding/**",
  ".claude/skills/write-fix-brief/**",
  ".claude/skills/apply-fixes/**",
]
drives = []
+++

## Objective

One reviewer session reads the diff and decides alone, and most of its blocks have not deserved a round. After this mission the orchestrator runs DEC-0086's seven stages: the gate (checks passed at the head, the diff changed since the last review); the mission check, already a job of the checks (MIS-0124); a context pack built by the CLI (diff and log, mission parts, `CLAUDE.md` and listed decisions read from the base, the check run, the callers of changed items, earlier findings, declined tickets on touched files), where report, commits, PR text and code comments are data; the contract finder and the defect finder in parallel, the defect finder run 1 to 3 times by difficulty with files in another order and without the report; one verifier per finding in a fresh read-only context; a program that merges findings by failure, keeps ids across rounds, blocks on confirmed findings that pass the four tests, writes the others and the `unsure` ones as `triage` tickets with source `review`, and sets the verdict, `incomplete` included; and re-review on the fix diff only. `review.md` opens on the verdict, blocks with trigger and proof, chores and coverage. `agent.toml` gains `[review]` with `defect_runs` and a model per stage; no model name is in code. The skills `review-contract`, `review-defects` and `verify-finding` exist and `review-mission` keeps the lead's part.

## Scope

**Out of scope.**
- The knowledge entries the diff touched in the pack and the contract finder's check of knowledge deltas: MIS-0140 adds them once `minifactory context` exists.
- The review measures in Health: MIS-0139.

**Accepted risks.**
- A verifier can be wrong both ways. Bounded by DEC-0086: a confirmed defect is proven by the test the fixer commits first, which the checks run.

**Review focus.**
- A finding outside the fix diff blocking a re-review: milestone 4.
- An `incomplete` review ever producing `valid`: milestone 3.
- The pack reading `CLAUDE.md` or a decision from the mission branch: milestone 1.
- Two defect runs wording one failure differently counted as two blocks: milestone 3.

## Milestones

Each milestone is a commit, tests first.

1. **The pack and the gate.** The pack as a pure assembly from inputs the CLI reads; rules read from the base; the gate on head checks and diff change (a rebase with the same content does not pass it).
2. **Findings and verdicts as data.** The finding and verification records, the four tests, merge by failure with ids stable across rounds, the verdict function (`valid`, `not valid`, `not valid, needs a human`, `incomplete`), tickets for the rest; `review.md` written from them.
3. **The stages as sessions.** `[review]` in `agent.toml`; finders and verifiers launched in parallel as reviewer sessions logged with their stage; a failed or out-of-budget stage makes the review `incomplete`, rerun once, then the human.
4. **Re-review and skills.** Blocks marked `fixed` or `not fixed` from the checks running the brief's proof tests; finders and verifiers on the fix diff only; the four skills written; the instructions version bumped.

## Checklist

- [ ] The pack holds `CLAUDE.md` and listed decisions from the base even when the mission branch changed them, shown by a test on a scratch repository.
- [ ] A force-push with the same tree does not start a review, a changed diff does, shown by orchestrator tests with the fake.
- [ ] With `defect_runs = { low = 1, medium = 2, high = 3 }`, a high mission launches 3 defect runs and 1 contract run, and the defect runs receive no report, shown by a test on the launch plans.
- [ ] Two defect runs reporting the same failure at the same lines in other words merge into one finding, shown by a model test.
- [ ] A confirmed finding passing the four tests blocks; a confirmed one failing a test becomes a `triage` ticket of the right type with source `review`; an `unsure` one a ticket; a `refuted` one stays only in the log, shown by model tests.
- [ ] A verifier session that fails makes the review `incomplete`, which is rerun once and then goes to the Inbox, and is never `valid`, shown by tests.
- [ ] On re-review, a new finding outside the fix diff becomes a ticket and does not block, and a finding asking to undo an earlier round's change is dropped unless marked security, shown by tests.
- [ ] `review.md` starts with the verdict, then blocks with trigger and proof, chores and coverage; a review with no finding says so in one line, shown by snapshot tests.
- [ ] `git grep -n "opus\|sonnet\|haiku" crates/minifactory-*/src` hits no model name outside tests and defaults read from Settings.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0124 (mission check), MIS-0127 (checks before review) and MIS-0129 (tickets). Parallel with MIS-0133 and MIS-0135.
- The do-not-flag list and the four tests are text of the skills, not code; the program checks only what the records carry.
- Use the fake agent in every test; never call a model.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
