+++
id = "TSK-0327"
type = "TSK"
title = "The default body of Input::paced is let _ = frame;"
status = "triage"
priority = ""
source = "NB-0327, MIS-0105 review 1"
closed_by = ""
+++

## What

The default body of `Input::paced` is `let _ = frame;`. It breaks no rule (`frame` is not a fallible result), but a `_frame` parameter says the same without a statement that looks like the banned pattern.

## Where

- Note: `work/archive/notebook/NB-0327-paced-default-body-discards-its-frame.md` (kind `trap`)
- File: crates/minifactory-cli/src/view.rs
- Commit: 6a00a31
- Actor: normal use
- Evidence: read in the code
- Disposition: none
