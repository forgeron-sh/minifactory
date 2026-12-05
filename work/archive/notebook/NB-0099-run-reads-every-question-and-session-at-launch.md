+++
id = "NB-0099"
status = "obsolete"
source = "MIS-0025 review 1, note 4 (coder's candidate)"
file = "crates/minifactory-cli/src/run.rs"
commit = "b521833"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`run` reads every question of the store twice and every session once at each launch (`questions`, `sessions`), to find the role's open question and its previous session. Fine at today's sizes; the cost grows with the history of the store.

An index by mission, or a read limited to the mission's entities, when stores grow; medium.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: dormant at today's and the demo's sizes, as the note says; reopen with a measured launch cost
