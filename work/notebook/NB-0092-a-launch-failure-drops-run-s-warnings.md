+++
id = "NB-0092"
status = "open"
source = "MIS-0024 review 1, note 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "33273fd"
kind = "defect"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

When `spawn_and_wait` fails after the session was created, `run` returns the launch failure and drops `recorder.warnings`. A save or push warning from that session's end save is not shown. Reported by the coder; MIS-0021's push warning was already lost the same way.

Print the warnings on that path too. A few lines in `run.rs`.
