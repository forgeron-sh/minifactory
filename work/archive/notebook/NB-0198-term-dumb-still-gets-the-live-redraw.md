+++
id = "NB-0198"
status = "fixed"
source = "MIS-0062 review 1, note 3"
file = "crates/minifactory-cli/src/live.rs"
commit = "c03c4ee"
kind = "defect"
actor = "human"
evidence = "reproduced"
disposition = "fixed by MIS-0065 at 9d74630"
+++

With `TERM=dumb` the colour goes, but the live screen of `run` and `orchestrate` still redraws with cursor-up sequences, which a dumb terminal prints as text. It should take the plain form there.
