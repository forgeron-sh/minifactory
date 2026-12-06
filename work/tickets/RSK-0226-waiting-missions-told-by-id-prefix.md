+++
id = "RSK-0226"
type = "RSK"
title = "Two small design points of the placement rule"
status = "triage"
priority = ""
source = "NB-0226, MIS-0068 reviews 1 and 2"
closed_by = ""
+++

## What

Two small design points of the placement rule: the NEEDS YOU count tells a mission from another waiting item by the `MIS-` prefix of the row id (a field on the waiting item would be sturdier), and a live session places a mission under RUNNING with no check that it belongs to the mission's current phase.

## Where

- Note: `work/archive/notebook/NB-0226-waiting-missions-told-by-id-prefix.md` (kind `risk`)
- File: crates/minifactory-cli/src/view/model.rs
- Commit: 11b4715
- Actor: maintainer
- Evidence: read the code
- Disposition: later
