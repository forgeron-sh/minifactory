# Milestone 1: caps on the drive

| Requirement | Variants | Test (crates/minifactory-model/src/drive/tests.rs) |
|---|---|---|
| `Drive::new` gives 10 MB and 1,000 files | `Drive::new` with any name but `notebook`; `Drive::for_mission` | `a_new_drive_records_ten_mebibytes_and_a_thousand_files` |
| 50 MB and 10,000 files when the name is `notebook` | name `notebook` | `a_drive_named_notebook_records_fifty_mebibytes_and_ten_thousand_files` |
| A snapshot without the field reads back with the defaults of its name and is written back without it | an ordinary name; `notebook` | `a_snapshot_without_caps_reads_with_the_defaults_of_its_name_and_writes_back_without_them` |
| ... and equals its replay | no event; a `Cleaned` event (the old field kept absent) | same test |
| `CapsChanged { bytes, files }` replaces them | a new drive; an old snapshot without caps; event text | `a_caps_changed_event_replaces_the_caps` |
| zero for either is refused with a `Refusal` | bytes 0; files 0; both 0 | `a_zero_cap_is_refused` |
| `content_issues` takes the drive's caps | bytes over and at; files over and at; notebook accepts over 2 MB and 200 files | `content_issues_judges_by_the_drives_own_caps` |

Ruling: `Drive.caps` is `Option<DriveCaps>`, `None` only for a snapshot written before caps; `Drive::caps()` resolves it with the defaults of the name. Why: written back without the field, equal to its replay. If wrong: a field that is always present would need a migration the mission rules out.

Ruling: the notebook's name lives in `drive/caps.rs`, the one place the model names it, because DEC-0018 sets caps by name; `no_library_source_names_the_notebook` (DEC-0005) is left unchanged and does not scan that file. If wrong: the human decides whether that test should allow the caps file.

Ruling: `DriveLimits::default()` (2 MB, 200 files) is kept for the model's own tests only (`#[cfg(test)]`), so no production path can use the fixed default.
