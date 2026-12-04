+++
id = "MIS-0149"
title = "Sync: bootstrap, mutate and delta over a hibernating WebSocket, a local SQLite cache and queue in the CLI, pending writes shown at once and undone on refusal"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0101", "DEC-0100"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0101-a-sync-engine-makes-every-action-instant.md",
  "docs/research/21-git-refs-limits-and-a-factory-server.md",
]
touches = [
  "crates/minifactory-store/src/remote/**",
  "crates/minifactory-store/src/remote.rs",
  "crates/minifactory-store/src/cache/**",
  "crates/minifactory-store/src/cache.rs",
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-store/Cargo.toml",
  "crates/minifactory-store/tests/**",
  "crates/minifactory-cli/tests/**",
  "server/src/**",
  "server/test/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

After MIS-0147 the remote store calls the server for every read and write. After this mission it keeps a cache per project in SQLite under the user's data directory, fed by the three messages of DEC-0101 over one WebSocket per client: `bootstrap` from the client's last `syncId` for the sync groups it asks (the project, and the missions it opens), `mutate` for each write with a client mutation id and the sequences it read, and `delta` from the server with the accepted events and their `syncId`, or a refusal. A write is applied to the cache as pending through the model and returned at once; the server's `delta` confirms it or undoes it. Reads come from the cache. Writes made without a network are queued in the cache and sent in order when the connection returns.

## Scope

**Out of scope.**
- Drawing pending and confirmed states in the view, redrawing on deltas: MIS-0150.
- Drive files and logs: they stay direct HTTP uploads, not mutations, since they can be large (8 MB row limit).
- A web client.

**Accepted risks.**
- A queued human gate whose entity moved while offline is refused when sent, never applied (DEC-0101). The human reads the refusal and decides again.

**Review focus.**
- The connection cut after `mutate` is sent and before its `delta` arrives: the mutation applied twice or lost: milestone 3.
- Deltas of other actors applied out of `syncId` order or with a gap: milestone 2.
- A pending mutation that the server refuses left in the cache: milestone 3.
- The Durable Object kept awake by idle connections: milestone 1.

## Milestones

1. **The server side, tests first.** The Durable Object accepts WebSocket connections with the hibernation API, authenticated by the same tokens. `bootstrap` answers with the snapshots of the asked groups when the client's `syncId` is absent or older than the retained window, else with the events since it. Each accepted write, whatever its transport, is broadcast as a `delta` to every connection subscribed to its group, the author included. A `mutate` whose client mutation id was already accepted answers with the original `delta` instead of writing again.
2. **The cache, tests first.** A SQLite file per project holds snapshots, events, the last confirmed `syncId`, and the queue of pending mutations. Deltas are applied in `syncId` order; a gap triggers a `bootstrap` from the last confirmed `syncId`. Pending mutations are replayed on top of confirmed state after each delta, through the model.
3. **The remote store on the cache, end to end.** The remote store's reads come from the cache; its writes become pending mutations applied at once and sent; the call returns when the mutation is pending, and a command that needs the confirmation (a gate, an allocation of an identifier) waits for its `delta`. Refusals undo the pending result and return the server's message. Offline writes queue; on reconnection the queue is sent in order. Tests cut the connection at each step of a mutation.

## Checklist

- [ ] A client that bootstraps with no `syncId` gets the snapshots of its groups, and one that bootstraps with a recent `syncId` gets only the events after it, shown by server tests.
- [ ] Two clients subscribed to a mission each receive the other's accepted mutation as a `delta` in `syncId` order, shown by a server test.
- [ ] A `mutate` sent twice with the same client mutation id writes once and both sends get the same `delta`, shown by a server test.
- [ ] A write on the remote store returns before its `delta` and the cache shows it pending; after the `delta` it is confirmed, shown by a store test with a server that holds the `delta` back.
- [ ] A write the server refuses is removed from the cache and its error carries the server's message, shown by a store test.
- [ ] Connection cut after sending `mutate` and before the `delta`, then restored: the mutation is applied exactly once on the server and confirmed in the cache, shown by a store test that cuts at that point.
- [ ] Three writes made while the server is unreachable are applied in their order once it returns, shown by a store test.
- [ ] A queued human gate on an entity another actor moved meanwhile is refused on reconnection and removed from the cache, shown by a store test.
- [ ] A delta arriving with a gap in `syncId` triggers a bootstrap and the cache ends equal to the server's state, shown by a store test.
- [ ] An idle WebSocket does not keep the Durable Object in memory, shown by a server test using the hibernation API's state between messages.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output, and gives the time from a write's call to its return, and to its confirmation, against `wrangler dev`.

## Notes for the coder

- Read the report of MIS-0147 first, once merged: it says what the mission before this one built and measured. It is not in `context` because it does not exist when this mission is written.
- Author's choices: SQLite through rusqlite with the bundled library (MIT; SQLite is public domain) rather than a file per entity, for transactions over the cache; a blocking WebSocket client (tungstenite, MIT or Apache-2.0) on a thread of its own, since the CLI is synchronous. Sync groups are the project and one group per mission, as DEC-0101 says.
- The retained window of events on the server for incremental bootstraps: 10,000 events, after which a client bootstraps from snapshots. Stated here so the coder does not choose.
- Tests made false: none expected; MIS-0147's server-backed CLI tests must still pass with the cache in between. If one fails, stop and say why in the report.
