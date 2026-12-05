+++
id = "DEC-0102"
title = "Work waits in one queue per project on the server; runners claim jobs on a lease that a heartbeat renews; the server matches a job to a runner by its needs, the project's priority and the budget"
status = "accepted"
amended_by = ["DEC-0104", "DEC-0110", "DEC-0111"]
kind = "architecture"
+++

## Context

Today the orchestrator runs in the foreground on the human's machine, one per repository (DEC-0021), with up to three building agents on a 4-core machine (DEC-0097). `run` launches one session in a worktree and records its heartbeats in refs (DEC-0016).

DEC-0100 puts the factory's state on one server per project. On 2026-12-04 the human set how work is executed:

- Execution is always done by runners, wherever they are: the human's computer, Cloudflare, Claude's cloud, or anywhere else.
- There is one queue of what waits for a runner.
- Each machine declares how many runners it can host.
- A machine that only starts Claude cloud sessions can host many, since the work runs in the cloud.

## Choice

**Jobs.**

- A job is one session to run:
  - a role on a mission (`author`, `coder`, `reviewer`, `fixer`, and the finders and verifiers of DEC-0086);
  - or a factory agent on the project (DEC-0092).
- The server creates jobs from the flow, as the orchestrator does today. A mission made ready gets a coder job; a pull request with green checks gets a review job; a verdict that is not valid gets a fix job.
- Human gates create no job. They wait in the inbox for a human token.
- A job states its needs:
  - the role and the model, from Settings (DEC-0074) or from the mission (DEC-0008);
  - the agent tool, such as `claude-code` or `codex`;
  - whether it builds and tests the code;
  - its priority, and its budget.

**One queue per project.** The queue is a table in the project's Durable Object. A job is `queued`, `leased`, `done`, `failed` or `cancelled`, and every change is an event like any other (DEC-0101).

**Claiming.**

- A runner asks for work with its runner token and what it offers (DEC-0103).
- In one transaction, the server picks the oldest job of the highest priority whose needs this runner meets, and hands it out on a lease: a job token (DEC-0100) and an expiry.
- Two runners therefore never get the same job.

**The lease.**

- The runner renews the lease with a heartbeat, which replaces DEC-0016's heartbeat in refs. Default: every 60 s, expiring after 5 missed minutes.
- A lease that expires marks the session `lost` and puts the job back in the queue. The mission's branch on GitHub and its drives on the server keep what was already saved, so the next runner resumes the job.
- A runner that ends a job reports `done` or `failed` with the session's end and log, in one mutation, as DEC-0044 asks.

**Matching.**

| Need of the job | Offer of the runner |
| --- | --- |
| agent tool and model | the tools and models the runner can launch |
| builds and tests the code | a `local` or `container` runner; a `cloud` runner when its environment builds the project |
| project | a project the machine serves, with its priority there (DEC-0103) |

**Budget is a capacity.**

- Each heartbeat reports tokens, minutes and cost so far.
- The server stops handing out jobs of a project once its budget for the period is spent (DEC-0080), and says so in the inbox.
- A job past its own budget is ended at its next heartbeat and goes to the human.

**The server drives the flow.**

- What DEC-0021 asks of the orchestrator now runs on the server: merge only a valid verdict on green checks, and never a human gate.
- The server merges through the GitHub API with a GitHub App installed on the project's repository, its key kept as a Worker secret. It receives check runs by webhook.

## Consequences

- Any number of machines can serve one project, and any machine can serve several projects. The server needs no knowledge of where a runner runs.
- A crashed or disconnected runner costs at most one lease before its job runs elsewhere.
- DEC-0021's foreground orchestrator and DEC-0097's limit of three building agents become settings of the machine (DEC-0103), not rules of the factory.
- The server needs a GitHub App and its secret. Losing that key means losing the right to merge, not the state of the factory.
- Cloudflare Queues is not used. It pushes messages to a consumer, while this queue must match a job to the capacity a runner offers, inside the transaction that leases it.
