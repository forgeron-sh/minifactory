+++
id = "NB-0034"
status = "obsolete"
source = "MIS-0007 review, finding 2"
file = "crates/minifactory-model/src/flow.rs"
commit = "c91776c"
+++

mission resolve <MIS> done|abandoned, MissionEvent::Resolved and MissionState::Abandoned exist in the model but no decision describes them; DEC-0002 only says a human decides after problem. A human should settle it with a decision.

Obsolete at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): DEC-0014 (cleaning after `done` or `abandoned`), DEC-0025 and DEC-0028 (`mission resolve done` / `abandoned` from `problem`) describe them
