+++
id = "NB-0185"
status = "fixed"
source = "demo with real agents, 2026-11-30"
file = "crates/minifactory-cli/src/view/model.rs"
commit = "1638a04"
kind = "question"
actor = "human"
evidence = "seen once"
disposition = "fixed by MIS-0063 (62a5dda)"
+++

After the coder of MIS-0001 ended with milestones under way, `view` listed it under Queued as "running round 0 turn coder (milestones)" while no session ran. The mission state is `running`, but a human reads "running" as "an agent works on it now". The view should tell a mission whose turn is the coder's from one with a live session.
