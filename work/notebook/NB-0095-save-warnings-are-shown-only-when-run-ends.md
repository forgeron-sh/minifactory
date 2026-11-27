+++
id = "NB-0095"
status = "open"
source = "MIS-0024 review 1, note 5"
file = "crates/minifactory-cli/src/run.rs"
commit = "33273fd"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

A save warning is printed only when `run` ends, with its other warnings, so a refusal while running stays invisible for a long session. The coder ruled this. The cause key is the failure's own text, so a refusal whose text changes (another file list) prints one line per variant.

Fine for now; revisit if sessions grow long or if warnings move to a live channel.

First half fixed by MIS-0047 (`821a2e6`, 2026-11-27): `run` shows its warnings when they happen. The second half stays open.
