+++
id = "RSK-0339"
type = "RSK"
title = "A run killed with SIGKILL during a reviewer session leaves the drive folder read-only"
status = "triage"
priority = ""
source = "NB-0339, MIS-0115 review 1"
closed_by = ""
+++

## What

A `run` killed with SIGKILL during a reviewer session leaves the drive folder read-only: every end that `run` records goes through `Recorder::end`, which gives the folders back, but a session later recorded lost is never ended by `run`, and nothing gives its folders back.

## Where

- Note: `work/archive/notebook/NB-0339-a-killed-run-leaves-the-drive-folder-read-only.md` (kind `risk`)
- File: crates/minifactory-cli/src/run.rs
- Commit: 9a126f4
- Actor: normal use
- Evidence: reproduced
- Disposition: none
