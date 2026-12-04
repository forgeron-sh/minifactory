+++
id = "MIS-0127"
title = "Orchestrate: a mission goes through a pull request (push, open, checks on GitHub Actions, failure back to the coder, review, squash merge), with the states `checks` and `human`"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0064", "DEC-0085", "DEC-0021", "DEC-0022", "DEC-0023", "DEC-0024", "DEC-0042", "DEC-0010"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0064-a-mission-goes-through-a-pull-request.md",
  "work/decisions/DEC-0085-no-lanes-the-review-reads-the-diff-and-the-checks-run-the-code.md",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/merge.rs",
]
touches = [
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/flow/**",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/**",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/progress/**",
  "crates/minifactory-model/src/github.rs",
  "crates/minifactory-model/src/github/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-store/src/**",
  "crates/minifactory-store/tests/**",
  "crates/minifactory-cli/src/github.rs",
  "crates/minifactory-cli/src/github/**",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/merge.rs",
  "crates/minifactory-cli/src/merge/**",
  "crates/minifactory-cli/src/fix.rs",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/checks.rs",
  "crates/minifactory-cli/src/checks/**",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/live.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/model.rs",
  "crates/minifactory-cli/src/view/act.rs",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/tests/**",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

The orchestrator merges a mission locally and runs `checks.toml` on the result, and the reviewer runs the checks again. After this mission the flow is `in progress → checks → in review → human → done` (DEC-0064). When the coder is done, minifactory pushes the mission branch and opens one pull request labelled `minifactory`, whose title and body it writes from the mission and the report (milestones, tickets closed, product delta, fix rounds) and updates at each round. It reads the gating workflow's runs at the pull request's head through GitHub's API. A failed run is a fix round with the failing jobs and the end of their logs in the fix item, under DEC-0021's rounds; no agent reads it first and no Inbox item is made until round 3 fails. A passing run starts the reviewer, who runs nothing. A valid verdict squash-merges through the API, unless the mission goes through `human`, where the human's approval merges and a request for changes sends it back. A conflict reported by GitHub is a merge round (DEC-0042). The local clone follows the base by fetch.

## Scope

**Out of scope.**
- The Checks page and the PR and Checks tabs of a mission: MIS-0130. This mission stores what those pages read.
- The review pipeline of DEC-0086: MIS-0134. The reviewer here is the existing session, started only on a passing head.
- Gate policies (`veto`, `auto`) for the human gate before the merge: MIS-0128. Here a mission goes through `human` when the mission says so.

**Accepted risks.**
- Tests never call GitHub: every GitHub call goes through one interface with a recorded fake. The real implementation is proven by one manual run on a scratch repository, linked in the report.

**Review focus.**
- A run at a commit other than the head counted: milestone 2.
- A failure after round 3 not stopping, or an Inbox item made before round 3: milestone 3.
- A merge by a valid verdict on a mission that goes through `human`: milestone 4.
- The pull request body losing a fix round on update: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The states and the pull request.** `checks` and `human` in the flow, as pure transitions; the pull request text as a pure function of the mission, the report and the rounds; the GitHub interface (open, update, label, read runs at a head, read job logs, merge by squash, mergeability) with its fake; push and open when the coder is done.
2. **The checks.** The project names the gating workflow in its configuration; the orchestrator reads runs at the head only; a pending run waits, a passing run moves the mission to `in review`. Runs are stored with the mission's events by run number, with jobs and their states.
3. **A failure.** A failed run makes a fix round carrying the failing jobs and the last lines of each log; rounds 1 and 2 resume the coder, round 3 a fresh fixer, then the mission stops with an Inbox item.
4. **Review, the human gate, the merge.** The reviewer starts on a passing head only; a valid verdict merges by squash, or moves to `human` when the mission asks for one; the human's approve merges and request-changes returns to `in progress`; a conflict makes a merge round. The local merge path is removed, and the base is fetched after a merge.

## Checklist

- [ ] With the fake, a coder's done mission is pushed, one pull request is opened with label `minifactory` and a body naming its milestones, and the mission is `checks`, shown by an orchestrator test.
- [ ] A run whose head sha is not the pull request's head is ignored, shown by a test with two runs.
- [ ] A failed run sends the mission to `in progress` as fix round 1 with the failing job names and their last log lines in the fix item, and makes no Inbox item, shown by a test; the third failure makes a fixer round and the fourth stops the mission with one Inbox item, shown by a test.
- [ ] The reviewer is launched only after a passing run at the head, and its instructions say it runs no build or test, shown by a test and the instructions file.
- [ ] A valid verdict squash-merges and the mission is `done`; on a mission that asks for a human gate it is `human` and not merged until `approve`, and `request-changes` returns it to `in progress`, shown by tests.
- [ ] A mergeability conflict reported by the fake makes a merge round to the coder, shown by a test.
- [ ] A second round updates the pull request body, which then lists both rounds and their causes, shown by a test.
- [ ] `git grep -n "local merge\|merge_into_base"` (or the local-merge symbols this mission removes) hits nothing in `crates/` but the history of the report.
- [ ] One real run on a scratch public repository, from push to squash merge, is linked in the report.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Author's choice: the GitHub interface calls `gh api` in a process, as DEC-0090 does for the `checks` source, so no HTTP client or token handling enters the workspace. If `gh` cannot do one of the calls, stop and say which.
- Depends on MIS-0124 (no lanes; the reviewer runs nothing). The view changes here are the mission states in the model the view reads and the `v` and `c` acts on a mission at `human`; the pages are MIS-0130.
- The PR #100 decision "a commit is tested in full once" has the reviewer rerun tests and the orchestrator merge locally; DEC-0064 and DEC-0085 replace that. Say in the report which of its code you removed.
