+++
id = "NB-0225"
status = "open"
source = "test from scratch 2026-12-01, greet, SES-0009"
file = "crates/minifactory-cli/src/drive.rs"
commit = "0933c05"
kind = "risk"
actor = "normal use"
evidence = "the merge round coder's final answer says appending to milestones/MIL-0004/notes.md was denied; that path is in the imposed layout, so MIS-0071's fix does not explain it; the log holds only the final answer (-p), not the refused tool call"
disposition = "waiting on a stream-json log of a real session; suspects: the agent's --allowedTools (a shell >> or mkdir), or a rule on a finished milestone's folder"
+++

A merge round coder could not append to a finished milestone's notes. Cause not established.
