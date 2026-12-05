# MIS-0175 report

## What was built, milestone 1

The protocol gains `EventsBatch` and `EventsAck` and the server gains `POST /p/<slug>/events`. The warehouse of a project has one writer, which now deduplicates on `source` and `id`: `append_batch` writes the events it does not hold, counts the ones it does, and names the ones the envelope's validation refuses. The held identities are read from the raw files at the first batch, so opening a project stays cheap and a restart keeps the guarantee.

On the machine, a source run no longer needs a local writer to hand events on: `source::ingest` takes a `Sink`, implemented by the local `Writer` and by the new `Spool`. A spool closes one file per run, written under a temporary name and renamed, named so that files sort in the order they were made. `events ingest` scrubs and wraps as before, closes the spool, sends every closed file of the project oldest first, and deletes each once acknowledged. A server that cannot be reached is a warning naming how many files wait; the next run sends them first.

The scrubber stays on the client, so the server never receives a secret it would have to forget.

## Differences from the mission text

- MIS-0147 has only its first milestone on main, so `project add` and `login` do not exist. The target comes from `MINIFACTORY_SERVER`, `MINIFACTORY_PROJECT` and `MINIFACTORY_TOKEN`, all three or none. When MIS-0147 lands, `Target::from_env` is the one place to replace.
- Without a target, `events ingest` and `events query` keep the local warehouse. Removing that path belongs to MIS-0176 (DEC-0109). With a target, `ingest` skips local compaction and alert rules, which move to the server.
- `crates/minifactory-cli/src/client/mod.rs` is outside the touches: one method, `events`, was added to it, because the client is the only way to the server.
- The dedup set reads raw files only. An event older than a compacted day, sent again, would be stored twice; the view keeps the latest. The server has no compaction yet (MIS-0176).
- The Rust client for the checklist line "two clients of the same project, one query" is shown by raw line counts, since the query needs the `duckdb` binary, which this session lacks. CI has it.

## Checklist

- A batch sent twice is stored once: `a_batch_sent_twice_is_stored_once_even_across_a_restart`, `a_batch_of_events_is_acknowledged_and_a_replay_is_counted_as_held` (`cargo test -p minifactory-server`).
- Masked on the wire: `a_value_that_matches_a_scrubber_rule_leaves_the_machine_masked` reads the lines the server stored, not the machine's files (`cargo test -p minifactory-cli --test send`).
- Offline then online, spool empty afterwards: `events_wait_in_the_spool_while_the_server_is_away_and_arrive_when_it_returns`.
- Two machines, one project: `two_machines_of_one_project_fill_the_same_warehouse`.
- Spool order and atomicity: `closed_files_come_back_oldest_first_and_whole` in `minifactory-events`.
- Not run here: the tests that call `duckdb` (three in `tests/server/warehouse.rs`, one in `minifactory-events/tests/alert.rs`, `tests/events`), for lack of the binary; CI runs them. Clippy, the workspace suite and CI build times are left to CI.

## Tests made false

None needed changing except `tests/server/warehouse.rs`, which called the removed `append` and now calls `append_batch`; the local engine's tests stay true until MIS-0176.
