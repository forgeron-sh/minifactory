+++
id = "RSK-0335"
type = "RSK"
title = "Three shell loops of the test stand-ins have no bound of their own"
status = "triage"
priority = ""
source = "NB-0335, MIS-0113 review 1"
closed_by = ""
+++

## What

Three shell loops of the test stand-ins have no bound of their own: `run_detached.rs:45`, `checks.rs:165` and `checks.rs:215`. In a passing run something else ends them (`--timeout 1`, or the INT the test sends); if a test fails first they can outlive it. Bounding them as `run_push.rs` does (60 s) closes it.

## Where

- Note: `work/archive/notebook/NB-0335-three-test-shell-loops-have-no-bound.md` (kind `risk`)
- File: crates/minifactory-cli/tests/cli/checks.rs
- Commit: 88c1798
- Actor: normal use
- Evidence: read in the code
- Disposition: none
