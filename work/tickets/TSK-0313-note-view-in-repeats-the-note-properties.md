+++
id = "TSK-0313"
type = "TSK"
title = "read::note_view_in repeats, per note type, the list of properties notes.rs keeps private in Entry (priority,…"
status = "triage"
priority = ""
source = "NB-0313, MIS-0102 review 1, note 3 (reported by the coder)"
closed_by = ""
+++

## What

`read::note_view_in` repeats, per note type, the list of properties `notes.rs` keeps private in `Entry` (priority, effort, severity, evidence, actor, level). A property added to a type in one place can be missed in the other, and the ticket would not show it.

A later mission with `notes.rs` in its touches exposes the per-type property list once and has both call it. Small.

## Where

- Note: `work/archive/notebook/NB-0313-note-view-in-repeats-the-note-properties.md` (kind `design`)
- File: crates/minifactory-cli/src/read.rs
- Commit: a18b38a
- Actor: normal use
- Evidence: read only
- Disposition: none
