+++
id = "MIS-0149"
title = "Sync: bootstrap, mutate and delta over one WebSocket per client, a local SQLite cache and queue in the CLI, pending writes shown at once and undone on refusal"
status = "draft"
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
  "crates/minifactory-server/Cargo.toml",
  "crates/minifactory-cli/src/client.rs",
  "crates/minifactory-cli/src/client/**",
  "crates/minifactory-cli/src/init.rs",
  "crates/minifactory-cli/Cargo.toml",
  "crates/minifactory-cli/tests/**",
  "deny.toml",
  "Cargo.lock",
]
drives = []
+++

## Objective

After MIS-0147 the remote store calls the server for every read and write. After this mission it keeps a cache per project in SQLite under the user's data directory, fed by the three messages of DEC-0105 over one WebSocket per client: `bootstrap` from the client's last `syncId` for the sync groups it asks (the project, and the missions it opens), `mutate` for each write with a client mutation id and the versions it read, and `delta` from the server with the accepted events and their `syncId`, or a refusal. A write is applied to the cache as pending through the model and returned at once; its `delta` confirms or undoes it. Reads come from the cache. Writes made without a network queue in the cache and are sent in order when the connection returns. The messages are types of `minifactory-protocol`, so the server and the CLI cannot disagree on them.

## Scope

**Out of scope.**
- Drawing pending and confirmed states in the view, redrawing on deltas: MIS-0150.
- Drive files and logs: they stay HTTP uploads, since they can be large.
- A website client.

**Accepted risks.**
- A queued human gate whose entity moved while offline is refused when sent, never applied (DEC-0105). The human reads the refusal and decides again.

**Review focus.**
- The connection cut after `mutate` is sent and before its `delta`: the mutation applied twice or lost: milestone 3.
- Deltas of other actors applied out of `syncId` order or with a gap: milestone 2.
- A refused pending mutation left in the cache: milestone 3.
- A slow client holding the project's writer back: milestone 1.

## Milestones

1. **The server side, tests first.** axum accepts a WebSocket at `/p/<slug>/sync` with the same tokens, with a 4 KB read buffer, no write buffer, a maximum message size and a ping every 30 s (DEC-0108: axum's 128 KB defaults would hold 130 KB per idle connection). `bootstrap` answers with the snapshots of the asked groups when the client's `syncId` is absent or older than the retained window, else with the events since it. Every accepted command, whatever its transport, is broadcast as a `delta` to every connection subscribed to its group, the author included, through a bounded broadcast channel; a client that falls behind it is disconnected and bootstraps again, so it never slows the writer. A `mutate` whose client mutation id was already accepted gets the original `delta` and writes nothing.
2. **The cache, tests first.** A SQLite file per project holds snapshots, events, the last confirmed `syncId` and the queue of pending mutations. Deltas apply in `syncId` order; a gap triggers a `bootstrap` from the last confirmed `syncId`. Pending mutations replay on top of confirmed state after each delta, through the model.
3. **The remote store on the cache, end to end.** Reads come from the cache; writes become pending mutations applied at once and sent; the call returns when the mutation is pending, and a command that needs the confirmation (a gate, an identifier) waits for its `delta`. A refusal undoes the pending result and returns the server's message. Offline writes queue and are sent in order on reconnection. Tests cut the connection at each step of a mutation, against a server started in the test process.

## Checklist

- [ ] A client that bootstraps with no `syncId` gets the snapshots of its groups, and one with a recent `syncId` gets only the events after it, shown by server tests.
- [ ] Two clients subscribed to a mission each receive the other's accepted mutation as a `delta` in `syncId` order, shown by a server test.
- [ ] A `mutate` sent twice with the same client mutation id writes once and both sends get the same `delta`, shown by a server test.
- [ ] A client that stops reading while 10,000 deltas are broadcast is disconnected and the writer's throughput does not drop, shown by a server test comparing it with no such client.
- [ ] A write on the remote store returns before its `delta` and the cache shows it pending; after the `delta` it is confirmed, shown by a store test with a server that holds the `delta` back.
- [ ] A write the server refuses is removed from the cache and its error carries the server's message, shown by a store test.
- [ ] Connection cut after `mutate` and before the `delta`, then restored: the mutation is applied exactly once and confirmed in the cache, shown by a store test.
- [ ] Three writes made while the server is unreachable are applied in their order once it returns, shown by a store test.
- [ ] A queued human gate on an entity another actor moved meanwhile is refused on reconnection and removed from the cache, shown by a store test.
- [ ] A delta arriving with a gap in `syncId` triggers a bootstrap and the cache ends equal to the server's state, shown by a store test.
- [ ] MIS-0147's server-backed CLI tests pass with the cache in between, shown by `cargo test -p minifactory-cli`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output, and gives the time from a write's call to its return and to its confirmation, and the server's memory per idle connection with 1,000 connections.

## Notes for the coder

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
