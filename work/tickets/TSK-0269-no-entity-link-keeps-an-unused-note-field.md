+++
id = "TSK-0269"
type = "TSK"
title = "NoteError::NoEntityLink keeps a note field its message no longer prints; the coder kept it so the tests…"
status = "triage"
priority = ""
source = "NB-0269, MIS-0093 review 1, note 4"
closed_by = ""
+++

## What

`NoteError::NoEntityLink` keeps a `note` field its message no longer prints; the coder kept it so the tests commit compiled alone. It can go in a later mission.

## Where

- Note: `work/archive/notebook/NB-0269-no-entity-link-keeps-an-unused-note-field.md` (kind `design`)
- File: crates/minifactory-model/src/note.rs
- Commit: bd8c654
- Actor: normal use
- Evidence: read only
- Disposition: none
