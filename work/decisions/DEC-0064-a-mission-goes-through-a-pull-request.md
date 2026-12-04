+++
id = "DEC-0064"
title = "A mission goes through a pull request: GitHub Actions checks it before the review, a failure goes back to the coder, and a valid review merges it"
status = "proposed"
kind = "architecture"
+++

## Context

DEC-0022 merges a mission locally. DEC-0023 makes the orchestrator run the checks of `.minifactory/checks.toml` on the merged result. DEC-0042 holds a mission whose checks fail on that result, with an Inbox item. The reviewer runs the checks again on the final code (DEC-0002), so a failing test costs a review session before anyone sees it.

On 2026-12-04 the human decided that the repository goes public. GitHub's runners are then free, and the factory uses GitHub officially:

- minifactory opens a pull request and writes its text;
- the checks are a step before the review;
- a failure of the checks goes back to the coder, not the reviewer;
- the reviewer is called only when the checks pass;
- a valid review merges the pull request, as it merges locally today.

The view must show all of it, the runs included, so the human never needs GitHub's pages.

## Choice

**The flow of a mission.** `in progress` → `checks` → `in review` → `human` → `done`. `human` is the human gate before the merge, whatever it asks: an outcome review, or a plain validation. A mission goes through it only when something asks for one: the mission, its pitch, the project's gate policy, or an agent. Otherwise it goes from `in review` to `done`. A fix round returns the mission to `in progress`.

**The pull request.** When the coder is done, minifactory pushes the mission branch and opens a pull request, one per mission. It writes the title and the body from the mission and the coder's report:

- the milestones;
- the tickets the mission closes;
- the product delta;
- each fix round, with what caused it.

A later round updates the body. The pull request carries the label `minifactory`.

**The checks.** The project's GitHub Actions workflow runs on the pull request, on the merged result GitHub builds (`refs/pull/N/merge`). Its jobs, `needs`, `if` and `matrix` are GitHub's own. The project names in its configuration the workflow that gates. minifactory reads the runs through GitHub's API. A run at a commit other than the pull request's head does not count.

**A failure.** When a run fails, the mission goes back to the coder as a fix round, with the rounds of DEC-0021: the coder for rounds 1 and 2, a fresh fixer for round 3. The fix item carries the failing jobs and the end of their logs; the coder reads them. No agent reads the failure first, and no Inbox item is made. A mission still failing after round 3 stops with an Inbox item, as DEC-0021 says.

**The review.** The reviewer starts only when the run at the head passes. It reviews as DEC-0002 says, but does not run the checks again.

**The merge.** A valid verdict makes minifactory merge the pull request through GitHub's API, by squash. When the mission goes through `human`, the human's approval merges it instead, and a request for changes sends it back to the coder. When GitHub reports a conflict, the mission goes back to the coder for a merge round (DEC-0042).

## Consequences

- This decision amends five decisions:
  - DEC-0002: the reviewer no longer runs the checks;
  - DEC-0022: the merge is the merge of the pull request, not a local merge;
  - DEC-0023: the gate is the GitHub workflow; `checks.toml` remains what the coder runs before it is done;
  - DEC-0024: the base moves on GitHub, and a local clone follows it by fetch;
  - DEC-0042: a check that fails goes back to the coder instead of holding the mission.
- The project depends on GitHub, and on a public repository for free runners. A private project pays for its runners or uses its own.
- The view gets a Checks page under Factory, and PR and Checks tabs in a mission (`docs/prototypes/factory-shell.py`).
- The mission gets the states `checks` and `human`. `human` takes the place of the outcome review as a state: an outcome review is one kind of human gate.
- A run is named by GitHub's run number; minifactory keeps no copy of the logs beyond what it puts in a fix item.
