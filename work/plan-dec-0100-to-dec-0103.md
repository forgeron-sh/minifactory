# Plan: missions for DEC-0100 to DEC-0103

Eight missions, MIS-0146 to MIS-0153, implement the factory server, its sync engine, the queue and the runners that DEC-0100 to DEC-0103 decide (accepted on 2026-12-04). Each is a vertical slice sized for one to two agent-days and one pull request, as in `plan-dec-0063-to-dec-0092.md`. All are `draft` until the human validates them.

## Missions

| # | Mission | Decisions | Main modules | Needs |
| --- | --- | --- | --- | --- |
| MIS-0146 | **The project server.** A self-contained `server/` Worker in TypeScript with one Durable Object per project (SQLite schema of events, snapshots and sequential identifiers), R2 for drives and logs, `minifactory-model` in wasm judging every write, human, runner and job tokens, GraphQL queries and mutations, the Deploy to Cloudflare button, tests under `wrangler dev`. | DEC-0100 | new `server/`; new crate `minifactory-wasm` (bindings only) | |
| MIS-0147 | **The store as a trait, and the remote store.** A `Store` trait the CLI uses everywhere; the git-refs store behind it unchanged; a remote implementation over GraphQL; `minifactory project add`, `login`; `overview` by server. | DEC-0100 | `minifactory-store`; cli `project`, `overview`, every caller of the store | MIS-0146 |
| MIS-0148 | **Import and export.** `minifactory project import` moves a git-refs project to a server, refs, drives and logs, and checks that every snapshot replays the same; `minifactory project export` writes a git bundle and a JSONL of every event. | DEC-0100 | cli `project`; `minifactory-store` | MIS-0147 |
| MIS-0149 | **The sync engine.** `bootstrap`, `mutate`, `delta` over WebSocket with hibernation; `syncId`; sync groups; the CLI's SQLite cache and queue of pending mutations; replay after a delta; refusal and undo; tests that cut the connection at every step. | DEC-0101 | `server/` sync; cli cache | MIS-0147 |
| MIS-0150 | **Live views.** `minifactory view` and `overview` read the cache and redraw on each delta, with no polling; a pending action shows as pending. | DEC-0101 | `cli/view`, `cli/overview` | MIS-0149 |
| MIS-0151 | **The queue and the flow on the server.** Jobs created from the flow, their needs and priorities; lease, heartbeat, expiry and requeue; matching; budget as capacity; merge through a GitHub App on a valid verdict with green checks; check runs by webhook. | DEC-0102 | `server/` queue, flow, github | MIS-0146, MIS-0127 |
| MIS-0152 | **Machines and local runners.** `machine.toml`, `minifactory machine setup` and `show`, `minifactory runner start` with weighted priorities across projects, `local` pools for `claude-code` and `codex`, drives and logs uploaded to R2, leases returned on stop. | DEC-0103 | cli `machine`, `runner`, `run` | MIS-0147, MIS-0151 |
| MIS-0153 | **Cloud runners and the MCP endpoint.** A spike first: start and follow a Claude Code cloud session from a program, end to end; if it works, the `cloud` kind with job tokens only. Then the server's remote MCP endpoint, so Claude can read the project and launch work. | DEC-0100, DEC-0103 | cli `runner`; `server/` mcp | MIS-0152 |

## Waves, against the waves of `plan-dec-0063-to-dec-0092.md`

MIS-0123 is merged and MIS-0124 is in review on 2026-12-05. The two plans run side by side; the order below keeps their conflicts to rebases.

| Wave | Missions | Runs beside | Why there |
| --- | --- | --- | --- |
| A | MIS-0146 | waves 2 and 3 of the first plan | new `server/` folder and new crate only: conflicts with nothing |
| B | MIS-0147 alone | nothing of the first plan | it routes every command of the CLI through the trait, so any mission running beside it would rewrite the same call sites; it needs MIS-0146, and MIS-0127 merged so `run` and `orchestrate` are stable |
| C | MIS-0148, MIS-0149, MIS-0151 | the first plan's next wave | MIS-0151 also needs MIS-0127; from here every mission of the first plan is written against the trait |
| D | MIS-0150, MIS-0152 | the first plan's next wave | MIS-0150 needs MIS-0149; MIS-0152 needs MIS-0151 |
| E | MIS-0153 | the first plan's next wave | needs MIS-0152 |

Missions of the first plan written before wave B (MIS-0128 to MIS-0145 are `draft`) name the git `Store` in their notes. Each one that has not started when MIS-0147 merges is re-read by its author, so that it writes through the trait; its scope does not change.

## What these missions retire

- Counter refs, the store-wide lock for shared state, refs of sessions and logs, and DEC-0020's push of every drive save. Each stops being used on server projects in the mission that replaces it. Git-refs projects keep working through the trait meanwhile; removing them, so the git-refs store serves only import and export as DEC-0100 says, is a later mission once existing projects are imported.
- The foreground orchestrator of DEC-0021, once MIS-0151 and MIS-0152 run a mission end to end.

## Open points for the human

- Whether one deployment may later hold several projects (DEC-0100).
- Whether a Claude Code cloud session can be started from a program in a way the project may rely on (MIS-0153 checks it first, in a spike).
- When git-refs projects stop being accepted, after MIS-0148 lets existing projects move.
