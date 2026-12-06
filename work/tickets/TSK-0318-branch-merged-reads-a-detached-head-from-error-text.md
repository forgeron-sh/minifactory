+++
id = "TSK-0318"
type = "TSK"
title = "branch_merged recognises a detached HEAD by StoreError::Rejected whose reason equals the text \"no output\",…"
status = "triage"
priority = ""
source = "NB-0318, MIS-0095 review 1, note 4 (the coder's candidate)"
closed_by = ""
+++

## What

`branch_merged` recognises a detached HEAD by `StoreError::Rejected` whose `reason` equals the text "no output", the fallback that `transport::reason()` gives when `git symbolic-ref -q HEAD` exits 1 with nothing on stderr. If that fallback text changes, a detached HEAD becomes an error of `branch_merged`; the existing detached-HEAD test would catch it.

A typed outcome for "git exited 1 quietly" in `git_output`, or a check of HEAD's file before calling git. Small.

## Where

- Note: `work/archive/notebook/NB-0318-branch-merged-reads-a-detached-head-from-error-text.md` (kind `design`)
- File: crates/minifactory-store/src/merge.rs
- Commit: a554c8b
- Actor: normal use
- Evidence: read only
- Disposition: none
