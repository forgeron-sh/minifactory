+++
id = "DBT-0345"
type = "DBT"
title = "The Project page reads a check's name again from checks.toml (Check.name is private) and a failure's reason…"
status = "triage"
priority = ""
source = "NB-0345, MIS-0122 review 1"
closed_by = ""
+++

## What

The Project page reads a check's name again from `checks.toml` (`Check.name` is private) and a failure's reason and fix through `Failure::json_value` (no accessor), which drops its `also` line. Accessors on `Check` and `Failure` would remove both workarounds.

## Where

- Note: `work/archive/notebook/NB-0345-tracking-refs-and-the-check-name-read-around-missing-accessors.md` (kind `debt`)
- File: crates/minifactory-cli/src/view/model.rs
- Commit: a60e4c8
