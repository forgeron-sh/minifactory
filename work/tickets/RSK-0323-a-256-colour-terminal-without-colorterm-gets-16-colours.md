+++
id = "RSK-0323"
type = "RSK"
title = "The view reads the colour depth from COLORTERM and TERM, not from terminfo"
status = "triage"
priority = ""
source = "NB-0323, MIS-0104 review 1"
closed_by = ""
+++

## What

The view reads the colour depth from `COLORTERM` and `TERM`, not from terminfo. A terminal with 256 colours, an unusual `TERM` and no `COLORTERM` gets the 16-colour steps. The same review confirmed NB-0319 for `World::settings` as well as `World::saved_views`.

## Where

- Note: `work/archive/notebook/NB-0323-a-256-colour-terminal-without-colorterm-gets-16-colours.md` (kind `risk`)
- File: crates/minifactory-cli/src/view/look.rs
- Commit: e71f66f
- Actor: normal use
- Evidence: read
- Disposition: none
