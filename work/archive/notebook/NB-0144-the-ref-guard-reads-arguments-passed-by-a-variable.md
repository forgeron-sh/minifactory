+++
id = "NB-0144"
status = "obsolete"
source = "MIS-0041 review 1, attempt on the guard"
file = "crates/minifactory-store/tests/store/append.rs"
commit = "98c1fc8"
kind = "risk"
actor = "crafted"
evidence = "reproduced"
disposition = "none"
+++

`base_move` takes the first `[` after the line of `"update-ref"`. If a call passes its arguments through a variable (`&args`), the next `[` in unrelated code is read as the slice, and a following `[&full]` with a `refs/heads/` binding lets the call through. A scratch test on planted text returned `true`. It needs someone to write a call in a form the repository does not use, and the mission's Scope names no such input class.

A later mission would refuse an `update-ref` whose argument list is not a literal `&[` on the call's own statement. Small.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: needs a call form the repository does not use, written on purpose against a source-scan test; theoretical
