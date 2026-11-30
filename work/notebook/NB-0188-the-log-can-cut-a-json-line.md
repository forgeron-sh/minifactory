+++
id = "NB-0188"
status = "open"
source = "MIS-0059 review 1, candidate 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "79136b9"
kind = "trap"
actor = "agent"
evidence = "reproduced"
disposition = "none"
+++

The session log interleaves stdout and stderr by chunk, not by line, so a stderr write can cut a `stream-json` line in two and break the guide's `jq` example. Interleaving by whole line, or keeping stderr apart, would avoid it.
