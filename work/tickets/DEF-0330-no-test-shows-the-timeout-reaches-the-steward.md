+++
id = "DEF-0330"
type = "DEF"
title = "the_timeout_is_passed_on_to_the_steward_run still passes with --timeout removed from the steward launch"
status = "triage"
priority = ""
source = "NB-0330, MIS-0092 review 1"
closed_by = ""
+++

## What

`the_timeout_is_passed_on_to_the_steward_run` still passes with `--timeout` removed from the steward launch. The code passes it on, but no test shows it: `--timeout 1` with a hanging steward that must end `timed_out` would.

## Where

- Note: `work/archive/notebook/NB-0330-no-test-shows-the-timeout-reaches-the-steward.md` (kind `defect`)
- File: crates/minifactory-cli/tests/cli/orchestrate_steward.rs
- Commit: 726c6b4
- Actor: normal use
- Evidence: shown by a scratch change
- Disposition: none
