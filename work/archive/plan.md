# Plan: one sequence of waves to the decided model on the project server

This is the only plan. It replaces `plan-dec-0063-to-dec-0092.md`, `plan-dec-0100-to-dec-0103.md` and `plan-dec-0104-to-dec-0107.md`, which git history keeps. It orders every mission still to run, MIS-0146 to MIS-0236, so that the server comes first and the model is built once, on the server (DEC-0109).

## Where things stand on 2026-12-05

| Done (merged) | What it gave |
| --- | --- |
| MIS-0001 to MIS-0122 | the CLI, the model, the git-refs store, the view of PR #100 |
| MIS-0123 | the factory shell: sidebar, keys, boards, Inbox (DEC-0076, 0081, 0082, 0083) |
| MIS-0124 | no lanes, `check mission` in CI (DEC-0085) |
| MIS-0125 | the local event warehouse and the `cli` source (DEC-0090); MIS-0174 to MIS-0176 move it to the server |

Decisions DEC-0063 to DEC-0099 and DEC-0102 to DEC-0109 are accepted. DEC-0100 and DEC-0101 (Cloudflare) are superseded by DEC-0104 and DEC-0105; their plan is dropped. DEC-0108 fixes the server's stack. DEC-0109 makes the server the only store and removes the git-refs store.

## Slices of a few hours

On 2026-12-05 the human asked to go faster. Every thick mission still to write, MIS-0126 to MIS-0154 except MIS-0146, MIS-0147 and MIS-0150, was cut into slices of one or two milestones, a few hours each and one pull request each, numbered MIS-0155 to MIS-0236. A slice copies its milestones and checklist lines from the thick mission it came from, says which sibling slices hold the rest, and keeps that mission's notes and its section "Since DEC-0109". Checklist lines that only migrated stored notes, initiatives or traps were dropped (DEC-0109). Siblings are cut so that the model and the server come first and the CLI and the view of the same feature can run in parallel after it.

| Former mission | Slices |
| --- | --- |
| MIS-0126 | MIS-0177, MIS-0178, MIS-0179 |
| MIS-0127 | MIS-0155, MIS-0156, MIS-0157, MIS-0158 |
| MIS-0128 | MIS-0180, MIS-0181, MIS-0182 |
| MIS-0129 | MIS-0183, MIS-0184, MIS-0185 |
| MIS-0130 | MIS-0186, MIS-0187 |
| MIS-0131 | MIS-0188, MIS-0189, MIS-0190 |
| MIS-0132 | MIS-0191, MIS-0192, MIS-0193 |
| MIS-0133 | MIS-0194, MIS-0195, MIS-0196, MIS-0197 |
| MIS-0134 | MIS-0198, MIS-0199, MIS-0200, MIS-0201 |
| MIS-0135 | MIS-0202, MIS-0203 |
| MIS-0136 | MIS-0204, MIS-0205 |
| MIS-0137 | MIS-0206, MIS-0207, MIS-0208, MIS-0252, MIS-0253, MIS-0254, MIS-0255 |
| MIS-0138 | MIS-0209, MIS-0210, MIS-0211 |
| MIS-0139 | MIS-0212, MIS-0213, MIS-0214 |
| MIS-0140 | MIS-0215, MIS-0216, MIS-0217, MIS-0218 |
| MIS-0141 | MIS-0219, MIS-0220, MIS-0221 |
| MIS-0142 | MIS-0222, MIS-0223, MIS-0224 |
| MIS-0143 | MIS-0225, MIS-0226, MIS-0227, MIS-0236 |
| MIS-0144 | MIS-0228, MIS-0229, MIS-0230, MIS-0231 |
| MIS-0145 | MIS-0232, MIS-0233, MIS-0234, MIS-0235 |
| MIS-0148 | MIS-0159, MIS-0160, MIS-0161, MIS-0249 |
| MIS-0149 | MIS-0162, MIS-0163, MIS-0164 |
| MIS-0151 | MIS-0165, MIS-0166, MIS-0167 |
| MIS-0152 | MIS-0168, MIS-0169, MIS-0170 |
| MIS-0153 | MIS-0171, MIS-0172 (MIS-0173 folded into MIS-0168) |
| MIS-0154 | MIS-0174, MIS-0175, MIS-0176 |

Follow-ups cut after MIS-0147 was ported (DEC-0110), each depending on the whole of MIS-0147: MIS-0237 (initiative names settle: `SIN` to `INI`, old initiative removed), MIS-0238 (`delivery` and `initiative` commands and the steward), MIS-0239 (`settings` command), MIS-0240 (the four note kinds become tickets), MIS-0241 (the coder is done: push and step), MIS-0242 (the runner wires the OTLP receiver).

Older texts (MIS-0146, MIS-0147, decisions, slice notes) still name former missions; read them through this table.

## Waves

A slice starts as soon as every mission it needs is merged: the wave is its earliest start, computed from the Needs column, not a gate to wait for. Before a slice starts, its author refreshes it against `main` (context, touches, checklist) and sets it `ready`. Mission branches are named `claude/mis-NNNN-...` so CI runs `check mission`. Slices of one wave touch different modules or different functions; they still add lines to a few shared places (`cli.rs`, the model's `lib.rs` and `id.rs`, the protocol's command enum, the server's router, the view's page table), and the second to merge rebases on the first.

| Wave | Mission | Needs |
| --- | --- | --- |
| 1 | MIS-0146 Server: the binary and the protocol crate (running) |  |
|  | MIS-0172 Spike: can a program start a Claude Code cloud session the project may rely on, with go or no-go |  |
|  | MIS-0186 Checks: a workflow file laid out as stages from `needs`, with matrix and `if`, as a pure function |  |
|  | MIS-0250 Check: `check mission` accepts a removed test that the report names under "Tests removed" with a reason |  |
|  | MIS-0256 Instructions: version 3.2.0 and the report section "Tests removed" in the report format |  |
|  | MIS-0257 Store: the dead local merge and its tests removed |  |
|  | MIS-0259 Alerts: the server runs the alert rules of the project over the events it receives |  |
|  | MIS-0260 Events: `report` writes through the spool when a server is named |  |
|  | MIS-0261 Events: the checks run and job event types registered with their schemas |  |
|  | MIS-0263 Show: `show RES-ID` prints the sources and the history through the generic show |  |
|  | MIS-0264 Triage: the steward retired from the model, the server and the CLI, its role becomes `triage` |  |
|  | MIS-0273 CI: a push to `main` runs the whole suite and is never cancelled, and the merge rule says to update the branch first |  |
|  | MIS-0274 Drives: the first load of a drive comes in pages and a large file crosses in chunks |  |
|  | MIS-0275 Drives: the files of a drive are in the export and import, and `drive save` and `restore` work on them |  |
|  | MIS-0276 Workspace: a mission lists its context paths, the pack names them and `start` writes them from the base |  |
|  | MIS-0277 Workspace: the server refuses a pack for a role other than the requesting job |  |
|  | MIS-0278 Runners: the pools of a runner that has gone expire and release the Inbox entry they held back |  |
|  | MIS-0279 Tests: the question ask timing test no longer depends on the wall-clock second |  |
|  | MIS-0280 Skills: `review-contract`, `review-defects` and `verify-finding` carry the Debrief section |  |
|  | MIS-0282 CLI: `minifactory doctor` checks that a machine can run the factory |  |
|  | MIS-0266 Workspace: the pack of files a session reads, composed by the server for a mission and a role |  |
|  | MIS-0269 Drives: the server holds file versions and merges concurrent changes, keeping both when it cannot |  |
| 2 | MIS-0147 Client: the CLI speaks only to the server, git-refs state removed | 0146 |
|  | MIS-0160 Self-hosting: `minifactory-server backup` of a running server, restored by copying the directory back | 0146 |
|  | MIS-0162 Sync: the WebSocket at `/p/<slug>/sync` with bootstrap, mutate, delta broadcast and idempotent mutations, o... | 0146 |
|  | MIS-0174 Warehouse: DuckDB linked into the server, one warehouse per project, build time measured | 0146 |
|  | MIS-0267 Workspace: `minifactory start` writes `.minifactory/` read-only in the worktree, excluded from commits, and refreshes it | 0266 |
| 3 | MIS-0155 Flow: states `checks` and `human`, the change in the model, the code backend with GitHub behind it, and the... | 0147 |
|  | MIS-0159 Self-hosting: export a project to JSONL and files, and import that export into an empty project | 0147 |
|  | MIS-0161 Self-hosting: static binaries, a container image, a systemd unit and `docs/self-hosting.md` | 0147, 0160 |
|  | MIS-0163 Sync: the CLI's SQLite cache per project, deltas applied in order, a gap triggering a bootstrap, pending mu... | 0147, 0162 |
|  | MIS-0168 Runners: `machine.toml`, its validation, named agents, `machine setup` and `machine show` without the server | 0147 |
|  | MIS-0171 MCP: the server's endpoint at `/mcp`, one tool per protocol query and command, judged with the caller's token | 0162 |
|  | MIS-0175 Warehouse: events scrubbed on the machine, written to a spool and sent in batches, deduplicated by the server | 0174, 0147 |
|  | MIS-0177 Deliveries: `DLV` and the strategic `INI` with measure and target in the model and on the server, with thei... | 0147 |
|  | MIS-0180 Settings: one factory Settings record (models, effort, the flow's numbers, gate policies, budget) and `mini... | 0147 |
|  | MIS-0268 Workspace: the role instructions become skills that `start` loads into the worktree | 0267 |
|  | MIS-0270 Drives: every readable drive is loaded by `start` and a watcher keeps its files in sync, telling the agent of conflicts | 0267, 0269, 0274 |
| 4 | MIS-0156 Flow: check runs reach the server by signed webhook or by poll, at the head only, and a passing run moves t... | 0155 |
|  | MIS-0164 Sync: every command reads the cache and writes pending mutations, confirmed or undone by the server, queued... | 0163 |
|  | MIS-0178 Deliveries: `minifactory delivery` and `initiative` commands, and the steward proposing draft deliveries (steward retired by DEC-0114, MIS-0264) | 0177 |
|  | MIS-0182 View: the Settings page cycling gate policies and models | 0180 |
|  | MIS-0183 Tickets: the six ticket types with one status line in the model and on the server, note kinds of those type... | 0177 |
|  | MIS-0188 Agents: every agent declared once with kind, trigger and model from Settings, and `agents list` | 0180 |
|  | MIS-0202 Events: a loopback OTLP receiver per session, the `claude-code` source, and each session's model, tokens an... | 0175 |
|  | MIS-0203 Events: the `transcript` and `git` sources | 0175 |
|  | MIS-0225 Friction: `minifactory report` and the debrief at the end of every skill and instructions file | 0175 |
|  | MIS-0237 Deliveries: the old initiative removed, the strategic initiative takes the name `Initiative` and the id `INI` | 0147, 0177 |
|  | MIS-0239 Settings: `minifactory settings show` and `set`, human only | 0180, 0147 |
|  | MIS-0241 Flow: the coder pushes its branch and writes the step that makes the server open the change | 0155, 0147 |
|  | MIS-0243 Runners: accounts, isolation and tags in `machine.toml`, the model catalog, and the account slot limit | 0168 |
|  | MIS-0249 Self-hosting: the factory's Settings events travel in the export manifest and the import's final check | 0159, 0180 |
|  | MIS-0271 Workspace: `minifactory finish` ends a session and refuses with its reasons while something is unsynced, unpushed or missing | 0270 |
| 5 | MIS-0150 View: the bare `minifactory` view and project list on the cache, redrawn on each delta | 0164 |
|  | MIS-0157 Flow: a failed run is a fix round with the failing jobs and the end of their logs, under DEC-0021's rounds | 0156 |
|  | MIS-0176 Warehouse: `events query` runs on the server read-only with a time limit, check runs enter as events, the l... | 0175, 0156 |
|  | MIS-0189 Agents: `agents <name> run` for factory agents on the project root, with no worktree or branch | 0188 |
|  | MIS-0191 Questions: `QST` tickets routed to the agent that can answer before the human, blocking runs while open | 0183, 0180 |
|  | MIS-0194 Decisions: the template (gain, risk, size, review_if, from) and a delta applied in the acceptance's transac... | 0177, 0183 |
|  | MIS-0199 Review: findings merged, the four tests, tickets for the rest, verdicts as data | 0183 |
|  | MIS-0226 Friction: the mailbox grouping reports, and checkpoints as files checked by `rules check` | 0225 |
|  | MIS-0238 Deliveries: `delivery` and `initiative` commands and the steward proposing draft deliveries (steward retired by DEC-0114, MIS-0264) | 0237, 0178 |
|  | MIS-0240 Tickets: the four note kinds removed, each ticket type with its own prefix | 0183, 0147 |
|  | MIS-0245 Usage: the usage record with its billing, the price table, and valuation as a pure function | 0202, 0175 |
| 6 | MIS-0158 Flow: the reviewer starts on a passing head, a valid verdict merges by squash or waits at `human`, conflict... | 0156, 0157 |
|  | MIS-0179 View: the Initiatives and Deliveries boards, `s` to start a delivery, and their Inbox rows | 0177, 0178, 0238 |
|  | MIS-0187 View: the Checks page, a run's tabs and logs, rerun, and the PR and Checks tabs of a mission | 0186, 0156, 0150, 0157 |
|  | MIS-0190 Agents: `status`, `history`, `instructions` and `agents file`, the old commands moved | 0188, 0189 |
|  | MIS-0192 Questions: assumed past a delay, contradicted later with the missions that relied on them sent back | 0191 |
|  | MIS-0197 View: the Decision and Delta tabs and the Product page | 0194 |
|  | MIS-0204 Architecture: the six entry kinds as cited current state, in deltas, and `CLAUDE.md` rules read into conven... | 0194 |
|  | MIS-0206 Research: `RES` entries with kinds and sources, current or stale, and `research recheck` | 0194, 0189 |
|  | MIS-0212 Warehouse: the views behind Production and Health's exact measures | 0176 |
|  | MIS-0232 Improvements: `minifactory replay` of a frozen mission under a given instructions version and model | 0189 |
|  | MIS-0246 Usage: the `claude-code` adapter tells subscription from metered for each span | 0245 |
| 7 | MIS-0165 Queue: `next_step` moved from `orchestrate.rs` to the model, unchanged in behaviour | 0157, 0158 |
|  | MIS-0184 Tickets: `minifactory ticket`, the status moved by the closing mission, rules on tickets, GitHub issues clo... | 0183, 0158, 0180, 0240 |
|  | MIS-0198 Review: the context pack from the base and the gate that starts a review only on a changed diff | 0158 |
|  | MIS-0219 Bench: the bench entity and its pipeline run by the `bench` agent, with feedback | 0189, 0206 |
|  | MIS-0251 Server tick: a periodic sweep that does what has come due, starting with assuming due questions, as the policy | 0192, 0180 |
|  | MIS-0252 Research: `minifactory research list`, `show` and `new` | 0206, 0147 |
|  | MIS-0254 Settings: the staleness period of each research kind is a Settings key | 0206, 0180 |
|  | MIS-0255 Research: the server reads from the code backend which cited paths changed since the check | 0206, 0155 |
| 8 | MIS-0166 Queue: jobs created by the server's writer, claimed on a lease with a job token, matched by needs, priority... | 0165, 0180 |
|  | MIS-0181 Settings: gate policies `human`, `veto <delay>` and `auto` applied to the merge gate | 0180, 0158, 0178, 0239, 0251 |
|  | MIS-0185 View: the Tickets and Bugs pages and their keys | 0183, 0184 |
|  | MIS-0200 Review: contract and defect finders and one verifier per finding as sessions, configured in `[review]` | 0198, 0199, 0180 |
|  | MIS-0207 Notes: the note family and `minifactory notes` removed, rules counting pitfalls | 0184, 0191, 0204, 0206 |
|  | MIS-0209 Shaping: pitches with appetite and product delta, and a bet that is a decision creating or extending a deli... | 0177, 0194, 0184 |
|  | MIS-0220 Bench: the workshop with the human and the proposed decision with its delta | 0219, 0194, 0204 |
|  | MIS-0227 Friction: the `inspection` agent writing `INS` reports with recommendations as triage tickets | 0226, 0189, 0212, 0184 |
| 9 | MIS-0167 Queue: the server starts each job by itself when a runner is free, the `dispatch` setting, and `run` as a request | 0166 |
|  | MIS-0193 Questions: closed with where the answer goes, the instructions, and the Inbox order | 0191, 0192, 0185 |
|  | MIS-0201 Review: re-review rules and `review.md`, with the review skills | 0200 |
|  | MIS-0210 Shaping: sketches as drives of scope `sketch` with variants the human chooses | 0209 |
|  | MIS-0213 Warehouse: the views behind Cost and the review's measures, the projection and the appetite row | 0176, 0200, 0202, 0209, 0245 |
|  | MIS-0221 View: the Bench board | 0219, 0220 |
|  | MIS-0244 Queue: a job states its model, isolation, billing and tags, and a claim is matched on accounts and pools | 0166, 0243 |
|  | MIS-0262 Docs: `getting-started.md` documents the ticket commands in place of the removed note commands | 0184, 0207 |
| 10 | MIS-0169 Runners: `runner start` claims for several projects by weighted priority within its pools' free slots | 0168, 0166, 0244 |
|  | MIS-0195 Product: features moved by missions, ended entries, `product show` | 0194, 0193 |
|  | MIS-0205 Architecture: components and libraries derived from the code, `architecture check` in CI, and the page | 0204, 0193 |
|  | MIS-0211 Shaping: the `product` agent and the Shaping and Sketches pages | 0210, 0189 |
|  | MIS-0214 View: the Production, Health and Cost pages | 0212, 0213 |
|  | MIS-0253 Research: `research recheck` asks the server to queue a recheck job | 0252, 0166, 0167 |
|  | MIS-0265 Triage: the server queues a `triage` job when tickets wait in triage, and the agent treats them through the gate | 0264, 0181, 0167 |
| 11 | MIS-0170 Runners: a claimed job runs as a session with its job token, saves its drives, heartbeats, finishes and ret... | 0169, 0167, 0182 |
|  | MIS-0258 Architecture: the `CLAUDE.md` import proposed as a decision, and the reviews that found a convention broken counted | 0204, 0199, 0205 |
|  | MIS-0196 Product: `product check` and its step in CI | 0195 |
|  | MIS-0208 View: the Research page and its recheck key | 0206, 0253 |
|  | MIS-0215 Context: `minifactory context` printing a cited brief for a path or a mission | 0195, 0204 |
|  | MIS-0222 Releases: the release entity, its bump and notes from product deltas and closed tickets | 0195, 0184 |
|  | MIS-0236 View: Health's Mailbox and Inspections sections | 0227, 0214 |
| 12 | MIS-0216 Context: the brief injected into each session under a token budget, checked before injection | 0215, 0267 |
|  | MIS-0217 Context: knowledge deltas in reports applied on merge, citations following renames | 0215, 0201 |
|  | MIS-0223 Releases: freeze moving unfinished missions on, and the candidate running every outcome check | 0222 |
|  | MIS-0242 Events: the runner wires the OTLP receiver for each session and records its cost | 0202, 0170, 0245 |
|  | MIS-0272 Runners: the runner runs `start` and the watcher before the agent and the `finish` checks at its end | 0170, 0268, 0271, 0275 |
|  | MIS-0281 End to end: one test drives a ready mission to merged through server, runner, start, watcher, finish, change, checks, review and merge, with fakes | 0272 |
|  | MIS-0283 Docs: `self-hosting.md` walks from an empty machine to a first mission merged by the factory | 0272, 0282 |
|  | MIS-0284 Triage: a ticket carries a recommendation, the sweep accepts a recommended ticket when its gate allows, and the server refuses a risk to an agent |  |
|  | MIS-0285 Triage: the server queues one `triage` job for the project when tickets wait in triage, and a runner claims it with a project token | 0284 |
|  | MIS-0286 Triage: `ticket recommend`, the Inbox row with its keys, and the procedure moved from questions to recommendations | 0284, 0265 |
| 13 | MIS-0218 Context: use counters and proposed ends for entries nobody uses | 0216 |
|  | MIS-0224 Releases: the human cuts, the factory writes the tag and the release, and the Releases board | 0223, 0181 |
|  | MIS-0228 Signals: the human's messages judged under a versioned rubric | 0203, 0216 |
|  | MIS-0247 Usage: the runner stamps each usage record with its account and billing | 0242, 0245, 0246 |
| 14 | MIS-0229 Signals: the monthly labelling task, precision per behaviour and Wilson intervals | 0228 |
|  | MIS-0230 Signals: clusters with causes read from the record | 0228, 0227, 0216 |
|  | MIS-0248 Runners: the `cloud` kind starts Claude Code with `claude --cloud`, the session reports itself over MCP, a silent lease expires | 0170, 0244, 0247, 0171 |
| 15 | MIS-0231 View: rates and clusters in Health | 0229, 0230, 0214 |
|  | MIS-0233 Improvements: the replay set with a held-out third | 0232, 0227, 0230 |
| 16 | MIS-0234 Improvements: `OPT` diffs with declared trials, kept, reverted or inconclusive | 0233 |
| 17 | MIS-0235 Improvements: regression cases on a model change, the 200-line rule, and the view | 0234, 0180, 0214 |

After wave 2 nothing of the factory's state is in git refs. The server's core path (client, sync, live views, pull request flow, warehouse) is done by wave 6, the queue and local runners by wave 10. Cloud runners wait for MIS-0248: the spike MIS-0172 concluded no-go for Claude Code cloud sessions, DEC-0113 makes the kind Claude Code started with `claude --cloud`, which reports itself over MCP, and MIS-0168 refuses `kind = "cloud"` by name until then. The model of DEC-0063 to DEC-0092 is built on that server from wave 3 to wave 17. Waves are short: most slices take a few hours, and a slice starts the moment its needs merge, not when its wave does.

## Retired as the waves land

| What | Retired by |
| --- | --- |
| state in `refs/minifactory/`, counter refs, the store lock, `sync`, `fetch`, `push`, drives and logs in refs (DEC-0006, 0009, 0020, 0034) | MIS-0147 |
| the local merge and `checks.toml` on the merged result | MIS-0158 |
| DEC-0021's foreground orchestrator, `orchestrate`, local `run`, `merge`, `sync`, `view`, `status`, `overview`, `notebook`, `events ingest` (DEC-0110) | MIS-0147 removes the commands, MIS-0167 and MIS-0170 replace the dispatch |
| the `duckdb` binary on the CLI's machine | MIS-0176 |
| notes `DEF`, `DBT`, `RSK`, `ALR`, `NTE`, `QST`, `TRP`, `RES`, `WAT` | MIS-0183, 0191, 0204, 0207 (model changes only, DEC-0109) |
| the initiative of DEC-0048 | MIS-0177 (becomes a delivery) |
| `minifactory agents` writing `AGENTS.md`, `minifactory instructions` | MIS-0190 |
| `agent.toml`'s role-to-model map | MIS-0180 |

## Decisions covered

Missions are named here by their former number; the table of slices above gives the slices of each.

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
| DEC-0111 accounts and capabilities | MIS-0243, MIS-0244 |
| DEC-0113 `cloud` is Claude Code `--cloud` | MIS-0248 |
| DEC-0112 usage, prices and billing | MIS-0245, MIS-0246, MIS-0247, MIS-0213 |

## Open points for the human

- Whether a Claude Code cloud session can be started from a program in a way the project may rely on: MIS-0153 checks it first.
- When the website gets its decision, and in which stack (DEC-0105 leaves it open).
- When release 1 is cut: from then on, model changes carry data migrations (DEC-0109).

## Follow-ups

MIS-0177, MIS-0178, MIS-0180, MIS-0183, MIS-0155 and MIS-0202 each delivered their model and server part and deferred a CLI part until the CLI was ported. MIS-0237 to MIS-0242 carry those parts. MIS-0237 renames the strategic initiative to `Initiative` (`INI`) once the old one is gone; MIS-0238 builds on its names. MIS-0240 gives each ticket type its prefix, so MIS-0184 waits for it.

The roles' models and effort (MIS-0239 milestone 2, not doable before the queue) are carried by the job: MIS-0166 takes them from Settings when it creates a job, and MIS-0170 launches the agent with them and removes the `[models]` table of `agent.toml`. MIS-0244 later widens the job's model to a class with fallback.

MIS-0252 to MIS-0255 are the follow-ups of MIS-0206's report: the `research` commands, `recheck` as a queue request (it waits for MIS-0166 and MIS-0167, and the Research page's `r` key waits for it), the staleness periods in Settings, and reading which cited paths changed from the code backend.

MIS-0256 bumps the instructions to 3.2.0 and updates the report format for MIS-0250's section (it stopped on files outside its touches). It needs nothing.

MIS-0257 removes the store's local merge (`prepare_merge`, `move_base`, `remove_merge_worktree`), dead since MIS-0158 made the server merge, and its tests, listed under "Tests removed" (MIS-0250). It needs nothing.

MIS-0258 finishes what MIS-0204 left unwired: `architecture import-claude-md` proposes the `CLAUDE.md` rules as one decision, and the server counts the reviews whose verified findings name a convention (`broken`, which MIS-0205's lint ticket reads). It needs MIS-0205.

Follow-ups of merged reports: MIS-0259 runs the alert rules on the server (MIS-0176), MIS-0260 sends `report` through the spool (MIS-0176, MIS-0175), MIS-0261 registers the checks event types (MIS-0176), MIS-0262 brings `getting-started.md` to the ticket commands (MIS-0240) and MIS-0263 makes `show RES-ID` carry the sources and history itself (MIS-0252). All but 0262 need nothing; 0262 needs MIS-0184 and MIS-0207.

DEC-0114 drops the steward for a `triage` agent that treats the tickets (everything to do is a ticket). MIS-0264 retires the steward everywhere and renames its role to `triage` (it needs nothing); MIS-0265 gives the agent its job, its Settings keys, its text and the recommendation shown in the Inbox (it needs MIS-0264, MIS-0181 and MIS-0167). MIS-0238 and MIS-0184 merged before the decision with a steward part; MIS-0264 removes it. MIS-0265 also carries the sweep accepting tickets by itself under `auto` and `veto` (MIS-0184's "Not done"), and MIS-0264 carries the instructions bump that MIS-0184 skipped. The rows of MIS-0178 and MIS-0238 above keep their original titles as history.

DEC-0115 to DEC-0117 (2026-12-06) change how a session starts: `.minifactory/` is a workspace of files made for the mission (MIS-0266 the pack on the server, MIS-0267 `minifactory start`), the role instructions are skills loaded there (MIS-0268), drives load by default, are watched and merged by the server (MIS-0269 the merge, MIS-0270 the watcher) and `minifactory finish` refuses while something is unsynced (MIS-0271). MIS-0272 wires them into the runner of MIS-0170 and replaces its drive saves. MIS-0216 writes its product and architecture folders through MIS-0267.

DEC-0118 amends DEC-0099: `main` is built and tested whole after each merge and a pull request merges only on a head that contains the current `main`. MIS-0273 does it (workflow and FLOW.md), needs nothing.

Follow-ups of MIS-0266, 0267, 0269 and 0244: MIS-0274 (drive loaded in pages, large files in chunks; MIS-0270 waits for it), MIS-0275 (drive files in the export and in `save` and `restore`; MIS-0272 waits for it), MIS-0276 (context paths in the model and `context/` written by `start`), MIS-0277 (pack role bound to the role of the job), MIS-0278 (pool expiry), and MIS-0279 (the unstable `ask_refuses_a_session_that_is_not_live_or_not_its_role` test). All need nothing.

For the first real test of the factory (2026-12-06): MIS-0280 (the Debrief sections the skills test needs), MIS-0282 (`doctor`), MIS-0281 (the end to end test with fakes, needs MIS-0272) and MIS-0283 (the guide run once for real, needs MIS-0272 and MIS-0282).

MIS-0265 delivered only the procedure text of the triage agent. The rest is MIS-0284 (the recommendation on a ticket, the sweep accepting, the risk refusal), MIS-0285 (the `triage` job bound to the project: optional mission by kind, a project-scoped token, settle time, one at a time, `triage_batch`, the project pack; needs MIS-0284) and MIS-0286 (`ticket recommend`, the Inbox row, the text moved off questions; needs MIS-0284 and MIS-0265).

MIS-0251 gives the server a tick: MIS-0192's `assume_due` only ran when a session asked a question, since the orchestrator loop went with DEC-0110. The sweep assumes due questions as the policy and is where MIS-0181's `veto` deadlines are read, so MIS-0181 waits for it.

MIS-0250 lets `check mission` accept tests removed on purpose when the report lists them under "Tests removed" (MIS-0147 and MIS-0240 had to dodge the check). It needs nothing.

MIS-0249 adds the Settings events to the export and import of MIS-0159 (its report listed them as not covered).

MIS-0243 to MIS-0248 come from DEC-0111 (accounts, capabilities, matching) and DEC-0112 (usage, prices, billing). MIS-0243 and MIS-0245 can start as soon as MIS-0168 and MIS-0202 and MIS-0175 are merged; MIS-0169 and MIS-0242 now also wait for MIS-0244 and MIS-0245.
