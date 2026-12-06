+++
id = "MIS-0234"
title = "Improvements: `OPT` diffs with declared trials, kept, reverted or inconclusive"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0088", "DEC-0073", "DEC-0091", "DEC-0074", "DEC-0011", "DEC-0089", "DEC-0079"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0088-the-optimizer-proposes-diffs-judged-on-a-replay-set.md",
  "work/decisions/DEC-0073-health-and-cost.md",
  "docs/research/15-continuous-improvement.md",
  "crates/minifactory-cli/src/worktree.rs",
]
touches = [
  "crates/minifactory-model/src/improvement.rs",
  "crates/minifactory-model/src/improvement/**",
  "crates/minifactory-model/src/replay.rs",
  "crates/minifactory-model/src/replay/**",
  "crates/minifactory-model/src/cluster/**",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-events/views/**",
  "crates/minifactory-cli/src/replay.rs",
  "crates/minifactory-cli/src/replay/**",
  "crates/minifactory-cli/src/improvement.rs",
  "crates/minifactory-cli/src/improvement/**",
  "crates/minifactory-cli/src/inspection.rs",
  "crates/minifactory-cli/src/inspection/**",
  "crates/minifactory-cli/src/worktree.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/tests/**",
  ".minifactory/checks.toml",
]
drives = []
# Nanofactory 0.3.0 (migration of 2026-12-06):
delivery = "DLV-0001"
mode = "afk"
review = ["contract", "data"]
depends_on = ["MIS-0233"]
budget = 240
+++

## Objective

This mission delivers improvements and trials. It is one slice of the feature below, first written as one mission, MIS-0145, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0233 merged first.

The feature as a whole, of which this slice does only its own milestones:

> The inspection can recommend but nothing measures whether a change helps. After this mission `minifactory replay <case> --instructions <version> --model <name>` runs a frozen mission (base commit, mission as validated, reference outcome) in a worktree without touching the store and scores it against the reference. The replay set holds regression and capability cases, grows when a cluster asks for an improvement, graduates saturated capability cases, and holds out a third the inspection never reads, which scores each proposal once. An improvement (`OPT`) is a diff to the instructions set, `agent.toml` models, a check, a knowledge entry or the do-not-flag list, with its evidence and a trial declared before it runs (metric, baseline, expected gain, paired runs, decision rule, guard metric); states `proposed → trial → adopted | dismissed`, and a trial ends `kept`, `reverted` or `inconclusive` (shown as dismissed with its reason). A proposal under its metric's measured noise floor is refused without a trial; one touching a check, a test, the reviewer's skills, the telemetry, the rubric or the replay set is marked and needs its own review. Changing a model in Settings reruns the regression cases first. Each always-loaded skill has a 200-line budget checked in the checks; a proposal that adds text says what it removes. Health gets Improvements and, per instructions version, the replay set's results; the acts `v` and `x` on proposed and trial improvements.

## Scope

**Out of scope.**
- Replay: MIS-0232.
- The set: MIS-0233.
- Rent and the view: MIS-0235.
- Running trials on live missions as proof: DEC-0088 makes them a confirmation only.

**Accepted risks.**
- The first replay set is at most 20 cases from this repository's history; until it reaches 20, trials are reported inconclusive unless the effect is large (DEC-0088).

**Review focus.**
- An improvement applied without the human: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Improvements and trials.** The `OPT` record, declared trials, paired runs, the decision rule, gameable surfaces marked, adopt and revert as human gates. The rerun of regression cases on a model change is MIS-0235.

## Checklist

- [ ] A proposal whose expected gain is under the measured noise floor is refused naming the floor, shown by a test.
- [ ] A proposal touching `.claude/skills/review-contract/` is marked gameable and its Inbox row says so, shown by a test.
- [ ] A trial with a declared rule ends `kept`, `reverted` or `inconclusive` from paired fake runs, and `inconclusive` is not adopted, shown by tests.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0145; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0128, MIS-0139, MIS-0143 and MIS-0144.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
