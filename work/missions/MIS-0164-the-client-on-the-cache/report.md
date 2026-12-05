# MIS-0164 report

## What was built

`minifactory_cli::client::Sync` (`client/sync.rs`, `client/ws.rs`): one thread per process that owns the project's WebSocket. It connects with the bearer token and the protocol version header (https through rustls with the ring provider, the roots ureq already trusts), sends the cache's `bootstrap` for the asked groups, then every write the server has not answered, in order, then what callers queue. It applies each server message to the `Cache`, answers a gap with the bootstrap the cache asks for, pings every 30 seconds, treats four silent intervals as a dead connection, and reconnects with a doubling wait (250 ms to 10 s).

`Sync::write(command)` queues the write in the cache and returns once it is pending (the cache shows it through the model). The returned `Mutation` gives `outcome()` and `wait(timeout)`: `Confirmed` when its delta arrives, `Refused(refusal)` with the server's message when it is refused, after which the cache has dropped the write and its local effect. `cache_path(data, url, slug)` names the file `<data>/cache/<server>-<slug>.sqlite`, the server being part of the name because two servers can both host a project `demo`. A write queued by a process that ended is sent by the next one that opens the same file.

`Store::with_sync` routes `append` (creations and events) through the thread and waits up to 30 seconds for the answer, returning the confirmed head or the refusal as the store's usual error. `Client::append_command` builds the command from the same arguments as `Client::append`.

## Choices not in the mission

- Routing is opt-in. A short CLI command does one HTTP request; a WebSocket connection and a bootstrap would make it slower. The thread serves long-lived processes: the view (MIS-0150) and the runner. The binary's data directory is private to `events.rs`, so a caller passes it to `cache_path`.
- Group and drive commands keep no local effect: MIS-0163 left them to the server's judge, and copying the board checks into the client would let the two disagree.
- A write is sent again after every reconnection until answered. The server answers a repeat with its first delta, so a write cut after `mutate` is applied once.

## Checklist

All in `crates/minifactory-cli/tests/sync/sync.rs`, against a real server with a TCP proxy that tests cut, refuse and hold back.

- Returns before its delta, pending then confirmed: `a_write_returns_before_its_delta_and_shows_pending_then_confirmed`. Timing with the server's answer held 300 ms: the call returned in 1.8 ms and the confirmation came 308.7 ms after the call.
- Refused write removed, with the server's message: `a_write_the_server_refuses_leaves_the_cache_with_the_servers_message`.
- Cut after `mutate`, before the delta: `a_connection_cut_after_mutate_and_before_the_delta_applies_the_write_once` (history holds one acceptance).
- Writes while unreachable, in order: `writes_made_while_the_server_is_unreachable_are_applied_in_order_on_return` (an acceptance only holds if its creation came first).
- Queued gate on a moved entity refused and removed: `a_queued_gate_on_an_entity_another_actor_moved_is_refused_and_removed`.
- Queue survives the process: `a_write_queued_by_one_process_is_sent_by_the_next`. Store routing: `a_store_with_a_sync_writes_events_through_the_cache_and_returns_the_confirmed_head`. Cache path: `the_cache_file_is_named_by_server_and_project`.
- Local gates: `cargo fmt`, `cargo test -p minifactory-cli`. Clippy and the workspace run are left to CI. The server's memory per idle connection is MIS-0162's report.

## Dependencies

`tungstenite` 0.28 moves from dev to normal dependencies of the CLI, and `webpki-roots` 1 is added, both already in `Cargo.lock` through the server and ureq.
