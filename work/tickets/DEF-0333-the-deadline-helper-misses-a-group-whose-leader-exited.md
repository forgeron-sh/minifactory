+++
id = "DEF-0333"
type = "DEF"
title = "wait_with_deadline reads the group id only at expiry"
status = "triage"
priority = ""
source = "NB-0333, MIS-0113 review 1"
closed_by = ""
+++

## What

`wait_with_deadline` reads the group id only at expiry: when the leader has already exited and been reaped while another member keeps the pipe open, `getpgid` fails and the group is never signalled, yet the panic says "the child and its group were killed". Reproduced with `sh -c 'sleep 1000 & exit 0'`, `process_group(0)` and a 2 s deadline: the `sleep` outlived the test. Reading the group id at entry and killing that group at expiry fixes it.

## Where

- Note: `work/archive/notebook/NB-0333-the-deadline-helper-misses-a-group-whose-leader-exited.md` (kind `defect`)
- File: crates/minifactory-cli/tests/cli/common.rs
- Commit: 88c1798
- Actor: normal use
- Evidence: reproduced
- Disposition: none
