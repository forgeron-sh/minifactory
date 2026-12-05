# MIS-0160 report

## What was built

`minifactory-server backup <dir>` (`crates/minifactory-server/src/backup.rs`) copies a data directory, running or not, into an empty directory. `server.sqlite` and each project's `state.sqlite` are copied with SQLite's online backup API in one step, which holds a single read transaction for the whole copy, so concurrent writes can neither tear the copy nor restart it. The project list is read from the copy of `server.sqlite`, so a project created during the backup is wholly in or wholly out. Each project's blobs are copied after its database, skipping `.partial-*` save directories: a save's files are renamed into place before its transaction commits, so every save the copied database lists is on disk, and a log can only be longer than at the time of the copy, which is harmless because a log takes no `syncId`. `server.toml` is copied too, and `backup.json` records each project's `syncId`, read from the copy and not from the live database.

Restoring is copying the directory back; `serve` on it answers the same queries. A backup into a directory that is not empty is refused and writes nothing. The only new dependency feature is rusqlite's `backup`, with no new crate.

## Checklist

- Backup under 16 writers: `backup::a_backup_taken_while_16_clients_write_restores_at_the_sync_id_of_its_manifest` runs 16 clients creating decisions, takes two backups meanwhile, then opens each copy as a server and checks that its `syncId` equals the manifest's, that it holds exactly that many decisions numbered one to n, that a hand-written log was carried, and that the manifest's `syncId` lies strictly between the start and the end of the writes. It passes.
- Refusal: `backup::a_backup_into_a_directory_that_is_not_empty_writes_nothing` passes.
- Local gates, as the human asked: `cargo fmt` and the touched crate's tests only. Clippy and the rest of the workspace are left to CI.

## Review round

The one-pass review found no blocking bug. Fixed: the `.partial-` skip now applies only to the entries of a drive's folder, not to files inside a save; the retry on a busy source is bounded; a failed backup says its target may be half written; each copy is switched to journal mode DELETE so it stands alone with no `-wal` beside it; the test no longer assumes a write lands after the snapshot. Not done: a test that saves to a drive (only a log file is checked). The clippy and workspace test line of the mission's checklist is left unticked until CI is green.
