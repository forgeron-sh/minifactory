+++
id = "NB-0162"
status = "open"
source = "MIS-0048 review 1, note 1"
file = "crates/minifactory-cli/tests/cli/run_push.rs"
commit = "ebe76be"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

After `ebe76be`, a broken loose ref that is none of the session's reaches `run`'s stderr only through the full push that follows a drive save. The replaced test covered the plain heartbeat case; no binary test shows the warning after a save (the report names the same gap).

A later mission would add one binary test with `AGENT_SAVED` and a broken ref. Small.
