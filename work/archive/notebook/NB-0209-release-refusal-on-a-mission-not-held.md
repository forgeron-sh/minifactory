+++
id = "NB-0209"
status = "fixed"
source = "demo 2026-12-01, MIS-0001 on wc-lite"
file = "crates/minifactory-cli/src/mission.rs"
commit = "2abfb90"
kind = "wording"
actor = "normal use"
evidence = "seen in the demo: `✗ cannot release MIS-0001` / `MIS-0001: cannot record release, the mission is done` / `→ minifactory show MIS-0001`"
disposition = "fixed by MIS-0065 at 9d74630"
+++

The refusal repeats the identifier and does not say the point: only a held mission is released, and this one is not held. Better: `MIS-0001 is done, not held: there is nothing to release` and, as the next step, `minifactory run MIS-0001`.
