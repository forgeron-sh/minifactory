# MIS-0159 report

## What was built

`minifactory project export <dir>` writes a project as plain files: `events.jsonl` with every event in `syncId` order and its id, sequence, actor, token id and time, `snapshots.jsonl`, `saves.jsonl`, the files of each drive save under `drives/<DRV>/<save>/`, each session's log under `logs/`, and `manifest.json` last, so a folder without one is an export that stopped. The folder must not exist or be empty. The server reads the manifest and every snapshot in one transaction, and the events and saves up to the manifest's `syncId`, so writes during an export cannot make the files disagree. The client does not trust the server with where a file goes: each drive path goes through `check_path`.

`minifactory project import <dir>` restores an export into this repository's project with an owner token. The server side is `Work::Import`, in five steps (`begin`, `events`, `save`, `log`, `finish`) behind `/p/<slug>/import/...`. `begin` refuses an export of another schema version, naming both versions, and a project that is not empty; it records the manifest in a new `import` table, migration 0005, which is what makes a project "importing". While that row exists the writer refuses every write that is not an import step, WebSocket mutations and the server's own flow writes included; reads still work. Imported events are folded with the model (`judge::replay`: apply and validate, without the who-may-write checks, since each event was judged when it was first written) and stored with their original actor, token, time and `syncId`, so the human gate cannot be forged afterwards: only an owner token may send an import step, and only while the project is importing. `finish` compares every snapshot of the export with the one the replay made, and counts events and entities, and only then restores `sync.last` and deletes the `import` row. Running `import` again on a project that is importing drops what it holds (rows and blobs) and starts over.

## Differences from the mission text

- Imported events keep the export's `syncId` rather than getting new ones, so the imported project exports byte for byte the same files.
- The `import` table (migration 0005, after the settings table of main) makes the project schema version 5; `Done::Imported` is a new answer of the writer.
- `finish` carries all the snapshots in one request. That is bounded by the 64 MB body limit; a project whose snapshots exceed it needs the check split, left for later.
- A drive cleaned after the snapshots were read is exported with the saves it still had; the export reads saves once, after the events.
- The manifest of MIS-0148's feature text names `minifactory-server backup`, the release workflow and the self-hosting guide: those are MIS-0160 and MIS-0161.

## Checklist

- A project with missions, milestones, a fix, decisions, a session with a log and two drives (three saves) exports and imports into an empty project of another server, and re-exporting the target gives the same files, snapshots, drive files and log byte for byte: `cargo test -p minifactory-cli --test cli export_import::a_project_exports_and_imports_into_an_empty_project_of_another_server_and_reads_back_identical`.
- An import cut after half its events leaves the project importing; a write by another command is refused on one line; a second import starts over and finishes with the same files: `export_import::an_import_stopped_half_way_leaves_the_project_importing_and_a_second_import_starts_over`.
- Import into a non-empty project, or of an export of another schema version, is refused, writes nothing and leaves the project open: `export_import::an_import_into_a_non_empty_project_is_refused_and_writes_nothing`, `export_import::an_export_of_another_schema_version_is_refused_naming_both_and_writes_nothing`. A human token cannot import, a non-empty export folder is refused: `export_import::an_export_refuses_a_folder_that_is_not_empty_and_an_import_a_human_token`.
- Imported events keep their actors, and are accepted only with an owner token and only while importing; the final check refuses snapshots that differ: `cargo test -p minifactory-server --test server import` (5 tests).
- `cargo fmt` and `cargo clippy -p minifactory-protocol -p minifactory-server -p minifactory-cli --all-targets -- -D warnings` pass. The three `warehouse` tests of the server fail in the sandbox only because the `duckdb` CLI is not on `PATH`; CI installs it. The full workspace suite is left to CI, as the project method says.

## Fix round after review

The final check now also counts saves (the manifest gained `saves`), and refuses a counter below a number in use. Events must arrive in non-decreasing `syncId`, saves in contiguous numbers per drive, and a log may be sent once. The CLI checks the folder (save folders, `saves.jsonl` against the manifest, log names) before the project is touched, and refuses links in an export. Known and left: logs are read after the manifest's `syncId`, so a log of a live session may be longer than at that point (a log takes no `syncId`); and the final check does not count logs, since the server has no cheap list of them.

Not covered: the factory's Settings (`settings_events`, added to main while this was in review) are not part of the export or the import yet, so a project's settings do not travel. They are a separate table with their own fold; a follow-up slice should add them to the manifest and to `finish`.
