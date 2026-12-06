+++
id = "TSK-0310"
type = "TSK"
title = "may_clean tells a steward's drive by its data, writers == [Role::Steward], and not by a typed bound"
status = "triage"
priority = ""
source = "NB-0310, MIS-0091 review 2, note 2 (fixer's report)"
closed_by = ""
+++

## What

`may_clean` tells a steward's drive by its data, `writers == [Role::Steward]`, and not by a typed bound. A session drive created by hand with that writer list, on a session whose mission ref is missing, becomes cleanable at any time. A future change to the steward drive's writers would silently make it uncleanable again.

Give `BoundState` a variant for a session bound to the project when `drive/tests.rs` can be touched; small.

## Where

- Note: `work/archive/notebook/NB-0310-may-clean-tells-a-steward-drive-by-its-writers.md` (kind `design`)
- File: crates/minifactory-model/src/drive.rs
- Commit: f6959ba
- Actor: plausible misuse
- Evidence: read only
- Disposition: none
