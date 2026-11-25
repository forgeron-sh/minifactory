# Milestone 2 contract: the store records the clean and refuses later use

| Requirement | Variants | Test (crates/minifactory-store/tests/store/clean.rs) |
| --- | --- | --- |
| Clean under the lock, rule checked against the stored mission, `Cleaned` appended, content ref deleted; drive ref keeps its history | done owner, saved drive; abandoned owner; never-saved drive (no content ref) | `a_done_missions_drive_is_cleaned_and_its_history_kept`, `an_abandoned_missions_drive_is_cleaned`, `a_drive_never_saved_is_cleaned_too` |
| Each refused clean writes nothing | permanent; no owner; each unfinished state (draft, ready, running, review, problem); already cleaned | `every_refused_clean_writes_nothing` (refs before and after) |
| `save_drive`, `restore_drive`, `drive_save_files` refuse a cleaned drive with a new error naming it | each of the three; save 0 and save 1 for drive_save_files | `save_restore_and_reading_a_save_refuse_a_cleaned_drive` |
| New `StoreError` variants get an arm in every exhaustive match in the CLI | failure.rs, drive.rs, init.rs, read.rs, diff.rs, any the compiler names | compiler (no `_` arm) |
