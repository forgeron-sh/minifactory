# Milestone 3: `drive caps`, end to end

| Requirement | Variants | Test (crates/minifactory-cli/tests/cli/caps.rs) |
|---|---|---|
| `drive caps <DRV> --bytes N --files N` appends `CapsChanged` and prints the new caps | --bytes only; --files only; both; neither refused | `drive_caps_changes_either_cap_or_both_and_prints_them`, `drive_caps_without_an_option_is_refused` |
| zero refused | --bytes 0; --files 0 | `a_zero_cap_is_refused_with_nothing_written` |
| human gate | author, coder, reviewer, fixer, nothing written | `drive_caps_is_a_human_gate_refused_to_every_agent_role` |
| `show` prints caps, text and JSON | new drive; `notebook` drive | `show_prints_the_default_caps_of_a_new_drive_and_of_the_notebook` |
| caps raised then a save that passes | | `raised_caps_let_a_refused_save_pass` |
| a save over a cap names the cap and `minifactory drive caps` | bytes; files | `a_save_over_a_cap_names_the_cap_and_the_command` |
