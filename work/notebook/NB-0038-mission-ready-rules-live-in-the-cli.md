+++
id = "NB-0038"
status = "open"
source = "MIS-0007 review"
file = "crates/minifactory-cli/src/mission.rs"
commit = "c91776c"
+++

The rule that every decided decision is accepted lives in the CLI, not in Board::decide(Validate), and the fold of Superseded checks only by != decision, so Store::append records a supersede by a decision that does not exist. Any other caller of the store can skip them.
