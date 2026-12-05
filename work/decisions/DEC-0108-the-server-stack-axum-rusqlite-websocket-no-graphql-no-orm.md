+++
id = "DEC-0108"
title = "The server's stack: axum on tokio, rusqlite with SQL by hand and one writer thread per project in durable WAL mode, a tuned WebSocket for the sync engine built in-house, rmcp for MCP, serde_json and generated JSON Schemas for the contract; no GraphQL, no ORM, no third-party sync engine or CRDT"
status = "accepted"
kind = "architecture"
amended_by = ["DEC-0109"]
+++

## Context

DEC-0104 sets a self-hosted Rust server with one SQLite database and one writer per project. DEC-0105 sets the contract as a crate, the sync engine in the manner of Linear, and one WebSocket. Both name a few libraries in passing (tokio, axum); the missions MIS-0146 to MIS-0153 name others as their author's choices. On 2026-12-05 the human asked for a measured comparison before the stack is settled: GraphQL, which they like, existing sync engines against an in-house one, transports beyond WebSocket, and the Rust building blocks, without reusing their TypeScript ORMs.

`docs/research/22-server-stack-benchmark.md` holds that comparison, with its measurements. Its findings, in short:

- GraphQL (async-graphql 7.2) costs 27 µs per mutation against 0.5 µs for a serde enum, which does not matter at 20 writes a second. What matters: a sync engine ships ordered deltas, not query results; a GraphQL subscription has no `syncId`, checkpoint or idempotence; and both ends are Rust. It doubles the dependency tree (75 to 149 crates) and adds 23 s to every clean build. Linear itself syncs with its own protocol and keeps GraphQL for its public API.
- Every mature sync engine needs Postgres (Zero, Electric, PowerSync), rules written in TypeScript (Zero, Replicache, LiveStore, Convex), or has no authority that can refuse a write (CRDTs, cr-sqlite, Turso Sync). The factory needs SQLite, rules in `minifactory-model`, and a server that refuses.
- WebSocket round trip 55 µs against 90 µs for HTTP and 106 µs for POST then SSE, on loopback. axum's default buffers cost 130 KB per idle WebSocket; 4 KB buffers bring it to 6 KB. WebTransport is now in every browser but its Rust server crate is pre-1.0 and reverse proxies rarely forward it.
- rusqlite writes 6,200 durable mutations a second (`synchronous = FULL`) against 2,460 for sqlx, and reads 13 times faster. The largest planned project needs about 20 a second. rusqlite is 10 crates; sea-orm 134.

## Choice

**Server.**

- axum 0.8 on tokio 1, with tower-http for body limits, timeouts and request tracing, and `tracing` for logs.
- TLS through rustls (axum-server). No OpenSSL, so the binary stays static (DEC-0104).
- The MCP endpoint uses rmcp, the official Rust SDK, with its streamable HTTP server mounted on the same router at `/mcp`.

**Storage.**

- rusqlite with its bundled SQLite. SQL is written by hand, with `prepare_cached`. No ORM and no query builder: the tables hold events, snapshots as JSON, tokens, the queue and idempotence keys, and the shape of each entity stays in `minifactory-model`.
- Each project's writer (DEC-0104) is a dedicated OS thread that owns the project's only write connection and receives commands on a bounded channel, each answered on a oneshot. Async handlers never touch SQLite directly.
- Reads use a small pool of read-only connections, called through `spawn_blocking`.
- Every connection opens in WAL mode with `synchronous = FULL`: a `delta` sent to a client is a promise, and must survive a power loss. Grouping several mutations in one transaction is allowed later if a project ever needs more than a few thousand writes a second; it does not change the protocol.
- Migrations are numbered SQL files run in order, tracked with `PRAGMA user_version`.
- The CLI's cache (DEC-0105) uses the same crate and the same settings.

**Sync engine.**

- Built in-house, as DEC-0105 sets it. No third-party sync engine and no CRDT. Every mutation carries a client mutation id, so a replay is applied once.
- If one long text field (a mission's body, a decision) ever needs live co-editing by several people, Loro may hold that field inside the engine; that is a later decision.

**Transport.**

- The sync engine runs on one WebSocket per client, through axum's built-in support. Each connection has a 4 KB read buffer, no write buffer, a ping every 30 s, and a maximum message size.
- HTTP with JSON for the rest, as DEC-0105 sets it. No SSE except inside rmcp's transport. No gRPC, Connect or WebTransport.
- `minifactory-protocol` does not depend on the transport, so a later move to WebTransport changes the server and the clients' connection code, not the contract.

**Contract.**

- serde_json on the wire, one tagged enum per family of messages in `minifactory-protocol`.
- JSON Schemas generated with schemars from the crate, for non-Rust clients (DEC-0105).

**No GraphQL.** Neither in the protocol nor beside it. A public, read-only query API for third parties, if one is ever wanted, is a separate decision; it would be async-graphql over the protocol's queries and would not touch the sync engine.

**CLI client.** The CLI stays synchronous: ureq for HTTP and tungstenite for the WebSocket, on a thread of their own. No async runtime in the CLI.

**Tokens.** SHA-256 of 256-bit random tokens (sha2, getrandom), no password hash: tokens are not passwords.

## Consequences

- Every library named here is MIT or Apache-2.0, and the server's tree stays near the 75 crates of axum and tokio, plus rusqlite's 10 and rmcp's.
- A clean build of the server's dependencies takes about 25 s on 4 cores, not 60 s with GraphQL and an ORM, which keeps DEC-0099's one CI job short.
- Durable writes cost 140 µs each at p50: a mutation's confirmation is dominated by the network, never by the database.
- 5,000 idle WebSockets hold about 30 MB on the server once buffers are tuned. Without the setting they would hold 635 MB; the setting is therefore part of MIS-0149, not an optimisation for later.
- Every schema change is a SQL file; there is no generated schema to keep in step.
- The choices MIS-0146, MIS-0147, MIS-0149 and MIS-0153 made as their author's choices (axum, rusqlite, ureq, tungstenite, rmcp) become decided. MIS-0146 adds `synchronous = FULL` and the writer thread; MIS-0149 adds the WebSocket settings.
- It amends DEC-0105 on one point: an idle WebSocket costs a few kilobytes only with the buffer settings above.
- GraphQL stays possible as a read API on top, and Loro as one field's engine inside; nothing here closes either.
