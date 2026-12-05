# D. The server's technical stack: GraphQL, sync engines, transports and Rust building blocks

Research track for DEC-0108. Date: 2026-12-05. Builds on `21-git-refs-limits-and-a-factory-server.md` and on the accepted DEC-0104 to DEC-0107.

Source labels as in `20-event-warehouse.md`: **[vendor]**, **[standard]**, **[independent]**, **[measured]**.

The question asked: which technologies the server of DEC-0104 should use. Four parts: GraphQL in Rust, sync engines (Linear and the others), transports, and the Rust building blocks. Each part ends with a verdict. Section 6 sums them up.

---

## 0. What the server must do

Taken from DEC-0104 and DEC-0105, and the size the decisions plan for.

- One authority per project: one writer, every write judged by `minifactory-model`, one total order (`syncId`).
- Clients: the CLI (Rust, synchronous), an MCP endpoint, runners, later a website.
- Load at the largest planned size (10 humans, 40 agents): an estimated 10 to 20 writes a second at peak, a few hundred open connections. Small messages: a mutation is about 100 bytes of JSON, a delta about 120.
- Instant actions: the client applies a change at once and the server confirms it within one round trip.

None of these numbers is large. What matters is correctness (order, gates, idempotence), one language, and a small, fast-building dependency tree.

## 1. How the measurements were made

[measured] Bench code in `work/spikes/2026-12-05/server-stack-bench/` (standalone crates, outside the workspace). Machine: 4 vCPU Intel Xeon at 2.1 GHz, 15 GB RAM, virtual SSD, Linux, rustc 1.93. Release builds. Client and server on the same machine over loopback, so network latency is zero and only software cost is measured. Each figure was run twice; the runs agreed within 5 %.

Crate versions measured, all current on crates.io on 2026-12-05: axum 0.8.9, tokio 1.54, async-graphql 7.2.1 (8.0 is at rc.5), juniper 0.18.0, rusqlite 0.43.0 (bundled SQLite), sqlx 0.9.1, sea-orm 2.0.4, diesel 2.4.1, tonic 0.14.9, wtransport 0.7.2, loro 1.20.0, automerge 0.12.0, yrs 0.28.2.

---

## 2. GraphQL in Rust

### 2.1 The libraries

| Library | Version, last release | Downloads (90 days) | Subscriptions | Notes |
| --- | --- | --- | --- | --- |
| async-graphql | 7.2.1 stable, 8.0.0-rc.5 | 4.7 M | yes, over WebSocket (graphql-ws), first-class axum crate | the most used Rust GraphQL server; derive macros; MIT or Apache-2.0 |
| juniper | 0.18.0, 2026-10-30 | 0.38 M | yes, but a thinner integration (`juniper_axum`) | older, slower async execution by the maintainers' own benchmark PR; BSD-2-Clause |

[measured] crates.io API. [independent] https://github.com/graphql-rust/juniper/pull/1413 (async execution slower than async-graphql).

If GraphQL were chosen, async-graphql would be the library.

### 2.2 What it costs, measured

One mutation `transition(id, to, version)` that returns a delta, decoded from JSON, executed and encoded back. Against the same operation as a serde-tagged enum of the protocol crate, decoded, matched and encoded.

| Path | Time per operation | Request | Response |
| --- | --- | --- | --- |
| async-graphql 7.2.1, `Schema::execute` | 26.6 to 27.8 µs | 188 B | 97 B |
| serde enum + `match` | 0.51 to 0.59 µs | 102 B | 112 B |

About 50 times slower, but 27 µs is small: a durable SQLite commit costs 140 µs (section 5). At 20 writes a second GraphQL would use 0.05 % of one core. **Speed is not an argument against GraphQL here.**

Build cost, clean debug build, 4 cores, sources already downloaded:

| Crate set | Crates in the tree | Clean build |
| --- | --- | --- |
| tokio + axum (base of the server) | 75 | 13.4 s |
| base + async-graphql + async-graphql-axum | 149 | 36.3 s |
| base + juniper + juniper_axum | 134 | 24.2 s |

async-graphql doubles the dependency tree and adds 23 s to every clean build, including every CI run without a warm cache.

### 2.3 Is GraphQL relevant to Minifactory?

What GraphQL is good at: a client that does not know in advance what it will read asks for exactly the fields it needs, across relations, in one round trip, against a typed schema shared with clients in other languages.

What the factory needs instead:

- **A sync engine does not query.** The client holds a local copy of its sync groups and reads it locally. The server sends *deltas in a total order*, not answers shaped by a query. Linear, the model asked for, uses GraphQL for its public API and to send mutations, but its sync path is its own protocol: bootstrap, `lastSyncId`, delta packets over WebSocket (section 3.1).
- **GraphQL subscriptions do not give an order or a replay.** A subscription pushes "this query's result changed"; it has no `syncId`, no resumption from a checkpoint, no idempotent mutation id. All three would have to be built on top, which is the in-house protocol again with GraphQL around it.
- **Both ends are Rust.** The contract is already a crate (DEC-0105). GraphQL would add a second type system (the SDL), a second set of types to keep in step, and a GraphQL client in the CLI (cynic or graphql_client, with code generation).
- **The website's contract** is covered by JSON Schemas generated from the crate (DEC-0105), from which TypeScript types are generated.

Where GraphQL would earn its place: **a public read API for third parties** (dashboards, scripts, integrations) that want to ask "missions in review with their last verdict" without syncing anything. That is exactly what Linear's public GraphQL API is. That need does not exist yet.

**Verdict.** No GraphQL in the sync path or the protocol, as DEC-0105 decided. The cost is not speed but a second contract and a doubled dependency tree for no client that needs it. If a public query API is ever wanted, it is a read-only async-graphql endpoint over the protocol's queries, in its own decision, without touching the sync engine.

---

## 3. Sync engines

### 3.1 How Linear works

From Linear's engineering blog [vendor] and the public reverse engineering of its client [independent].

**Client.**
- Every entity type is a class registered in a `ModelRegistry`, with a load strategy: `instant`, `lazy`, `partial`, `explicitlyRequested`, `local`. A `__schemaHash` of the models decides when the local database must be migrated.
- Loaded models live in an object pool (a map from UUID to instance), made observable with MobX, so the UI redraws on change.
- IndexedDB holds one database per user and workspace: one table per model, a `_meta` table (`lastSyncId`, subscribed sync groups) and a `_transaction` table (pending writes).

**Bootstrap.**
- *Full*: stream every needed model from the server, store it in IndexedDB. Done when there is no local store, no `lastSyncId`, or the schema changed.
- *Partial*: the models of some sync groups only.
- *Local*: load from IndexedDB, then catch up with deltas.
- *Lazy hydration*: other models are fetched when first read, through partial indexes ("issues by assignee"), batched into one request.

**Writes.**
- An edit changes the in-memory model at once and becomes a transaction (create, update, delete, archive, unarchive).
- Transactions are batched per microtask, queued (created, queued, executing, completed but not yet synced), persisted in IndexedDB, and sent as GraphQL mutations in batches.
- The local tables are written only after the server confirms; a refusal rolls back. Pending transactions are rebased on incoming deltas.
- Known weakness: a non-idempotent transaction replayed after a crash can fail.

**Order and deltas.**
- `lastSyncId` is one increasing integer that dates the whole database: a total order of every change.
- The server sends *delta packets* over WebSocket: lists of *sync actions*, each with its own sync id and a type (insert, update, archive, delete, covering, sync-group change, unarchive). The author receives its own change back like everyone else.
- On reconnect the client sends its checkpoint (last applied id) and receives only later actions: *delta sync*.
- *Sync groups* (user, team) decide which models a client may receive. A change of membership triggers a partial bootstrap.

**At Linear's scale** [vendor] https://linear.app/now/rebuilding-delta-sync-read-path : close to one million sync actions a day in the largest workspaces; a client offline for a few hours can return with hundreds of thousands of actions to catch up; more than 20 TB of sync actions stored. The read path for catch-up was moved from Postgres to inverted indexes (turbopuffer), because filtering a widening id range by sync groups made p95 and p99 grow with the workspace. Postgres stays the source of truth.

**What to take for Minifactory.** Everything in the design: total order, checkpoint, sync groups, optimistic apply, persisted queue, rollback. Fix the known weakness from day one: a client mutation id makes every replay idempotent (DEC-0105 already says so). Leave out what only scale needs: the factory's largest project makes a few thousand actions a day, not a million, so catch-up is one indexed range scan on `events(sync_id)`.

### 3.2 The options compared

| Option | What it is | Server side | Rust client | Where the rules run | Licence | Status (2026-12) |
| --- | --- | --- | --- | --- | --- | --- |
| **In-house, Linear-style** | bootstrap from `syncId`, `mutate`, `delta` (DEC-0105) | ours, Rust, SQLite | ours | `minifactory-model`, on client and server | ours | to build |
| Zero (Rocicorp) | query-driven sync, ZQL, custom mutators run on client then authoritatively on the server | `zero-cache` (Node) + **Postgres only** | no | mutators in TypeScript | open source | 1.0 in June 2026, very active |
| Replicache | push/pull protocol with client mutators, any backend | yours | no | TypeScript mutators | open source, free | maintenance mode, team moved to Zero |
| ElectricSQL | read-path sync of Postgres "shapes" over HTTP; writes go through your own API | Electric (Elixir) + **Postgres** | no | your API | Apache-2.0 | active; now pitched for agent systems with TanStack DB |
| PowerSync | sync of SQLite clients with Postgres, MongoDB, MySQL or SQL Server | PowerSync Service | **pre-alpha** SDK | your backend | service: FSL (source available); SDKs Apache-2.0 | active |
| LiveStore | event-sourced, reactive SQLite in the client | sync providers: Cloudflare DO, Electric, S2 | no | TypeScript | open source | 0.4 in development |
| Convex | reactive backend with its own database, functions in TypeScript | Convex backend (Rust core) | no | TypeScript functions | custom licence | active |
| Turso Sync | local SQLite file, `push()` logical changes, `pull()` physical pages | Turso (Rust) | yes | none: last push wins | MIT (engine) | public, newer than embedded replicas |
| cr-sqlite | CRDT columns inside SQLite | none needed | yes (C extension) | none | MIT | dormant since late 2024 |
| Automerge, Yjs (yrs), Loro | CRDT documents that merge without a server | optional relay | yes | none | MIT / Apache | mature; Automerge 3 cut memory by more than 10x |

Sources: [independent] https://www.infoq.com/news/2026/06/zero-version-1 ; [vendor] https://replicache.dev ; [vendor] https://electric.ax/sync/ and https://tanstack.com/db/latest/docs/collections/electric-collection ; [vendor] https://powersync.com/legal/licensing-terms and https://docs.rs/crate/powersync/0.0.4 ; [vendor] https://s2.dev/docs/integrations/livestore.md ; [vendor] https://github.com/get-convex/convex-backend ; [vendor] https://docs.turso.tech/sync/usage ; [independent] https://github.com/vlcn-io/cr-sqlite ; [vendor] https://automerge.org/blog/2026-july/ .

### 3.3 CRDTs, measured on the factory's shape

The factory's records are not text documents edited by many hands; they are small records that move through a flow. A CRDT merges every concurrent write; the factory must *refuse* some (a gate passed on a mission that moved, DEC-0105). To see what holding them as a CRDT would cost anyway: 500 missions, each one's `status` and `version` written 20 times (20,000 writes), as one document.

| Library | Time for 20,000 writes | Encoded size | Load |
| --- | --- | --- | --- |
| Loro 1.20 | 16.8 ms | 59 KB snapshot, 13 KB shallow | 0.1 ms |
| yrs 0.28 | 12.7 ms | 259 KB (v1), 20 KB (v2) | |
| Automerge 0.12 | 623 ms | 2 KB (compressed) | 17 ms |
| Rows of the server | | 23 KB for the 500 current rows; about 120 B per delta | |

[measured] The engines are fast enough; size is not the issue either. The issue is semantics: a CRDT has no authority that can say no, no gate, no permission per sync group, no total order across entities. Every rule of `minifactory-model` would have to be re-expressed as "merge then repair".

### 3.4 Why no existing engine fits

- **Postgres-bound** (Zero, Electric, PowerSync): DEC-0104 chose one SQLite file per project on a self-hosted binary. Adding Postgres and a Node or Elixir service per server goes against both.
- **TypeScript-bound** (Zero, Replicache, LiveStore, Convex): the rules are a Rust crate. Linear and Zero both run the same mutation on the client and on the server; Minifactory already has that for free, natively, with `minifactory-model` on both sides. These engines would make us write the rules a second time in TypeScript.
- **Authority-less** (CRDTs, cr-sqlite, Turso's last push wins): the factory needs a server that judges and refuses. They fit collaborative text, not a flow with gates.
- **Effort of in-house**: three messages over an event model that already exists (DEC-0105). The hard part, the same rules on both ends, is already done. What remains is the client cache, the queue, replay and the tests that cut the connection at each step: MIS-0149.

**Verdict.** Build it in-house, as DEC-0105 says, on Linear's design, with two borrowings: Zero's "custom mutators run on client and server" (our model crate), and Replicache's idempotent mutation ids. Reconsider Loro (fastest load, shallow snapshots, Rust) only if long bodies (a mission's text, a decision) ever need live co-editing by several people; it would then hold that one field, inside the in-house engine.

---

## 4. Transports

### 4.1 Measured

Loopback, axum 0.8 server, 10,000 sequential operations after 500 for warm-up. A mutation of 102 B, a delta of 120 B.

| Path | p50 | p99 |
| --- | --- | --- |
| WebSocket: `mutate` sent, `delta` received | 55 µs | 125 to 134 µs |
| HTTP/1.1 keep-alive: POST, JSON answer | 90 to 98 µs | 212 to 255 µs |
| HTTP POST, answer pushed on an SSE stream | 106 to 110 µs | 240 to 271 µs |

| Idle connections on the server, 5,000 of them | Memory |
| --- | --- |
| WebSocket, axum defaults | 635 MB, **130 KB each** |
| WebSocket, read buffer 4 KB, write buffer 0 | 29 MB, **6 KB each** |
| SSE streams | 7 to 19 KB each (noisy) |

| Fan-out | Time until every client received |
| --- | --- |
| one delta broadcast to 5,000 WebSockets | p50 49 ms (74 ms with default buffers), about 10 µs per client, client and server sharing the 4 cores |

[measured] Notes: axum's WebSocket defaults to 128 KB buffers per connection (tungstenite's defaults), which is the whole difference; deltas are a few hundred bytes, so small buffers cost nothing. Over a real network each figure gains the round-trip time (a few ms on a LAN, 20 to 80 ms across a continent), which dwarfs every difference above.

### 4.2 The options

| Transport | Fit | Against |
| --- | --- | --- |
| **WebSocket** | one bidirectional, ordered channel: `mutate` up, `delta` down, on one connection; every browser; axum built in; tungstenite (sync) for the CLI | needs its own heartbeat and reconnection; proxies must pass `Upgrade` (Caddy and nginx do) |
| SSE + POST | plain HTTP, passes every proxy, browser reconnects by itself with `Last-Event-ID`; MCP's streamable HTTP is built on it | two channels to correlate; EventSource cannot set an `Authorization` header; 6 connections per domain over HTTP/1.1 (not over HTTP/2) |
| HTTP/2 or HTTP/3 streaming (fetch streams) | one connection, multiplexed | browsers do not support full-duplex request streaming well; no gain over WebSocket for small messages |
| WebTransport (HTTP/3, QUIC) | Baseline in every browser since Safari 26.4 (March 2026); no head-of-line blocking; datagrams | Rust server crate `wtransport` 0.7 is pre-1.0 (115 crates, 22 s build); UDP 443 must be open and most reverse proxies do not forward WebTransport; its gains (independent streams, unreliable datagrams) do not matter for small deltas that must arrive in order anyway; IETF protocol still a draft |
| gRPC (tonic 0.14) | mature, bidirectional streams, protobuf | browsers cannot do gRPC bidirectional streaming (gRPC-web is server-streaming only); a second schema language (`.proto`) beside the Rust crate |
| Connect (`connectrpc` 0.9) | gRPC compatible and browser friendly | pre-1.0; still protobuf; same streaming limits in browsers |
| Raw QUIC (quinn) | fastest reconnection, migration across networks | no browser; nothing a runner needs |

[standard] https://developer.mozilla.org/en-US/docs/Web/API/EventSource ; [independent] https://webrtc.ventures/2026/04/webtransport-is-now-baseline-what-it-means-for-real-time-media/ ; [vendor] https://docs.rs/connectrpc .

**Verdict.** WebSocket for the sync engine, as DEC-0105 decided: half the latency of HTTP on the same machine, one ordered channel, every client. Configure it: 4 KB read buffer, no write buffer, a ping every 30 s. HTTP JSON stays for clients that do not sync and for files. SSE only where MCP's transport uses it. WebTransport is worth a look again when a reverse proxy commonly forwards it and `wtransport` reaches 1.0; nothing in the protocol crate ties it to WebSocket, so switching is a transport change.

---

## 5. Rust building blocks

### 5.1 SQLite access, measured

The writer's pattern of DEC-0104: one connection, one mutation per transaction: read the entity's version, append an event (about 200 B of JSON), upsert the snapshot. 20,000 mutations over 500 entities, WAL mode.

| Library | `synchronous` | Mutations/s | p50 | p99 |
| --- | --- | --- | --- | --- |
| rusqlite 0.43 | NORMAL | 28,300 to 29,400 | 13 to 14 µs | 50 to 59 µs |
| sqlx 0.9 | NORMAL | 5,100 to 5,200 | 161 to 163 µs | 336 to 384 µs |
| rusqlite 0.43 | FULL | 6,200 | 140 µs | 412 to 425 µs |
| sqlx 0.9 | FULL | 2,460 | 373 µs | 967 µs |
| rusqlite, 32 mutations per transaction | FULL | 75,600 | | |
| rusqlite on a writer thread, fed by a channel, 1 async client | NORMAL | 12,800 | 55 µs | 125 µs |
| same, 40 async clients at once | NORMAL | 26,200 | 754 µs | 10.3 ms (queueing) |

| Point read by primary key | Reads/s |
| --- | --- |
| rusqlite, cached statement | 372,000 |
| sqlx | 27,000 to 29,000 |

[measured] sqlx is 5.5 times slower on writes and 13 times slower on reads: every call goes through an async channel to a worker thread that owns the SQLite connection. That is the design DEC-0104 already makes explicit, one writer per project, so sqlx would add a second channel on top of ours.

Durability: with `synchronous = NORMAL` in WAL mode, a power loss can drop the last transactions that were already confirmed to a client (the database stays consistent). With `FULL`, a confirmed mutation survives a power loss. FULL still gives 6,200 mutations a second, 300 times the 20 a second the largest planned project needs. A confirmed `delta` is a promise to every client, so FULL is the right default.

Build cost and size, as in 2.2:

| Library | Crates in the tree | Clean build | Model |
| --- | --- | --- | --- |
| rusqlite (bundled SQLite) | 10 | 9.9 s | synchronous, SQL by hand, prepared statement cache |
| diesel 2.4 (sqlite, bundled) | 21 | 24.0 s | synchronous ORM and query builder, schema in Rust macros |
| sqlx 0.9 (sqlite, tokio, macros) | 108 | 23.3 s | async, SQL by hand, compile-time checked queries need a database or offline metadata |
| sea-orm 2.0 (sqlx-sqlite) | 134 | 34.0 s | async ORM on top of sqlx |

The server's tables are few and simple: events (append-only, JSON record), snapshots (one row per entity, JSON), tokens, the queue, idempotence keys. The shape of each entity lives in `minifactory-model`, not in columns. An ORM would map rows that are mostly a key and a JSON blob, and add a second description of the schema.

**Verdict.** rusqlite with bundled SQLite, SQL written by hand, `prepare_cached`, WAL and `synchronous = FULL`. The writer is a dedicated OS thread per project that owns its connection and receives commands on a bounded channel, each with a oneshot for its answer. Reads use a small pool of read-only connections on `spawn_blocking`. Migrations are numbered SQL files applied in order and tracked with `PRAGMA user_version`; no migration crate. The CLI's cache (MIS-0149) uses the same crate.

### 5.2 The rest

| Need | Choice | Why | Rejected |
| --- | --- | --- | --- |
| HTTP server and WebSocket | axum 0.8 on tokio 1, tower-http for limits, timeouts and tracing | the de facto standard (648 M downloads); WebSocket built in; tower middlewares; already named by DEC-0104 and MIS-0146 | actix-web (own runtime model, no tower), poem and salvo (smaller communities); none is faster in a way that matters at 20 writes a second |
| TLS | rustls through axum-server | no OpenSSL; static musl binary (DEC-0104) | native-tls |
| MCP endpoint | rmcp (official Rust SDK), streamable HTTP server on the same axum router | official, kept in step with the MCP spec | writing MCP by hand |
| Wire format | serde_json, one tagged enum per message family in `minifactory-protocol` | readable in logs and with `curl`; 0.5 µs per message | MessagePack, protobuf, bincode: the gain is invisible at these sizes and costs readability |
| Contract for non-Rust clients | JSON Schema generated with schemars 1.x | DEC-0105; TypeScript types are generated from the schemas | ts-rs or specta (one target language only); GraphQL SDL (section 2) |
| CLI client | ureq (blocking HTTP) and tungstenite (blocking WebSocket) on a thread of its own | the CLI stays synchronous (DEC-0105); no tokio in the CLI | reqwest and tokio-tungstenite: an async runtime in every CLI process |
| Tokens | sha2 and getrandom, already in the tree | DEC-0104 keeps hashes only | argon2 or bcrypt: tokens are 256-bit random secrets, not passwords, so a slow hash adds nothing |
| Logs and traces | tracing with tracing-subscriber, one line per request | the axum and tower ecosystem speaks it | log |
| Tests | the server started in the test process on a temporary directory, real WebSocket and HTTP clients | DEC-0104; no mock of the transport | |

[measured] Downloads from crates.io on 2026-12-05.

---

## 6. Summary

| Question | Answer | Main figure |
| --- | --- | --- |
| GraphQL? | No, not in the sync path or the protocol. A read-only public API later, in its own decision, if third parties need one. | +74 crates, +23 s per clean build; 27 µs vs 0.5 µs per mutation (not the reason) |
| Existing sync engine? | No. In-house on Linear's design (DEC-0105), mutation ids for idempotence, the model crate on both ends. | every mature engine needs Postgres, TypeScript rules, or has no authority |
| CRDT? | No, except perhaps Loro for one long text field edited live, later. | the factory must refuse writes; CRDTs merge them |
| Transport? | WebSocket for sync, HTTP JSON for the rest, rmcp's streamable HTTP for MCP. | 55 µs vs 90 µs (HTTP) vs 106 µs (SSE) round trip; 6 KB per idle socket once tuned |
| Server framework? | axum 0.8, tokio, tower-http, rustls. | 75 crates, 13 s clean build |
| SQLite access? | rusqlite bundled, SQL by hand, one writer thread per project, `synchronous = FULL`. | 6,200 durable mutations/s vs 2,460 with sqlx; reads 13x faster |
| ORM? | None. | sea-orm 134 crates, 34 s; the schema is events and JSON snapshots |

## 7. What was not measured

- No real network: every latency is loopback. Over a network the round trip dominates.
- One machine shared by client and server for the transport figures; the fan-out time is an upper bound.
- The SSE memory figure varied from 7 to 19 KB between runs, after the WebSocket test freed its memory.
- No GraphQL subscription was measured: section 2.3 rejects it on semantics, not speed.
- Linear's server internals beyond its blog are inferred from its client by a third party.
