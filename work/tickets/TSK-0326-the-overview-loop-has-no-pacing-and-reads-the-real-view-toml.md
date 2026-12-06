+++
id = "TSK-0326"
type = "TSK"
title = "The overview screen (view --all) has its own loop with no frame pacing, unlike view since MIS-0105"
status = "triage"
priority = ""
source = "NB-0326, MIS-0105 review 1"
closed_by = ""
+++

## What

The overview screen (`view --all`) has its own loop with no frame pacing, unlike `view` since MIS-0105. Its tests play `Opened` on the real configuration directory's `view.toml`, as MIS-0104 found for `Seen`: a test run can read the developer's settings.

## Where

- Note: `work/archive/notebook/NB-0326-the-overview-loop-has-no-pacing-and-reads-the-real-view-toml.md` (kind `design`)
- File: crates/minifactory-cli/src/overview.rs
- Commit: 6a00a31
- Actor: normal use
- Evidence: read in the code
- Disposition: none
