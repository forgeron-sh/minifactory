+++
id = "NB-0234"
status = "fixed"
source = "MIS-0077 review 1, note 4"
file = "crates/minifactory-cli/src/note.rs"
commit = "9703963"
kind = "defect"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "MIS-0093"
+++

A link to an entity that does not exist prints "NTE-0002 names NTE-0002, which does not exist in this repository; fix: minifactory list missions": the link and its target are the same text for an entity link, and the hint names missions whatever the kind of the link (a note, a drive, a session). Reproduced with `note write note --title X --scope project --link NTE-0002`, exit 1. Wording only; the refusal and the exit code are right.

`point_at` could say "<link> does not exist" for an entity link and pick the hint from the target's kind. Small.
