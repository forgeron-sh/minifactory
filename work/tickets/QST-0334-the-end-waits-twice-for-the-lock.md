+++
id = "QST-0334"
type = "QST"
title = "With the drive folder kept (the usual session), the NB-0213 scenario takes 21 s and prints two lock warnings,…"
status = "open"
priority = ""
source = "NB-0334, MIS-0113 review 1"
closed_by = ""
blocking = false
+++

## What

With the drive folder kept (the usual session), the NB-0213 scenario takes 21 s and prints two lock warnings, DRV-0002 not saved then the log not kept: the end waits for the store lock twice, 10 s each. The MIS-0113 test removes the drive folder to stay near 11 s. Whether the writes of the end share one deadline is for the human.

## Where

- Note: `work/archive/notebook/NB-0334-the-end-waits-twice-for-the-lock.md` (kind `question`)
- File: crates/minifactory-cli/src/run.rs
- Commit: 88c1798
- Actor: normal use
- Evidence: reproduced
- Disposition: none
