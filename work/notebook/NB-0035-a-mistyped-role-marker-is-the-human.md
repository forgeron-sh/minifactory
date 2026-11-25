+++
id = "NB-0035"
status = "fixed"
fixed_by = "9b05501, MIS-0013"
source = "MIS-0007 review and the hand test"
file = "crates/minifactory-cli/src/actor.rs"
commit = "c91776c"
+++

MINIFACTORY_ROLE accepts the role words (coder, reviewer, fixer, author) and anything else, such as agent:coder, REVIEWER or a typo, is the human and passes every human gate (DEC-0010 makes this the intended rule). The launcher of agent sessions must set the exact word, and a future orchestration mission could refuse a marker that is set but unknown.
