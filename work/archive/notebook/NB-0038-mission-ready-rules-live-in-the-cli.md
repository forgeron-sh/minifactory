+++
id = "NB-0038"
status = "obsolete"
source = "MIS-0007 review"
file = "crates/minifactory-cli/src/mission.rs"
commit = "c91776c"
+++

The rule that every decided decision is accepted lives in the CLI, not in Board::decide(Validate), and the fold of Superseded checks only by != decision, so Store::append records a supersede by a decision that does not exist. Any other caller of the store can skip them.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: the CLI is the only caller of the store and enforces both rules (`mission.rs:405-430`; `decision supersede` reads `by` before the event, `decision.rs:156-158`). A direct git write bypasses the model anyway (DEC-0006). Reopen if a second front end calls the store
