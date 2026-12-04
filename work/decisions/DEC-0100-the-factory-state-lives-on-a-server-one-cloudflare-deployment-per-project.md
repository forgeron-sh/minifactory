+++
id = "DEC-0100"
title = "The factory's state lives on a server, one Cloudflare deployment per project; the code stays on GitHub; humans and runners hold different tokens, and the server enforces the gates"
status = "proposed"
kind = "architecture"
+++

## Context

DEC-0006 and DEC-0009 keep every entity in git refs, with GitHub as the authority. `docs/research/21-git-refs-limits-and-a-factory-server.md` measured where that stops:

- Local git is never the bottleneck: gix appends 5,000 to 10,000 events a second and lists 50,000 entities in 1.5 s.
- The authority is. Every push receives every ref of the repository, about 77 bytes each, since protocol v2 does not cover push: 3.85 MB per push at 50,000 refs. GitHub recommends at most 6 pushes a minute per repository; DEC-0020's drive saves alone reach it with about 10 agents.
- A counter advanced by compare-and-swap through pushes gives 5.8 numbers a second to 16 writers on a local remote, with 8 failed attempts per number, before any network latency.
- Git cannot push a change to an open view, cannot refuse a write, and cannot keep an agent from passing a human gate: DEC-0006 accepts detecting misuse afterwards.

On 2026-12-04 the human set the direction: the code stays on GitHub; the state and the coordination of the whole factory move to Cloudflare; one Cloudflare deployment is one project; any Minifactory session, on the human's computer, in Claude or on Claude's cloud, adds that server and works with it. Execution stays on runners (DEC-0102).

## Choice

**One deployment, one project.**

- A project is one Cloudflare deployment: a Worker, one Durable Object with SQLite that is the project's authority, and one R2 bucket.
- The Worker's URL is the project's identity. The project records the GitHub repository of its code.
- It is created with a "Deploy to Cloudflare" button from a self-contained `server/` folder of this repository. Wrangler deploys it too, and `wrangler dev` runs it locally for tests.

**What the server holds.**

- Every entity the store holds today, with its events and its snapshot: missions, milestones, fixes, decisions, tickets, sessions, initiatives, deliveries, the Product, the Architecture, research, pitches, releases, Settings.
- Events stay append-only, and the snapshot of an entity is still derived from its events, as DEC-0009 says. Only the medium changes: rows instead of commits.
- Identifiers stay global and sequential per type (`MIS-0001`). The Durable Object allocates them in the same transaction as the creation, so no number is ever contended or reused. The counter refs go.
- Drives and session logs go to R2, one object per saved file. A drive keeps its caps (DEC-0018) and its saves.
- The event warehouse stays local (DEC-0090). Sharing its aggregates is left to a later decision.

**What stays on GitHub.** The code, branches, pull requests, Actions checks and merges (DEC-0064). The server receives GitHub's webhooks for check runs and pull requests; nothing of the factory is written to the code repository except what DEC-0006 already puts in the tree.

**The rules run on the server.** The server loads `minifactory-model` compiled to wasm and refuses any write the model refuses, with the model's message. The server is written in TypeScript; the model stays the only place a rule is written.

**Identity.**

| Token | Held by | May pass a human gate | Scope |
| --- | --- | --- | --- |
| human | a person, after `minifactory login` | yes, actor `human` (DEC-0010) | the project |
| runner | a machine's runner process (DEC-0103) | never | claims and returns jobs |
| job | one session a runner launched | never | the entities of that one job |

- A human driving an agent from Claude passes a gate with the human's own token, which DEC-0010 already counts as `human`.
- A session started by a runner holds only a job token, so it cannot pass a gate even if it removes its role marker. DEC-0035's check of the role marker becomes a second line, not the guarantee.

**Transports.**

- GraphQL over HTTP for queries and mutations, and over WebSocket for the sync of DEC-0101.
- A remote MCP endpoint on the same Worker, carrying the same operations with the caller's token, so Claude can read the project and launch work. It is one more transport, as DEC-0007 and the direction say, with no rule of its own.
- The CLI stays the interface of agents and humans (DEC-0040). It talks to the server instead of git.

**The CLI and the projects.**

- `minifactory project add <url>` records a project in the user's configuration directory (DEC-0013); `minifactory login <url>` gets a human token.
- `minifactory overview` (DEC-0030) lists projects by server instead of by repository.
- The store becomes a trait in the CLI. The git-refs implementation is kept only to import an existing project and to export one (`minifactory project export` writes a git bundle and a JSONL file of every event), so no project is ever locked in.

**What this replaces.** If accepted, this decision amends:

- DEC-0006: state no longer lives in git refs; what runs against the code stays in the tree.
- DEC-0009: one entity is still one identity with its own events, now a row set on the server; counters are server transactions.
- DEC-0016, DEC-0020, DEC-0039 and DEC-0044: sessions, heartbeats, drive saves and logs are written to the server and to R2, not to refs.
- DEC-0034: the store lock no longer guards shared state; the Durable Object's transactions do.
- DEC-0030: the overview lists servers.

## Consequences

- Multiplayer has an authority built for it: one writer in order, transactions, live updates, and gates the server enforces.
- Cost, from published prices: about 5 USD a month for the Workers Paid plan, and up to about 10 USD for 10 humans and 40 agents after a year. The free plan is enough for one human, but it stops writes for the rest of the day once a daily quota is reached.
- Limits that matter: one Durable Object is single-threaded with a soft limit of about 1,000 requests a second, against an estimated 10 to 20 at peak for 40 agents; 10 GB per Durable Object, about 1 GB a year at 800 missions a month; 8 MB per row, so logs and drive files never go in the database.
- Lock-in: Durable Objects is proprietary. The export command, the store trait and the model in its own crate bound the cost of leaving.
- Working without a network becomes a cache with queued writes (DEC-0101). It already stopped short of delivering, since DEC-0064 needs GitHub to merge.
- This repository keeps its plain files (DEC-0001).
- The near-term fixes of the research to the git store (archiving merged missions, fewer pushes) are not worth doing if this decision is accepted, except as a bridge while the server is built.
- Open for the human: whether one deployment may later hold several projects (one Durable Object each), which the architecture allows at no cost.
