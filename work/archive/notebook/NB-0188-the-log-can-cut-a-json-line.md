+++
id = "NB-0188"
status = "fixed"
source = "MIS-0059 review 1, candidate 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "79136b9"
kind = "trap"
actor = "agent"
evidence = "reproduced"
disposition = "fixed by MIS-0115"
+++

The session log interleaves stdout and stderr by chunk, not by line, so a stderr write can cut a `stream-json` line in two and break the guide's `jq` example. Interleaving by whole line, or keeping stderr apart, would avoid it.

Fixed by MIS-0115: the log is written by whole line, a line over 64 KiB in pieces of 64 KiB, and a last line with no newline when its stream closes.
