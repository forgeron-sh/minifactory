+++
id = "TSK-0340"
type = "TSK"
title = "Screen::stop is called from run_one and step_one only"
status = "triage"
priority = ""
source = "NB-0340, MIS-0115 review 1"
closed_by = ""
+++

## What

`Screen::stop` is called from `run_one` and `step_one` only. The `orchestrate` queue's `carry` does not call it, so a stop before any launch shows no history screen and a stopped mission's screen has no blank line after it, unlike `run`.

## Where

- Note: `work/archive/notebook/NB-0340-the-queue-does-not-stop-its-screen.md` (kind `design`)
- File: crates/minifactory-cli/src/orchestrate.rs
- Commit: 9a126f4
- Actor: normal use
- Evidence: read in the code
- Disposition: none
