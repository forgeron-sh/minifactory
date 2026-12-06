+++
id = "NB-0061"
status = "fixed"
source = "MIS-0013 review 1, note 1"
file = "crates/minifactory-cli/src/decision.rs"
commit = "9fa2503"
kind = "question"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

Commands that write but derive no actor (`decision propose`, `mission new`, `init`, `sync`) still run when `MINIFACTORY_ROLE` holds a malformed value, since DEC-0012 covers only commands that derive their actor. A session with a mistyped marker is thus refused at its first gate but not at its first proposal, so the mistake can go unnoticed a little longer. No right is gained: these commands are open to every actor.

If the human wants the mistake surfaced at the first command, a later mission could check the marker in every writing command; small, but it needs a decision widening DEC-0012.
