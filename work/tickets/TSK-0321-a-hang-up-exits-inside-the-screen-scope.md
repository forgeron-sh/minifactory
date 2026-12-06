+++
id = "TSK-0321"
type = "TSK"
title = "end_if_gone calls process::exit(129) from inside the screen scope when the terminal is gone, so the scope's…"
status = "triage"
priority = ""
source = "NB-0321, MIS-0109 review 1, note 2"
closed_by = ""
+++

## What

`end_if_gone` calls `process::exit(129)` from inside the screen scope when the terminal is gone, so the scope's destructors do not run on a hang-up. It is intended (restoring a dead terminal turns the exit into code 1, and ratatui's drop panics on it) and commented. Any cleanup added to the scope later is skipped on this path; such cleanup must also run before the exit in `end_if_gone`.

## Where

- Note: `work/archive/notebook/NB-0321-a-hang-up-exits-inside-the-screen-scope.md` (kind `trap`)
- File: crates/minifactory-cli/src/view.rs
- Commit: 98c423b
- Actor: maintainer
- Evidence: read
- Disposition: none
