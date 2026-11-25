# Milestone 4 contract: `drive clean`, end to end

| Requirement | Variants | Test (crates/minifactory-cli/tests/cli/clean.rs) |
| --- | --- | --- |
| `drive clean <DRV-ID>` cleans one drive; text and `--json` name it, the folder left, whether the authority was reached | text; json; no authority; with authority (reached) | `one_drive_is_cleaned_and_its_folder_left`, `with_an_authority_the_clean_reaches_it` |
| `drive clean` with no id cleans every eligible drive and lists the others with their reason | done + abandoned cleaned; ready, permanent notebook, already cleaned skipped | `all_eligible_drives_are_cleaned_and_the_others_listed` |
| Permanent drive refused (`notebook` from `drive create`) | by id | `a_permanent_drive_is_refused` |
| Drive of a `ready` mission refused | by id | `a_drive_of_a_ready_mission_is_refused` |
| Human gate: each agent role refused, nothing written | author, coder, reviewer, fixer; with and without id | `drive_clean_is_a_human_gate_refused_to_every_agent_role` |
| After a clean, `drive restore`, `drive save`, `diff` each exit 1 with one line | each | `restore_save_and_diff_refuse_a_cleaned_drive` |
