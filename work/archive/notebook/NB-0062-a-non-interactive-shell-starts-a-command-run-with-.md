+++
id = "NB-0062"
status = "fixed"
source = "MIS-0014 review 1, note 1"
file = "crates/minifactory-cli/src/session.rs"
commit = "c4cbc39"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A non-interactive shell starts a command run with `&` with INT (and QUIT) ignored. So `minifactory run MIS-0001 coder --timeout 600 &` from a script now leaves INT ignored in `run` and in the session: `kill -INT` on `run` no longer stops the session (reproduced: `trap '' INT`, `kill -INT`, exit 5 after the session's own end), where before `run` caught INT and forwarded it. This is what milestone 1 asks (an ignored signal stays ignored), and TERM and HUP still work, but a script that stops a backgrounded `run` with INT would now need TERM.

If the human wants INT to stay usable for backgrounded runs, a later mission would document TERM as the way to stop `run`, or treat INT apart; small, but it needs a decision.

Fixed by MIS-0047 (`eabc09f`, valid at review 1, 2026-11-27).
