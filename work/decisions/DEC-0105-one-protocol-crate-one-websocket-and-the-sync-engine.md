+++
id = "DEC-0105"
title = "One Rust crate, `minifactory-protocol`, is the contract between the server and every client; one WebSocket carries the sync engine and the commands, HTTP carries files, webhooks and MCP; the CLI, the MCP endpoint, a website and the runners are clients of the same protocol and none holds a rule"
status = "accepted"
kind = "architecture"
supersedes = ["DEC-0101"]
amended_by = ["DEC-0108", "DEC-0109"]
+++

## Context

DEC-0101 set a sync engine in the manner of Linear: the server totally orders every mutation with a `syncId`, clients apply a change at once with the same model, keep a local cache, queue their writes, and receive numbered deltas. It placed that engine on a Durable Object with the WebSocket hibernation API, and kept GraphQL for the other operations.

DEC-0104 replaces the platform with a Rust server. The engine's logic stands; its transport, its contract and its clients change:

- Both ends are now Rust. A contract written once, in a crate both depend on, cannot drift.
- The human named four kinds of clients on 2026-12-05: the CLI, an MCP endpoint, later a website, and the runners.
- GraphQL bought a typed contract to a TypeScript server. With a shared crate it adds a schema language, a second set of types and a dependency, for no client that needs it.

## Choice

**The contract is a crate.**

- `minifactory-protocol` holds every message the server and its clients exchange, as serde types: the sync messages below, the commands, their answers and their refusals, and the version of the protocol.
- It depends on `minifactory-model` for the entities and their records, and does no I/O.
- The wire format is JSON. A client in another language (the website) reads JSON Schemas generated from the crate; no second definition is written by hand.
- A client sends the protocol version it speaks when it connects. The server answers a version it does not speak with one line naming both versions.

**The sync engine, as DEC-0101 set it.**

- *Order.* The project's writer (DEC-0104) gives every accepted mutation the next number of one sequence, the `syncId`. Every event row carries it. It is the only order of the project, and the event warehouse (DEC-0106) uses it as a key.
- *Three messages.*

| Message | From | Carries |
| --- | --- | --- |
| `bootstrap` | client | the client's last `syncId` and the sync groups it wants; the server answers with the snapshots, or with the events since that `syncId` |
| `mutate` | client | one command with its arguments, a client mutation id, and the version of each entity it read where the model makes the step depend on it |
| `delta` | server | the events of one accepted mutation, its `syncId`, and the client mutation id it answers; or a refusal with the model's message |

- *Sync groups.* The project (Settings, decisions, Product, Architecture, the index of missions and tickets), and each mission (its milestones, fixes, sessions, drives and their events). A runner session loads the project group and its one mission; a human's view loads the project and opens missions on demand.
- *On the client.* The CLI keeps a cache per project in SQLite under the user's data directory. A command runs the model on the cache, writes the result as pending, shows it at once, and queues the mutation in the cache. Its `delta` confirms it; a refusal undoes it and shows the server's message. Deltas of other actors apply in `syncId` order, and pending mutations replay on top.
- *Conflicts.* A step of a flow (a transition, a verdict, a gate) carries the version of the entity it was decided on, and is refused if the entity moved. A free field takes the last accepted write. A comment never conflicts.
- *Idempotence.* A `mutate` whose client mutation id was already accepted gets the original `delta` back and writes nothing, so a mutation sent again after a cut connection is applied once.
- *Without a network.* Reads work from the cache. Writes queue and are sent in order when the connection returns. A queued human gate whose entity moved meanwhile is refused, never applied blind. A runner cannot claim a job without the server (DEC-0102).

**Transports.**

| Transport | Carries |
| --- | --- |
| one WebSocket per client and server | the sync messages, and every command as a `mutate` or a query |
| HTTP, JSON | the same commands and queries for a client that does not sync (a script, `curl`, a runner's heartbeat); drive files and session logs, up and down; GitHub's webhooks; health |
| HTTP, MCP streamable transport, at `/mcp` | the MCP endpoint |

- An idle WebSocket costs the server a few kilobytes and no work: there is no hibernation to manage.
- Every request and every connection carries a bearer token (DEC-0104).

**Four kinds of clients, no rule among them.**

- *The CLI* stays the interface of agents and humans (DEC-0040). It speaks the protocol through the store's remote implementation.
- *The MCP endpoint* is part of the server binary. Its tools are the protocol's queries and commands, judged with the caller's token like any other request, so Claude can read a project, pass a gate with a human token, and queue a factory agent's job (DEC-0092). It is one more transport, as DEC-0007 and DEC-0010 say, with no rule of its own.
- *A website* is a later client. It speaks the same protocol from the browser, with a cache of its own; the server may serve its static files. Its stack is left to the decision that builds it; whatever it is, it calls the server for every rule, or runs the model compiled to wasm on its cache as the CLI runs it natively.
- *Runners* (DEC-0102, DEC-0103) speak the same protocol with runner and job tokens.

## Consequences

- An action in the CLI shows within one frame; its confirmation follows within one round trip to the server, a few milliseconds on a local network and tens across a continent.
- The server and every Rust client judge a mutation with the same code, and exchange it with the same types. A refusal means a real conflict with another actor, never two copies of a rule or of a message that disagree.
- Every view follows the project live: `minifactory view` and `overview` read the cache and redraw on each delta, with no polling.
- The CLI gains a WebSocket client and a SQLite cache. It stays synchronous: the connection lives on a thread of its own.
- The work to do: the cache, the queue and the replay of pending mutations in the CLI, and tests that cut the connection at every step of a mutation. They run in `cargo test` against a server started in the test.
- Changing the protocol is changing a crate: the version is raised when a message changes in a way an older client cannot read, and the server keeps the previous version for one release.
