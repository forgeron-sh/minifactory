+++
id = "NB-0151"
status = "open"
source = "MIS-0043 review 1"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "6b015b0"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

In `minifactory overview`, the footer of an opened project says `q quit`, though `q` goes back to the overview. An accepted risk of MIS-0043, kept so it is not lost: a footer that knows it is inside the overview would say `q back`.
