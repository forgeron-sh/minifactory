+++
id = "TSK-0346"
type = "TSK"
title = "common::deadline_tests::a_child_that_never_ends_is_killed_"
status = "triage"
priority = ""
source = "NB-0346, MIS-0119 review"
closed_by = ""
+++

## What

`common::deadline_tests::a_child_that_never_ends_is_killed_...` gives its child a 1-second deadline. Under the load of three agents building at once it failed once in a full run and passed alone. A deadline test that measures wall time under load needs a margin, or it fails a mission's full run for nothing.

## Where

- Note: `work/archive/notebook/NB-0346-a-one-second-harness-deadline-fails-under-load.md` (kind `trap`)
- File: crates/minifactory-cli/tests/cli/common.rs
- Commit: aca95d8
