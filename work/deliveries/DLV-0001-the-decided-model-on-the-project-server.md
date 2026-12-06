+++
id = "DLV-0001"
title = "The decided model on the project server: the missions left of the plan of waves"
status = "active"
goal = "Every mission left of the plan of waves at the migration to Nanofactory 0.3.0 is done or abandoned."
origin = "human"
initiative = ""
plan = ""
appetite = ""   # to set by the owner: past it, stop and re-plan
+++

The missions still open when this repository moved to Nanofactory 0.3.0 (2026-12-06): the rest of the one plan of waves (`work/archive/plan.md`), which builds the model of DEC-0063 to DEC-0092 and DEC-0111 to DEC-0113 on the project server (DEC-0109). The waves were earliest starts, not gates: each open mission's `depends_on` is its Needs column there, so the next mission is the first `ready` one whose `depends_on` are all `done`. Every open mission is `draft`: its author refreshes it against `main` (context, touches, checklist) and sets it `ready`, as the plan of waves already asked.

## Exit criteria

- [ ] Every mission whose `delivery` is DLV-0001 is `done` or `abandoned`.

## Risks

The open missions were written before most of the server existed; each needs a refresh before it is `ready`, and a refresh can show that a mission is obsolete or must be split.

## Out of scope

New work found on the way: it becomes a ticket, sorted by `nf-plan` into a later delivery.
