+++
id = "NB-0322"
status = "open"
source = "MIS-0104 review 1"
file = "crates/minifactory-cli/src/view/icons.rs"
commit = "e71f66f"
kind = "question"
actor = "normal use"
evidence = "read"
disposition = "none"
+++

In the ASCII icon set, `Icon::glyphs` uses one cell (`o`, `x`, `<`) where the prototype uses `[ ]`, `[x]` and `<>`. DEC-0062 allows marks of one or two characters; MIS-0104's checklist asked for every glyph one cell wide. The human may prefer the prototype's: one table to change, and the width-1 line relaxed for the ASCII set.
