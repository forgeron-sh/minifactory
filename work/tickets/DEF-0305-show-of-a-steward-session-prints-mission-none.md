+++
id = "DEF-0305"
type = "DEF"
title = "The plain show <SES-ID> of a steward session prints the field line mission none"
status = "triage"
priority = ""
source = "NB-0305, MIS-0091 review 1, note 1"
closed_by = ""
+++

## What

The plain `show <SES-ID>` of a steward session prints the field line `mission none`. Its title says `steward on project`, and `list sessions` prints `project` in the same field. Reproduced: `minifactory show SES-0001` after `run --steward` prints `title steward on project` and then `mission none`. It passes no blocking test: the checklist asks only for no `link mission` line and JSON null.

Print `project` there through `shown::mission_word`; a few lines.

## Where

- Note: `work/archive/notebook/NB-0305-show-of-a-steward-session-prints-mission-none.md` (kind `defect`)
- File: crates/minifactory-cli/src/read.rs
- Commit: e2a7104
- Actor: normal use
- Evidence: reproduced
- Disposition: none
