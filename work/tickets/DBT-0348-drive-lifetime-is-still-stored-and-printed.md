+++
id = "DBT-0348"
type = "DBT"
title = "DEC-0098 took lifetime off the drive ticket, but Drive.lifetime is still stored and the CLI still prints it"
status = "triage"
priority = ""
source = "NB-0348, MIS-0121 coder"
closed_by = ""
+++

## What

DEC-0098 took `lifetime` off the drive ticket, but `Drive.lifetime` is still stored and the CLI still prints it. Either the field has a reader that needs it, or it goes from the model and the CLI output.

## Where

- Note: `work/archive/notebook/NB-0348-drive-lifetime-is-still-stored-and-printed.md` (kind `debt`)
- File: crates/minifactory-model/src/drive.rs
- Commit: f506262
