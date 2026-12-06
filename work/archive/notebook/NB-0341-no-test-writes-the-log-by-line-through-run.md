+++
id = "NB-0341"
status = "open"
source = "MIS-0115 review 1"
file = "crates/minifactory-cli/src/session.rs"
commit = "9a126f4"
kind = "question"
actor = "normal use"
evidence = "read in the code"
disposition = "none"
+++

The session log written by whole line is tested through `capture_to` with a real shell, but no test goes through `run` itself; a change of how `run` wires the streams would not be caught.
