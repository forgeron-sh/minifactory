+++
id = "TSK-0301"
type = "TSK"
title = "Side by side with the prototype at 120 and 170 columns, the Initiatives, Questions, Drives and Decisions rows…"
status = "triage"
priority = ""
source = "NB-0301, MIS-0101 review 1, differences from the prototype"
closed_by = ""
+++

## What

Side by side with the prototype at 120 and 170 columns, the Initiatives, Questions, Drives and Decisions rows show fewer facts than the prototype, and the mission's milestone 1 names fewer fields than DEC-0060 allows ("the prototype is the authority on everything the view shows"). Initiatives lack the `N running` and `N need you` pills and the age. Questions show `open` and `answered` where the prototype shows `waits on you` and the answer's text, and lack the asking role. A cleaned drive reads `(cleaned)` in the prototype. Decisions lack the kind pill. None makes a line of MIS-0101 false.

A later mission, with MIS-0102's tickets or alone, adds them row by row; small each. The human decides which of them DEC-0060's authority clause requires.

## Where

- Note: `work/archive/notebook/NB-0301-mis-0101-ledger-rows-show-fewer-facts-than-the-prototype.md` (kind `design`)
- File: crates/minifactory-cli/src/view/ledger.rs
- Commit: 933e05e
- Actor: normal use
- Evidence: reproduced
- Disposition: none
