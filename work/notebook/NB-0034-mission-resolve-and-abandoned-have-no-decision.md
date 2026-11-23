+++
id = "NB-0034"
status = "open"
source = "MIS-0007 review, finding 2"
file = "crates/minifactory-model/src/flow.rs"
commit = "c91776c"
+++

mission resolve <MIS> done|abandoned, MissionEvent::Resolved and MissionState::Abandoned exist in the model but no decision describes them; DEC-0002 only says a human decides after problem. A human should settle it with a decision.
