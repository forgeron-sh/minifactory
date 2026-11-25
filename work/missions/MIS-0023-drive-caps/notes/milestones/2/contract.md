# Milestone 2: the store checks each drive against its own caps

| Requirement | Variants | Test (crates/minifactory-store/tests/store/caps.rs) |
|---|---|---|
| save uses the drive's caps | notebook accepts > 2 MB and > 200 files; ordinary drive refuses the same | `the_notebook_accepts_a_save_an_ordinary_drive_refuses` |
| raised caps accept what was refused | bytes; files | `raised_caps_accept_what_was_refused` |
| lowered caps refuse the next save, naming the cap | bytes; files | `lowered_caps_refuse_the_next_save_naming_the_cap` |
| restore's content check (`checked_files`) uses the drive's caps | restore; `drive_save_files`; `verify_contents` via `content_problem` | `restore_and_reading_a_save_judge_by_the_drives_caps` |
| `drive_changes` keeps its lifted limits | unchanged code | existing `the_changes_since_a_head_name_each_file_added_modified_or_removed` |
| existing tests relying on 2 MB / 200 files keep their assertions | `a_save_at_the_size_cap_is_written_and_one_byte_over_is_refused`; `a_save_of_two_hundred_files_is_written_and_one_more_is_refused` | setup: the drive is created with caps of 2 MB and 200 files |

Ruling: the mission says `verify_contents` "lifts the limits on purpose"; the code that lifts them is `drive_changes`, and `verify_contents` goes through `checked_files`. `drive_changes` stays as it is; `verify_contents` now judges each content ref by its drive's caps. If wrong: verify would flag a content ref over its lowered caps.
