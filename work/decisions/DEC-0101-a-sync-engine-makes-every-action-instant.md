+++
id = "DEC-0101"
title = "A sync engine in the manner of Linear makes every action instant: the server orders every mutation, clients apply it first with the same model, keep a local cache, queue writes, and receive numbered deltas"
status = "superseded"
superseded_by = "DEC-0105"
kind = "architecture"
+++

## Context

DEC-0100 moves the factory's state to one Durable Object per project. On 2026-12-04 the human asked for a sync engine in the manner of Linear, so that every action feels instant.

`docs/research/21-git-refs-limits-and-a-factory-server.md`, section 6, describes Linear's engine from its public reverse engineering:

- The server totally orders every transaction and dates the database with an increasing `lastSyncId`.
- A client applies a change at once, queues it (in IndexedDB, so it survives a restart), sends it as a GraphQL mutation, and rolls it back if the server refuses.
- The server broadcasts numbered delta packets over WebSocket to every client, the author included.
- Bootstrap is full, partial by sync group, or lazy.

LiveStore offers an event-sourced engine with a Cloudflare backend, in TypeScript only. Zero needs Postgres.

Minifactory has what Linear has to duplicate: the rules live in one crate, `minifactory-model`, which builds for the CLI and for wasm.

## Choice

**Order.** The project's Durable Object gives every accepted mutation the next number of one sequence, the `syncId`. Every event row carries the `syncId` that wrote it. That sequence is the only order of the project.

**Three messages.**

| Message | From | Carries |
| --- | --- | --- |
| `bootstrap` | client | the client's last `syncId` and the sync groups it wants; the server answers with the snapshots, or with the events since that `syncId` |
| `mutate` | client | one command with its arguments, a client mutation id, and the version of each entity it read, where the model makes the step depend on it |
| `delta` | server | the events of one accepted mutation, its `syncId`, and the client mutation id it answers; or a refusal with the model's message |

They travel over one WebSocket per client, on the hibernation API, so an idle connection costs nothing. GraphQL keeps the same operations for clients that do not sync.

**Sync groups.** The project (Settings, decisions, Product, Architecture, the index of missions and tickets), and each mission (its milestones, fixes, sessions, drives and their events). A runner session loads its project group and its one mission; a human's view loads the project and opens missions on demand.

**On the client.**

- The CLI keeps a cache per project in SQLite under the user's data directory; a web view would keep it in IndexedDB or SQLite in wasm.
- A command runs the model on the cache, writes the result as pending, shows it at once, and puts the mutation in a queue stored in the cache.
- When its `delta` comes back, the pending result becomes confirmed. On a refusal it is undone, and the human or the agent sees the server's message.
- Deltas of other actors are applied in `syncId` order; pending mutations are replayed on top.

**Conflicts.**

- A step of a flow (a transition, a verdict, a gate) carries the version of the entity it was decided on. The server refuses it if the entity moved since; the model then says what to do, as today when a compare-and-swap fails.
- A free field (a title, a body, a comment) takes the last accepted write. A comment never conflicts: it is a new event.

**Without a network.**

- Reads work from the cache.
- Writes are queued and sent when the connection returns, in order. A queued human gate whose entity moved meanwhile is refused, never applied blind.
- A runner cannot claim a job without the server (DEC-0102), so offline work is limited to what a session already holds.

**Built in-house.** The protocol is three messages over an existing event model. LiveStore may be tried for a web view, but the CLI is Rust and would have to speak its protocol by hand.

## Consequences

- An action in the CLI or the view shows within one frame, about 16 ms. Confirmation follows within one round trip to the Durable Object, typically tens of milliseconds.
- The server and every client judge a mutation with the same code. A refusal therefore means a real conflict with another actor, never two copies of a rule that disagree.
- Every view follows the project live: `minifactory view` and `overview` read the cache and redraw on each delta, with no polling.
- The cost stays within DEC-0100's figures: incoming WebSocket messages are billed one request per 20, outgoing ones are free.
- The work to do: the cache, the queue and the replay of pending mutations in the CLI, and tests that cut the connection at every step of a mutation.
- The `syncId` gives every event a total order across the project, which the event warehouse (DEC-0090) can use as a key.
