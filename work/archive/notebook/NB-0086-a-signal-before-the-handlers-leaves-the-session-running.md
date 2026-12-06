+++
id = "NB-0086"
status = "fixed"
source = "MIS-0021 review 1, note 4"
file = "crates/minifactory-cli/src/run.rs"
commit = "dae99e1"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Recorder::start` creates the session and pushes it before `spawn_and_wait` installs its signal handlers. An INT, TERM or HUP in that window (as long as the push, with a slow authority) kills `run` with the default action, and the session stays `running` until it goes stale, after three intervals. DEC-0016's stale rule then recovers it.

Catch the signals before the session is created; small.

Fixed by MIS-0036 (valid at review 2, 2026-11-26).
