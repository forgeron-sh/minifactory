+++
id = "TSK-0317"
type = "TSK"
title = "a_misnamed_drive_ref_beside_a_notebook_leaves_the_notes_listed passes on the code before MIS-0095 too"
status = "triage"
priority = ""
source = "NB-0317, MIS-0095 review 1, note 3"
closed_by = ""
+++

## What

`a_misnamed_drive_ref_beside_a_notebook_leaves_the_notes_listed` passes on the code before MIS-0095 too: when the notebook drive is found, `notebook::find` never looks at the strays. It guards the behaviour but does not show NB-0157's fix; `a_misnamed_drive_ref_alone_answers_as_with_no_notebook` does (it fails on the old code).

Nothing to do unless a later change to `find` needs a test that tells the two orders apart.

## Where

- Note: `work/archive/notebook/NB-0317-a-misnamed-drive-ref-test-passes-on-the-old-code.md` (kind `trap`)
- File: crates/minifactory-cli/tests/cli/notebook.rs
- Commit: a554c8b
- Actor: normal use
- Evidence: reproduced
- Disposition: none
