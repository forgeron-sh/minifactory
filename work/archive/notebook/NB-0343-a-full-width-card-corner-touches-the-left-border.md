+++
id = "NB-0343"
status = "open"
source = "MIS-0120 review"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "83f9a9c"
kind = "note"
actor = "normal use"
evidence = "read in the code"
disposition = "none"
+++

`draw_card` gives the corner one more column so `reviewer 2h00m` fits a card at 120 columns; a corner that fills the card now starts in the padding column next to the left border. Cosmetic; a shorter span format (`2h`) would give the column back.
