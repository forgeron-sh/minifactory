+++
id = "TSK-0328"
type = "TSK"
title = "MISSIONS_FOLDER in initiative.rs repeats the folder name that layout::prefix(EntityKind::Mission) already…"
status = "triage"
priority = ""
source = "NB-0328, MIS-0094 review 1"
closed_by = ""
+++

## What

`MISSIONS_FOLDER` in `initiative.rs` repeats the folder name that `layout::prefix(EntityKind::Mission)` already gives. A change of layout would leave `is_mission_ref` behind; reading the prefix from `layout` removes the copy.

## Where

- Note: `work/archive/notebook/NB-0328-missions-folder-repeats-the-layout-prefix.md` (kind `design`)
- File: crates/minifactory-cli/src/initiative.rs
- Commit: 764cd38
- Actor: normal use
- Evidence: read in the code
- Disposition: none
