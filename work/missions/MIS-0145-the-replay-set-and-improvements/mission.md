+++
id = "MIS-0145"
title = "Improvements: `minifactory replay` of a frozen mission under a given instructions version and model, a replay set with a held-out third, improvements (`OPT`) as diffs with declared trials, and instructions that pay rent"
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
  "crates/minifactory-store/src/**",
  "crates/minifactory-store/tests/**",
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
+++

## Objective

The inspection can recommend but nothing measures whether a change helps. After this mission `minifactory replay <case> --instructions <version> --model <name>` runs a frozen mission (base commit, mission as validated, reference outcome) in a worktree without touching the store and scores it against the reference. The replay set holds regression and capability cases, grows when a cluster asks for an improvement, graduates saturated capability cases, and holds out a third the inspection never reads, which scores each proposal once. An improvement (`OPT`) is a diff to the instructions set, `agent.toml` models, a check, a knowledge entry or the do-not-flag list, with its evidence and a trial declared before it runs (metric, baseline, expected gain, paired runs, decision rule, guard metric); states `proposed → trial → adopted | dismissed`, and a trial ends `kept`, `reverted` or `inconclusive` (shown as dismissed with its reason). A proposal under its metric's measured noise floor is refused without a trial; one touching a check, a test, the reviewer's skills, the telemetry, the rubric or the replay set is marked and needs its own review. Changing a model in Settings reruns the regression cases first. Each always-loaded skill has a 200-line budget checked in the checks; a proposal that adds text says what it removes. Health gets Improvements and, per instructions version, the replay set's results; the acts `v` and `x` on proposed and trial improvements.

## Scope

**Out of scope.**
- Running trials on live missions as proof: DEC-0088 makes them a confirmation only.

**Accepted risks.**
- The first replay set is at most 20 cases from this repository's history; until it reaches 20, trials are reported inconclusive unless the effect is large (DEC-0088).

**Review focus.**
- The inspection reading a held-out case's transcript: milestone 2.
- A replay writing to the store: milestone 1.
- An improvement applied without the human: milestone 3.

## Milestones

Each milestone is a commit, tests first.

1. **Replay.** The frozen case format, `replay` in a worktree with no store write, scoring against the reference.
2. **The set.** Admission from clusters, graduation, the held-out third enforced on reads, the noise floor measured per metric.
3. **Improvements and trials.** The `OPT` record, declared trials, paired runs, the decision rule, gameable surfaces marked, adopt and revert as human gates, rerun of regression cases on a model change.
4. **Rent and the view.** The skill size check in the checks; Health › Improvements and replay results per instructions version; acts.

## Checklist

- [ ] `replay` of a case with the fake agent leaves the store's refs unchanged and writes a score, shown by a test that compares refs before and after.
- [ ] The inspection's reads of a held-out case's transcripts are refused, shown by a test.
- [ ] A proposal whose expected gain is under the measured noise floor is refused naming the floor, shown by a test.
- [ ] A proposal touching `.claude/skills/review-contract/` is marked gameable and its Inbox row says so, shown by a test.
- [ ] A trial with a declared rule ends `kept`, `reverted` or `inconclusive` from paired fake runs, and `inconclusive` is not adopted, shown by tests.
- [ ] `settings set` of a role's model starts the regression cases under the new model before it takes effect, shown by a test.
- [ ] The checks fail when an always-loaded skill passes 200 lines, naming it, shown by a test on a fixture.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0128, MIS-0139, MIS-0143 and MIS-0144.
