+++
id = "NB-0071"
status = "fixed"
source = "MIS-0019 review 1, note 2"
file = "crates/minifactory-cli/src/notebook.rs"
commit = "28cee2f"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`find` skips every drive whose snapshot cannot be read (`matches!(store.read::<Drive>(..), Ok(Some(..)))`), so a notebook drive whose ref is corrupt or unreadable makes `notebook` print "no drive named notebook; a human creates it" and exit 0, and following that advice creates a second notebook. Not reproduced; the comment says `list drives` reports the bad drive.

A later mission could fail with one line when a drive cannot be read, or say that one could not; small.

Fixed by MIS-0046 (`6250756`, valid at review 1, 2026-11-27).
