+++
id = "DEC-0019"
title = "Roadmap: an orchestrator CLI with an interactive terminal view, then a multi-project hypervision; no web board in Minifactory"
status = "accepted"
kind = "process"
+++

## Context

The CLI now records the work, runs one agent session at a time (`run`) and lets a human read and gate everything. Chaining missions (launch the coder, then the reviewer, merge or send a fix brief, start the next mission) is still done by hand or by a supervising agent. On 2026-11-25 the human set the order of what comes next and what stays out, and accepted this decision in the same instruction.

## Choice

1. **The orchestrator, first.** A CLI mode that runs the flow on its own for one repository: it launches the role each mission's state calls for, waits, reads the verdict, starts the next mission, within limits the human sets. An agent with the author's skills, which does not need to know the codebase, helps the human write and queue missions and steer the flow. An interactive terminal view shows what runs, what waits on the human (the inbox), and what is queued, in the spirit of `docker ps` and of Linear's lists.
2. **The hypervision, second.** The same view across several local repositories in one terminal, moving between projects with the arrow keys, with an overview of all of them. It may be a separate command or binary.
3. **No web board in Minifactory.** A website or interactive board belongs to Factory, a larger product, later. A read-only web app over the refs (for example on Cloudflare) is not built here for now.

## Consequences

- The next missions after the questions mission (DEC-0017) design and build the orchestrator, then its terminal view, then the hypervision.
- What a supervising agent does by hand today (launch, check, merge, chain) is the specification of the orchestrator.
- Each step needs its own decisions before its missions: what the orchestrator may merge on its own, how many sessions run at once, where it runs.
