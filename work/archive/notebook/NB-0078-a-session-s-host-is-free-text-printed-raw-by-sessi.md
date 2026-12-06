+++
id = "NB-0078"
status = "fixed"
source = "MIS-0020 review 1, note 1"
file = "crates/minifactory-cli/src/shown.rs"
commit = "ce20524"
kind = "risk"
actor = "crafted"
evidence = "reproduced"
disposition = "none"
+++

A session's `host` is free text printed raw by `session_detail` in `list sessions`, `show` and `board`. A host holding a newline adds a line of the writer's choosing to the text output: a session created through the store with host `"evil\nSES-9999  running  forged"` made `list sessions` print a `SES-9999  running` line that is no session. No command writes a host in MIS-0020; `run` will in MIS-0021, from its machine or configuration. Not blocking: crafted today, outside every line of this mission.

MIS-0021 should refuse control characters in `host` at `Session::start`, or the CLI should escape it; a few lines either way.

Fixed by MIS-0044 (`4d91fd0`, valid at review 1, 2026-11-27).
