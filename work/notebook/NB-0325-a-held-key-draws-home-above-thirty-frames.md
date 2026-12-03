+++
id = "NB-0325"
status = "open"
source = "MIS-0105 review 1"
file = "crates/minifactory-cli/src/view.rs"
commit = "6a00a31"
kind = "question"
actor = "normal use"
evidence = "read in the code"
disposition = "none"
+++

Only the idle wait of the view loop is paced, so each key draws a frame: a held key draws Home above the 30 frames a second of DEC-0062. Drawing on each key keeps the view responsive; whether DEC-0062 meant a ceiling or the idle rate is open.
