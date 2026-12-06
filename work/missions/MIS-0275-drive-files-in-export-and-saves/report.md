# MIS-0275 report

## What was built

**Milestone 1, export and import.** The live files of every drive travel with a project export, each with the version the server holds it at (the `syncId` of the write that made it).

- Protocol: `ExportedFile { drive, path, version, size }` and `ExportManifest.drive_files`, the count of live files (`#[serde(default)]`, so an older export reads as drives with no files).
- Server: `Project::export_files(until)` lists the live files at their newest version not past `until`; `Project::export_file_bundle(drive, until)` returns their content. Routes `GET export/files?until=`, `GET export/files/{drive}?until=` and `POST import/files/{drive}` (a bundle with `meta` and `files/<path>`, as for a save). `Import::Files` writes the rows and content at the exported versions; the writer refuses a drive the import does not hold, a drive that has files already, a version of 0 or past the export's last `syncId`, a bundle that does not match the list (count, content, size), and the final check refuses an import whose number of drive files differs from the manifest's, so a drive missing from an import is caught before the project opens.
- CLI: `project export` writes `drive_files.jsonl` and `drives/<DRV>/files/<path>`; `project import` reads them back and checks the count against the manifest.
- Deleted files are not exported (a deletion is not a file), and neither are the older versions, the holders, the conflict rows or the batch answers: an imported drive is a fresh start for its sessions, whose next change starts from the exported version.

**Milestone 2, save and restore.**

- `Work::SaveFiles` reads the drive's live files into a bundle and saves it as any save is (`State::save`, same rules of DEC-0018 and DEC-0004), so a snapshot holds its content and survives the pruning of versions. It is the "list of paths and versions" of the mission with the content kept, since a version older than the 16 kept could not be restored otherwise.
- `Work::RestoreFiles(FilesRestore)` diffs the save against the drive as it is now and sends the differences as the changes of one ordinary files batch, so the other holders receive them as a `files_delta` and each file is judged by the model like any change. Each change starts from the version the restoring session had at `since` (its last applied `syncId`): a file changed by someone else after that is merged if the texts do not overlap, otherwise the newer version keeps its name and the snapshot's content goes to `name.conflict-<session>.<ext>`. A file the save lacks is deleted only if the session had it; one added by someone else since stays. A save that does not exist is a 404; a restore with nothing to change takes no `syncId`.
- Routes `POST drives/{drive}/files/save` and `POST drives/{drive}/files/restore`, and `Client::save_drive_files` and `Client::restore_drive_files`.

## Decision taken

The CLI commands `drive save` and `drive restore` are not rewired. They still work on the local folder and the old saves, which is what the folder holds until the watcher (MIS-0270) syncs it, and pointing them at the server's files now would make `drive save` ignore what an agent wrote in its folder. The server and the client are ready; the switch of the two commands belongs to MIS-0270 and MIS-0272. Restore also needs `since`, which only the watcher knows.

## Touches widened (authorized by Ely, 2026-12-05 21:43 UTC)

`crates/minifactory-cli/src/client/mod.rs` (the client methods), `crates/minifactory-cli/src/project/transfer.rs` (export and import files), `crates/minifactory-server/tests/server/import.rs` (the manifest literal, helpers made `pub(crate)`), `crates/minifactory-protocol/src/lib.rs` re-exports.

## Checklist

- A drive of ten files exports and imports with the same files and versions: `drive_export::a_drive_of_ten_files_exports_and_imports_with_the_same_files_and_versions` (nine live after one deletion, edited file at its new version), and `a_project_that_travelled_takes_the_next_change_from_the_version_it_had`.
- A file missing from an import is refused: `an_import_with_a_drive_missing_its_files_is_refused_and_the_project_stays_importing`, `a_file_whose_content_is_missing_or_whose_version_is_too_new_is_refused`, `files_for_a_drive_the_export_does_not_hold_are_refused`.
- Save, edits, restore returns the files as changes the other holders receive: `drive_restore::a_save_records_the_files_the_drive_holds_now_and_a_restore_brings_them_back`.
- A restore over a file edited by someone else keeps both: `a_restore_over_a_file_someone_else_changed_keeps_both_versions`; a file added by someone else is left alone: `a_file_someone_added_after_the_restorer_last_looked_is_left_alone`; deleted files: `a_restore_brings_back_a_file_deleted_before_it_and_keeps_a_copy_of_one_deleted_after_what_the_session_saw`; missing save: `a_restore_of_a_save_that_does_not_exist_is_refused`. Routes: `http::the_routes_of_a_drives_files_answer_for_a_drive_with_none`.
- Gates: `cargo fmt`; `cargo test -p minifactory-server`: 228 passed, 16 failed, the 16 that need the `duckdb` binary this machine lacks (the same 16 as in MIS-0269); `cargo test -p minifactory-cli`: 716 passed, 1 failed (`events::tests::every_builtin_view_answers_on_an_empty_warehouse`, needs `duckdb`). Clippy is left to CI.

## Review round

One pass, one fix: a test for restore over deleted files. The review also noted the CLI commands are not rewired (the decision above, accepted by the coordinator under Ely's delegation) and that clippy and the duckdb tests are left to CI.

## Limits and follow-ups

- Rewire `drive save` and `drive restore` in the CLI to the server's files once the watcher exists (MIS-0270, MIS-0272).
- The export holds no history of file versions, no conflicts and no holders.
- A drive's bundle travels in one request, so a drive near the body limit cannot be exported or imported this way.
