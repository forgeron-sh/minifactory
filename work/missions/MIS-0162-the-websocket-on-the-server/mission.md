+++
id = "MIS-0162"
title = "Sync: the WebSocket at `/p/<slug>/sync` with bootstrap, mutate, delta broadcast and idempotent mutations, on the server"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0105", "DEC-0104", "DEC-0108"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0105-one-protocol-crate-one-websocket-and-the-sync-engine.md",
  "work/decisions/DEC-0108-the-server-stack-axum-rusqlite-websocket-no-graphql-no-orm.md",
  "docs/research/21-git-refs-limits-and-a-factory-server.md",
]
touches = [
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/src/**",
  "crates/minifactory-server/tests/**",
  "crates/minifactory-server/migrations/**",
  "crates/minifactory-server/Cargo.toml",
  "crates/minifactory-cli/Cargo.toml",
  "deny.toml",
  "Cargo.lock",
]
drives = []
+++

## Objective

This mission delivers the server side of the sync engine. It is one slice of the feature below, first written as one mission, MIS-0149, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0146 merged first.

The feature as a whole, of which this slice does only its own milestones:

> After MIS-0147 the remote store calls the server for every read and write. After this mission it keeps a cache per project in SQLite under the user's data directory, fed by the three messages of DEC-0105 over one WebSocket per client: `bootstrap` from the client's last `syncId` for the sync groups it asks (the project, and the missions it opens), `mutate` for each write with a client mutation id and the versions it read, and `delta` from the server with the accepted events and their `syncId`, or a refusal. A write is applied to the cache as pending through the model and returned at once; its `delta` confirms or undoes it. Reads come from the cache. Writes made without a network queue in the cache and are sent in order when the connection returns. The messages are types of `minifactory-protocol`, so the server and the CLI cannot disagree on them.

## Scope

**Out of scope.**
- The cache, without yet routing commands through it: MIS-0163.
- The client on the cache, end to end: MIS-0164.
- Drawing pending and confirmed states in the view, redrawing on deltas: MIS-0150.
- Drive files and logs: they stay HTTP uploads, since they can be large.
- A website client.

**Accepted risks.**
- A queued human gate whose entity moved while offline is refused when sent, never applied (DEC-0105). The human reads the refusal and decides again.

**Review focus.**
- A slow client holding the project's writer back: milestone 1.

## Milestones

1. **The server side, tests first.** axum accepts a WebSocket at `/p/<slug>/sync` with the same tokens, with a 4 KB read buffer, no write buffer, a maximum message size and a ping every 30 s (DEC-0108: axum's 128 KB defaults would hold 130 KB per idle connection). `bootstrap` answers with the snapshots of the asked groups when the client's `syncId` is absent or older than the retained window, else with the events since it. Every accepted command, whatever its transport, is broadcast as a `delta` to every connection subscribed to its group, the author included, through a bounded broadcast channel; a client that falls behind it is disconnected and bootstraps again, so it never slows the writer. A `mutate` whose client mutation id was already accepted gets the original `delta` and writes nothing.

## Checklist

- [ ] A client that bootstraps with no `syncId` gets the snapshots of its groups, and one with a recent `syncId` gets only the events after it, shown by server tests.
- [ ] Two clients subscribed to a mission each receive the other's accepted mutation as a `delta` in `syncId` order, shown by a server test.
- [ ] A `mutate` sent twice with the same client mutation id writes once and both sends get the same `delta`, shown by a server test.
- [ ] A client that stops reading while 10,000 deltas are broadcast is disconnected and the writer's throughput does not drop, shown by a server test comparing it with no such client.
- [ ] `cargo fmt` and the touched crates' tests pass; clippy and the workspace run are left to CI, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output, and gives the time from a write's call to its return and to its confirmation, and the server's memory per idle connection with 1,000 connections.

## Notes for the coder

- This slice comes from MIS-0149; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Read the report of MIS-0147 first, once merged.
- Author's choices: rusqlite with its bundled SQLite (already in the tree after MIS-0146) for the cache, for transactions over it; a blocking WebSocket client (tungstenite, MIT or Apache-2.0) on a thread of its own, since the CLI is synchronous; on the server, axum's WebSocket support. Sync groups are the project and one group per mission (DEC-0105).
- The retained window of events for incremental bootstraps: 10,000 events per project, after which a client bootstraps from snapshots. The broadcast channel holds 1,024 deltas per project. Stated here so the coder does not choose.
- Tests made false: none expected. If one of MIS-0147's tests fails, stop and say why.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
