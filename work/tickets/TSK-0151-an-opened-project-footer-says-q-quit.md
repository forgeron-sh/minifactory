+++
id = "TSK-0151"
type = "TSK"
title = "In minifactory overview, the footer of an opened project says q quit, though q goes back to the overview"
status = "triage"
priority = ""
source = "NB-0151, MIS-0043 review 1"
closed_by = ""
+++

## What

In `minifactory overview`, the footer of an opened project says `q quit`, though `q` goes back to the overview. An accepted risk of MIS-0043, kept so it is not lost: a footer that knows it is inside the overview would say `q back`.

## Where

- Note: `work/archive/notebook/NB-0151-an-opened-project-footer-says-q-quit.md` (kind `trap`)
- File: crates/minifactory-cli/src/view/draw.rs
- Commit: 6b015b0
- Actor: normal use
- Evidence: read only
- Disposition: none
