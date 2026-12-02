+++
id = "NB-0058"
status = "fixed"
fixed_by = "9b05501, MIS-0013"
source = "MIS-0012 review 1, note 1"
file = "crates/minifactory-cli/src/actor.rs"
commit = "4856fad"
kind = "risk"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

A role marker that is not exactly an agent role name (`Coder`, `CODER`, ` coder`, empty, a typo) makes `Actor::from_marker` return the human, so an agent session launched with such a marker passes every readers rule and human gate: `MINIFACTORY_ROLE=Coder minifactory diff DRV-0001` and `drive restore DRV-0001` both read a drive whose readers are only `reviewer`, exit 0. Pre-existing, not introduced by MIS-0012, and `actor.rs` is outside its touches.

A later mission could refuse an unknown non-empty marker on one line instead of treating it as the human; small, but every command's role derivation goes through it.
