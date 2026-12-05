# Plan: missions for DEC-0100 to DEC-0103

Replaced by `plan-dec-0104-to-dec-0107.md`: DEC-0104 and DEC-0105 superseded DEC-0100 and DEC-0101 and moved the server from Cloudflare to a self-hosted Rust binary.

Eight missions implement the factory server, its sync engine, the queue and the runners. The human accepted DEC-0100 to DEC-0103 on 2026-12-04; the `mission.md` files are written next, from this cut. Each mission is a vertical slice sized for one to two agent-days and one pull request, as in `plan-dec-0063-to-dec-0092.md`. Numbers are given when the missions are written.

## Missions

| # | Mission | Decisions | Main modules | Needs |
| --- | --- | --- | --- | --- |
| S1 | **The project server.** A self-contained `server/` Worker in TypeScript with one Durable Object per project (SQLite schema of events, snapshots and sequential identifiers), R2 for drives and logs, `minifactory-model` in wasm judging every write, human, runner and job tokens, GraphQL queries and mutations, the Deploy to Cloudflare button, tests under `wrangler dev`. | DEC-0100 | new `server/`; new crate `minifactory-wasm` (bindings only) | |
| S2 | **The store as a trait, and the remote store.** A `Store` trait the CLI uses everywhere; the git-refs store behind it unchanged; a remote implementation over GraphQL; `minifactory project add`, `login`; `overview` by server. | DEC-0100 | `minifactory-store`; cli `project`, `overview`, every caller of the store | S1 |
| S3 | **Import and export.** `minifactory project import` moves a git-refs project to a server, refs, drives and logs, and checks that every snapshot replays the same; `minifactory project export` writes a git bundle and a JSONL of every event. | DEC-0100 | cli `project`; `minifactory-store` | S2 |
| S4 | **The sync engine.** `bootstrap`, `mutate`, `delta` over WebSocket with hibernation; `syncId`; sync groups; the CLI's SQLite cache and queue of pending mutations; replay after a delta; refusal and undo; tests that cut the connection at every step. | DEC-0101 | `server/` sync; cli cache | S2 |
| S5 | **Live views.** `minifactory view` and `overview` read the cache and redraw on each delta, with no polling; a pending action shows as pending. | DEC-0101 | `cli/view`, `cli/overview` | S4 |
| S6 | **The queue and the flow on the server.** Jobs created from the flow, their needs and priorities; lease, heartbeat, expiry and requeue; matching; budget as capacity; merge through a GitHub App on a valid verdict with green checks; check runs by webhook. | DEC-0102 | `server/` queue, flow, github | S1 |
| S7 | **Machines and local runners.** `machine.toml`, `minifactory machine setup` and `show`, `minifactory runner start` with weighted priorities across projects, `local` pools for `claude-code` and `codex`, drives and logs uploaded to R2, leases returned on stop. | DEC-0103 | cli `machine`, `runner`, `run` | S2, S6 |
| S8 | **Cloud runners and the MCP endpoint.** A spike first: start and follow a Claude Code cloud session from a program, end to end; if it works, the `cloud` kind with job tokens only. Then the server's remote MCP endpoint, so Claude can read the project and launch work. | DEC-0100, DEC-0103 | cli `runner`; `server/` mcp | S7 |

## Waves

| Wave | Missions in parallel |
| --- | --- |
| 1 | S1 |
| 2 | S2, S6 |
| 3 | S3, S4, S7 |
| 4 | S5, S8 |

## What these missions retire

- Counter refs, the store-wide lock for shared state, refs of sessions and logs, and DEC-0020's push of every drive save. Each goes in the mission that replaces its use, and the git-refs store stays only behind the trait for import and export.
- The foreground orchestrator of DEC-0021, once S6 and S7 run a mission end to end.

## Open points for the human

- Whether one deployment may later hold several projects (DEC-0100).
- Whether a Claude Code cloud session can be started from a program in a way the project may rely on (S8 checks it first).
- The order against the missions of `plan-dec-0063-to-dec-0092.md`: these missions change the store under the ones still to come, so the later of those waves would be written against the trait of S2.
