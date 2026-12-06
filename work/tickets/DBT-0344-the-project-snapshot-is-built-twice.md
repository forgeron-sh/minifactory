+++
id = "DBT-0344"
type = "DBT"
title = "Live (the view of the starting repository) and Opened (a project opened from view --all) build the Project…"
status = "triage"
priority = ""
source = "NB-0344, MIS-0122 fix round 1"
closed_by = ""
+++

## What

`Live` (the view of the starting repository) and `Opened` (a project opened from `view --all`) build the Project page's snapshot the same way, in two places; one helper would keep them from drifting.

## Where

- Note: `work/archive/notebook/NB-0344-the-project-snapshot-is-built-twice.md` (kind `debt`)
- File: crates/minifactory-cli/src/overview/screen.rs
- Commit: 59db2a9
