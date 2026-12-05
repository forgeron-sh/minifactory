# Plan: missions for DEC-0104 to DEC-0107

Nine missions build the self-hosted factory server, its protocol and sync engine, the queue, the runners, the MCP endpoint and the shared warehouse. They replace the plan of `plan-dec-0100-to-dec-0103.md`, which targeted Cloudflare. MIS-0146 is `ready`; the others stay `draft` until the missions they need are merged. Each is a vertical slice sized for one to two agent-days and one pull request, as in `plan-dec-0063-to-dec-0092.md`.

## Missions

| Mission | Outcome | Decisions | Needs |
| --- | --- | --- | --- |
| MIS-0146 | `minifactory-server` binary: data directory, several projects, one SQLite database and one writer per project, the model judging every write natively, `syncId`, identifiers, tokens and the gate rule, files on disk with caps, HTTP routes, TLS rule; `minifactory-protocol` crate | DEC-0104, DEC-0105 | |
| MIS-0147 | the state behind a trait, git-refs store unchanged behind it, remote store speaking the protocol, `project add`, `login`, `MINIFACTORY_TOKEN`; CLI tests against an in-process server | DEC-0104 | MIS-0146 |
| MIS-0148 | `project import` and `export`, `minifactory-server backup`, static binaries, container image, systemd unit, `docs/self-hosting.md` | DEC-0104 | MIS-0147 |
| MIS-0149 | sync engine: `bootstrap`, `mutate`, `delta` over one WebSocket; the CLI's SQLite cache and queue; idempotent mutations; tests that cut the connection | DEC-0105 | MIS-0147 |
| MIS-0150 | view and overview from the cache, redrawn on deltas, pending actions shown | DEC-0105 | MIS-0149 |
| MIS-0151 | `next_step` moved to the model; jobs, leases, matching, budget; `CodeBackend` trait with GitHub behind it; webhooks and merges | DEC-0102, DEC-0107 | MIS-0146, MIS-0127 |
| MIS-0152 | `machine.toml`, named agents, `runner start` with weighted priorities, `local` pools | DEC-0103 | MIS-0147, MIS-0151 |
| MIS-0153 | MCP endpoint on the server; spike on Claude Code cloud sessions, then the `cloud` kind on go | DEC-0105, DEC-0103 | MIS-0149, MIS-0152 |
| MIS-0154 | warehouse per project on the server in DuckDB, events sent from a spool, `events query` on the server | DEC-0106 | MIS-0125, MIS-0146, MIS-0149 |

## Waves

| Wave | Missions in parallel |
| --- | --- |
| 1 | MIS-0146 |
| 2 | MIS-0147, alone |
| 3 | MIS-0148, MIS-0149, MIS-0151 |
| 4 | MIS-0150, MIS-0152, MIS-0154 |
| 5 | MIS-0153 |

## Ordering against MIS-0126 to MIS-0145

- MIS-0146 adds two crates and changes nothing else: it runs beside the first plan.
- MIS-0147 runs alone, since it routes every CLI command through the trait. After it, the first plan's remaining drafts are re-read to write through the trait, with no change of scope.
- MIS-0151 waits for MIS-0127, which changes the flow it moves, and for MIS-0147, which touches `orchestrate.rs` too.

## What these missions retire

- Counter refs, the store lock for shared state, refs of sessions and logs, DEC-0020's push of every drive save: each in the mission that replaces its use. The git-refs store stays behind the trait for existing projects, import and export.
- DEC-0021's foreground orchestrator, once MIS-0151 and MIS-0152 run a mission end to end.
- The `duckdb` binary on the CLI's machine, for server projects, with MIS-0154.

## What the Cloudflare plan had that this one drops

- The `minifactory-wasm` crate: the server calls the model natively. A website may bring wasm back for its own cache (DEC-0105), in its own mission.
- The TypeScript Worker, npm, wrangler and `wrangler dev` in CI.
- GraphQL: the protocol crate is the contract.

## Open points for the human

- Whether a Claude Code cloud session can be started from a program in a way the project may rely on (MIS-0153 checks it first).
- When the website gets its decision, and in which stack (DEC-0105 leaves it open).
