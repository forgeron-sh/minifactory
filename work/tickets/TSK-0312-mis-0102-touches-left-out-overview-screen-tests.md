+++
id = "TSK-0312"
type = "TSK"
title = "MIS-0102 removed the view's detail screen but its touches left out overview/screen_tests.rs, whose test…"
status = "triage"
priority = ""
source = "NB-0312, MIS-0102 review 1, note 2"
closed_by = ""
+++

## What

MIS-0102 removed the view's detail screen but its `touches` left out `overview/screen_tests.rs`, whose test `a_detail_opened_in_a_project_…` asserted that screen's text. The coder had to edit it to keep the workspace green. The new assertions keep the test's subject. Same pattern as NB-0300 for MIS-0100: a mission that removes a screen should list the tests of the screens that open it.

Nothing to fix in code; an author's check when writing `touches`.

## Where

- Note: `work/archive/notebook/NB-0312-mis-0102-touches-left-out-overview-screen-tests.md` (kind `trap`)
- File: crates/minifactory-cli/src/overview/screen_tests.rs
- Commit: a18b38a
- Actor: normal use
- Evidence: read only
- Disposition: none
