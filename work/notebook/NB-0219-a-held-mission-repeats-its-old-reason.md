+++
id = "NB-0219"
status = "open"
source = "test from scratch 2026-12-01, greet"
file = "crates/minifactory-cli/src/run.rs"
commit = "9d24088"
kind = "wording"
actor = "normal use"
evidence = "seen: after the cause was fixed, `run MIS-0001` printed the same reason as the first stop, with only the next step changed to `mission release`"
disposition = "later; consider letting run release a hold it recorded itself once its cause is gone"
+++

A held mission's refusal reads like the original failure. It should say `MIS-0001 is held: <reason>` first. Better still, `run` could release a hold it recorded itself when the cause no longer holds, so the human only reruns.
