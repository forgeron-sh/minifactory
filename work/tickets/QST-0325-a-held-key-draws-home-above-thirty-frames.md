+++
id = "QST-0325"
type = "QST"
title = "Only the idle wait of the view loop is paced, so each key draws a frame"
status = "open"
priority = ""
source = "NB-0325, MIS-0105 review 1"
closed_by = ""
blocking = false
+++

## What

Only the idle wait of the view loop is paced, so each key draws a frame: a held key draws Home above the 30 frames a second of DEC-0062. Drawing on each key keeps the view responsive; whether DEC-0062 meant a ceiling or the idle rate is open.

## Where

- Note: `work/archive/notebook/NB-0325-a-held-key-draws-home-above-thirty-frames.md` (kind `question`)
- File: crates/minifactory-cli/src/view.rs
- Commit: 6a00a31
- Actor: normal use
- Evidence: read in the code
- Disposition: none
