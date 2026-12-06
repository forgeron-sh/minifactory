+++
id = "DEC-0118"
title = "`main` is built and tested whole after every merge, and a pull request merges only on a head that contains the current `main`"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0099 scopes the CI to the crates a change touches. On a pull request that is sound only if the base is current. Two pull requests green against the same base can break each other once both merged (a test of the model that stops compiling after a change to the server, found on 2026-12-06 after MIS-0187), and the run on `main` after the merge looked only at the last commit's files, so nothing saw it. `cancel-in-progress` also cancels the run of an older merge when a newer one arrives, which hides exactly that failure. The human delegated decisions in this thread, so this is accepted by Claude in the human's name.

## Choice

- A push to `main` runs the whole CI: scope `ALL`, every crate's tests. Runs on `main` are never cancelled by a newer push (the concurrency group cancels only on pull requests).
- A run on `main` that fails is fixed before the next merge, which DEC-0099 already said, and it now fails because the scope is whole.
- A pull request is merged only on a head that already contains the current `main`: when `main` moved since the head's last green run, the branch is updated from `main` (`update-branch`) and the CI of the new head must pass before the merge. This is the rule of whoever merges (the human, or the coordinator under delegation); it needs no repository setting, and the human may turn on "require branches to be up to date" as well.
- DEC-0099 stands for the rest: one job, hosted runners, cache.

## Consequences

- A merge costs one whole run on `main` (about 7 minutes) and, when `main` moved, one more run on the pull request. Both are accepted for a `main` that builds.
