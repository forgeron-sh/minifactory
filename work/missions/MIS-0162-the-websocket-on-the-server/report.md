# MIS-0162 report

## What was built

The server side of the sync WebSocket, at `GET /p/<slug>/sync`, with the same bearer tokens and protocol version header as every route.

`minifactory-protocol` gains `sync.rs`: `ClientMessage` (`bootstrap` with an optional `syncId` and the groups asked, `mutate` with the client's mutation id and a command), `ServerMessage` (`snapshot`, `since`, `delta`, `refused`), `Delta` and `SyncGroup`. The groups are the project (every entity but milestones and fix items) and one per mission (the mission, its milestones, its fix items). The mission itself is in both, so a list of missions needs no mission group.

In the server, `sync.rs` runs one connection. It subscribes to the project's announcements before any bootstrap reads, so no write falls between them, and skips announcements already in the bootstrap's answer. The writer thread announces every accepted write on a bounded broadcast channel of 1,024, after the commit and before it answers its caller, so announcements reach connections in `syncId` order and the writer never waits for a receiver. A receiver that lags is closed with code 1013 and bootstraps again. A frame that cannot be written within `send_timeout` (10 s by default) ends the connection too: without it a client that stops reading would block in the socket and never see it had lagged.

The upgrade sets a 4 KB read buffer, a write buffer of 0, and a 1 MiB maximum message and frame. A ping goes every 30 s, and a client silent through three of them is dropped. `SyncLimits` holds these values, and `Server::set_sync_limits` changes them before the server is shared (the tests use it).

Idempotent mutations: migration `0002-mutations.sql` adds `mutations (token, mutation, written)`. `Work::Mutate` writes the command and the row in the same transaction. A second send under the same token and id answers `Done::Replayed` with the original `Written`, writes nothing and takes no `syncId`.

## Choices not in the mission

- A bootstrap from a recent `syncId` answers with the latest snapshot of each entity written since (`since`), not the events: the cache stores snapshots, and replaying events would need the model on the client. The window is 10,000 `syncId`s of the project, counted as the mission says in events; a `syncId` older than that or ahead of the project gets a full snapshot.
- Allocations and drive saves take a `syncId` but change no entity, so they are announced as deltas with no entities, and a client sees every `syncId` in turn. A delta carries only the entities in the receiver's groups; the author's own mutation is confirmed with all its entities whatever its groups.
- A `mutate` before a `bootstrap`, or an allocation sent as a mutation, is refused (allocations stay on HTTP). Mutation rows are never pruned yet.

## Checklist

- Bootstrap, no `syncId` against a recent one: `sync::a_bootstrap_gets_snapshots_without_a_sync_id_and_only_what_changed_with_a_recent_one`.
- Two clients receive each other's mutations in `syncId` order: `sync::two_clients_each_receive_the_others_mutation_as_a_delta_in_sync_id_order`, which also shows a mission-only client receiving empty deltas for every `syncId`.
- Same mutation id twice writes once: `sync::a_mutation_sent_twice_writes_once_and_both_sends_get_the_same_delta`, from the same and from a second connection, with `syncId` 1 and one decision at the end.
- Stalled client: `sync::a_client_that_stops_reading_is_disconnected_and_the_writer_does_not_slow_down`. A client that reads nothing while 10,000 8 KB deltas go out is disconnected after receiving fewer than 10,000, and the writer's rate stays above half its rate with no client. The test prints both rates.
- Local gates, as the human asked on 2026-12-05: `cargo fmt`, the tests of `minifactory-server` and `minifactory-protocol` (39 and 5 pass) and `cargo clippy -p minifactory-server -p minifactory-protocol --all-targets -- -D warnings` are clean. The workspace run is left to CI.
- Memory per idle connection: `sync::idle_connections_memory` (run with `--nocapture`) spawns the binary and opens 1,000 connections: 12,392 kB before, 23,700 kB after, about 11.6 KB per connection, against 130 KB that axum's defaults would hold.
- Not measured here: the time from a write's call to its return and to its confirmation, which belongs to the client slices (MIS-0163, MIS-0164).

## Dependencies

axum gains its `ws` feature (MIT), tokio the `time` feature, and `tungstenite` 0.28 (MIT or Apache-2.0) is a dev-dependency, the client the sync tests use and the CLI will use.

New in Cargo.lock, all MIT or Apache-2.0 (BSD for none): under axum's websocket support, tokio-tungstenite, tungstenite, sha1, data-encoding, utf-8; under tungstenite, rand, rand_chacha, rand_core, ppv-lite86, zerocopy, zerocopy-derive, generic-array, version_check; and the target crates wasip2 and wit-bindgen.

## The review's fix round

A bootstrap sent right after a mutation could overtake its confirmation: queued announcements are now forwarded before the next message is read. A bootstrap that adds a group is answered with a full snapshot, whatever `syncId` it names. The close frame sent to a lagging client has the same time limit as any other send. Not changed: the lag path (code 1013) is not shown apart from the send timeout by a test, and a replayed mutation's delta may carry a `syncId` older than ones already sent, which the protocol documents.
