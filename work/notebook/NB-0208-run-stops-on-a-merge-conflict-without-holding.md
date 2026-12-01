+++
id = "NB-0208"
status = "open"
source = "demo 2026-12-01, MIS-0001 on wc-lite"
file = "crates/minifactory-cli/src/run.rs"
commit = "2abfb90"
kind = "defect"
actor = "normal use"
evidence = "seen in the demo: after `run MIS-0001` stopped on a merge conflict, `status` said `nothing waits on you`, `0 running · 1 queued`, and `mission release MIS-0001` was refused because the mission was done, not held"
disposition = "MIS-0064 (DEC-0042: run and orchestrate hold alike on a merge failure that is not a conflict, and on the third conflict)"
+++

`run <MIS-ID>` stopped on the merge conflict without recording a hold, unlike `orchestrate` (DEC-0025). Nothing told the human, outside that terminal, that a mission was stuck: the dashboard showed it as queued.
