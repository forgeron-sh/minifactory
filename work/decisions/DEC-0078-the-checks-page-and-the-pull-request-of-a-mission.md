+++
id = "DEC-0078"
title = "The view shows the checks as GitHub Actions does: a Checks page of workflow runs, a run as a graph of its jobs with their logs, and a mission's pull request and checks in two tabs"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0064 sends every mission through a pull request checked by GitHub Actions, and asks that the view show all of it, so the human never needs GitHub's pages. It does not say how.

The prototype `docs/prototypes/factory-shell.py` draws it. On 2026-12-04 the human asked:

- for the runs to be shown as GitHub Actions shows them, with jobs side by side and conditional jobs;
- for the Checks page to sit under Build;
- for a run's logs to be framed as a drive's files are.

## Choice

**The Checks page**, under Build (DEC-0076), lists the workflow runs of the pull requests minifactory opened, newest first. Each row has:

- the run's number (`#214`);
- its state;
- the mission and its pull request;
- a strip of its jobs, one glyph each;
- what it led to: the review started, a fix round, a cancel.

The page's count is the runs `running` or `failed`. The runs are read from GitHub's API and kept in the store with the mission's events, so the page works offline on what was last read.

**A run** opens over the page, with tabs:

- **Graph**, drawn as GitHub Actions draws a workflow:
  - a column per stage;
  - a line from what a job `needs` to the job;
  - a `matrix` job once per value;
  - a skipped job greyed, with its `if` condition;
  - a failed job in red, with its first failing line.
- **Logs**, in one frame:
  - the jobs on the left, the selected job's command and output on the right;
  - "Jobs" and the job's name in the top border, its number of lines and its state in the bottom border;
  - the lines that failed in red;
  - a running job's output growing as it comes.
- **Sent back**, only when the run sent work back: the fix item, the coder it went to, and the failing job's log as the fix item carries it (DEC-0064: no agent reads it first).
- **ci.yml**: the workflow as it was at the run's head commit, in a frame that names its path and its length.

Its properties: the state, the mission, the pull request and `refs/pull/N/merge`, the head, the base, who pushed, the duration, and what came next. `r` on a failed run asks GitHub to rerun its failed jobs (`gh run rerun --failed`).

**A mission** gets two tabs:

- **PR:** the pull request as minifactory wrote it (title, body, labels), its state, and its review state.
- **Checks:** the runs of its pull request, newest first, each opening as above.

## Consequences

- The view reads GitHub with the same credentials as the orchestrator (DEC-0064). Nothing in the view writes to GitHub, except the rerun the human asks for.
- A failed run shows in the Inbox only when it has not gone back to the coder, which DEC-0064 does by itself. Otherwise the human sees it on the page and acts only if they choose to.
