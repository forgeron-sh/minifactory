+++
id = "MIS-0124"
title = "No lanes, and `minifactory check mission` as a job of the checks: the reviewer reads, the checks run the code"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0085", "DEC-0086", "DEC-0099", "DEC-0029", "DEC-0011"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0085-no-lanes-the-review-reads-the-diff-and-the-checks-run-the-code.md",
  "work/decisions/DEC-0086-the-review-is-a-pipeline-of-finders-and-verifiers.md",
  "work/decisions/DEC-0099-ci-is-one-job-on-github-hosted-runners-scoped-and-cached.md",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-cli/src/plan.rs",
  ".minifactory/checks.toml",
]
touches = [
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/**",
  "crates/minifactory-model/src/rule.rs",
  "crates/minifactory-model/src/rule/**",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/flow/**",
  "crates/minifactory-model/src/mission_check.rs",
  "crates/minifactory-model/src/mission_check/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-cli/src/plan.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/check.rs",
  "crates/minifactory-cli/src/check/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-store/src/**",
  "crates/minifactory-store/tests/**",
  ".claude/skills/review-mission/**",
  ".claude/skills/write-mission/**",
  ".claude/skills/implement-mission/**",
  ".minifactory/checks.toml",
  ".github/workflows/ci.yml",
  "Cargo.toml",
  "work/FLOW.md",
]
drives = []
+++

## Objective

A mission still carries a `lane`, and in the `full` lane the reviewer runs builds, tests and attack campaigns that the checks already run. After this mission the lane is gone from the model, the plan, the rules, `show`, `run` and the instructions set; a snapshot written with a lane still reads. `minifactory check mission <MIS-ID>` runs as a job of the checks and fails like a test when a changed file is outside `touches`, a milestone's code came before its tests, a test was removed or ignored, or an added dependency has no reason in the report (DEC-0086 stage 2). The lint `let_underscore_must_use` joins the workspace lints, the concurrency tests run five times as a check of their own, and the `review-mission` skill becomes the reading checklist of DEC-0085, without `references/full-lane.md`. This repository's own `work/FLOW.md` no longer cites the superseded DEC-0093 for the merge and CI rules: those lines follow DEC-0064 and DEC-0099.

## Scope

**Out of scope.**
- The finder and verifier sessions, the context pack and the verdict merge of DEC-0086 stages 3 to 7: MIS-0134.
- The GitHub flow that makes the checks run before the review (DEC-0064): MIS-0127. Here `check mission` is a command and a job of this repository's CI.
- `difficulty` and `model`: unchanged (DEC-0085).

**Accepted risks.**
- "Tests before code" is read from commit order per milestone, using the milestone markers the coder's commits already carry. A coder who squashes a milestone into one commit fails the check; accepted, the check says which milestone and why.

**Review focus.**
- An old snapshot with `lane` failing to read, or writing `lane` back: milestone 1.
- `{lane}` in a prompt template accepted silently: milestone 1.
- `check mission` passing a renamed file whose new path is outside `touches`: milestone 2.
- A test marked `#[ignore]` in a changed file not reported: milestone 2.

## Milestones

1. **The lane leaves.** `Lane`, the plan key, `--lane`, the `propose` rule field, the `{lane}` placeholder and the `show` line go. Reading a snapshot with `lane` ignores the key; writing never emits it. `{lane}` is refused like any unknown placeholder.
2. **`minifactory check mission`.** A pure check in the model over the diff, the log from the base, the mission's `touches` and milestones, and the report's dependency section; the CLI reads git and prints one line per failure with its cause, exit 1 on any. A failure names the file or the commit.
3. **The checks.** `.minifactory/checks.toml` gains `mission` and the repeated concurrency check; `ci.yml` runs `check mission` as a step of its one job (DEC-0099) on pull requests whose branch names a mission, and the repeated concurrency check inside the existing scoping, only when the store or the CLI is in scope; `Cargo.toml` adds `let_underscore_must_use`, and the code it flags is fixed.
4. **The instructions set.** `review-mission` rewritten around DEC-0085's checklist, minus the items `check mission` now covers (DEC-0086), `references/full-lane.md` removed, `write-mission` and `crates/minifactory-cli/instructions/{author,reviewer}.md` without lane rules, `work/FLOW.md` without the lines that cite DEC-0093 (superseded), rewritten on DEC-0064 and DEC-0099. The instructions version is bumped (DEC-0011).

## Checklist

- [ ] `git grep -n -i "lane" crates/ .claude/ crates/minifactory-cli/instructions/` returns only the compatibility read of milestone 1 and its test.
- [ ] A snapshot fixture holding `lane = "full"` reads, and the next write of that mission has no `lane`, shown by a store test.
- [ ] A prompt template with `{lane}` is refused by `run --dry-run` with the unknown-placeholder failure, shown by a CLI test.
- [ ] `check mission` fails, naming the path, when the diff changes a file outside `touches`, including a rename whose new path is outside, shown by tests on a scratch repository.
- [ ] `check mission` fails, naming the milestone, when a milestone's first commit changes code and no test, shown by a test; it passes when the tests come first.
- [ ] `check mission` fails when a test function is removed or gains `#[ignore]` in the diff, and when `Cargo.lock` gains a package the report's dependency section does not name, each shown by a test.
- [ ] `check mission` exits 0 and prints nothing on a mission branch that breaks none of the four rules, shown by a test.
- [ ] CI runs `check mission` as a step of its single job on a pull request from a `claude/*` branch that names a mission, and the concurrency check five times when the store or the CLI is in scope, adding no job (DEC-0099), shown by the workflow file and a run linked in the report.
- [ ] `git grep -n "DEC-0093" work/FLOW.md` hits nothing.
- [ ] `review-mission/SKILL.md` lists the reading checklist and states that the reviewer runs no build, test or reproduction, and `references/full-lane.md` does not exist.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- DEC-0085 lists every place the lane lives; search `Lane`, `lane`, `{lane}` and `--lane` and name every hit in the report (18 Rust files hit `Lane` when this mission was written).
- How a milestone is recognised in the log is your choice; say it in the report. The existing milestone records of `minifactory-model/src/progress.rs` exist, reuse them before inventing a commit trailer.
- The lint may flag existing code: fix each site, never with `#[expect]` unless the result truly cannot fail, and then with its reason.
- Stop if removing the lane needs a change to how `difficulty` chooses the model.
