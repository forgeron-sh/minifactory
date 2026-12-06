+++
id = "DEF-0342"
type = "DEF"
title = "At 120 columns the longest Notes rows (an acknowledged alert with a grade) lose their type pill"
status = "triage"
priority = ""
source = "NB-0342, MIS-0117 review"
closed_by = ""
+++

## What

At 120 columns the longest Notes rows (an acknowledged alert with a grade) lose their type pill: `draw_list` drops the leftmost pill first when the pills do not fit. The type is the pill a reader of Notes needs most; dropping the scope or the status first would keep it.

## Where

- Note: `work/archive/notebook/NB-0342-a-long-notes-row-loses-its-type-pill-at-120-columns.md` (kind `defect`)
- File: crates/minifactory-cli/src/view/draw.rs
- Commit: 8c537bf
- Actor: normal use
- Evidence: reproduced
- Disposition: none
