+++
id = "MIS-0273"
title = "CI: a push to `main` runs the whole suite and is never cancelled, and the merge rule in FLOW.md says to update the branch first"
status = "ready"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0118", "DEC-0099"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0118-main-is-built-and-tested-whole-after-every-merge.md",
  "work/decisions/DEC-0099-ci-is-one-job-on-github-hosted-runners-scoped-and-cached.md",
  ".github/workflows/ci.yml",
  "work/FLOW.md",
  "crates/minifactory-server/tests/server/ticket_follow.rs",
]
touches = [
  ".github/workflows/ci.yml",
  "work/FLOW.md",
  "crates/minifactory-server/tests/server/ticket_follow.rs",
]
drives = []
+++

## Objective

`main` broke after merges whose pull requests were each green, because the run on `main` was scoped to the last commit's files and a newer push cancelled an older run. After this mission a push to `main` runs the scope `ALL` (every crate's tests) and its runs are not cancelled by a newer push, pull requests keep cancelling their own older runs, and `work/FLOW.md` says that a pull request is merged only on a head that contains the current `main`, updated with `update-branch` and re-checked when `main` moved.

## Scope

**Out of scope.**
- Any change to the tests, to the cache or to the runners.
- A repository setting: the rule is the merger's, and the human may add the setting.

**Accepted risks.**
- A run on `main` costs about 7 minutes at each merge.

**Review focus.**
- The concurrency group still cancelling a run on `main`: milestone 1.
- The scope step still reading the diff on `main`: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The workflow and the rule.** In the scope step, `files=ALL` when `GITHUB_EVENT_NAME` is `push` (so every flag is true); `cancel-in-progress` is true only for `pull_request` events; `work/FLOW.md` gets the merge rule under "What the orchestrator does, and no more", replacing nothing else.

## Checklist

- [ ] On a push to `main` the scope step prints `ALL` and every crate's test step runs, shown by the log of the run of this mission's merge on `main` quoted in the report.
- [ ] Two pushes to `main` in a row both run to the end, shown by two run links in the report.
- [ ] A pull request still cancels its own older run, shown by a run link where a second push cancelled the first.
- [ ] `work/FLOW.md` names the update-before-merge rule and the `update-branch` call, shown by the diff.
- [ ] The report maps each checklist line to the run or command that proves it.

## Notes for the coder

- Needs nothing. The workflow cannot be tested locally: prove it on the pull request and on `main` after the merge, and say which lines can only be proven after the merge.
- Name the branch `claude/mis-0273-...` so CI runs `check mission`.
