+++
id = "DEF-0268"
type = "DEF"
title = "run::a_run_stopped_right_after_its_end_has_already_kept_the_log failed once in a full root run at bd8c654 and…"
status = "triage"
priority = ""
source = "NB-0268, MIS-0093 review 1, note 3"
closed_by = ""
+++

## What

`run::a_run_stopped_right_after_its_end_has_already_kept_the_log` failed once in a full root run at bd8c654 and passed alone three times and in every later full run, root and non-root. Not reproduced on demand; likely timing under load, as NB-0146 and NB-0183.

## Where

- Note: `work/archive/notebook/NB-0268-run-stopped-right-after-its-end-flaked-once.md` (kind `defect`)
- File: crates/minifactory-cli/tests/cli/run.rs
- Commit: bd8c654
- Actor: normal use
- Evidence: read only
- Disposition: none
