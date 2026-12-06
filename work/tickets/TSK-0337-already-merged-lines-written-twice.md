+++
id = "TSK-0337"
type = "TSK"
title = "The already-merged lines, plain and human, are written in orchestrate.rs and again in merge.rs; MIS-0114…"
status = "triage"
priority = ""
source = "NB-0337, MIS-0114 review 1"
closed_by = ""
+++

## What

The `already-merged` lines, plain and human, are written in `orchestrate.rs` and again in `merge.rs`; MIS-0114 could not reuse `merge::already_merged` because `merge.rs` was outside its touches. Exposing them from `merge.rs` keeps one wording.

## Where

- Note: `work/archive/notebook/NB-0337-already-merged-lines-written-twice.md` (kind `design`)
- File: crates/minifactory-cli/src/orchestrate.rs
- Commit: 0b3822d
- Actor: normal use
- Evidence: read in the code
- Disposition: none
