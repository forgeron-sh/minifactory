+++
id = "NB-0074"
status = "fixed"
source = "MIS-0018 review 1, note 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "3e3b621"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`push_clean` deletes the content ref on the authority only if the clean's own fetch saw it there (`tracking_ref`). If another clone first pushes the content ref between that fetch and the clean's event push (its first save of a drive never saved before, concurrent with the clean), the authority keeps the content after `clean` reports success, until the next `sync` of any clone that has the event, which deletes it. DEC-0014's "deletes ... on the authority" is late, not broken. My race attack (drive saved before the clean) never hit this window.

A later mission could make the second push unconditional on git versions that accept deleting an absent ref, or re-fetch before it; small.

Fixed by MIS-0033 (valid at review 1, 2026-11-26), commit 5ca98c6.
