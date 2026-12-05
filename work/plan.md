# Plan: one sequence of waves to the decided model on the project server

This is the only plan. It replaces `plan-dec-0063-to-dec-0092.md`, `plan-dec-0100-to-dec-0103.md` and `plan-dec-0104-to-dec-0107.md`, which git history keeps. It orders every mission still to run, MIS-0126 to MIS-0154, so that the server comes first and the model is built once, on the server (DEC-0109).

## Where things stand on 2026-12-05

| Done (merged) | What it gave |
| --- | --- |
| MIS-0001 to MIS-0122 | the CLI, the model, the git-refs store, the view of PR #100 |
| MIS-0123 | the factory shell: sidebar, keys, boards, Inbox (DEC-0076, 0081, 0082, 0083) |
| MIS-0124 | no lanes, `check mission` in CI (DEC-0085) |
| MIS-0125 | the local event warehouse and the `cli` source (DEC-0090); MIS-0154 moves it to the server |

Decisions DEC-0063 to DEC-0099 and DEC-0102 to DEC-0109 are accepted. DEC-0100 and DEC-0101 (Cloudflare) are superseded by DEC-0104 and DEC-0105; their plan is dropped. DEC-0108 fixes the server's stack. DEC-0109 makes the server the only store and removes the git-refs store.

## What changed in the missions

| Mission | Change | Why |
| --- | --- | --- |
| MIS-0127 | rewritten: the pull request flow runs on the server, behind the code backend, by webhook | DEC-0109, DEC-0107; the local `gh` version would be thrown away by MIS-0151 |
| MIS-0147 | rewritten: the CLI is a client only, no store trait, git-refs state code deleted | DEC-0109 |
| MIS-0148 | import of git-refs projects and the git bundle dropped; export is JSONL and files | DEC-0109 |
| MIS-0151 | the code backend and merge moved to MIS-0127; `orchestrate` claims jobs | MIS-0127 now holds them |
| MIS-0130 | the `checks` source dropped; the page reads the runs the server records | DEC-0106: check runs come by webhook |
| MIS-0154 | the local engine is removed; check runs enter the warehouse | DEC-0106, DEC-0109 |
| every other draft | a section "Since DEC-0109": store means server, no data migration before release 1 | DEC-0109 |

Nothing is cancelled outright: every decision of DEC-0063 to DEC-0092 still needs its mission. What is cancelled is work inside missions: the second store, the import of refs, every migration of stored notes, initiatives and traps, the `checks` source, and the local GitHub calls.

## Waves

A wave starts when every mission it needs is merged. Before a wave starts, its drafts are refreshed against `main` (context, touches, checklist) and set `ready`. Mission branches are named `claude/mis-NNNN-...` so CI runs `check mission`.

| Wave | Missions in parallel | Needs |
| --- | --- | --- |
| 1 | MIS-0146 the server and the protocol crate | |
| 2 | MIS-0147 the CLI is a client of the server, alone | 0146 |
| 3 | MIS-0127 pull request flow on the server | 0147 |
| | MIS-0149 sync engine, cache and queue | 0147 |
| | MIS-0148 export, backup, packaging | 0147 |
| | MIS-0126 deliveries and strategic initiatives | 0147 |
| 4 | MIS-0150 live views | 0149 |
| | MIS-0154 warehouse on the server | 0127, 0149 |
| | MIS-0128 factory Settings and gate policies | 0126, 0127 |
| 5 | MIS-0151 queue, leases, `next_step` in the model | 0127, 0128 |
| | MIS-0129 tickets | 0126, 0127, 0128 |
| | MIS-0130 Checks page and PR tabs | 0127, 0150 |
| | MIS-0131 `agents` namespace | 0127, 0128 |
| 6 | MIS-0152 machines and local runners | 0128, 0151 |
| | MIS-0132 questions are tickets | 0128, 0129 |
| | MIS-0134 review pipeline | 0127, 0129 |
| | MIS-0135 agent tool, transcript and git sources | 0131, 0154 |
| 7 | MIS-0153 MCP endpoint and cloud runners | 0149, 0152 |
| | MIS-0133 decisions with deltas, the Product | 0126, 0129, 0132 |
| 8 | MIS-0136 Architecture and pitfalls | 0133 |
| | MIS-0142 releases | 0127, 0128, 0129, 0133 |
| 9 | MIS-0137 research, end of notes | 0129, 0131, 0132, 0136 |
| 10 | MIS-0138 shaping: pitches and sketches | 0126, 0129, 0131, 0133, 0137 |
| | MIS-0140 context brief and injection | 0133, 0134, 0136, 0137 |
| 11 | MIS-0139 Production, Health, Cost | 0130, 0134, 0135, 0138, 0154 |
| | MIS-0141 the Bench | 0131, 0133, 0136, 0137, 0138 |
| 12 | MIS-0143 friction, mailbox, inspection | 0125, 0131, 0134, 0139 |
| 13 | MIS-0144 classified signals, clusters | 0135, 0139, 0140, 0143 |
| 14 | MIS-0145 replay set, improvements | 0128, 0139, 0143, 0144 |

After wave 2 nothing of the factory's state is in git refs. After wave 7 everything DEC-0104 to DEC-0108 decides runs: the server, the client, sync and live views, export and backup, the pull request flow, the queue, runners, MCP and the shared warehouse. Waves 3 to 7 already carry the first model missions; waves 8 to 14 finish the model of DEC-0063 to DEC-0092 on that server.

Missions in one wave touch different modules. They still add lines to a few shared places (`cli.rs`, the model's `lib.rs` and `id.rs`, the protocol's command enum, the server's router, the view's page table); the second to merge rebases on the first.

## Retired as the waves land

| What | Retired by |
| --- | --- |
| state in `refs/minifactory/`, counter refs, the store lock, `sync`, `fetch`, `push`, drives and logs in refs (DEC-0006, 0009, 0020, 0034) | MIS-0147 |
| the local merge and `checks.toml` on the merged result | MIS-0127 |
| DEC-0021's foreground orchestrator | MIS-0151 and MIS-0152 |
| the `duckdb` binary on the CLI's machine | MIS-0154 |
| notes `DEF`, `DBT`, `RSK`, `ALR`, `NTE`, `QST`, `TRP`, `RES`, `WAT` | MIS-0129, 0132, 0136, 0137 (model changes only, DEC-0109) |
| the initiative of DEC-0048 | MIS-0126 (becomes a delivery) |
| `minifactory agents` writing `AGENTS.md`, `minifactory instructions` | MIS-0131 |
| `agent.toml`'s role-to-model map | MIS-0128 |

## Decisions covered

| Decision | Missions |
| --- | --- |
| DEC-0063 delivery and initiative | MIS-0126 |
| DEC-0064 pull request | MIS-0127 |
| DEC-0065 tickets | MIS-0129 |
| DEC-0066 questions | MIS-0132 |
| DEC-0067 notes retired | MIS-0129, MIS-0136, MIS-0137 |
| DEC-0068 decision template and delta | MIS-0126, MIS-0133, MIS-0138 |
| DEC-0069 Product | MIS-0133, MIS-0140 |
| DEC-0070 Architecture | MIS-0136, MIS-0140 |
| DEC-0071 Research | MIS-0137 |
| DEC-0072 pitches and sketches | MIS-0138 |
| DEC-0073 Health and Cost | MIS-0139, MIS-0144, MIS-0145 |
| DEC-0074 Settings and gates | MIS-0128 |
| DEC-0075 Bench | MIS-0141 |
| DEC-0076, 0081, 0082, 0083, 0084 view | MIS-0123, then each page's mission |
| DEC-0077 releases | MIS-0142 |
| DEC-0078 Checks page | MIS-0130 |
| DEC-0079 Production and Health | MIS-0139, MIS-0143, MIS-0144 |
| DEC-0080 Cost | MIS-0139 |
| DEC-0085 no lanes | MIS-0124 |
| DEC-0086 review pipeline | MIS-0134, MIS-0139 |
| DEC-0087 telemetry | MIS-0125, MIS-0135, MIS-0144 |
| DEC-0088 optimizer and replay | MIS-0145 |
| DEC-0089 living knowledge | MIS-0133, MIS-0136, MIS-0140 |
| DEC-0090 warehouse | MIS-0125, MIS-0154, MIS-0135, MIS-0143 |
| DEC-0091 friction and inspection | MIS-0143 |
| DEC-0092 `agents` namespace | MIS-0131 |
| DEC-0102 queue and leases | MIS-0151 |
| DEC-0103 machines and runners | MIS-0152, MIS-0153 |
| DEC-0104 server | MIS-0146, MIS-0147, MIS-0148 |
| DEC-0105 protocol and sync | MIS-0146, MIS-0149, MIS-0150, MIS-0153 |
| DEC-0106 warehouse on the server | MIS-0154 |
| DEC-0107 code backend | MIS-0127 |
| DEC-0108 server stack | MIS-0146, MIS-0147, MIS-0149, MIS-0153 |
| DEC-0109 one store | MIS-0147, MIS-0148, then every mission |

## Open points for the human

- Whether a Claude Code cloud session can be started from a program in a way the project may rely on: MIS-0153 checks it first.
- When the website gets its decision, and in which stack (DEC-0105 leaves it open).
- When release 1 is cut: from then on, model changes carry data migrations (DEC-0109).
