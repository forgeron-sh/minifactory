+++
id = "NB-0095"
status = "fixed"
source = "MIS-0024 review 1, note 5"
file = "crates/minifactory-cli/src/run.rs"
commit = "33273fd"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "fixed by MIS-0115"
+++

A save warning is printed only when `run` ends, with its other warnings, so a refusal while running stays invisible for a long session. The coder ruled this. The cause key is the failure's own text, so a refusal whose text changes (another file list) prints one line per variant.

Fine for now; revisit if sessions grow long or if warnings move to a live channel.

First half fixed by MIS-0047 (`821a2e6`, 2026-11-27): `run` shows its warnings when they happen. The second half stays open.

Fixed by MIS-0115: a save refused again for the same drive and the same class of cause (a store error kind, a listing failure, a writer failure) gives no new warning, whatever its text; a save of the drive that succeeded makes its next refusal news again.
