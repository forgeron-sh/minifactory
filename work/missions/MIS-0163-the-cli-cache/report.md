# MIS-0163 report

## What was built

`minifactory_cli::client::Cache` (`crates/minifactory-cli/src/client/cache.rs`): the cache of one project in one SQLite file (rusqlite, bundled, as the server). Three tables: `meta` (the last applied `syncId` and the groups asked), `entities` (id, sequence, the model's snapshot as JSON) and `pending` (the queue of writes, in order, one row per client mutation id).

The cache does no network I/O. It turns each message of the server into a change of its own state and tells the caller what to send, so the socket thread of MIS-0164 owns the connection and the cache owns the rules.

- `bootstrap(groups)` gives the message to send: from the last `syncId` when the groups are already held, from nothing when a group is new.
- `apply(message)` runs in one transaction. A `snapshot` replaces the entities, a `since` upserts them. A `delta` applies only when it is the next `syncId` (or at or before the last one, when it is a mutation sent again). A `delta` that skips a `syncId`, or arrives before any bootstrap, applies nothing and returns `Applied::Gap` with the bootstrap to send from the last confirmed `syncId`. An entity is stored only when its sequence is newer than the cache's own, so a delta applied twice or overtaken by a bootstrap changes nothing. A `delta` naming a mutation settles it. A `refused` removes the mutation and with it its local effect.
- `mutate(id, command)` queues the write (the same id twice stays one row) and returns the message. `pending()` lists the queue oldest first, for the resend on reconnection.
- `read` and `entities` return the confirmed state with the pending writes replayed on top, through the model (`Snapshot::apply` and `validate`, `Stored::create`), each marked `pending` when a write changed it.

## Choices not in the mission

- Pending writes are replayed when read, not stored as a second copy of the state, so confirming or undoing a write cannot leave a trace behind.
- Only an `append` on an entity read at the sequence it names, and a `create` under an allocated number, have a local effect. A creation that waits for its number, a group, a drive command have none until the server confirms. Groups need the board checks of the server's judge, which belong with routing the commands through the cache (MIS-0164). A write the model refuses on top of the confirmed state has no effect and stays queued, for the server to refuse.
- The model's checks that depend on the actor (`refused_for`) are not run locally: the server decides.
- The path of the cache file under the user's data directory, and the socket thread, are MIS-0164's.

## Checklist

- Gap, bootstrap, cache equal to the server's: `cache::a_gap_against_the_real_server_is_cured_by_a_bootstrap_and_the_cache_equals_the_servers` (real server in the test process, a cache that misses `syncId`s 2 to 7 ends equal to a cache bootstrapped from nothing). Unit side: `a_delta_with_a_gap_applies_nothing_and_asks_for_a_bootstrap_from_the_last_sync_id`.
- Order, repeats: `deltas_apply_in_sync_id_order_and_one_applied_twice_changes_nothing`.
- Pending confirmed, undone, replayed on top of deltas, queued in order: `a_pending_write_shows_through_the_model_and_its_delta_confirms_it`, `a_refusal_undoes_the_pending_write`, `pending_writes_replay_on_top_of_what_a_delta_brings_and_queue_in_order`, and against the server `a_mutation_sent_over_the_socket_is_confirmed_and_one_the_server_refuses_is_undone`.
- Groups held only once their snapshot applied, a widened or narrowed set asking for everything, a repeated mutation id keeping its first command (review fixes): `groups_are_held_when_their_snapshot_applies_and_a_changed_set_asks_for_everything`, `a_write_queued_again_under_one_id_sends_the_command_first_stored`.
- Survives a restart: `a_cache_survives_being_closed_and_reopened`.
- Local gates, as the human asked on 2026-12-05: `cargo fmt` and `cargo test -p minifactory-cli`: the 10 cache tests pass and 832 other tests pass. One fails here, `events::tests::every_builtin_view_answers_on_an_empty_warehouse`, because the `duckdb` binary is not on this machine's PATH; CI installs it. Clippy and the workspace run are left to CI.
- Timings of a write's call, return and confirmation need the socket thread: MIS-0164. The server's memory per idle connection is MIS-0162's report (about 11.6 KB).

## Dependencies

`rusqlite` 0.43 (bundled SQLite, already in the tree through the server) in the CLI, and `tungstenite` 0.28 as a dev-dependency (already in the tree). No new crate in `Cargo.lock`.
