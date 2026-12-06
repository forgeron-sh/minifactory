+++
id = "NB-0339"
status = "open"
source = "MIS-0115 review 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "9a126f4"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A `run` killed with SIGKILL during a reviewer session leaves the drive folder read-only: every end that `run` records goes through `Recorder::end`, which gives the folders back, but a session later recorded lost is never ended by `run`, and nothing gives its folders back.
