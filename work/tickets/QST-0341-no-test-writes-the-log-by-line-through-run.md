+++
id = "QST-0341"
type = "QST"
title = "The session log written by whole line is tested through capture_to with a real shell, but no test goes…"
status = "open"
priority = ""
source = "NB-0341, MIS-0115 review 1"
closed_by = ""
blocking = false
+++

## What

The session log written by whole line is tested through `capture_to` with a real shell, but no test goes through `run` itself; a change of how `run` wires the streams would not be caught.

## Where

- Note: `work/archive/notebook/NB-0341-no-test-writes-the-log-by-line-through-run.md` (kind `question`)
- File: crates/minifactory-cli/src/session.rs
- Commit: 9a126f4
- Actor: normal use
- Evidence: read in the code
- Disposition: none
