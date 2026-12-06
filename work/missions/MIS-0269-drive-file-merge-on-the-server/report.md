# MIS-0269 report

## What was built

A drive on the server now holds files with versions, beside the saves of DEC-0004, which are untouched.

**Model** (`drive/merge.rs`, no I/O). `merge_lines` is a three-way merge by lines (a longest-common-subsequence diff of each side against the common text; two changes that touch, or sit next to each other, do not merge; a text too large for the diff table is not merged). `resolve` decides one change from the version the sender started from, the file the server holds and the common text: `Applied`, `Unchanged`, `Merged`, `KeepBoth` (the server's file stays, the sender's goes to a copy) or `KeepServer` (the sender deleted a file that changed). `conflict_path` names the copy `name.conflict-<session>.<ext>`, renames a copy that is sent again for the new session instead of marking it twice, and numbers a name already taken.

**Server.** Migration 0011 adds `drive_file_versions`, `drive_holds`, `drive_conflicts` and `drive_batches`. A version is the `syncId` of the write that made it, so no counter is needed. The content is under `blobs/files/<DRV>/<version>/<path>`, behind four new `Blobs` methods. `Work::Files(FilesBatch)` runs in the writer's transaction (`writer/files.rs`): each file is judged on its own (layout, secret, kind, size cap, folder and case clashes, the drive's totals), a refused file is reported with its reason and the rest applies, the change is resolved by the model, a copy is a version like any other, and a conflict row records the server's version and the copy. The 16 newest versions of a file are kept (`VERSIONS_KEPT`); a change that started from an older one has no common text and is kept as a copy. A batch is answered once: sent again with the same id, the first answer comes back and nothing is written. A clean of a drive removes its files too.

**Protocol.** `ClientMessage::Files(FilesBatch)`, `ServerMessage::Files(FilesAnswer)` and `ServerMessage::FilesDelta(FilesDelta)`; contents travel as base64 in the JSON frames (`base64` 0.22, already a dependency of the server). A batch makes its sender a holder of the drive, even with no change, and `since` asks for what changed after a `syncId` (conflicts included). The writer's announcement carries the batch's files and conflicts; each connection that holds the drive, and did not send the batch, gets them as a `files_delta` beside the usual empty `delta`.

## Touches widened (authorized by Ely, 2026-12-05 21:43 UTC)

- `Cargo.lock` and `crates/minifactory-protocol/Cargo.toml` (the `base64` dependency).
- `crates/minifactory-cli/src/client/cache.rs` and `client/sync.rs`: one arm each, so the two new server messages are ignored until the watcher (MIS-0270) reads them. The match there is exhaustive and could not compile otherwise.
- `crates/minifactory-server/tests/server/import.rs`: the schema constant of the tests, 9 to 10, for the new migration.

## Checklist

- Change on an unchanged file applies, non-overlapping text changes merge, overlapping ones keep the server's file and write `name.conflict-<session>.<ext>`: model `a_change_on_an_unchanged_file_applies`, `non_overlapping_text_changes_merge_from_the_common_version`, `overlapping_text_changes_keep_both`; server `a_change_on_an_unchanged_file_applies_under_the_next_version`, `two_text_changes_that_do_not_overlap_merge_into_one_version`, `two_overlapping_changes_keep_the_servers_file_and_write_a_copy`.
- Binary file changed twice, file deleted by one side and changed by the other: model `a_binary_file_changed_twice_keeps_both`, `a_file_deleted_here_and_changed_there_keeps_the_changed_one_as_a_copy`, `a_file_deleted_by_the_sender_and_changed_on_the_server_stays`; server `a_binary_file_changed_twice_keeps_both`, `a_file_deleted_by_one_side_and_changed_by_the_other_keeps_both`.
- File over the cap and file with a secret refused with the reason, the rest applies: server `a_file_over_the_cap_and_a_file_with_a_secret_are_refused_and_the_rest_applies`.
- Two sessions holding a file both receive its conflict: server `two_sessions_that_hold_a_file_both_find_its_conflict_in_their_next_delta`, and over the socket `two_connections_that_hold_a_file_both_get_its_conflict_in_their_next_delta`.
- A conflict copy edited and sent again is not marked twice: model `a_copy_edited_and_sent_again_is_not_a_copy_of_a_copy`; server `a_conflict_copy_edited_and_sent_again_is_not_a_copy_of_a_copy`.
- Versions kept long enough, and no longer: server `the_server_keeps_enough_versions_to_find_a_common_ancestor_and_no_more`. A batch sent again writes once: `a_batch_sent_again_writes_once_and_gets_its_first_answer` and, on the socket, `a_batch_sent_again_over_the_socket_is_answered_alike_and_announced_once`.
- Gates: `cargo fmt`; `cargo clippy -p minifactory-model -p minifactory-protocol -p minifactory-server -p minifactory-cli --all-targets -- -D warnings` clean; `cargo test -p minifactory-model --lib drive::merge`: 23 passed; `cargo test -p minifactory-server --test server files::`: 10 passed; `sync::`: 11 passed. The rest of the server and CLI suites pass except the tests that need the `duckdb` binary, which this machine does not have (16 in the server, 1 in the CLI); CI installs it.

## Tests removed

None.

## Review round

One pass, three fixes: a batch with no change needs only the right to read the drive, not to write it; an answer replayed by batch id goes only to the same drive and session (test `a_batch_id_used_by_another_session_is_refused_and_leaks_nothing`); content written by a batch that fails midway is removed.

## Limits and follow-ups

- A first batch with no `since` answers with every live file of the drive, whole. The socket's message cap is 1 MiB, so a drive that large cannot be loaded this way; `start` (DEC-0115) should load a drive by another route, or the watcher should ask by path. A single file above about 750 KB cannot cross the socket either, since the cap applies to the base64 text.
- The files of a drive are not in the export and import of a project, nor in the saves. `drive save` and `restore` still work on saves only; how the two stores meet is for MIS-0270 and MIS-0272.
- A conflict is recorded and sent to the holders; writing it to `.minifactory/conflicts.md` and the log line is the watcher's (MIS-0270).
- `drive_batches` grows with each batch and is never pruned, as `mutations` does.
- The job-token scope of a files batch is the drive entity, as for a save.
