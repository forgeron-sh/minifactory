# MIS-0249 report

## What was built

The factory's Settings events now travel in an export. The manifest gained `settings` (the event count) and `settings_record` (the record those events fold to), both defaulted so an export written by MIS-0159 still reads as a project with no Settings. The server has `GET /p/<slug>/export/settings?until=` and the import step `Import::Settings` (`POST /p/<slug>/import/settings`), which writes each event as it was written (sequence, `syncId`, actor, token, time) and refuses a sequence gap or a `syncId` outside the export. The final check counts the Settings events and folds them with `fold_settings`, and refuses to open the project when the fold differs from the manifest's record. The CLI writes `settings.jsonl` after the snapshots and sends it after the events; an export folder without that file imports as no Settings. No table changed, so the schema version stays 5.

## Differences from the mission text

- The expected record travels in the manifest, not in the final request, so `Import::Finish` is unchanged.
- The recorded MIS-0159 export is tested as its manifest JSON without the new fields, not as a folder.

## Checklist

- Three Settings changes export and import with the same record and events: `cargo test -p minifactory-server --test server import::settings_travel_with_an_export_and_read_back_the_same`.
- No Settings gives a count of 0 and the default record: `import::a_project_with_no_settings_exports_a_count_of_zero_and_imports_the_defaults`.
- Altered Settings are refused, the project stays importing: `import::settings_altered_after_the_export_are_refused_and_the_project_stays_importing`.
- An export without a Settings count still reads: `import::a_manifest_written_before_settings_travelled_reads_as_no_settings`; the CLI round trip still passes: `cargo test -p minifactory-cli --test cli export_import` (5 tests).
- `cargo fmt` done; clippy and the full suite are left to CI, as the project method says.
