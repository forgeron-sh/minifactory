+++
id = "DEF-0347"
type = "DEF"
title = "A steward session's ticket title reads Steward of with nothing after it"
status = "triage"
priority = ""
source = "NB-0347, MIS-0121 coder"
closed_by = ""
+++

## What

A steward session's ticket title reads `Steward of ` with nothing after it: the title is built for a session bound to a mission, and a steward has none.

## Where

- Note: `work/archive/notebook/NB-0347-the-steward-ticket-title-names-nothing.md` (kind `defect`)
- File: crates/minifactory-cli/src/view/ticket_draw.rs
- Commit: f506262
- Actor: normal use
- Evidence: reproduced
