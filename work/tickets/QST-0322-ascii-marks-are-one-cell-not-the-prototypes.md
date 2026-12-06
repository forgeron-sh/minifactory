+++
id = "QST-0322"
type = "QST"
title = "In the ASCII icon set, Icon::glyphs uses one cell (o, x, <) where the prototype uses [ ], [x] and <>"
status = "open"
priority = ""
source = "NB-0322, MIS-0104 review 1"
closed_by = ""
blocking = false
+++

## What

In the ASCII icon set, `Icon::glyphs` uses one cell (`o`, `x`, `<`) where the prototype uses `[ ]`, `[x]` and `<>`. DEC-0062 allows marks of one or two characters; MIS-0104's checklist asked for every glyph one cell wide. The human may prefer the prototype's: one table to change, and the width-1 line relaxed for the ASCII set.

## Where

- Note: `work/archive/notebook/NB-0322-ascii-marks-are-one-cell-not-the-prototypes.md` (kind `question`)
- File: crates/minifactory-cli/src/view/icons.rs
- Commit: e71f66f
- Actor: normal use
- Evidence: read
- Disposition: none
