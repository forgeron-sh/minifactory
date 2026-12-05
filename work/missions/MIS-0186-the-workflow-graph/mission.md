+++
id = "MIS-0186"
title = "Checks: a workflow file laid out as stages from `needs`, with matrix and `if`, as a pure function"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0078", "DEC-0064", "DEC-0081", "DEC-0082", "DEC-0083", "DEC-0084", "DEC-0106", "DEC-0107", "DEC-0109"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0078-the-checks-page-and-the-pull-request-of-a-mission.md",
  "work/decisions/DEC-0106-the-event-warehouse-of-a-project-lives-on-its-server.md",
  "docs/prototypes/factory-shell.py",
  ".github/workflows/ci.yml",
]
touches = [
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/workflow.rs",
  "crates/minifactory-model/src/workflow/**",
  "crates/minifactory-model/Cargo.toml",
  "Cargo.lock",
]
drives = []
+++

## Objective

This mission delivers the pure layout of the graph. It is one slice of the feature below, first written as one mission, MIS-0130, and cut on 2026-12-05 into slices of a few hours each. It needs nothing beyond `main` merged first.

The feature as a whole, of which this slice does only its own milestones:

> MIS-0127 has the server record the runs of each mission's pull request as events of the mission, and the human still needs GitHub's pages to read them. After this mission the Checks page under Build lists the runs of the pull requests minifactory opened, newest first, each with its number, state, mission and pull request, a strip of its jobs and what it led to; its count is the runs running or failed. A run opens with the tabs Graph (stages in columns, `needs` lines, a `matrix` job once per value, a skipped job greyed with its `if`, a failed job in red with its first failing line), Logs (one frame, jobs on the left, output on the right, failed lines in red, a running job's output growing), Sent back (only when the run sent work back) and ci.yml (the workflow at the head commit, framed). `r` on a failed run reruns its failed jobs. A mission gets the PR and Checks tabs. A failed run that did not go back to a coder is an Inbox row. Logs and the workflow file are read through the server, which asks the code backend; the view never calls GitHub.

## Scope

**Out of scope.**
- The page, its server queries and the mission tabs: MIS-0187.
- Any write to GitHub from the view other than the rerun (DEC-0078).
- Production's and Health's use of check events: MIS-0139.

**Accepted risks.**
- Offline, the page shows what was last read, with the time it was read. Accepted by DEC-0078.

**Review focus.**
- A workflow with `needs` across three stages, a `matrix` and an `if`, drawn in the wrong column: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The graph.** The workflow file at the run's head parsed into stages from `needs`, `matrix` expanded, `if` kept; a pure layout tested on this repository's own `ci.yml` and two fixtures.

## Checklist

- [ ] This repository's `ci.yml` and a fixture with `needs: [a, b]`, a matrix of 3 and a job under `if: false` lay out with the stage count, columns and greyed job expected, shown by model tests.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0130; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0123 (framed file, board), MIS-0127 (recorded runs, code backend) and MIS-0150 (the view on the cache). The `checks` source of DEC-0090 is not built: DEC-0106 sends check runs by webhook, and MIS-0154 puts them in the warehouse.
- A YAML parser is a new dependency if the workspace has none: give its reason. Declare it in the model's own `Cargo.toml`, not the workspace's: MIS-0146 runs in parallel and owns the root `Cargo.toml`.
- The layout is pure and lives in the model, as `workflow.rs`; the tests read `ci.yml` and the fixtures with `include_str!`, so the model still does no I/O. Drawing it is MIS-0187's.
