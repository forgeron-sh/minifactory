+++
id = "MIS-0130"
title = "View: the Checks page (runs, job strip, graph, framed logs, sent back, ci.yml, rerun) and the PR and Checks tabs of a mission, read from the runs the server records"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0078", "DEC-0064", "DEC-0081", "DEC-0082", "DEC-0083", "DEC-0084", "DEC-0106", "DEC-0107", "DEC-0109"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0078-the-checks-page-and-the-pull-request-of-a-mission.md",
  "work/decisions/DEC-0106-the-event-warehouse-of-a-project-lives-on-its-server.md",
  "docs/prototypes/factory-shell.py",
  "crates/minifactory-model/src/change.rs",
]
touches = [
  "crates/minifactory-model/src/change.rs",
  "crates/minifactory-model/src/change/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/src/code/**",
  "crates/minifactory-server/tests/**",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

MIS-0127 has the server record the runs of each mission's pull request as events of the mission, and the human still needs GitHub's pages to read them. After this mission the Checks page under Build lists the runs of the pull requests minifactory opened, newest first, each with its number, state, mission and pull request, a strip of its jobs and what it led to; its count is the runs running or failed. A run opens with the tabs Graph (stages in columns, `needs` lines, a `matrix` job once per value, a skipped job greyed with its `if`, a failed job in red with its first failing line), Logs (one frame, jobs on the left, output on the right, failed lines in red, a running job's output growing), Sent back (only when the run sent work back) and ci.yml (the workflow at the head commit, framed). `r` on a failed run reruns its failed jobs. A mission gets the PR and Checks tabs. A failed run that did not go back to a coder is an Inbox row. Logs and the workflow file are read through the server, which asks the code backend; the view never calls GitHub.

## Scope

**Out of scope.**
- Any write to GitHub from the view other than the rerun (DEC-0078).
- Production's and Health's use of check events: MIS-0139.

**Accepted risks.**
- Offline, the page shows what was last read, with the time it was read. Accepted by DEC-0078.

**Review focus.**
- A workflow with `needs` across three stages, a `matrix` and an `if`, drawn in the wrong column: milestone 1.
- A log with ANSI escapes or a 50,000-line job: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The graph.** The workflow file at the run's head parsed into stages from `needs`, `matrix` expanded, `if` kept; a pure layout tested on this repository's own `ci.yml` and two fixtures.
2. **The page and the run.** The list, the strip, the tabs, the framed logs with escapes stripped and long logs read by window, the rerun act as a protocol command the server carries out through the code backend.
3. **The mission tabs and the Inbox.** PR (title, body, labels, state, review state) and Checks on a mission; the Inbox row for a failed run not sent back. The server's queries for a run's logs (by window) and the workflow file at a head, and the `rerun` command, through the code backend.

## Checklist

- [ ] This repository's `ci.yml` and a fixture with `needs: [a, b]`, a matrix of 3 and a job under `if: false` lay out with the stage count, columns and greyed job expected, shown by model tests.
- [ ] The Checks page lists runs newest first, its count is the running and failed runs, and each row's strip has one glyph per job, shown by a draw test on a fixture project.
- [ ] Logs show the selected job's output in one frame with the job's name in the top border and its line count and state in the bottom border, a failing line in red, and no raw escape sequence, shown by draw tests.
- [ ] Sent back shows only on a run that made a fix round, shown by a test on two runs.
- [ ] `r` on a failed run calls rerun-failed on the fake; on a passing run it refreshes, and under `--read-only` it only refreshes, shown by key tests.
- [ ] A mission whose run failed at round 4 shows in the Inbox; one whose failure went back to the coder does not, shown by a test.
- [ ] A log window and the workflow file are served by the server from the recorded GitHub, and a job token cannot call `rerun`, shown by server tests.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0123 (framed file, board), MIS-0127 (recorded runs, code backend) and MIS-0150 (the view on the cache). The `checks` source of DEC-0090 is not built: DEC-0106 sends check runs by webhook, and MIS-0154 puts them in the warehouse.
- A YAML parser is a new dependency if the workspace has none: give its reason.
