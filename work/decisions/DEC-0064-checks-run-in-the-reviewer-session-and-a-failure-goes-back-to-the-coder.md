+++
id = "DEC-0064"
title = "The checks run as jobs in the reviewer's session on the merged result, the CLI records the result at its commit, and a failure goes back to the coder"
status = "proposed"
kind = "architecture"
+++

## Context

DEC-0023 makes the orchestrator run the checks of `.minifactory/checks.toml`, in order, in a temporary worktree of the merged result. DEC-0042 holds a mission whose checks fail on that result, with an Inbox item. The CI of GitHub runs the same commands again on each pull request.

On 2026-12-04 the human set the direction: nothing runs on the human's computer, the agents run in Claude's cloud sessions, and a small server runs the orchestrator. Depending on Claude is accepted, to move fast. GitHub's runners cost too much to be the place where the checks run.

Three things follow:

- The orchestrator's server is small: building and testing there would make it the bottleneck.
- A cloud session starts from a fresh clone. A session given to the checks alone would pay a cold build that the reviewer's session pays anyway, since DEC-0002 has the reviewer run the checks on the final code.
- A check that fails on the merged result is work for the coder, not a question for the human. Today it waits in the Inbox until the human sends it back.

## Choice

**Jobs.** `checks.toml` lists jobs instead of an ordered list. A job has:

- a `name`;
- a `run`: a program and its arguments, run without a shell, as in DEC-0023;
- `needs`: the jobs it waits for (none by default);
- `if`: a condition on the mission or on the files the merge changes;
- `matrix`: values to run the job once for each;
- `timeout_seconds`.

The jobs that need nothing start together, and a job starts when all it needs has passed. A job whose `if` is false is skipped and counts as passed for what needs it. When a job fails, the jobs that need it are cancelled, and the run fails once nothing else is running.

**Where.** The reviewer merges the base into the mission branch in its session. It runs `minifactory checks --record` there, before it judges the diff. The CLI runs the jobs and writes the result to `refs/minifactory/checks/<commit>`: each job's state, duration and the end of its output. The agent only starts the command.

**The merge.** The orchestrator moves the base only to a commit that has a passing record. It then moves the base by fast-forward (DEC-0024) and runs nothing itself. A record at another commit does not count.

**A failure.** When the checks fail, the reviewer's verdict is not valid. Its fix brief (`write-fix-brief`) states the failing job, the cause it reads in the output, and the items to fix. It is worked as a fix round, with the rounds of DEC-0021: the coder for rounds 1 and 2, a fresh fixer for round 3. A failure creates no Inbox item; a mission still failing after round 3 stops with one, as DEC-0021 says.

## Consequences

- This decision amends four decisions:
  - DEC-0021 on where the orchestrator runs: a server, with the sessions in the cloud, and no longer on the human's machine;
  - DEC-0023 on where the checks run and on the format of `checks.toml`;
  - DEC-0042 on a check that fails on the merged result;
  - DEC-0002 on what the reviewer does first.
- The CI of GitHub no longer gates a merge. A repository may keep it to run `minifactory checks` on a release tag.
- The prefix `CHK` names a check run.
- The view gets a Checks page under Factory, and a Checks tab in a mission (`docs/prototypes/factory-shell.py`).
- To check before building:
  - that a cloud session can push `refs/minifactory/*`;
  - how the orchestrator follows a cloud session to its end, since `claude --cloud` returns at once.
- A reviewer that does not run the checks leaves no record, so the orchestrator does not merge: skipping the checks cannot let a merge through.
