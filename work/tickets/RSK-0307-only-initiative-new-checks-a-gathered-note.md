+++
id = "RSK-0307"
type = "RSK"
title = "That a gathered note is live and gathered by no other draft or active initiative is checked only by…"
status = "triage"
priority = ""
source = "NB-0307, MIS-0091 review 1, note 3"
closed_by = ""
+++

## What

That a gathered note is live and gathered by no other draft or active initiative is checked only by `initiative new` (`gatherable`). `Initiative::validate` checks only the kinds and the repeats. A store caller that appends an initiative directly can gather a fixed note, or one already gathered. This is where the mission puts the check (DEC-0010 keeps initiative gates in the CLI), so it is recorded only.

If the store should hold the rule, a store-level check under the lock; medium.

## Where

- Note: `work/archive/notebook/NB-0307-only-initiative-new-checks-a-gathered-note.md` (kind `risk`)
- File: crates/minifactory-cli/src/initiative.rs
- Commit: e2a7104
- Actor: crafted
- Evidence: read only
- Disposition: none
