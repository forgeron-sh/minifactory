+++
id = "TSK-0343"
type = "TSK"
title = "draw_card gives the corner one more column so reviewer 2h00m fits a card at 120 columns; a corner that fills…"
status = "triage"
priority = ""
source = "NB-0343, MIS-0120 review"
closed_by = ""
+++

## What

`draw_card` gives the corner one more column so `reviewer 2h00m` fits a card at 120 columns; a corner that fills the card now starts in the padding column next to the left border. Cosmetic; a shorter span format (`2h`) would give the column back.

## Where

- Note: `work/archive/notebook/NB-0343-a-full-width-card-corner-touches-the-left-border.md` (kind `note`)
- File: crates/minifactory-cli/src/view/draw.rs
- Commit: 83f9a9c
- Actor: normal use
- Evidence: read in the code
- Disposition: none
